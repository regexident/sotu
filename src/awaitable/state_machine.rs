use core::fmt::{self, Debug, Formatter};
use core::ops::Deref;

use crate::Termination;

use super::IntoStateMachine;
use super::inner::Inner;

// MARK: Construction

/// Create awaitable state machines from their shared storage.
///
/// Implemented for every type implementing [`IntoStateMachine`].
pub trait IntoStateMachineExt: IntoStateMachine {
    /// Wrap this shared storage in a machine that has not run any action yet.
    ///
    /// The machine starts in [`Machine::initial`](crate::Machine::initial).
    fn uninitialized_state_machine(self) -> UninitializedStateMachine<Self>;

    /// Wrap this shared storage in a machine that initializes itself on first
    /// use.
    ///
    /// The machine starts in [`Machine::initial`](crate::Machine::initial) and has not run any
    /// action yet.
    fn state_machine(self) -> StateMachine<Self>;
}

impl<M: IntoStateMachine> IntoStateMachineExt for M {
    fn uninitialized_state_machine(self) -> UninitializedStateMachine<Self> {
        UninitializedStateMachine {
            inner: Inner::new(self),
        }
    }

    fn state_machine(self) -> StateMachine<Self> {
        StateMachine {
            inner: Inner::new(self),
            initialized: false,
        }
    }
}

// MARK: Uninitialized Machine

/// An awaitable state machine whose initial entry actions have not run yet.
///
/// Await [`init`](UninitializedStateMachine::init) to obtain an
/// [`InitializedStateMachine`] that can handle events.
pub struct UninitializedStateMachine<M: IntoStateMachine> {
    inner: Inner<M>,
}

impl<M: IntoStateMachine> UninitializedStateMachine<M> {
    /// Assemble a machine from recorded parts without running any action.
    ///
    /// The parts are not checked against each other, so the machine is only as
    /// consistent as its source.
    #[cfg(feature = "serde")]
    pub(crate) fn from_parts(
        shared_storage: M,
        state: M::State,
        termination: Option<Termination<M::ExitPoint>>,
    ) -> Self {
        Self {
            inner: Inner::from_parts(shared_storage, state, termination),
        }
    }

    /// Borrow the shared storage, the leaf state and the termination record.
    #[cfg(feature = "serde")]
    pub(crate) fn parts(&self) -> (&M, &M::State, Option<&Termination<M::ExitPoint>>) {
        (
            &self.inner.shared_storage,
            &self.inner.state,
            self.inner.termination.as_ref(),
        )
    }

    /// Await the entry actions of every level of the initial state, outermost
    /// first, and return the running machine.
    ///
    /// Initial effects are awaited as part of this entry: the one of
    /// [`Machine::initial_effect`](crate::Machine::initial_effect) first, and
    /// between the entry actions those of
    /// [`Superstate::initial_effect`](super::Superstate::initial_effect) and of
    /// each mounted machine that is entered through its initial transition. A
    /// deserialized machine runs none.
    ///
    /// No transition hook fires, because no source state exists. Dropping the
    /// returned future drops the machine with it.
    ///
    /// The completion events that the entered configuration raises are
    /// processed before this call returns, including every completion
    /// transition they fire. A machine whose initial configuration completes
    /// the root machine is returned terminated with
    /// [`Completed`](crate::Termination::Completed). A deserialized machine
    /// runs no completion.
    pub async fn init(mut self, context: &mut M::Context<'_, '_>) -> InitializedStateMachine<M> {
        self.inner.init(context).await;

        InitializedStateMachine { inner: self.inner }
    }

    /// Return a reference to the current leaf state.
    pub fn state(&self) -> &M::State {
        &self.inner.state
    }

    /// Return a mutable reference to the current leaf state.
    ///
    /// Changing the state in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn state_mut(&mut self) -> &mut M::State {
        &mut self.inner.state
    }

    /// Return a reference to the shared storage.
    pub fn inner(&self) -> &M {
        &self.inner.shared_storage
    }

    /// Return a mutable reference to the shared storage.
    ///
    /// Changing the storage in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn inner_mut(&mut self) -> &mut M {
        &mut self.inner.shared_storage
    }
}

impl<M: IntoStateMachine> Deref for UninitializedStateMachine<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.inner.shared_storage
    }
}

impl<M> Debug for UninitializedStateMachine<M>
where
    M: IntoStateMachine + Debug,
    M::State: Debug,
    M::ExitPoint: Debug,
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UninitializedStateMachine")
            .field("shared_storage", &self.inner.shared_storage)
            .field("state", &self.inner.state)
            .field("termination", &self.inner.termination)
            .finish()
    }
}

impl<M> PartialEq for UninitializedStateMachine<M>
where
    M: IntoStateMachine + PartialEq,
    M::State: PartialEq,
    M::ExitPoint: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.inner.shared_storage == other.inner.shared_storage
            && self.inner.state == other.inner.state
            && self.inner.termination == other.inner.termination
    }
}

impl<M> Eq for UninitializedStateMachine<M>
where
    M: IntoStateMachine + Eq,
    M::State: Eq,
    M::ExitPoint: Eq,
{
}

// MARK: Initialized Machine

