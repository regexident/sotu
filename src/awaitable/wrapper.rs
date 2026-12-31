use core::ops::{Deref, DerefMut};

use crate::awaitable::{Behavior, driver};
use crate::child::discard_leaf;
use crate::planner::{Interruption, Recovery, Reported, StepFailure, Stepped};
use crate::{Failed, Failure, Never, Rejection, Response, Termination};
#[cfg(doc)]
use crate::{Machine, Outcome};

/// Holds the machine and the leaf of a step while a future runs the step, and
/// ends the run if the caller drops the future before the step ends.
///
/// The leaf moves out of the machine, so the machine has no leaf and no
/// termination while the step runs, which is the poisoned status. A step that
/// ends calls [`Unfinished::finish`], which gives the leaf back. A future that
/// drops the guard ends the run in the order of [`StateMachine::end`]. The
/// driver future drops before the guard, so the values that a suspended call
/// owns drop first.
struct Unfinished<'a, M: Behavior> {
    wrapper: &'a mut StateMachine<M>,
    leaf: Option<M::State>,
}

impl<'a, M: Behavior> Unfinished<'a, M> {
    fn new(wrapper: &'a mut StateMachine<M>) -> Self {
        let leaf = wrapper.leaf.take();

        Self { wrapper, leaf }
    }

    /// Ends the guard without the end of the run, and gives the leaf back to
    /// the machine.
    fn finish(mut self) {
        self.wrapper.leaf = self.leaf.take();
        core::mem::forget(self);
    }
}

impl<M: Behavior> Drop for Unfinished<'_, M> {
    fn drop(&mut self) {
        self.wrapper.leaf = self.leaf.take();
        self.wrapper.end();
    }
}

/// A machine that has no configuration yet.
///
/// The value holds the data of the machine and nothing else, so a `const` or
/// a `static` item can hold it. The method [`Uninitialized::try_init`] runs the
/// initial transition and returns the [`StateMachine`] that runs the machine.
pub struct Uninitialized<M: Behavior> {
    machine: M,
}

/// The reason why the initial transition of a machine failed.
///
/// A function of the machine returned `error` during the transition. The
/// engine calls no further function of the machine after that.
pub struct InitFailure<M: Behavior> {
    /// The error that the failing function returned.
    pub error: M::Error,

    /// Whether the machine is active after the failure.
    ///
    /// If this is `true`, the machine is active. This is the case if a
    /// completion function failed, because the machine is then in the leaf
    /// that it entered. It is also the case if [`Behavior::recovery`] named a
    /// target and the engine entered it. If this is `false`, the machine has no
    /// configuration.
    pub recovered: bool,

    /// The machine, in the state that the failure left it in.
    pub machine: StateMachine<M>,
}

/// A machine with a configuration, and the engine that runs it.
///
/// The value holds the data of the machine and the active leaf state. It
/// dereferences to the data of the machine, which is the type `M` that
/// implements [`Behavior`].
///
/// A machine that has no configuration is poisoned or terminated. Its
/// [`state`] returns `None` in both cases. A terminated machine has a
/// [`termination`] that tells how it ended. It rejects each event. The method
/// [`try_reset`] puts a machine in each status back to work.
///
/// [`state`]: StateMachine::state
/// [`termination`]: StateMachine::termination
/// [`try_reset`]: StateMachine::try_reset
// uml[impl sm.hier.active-configuration]
// uml[impl sm.hier.active-state]
// uml[impl sm.hier.always-in-configuration]
pub struct StateMachine<M: Behavior> {
    machine: M,
    leaf: Option<M::State>,

    /// The leaves that the steps recorded for composite states. The store is
    /// empty before the first step of a run and after the end of a run.
    history: M::History,

    /// The way in which the machine ended. The machine has no leaf if this is
    /// `Some`.
    termination: Option<Termination<M>>,
}

impl<M: Behavior> Uninitialized<M> {
    /// Returns an uninitialized machine that holds `machine`.
    ///
    /// The function is `const`, so that a `static` item can hold the result.
    ///
    /// This is an associated function, which means that it is called as
    /// `Uninitialized::new(machine)` instead of `value.new()`.
    pub const fn new(machine: M) -> Self {
        Self { machine }
    }

