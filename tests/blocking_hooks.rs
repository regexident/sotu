use core::convert::Infallible;

use sotu::StateOrSuperstate;
use sotu::blocking::{CompletionHook, DispatchHook, IntoStateMachine, State, TransitionHook};
use sotu::prelude::{Machine, Outcome, StateTarget, Target};

// MARK: Probe Machine

struct Counter {
    calls: u32,
}

enum CounterState {
    Only,
}

impl Machine for Counter {
    type State = CounterState;
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        CounterState::Only.into()
    }
}

impl From<CounterState> for StateTarget<Counter> {
    fn from(leaf: CounterState) -> Self {
        StateTarget::new(leaf)
    }
}

impl From<CounterState> for Target<Counter> {
    fn from(leaf: CounterState) -> Self {
        Target::State(StateTarget::new(leaf))
    }
}

impl IntoStateMachine for Counter {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = u32;
    type Superstate<'sub> = ();
}

impl State<Counter> for CounterState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Counter,
        _event: &(),
        _context: &mut u32,
    ) -> Outcome<Counter> {
        Outcome::Handled
    }
}

// MARK: Hook Functions

fn count(counter: &mut Counter, _node: StateOrSuperstate<'_, CounterState, ()>, _event: &()) {
    counter.calls += 1;
}

fn count_with_context(
    counter: &mut Counter,
    _node: StateOrSuperstate<'_, CounterState, ()>,
    _event: &(),
    context: &mut u32,
) {
    counter.calls += 1;
    *context += 1;
}

fn count_transition(counter: &mut Counter, _source: &CounterState, _target: &CounterState) {
    counter.calls += 1;
}

fn count_transition_with_context(
    counter: &mut Counter,
    _source: &CounterState,
    _target: &CounterState,
    context: &mut u32,
) {
    counter.calls += 1;
    *context += 1;
}

fn count_completion(counter: &mut Counter, _node: StateOrSuperstate<'_, CounterState, ()>) {
    counter.calls += 1;
}

fn count_completion_with_context(
    counter: &mut Counter,
    _node: StateOrSuperstate<'_, CounterState, ()>,
    context: &mut u32,
) {
    counter.calls += 1;
    *context += 1;
}

// MARK: Tests

#[test]
fn dispatch_hook_without_context_leaves_context_untouched() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    DispatchHook::call_dispatch_hook(
        &count,
        &mut counter,
        StateOrSuperstate::State(&CounterState::Only),
        &(),
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 5);
}

#[test]
fn dispatch_hook_with_context_receives_context() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    DispatchHook::call_dispatch_hook(
        &count_with_context,
        &mut counter,
        StateOrSuperstate::State(&CounterState::Only),
        &(),
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 6);
}

#[test]
fn transition_hook_without_context_leaves_context_untouched() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    TransitionHook::call_transition_hook(
        &count_transition,
        &mut counter,
        &CounterState::Only,
        &CounterState::Only,
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 5);
}

#[test]
fn transition_hook_with_context_receives_context() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    TransitionHook::call_transition_hook(
        &count_transition_with_context,
        &mut counter,
        &CounterState::Only,
        &CounterState::Only,
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 6);
}

#[test]
fn completion_hook_without_context_leaves_context_untouched() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    CompletionHook::call_completion_hook(
        &count_completion,
        &mut counter,
        StateOrSuperstate::State(&CounterState::Only),
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 5);
}

#[test]
fn completion_hook_with_context_receives_context() {
    let mut counter = Counter { calls: 0 };
    let mut context = 5;

    CompletionHook::call_completion_hook(
        &count_completion_with_context,
        &mut counter,
        StateOrSuperstate::State(&CounterState::Only),
        &mut context,
    );

    assert_eq!(counter.calls, 1);
    assert_eq!(context, 6);
}