/// An awaitable state machine that has entered its initial state and handles
/// events.
///
/// The machine terminates when an [`Outcome`](crate::Outcome) that targets a
/// [`Target::ExitPoint`](crate::Target::ExitPoint) reaches it, which awaits the
/// exit actions of every active level and then the effect. It also terminates
/// when a handler or an exit point handler at any depth returns
/// [`Target::Terminate`](crate::Target::Terminate), which awaits only the
/// effect and runs no exit action, exit point handler or transition hook. As an
/// exception, an exit point handler that returns it first awaits the exit
/// actions of the levels below its mount node. Entering a top-level final state
/// completes the machine. The machine records how it ended as a
/// [`Termination`](crate::Termination), keeps its last state for inspection and
/// ignores events until [`restart`](InitializedStateMachine::restart) is
/// awaited.
///
/// # Cancellation
///
/// The machine records its progress after every completed action, effect and
/// hook of an initialization, a transition or a termination, and after every
/// completed hook and completion function of a completion. If the future of
/// [`handle`](InitializedStateMachine::handle),
/// [`step`](InitializedStateMachine::step) or
/// [`restart`](InitializedStateMachine::restart) is dropped while it awaits one
/// of them, the next of these calls first completes the interrupted work. The
/// interrupted action, effect, hook or completion function runs again from its
/// start, and every completed one is never repeated. The effect of a transition
/// runs again with the same value, an initial effect is evaluated again, and a
/// completion function runs the code before its interrupted await point a
/// second time.
///
/// [`is_pending`](InitializedStateMachine::is_pending) reports whether
/// interrupted work is recorded, and
/// [`resume`](InitializedStateMachine::resume) completes it without
/// dispatching an event. The module documentation of
/// [`awaitable`](crate::awaitable#cancellation) lists what
/// [`state`](InitializedStateMachine::state) reports while work is pending.
///
/// Dropping the future while the event is being dispatched, that is while a
/// handler or a dispatch hook is awaited, loses the event: nothing is resumed
/// for it.
pub struct InitializedStateMachine<M: IntoStateMachine> {
    inner: Inner<M>,
}

impl<M: IntoStateMachine> InitializedStateMachine<M> {
    /// Borrow the shared storage, the leaf state and the termination record.
    ///
    /// Work that an interrupted call left pending is not part of the parts.
    #[cfg(feature = "serde")]
    pub(crate) fn parts(&self) -> (&M, &M::State, Option<&Termination<M::ExitPoint>>) {
        (
            &self.inner.shared_storage,
            &self.inner.state,
            self.inner.termination.as_ref(),
        )
    }

    /// Complete any interrupted work, then dispatch `event` along the active
    /// path and perform the resulting transition or termination.
    ///
    /// Returns the [`Termination`](crate::Termination) record if this call's
    /// event terminated the machine, borrowed from the record that
    /// [`termination`](InitializedStateMachine::termination) also returns. The
    /// record is [`Exited`](crate::Termination::Exited) with the exit point
    /// value after a root exit point,
    /// [`Terminated`](crate::Termination::Terminated) after
    /// [`Target::Terminate`](crate::Target::Terminate), and
    /// [`Completed`](crate::Termination::Completed) when the call entered a
    /// top-level final state, which completes the root machine. Returns `None`
    /// otherwise, in particular on a terminated machine, which does not
    /// dispatch the event at all, and when the call only completed interrupted
    /// work that terminated the machine.
    ///
    /// Every transition to a state target raises a completion event, and the
    /// call processes it, together with the completion events of every
    /// completion transition it fires, before it returns.
    ///
    /// A transition awaits the root's `before_transition` hook, the exit
    /// actions innermost first on the old state and the effect, replaces the
    /// state, and then awaits the entry actions outermost first on the new
    /// state and the root's `after_transition` hook. A superstate that is
    /// entered through its initial transition has its
    /// [`initial_effect`](super::Superstate::initial_effect) awaited right
    /// after its entry action. A mount that is entered by default has the
    /// initial effect of the machine it mounts awaited right after the mount's
    /// entry action. A root exit point awaits the exit actions of every level
    /// of the active leaf, innermost first, then the effect, and fires no
    /// transition hook. Reaching
    /// [`Target::Terminate`](crate::Target::Terminate) awaits the effect and
    /// runs no exit action, exit point handler or transition hook. As an
    /// exception, an exit point handler that returns it first awaits the exit
    /// actions of the levels below its mount node.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::convert::Infallible;
    ///
    /// use futures::executor::block_on;
    /// use sotu::awaitable::{IntoStateMachine, State};
    /// use sotu::prelude::*;
    ///
    /// #[derive(Default)]
    /// struct Light {
    ///     toggles: u32,
    /// }
    ///
    /// #[derive(Eq, PartialEq, Debug)]
    /// enum LightState {
    ///     Off,
    ///     On,
    /// }
    ///
    /// impl Machine for Light {
    ///     type State = LightState;
    ///     type ExitPoint = Infallible;
    ///     type Effect = ();
    ///     type Mounts = ();
    ///
    ///     fn initial() -> StateTarget<Self> {
    ///         LightState::Off.into()
    ///     }
    /// }
    ///
    /// impl From<LightState> for StateTarget<Light> {
    ///     fn from(leaf: LightState) -> Self {
    ///         StateTarget::new(leaf)
    ///     }
    /// }
    ///
    /// impl From<LightState> for Target<Light> {
    ///     fn from(leaf: LightState) -> Self {
    ///         Target::State(StateTarget::new(leaf))
    ///     }
    /// }
    ///
    /// impl IntoStateMachine for Light {
    ///     type Event = ();
    ///     type Context<'ctx, 'data: 'ctx> = ();
    ///     type Superstate<'sub> = ();
    /// }
    ///
    /// impl State<Light> for LightState {
    ///     async fn call_handler<'ctx, 'data: 'ctx>(
    ///         &mut self,
    ///         shared_storage: &mut Light,
    ///         _event: &(),
    ///         _context: &mut (),
    ///     ) -> Outcome<Light> {
    ///         shared_storage.toggles += 1;
    ///
    ///         match self {
    ///             LightState::Off => Outcome::Transition(LightState::On.into(), ()),
    ///             LightState::On => Outcome::Transition(LightState::Off.into(), ()),
    ///         }
    ///     }
    /// }
    ///
    /// block_on(async {
    ///     let mut machine = Light::default()
    ///         .uninitialized_state_machine()
    ///         .init(&mut ())
    ///         .await;
    ///
    ///     assert_eq!(machine.handle((), &mut ()).await, None);
    ///     assert_eq!(machine.state(), &LightState::On);
    ///     assert_eq!(machine.toggles, 1);
    /// });
    /// ```
    pub async fn handle(
        &mut self,
        event: impl Into<M::Event>,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        self.inner.handle(event.into(), context).await
    }