    // sotu[impl lifecycle.init]
    // uml[impl sm.evt.initialization-wait-point]
    /// Runs the initial transition of the machine and returns the machine in
    /// its first configuration.
    ///
    /// The transition runs the effect of [`Machine::initial`], and then the
    /// entry behaviors from the outermost composite state inwards down to a
    /// leaf state. If the target of the transition is a composite state, the
    /// engine runs its entry behavior and then its initial transition, until
    /// the target is a leaf state. If the target names a state inside a
    /// composite state, the engine enters the composite states that contain it
    /// and runs no initial transition of them.
    ///
    /// Before the transition, the function resets each submachine field of the
    /// data with [`Machine::reset_submachines`]. A child that still holds a
    /// configuration drops it without an exit behavior, and the data of the
    /// leaves of a chain of children drops innermost first.
    ///
    /// If the initial transition ends at a final state in the top region, the
    /// returned machine is terminated with [`Termination::Completed`]. If it
    /// goes to an exit point, the machine is terminated with
    /// [`Termination::Exited`]. If it goes to the terminate pseudostate, the
    /// machine is terminated with [`Termination::Terminated`]. Its
    /// [`state`](StateMachine::state) is `None`, and its
    /// [`termination`](StateMachine::termination) tells how it ended.
    ///
    /// # Errors
    ///
    /// Returns [`InitFailure`] if the effect function, a choice function or an
    /// entry behavior returns an error. This includes a transition that a
    /// completion function selected. The engine calls no further function, except
    /// [`Behavior::recovery`] and the functions that run after it.
    ///
    /// - If [`Behavior::recovery`] returns no target, which is the default,
    ///   the failure holds the error and a machine that is poisoned: its
    ///   [`state`](StateMachine::state) is `None`, and `recovered` is `false`.
    /// - If [`Behavior::recovery`] returns a target, the engine enters it from
    ///   the top region. The failure holds the error that the failing
    ///   behavior returned. The machine is active, and `recovered` is `true`.
    /// - If a behavior fails while the engine enters the recovery target, the
    ///   machine is poisoned and `recovered` is `false`. The error is the
    ///   error of this behavior.
    /// - If the recovery target ends the machine, `recovered` is `false`, and
    ///   the [`termination`](StateMachine::termination) of the machine tells
    ///   how it ended.
    ///
    /// Returns [`InitFailure`] with `recovered` set to `true` if a completion
    /// function returns an error, also while the engine enters the recovery
    /// target. The machine is active in the leaf that the engine entered last,
    /// and the engine consumed the completion event.
    ///
    /// # Panics
    ///
    /// Panics in a debug build if the initial transition, or the initial
    /// transition of a composite state, has a target made with
    /// [`Target::submachine`](crate::Target::submachine), and the machine does
    /// not implement [`Behavior::submachine_enter`]. The
    /// [module documentation](crate::blocking) of the blocking engine gives the
    /// behavior of a release build.
    ///
    /// Panics in a debug build if a completion function answers
    /// [`Outcome::Handled`], [`Outcome::Defer`] or [`Outcome::LocalTransition`].
    /// A release build takes each of them as [`Outcome::Unhandled`].
    pub async fn try_init(
        self,
        context: &mut M::Context<'_, '_>,
    ) -> Result<StateMachine<M>, InitFailure<M>> {
        let mut machine = StateMachine {
            machine: self.machine,
            leaf: None,
            history: M::History::default(),
            termination: None,
        };

        match machine.start(context).await {
            Ok(()) => Ok(machine),
            Err(Failed { error, recovered }) => Err(InitFailure {
                error,
                recovered,
                machine,
            }),
        }
    }
}

impl<M: Behavior> Uninitialized<M> {
    // sotu[impl lifecycle.resume]
    /// Returns the machine in the configuration that has `state` as its
    /// active leaf, and runs no behavior.
    ///
    /// The composite states that contain `state` are active, in the same way
    /// as in a machine that entered `state` through transitions. The engine
    /// runs no initial transition, no entry behavior, no effect and no
    /// completion event. The function starts a run with an empty history,
    /// which is the history of a machine that did not run yet. It does not
    /// change a submachine field.
    ///
    /// If `state` is a submachine state, its child runs in the configuration
    /// that its field holds. Give the field a configuration with
    /// [`Submachine::resume`](crate::Submachine::resume) before the call. The
    /// call runs no behavior for the child. If the field has no configuration,
    /// the child handles no event, and the handler of the submachine state
    /// receives each event.
    ///
    /// The engine does not check `state`. Use a leaf state that a machine can
    /// be active in. A final state in the top region ends a machine when a
    /// transition enters it, but this function does not end the machine.
    pub fn resume(self, state: M::State) -> StateMachine<M> {
        StateMachine {
            machine: self.machine,
            leaf: Some(state),
            history: M::History::default(),
            termination: None,
        }
    }

