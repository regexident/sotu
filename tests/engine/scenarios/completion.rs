//! Tests of the completion events of simple states and of final states.
//!
//! A scenario gives completion functions to some states. The machine records
//! a call of a completion function only for a state that has one, so the
//! traces of the other scenarios do not change.

use std::vec;
use std::vec::Vec;

use super::rig::{
    Answer, Call, Composite, Destination, Effect, Fault, Node, Rig, RigError, Scenario, State,
};
use super::{init, started};
use crate::blocking::{StateMachine, Uninitialized};
use crate::{Failed, Failure, Response, Target};

const IDLE: Node = Node::State(State::Idle);
const BESIDE: Node = Node::State(State::Beside);
const SIDE: Node = Node::Composite(Composite::Side);

/// Returns the answer of a transition to `state`.
fn to(state: State, effect: Option<Effect>) -> Answer {
    Answer::Transition(Destination::State(state), effect)
}

/// The event that moves `Beside` to `Idle`.
const BESIDE_TO_IDLE: [(Node, Answer); 1] = [(
    BESIDE,
    Answer::Transition(Destination::State(State::Idle), None),
)];

// MARK: Chain of simple states

/// The completion functions of `Idle`, `Shallow` and `Aux` link the three
/// states: `Idle` goes to `Shallow` with an effect, `Shallow` goes to `Aux`, and
/// `Aux` answers `Unhandled`.
fn chain(node: Node) -> Option<Answer> {
    match node {
        Node::State(State::Idle) => Some(to(State::Shallow, Some(Effect::Taken))),
        Node::State(State::Shallow) => Some(to(State::Aux, None)),
        Node::State(State::Aux) => Some(Answer::Unhandled),
        Node::State(_) | Node::Composite(_) => None,
    }
}

/// The initial leaf is `Beside`, which has no completion function.
struct ChainFromBeside;

impl Scenario for ChainFromBeside {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Beside)
    }

    fn completion(node: Node) -> Option<Answer> {
        chain(node)
    }
}

/// The initial leaf is `Idle`, the start of the chain.
struct ChainFromIdle;

impl Scenario for ChainFromIdle {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        chain(node)
    }
}