    /// Dispatch the unit event `()`, for machines driven by ticks instead of
    /// distinct events.
    ///
    /// Behaves exactly like [`handle`](InitializedStateMachine::handle) called
    /// with `()`, including the processing of completion events and the
    /// [`Completed`](crate::Termination::Completed) record returned when the
    /// call completed the root machine.
    pub async fn step(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>>
    where
        M: IntoStateMachine<Event = ()>,
    {
        self.handle((), context).await
    }

    /// Complete any interrupted work, then reset a terminated machine to
    /// [`Machine::initial`](crate::Machine::initial), clear its termination record and await
    /// the initial effects and entry actions again.
    ///
    /// The completion events of the entered configuration are processed before
    /// this call returns, as in [`UninitializedStateMachine::init`].
    ///
    /// Does nothing else on a running machine. The shared storage is kept.
    pub async fn restart(&mut self, context: &mut M::Context<'_, '_>) {
        self.inner.restart(context).await;
    }

    /// Return whether an initialization, transition, completion or termination
    /// that a dropped future interrupted is still incomplete.
    ///
    /// [`resume`](InitializedStateMachine::resume),
    /// [`handle`](InitializedStateMachine::handle),
    /// [`step`](InitializedStateMachine::step) and
    /// [`restart`](InitializedStateMachine::restart) complete such work first.
    /// Pending completion work covers the completion hooks and completion
    /// functions of the completion events that a configuration change raised,
    /// together with the completion transitions they fire. A machine with a
    /// pending termination is not yet terminated:
    /// [`is_terminated`](InitializedStateMachine::is_terminated) returns `false`
    /// until the termination completes. While work is pending,
    /// [`state`](InitializedStateMachine::state) may report a leaf whose levels
    /// are only partly exited or entered, as described in
    /// [`awaitable`](crate::awaitable#cancellation).
    ///
    /// # Examples
    ///
    /// ```
    /// # use core::pin::{Pin, pin};
    /// # use core::task::{Context, Poll, Waker};
    /// #
    /// use futures::executor::block_on;
    /// use sotu::prelude::*;
    /// #
    /// # /// A future that is pending on its first poll and ready afterwards.
    /// # struct PendingOnce(bool);
    /// #
    /// # impl Future for PendingOnce {
    /// #     type Output = ();
    /// #
    /// #     fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
    /// #         if self.0 {
    /// #             return Poll::Ready(());
    /// #         }
    /// #
    /// #         self.0 = true;
    /// #         context.waker().wake_by_ref();
    /// #
    /// #         Poll::Pending
    /// #     }
    /// # }
    /// #
    /// # /// Poll `future` once, assert that it is pending, and drop it.
    /// # fn poll_once_then_drop(future: impl Future) {
    /// #     let mut context = Context::from_waker(Waker::noop());
    /// #
    /// #     assert!(pin!(future).poll(&mut context).is_pending());
    /// # }
    /// #
    /// # #[derive(Default)]
    /// # struct Valve {
    /// #     closings: u32,
    /// # }
    /// #
    /// # #[state_machine(initial = State::open(), awaitable)]
    /// # impl Valve {
    /// #     #[state(exit_action = close)]
    /// #     fn open() -> Outcome<Self> {
    /// #         Transition(State::shut().into(), ())
    /// #     }
    /// #
    /// #     #[state]
    /// #     fn shut() -> Outcome<Self> {
    /// #         Handled
    /// #     }
    /// #
    /// #     #[action]
    /// #     async fn close(&mut self) {
    /// #         PendingOnce(false).await;
    /// #         self.closings += 1;
    /// #     }
    /// # }
    ///
    /// let mut machine = block_on(Valve::default().uninitialized_state_machine().init(&mut ()));
    ///
    /// assert!(!machine.is_pending());
    ///
    /// // The future is dropped while it awaits the exit action of `open`.
    /// poll_once_then_drop(machine.handle((), &mut ()));
    ///
    /// assert!(machine.is_pending());
    /// assert!(matches!(machine.state(), State::Open {}));
    /// assert_eq!(machine.closings, 0);
    ///
    /// // The next call completes the transition before it dispatches its event.
    /// block_on(machine.handle((), &mut ()));
    ///
    /// assert!(!machine.is_pending());
    /// assert!(matches!(machine.state(), State::Shut {}));
    /// assert_eq!(machine.closings, 1);
    /// ```
    pub fn is_pending(&self) -> bool {
        self.inner.is_pending()
    }

    /// Complete an initialization, transition, completion or termination that a
    /// dropped future interrupted, without dispatching an event.
    ///
    /// Does exactly what [`handle`](InitializedStateMachine::handle),
    /// [`step`](InitializedStateMachine::step) and
    /// [`restart`](InitializedStateMachine::restart) do first, and then
    /// returns. Returns the [`Termination`](crate::Termination) record when the
    /// completed work terminated or completed the machine, and `None`
    /// otherwise, including on a machine without pending work and on a
    /// terminated machine. This differs from
    /// [`handle`](InitializedStateMachine::handle), which returns `None` after
    /// only completing interrupted work that terminated the machine. Never
    /// restarts a terminated machine.
    ///
    /// Dropping the future of `resume` leaves the work pending. A completed
    /// action, effect, hook or completion function never runs again, and the
    /// interrupted one runs again from its start: the effect of a transition
    /// with the same value, and an initial effect evaluated again. See
    /// [`awaitable`](crate::awaitable#cancellation) for what
    /// [`state`](InitializedStateMachine::state) reports meanwhile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use core::pin::{Pin, pin};
    /// # use core::task::{Context, Poll, Waker};
    /// #
    /// use futures::executor::block_on;
    /// use sotu::prelude::*;
    /// #
    /// # /// A future that is pending on its first poll and ready afterwards.
    /// # struct PendingOnce(bool);
    /// #
    /// # impl Future for PendingOnce {
    /// #     type Output = ();
    /// #
    /// #     fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
    /// #         if self.0 {
    /// #             return Poll::Ready(());
    /// #         }
    /// #
    /// #         self.0 = true;
    /// #         context.waker().wake_by_ref();
    /// #
    /// #         Poll::Pending
    /// #     }
    /// # }
    /// #
    /// # /// Poll `future` once, assert that it is pending, and drop it.
    /// # fn poll_once_then_drop(future: impl Future) {
    /// #     let mut context = Context::from_waker(Waker::noop());
    /// #
    /// #     assert!(pin!(future).poll(&mut context).is_pending());
    /// # }
    /// #
    /// # #[derive(Default)]
    /// # struct Valve {
    /// #     closings: u32,
    /// # }
    /// #
    /// # #[state_machine(initial = State::open(), awaitable)]
    /// # impl Valve {
    /// #     #[state(exit_action = close)]
    /// #     fn open() -> Outcome<Self> {
    /// #         Transition(State::shut().into(), ())
    /// #     }
    /// #
    /// #     #[state]
    /// #     fn shut() -> Outcome<Self> {
    /// #         Handled
    /// #     }
    /// #
    /// #     #[action]
    /// #     async fn close(&mut self) {
    /// #         PendingOnce(false).await;
    /// #         self.closings += 1;
    /// #     }
    /// # }
    /// #
    /// let mut machine = block_on(Valve::default().uninitialized_state_machine().init(&mut ()));
    ///
    /// // The future is dropped while it awaits the exit action of `open`.
    /// poll_once_then_drop(machine.handle((), &mut ()));
    ///
    /// assert!(machine.is_pending());
    ///
    /// // The transition completes, and no event is dispatched.
    /// assert_eq!(block_on(machine.resume(&mut ())), None);
    ///
    /// assert!(!machine.is_pending());
    /// assert!(matches!(machine.state(), State::Shut {}));
    /// assert_eq!(machine.closings, 1);
    /// ```
    pub async fn resume(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        self.inner.resume(context).await
    }

    /// Return whether the machine has terminated.
    pub fn is_terminated(&self) -> bool {
        self.inner.termination.is_some()
    }

    /// Return the termination record of a terminated machine, or `None` while
    /// it runs.
    pub fn termination(&self) -> Option<&Termination<M::ExitPoint>> {
        self.inner.termination.as_ref()
    }

    /// Consume the machine and return its termination record, or `None` if it
    /// has not terminated.
    pub fn into_termination(self) -> Option<Termination<M::ExitPoint>> {
        self.inner.termination
    }

    /// Return a reference to the current leaf state.
    ///
    /// On a terminated machine this is the last active state.
    ///
    /// While the machine
    /// [is pending](InitializedStateMachine::is_pending), the leaf may be only
    /// partly exited or entered, as listed in
    /// [`awaitable`](crate::awaitable#cancellation).
    pub fn state(&self) -> &M::State {
        &self.inner.state
    }

    /// Return a mutable reference to the current leaf state.
    ///
    /// While the machine
    /// [is pending](InitializedStateMachine::is_pending), the leaf may be only
    /// partly exited or entered, as listed in
    /// [`awaitable`](crate::awaitable#cancellation).
    ///
    /// Changing the state in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn state_mut(&mut self) -> &mut M::State {
        &mut self.inner.state
    }