    /// Returns the data of the machine.
    ///
    /// This function runs no behavior.
    pub fn into_inner(self) -> M {
        self.machine
    }
}

impl<M: Behavior<Error = Never>> Uninitialized<M> {
    /// Runs the initial transition of the machine and returns the machine in
    /// its first configuration.
    ///
    /// This function is [`try_init`] for a machine that cannot fail. Its
    /// documentation describes the transition. It exists only for a machine
    /// with the error type [`Never`]. For a machine with any other error type,
    /// call [`try_init`] and handle the error.
    ///
    /// [`try_init`]: Uninitialized::try_init
    ///
    /// # Examples
    ///
    /// A machine with another error type has no `init` method:
    ///
    /// ```compile_fail,E0599
    /// use sotu::awaitable::{Behavior, Uninitialized};
    ///
    /// async fn start<M: Behavior>(
    ///     machine: Uninitialized<M>,
    ///     context: &mut M::Context<'_, '_>,
    /// ) {
    ///     machine.init(context).await;
    /// }
    /// ```
    ///
    /// The same function compiles if it calls `try_init`, or if the error type
    /// is [`Never`]:
    ///
    /// ```
    /// use sotu::Never;
    /// use sotu::awaitable::{Behavior, Uninitialized};
    ///
    /// async fn start<M: Behavior>(
    ///     machine: Uninitialized<M>,
    ///     context: &mut M::Context<'_, '_>,
    /// ) {
    ///     let _ = machine.try_init(context).await;
    /// }
    ///
    /// async fn start_infallible<M: Behavior<Error = Never>>(
    ///     machine: Uninitialized<M>,
    ///     context: &mut M::Context<'_, '_>,
    /// ) {
    ///     machine.init(context).await;
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in a debug build in the same cases as [`try_init`].
    pub async fn init(self, context: &mut M::Context<'_, '_>) -> StateMachine<M> {
        match self.try_init(context).await {
            Ok(machine) => machine,
            Err(failure) => match failure.error {},
        }
    }
}