// uml[verify sm.trans.completion-transition]
// uml[verify sm.trans.completion-simple-state]
// uml[verify sm.trans.completion-dispatch-priority]
// uml[verify sm.trans.compound-transition-roots]
// uml[verify sm.evt.completion-event-priority]
#[test]
fn chain_of_completion_transitions_runs_in_one_handle_call() {
    let (mut machine, mut trace) = started::<ChainFromBeside>();

    let response = machine.handle(BESIDE_TO_IDLE, &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
            Call::StateCompletion(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
            Call::StateCompletion(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
    assert!(!machine.is_poisoned());
}

// uml[verify sm.trans.completion-simple-state]
// uml[verify sm.trans.completion-dispatch-priority]
#[test]
fn init_raises_the_completion_event_of_the_initial_leaf() {
    let (machine, trace) = init::<ChainFromIdle>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
            Call::StateCompletion(State::Shallow),
            Call::StateExit(State::Shallow),
            Call::CompositeExit(Composite::Outer),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
            Call::StateCompletion(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
}

// MARK: Completion function that answers `Unhandled`

/// The initial leaf is `Idle`, whose completion function answers `Unhandled`.
struct Quiet;

impl Scenario for Quiet {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Unhandled)
    }
}

// uml[verify sm.trans.completion-transition-guard]
// uml[verify sm.hier.stable-configuration]
#[test]
fn unhandled_completion_is_called_once_for_the_entry_and_not_for_internal_events() {
    let (mut machine, trace) = init::<Quiet>();

    assert_eq!(
        trace,
        vec![
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle)
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));

    for _ in 0..2 {
        let mut trace = Vec::new();

        let response = machine.handle([(IDLE, Answer::Handled)], &mut trace);

        assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
        assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
        assert_eq!(machine.state(), Some(&State::Idle));
    }
}

// uml[verify sm.trans.completion-transition-guard]
#[test]
fn completion_event_is_raised_again_after_the_state_is_entered_again() {
    let (mut machine, mut trace) = started::<Quiet>();

    let response = machine.handle([(IDLE, to(State::Idle, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
        ]
    );
}

// MARK: Final state in a composite state

/// The initial leaf is `Idle`. The completion function of `Side` goes to
/// `Idle` with an effect.
struct SideCompletes;

impl Scenario for SideCompletes {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == SIDE).then_some(to(State::Idle, Some(Effect::Taken)))
    }
}

// uml[verify sm.trans.completion-composite-state]
// uml[verify sm.hier.final-state]
// uml[verify sm.hier.composite-state-exit]
// uml[verify sm.meta.final-state-no-exit-behavior]
// uml[verify sm.meta.final-state-no-entry-behavior]
// uml[verify sm.meta.final-state-no-outgoing]
#[test]
fn final_state_completes_its_composite_state_which_exits_after_no_exit_of_the_final_state() {
    let (mut machine, mut trace) = started::<SideCompletes>();

    let response = machine.handle([(IDLE, to(State::Finished, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::CompositeEntry(Composite::Side),
            Call::CompositeCompletion(Composite::Side),
            Call::CompositeExit(Composite::Side),
            Call::Effect(Effect::Taken),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

/// The initial leaf is `Idle`. The completion function of `Side` goes to `Aux`,
/// which `Side` contains.
struct SideRestarts;

impl Scenario for SideRestarts {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == SIDE).then_some(to(State::Aux, None))
    }
}

// uml[verify sm.trans.completion-composite-state]
#[test]
fn completion_transition_of_a_composite_state_to_a_substate_exits_and_enters_the_composite_state() {
    let (mut machine, mut trace) = started::<SideRestarts>();

    let response = machine.handle([(IDLE, to(State::Finished, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::CompositeEntry(Composite::Side),
            Call::CompositeCompletion(Composite::Side),
            Call::CompositeExit(Composite::Side),
            Call::CompositeEntry(Composite::Side),
            Call::StateEntry(State::Aux),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Aux));
}

/// The initial leaf is `Idle`. The completion function of `Side` answers
/// `Unhandled`.
struct SideStays;

impl Scenario for SideStays {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Idle)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == SIDE).then_some(Answer::Unhandled)
    }
}

// uml[verify sm.trans.completion-transition-guard]
// uml[verify sm.hier.stable-configuration]
#[test]
fn unhandled_completion_of_a_composite_state_keeps_the_final_state_for_later_events() {
    let (mut machine, mut trace) = started::<SideStays>();

    let response = machine.handle([(IDLE, to(State::Finished, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Idle),
            Call::StateExit(State::Idle),
            Call::CompositeEntry(Composite::Side),
            Call::CompositeCompletion(Composite::Side),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Finished));

    trace.clear();
    let response = machine.handle([(SIDE, to(State::Idle, None))], &mut trace);

    assert!(
        matches!(response, Ok(Response::Transitioned)),
        "{response:?}"
    );
    assert_eq!(
        trace,
        vec![
            Call::CompositeEvent(Composite::Side),
            Call::CompositeExit(Composite::Side),
            Call::StateEntry(State::Idle),
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
}

// MARK: Failures

/// The initial leaf is `Beside`. `Idle` has a completion function that answers
/// `Unhandled`.
struct EntersIdle;

impl Scenario for EntersIdle {
    fn initial<E: RigError>() -> Target<Rig<Self, E>> {
        Target::state(State::Beside)
    }

    fn completion(node: Node) -> Option<Answer> {
        (node == IDLE).then_some(Answer::Unhandled)
    }
}

/// Initializes a machine that fails on `call` and returns it with an empty
/// trace. The call must not occur during the initial transition.
fn started_failing<S: Scenario>(call: Call) -> (StateMachine<Rig<S, Fault>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = Uninitialized::new(Rig::failing_on(call)).try_init(&mut trace);
    let Ok(machine) = machine else {
        panic!("the initial transition does not call {call:?}");
    };

    trace.clear();

    (machine, trace)
}

// sotu[verify error.completion]
#[test]
fn failing_completion_after_a_transition_keeps_the_entered_state_and_consumes_the_event() {
    let call = Call::StateCompletion(State::Idle);
    let (mut machine, mut trace) = started_failing::<EntersIdle>(call);

    let result = machine.handle(BESIDE_TO_IDLE, &mut trace);

    let Err(Failure::Completion { error }) = result else {
        panic!("expected a completion failure, got {result:?}");
    };
    assert_eq!(error, Fault(call));
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
            call,
        ]
    );
    assert_eq!(machine.state(), Some(&State::Idle));
    assert!(!machine.is_poisoned());

    // The next event is handled by the entered state, and the completion
    // function is not called again.
    machine.disarm();
    trace.clear();
    let response = machine.handle([(IDLE, Answer::Handled)], &mut trace);

    assert!(matches!(response, Ok(Response::Consumed)), "{response:?}");
    assert_eq!(trace, vec![Call::StateEvent(State::Idle)]);
}

// sotu[verify error.completion]
#[test]
fn failing_completion_in_a_chain_keeps_the_state_that_the_chain_entered_last() {
    let call = Call::StateCompletion(State::Shallow);
    let (mut machine, mut trace) = started_failing::<ChainFromBeside>(call);

    let result = machine.handle(BESIDE_TO_IDLE, &mut trace);

    let Err(Failure::Completion { error }) = result else {
        panic!("expected a completion failure, got {result:?}");
    };
    assert_eq!(error, Fault(call));
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            Call::StateEntry(State::Shallow),
            call,
        ]
    );
    assert_eq!(machine.state(), Some(&State::Shallow));
    assert!(!machine.is_poisoned());
}

// sotu[verify error.completion]
#[test]
fn failing_completion_during_init_returns_the_active_machine() {
    let call = Call::StateCompletion(State::Idle);
    let mut trace = Vec::new();

    let result = Uninitialized::new(Rig::<Quiet, Fault>::failing_on(call)).try_init(&mut trace);

    let Err(failure) = result else {
        panic!("the machine was set to fail on {call:?}");
    };
    assert_eq!(failure.error, Fault(call));
    assert!(failure.recovered);
    assert_eq!(trace, vec![Call::StateEntry(State::Idle), call]);
    assert_eq!(failure.machine.state(), Some(&State::Idle));
    assert!(!failure.machine.is_poisoned());
}

// sotu[verify error.execution]
#[test]
fn failing_entry_in_a_completion_transition_poisons_the_machine() {
    let call = Call::StateEntry(State::Shallow);
    let (mut machine, mut trace) = started_failing::<ChainFromBeside>(call);

    let result = machine.handle(BESIDE_TO_IDLE, &mut trace);

    let Err(Failure::Execution(failed)) = result else {
        panic!("expected an execution failure, got {result:?}");
    };
    assert_eq!(
        failed,
        Failed {
            error: Fault(call),
            recovered: false,
        }
    );
    assert_eq!(
        trace,
        vec![
            Call::StateEvent(State::Beside),
            Call::StateExit(State::Beside),
            Call::CompositeExit(Composite::Inner),
            Call::CompositeExit(Composite::Outer),
            Call::StateEntry(State::Idle),
            Call::StateCompletion(State::Idle),
            Call::StateExit(State::Idle),
            Call::Effect(Effect::Taken),
            Call::CompositeEntry(Composite::Outer),
            call,
        ]
    );
    assert_eq!(machine.state(), None);
    assert!(machine.is_poisoned());
}

// MARK: Ill-formed answers

/// Defines a scenario whose start leaf is `$initial` and whose completion
/// function of `$node` answers `$answer`, with the debug test and the release
/// test of the ill-formed answer.
macro_rules! ill_formed_completion {
    (
        $name:ident, $initial:expr, $node:expr, $answer:expr,
        $release_trace:expr, $release_state:expr
    ) => {
        mod $name {
            use super::*;

            struct Start;

            impl Scenario for Start {
                fn initial<E: super::RigError>() -> Target<Rig<Self, E>> {
                    Target::state($initial)
                }

                fn completion(node: Node) -> Option<Answer> {
                    (node == $node).then_some($answer)
                }
            }

            #[cfg(debug_assertions)]
            #[test]
            #[should_panic(expected = "ill-formed completion outcome")]
            fn init_asserts_in_a_debug_build() {
                init::<Start>();
            }

            #[cfg(not(debug_assertions))]
            // sotu[verify illformed.outcome+2]
            #[test]
            fn init_takes_the_answer_as_unhandled_in_a_release_build() {
                let (machine, trace) = init::<Start>();

                assert_eq!(trace, $release_trace);
                assert_eq!(machine.state(), Some(&$release_state));
            }
        }
    };
}

ill_formed_completion!(
    handled_from_a_simple_state,
    State::Idle,
    IDLE,
    Answer::Handled,
    vec![
        Call::StateEntry(State::Idle),
        Call::StateCompletion(State::Idle)
    ],
    State::Idle
);
ill_formed_completion!(
    defer_from_a_simple_state,
    State::Idle,
    IDLE,
    Answer::Defer,
    vec![
        Call::StateEntry(State::Idle),
        Call::StateCompletion(State::Idle)
    ],
    State::Idle
);
ill_formed_completion!(
    local_transition_from_a_simple_state,
    State::Idle,
    IDLE,
    Answer::LocalTransition(Destination::State(State::Shallow), None),
    vec![
        Call::StateEntry(State::Idle),
        Call::StateCompletion(State::Idle)
    ],
    State::Idle
);
ill_formed_completion!(
    defer_from_a_composite_state,
    State::Finished,
    SIDE,
    Answer::Defer,
    vec![
        Call::CompositeEntry(Composite::Side),
        Call::CompositeCompletion(Composite::Side)
    ],
    State::Finished
);
