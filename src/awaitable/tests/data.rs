//! Tests of the data that a simple state holds in its variant.
//!
//! The machine in this file has two states. `Idle` holds no data. `Counting`
//! holds a [`Counter`], whose destructor appends the record [`Record::Dropped`]
//! to the log that every behavior of the machine writes to. The log therefore
//! shows the moment at which the data dies, relative to the behaviors.

use core::cell::RefCell;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use super::{StateMachine, Uninitialized};
use crate::awaitable::Behavior;
use crate::awaitable::tests::pending::suspend;
use crate::{
    Failed, Failure, Machine, Never, Outcome, Response, StateKind, StateNode, Target, Termination,
};

type Log = Rc<RefCell<Vec<Record>>>;

/// One call of a behavior or one drop of data, with the value of the counter
/// that the call saw.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Record {
    Entry(u32),
    Event(u32),
    Completion(u32),
    Exit(u32),
    Effect,
    Recovery,
    Dropped(u32),
}

/// The data of the state `Counting`.
struct Counter {
    value: u32,
    log: Log,
}

impl Counter {
    fn new(value: u32, log: &Log) -> Self {
        Self {
            value,
            log: Rc::clone(log),
        }
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        self.log.borrow_mut().push(Record::Dropped(self.value));
    }
}

enum Phase {
    Idle,
    Counting(Counter),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Input {
    /// Moves `Idle` to `Counting` with a counter that starts at the value.
    Start(u32),
    /// Adds one to the counter and consumes the event.
    Increment,
    /// Moves `Counting` to `Idle` with an effect.
    Stop,
    /// Moves `Counting` to `Counting` with a counter that starts at the value.
    Restart(u32),
    /// Moves `Counting` to an exit point with an effect.
    Quit,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Moved;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Left;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Refused;

struct Tally {
    log: Log,
    refuse_exit: bool,

    /// The value of the counter in the recovery target, or `None` if the
    /// machine has no recovery function.
    recovery_value: Option<u32>,
}

impl Machine for Tally {
    type State = Phase;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Moved;
    type Error = Refused;
    type EntryPoint = Never;
    type ExitPoint = Left;

    fn initial() -> Target<Self> {
        Target::state(Phase::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

impl StateNode<Tally> for Phase {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl Behavior for Tally {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        suspend().await;

        let outcome = match (state, *event) {
            (Phase::Idle, Input::Start(value)) => Outcome::Transition(Target::state(
                Phase::Counting(Counter::new(value, &self.log)),
            )),
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Increment => {
                        counter.value += 1;

                        Outcome::Handled
                    }
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle).with(Moved)),
                    Input::Restart(value) => Outcome::Transition(
                        Target::state(Phase::Counting(Counter::new(value, &self.log))).with(Moved),
                    ),
                    Input::Quit => Outcome::Transition(Target::exit(Left).with(Moved)),
                    Input::Start(_) => Outcome::Unhandled,
                }
            }
            (Phase::Idle, _) => Outcome::Unhandled,
        };

        Ok(outcome)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        composite: Never,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        match composite {}
    }

    async fn state_entry<'ctx, 'data: 'ctx>(&mut self, state: &mut Phase, _context: &mut Self::Context<'ctx, 'data>) -> Result<(), Refused> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(&mut self, state: &mut Phase, _context: &mut Self::Context<'ctx, 'data>) -> Result<(), Refused> {
        suspend().await;

        let Phase::Counting(counter) = state else {
            return Ok(());
        };

        self.log.borrow_mut().push(Record::Exit(counter.value));

        match self.refuse_exit {
            true => Err(Refused),
            false => Ok(()),
        }
    }

    async fn state_completion<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Refused> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log
                .borrow_mut()
                .push(Record::Completion(counter.value));
        }

        Ok(Outcome::Unhandled)
    }

    async fn effect<'ctx, 'data: 'ctx>(&mut self, _effect: Moved, _context: &mut Self::Context<'ctx, 'data>) -> Result<(), Refused> {
        suspend().await;
        self.log.borrow_mut().push(Record::Effect);

        Ok(())
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        choice: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Refused> {
        match choice {}
    }

    async fn recovery<'ctx, 'data: 'ctx>(&mut self, _error: &Refused, _context: &mut Self::Context<'ctx, 'data>) -> Option<Target<Self>> {
        let value = self.recovery_value?;

        self.log.borrow_mut().push(Record::Recovery);
        suspend().await;

        Some(Target::state(Phase::Counting(Counter::new(
            value, &self.log,
        ))))
    }
}

/// Returns a machine in `Idle` and its log. The exit behavior of `Counting`
/// fails if `refuse_exit` is `true`.
fn idle(refuse_exit: bool) -> (StateMachine<Tally>, Log) {
    idle_recovering(refuse_exit, None)
}

/// Returns a machine in `Idle` and its log. The recovery function enters
/// `Counting` with a counter that starts at `recovery_value`, if this is
/// `Some`.
fn idle_recovering(refuse_exit: bool, recovery_value: Option<u32>) -> (StateMachine<Tally>, Log) {
    let log = Log::default();
    let tally = Tally {
        log: Rc::clone(&log),
        refuse_exit,
        recovery_value,
    };
    let Ok(machine) = Uninitialized::new(tally).try_init(&mut ()) else {
        panic!("the initial transition of the machine cannot fail");
    };

    (machine, log)
}

