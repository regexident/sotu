use core::ops::{Deref, DerefMut};

use crate::awaitable::{Behavior, driver};
use crate::planner::{Interruption, Reported};
use crate::{Failed, Never, Termination};
#[cfg(doc)]
use crate::{Machine, Outcome};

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
    /// Returns [`InitFailure`] if the effect function or an entry behavior returns
    /// an error. This includes a transition that a completion function
    /// selected. The engine calls no further function, except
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
    /// transition of a composite state, ends at a vertex that the engine
    /// cannot enter. The [module documentation](crate::blocking) of the
    /// blocking engine lists these vertices and the behavior of a release
    /// build.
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
    /// completion event. The machine has no history, which is the history of
    /// a machine that did not run yet.
    ///
    /// The engine does not check `state`. Use a leaf state that a machine can
    /// be active in. A final state in the top region ends a machine when a
    /// transition enters it, but this function does not end the machine.
    pub fn resume(self, state: M::State) -> StateMachine<M> {
        StateMachine {
            machine: self.machine,
            leaf: Some(state),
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
    /// A machine has no configuration after a failed step that the machine
    /// did not recover from, and after a transition that ends at a vertex that
    /// the engine cannot enter. A terminated machine is not poisoned.
    pub fn is_poisoned(&self) -> bool {
        self.leaf.is_none() && self.termination.is_none()
    }

    // sotu[impl lifecycle.reset]
    /// Puts the machine back to work and runs its initial transition again.
    ///
    /// This function works in each status of the machine: active, terminated
    /// and poisoned. It drops the configuration and the termination, and it
    /// runs no exit behavior. Then it runs the initial transition in the same
    /// way as [`Uninitialized::try_init`], including the completion events
    /// that the transition causes. The machine has no history afterwards. The
    /// data of the machine stays as the earlier behaviors left it.
    ///
    /// If the initial transition ends at a final state in the top region, at
    /// an exit point or at the terminate pseudostate, the machine is
    /// terminated again.
    ///
    /// # Errors
    ///
    /// Returns [`Failed`] if the effect function or an entry behavior returns
    /// an error. This includes a transition that a completion function
    /// selected. The engine applies [`Behavior::recovery`] in the same way as
    /// [`Uninitialized::try_init`]. Without a recovery target, `recovered` is
    /// `false` and the machine is poisoned. With a recovery target that the
    /// engine entered, `recovered` is `true` and the machine is active. A
    /// recovery that fails or ends the machine has `recovered` set to `false`.
    ///
    /// Returns [`Failed`] with `recovered` set to `true` if a completion
    /// function returns an error. The machine is active in the leaf that the
    /// engine entered last, and the engine consumed the completion event.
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
    /// The function first drops the configuration and the termination of the
    /// machine. It runs no exit behavior for them.
    async fn start(&mut self, context: &mut M::Context<'_, '_>) -> Result<(), Failed<M::Error>> {
        self.leaf = None;
        self.termination = None;

        let result = match driver::initialize(&mut self.machine, &mut self.leaf, context).await {
            Ok(conclusion) => {
                driver::settle(&mut self.machine, &mut self.leaf, conclusion, context).await
            }
            Err(error) => Err(Interruption::Execution(error)),
        };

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
            Err(Interruption::Execution(error)) => Err(match self.recover(error, context).await {
                Reported::Execution(failed) => failed,
                // The machine is active in the leaf that it entered.
                Reported::Completion(error) => Failed {
                    error,
                    recovered: true,
                },
            }),
        }
    }

    // sotu[impl error.recovery]
    /// Deals with the failure `error` of a behavior during a transition.
    ///
    /// The function asks [`Behavior::recovery`] for a target. Without one, the
    /// machine has no configuration and is poisoned. With one, the function
    /// drops what is left of the configuration, which drops its data and runs
    /// no exit behavior, and then enters the target from the top region.
    /// Entry behaviors and the effect of the target run as in an initial
    /// transition, and the completion events follow.
    ///
    /// The machine stays without a configuration while the target is entered.
    /// A failure of a behavior in this transition therefore leaves the machine
    /// poisoned, and the failure that it reports is the error of that behavior.
    /// A failing completion function leaves the machine active in the leaf
    /// that the engine entered.
    ///
    /// A recovery target that ends the machine leaves it terminated. The
    /// machine is not active then, so the report says `recovered` is `false`.
    async fn recover(
        &mut self,
        error: M::Error,
        context: &mut M::Context<'_, '_>,
    ) -> Reported<M::Error> {
        let target = self.machine.recovery(&error, context).await;

        // sotu[impl error.execution]
        // A failed step leaves no configuration, also if the failing function
        // was the entry behavior of the new leaf. This drops the data of the
        // leaf.
        self.leaf = None;

        let Some(target) = target else {
            return Reported::Execution(Failed {
                error,
                recovered: false,
            });
        };

        let result =
            match driver::enter_segment(&mut self.machine, &mut self.leaf, None, target, context)
                .await
            {
                Ok(conclusion) => {
                    driver::settle(&mut self.machine, &mut self.leaf, conclusion, context).await
                }
                Err(error) => Err(Interruption::Execution(error)),
            };

        match result {
            Ok(conclusion) => {
                if let Some(termination) = conclusion.into_termination() {
                    self.terminate(termination);
                }

                Reported::Execution(Failed {
                    error,
                    recovered: self.leaf.is_some(),
                })
            }
            Err(Interruption::Completion(error)) => Reported::Completion(error),
            Err(Interruption::Execution(error)) => {
                self.leaf = None;

                Reported::Execution(Failed {
                    error,
                    recovered: false,
                })
            }
        }
    }

    /// Ends the machine with `termination`. The machine has no configuration
    /// afterwards.
    fn terminate(&mut self, termination: Termination<M>) {
        self.leaf = None;
        self.termination = Some(termination);
    }

    /// Returns the data of the machine and drops the engine state.
    ///
    /// This function works in each status of the machine. It runs no
    /// behavior, so it leaves a poisoned or terminated machine without a
    /// reset.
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