    /// Return a reference to the shared storage.
    pub fn inner(&self) -> &M {
        &self.inner.shared_storage
    }

    /// Return a mutable reference to the shared storage.
    ///
    /// Changing the storage in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn inner_mut(&mut self) -> &mut M {
        &mut self.inner.shared_storage
    }
}

impl<M: IntoStateMachine> Deref for InitializedStateMachine<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.inner.shared_storage
    }
}

impl<M> Debug for InitializedStateMachine<M>
where
    M: IntoStateMachine + Debug,
    M::State: Debug,
    M::ExitPoint: Debug,
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InitializedStateMachine")
            .field("shared_storage", &self.inner.shared_storage)
            .field("state", &self.inner.state)
            .field("termination", &self.inner.termination)
            .finish()
    }
}

impl<M> PartialEq for InitializedStateMachine<M>
where
    M: IntoStateMachine + PartialEq,
    M::State: PartialEq,
    M::ExitPoint: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.inner.shared_storage == other.inner.shared_storage
            && self.inner.state == other.inner.state
            && self.inner.termination == other.inner.termination
    }
}

impl<M> Eq for InitializedStateMachine<M>
where
    M: IntoStateMachine + Eq,
    M::State: Eq,
    M::ExitPoint: Eq,
{
}

// MARK: Lazily Initialized Machine