/// Returns a machine in `Counting` with a counter that starts at `value`, and
/// its log. The log is empty.
fn counting(value: u32, refuse_exit: bool) -> (StateMachine<Tally>, Log) {
    counting_recovering(value, refuse_exit, None)
}

/// Returns a machine in `Counting` like [`counting`], with the recovery
/// function of [`idle_recovering`].
fn counting_recovering(
    value: u32,
    refuse_exit: bool,
    recovery_value: Option<u32>,
) -> (StateMachine<Tally>, Log) {
    let (mut machine, log) = idle_recovering(refuse_exit, recovery_value);
    let started = machine.handle(Input::Start(value), &mut ());

    assert!(matches!(started, Ok(Response::Transitioned)), "{started:?}");

    log.borrow_mut().clear();

    (machine, log)
}

/// Returns the value of the counter of the active state.
fn counter_value(machine: &StateMachine<Tally>) -> Option<u32> {
    match machine.state() {
        Some(Phase::Counting(counter)) => Some(counter.value),
        Some(Phase::Idle) | None => None,
    }
}

// MARK: Visibility of the data

// sotu[verify state.data]
// uml[verify sm.entry.membership-before-behaviors]
#[test]
fn data_of_the_target_is_visible_to_the_entry_behavior_and_the_completion_function() {
    let (mut machine, log) = idle(false);

    let response = machine.handle(Input::Start(5), &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(*log.borrow(), vec![Record::Entry(5), Record::Completion(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data]
// uml[verify sm.entry.left-after-exit-behavior]
#[test]
fn changes_of_a_handler_persist_across_internal_transitions_and_reach_the_exit_behavior() {
    let (mut machine, log) = counting(5, false);

    let first = machine.handle(Input::Increment, &mut ());
    let second = machine.handle(Input::Increment, &mut ());

    assert!(matches!(first, Ok(Response::Consumed)), "{first:?}");
    assert!(matches!(second, Ok(Response::Consumed)), "{second:?}");
    assert_eq!(counter_value(&machine), Some(7));

    let third = machine.handle(Input::Stop, &mut ());

    assert!(matches!(third, Ok(Response::Transitioned)), "{third:?}");
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Event(6),
            Record::Event(7),
            Record::Exit(7),
            Record::Dropped(7),
            Record::Effect,
        ]
    );
}

// MARK: Drop of the data

// sotu[verify state.data]
// uml[verify sm.entry.left-after-exit-behavior]
#[test]
fn data_is_dropped_after_the_exit_behavior_and_before_the_effect() {
    let (mut machine, log) = counting(3, false);

    let response = machine.handle(Input::Stop, &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(3),
            Record::Exit(3),
            Record::Dropped(3),
            Record::Effect,
        ]
    );
    assert!(matches!(machine.state(), Some(Phase::Idle)));
}

// sotu[verify state.data]
// uml[verify sm.entry.left-after-exit-behavior]
#[test]
fn self_transition_replaces_the_data_after_the_exit_behavior_of_the_old_data() {
    let (mut machine, log) = counting(5, false);

    let response = machine.handle(Input::Restart(8), &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Dropped(5),
            Record::Effect,
            Record::Entry(8),
            Record::Completion(8),
        ]
    );
    assert_eq!(counter_value(&machine), Some(8));
}

// sotu[verify state.data]
// sotu[verify root.exit-point]
#[test]
fn transition_to_an_exit_point_drops_the_data_before_the_effect() {
    let (mut machine, log) = counting(4, false);

    let response = machine.handle(Input::Quit, &mut ());

    assert!(matches!(response, Ok(Response::Terminated)), "{response:?}");
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(4),
            Record::Exit(4),
            Record::Dropped(4),
            Record::Effect,
        ]
    );
    assert!(
        matches!(machine.termination(), Some(Termination::Exited(Left))),
        "{:?}",
        machine.termination()
    );
}

// sotu[verify state.data]
// sotu[verify error.execution]
#[test]
fn failing_exit_behavior_drops_the_data_and_leaves_no_configuration() {
    let (mut machine, log) = counting(6, true);

    let result = machine.handle(Input::Stop, &mut ());

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Refused,
            recovered: false,
        }
    );
    assert_eq!(
        *log.borrow(),
        vec![Record::Event(6), Record::Exit(6), Record::Dropped(6)]
    );
    assert!(machine.is_poisoned());
}

// MARK: Data and recovery

// sotu[verify state.data]
// sotu[verify error.recovery]
#[test]
fn recovery_drops_the_data_of_the_abandoned_state_and_enters_the_target_with_new_data() {
    let (mut machine, log) = counting_recovering(6, true, Some(100));

    let result = machine.handle(Input::Stop, &mut ());

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Refused,
            recovered: true,
        }
    );
    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(6),
            Record::Exit(6),
            Record::Recovery,
            Record::Dropped(6),
            Record::Entry(100),
            Record::Completion(100),
        ]
    );
    assert_eq!(counter_value(&machine), Some(100));

    // The machine handles the next event with the data of the recovery target.
    log.borrow_mut().clear();
    let response = machine.handle(Input::Increment, &mut ());

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(*log.borrow(), vec![Record::Event(100)]);
    assert_eq!(counter_value(&machine), Some(101));
}