impl<M: Behavior> StateMachine<M> {
    // sotu[impl vp.dispatch-order]
    // sotu[impl vp.run-to-completion]
    // uml[impl sm.evt.wait-point-persists]
    // uml[impl sm.evt.one-occurrence-at-a-time]
    // uml[impl sm.evt.interruption-permitted]
    // The future of this function holds the exclusive borrow of the machine
    // until the step ends. A second call cannot start before that, so no event
    // is dispatched while a step is busy.
    // sotu[impl vp.traversal-duration]
    // uml[impl sm.evt.no-dispatch-while-busy]
    /// Handles one event and returns when the machine is in a stable
    /// configuration again.
    ///
    /// The engine offers the event to the active leaf state and then to each
    /// containing composite state, innermost first. The first answer other
    /// than [`Outcome::Unhandled`] decides what happens. The engine runs no
    /// exit, effect or entry behavior before this selection has finished.
    ///
    /// - [`Outcome::Handled`] returns [`Response::Consumed`]. The
    ///   configuration does not change and no exit or entry behavior runs.
    /// - [`Outcome::Unhandled`] from the outermost state returns
    ///   [`Response::Discarded`].
    /// - [`Outcome::Defer`] returns [`Response::Deferred`] with the event. The
    ///   configuration does not change and no behavior runs. The machine does
    ///   not store the event. The caller stores it and sends it again after a
    ///   call that returned [`Response::Transitioned`].
    /// - [`Outcome::Transition`] exits the active states below the boundary
    ///   of the transition, innermost first, runs the effect, and enters the
    ///   states down to the target, outermost first. It returns
    ///   [`Response::Transitioned`]. A composite state that is the target
    ///   runs its initial transition.
    /// - [`Outcome::LocalTransition`] from a composite state that properly
    ///   contains the target exits the active states below that composite
    ///   state, innermost first, runs the effect, and enters the states down
    ///   to the target, outermost first. The exit and entry behaviors of the
    ///   composite state do not run. The response is
    ///   [`Response::Transitioned`]. Any other local transition is ill-formed.
    ///   This is the case if a simple state answers it, or if the target is
    ///   the composite state itself, a state that contains the composite
    ///   state, or a state outside it. A debug build asserts this, and a
    ///   release build takes the transition as an external transition.
    ///
    /// After a transition entered a leaf, the engine raises the completion
    /// event of that leaf before it returns. A completion function can select
    /// a transition, and the engine runs it at once with the same rules. A
    /// chain of completion transitions is one step, and the response is
    /// [`Response::Transitioned`]. The engine does not raise a completion
    /// event after [`Outcome::Handled`]. The [module documentation](crate::blocking)
    /// of the blocking engine describes the completion events.
    ///
    /// If the top region reaches a final state, the machine ends with
    /// [`Termination::Completed`] and the call returns [`Response::Terminated`].
    /// The engine runs no exit behavior for the final state. The machine has no
    /// configuration afterwards, and [`termination`](StateMachine::termination)
    /// returns how it ended.
    ///
    /// Each end of the machine, also a poisoned machine, ends the run. The
    /// machine then drops its leaf, innermost first, and then every record of
    /// the machine and of its submachines. No submachine field has a leaf, a
    /// record or a history afterwards.
    ///
    /// A transition to an exit point exits every active state, innermost first,
    /// and then runs the effect. The machine ends with
    /// [`Termination::Exited`] and the call returns [`Response::Terminated`].
    /// This also holds for a transition that a completion function selected.
    ///
    /// A transition to the terminate pseudostate runs its effect and no exit
    /// behavior. The machine ends with [`Termination::Terminated`] and the
    /// call returns [`Response::Terminated`]. The exception is the continuation
    /// of a submachine state whose child left through an exit point. The
    /// child and the submachine state exit first, and no other state exits.
    ///
    /// A behavior can suspend during the step, and the step then waits. The
    /// future of this function borrows the machine mutably until the step is
    /// complete, so the caller cannot offer another event to the machine
    /// before the step ends. The caller owns the event pool and chooses the
    /// order of the events, because each call handles one event.
    ///
    /// If the caller drops the future before the step is complete, the step
    /// stops and the machine is poisoned. This holds for each suspension point
    /// of the step, also during selection. The engine runs no further function,
    /// and the data of the machine stays as the completed functions left it.
    /// The engine cannot resume the step. A future that the caller drops
    /// before its first poll changes nothing, and the event is not handled.
    ///
    /// # Errors
    ///
    /// Returns [`Failure::Rejected`] with the event if the machine has no
    /// configuration. The reason is [`Rejection::Terminated`] if the machine
    /// ended, and [`Rejection::Poisoned`] if it did not end. No function of the
    /// machine runs in this case, and the event returns to the caller.
    ///
    /// Returns [`Failure::Selection`] with the error and the event if a
    /// handler returns an error. The engine calls no further function. The
    /// configuration does not change, and the machine stays active, so the
    /// next event runs from the same leaf state.
    ///
    /// Returns [`Failure::Completion`] with the error if a completion function
    /// returns an error. The transition that entered the state ran, so the
    /// machine stays active in the state that it entered last. The engine
    /// consumed the completion event and does not raise it again while this
    /// state stays active.
    ///
    /// Returns [`Failure::Execution`] if an exit behavior, the effect function,
    /// a choice function or an entry behavior returns an error. This includes a
    /// transition that a completion function selected. The engine calls no
    /// further function, except [`Behavior::recovery`] and the functions of the
    /// transition that it starts.
    ///
    /// - If [`Behavior::recovery`] returns no target, which is the default,
    ///   `recovered` is `false` and the machine is poisoned: it has no
    ///   configuration, [`state`](StateMachine::state) returns `None`, and
    ///   [`is_poisoned`](StateMachine::is_poisoned) returns `true`. A poisoned
    ///   machine returns each later event in [`Failure::Rejected`]. To put it
    ///   back to work, call [`try_reset`](StateMachine::try_reset). To leave
    ///   it, drop it or call [`into_inner`](StateMachine::into_inner).
    /// - The engine drops the configuration without an exit behavior before it
    ///   calls [`Behavior::recovery`].
    /// - If [`Behavior::recovery`] returns a target, the engine enters the
    ///   target from the top region with its effect, its entry behaviors and
    ///   the completion events. The error is the error that the failing behavior
    ///   returned, and `recovered` is `true`. The machine is active in the
    ///   leaf that the engine entered.
    /// - If a behavior fails while the engine enters the recovery target, the
    ///   machine is poisoned. The error is the error of this behavior, and
    ///   `recovered` is `false`.
    /// - If a recovery target ends the machine, `recovered` is `false`, and
    ///   [`termination`](StateMachine::termination) tells how the machine
    ///   ended.
    ///
    /// If more than one behavior fails in the step, the failure holds the last
    /// error. Each earlier error went to a recovery function, as the
    /// [module documentation](crate::blocking) says.
    ///
    /// Returns [`Failure::Completion`], and not [`Failure::Execution`], if a
    /// completion function fails while the engine enters the recovery target.
    /// The error is the error of the completion function, and the machine is
    /// active in the leaf that the engine entered.
    ///
    /// # Panics
    ///
    /// Panics in a debug build if the target of a transition was made with
    /// [`Target::submachine`](crate::Target::submachine), and the machine does
    /// not implement [`Behavior::submachine_enter`]. The
    /// [module documentation](crate::blocking) of the blocking engine gives the
    /// behavior of a release build.
    ///
    /// Panics in a debug build if a local transition is ill-formed.
    ///
    /// Panics in a debug build if a completion function answers
    /// [`Outcome::Handled`], [`Outcome::Defer`] or [`Outcome::LocalTransition`].
    /// A release build takes each of them as [`Outcome::Unhandled`].
    ///
    /// # Examples
    ///
    /// The machine cannot start a second step while the first step is not
    /// complete, because the future of the first step borrows it. Each step
    /// has its own context here, so that the error comes from the borrow of
    /// the machine and not from the borrow of a context:
    ///
    /// ```compile_fail,E0499
    /// use sotu::awaitable::{Behavior, StateMachine};
    ///
    /// async fn two_steps<M: Behavior>(
    ///     machine: &mut StateMachine<M>,
    ///     context: &mut M::Context<'_, '_>,
    ///     other_context: &mut M::Context<'_, '_>,
    ///     first: M::Event,
    ///     second: M::Event,
    /// ) {
    ///     let step = machine.handle(first, context);
    ///     let other_step = machine.handle(second, other_context);
    ///
    ///     let _ = (step.await, other_step.await);
    /// }
    /// ```
    pub async fn handle(
        &mut self,
        event: impl Into<M::Event>,
        context: &mut M::Context<'_, '_>,
    ) -> Result<Response<M>, Failure<M>> {
        let event = event.into();

        if self.leaf.is_none() {
            // sotu[impl lifecycle.rejection]
            // The termination tells the two kinds of machine without a leaf
            // apart.
            let reason = match self.termination {
                Some(_) => Rejection::Terminated,
                None => Rejection::Poisoned,
            };

            return Err(Failure::Rejected { event, reason });
        }

        // sotu[impl lifecycle.poison]
        // The guard owns the leaf while the step runs. If the caller drops the
        // future before the step ends, the guard ends the run, and the machine
        // has no leaf and no termination, which is the poisoned status. A step
        // that ends gives the leaf back, so this status exists only for a step
        // that did not finish. The leaf moves out inside the future, so a
        // future that nobody polled leaves the machine as it was.
        let mut guard = Unfinished::new(self);
        let stepped = driver::step::<M>(
            &mut guard.wrapper.machine,
            &mut guard.leaf,
            &mut guard.wrapper.history,
            event,
            context,
        )
        .await;

        guard.finish();

        // The reports below suspend nowhere.
        match stepped {
            Ok(Stepped::Discarded(_)) => Ok(Response::Discarded),
            Ok(Stepped::Consumed) => Ok(Response::Consumed),
            Ok(Stepped::Deferred(event)) => Ok(Response::Deferred(event)),
            Ok(Stepped::Concluded(conclusion)) => match conclusion.into_termination() {
                None => Ok(Response::Transitioned),
                Some(termination) => {
                    self.terminate(termination);

                    Ok(Response::Terminated)
                }
            },
            Err(StepFailure::Selection(failure)) => Err(Failure::Selection {
                error: failure.error,
                event: failure.event,
            }),
            Err(StepFailure::Completion(error)) => Err(Failure::Completion { error }),
            Err(StepFailure::Execution(recovery)) => Err(Failure::Execution(self.report(recovery))),
        }
    }

