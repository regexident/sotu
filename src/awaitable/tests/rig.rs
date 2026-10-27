//! A hand-written machine whose behaviors append one entry each to a trace in
//! the context.
//!
//! The hierarchy is the same for every scenario:
//!
//! ```plain
//! top region
//!   Idle
//!   Done (final)
//!   Docked (submachine)
//!   Outer (composite)
//!     Inner (composite)
//!       Deep
//!       Beside
//!       Over (final)
//!     Shallow
//!   Side (composite)
//!     Aux
//!     Finished (final)
//! ```
//!
//! The initial target of the machine is the only part that differs between
//! scenarios. A scenario is a type that implements [`Scenario`]. The initial
//! transition of `Outer` carries the effect `OuterInitial` and goes to `Inner`.
//! The initial transition of `Inner` carries the effect `InnerInitial` and
//! goes to `Deep`. The initial transition of `Side` goes to `Aux` and has no
//! effect.
//!
//! Each composite state has a history kind and a default history target that
//! its scenario gives. The default is shallow history without a default
//! history target. The store keeps one record for each composite state, and it
//! appends each record to a log that [`take_records`] returns, so that a test
//! sees which composite states recorded which leaf.
//!
//! An event is a script: it lists the answer of each state that answers. Each
//! state that the script does not list answers `Unhandled`. Each handler
//! appends its call to the trace before it answers.
//!
//! Each behavior call suspends as often as the test asks, after it appended
//! its call to the trace. The number of suspensions is a property of the
//! thread that runs the test, see [`super::pending`].

use core::cell::RefCell;
use core::marker::PhantomData;
use std::vec::Vec;

use super::pending::suspend;
use crate::awaitable::Behavior;
use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, Outcome, StateKind, StateNode, Target,
};

/// One call of a behavior of the machine.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Call {
    Effect(Effect),
    CompositeEntry(Composite),
    StateEntry(State),
    CompositeExit(Composite),
    StateExit(State),
    CompositeEvent(Composite),
    StateEvent(State),
    CompositeCompletion(Composite),
    StateCompletion(State),
    Choice(Choice),
    Recovery,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum State {
    Idle,
    Deep,
    Beside,
    Over,
    Shallow,
    Aux,
    Finished,
    Done,
    Docked,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Composite {
    Outer,
    Inner,
    Side,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Effect {
    Start,
    OuterInitial,
    InnerInitial,
    Taken,
    Chosen,
    Chained,
}

/// The choices of the machine. `Pick` and `Then` are in the top region,
/// `InInner` is in `Inner` and `InOuter` is in `Outer`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Choice {
    Pick,
    Then,
    InInner,
    InOuter,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum ExitPoint {
    Leave,
}

/// A state that answers an event.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Node {
    State(State),
    Composite(Composite),
}

/// The vertex that a transition of an event goes to.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Destination {
    State(State),
    Composite(Composite),
    History(Composite),
    Choice(Choice),
    Exit,
    Terminate,
    EntryPoint,
}

/// The answer of a state to an event.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Answer {
    Unhandled,
    Handled,
    Defer,
    Transition(Destination, Option<Effect>),
    LocalTransition(Destination, Option<Effect>),
}

/// An event: the answers of the states that answer it.
///
/// The type is neither `Clone` nor `Copy`, because the engine must give an event
/// back by value and must never need a copy of it.
#[derive(Eq, PartialEq, Debug)]
pub(super) struct Event(Vec<(Node, Answer)>);

impl<const N: usize> From<[(Node, Answer); N]> for Event {
    fn from(script: [(Node, Answer); N]) -> Self {
        Self(Vec::from(script))
    }
}

impl Event {
    /// Returns the outcome that `node` gives for this event.
    fn outcome<S: Scenario, E: RigError>(&self, node: Node) -> Outcome<Rig<S, E>> {
        self.0
            .iter()
            .find(|(answering, _)| *answering == node)
            .map_or(Outcome::Unhandled, |(_, answer)| answer.outcome())
    }
}

impl Answer {
    /// Returns the outcome that this answer stands for.
    fn outcome<S: Scenario, E: RigError>(self) -> Outcome<Rig<S, E>> {
        match self {
            Self::Unhandled => Outcome::Unhandled,
            Self::Handled => Outcome::Handled,
            Self::Defer => Outcome::Defer,
            Self::Transition(destination, effect) => {
                let target = destination.target();

                match effect {
                    Some(effect) => Outcome::Transition(target.with(effect)),
                    None => Outcome::Transition(target),
                }
            }
            Self::LocalTransition(destination, effect) => {
                let target = destination.target();

                match effect {
                    Some(effect) => Outcome::LocalTransition(target.with(effect)),
                    None => Outcome::LocalTransition(target),
                }
            }
        }
    }
}