/// An awaitable state machine that runs its initial entry actions on first use.
///
/// [`handle`](StateMachine::handle) and [`step`](StateMachine::step) initialize
/// an uninitialized machine before dispatching, which suits callers that have
/// no natural place for a separate initialization step. Prefer
/// [`UninitializedStateMachine`] and [`InitializedStateMachine`] when the type
/// should record that initialization has happened.
///
/// The machine terminates when an [`Outcome`](crate::Outcome) that targets a
/// [`Target::ExitPoint`](crate::Target::ExitPoint) reaches it, which awaits the
/// exit actions of every active level and then the effect. It also terminates
/// when a handler or an exit point handler at any depth returns
/// [`Target::Terminate`](crate::Target::Terminate), which awaits only the
/// effect and runs no exit action, exit point handler or transition hook. As an
/// exception, an exit point handler that returns it first awaits the exit
/// actions of the levels below its mount node. Entering a top-level final state
/// completes the machine. The machine records how it ended as a
/// [`Termination`](crate::Termination), keeps its last state for inspection and
/// ignores events until [`restart`](StateMachine::restart) is awaited.
///
/// # Cancellation
///
/// The machine records its progress after every completed action, effect and
/// hook of an initialization, a transition or a termination, and after every
/// completed hook and completion function of a completion. If the future of
/// [`init`](StateMachine::init), [`handle`](StateMachine::handle),
/// [`step`](StateMachine::step) or [`restart`](StateMachine::restart) is
/// dropped while it awaits one of them, the next of these calls first
/// completes the interrupted work. The interrupted action, effect, hook or
/// completion function runs again from its start, and every completed one is
/// never repeated. The effect of a transition runs again with the same value,
/// an initial effect is evaluated again, and a completion function runs the
/// code before its interrupted await point a second time. An interrupted
/// initialization counts as begun, so it is completed and never started over.
/// On an initialized machine, `init` completes the interrupted work and does
/// nothing else, so a completed termination leaves the machine terminated.
///
/// [`is_pending`](StateMachine::is_pending) reports whether interrupted work
/// is recorded, and [`resume`](StateMachine::resume) completes it without
/// dispatching an event. The module documentation of
/// [`awaitable`](crate::awaitable#cancellation) lists what
/// [`state`](StateMachine::state) reports while work is pending.
///
/// Dropping the future while the event is being dispatched, that is while a
/// handler or a dispatch hook is awaited, loses the event: nothing is resumed
/// for it.
///
/// # Examples
///
/// ```
/// use core::convert::Infallible;
///
/// use futures::executor::block_on;
/// use sotu::awaitable::{IntoStateMachine, State, StateMachine};
/// use sotu::prelude::*;
///
/// #[derive(Default)]
/// struct Counter {
///     entries: u32,
///     events: u32,
/// }
///
/// enum CounterState {
///     Counting,
/// }
///
/// impl Machine for Counter {
///     type State = CounterState;
///     type ExitPoint = Infallible;
///     type Effect = ();
///     type Mounts = ();
///
///     fn initial() -> StateTarget<Self> {
///         CounterState::Counting.into()
///     }
/// }
///
/// impl From<CounterState> for StateTarget<Counter> {
///     fn from(leaf: CounterState) -> Self {
///         StateTarget::new(leaf)
///     }
/// }
///
/// impl From<CounterState> for Target<Counter> {
///     fn from(leaf: CounterState) -> Self {
///         Target::State(StateTarget::new(leaf))
///     }
/// }
///
/// impl IntoStateMachine for Counter {
///     type Event = ();
///     type Context<'ctx, 'data: 'ctx> = ();
///     type Superstate<'sub> = ();
/// }
///
/// impl State<Counter> for CounterState {
///     async fn call_handler<'ctx, 'data: 'ctx>(
///         &mut self,
///         shared_storage: &mut Counter,
///         _event: &(),
///         _context: &mut (),
///     ) -> Outcome<Counter> {
///         shared_storage.events += 1;
///
///         Outcome::Handled
///     }
///
///     async fn call_entry_action<'ctx, 'data: 'ctx>(
///         &mut self,
///         shared_storage: &mut Counter,
///         _context: &mut (),
///     ) {
///         shared_storage.entries += 1;
///     }
/// }
///
/// block_on(async {
///     let mut machine: StateMachine<Counter> = Counter::default().state_machine();
///
///     assert_eq!(machine.entries, 0);
///
///     machine.handle((), &mut ()).await;
///
///     assert_eq!(machine.entries, 1);
///     assert_eq!(machine.events, 1);
///
///     machine.handle((), &mut ()).await;
///
///     assert_eq!(machine.entries, 1);
///     assert_eq!(machine.events, 2);
/// });
/// ```
pub struct StateMachine<M: IntoStateMachine> {
    inner: Inner<M>,
    /// Whether the initialization has begun, even if it was interrupted.
    initialized: bool,
}

