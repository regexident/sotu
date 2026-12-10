#![cfg(feature = "async")]

mod common;

use core::convert::Infallible;

use futures::executor::block_on;
use sotu::awaitable::{InitializedStateMachine, IntoStateMachine, IntoStateMachineExt, State};
use sotu::{Machine, Outcome, StateOrSuperstate, StateTarget, Target, Termination};

// MARK: Laundry Machine

// `Soaking` and `Rinsing` form a completion chain that ends at `Spinning`,
// which has no completion function, and the completion of `Draining`
// terminates the machine. Every node records its hooks, actions and completion
// functions, so a trace shows the exact order in which a completion runs.

#[derive(Default)]
struct Laundry {
    trace: Vec<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
enum Spot {
    Soaking,
    Rinsing,
    Spinning,
    Draining,
}

enum Note {
    Quiet,
    Spin,
}

enum Input {
    Soak,
    Rinse,
    Drain,
}

impl Laundry {
    /// Record `entry`.
    async fn record(&mut self, entry: &'static str) {
        self.trace.push(entry);
    }
}

/// Return the trace entry made of `kind` followed by `name`.
///
/// The trace holds `&'static str` so that it compares directly against string
/// literals, and the few strings a test records are leaked for it.
fn entry(kind: &str, name: &str) -> &'static str {
    format!("{kind} {name}").leak()
}

impl Spot {
    fn name(&self) -> &'static str {
        match self {
            Spot::Soaking => "soaking",
            Spot::Rinsing => "rinsing",
            Spot::Spinning => "spinning",
            Spot::Draining => "draining",
        }
    }
}

fn node_name(node: &StateOrSuperstate<'_, Spot, ()>) -> &'static str {
    match node {
        StateOrSuperstate::State(state) => state.name(),
        // No leaf has a superstate, so only leaves reach the hooks.
        StateOrSuperstate::Superstate(()) => unreachable!(),
    }
}

impl Machine for Laundry {
    type State = Spot;
    type ExitPoint = Infallible;
    type Effect = Note;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(Spot::Soaking)
    }
}

impl IntoStateMachine for Laundry {
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();

    async fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &Input,
        _context: &mut (),
    ) {
        self.record(entry("dispatch", node_name(&node))).await;
    }

    async fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Spot,
        _target: &Spot,
        _context: &mut (),
    ) {
        self.record("before transition").await;
    }

    async fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Spot,
        _target: &Spot,
        _context: &mut (),
    ) {
        self.record("after transition").await;
    }

    async fn before_completion<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _context: &mut (),
    ) {
        self.record(entry("before completion", node_name(&node)))
            .await;
    }

    async fn after_completion<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _context: &mut (),
    ) {
        self.record(entry("after completion", node_name(&node)))
            .await;
    }

    async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Note, _context: &mut ()) {
        match effect {
            Note::Quiet => {}
            Note::Spin => self.record("effect spin").await,
        }
    }
}

impl State<Laundry> for Spot {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Laundry,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        match self {
            Spot::Spinning => {
                let target = match event {
                    Input::Soak => Spot::Soaking,
                    Input::Rinse => Spot::Rinsing,
                    Input::Drain => Spot::Draining,
                };

                Outcome::Transition(Target::State(StateTarget::new(target)), Note::Quiet)
            }
            Spot::Soaking | Spot::Rinsing | Spot::Draining => Outcome::Handled,
        }
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        shared_storage.record(entry("enter", self.name())).await;
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        shared_storage.record(entry("exit", self.name())).await;
    }

    async fn call_completion<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        let outcome = match self {
            Spot::Soaking => {
                Outcome::Transition(Target::State(StateTarget::new(Spot::Rinsing)), Note::Quiet)
            }
            Spot::Rinsing => {
                Outcome::Transition(Target::State(StateTarget::new(Spot::Spinning)), Note::Spin)
            }
            Spot::Draining => Outcome::Transition(Target::Terminate, Note::Spin),
            Spot::Spinning => return Outcome::Handled,
        };

        shared_storage.record(entry("complete", self.name())).await;

        outcome
    }
}

/// The trace of initializing a fresh machine: the completion chain from
/// `soaking` through `rinsing` ends at `spinning`, which has no completion
/// function but still fires both completion hooks.
const INIT: [&str; 18] = [
    "enter soaking",
    "before completion soaking",
    "complete soaking",
    "after completion soaking",
    "before transition",
    "exit soaking",
    "enter rinsing",
    "after transition",
    "before completion rinsing",
    "complete rinsing",
    "after completion rinsing",
    "before transition",
    "exit rinsing",
    "effect spin",
    "enter spinning",
    "after transition",
    "before completion spinning",
    "after completion spinning",
];

/// Return an initialized machine resting in `spinning` with an empty trace.
fn running() -> InitializedStateMachine<Laundry> {
    let mut machine = block_on(
        Laundry::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );

    machine.inner_mut().trace.clear();

    machine
}

// MARK: Leaf Completion

#[test]
fn initialization_runs_the_completion_chain_of_the_initial_leaf() {
    let machine = block_on(
        Laundry::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );

    assert_eq!(machine.trace, INIT);
    assert_eq!(machine.state(), &Spot::Spinning);
    assert_eq!(machine.termination(), None);
}

#[test]
fn leaf_completion_leaves_the_entered_leaf_within_the_same_handle() {
    let mut machine = running();

    assert_eq!(block_on(machine.handle(Input::Rinse, &mut ())), None);
    assert_eq!(
        machine.trace,
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter rinsing",
            "after transition",
            "before completion rinsing",
            "complete rinsing",
            "after completion rinsing",
            "before transition",
            "exit rinsing",
            "effect spin",
            "enter spinning",
            "after transition",
            "before completion spinning",
            "after completion spinning",
        ]
    );
    assert_eq!(machine.state(), &Spot::Spinning);
}

#[test]
fn completion_chain_runs_to_its_end_within_one_handle() {
    let mut machine = running();

    block_on(machine.handle(Input::Soak, &mut ()));

    let expected: Vec<&str> = [
        "dispatch spinning",
        "before transition",
        "exit spinning",
        "enter soaking",
        "after transition",
    ]
    .into_iter()
    .chain(INIT[1..].iter().copied())
    .collect();

    assert_eq!(machine.trace, expected);
    assert_eq!(machine.state(), &Spot::Spinning);
}

#[test]
fn completion_transition_to_terminate_terminates_the_machine() {
    let mut machine = running();

    assert_eq!(
        block_on(machine.handle(Input::Drain, &mut ())),
        Some(&Termination::Terminated)
    );
    assert_eq!(
        machine.trace,
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter draining",
            "after transition",
            "before completion draining",
            "complete draining",
            "after completion draining",
            "effect spin",
        ]
    );
    assert_eq!(machine.state(), &Spot::Draining);
}