impl Destination {
    /// Returns the target that names this destination.
    fn target<S: Scenario, E: RigError>(self) -> Target<Rig<S, E>> {
        match self {
            Self::State(state) => Target::state(state),
            Self::Composite(composite) => Target::composite(composite),
            Self::History(composite) => Target::history(composite),
            Self::Choice(choice) => Target::choice(choice),
            Self::Exit => Target::exit(ExitPoint::Leave),
            Self::Terminate => Target::terminate(),
            Self::EntryPoint => Target::submachine(()),
        }
    }
}

/// The error of a machine that can fail: the call that failed.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) struct Fault(pub(super) Call);

/// An error type that a call of the machine can turn into.
pub(super) trait RigError: Sized {
    /// Returns the error for a failed `call`, or `None` if the type has no
    /// value.
    fn raised(call: Call) -> Option<Self>;

    /// Returns the call that failed with this error.
    fn call(&self) -> Call;
}

impl RigError for Never {
    fn raised(_call: Call) -> Option<Self> {
        None
    }

    fn call(&self) -> Call {
        match *self {}
    }
}

impl RigError for Fault {
    fn raised(call: Call) -> Option<Self> {
        Some(Self(call))
    }

    fn call(&self) -> Call {
        self.0
    }
}

/// The initial target of a machine and thus the scenario that a test runs.
pub(super) trait Scenario: Sized {
    fn initial<E: RigError>() -> Target<Rig<Self, E>>;

    /// Returns the answer of the completion function of `node`, or `None` if
    /// the node has no completion function. The machine records a call of a
    /// completion function only for a node that has one.
    fn completion(_node: Node) -> Option<Answer> {
        None
    }

    /// Returns the initial target of `composite` in place of the one that the
    /// hierarchy gives it, or `None` to keep the default.
    fn composite_initial<E: RigError>(_composite: Composite) -> Option<Target<Rig<Self, E>>> {
        None
    }

    /// Returns the target that the choice function of `choice` returns.
    /// `performed` is the last effect that the machine ran, which is the data
    /// that the function reads. A scenario that reaches a choice defines it.
    fn choice<E: RigError>(choice: Choice, _performed: Option<Effect>) -> Target<Rig<Self, E>> {
        panic!("the scenario does not define the choice {choice:?}");
    }

    /// Returns the target that the recovery function names, or `None` if the
    /// machine has no recovery function. The machine records a call of the
    /// recovery function only for a scenario that names a target.
    fn recovery<E: RigError>() -> Option<Target<Rig<Self, E>>> {
        None
    }

    /// Returns the history kind of `composite`, or `None` if it has no history.
    fn history(_composite: Composite) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    /// Returns the default history target of `composite`, or `None` if it has
    /// none.
    fn history_default<E: RigError>(_composite: Composite) -> Option<Target<Rig<Self, E>>> {
        None
    }
}

std::thread_local! {
    /// The records that the stores of the machines of this thread made. A test
    /// runs on one thread, and it clears the log before it starts a machine.
    static RECORDS: RefCell<Vec<(Composite, State)>> = const { RefCell::new(Vec::new()) };
}

/// Returns the records that the stores of this thread made since the last
/// call, oldest first, and clears the log.
pub(super) fn take_records() -> Vec<(Composite, State)> {
    RECORDS.with(|records| core::mem::take(&mut *records.borrow_mut()))
}

/// The history of the machine: one slot for each composite state.
#[derive(Default)]
pub(super) struct Slots {
    outer: Option<State>,
    inner: Option<State>,
    side: Option<State>,
}

impl Slots {
    fn slot(&mut self, composite: Composite) -> &mut Option<State> {
        match composite {
            Composite::Outer => &mut self.outer,
            Composite::Inner => &mut self.inner,
            Composite::Side => &mut self.side,
        }
    }
}

impl<S: Scenario, E: RigError> HistoryStore<Rig<S, E>> for Slots {
    fn record(&mut self, composite: Composite, state: &State) {
        *self.slot(composite) = Some(*state);
        RECORDS.with(|records| records.borrow_mut().push((composite, *state)));
    }

    fn take(&mut self, composite: Composite) -> Option<State> {
        self.slot(composite).take()
    }
}