impl<M: IntoStateMachine> StateMachine<M> {
    /// Assemble a machine that has not run any action from recorded parts.
    ///
    /// The parts are not checked against each other, so the machine is only as
    /// consistent as its source.
    #[cfg(feature = "serde")]
    pub(crate) fn from_parts(
        shared_storage: M,
        state: M::State,
        termination: Option<Termination<M::ExitPoint>>,
    ) -> Self {
        Self {
            inner: Inner::from_parts(shared_storage, state, termination),
            initialized: false,
        }
    }

    /// Borrow the shared storage, the leaf state and the termination record.
    ///
    /// Work that an interrupted call left pending is not part of the parts.
    #[cfg(feature = "serde")]
    pub(crate) fn parts(&self) -> (&M, &M::State, Option<&Termination<M::ExitPoint>>) {
        (
            &self.inner.shared_storage,
            &self.inner.state,
            self.inner.termination.as_ref(),
        )
    }

    /// Await the entry actions of every level of the initial state, outermost
    /// first, unless the machine is already initialized.
    ///
    /// Initial effects are awaited as part of this entry: the one of
    /// [`Machine::initial_effect`](crate::Machine::initial_effect) first, and
    /// between the entry actions those of
    /// [`Superstate::initial_effect`](super::Superstate::initial_effect) and of
    /// each mounted machine that is entered through its initial transition. A
    /// deserialized machine runs none.
    ///
    /// On an initialized machine this only completes any interrupted
    /// initialization, transition, completion or termination, and never
    /// restarts a terminated machine. No transition hook fires for the initial
    /// entry, because no source state exists.
    ///
    /// The completion events that the entered configuration raises are
    /// processed before this call returns, including every completion
    /// transition they fire. An initial configuration that completes the root
    /// machine leaves it terminated with
    /// [`Completed`](crate::Termination::Completed). A deserialized machine
    /// runs no completion.
    pub async fn init(&mut self, context: &mut M::Context<'_, '_>) {
        if self.initialized {
            self.inner.drive_pending(context).await;

            return;
        }

        // The first poll of `Inner::init` records the initialization before it
        // first suspends, so a future dropped after that poll leaves a record
        // that the next call completes instead of starting a second
        // initialization.
        self.initialized = true;
        self.inner.init(context).await;
    }

    /// Initialize the machine if needed, complete any interrupted work, then
    /// dispatch `event` along the active path and perform the resulting
    /// transition or termination.
    ///
    /// Returns the [`Termination`](crate::Termination) record if this call's
    /// event terminated the machine, borrowed from the record that
    /// [`termination`](StateMachine::termination) also returns. The record is
    /// [`Exited`](crate::Termination::Exited) with the exit point value after a
    /// root exit point, [`Terminated`](crate::Termination::Terminated) after
    /// [`Target::Terminate`](crate::Target::Terminate), and
    /// [`Completed`](crate::Termination::Completed) when the call entered a
    /// top-level final state, which completes the root machine. Returns `None`
    /// otherwise, in particular on a terminated machine, which does not
    /// dispatch the event at all, and when the call only completed interrupted
    /// work that terminated the machine.
    ///
    /// The completion events of the initialization and of every transition to
    /// a state target are processed before this call returns, together with
    /// those of every completion transition they fire. An initialization during
    /// this call that completes the root machine returns the
    /// [`Completed`](crate::Termination::Completed) record without dispatching
    /// `event`.
    pub async fn handle(
        &mut self,
        event: impl Into<M::Event>,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        let initializes_in_this_call = !self.initialized && self.inner.termination.is_none();

        self.init(context).await;

        // An initialization that completed the root machine is the
        // termination of this call, so the event finds no active state to
        // dispatch to.
        if initializes_in_this_call && self.inner.termination.is_some() {
            return self.inner.termination.as_ref();
        }

        self.inner.handle(event.into(), context).await
    }

