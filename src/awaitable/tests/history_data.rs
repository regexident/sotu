//! Tests of the data of a simple state in the history of a composite state.
//!
//! The machine in this file has the composite state `Shelf`, which records
//! shallow history. The simple state `Counting` holds a [`Counter`]. The
//! destructor of the counter appends the record [`Record::Dropped`] to the log
//! that every behavior of the machine writes to. The log shows when the data
//! of a recorded state dies, relative to the behaviors.
//!
//! The history store of the machine clones the state that it records. The
//! engine hands the store a reference, so the store decides how to keep the
//! state.

use core::cell::RefCell;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use super::{StateMachine, Uninitialized};
use crate::awaitable::Behavior;
use crate::awaitable::tests::pending::suspend;
use crate::{
    CompositeNode, HistoryKind, HistoryStore, Machine, Never, Outcome, Response, StateKind,
    StateNode, Target,
};

type Log = Rc<RefCell<Vec<Record>>>;

/// One call of a behavior or one drop of data, with the value of the counter
/// that the call saw.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Record {
    Entry(u32),
    Event(u32),
    Exit(u32),
    Dropped(u32),

    /// The call of the choice function, which sees no counter.
    Choice,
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

impl Clone for Counter {
    fn clone(&self) -> Self {
        Self::new(self.value, &self.log)
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        self.log.borrow_mut().push(Record::Dropped(self.value));
    }
}

/// `Idle` is in the top region. `Resting` and `Counting` are in `Shelf`.
#[derive(Clone)]
enum Phase {
    Idle,
    Resting,
    Counting(Counter),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Shelf;

/// The choice in `Shelf`, which goes to `Idle`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Leave;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Input {
    /// Moves `Idle` to `Counting` with a counter that starts at the value.
    Start(u32),
    /// Adds one to the counter and consumes the event.
    Increment,
    /// Moves `Counting` to `Idle`.
    Stop,
    /// Moves `Counting` to the choice `Leave`, which goes to `Idle`.
    Through,
    /// Moves `Idle` to the history of `Shelf`.
    Resume,
}

/// The store of the history of `Shelf`, with one slot.
#[derive(Default)]
struct Shelves {
    slot: Option<Phase>,
}

impl HistoryStore<Ledger> for Shelves {
    fn record(&mut self, _composite: Shelf, state: &Phase) {
        self.slot = Some(state.clone());
    }

    fn take(&mut self, _composite: Shelf) -> Option<Phase> {
        self.slot.take()
    }
}

struct Ledger {
    log: Log,

    /// The value that the exit behavior of `Counting` adds to the counter.
    exit_adds: u32,
}

impl Machine for Ledger {
    type State = Phase;
    type CompositeState = Shelf;
    type Choice = Leave;
    type SubmachineEntry = Never;
    type History = Shelves;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Phase::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(_choice: &Leave) -> Option<Shelf> {
        Some(Shelf)
    }
}

impl StateNode<Ledger> for Phase {
    fn parent(&self) -> Option<Shelf> {
        match self {
            Self::Idle => None,
            Self::Resting | Self::Counting(_) => Some(Shelf),
        }
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

impl CompositeNode<Ledger> for Shelf {
    fn parent(self) -> Option<Self> {
        None
    }

    fn initial(self) -> Target<Ledger> {
        Target::state(Phase::Resting)
    }

    fn history(self) -> Option<HistoryKind> {
        Some(HistoryKind::Shallow)
    }

    fn history_default(self) -> Option<Target<Ledger>> {
        None
    }
}

impl Behavior for Ledger {
    async fn state_event<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

        let outcome = match (state, *event) {
            (Phase::Idle, Input::Start(value)) => Outcome::Transition(Target::state(
                Phase::Counting(Counter::new(value, &self.log)),
            )),
            (Phase::Idle, Input::Resume) => Outcome::Transition(Target::history(Shelf)),
            (Phase::Counting(counter), event) => {
                self.log.borrow_mut().push(Record::Event(counter.value));

                match event {
                    Input::Increment => {
                        counter.value += 1;

                        Outcome::Handled
                    }
                    Input::Stop => Outcome::Transition(Target::state(Phase::Idle)),
                    Input::Through => Outcome::Transition(Target::choice(Leave)),
                    Input::Start(_) | Input::Resume => Outcome::Unhandled,
                }
            }
            (Phase::Idle | Phase::Resting, _) => Outcome::Unhandled,
        };

        Ok(outcome)
    }

    async fn composite_event<'ctx, 'data: 'ctx>(
        &mut self,
        _composite: Shelf,
        _event: &Input,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Outcome<Self>, Never> {
        suspend().await;

        Ok(Outcome::Unhandled)
    }

    async fn state_entry<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Entry(counter.value));
        }

        Ok(())
    }

    async fn state_exit<'ctx, 'data: 'ctx>(
        &mut self,
        state: &mut Phase,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        suspend().await;

        if let Phase::Counting(counter) = state {
            self.log.borrow_mut().push(Record::Exit(counter.value));
            counter.value += self.exit_adds;
        }

        Ok(())
    }

    async fn effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: Never,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<(), Never> {
        match effect {}
    }

    async fn choice<'ctx, 'data: 'ctx>(
        &mut self,
        _choice: Leave,
        _context: &mut Self::Context<'ctx, 'data>,
    ) -> Result<Target<Self>, Never> {
        suspend().await;

        self.log.borrow_mut().push(Record::Choice);

        Ok(Target::state(Phase::Idle))
    }
}