    /// Returns the active leaf state, or `None` if the machine has no
    /// configuration.
    pub fn state(&self) -> Option<&M::State> {
        self.leaf.as_ref()
    }

    /// Returns how the machine ended, or `None` if it did not end.
    ///
    /// A machine ends if the top region reaches a final state, or if a
    /// transition goes to an exit point or to the terminate pseudostate. A
    /// terminated machine has no configuration, so [`state`] returns `None`.
    ///
    /// [`state`]: StateMachine::state
    pub fn termination(&self) -> Option<&Termination<M>> {
        self.termination.as_ref()
    }

    /// Returns `true` if the machine has no configuration and did not end.
    ///
    /// A machine is poisoned after a failed step that it did not recover from.
    /// It is also poisoned if the caller dropped the future of a step before
    /// the step was complete. A poisoned machine holds no record. A terminated
    /// machine is not poisoned.
    pub fn is_poisoned(&self) -> bool {
        self.leaf.is_none() && self.termination.is_none()
    }

    // sotu[impl lifecycle.reset+1]
    /// Puts the machine back to work and runs its initial transition again.
    ///
    /// This function works in each status of the machine: active, terminated
    /// and poisoned. It first ends the current run, if there is one, without an
    /// exit behavior. The leaf drops, and if it is a submachine state, the
    /// active chain of its children drops before it, innermost first. The
    /// history of the machine drops next, and then
    /// [`Machine::reset_submachines`] drops the leaf or record and the history
    /// of each submachine field. The termination goes too. Then the function
    /// runs the initial transition in the same way as
    /// [`Uninitialized::try_init`], including the completion events that the
    /// transition causes. The data of the machine stays as the earlier
    /// behaviors left it.
    ///
    /// If the initial transition ends at a final state in the top region, at
    /// an exit point or at the terminate pseudostate, the machine is
    /// terminated again.
    ///
    /// # Errors
    ///
    /// Returns [`Failed`] if the effect function, a choice function or an entry
    /// behavior returns an error. This includes a transition that a completion
    /// function selected. The engine applies [`Behavior::recovery`] in the same way as
    /// [`Uninitialized::try_init`]. Without a recovery target, `recovered` is
    /// `false` and the machine is poisoned. With a recovery target that the
    /// engine entered, `recovered` is `true` and the machine is active. A
    /// recovery that fails or ends the machine has `recovered` set to `false`.
    ///
    /// Returns [`Failed`] with `recovered` set to `true` if a completion
    /// function returns an error. The machine is active in the leaf that the
    /// engine entered last, and the engine consumed the completion event.
    ///
    /// If the caller drops the future before the transition is complete, the
    /// machine is poisoned. This holds for each suspension point. A second
    /// call of this function puts the machine back to work.
    ///
    /// # Panics
    ///
    /// Panics in a debug build in the same cases as
    /// [`Uninitialized::try_init`].
    pub async fn try_reset(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Result<(), Failed<M::Error>> {
        self.start(context).await
    }

    /// Runs the initial transition and the completion events that it causes.
    ///
    /// The function first ends the current run with [`end`](Self::end), if
    /// there is one, so that no leaf, no record and no child stays from an
    /// earlier run. It also removes the termination of the machine.
    async fn start(&mut self, context: &mut M::Context<'_, '_>) -> Result<(), Failed<M::Error>> {
        self.end();
        self.termination = None;

        // sotu[impl lifecycle.poison]
        // The machine has no leaf and no termination until the transition ends.
        // The guard owns the leaf that the transition builds, so a dropped
        // future leaves the machine poisoned.
        let mut guard = Unfinished::new(self);
        let result = match driver::initialize(
            &mut guard.wrapper.machine,
            &mut guard.leaf,
            &mut guard.wrapper.history,
            context,
        )
        .await
        {
            Ok(conclusion) => {
                driver::settle(
                    &mut guard.wrapper.machine,
                    &mut guard.leaf,
                    &mut guard.wrapper.history,
                    conclusion,
                    context,
                )
                .await
            }
            Err(interruption) => Err(interruption),
        };

        guard.finish();

        match result {
            Ok(conclusion) => {
                if let Some(termination) = conclusion.into_termination() {
                    self.terminate(termination);
                }

                Ok(())
            }
            Err(Interruption::Completion(error)) => Err(Failed {
                error,
                // The machine is active in the leaf that it entered.
                recovered: true,
            }),
            Err(Interruption::Execution(error)) => {
                Err(match self.recover(error, context).await {
                    Reported::Execution(failed) => failed,
                    // The machine is active in the leaf that it entered.
                    Reported::Completion(error) => Failed {
                        error,
                        recovered: true,
                    },
                })
            }
        }
    }

    /// Deals with the failure `error` of a behavior during a transition.
    ///
    /// The driver applies [`Behavior::recovery`]. The function then ends the
    /// machine if the recovery target ended it, and it tells the caller whether
    /// the machine is active.
    async fn recover(
        &mut self,
        error: M::Error,
        context: &mut M::Context<'_, '_>,
    ) -> Reported<M::Error> {
        let mut guard = Unfinished::new(self);
        let recovered = driver::recover(
            &mut guard.wrapper.machine,
            &mut guard.leaf,
            &mut guard.wrapper.history,
            error,
            context,
        )
        .await;

        guard.finish();

        match recovered {
            Ok(recovery) => Reported::Execution(self.report(recovery)),
            Err(error) => Reported::Completion(error),
        }
    }

    /// Returns the failure that a call reports after the machine tried to
    /// recover, and ends the machine if the recovery target ended it.
    fn report(&mut self, recovery: Recovery<M>) -> Failed<M::Error> {
        match recovery {
            Recovery::Recovered(error) => Failed {
                error,
                recovered: true,
            },
            Recovery::Poisoned(error) => {
                self.end();

                Failed {
                    error,
                    recovered: false,
                }
            }
            // The machine is not active, so `recovered` is `false`.
            Recovery::Ended(error, conclusion) => {
                if let Some(termination) = conclusion.into_termination() {
                    self.terminate(termination);
                }

                Failed {
                    error,
                    recovered: false,
                }
            }
        }
    }

    /// Ends the machine with `termination`. The machine has no configuration
    /// and no records afterwards, because [`end`](Self::end) ends the run.
    fn terminate(&mut self, termination: Termination<M>) {
        self.end();
        self.termination = Some(termination);
    }

    // sotu[impl lifecycle.end]
    // sotu[impl submachine.record+1]
    /// Ends the run of the machine without a behavior.
    ///
    /// The leaf drops first, whether it is active or a transition keeps it. If
    /// it is a submachine state, the leaf or the record of its child drops
    /// before it. The history of the machine drops next, and then each
    /// submachine field drops its leaf or record and its history.
    fn end(&mut self) {
        discard_leaf(&mut self.machine, &mut self.leaf);
        self.history = M::History::default();
        self.machine.reset_submachines();
    }

    /// Returns the data of the machine and drops the leaf and the history.
    ///
    /// This function works in each status of the machine. It runs no
    /// behavior, so it leaves a poisoned or terminated machine without a
    /// reset. The data holds the submachine fields as they are. After the end
    /// of a run they hold no leaf, no record and no history.
    pub fn into_inner(self) -> M {
        self.machine
    }
}

impl<M: Behavior<Error = Never>> StateMachine<M> {
    /// Puts the machine back to work and runs its initial transition again.
    ///
    /// This function is [`try_reset`] for a machine that cannot fail. Its
    /// documentation describes the transition. It exists only for a machine
    /// with the error type [`Never`]. For a machine with any other error type,
    /// call [`try_reset`] and handle the error.
    ///
    /// [`try_reset`]: StateMachine::try_reset
    ///
    /// # Panics
    ///
    /// Panics in a debug build in the same cases as [`try_reset`].
    pub async fn reset(&mut self, context: &mut M::Context<'_, '_>) {
        if let Err(failed) = self.try_reset(context).await {
            match failed.error {}
        }
    }
}

impl<M: Behavior> Deref for StateMachine<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.machine
    }
}

impl<M: Behavior> DerefMut for StateMachine<M> {
    fn deref_mut(&mut self) -> &mut M {
        &mut self.machine
    }
}