    /// Dispatch the unit event `()`, for machines driven by ticks instead of
    /// distinct events.
    ///
    /// Behaves exactly like [`handle`](StateMachine::handle) called with `()`,
    /// including the initialization of an uninitialized machine, the
    /// processing of completion events and the
    /// [`Completed`](crate::Termination::Completed) record returned when the
    /// call completed the root machine.
    pub async fn step(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>>
    where
        M: IntoStateMachine<Event = ()>,
    {
        self.handle((), context).await
    }

    /// Complete any interrupted work, then reset a terminated machine to
    /// [`Machine::initial`](crate::Machine::initial), clear its termination record and await
    /// the initial effects and entry actions again.
    ///
    /// The completion events of the entered configuration are processed before
    /// this call returns, as in [`init`](StateMachine::init).
    ///
    /// Does nothing else on a running machine or on an uninitialized machine.
    /// The shared storage is kept.
    pub async fn restart(&mut self, context: &mut M::Context<'_, '_>) {
        // Only a machine that handled an event can have terminated, so
        // `Inner::restart` already skips an uninitialized machine.
        self.inner.restart(context).await;
    }

    /// Return whether an initialization, transition, completion or termination
    /// that a dropped future interrupted is still incomplete.
    ///
    /// [`resume`](StateMachine::resume), [`init`](StateMachine::init),
    /// [`handle`](StateMachine::handle), [`step`](StateMachine::step) and
    /// [`restart`](StateMachine::restart) complete such work first. Pending
    /// completion work covers the completion hooks and completion functions of
    /// the completion events that a configuration change raised, together with
    /// the completion transitions they fire. A machine with a pending
    /// termination is not yet terminated:
    /// [`is_terminated`](StateMachine::is_terminated) returns `false` until the
    /// termination completes. While work is pending,
    /// [`state`](StateMachine::state) may report a leaf whose levels are only
    /// partly exited or entered, as described in
    /// [`awaitable`](crate::awaitable#cancellation).
    ///
    /// An uninitialized machine is never pending, because only an
    /// initialization that has begun can leave work behind.
    ///
    /// # Examples
    ///
    /// ```
    /// # use core::pin::{Pin, pin};
    /// # use core::task::{Context, Poll, Waker};
    /// #
    /// use futures::executor::block_on;
    /// use sotu::prelude::*;
    /// #
    /// # /// A future that is pending on its first poll and ready afterwards.
    /// # struct PendingOnce(bool);
    /// #
    /// # impl Future for PendingOnce {
    /// #     type Output = ();
    /// #
    /// #     fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
    /// #         if self.0 {
    /// #             return Poll::Ready(());
    /// #         }
    /// #
    /// #         self.0 = true;
    /// #         context.waker().wake_by_ref();
    /// #
    /// #         Poll::Pending
    /// #     }
    /// # }
    /// #
    /// # /// Poll `future` once, assert that it is pending, and drop it.
    /// # fn poll_once_then_drop(future: impl Future) {
    /// #     let mut context = Context::from_waker(Waker::noop());
    /// #
    /// #     assert!(pin!(future).poll(&mut context).is_pending());
    /// # }
    /// #
    /// # #[derive(Default)]
    /// # struct Valve {
    /// #     closings: u32,
    /// # }
    /// #
    /// # #[state_machine(initial = State::open(), awaitable)]
    /// # impl Valve {
    /// #     #[state(exit_action = close)]
    /// #     fn open() -> Outcome<Self> {
    /// #         Transition(State::shut().into(), ())
    /// #     }
    /// #
    /// #     #[state]
    /// #     fn shut() -> Outcome<Self> {
    /// #         Handled
    /// #     }
    /// #
    /// #     #[action]
    /// #     async fn close(&mut self) {
    /// #         PendingOnce(false).await;
    /// #         self.closings += 1;
    /// #     }
    /// # }
    ///
    /// let mut machine = Valve::default().state_machine();
    ///
    /// assert!(!machine.is_pending());
    ///
    /// // The future initializes the machine, dispatches its event and is
    /// // dropped while it awaits the exit action of `open`.
    /// poll_once_then_drop(machine.handle((), &mut ()));
    ///
    /// assert!(machine.is_pending());
    /// assert!(matches!(machine.state(), State::Open {}));
    /// assert_eq!(machine.closings, 0);
    ///
    /// // The next call completes the transition before it dispatches its event.
    /// block_on(machine.handle((), &mut ()));
    ///
    /// assert!(!machine.is_pending());
    /// assert!(matches!(machine.state(), State::Shut {}));
    /// assert_eq!(machine.closings, 1);
    /// ```
    pub fn is_pending(&self) -> bool {
        self.inner.is_pending()
    }

    /// Complete an initialization, transition, completion or termination that a
    /// dropped future interrupted, without dispatching an event.
    ///
    /// Does exactly what [`init`](StateMachine::init),
    /// [`handle`](StateMachine::handle), [`step`](StateMachine::step) and
    /// [`restart`](StateMachine::restart) do first on an initialized machine,
    /// and then returns. Returns the [`Termination`](crate::Termination) record
    /// when the completed work terminated or completed the machine, and `None`
    /// otherwise, including on a machine without pending work and on a
    /// terminated machine. This differs from [`handle`](StateMachine::handle),
    /// which returns `None` after only completing interrupted work that
    /// terminated the machine. Never restarts a terminated machine.
    ///
    /// Never initializes an uninitialized machine: it does nothing there, and
    /// a later [`init`](StateMachine::init), [`handle`](StateMachine::handle) or
    /// [`step`](StateMachine::step) still runs the initial entry. On an
    /// initialized machine it differs from [`init`](StateMachine::init) only in
    /// returning the termination record.
    ///
    /// Dropping the future of `resume` leaves the work pending. A completed
    /// action, effect, hook or completion function never runs again, and the
    /// interrupted one runs again from its start: the effect of a transition
    /// with the same value, and an initial effect evaluated again. See
    /// [`awaitable`](crate::awaitable#cancellation) for what
    /// [`state`](StateMachine::state) reports meanwhile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use core::pin::{Pin, pin};
    /// # use core::task::{Context, Poll, Waker};
    /// #
    /// use futures::executor::block_on;
    /// use sotu::prelude::*;
    /// #
    /// # /// A future that is pending on its first poll and ready afterwards.
    /// # struct PendingOnce(bool);
    /// #
    /// # impl Future for PendingOnce {
    /// #     type Output = ();
    /// #
    /// #     fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
    /// #         if self.0 {
    /// #             return Poll::Ready(());
    /// #         }
    /// #
    /// #         self.0 = true;
    /// #         context.waker().wake_by_ref();
    /// #
    /// #         Poll::Pending
    /// #     }
    /// # }
    /// #
    /// # /// Poll `future` once, assert that it is pending, and drop it.
    /// # fn poll_once_then_drop(future: impl Future) {
    /// #     let mut context = Context::from_waker(Waker::noop());
    /// #
    /// #     assert!(pin!(future).poll(&mut context).is_pending());
    /// # }
    /// #
    /// # #[derive(Default)]
    /// # struct Valve {
    /// #     closings: u32,
    /// # }
    /// #
    /// # #[state_machine(initial = State::open(), awaitable)]
    /// # impl Valve {
    /// #     #[state(exit_action = close)]
    /// #     fn open() -> Outcome<Self> {
    /// #         Transition(State::shut().into(), ())
    /// #     }
    /// #
    /// #     #[state]
    /// #     fn shut() -> Outcome<Self> {
    /// #         Handled
    /// #     }
    /// #
    /// #     #[action]
    /// #     async fn close(&mut self) {
    /// #         PendingOnce(false).await;
    /// #         self.closings += 1;
    /// #     }
    /// # }
    /// #
    /// let mut machine = Valve::default().state_machine();
    ///
    /// // Nothing is pending, and the machine stays uninitialized.
    /// assert_eq!(block_on(machine.resume(&mut ())), None);
    /// assert!(!machine.is_pending());
    ///
    /// // The future initializes the machine, dispatches its event and is
    /// // dropped while it awaits the exit action of `open`.
    /// poll_once_then_drop(machine.handle((), &mut ()));
    ///
    /// assert!(machine.is_pending());
    ///
    /// // The transition completes, and no event is dispatched.
    /// assert_eq!(block_on(machine.resume(&mut ())), None);
    ///
    /// assert!(!machine.is_pending());
    /// assert!(matches!(machine.state(), State::Shut {}));
    /// assert_eq!(machine.closings, 1);
    /// ```
    pub async fn resume(
        &mut self,
        context: &mut M::Context<'_, '_>,
    ) -> Option<&Termination<M::ExitPoint>> {
        // An uninitialized machine holds no pending record, so driving the
        // record leaves `initialized` correct without consulting it.
        self.inner.resume(context).await
    }

    /// Return whether the machine has terminated.
    pub fn is_terminated(&self) -> bool {
        self.inner.termination.is_some()
    }

    /// Return the termination record of a terminated machine, or `None` while
    /// it runs.
    pub fn termination(&self) -> Option<&Termination<M::ExitPoint>> {
        self.inner.termination.as_ref()
    }

    /// Consume the machine and return its termination record, or `None` if it
    /// has not terminated.
    pub fn into_termination(self) -> Option<Termination<M::ExitPoint>> {
        self.inner.termination
    }

    /// Return a reference to the current leaf state.
    ///
    /// On a terminated machine this is the last active state.
    ///
    /// While the machine [is pending](StateMachine::is_pending), the leaf may
    /// be only partly exited or entered, as listed in
    /// [`awaitable`](crate::awaitable#cancellation).
    pub fn state(&self) -> &M::State {
        &self.inner.state
    }

    /// Return a mutable reference to the current leaf state.
    ///
    /// While the machine [is pending](StateMachine::is_pending), the leaf may
    /// be only partly exited or entered, as listed in
    /// [`awaitable`](crate::awaitable#cancellation).
    ///
    /// Changing the state in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn state_mut(&mut self) -> &mut M::State {
        &mut self.inner.state
    }