pub(super) struct Rig<S, E> {
    fail_on: Option<Call>,
    also_fail_on: Option<Call>,
    recovered_from: Option<Call>,
    /// The last effect that ran. The choice functions read it.
    performed: Option<Effect>,
    marker: PhantomData<(S, E)>,
}

impl<S, E> Rig<S, E> {
    /// Returns a machine whose behaviors never fail.
    pub(super) const fn new() -> Self {
        Self {
            fail_on: None,
            also_fail_on: None,
            recovered_from: None,
            performed: None,
            marker: PhantomData,
        }
    }

    /// Returns a machine in which each matching call returns an error.
    pub(super) fn failing_on(call: Call) -> Self {
        Self {
            fail_on: Some(call),
            also_fail_on: None,
            recovered_from: None,
            performed: None,
            marker: PhantomData,
        }
    }

    /// Returns the machine, set to fail on `call` as well. A test uses this to
    /// make a call fail that runs after the first failure, such as a call of
    /// the recovery target.
    pub(super) fn and_on(mut self, call: Call) -> Self {
        self.also_fail_on = Some(call);

        self
    }
}

impl<S: Scenario, E: RigError> Rig<S, E> {
    /// Returns the call that the machine fails on, if it is set to fail.
    pub(super) fn armed(&self) -> Option<Call> {
        self.fail_on
    }

    /// Returns the call that failed with the error that the recovery function
    /// received last, or `None` if the function did not run.
    pub(super) fn recovered_from(&self) -> Option<Call> {
        self.recovered_from
    }

    /// Makes the machine fail on `call`.
    pub(super) fn arm(&mut self, call: Call) {
        self.fail_on = Some(call);
    }

    /// Makes the machine fail on no call.
    pub(super) fn disarm(&mut self) {
        self.fail_on = None;
        self.also_fail_on = None;
    }

    /// Appends `call` to the trace, suspends as often as the test asks, and
    /// then fails if the machine is set to fail on `call`.
    ///
    /// The call is in the trace before the suspension, so a behavior that
    /// suspends several times appears once. The failure comes after the
    /// suspension, so a behavior can suspend before it fails.
    async fn record(&self, trace: &mut Vec<Call>, call: Call) -> Result<(), E> {
        trace.push(call);
        suspend().await;

        match self.fail_on == Some(call) || self.also_fail_on == Some(call) {
            true => E::raised(call).map_or(Ok(()), Err),
            false => Ok(()),
        }
    }
}

impl<S: Scenario, E: RigError> Machine for Rig<S, E> {
    type State = State;
    type CompositeState = Composite;
    type Choice = Choice;
    type SubmachineEntry = ();
    type History = Slots;
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Vec<Call>;
    type Effect = Effect;
    type Error = E;
    type EntryPoint = Never;
    type ExitPoint = ExitPoint;

    fn initial() -> Target<Self> {
        S::initial()
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Choice) -> Option<Composite> {
        match choice {
            Choice::Pick | Choice::Then => None,
            Choice::InInner => Some(Composite::Inner),
            Choice::InOuter => Some(Composite::Outer),
        }
    }
}

impl<S: Scenario, E: RigError> StateNode<Rig<S, E>> for State {
    fn parent(&self) -> Option<Composite> {
        match self {
            Self::Idle | Self::Done | Self::Docked => None,
            Self::Deep | Self::Beside | Self::Over => Some(Composite::Inner),
            Self::Shallow => Some(Composite::Outer),
            Self::Aux | Self::Finished => Some(Composite::Side),
        }
    }

    fn kind(&self) -> StateKind {
        match self {
            Self::Idle | Self::Deep | Self::Beside | Self::Shallow | Self::Aux => StateKind::Simple,
            Self::Done | Self::Finished | Self::Over => StateKind::Final,
            Self::Docked => StateKind::Submachine,
        }
    }
}

impl<S: Scenario, E: RigError> CompositeNode<Rig<S, E>> for Composite {
    fn parent(self) -> Option<Self> {
        match self {
            Self::Outer | Self::Side => None,
            Self::Inner => Some(Self::Outer),
        }
    }

    fn initial(self) -> Target<Rig<S, E>> {
        if let Some(target) = S::composite_initial::<E>(self) {
            return target;
        }

        match self {
            Self::Outer => Target::composite(Self::Inner).with(Effect::OuterInitial),
            Self::Inner => Target::state(State::Deep).with(Effect::InnerInitial),
            Self::Side => Target::state(State::Aux),
        }
    }

    fn history(self) -> Option<HistoryKind> {
        S::history(self)
    }