/// Returns a machine in `Idle` and its log. The exit behavior of `Counting`
/// adds `exit_adds` to the counter.
fn idle(exit_adds: u32) -> (StateMachine<Ledger>, Log) {
    let log = Log::default();
    let ledger = Ledger {
        log: Rc::clone(&log),
        exit_adds,
    };
    let machine = Uninitialized::new(ledger).init(&mut ());

    (machine, log)
}

/// Sends `input` and asserts that a transition fired.
fn transition(machine: &mut StateMachine<Ledger>, input: Input) {
    let response = machine.handle(input, &mut ());

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
}

/// Sends `input` and asserts that an internal transition fired.
fn internal(machine: &mut StateMachine<Ledger>, input: Input) {
    let response = machine.handle(input, &mut ());

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
}

/// Returns the value of the counter of the active state.
fn counter_value(machine: &StateMachine<Ledger>) -> Option<u32> {
    match machine.state() {
        Some(Phase::Counting(counter)) => Some(counter.value),
        Some(Phase::Idle | Phase::Resting) | None => None,
    }
}

// sotu[verify state.data]
#[test]
fn history_restores_the_data_of_the_state_that_exited_and_the_entry_behavior_sees_it() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    internal(&mut machine, Input::Increment);
    internal(&mut machine, Input::Increment);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Stop);

    // The exit of the state drops the data of the state. The record holds a
    // copy, which stays alive.
    assert_eq!(
        *log.borrow(),
        vec![Record::Event(7), Record::Exit(7), Record::Dropped(7)]
    );
    assert_eq!(counter_value(&machine), None);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(7)]);
    assert_eq!(counter_value(&machine), Some(7));
}

// sotu[verify state.data]
// sotu[verify history.record]
#[test]
fn the_record_holds_the_data_as_it_was_before_the_exit_behavior() {
    // The exit behavior adds 10 to the data, so the record shows whether the
    // engine made it before or after this exit behavior.
    let (mut machine, log) = idle(10);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data]
#[test]
fn the_data_of_a_leaf_that_goes_to_a_choice_drops_before_the_choice_function_runs() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    log.borrow_mut().clear();

    // `Shelf` has history and stays active until the choice function has
    // returned. The record made at the start of the step holds its own copy of
    // the data, so the leaf drops right after its exit behavior.
    transition(&mut machine, Input::Through);

    assert_eq!(
        *log.borrow(),
        vec![
            Record::Event(5),
            Record::Exit(5),
            Record::Dropped(5),
            Record::Choice,
        ]
    );
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![Record::Entry(5)]);
    assert_eq!(counter_value(&machine), Some(5));
}

// sotu[verify state.data]
#[test]
fn reset_drops_the_data_of_the_record_and_the_next_history_target_enters_by_default() {
    let (mut machine, log) = idle(0);
    transition(&mut machine, Input::Start(5));
    transition(&mut machine, Input::Stop);
    log.borrow_mut().clear();

    machine.reset(&mut ());

    assert_eq!(*log.borrow(), vec![Record::Dropped(5)]);
    log.borrow_mut().clear();

    transition(&mut machine, Input::Resume);

    assert_eq!(*log.borrow(), vec![]);
    assert!(matches!(machine.state(), Some(Phase::Resting)));
}