    /// Return a reference to the shared storage.
    pub fn inner(&self) -> &M {
        &self.inner.shared_storage
    }

    /// Return a mutable reference to the shared storage.
    ///
    /// Changing the storage in a way that violates the invariants of the
    /// hierarchy, for example by emptying an active instance field, is a logic
    /// error. It is not undefined behavior.
    pub fn inner_mut(&mut self) -> &mut M {
        &mut self.inner.shared_storage
    }
}

impl<M: IntoStateMachine> Deref for StateMachine<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.inner.shared_storage
    }
}

impl<M: IntoStateMachine> From<UninitializedStateMachine<M>> for StateMachine<M> {
    /// Convert into a machine that still initializes itself on first use.
    fn from(machine: UninitializedStateMachine<M>) -> Self {
        Self {
            inner: machine.inner,
            initialized: false,
        }
    }
}

impl<M: IntoStateMachine> From<InitializedStateMachine<M>> for StateMachine<M> {
    /// Convert into a machine that does not run the initial entry actions
    /// again.
    ///
    /// Work that a dropped future of the initialized machine left interrupted
    /// stays recorded and is completed by the next call.
    fn from(machine: InitializedStateMachine<M>) -> Self {
        Self {
            inner: machine.inner,
            initialized: true,
        }
    }
}

impl<M: IntoStateMachine + Default> Default for StateMachine<M> {
    /// Return an uninitialized machine holding the default shared storage.
    fn default() -> Self {
        M::default().state_machine()
    }
}

impl<M> Debug for StateMachine<M>
where
    M: IntoStateMachine + Debug,
    M::State: Debug,
    M::ExitPoint: Debug,
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StateMachine")
            .field("shared_storage", &self.inner.shared_storage)
            .field("state", &self.inner.state)
            .field("termination", &self.inner.termination)
            .field("initialized", &self.initialized)
            .finish()
    }
}

impl<M> PartialEq for StateMachine<M>
where
    M: IntoStateMachine + PartialEq,
    M::State: PartialEq,
    M::ExitPoint: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.inner.shared_storage == other.inner.shared_storage
            && self.inner.state == other.inner.state
            && self.inner.termination == other.inner.termination
            && self.initialized == other.initialized
    }
}

impl<M> Eq for StateMachine<M>
where
    M: IntoStateMachine + Eq,
    M::State: Eq,
    M::ExitPoint: Eq,
{
}