    fn history_default(self) -> Option<Target<Rig<S, E>>> {
        S::history_default::<E>(self)
    }
}

impl<S: Scenario, E: RigError> Behavior for Rig<S, E> {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        self.record(context, Call::StateEvent(*state)).await?;

        Ok(event.outcome(Node::State(*state)))
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        event: &Event,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        self.record(context, Call::CompositeEvent(composite))
            .await?;

        Ok(event.outcome(Node::Composite(composite)))
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        self.record(context, Call::StateExit(*state)).await
    }

    async fn composite_exit<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        self.record(context, Call::CompositeExit(composite)).await
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        self.record(context, Call::StateEntry(*state)).await
    }

    async fn composite_entry<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        self.record(context, Call::CompositeEntry(composite)).await
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut State,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::State(*state)) else {
            return Ok(Outcome::Unhandled);
        };

        self.record(context, Call::StateCompletion(*state)).await?;

        Ok(answer.outcome())
    }

    async fn composite_completion<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Composite,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, E> {
        let Some(answer) = S::completion(Node::Composite(composite)) else {
            return Ok(Outcome::Unhandled);
        };

        self.record(context, Call::CompositeCompletion(composite))
            .await?;

        Ok(answer.outcome())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Effect,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), E> {
        self.record(context, Call::Effect(effect)).await?;
        self.performed = Some(effect);

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Choice,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, E> {
        self.record(context, Call::Choice(choice)).await?;

        Ok(S::choice(choice, self.performed))
    }

    async fn recovery<'ctx, 'data: 'ctx>(
        &mut self,
        error: &E,
        context: &mut Self::Context<'ctx, 'data>,
    ) -> Option<Target<Self>> {
        let target = S::recovery::<E>()?;

        context.push(Call::Recovery);
        suspend().await;
        self.recovered_from = Some(error.call());

        Some(target)
    }
}

// MARK: Scenarios

/// The initial target is `Outer`, which enters `Inner` and then `Deep` by
/// default.
pub(super) struct ToOuter;

impl Scenario for ToOuter {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::composite(Composite::Outer).with(Effect::Start)
    }
}

/// The initial target is the nested leaf `Deep`.
pub(super) struct ToDeep;

impl Scenario for ToDeep {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Deep).with(Effect::Start)
    }
}

/// The initial target is the leaf `Shallow` and has no effect.
pub(super) struct ToShallow;

impl Scenario for ToShallow {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Shallow)
    }
}

/// The initial target is the leaf `Beside` and has no effect.
pub(super) struct ToBeside;

impl Scenario for ToBeside {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Beside)
    }
}

/// The initial target is the final state `Finished` in `Side`.
pub(super) struct ToFinished;

impl Scenario for ToFinished {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Finished)
    }
}

/// The initial target is the leaf `Idle` and has no effect.
pub(super) struct ToIdle;

impl Scenario for ToIdle {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }
}

/// The initial target is the final state `Done`.
pub(super) struct ToDone;

impl Scenario for ToDone {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Done).with(Effect::Start)
    }
}

/// The initial target is the history of `Outer`.
pub(super) struct ToHistory;

impl Scenario for ToHistory {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::history(Composite::Outer).with(Effect::Start)
    }
}

/// The initial target is the submachine state `Docked`.
pub(super) struct ToDocked;

impl Scenario for ToDocked {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Docked).with(Effect::Start)
    }
}

/// The initial target is an entry point of a submachine state.
pub(super) struct ToEntryPoint;

impl Scenario for ToEntryPoint {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::submachine(()).with(Effect::Start)
    }
}

/// The initial target is a choice. The choice function returns `Idle` if it
/// sees the effect of the initial target, and `Done` otherwise.
pub(super) struct ToChoice;

impl Scenario for ToChoice {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::choice(Choice::Pick).with(Effect::Start)
    }

    fn choice<E: RigError>(_choice: Choice, performed: Option<Effect>) -> Target<Rig<Self, E>> {
        match performed {
            Some(Effect::Start) => Target::state(State::Idle).with(Effect::Chosen),
            _ => Target::state(State::Done).with(Effect::Chosen),
        }
    }
}

/// The initial target is an exit point.
pub(super) struct ToExit;

impl Scenario for ToExit {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::exit(ExitPoint::Leave).with(Effect::Start)
    }
}

/// The initial target is the terminate pseudostate.
pub(super) struct ToTerminate;

impl Scenario for ToTerminate {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::terminate().with(Effect::Start)
    }
}
