#![cfg(feature = "async")]

mod common;

use core::convert::Infallible;

use common::interrupt::poll_then_drop;
use common::pending_once::pending_once;
use futures::executor::block_on;
use sotu::awaitable::{
    InitializedStateMachine, IntoStateMachine, IntoStateMachineExt, State, Superstate,
};
use sotu::{Machine, Outcome, StateOrSuperstate, StateTarget, Target, Termination};

// MARK: Laundry Machine

// `Washed` and `Folded` are final states inside the superstates `Washing` and
// `Folding`, and `Done` is a top-level final state. `Soaking` and `Rinsing`
// form a completion chain that ends at `Spinning`, which has no completion
// function. Every node records its hooks, actions and completion functions, so
// a trace shows the exact order in which a completion runs. A step whose entry
// equals `pause` suspends once right after recording it, so a test can drop
// the driving future inside exactly that step.

#[derive(Default)]
struct Laundry {
    trace: Vec<&'static str>,
    pause: Option<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
enum Spot {
    Soaking,
    Rinsing,
    Spinning,
    Scrubbing,
    Washed,
    Folded,
    Done,
    Draining,
    Broken,
}

enum Area {
    Washing,
    Folding,
}

enum Note {
    Quiet,
    Spin,
}

enum Input {
    Soak,
    Rinse,
    Scrub,
    Finish,
    Fold,
    Quit,
    Drain,
    Break,
    Ignore,
}

impl Laundry {
    /// Record `entry`, then suspend once if `entry` is the paused step.
    async fn record(&mut self, entry: &'static str) {
        self.trace.push(entry);

        if self.pause == Some(entry) {
            pending_once().await;
        }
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
            Spot::Scrubbing => "scrubbing",
            Spot::Washed => "washed",
            Spot::Folded => "folded",
            Spot::Done => "done",
            Spot::Draining => "draining",
            Spot::Broken => "broken",
        }
    }
}

impl Area {
    fn name(&self) -> &'static str {
        match self {
            Area::Washing => "washing",
            Area::Folding => "folding",
        }
    }
}

fn node_name(node: &StateOrSuperstate<'_, Spot, Area>) -> &'static str {
    match node {
        StateOrSuperstate::State(state) => state.name(),
        StateOrSuperstate::Superstate(superstate) => superstate.name(),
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
    type Superstate<'sub> = Area;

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
        shared_storage: &mut Laundry,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        match self {
            Spot::Spinning => {
                let (target, effect) = match event {
                    Input::Soak => (Spot::Soaking, Note::Quiet),
                    Input::Rinse => (Spot::Rinsing, Note::Quiet),
                    Input::Scrub => (Spot::Scrubbing, Note::Quiet),
                    Input::Fold => (Spot::Folded, Note::Quiet),
                    Input::Drain => (Spot::Draining, Note::Quiet),
                    Input::Break => (Spot::Broken, Note::Quiet),
                    Input::Quit => (Spot::Done, Note::Spin),
                    Input::Finish | Input::Ignore => return Outcome::Handled,
                };

                Outcome::Transition(Target::State(StateTarget::new(target)), effect)
            }
            Spot::Scrubbing => match event {
                Input::Finish => {
                    Outcome::Transition(Target::State(StateTarget::new(Spot::Washed)), Note::Quiet)
                }
                _ => Outcome::Super,
            },
            Spot::Washed | Spot::Folded | Spot::Done => {
                shared_storage.record(entry("handler", self.name())).await;

                Outcome::Super
            }
            Spot::Soaking | Spot::Rinsing | Spot::Draining | Spot::Broken => Outcome::Handled,
        }
    }

    async fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        if !self.is_final() {
            shared_storage.record(entry("enter", self.name())).await;
        }
    }

    async fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        if !self.is_final() {
            shared_storage.record(entry("exit", self.name())).await;
        }
    }

    fn superstate(&mut self) -> Option<Area> {
        match self {
            Spot::Scrubbing | Spot::Washed => Some(Area::Washing),
            Spot::Folded => Some(Area::Folding),
            _ => None,
        }
    }

    fn is_final(&self) -> bool {
        matches!(self, Spot::Washed | Spot::Folded | Spot::Done)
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
            Spot::Broken => Outcome::Super,
            _ => return Outcome::Handled,
        };

        shared_storage.record(entry("complete", self.name())).await;

        outcome
    }
}

impl Superstate<Laundry> for Area {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        match self {
            Area::Folding => {
                shared_storage.record(entry("handler", self.name())).await;

                match event {
                    Input::Ignore => Outcome::Handled,
                    _ => Outcome::Super,
                }
            }
            Area::Washing => Outcome::Super,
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

    fn same_state(&self, other: &Area) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }

    async fn call_completion<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        match self {
            Area::Washing => {
                shared_storage.record(entry("complete", self.name())).await;

                Outcome::Transition(Target::State(StateTarget::new(Spot::Spinning)), Note::Quiet)
            }
            Area::Folding => Outcome::Handled,
        }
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

/// Return an initialized machine resting in `spinning` with an empty trace
/// and no paused step.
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

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "completion function returned `Super`")]
fn completion_super_panics_in_debug_builds() {
    let mut machine = running();

    block_on(machine.handle(Input::Break, &mut ()));
}

#[cfg(not(debug_assertions))]
#[test]
fn completion_super_is_handled_in_release_builds() {
    let mut machine = running();

    assert_eq!(block_on(machine.handle(Input::Break, &mut ())), None);
    assert_eq!(
        machine.trace,
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter broken",
            "after transition",
            "before completion broken",
            "complete broken",
            "after completion broken",
        ]
    );
    assert_eq!(machine.state(), &Spot::Broken);
}

// MARK: Final States

#[test]
fn hand_written_superstate_completes_through_its_final_state() {
    let mut machine = running();

    block_on(machine.handle(Input::Scrub, &mut ()));
    machine.inner_mut().trace.clear();
    block_on(machine.handle(Input::Finish, &mut ()));

    assert_eq!(
        machine.trace,
        [
            "dispatch scrubbing",
            "before transition",
            "exit scrubbing",
            "after transition",
            "before completion washing",
            "complete washing",
            "after completion washing",
            "before transition",
            "exit washing",
            "enter spinning",
            "after transition",
            "before completion spinning",
            "after completion spinning",
        ]
    );
    assert_eq!(machine.state(), &Spot::Spinning);
}

#[test]
fn dispatch_from_a_final_leaf_starts_at_its_parent() {
    let mut machine = running();

    block_on(machine.handle(Input::Fold, &mut ()));

    assert_eq!(
        machine.trace,
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter folding",
            "after transition",
            "before completion folding",
            "after completion folding",
        ]
    );

    machine.inner_mut().trace.clear();

    assert_eq!(block_on(machine.handle(Input::Ignore, &mut ())), None);
    assert_eq!(machine.trace, ["dispatch folding", "handler folding"]);
    assert_eq!(machine.state(), &Spot::Folded);
}

#[test]
fn entering_a_top_level_final_state_completes_the_machine() {
    let mut machine = running();

    assert_eq!(
        block_on(machine.handle(Input::Quit, &mut ())),
        Some(&Termination::Completed)
    );
    assert_eq!(
        machine.trace,
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "effect spin",
            "after transition",
        ]
    );
    assert_eq!(machine.state(), &Spot::Done);
    assert!(machine.is_terminated());
    assert_eq!(machine.termination().unwrap().exit_point(), None);
}

#[test]
fn restart_after_completion_initializes_again() {
    let mut machine = running();

    block_on(machine.handle(Input::Quit, &mut ()));
    machine.inner_mut().trace.clear();
    block_on(machine.restart(&mut ()));

    assert_eq!(machine.trace, INIT);
    assert_eq!(machine.state(), &Spot::Spinning);
    assert_eq!(machine.termination(), None);
}

// MARK: Lazy Initialization

// `Kettle` starts in `Heating`, whose completion transition enters the
// top-level final state `Boiled`, so initializing the machine completes it.

#[derive(Default)]
struct Kettle {
    trace: Vec<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
enum Water {
    Heating,
    Boiled,
}

impl Machine for Kettle {
    type State = Water;
    type ExitPoint = Infallible;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(Water::Heating)
    }
}

impl IntoStateMachine for Kettle {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ();

    async fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        _node: StateOrSuperstate<'_, Self::State, Self::Superstate<'_>>,
        _event: &(),
        _context: &mut (),
    ) {
        self.trace.push("dispatch");
    }
}

impl State<Kettle> for Water {
    async fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Kettle,
        _event: &(),
        _context: &mut (),
    ) -> Outcome<Kettle> {
        Outcome::Handled
    }

    fn is_final(&self) -> bool {
        matches!(self, Water::Boiled)
    }

    async fn call_completion<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Kettle,
        _context: &mut (),
    ) -> Outcome<Kettle> {
        shared_storage.trace.push("complete heating");

        Outcome::Transition(Target::State(StateTarget::new(Water::Boiled)), ())
    }
}

#[test]
fn first_handle_of_a_lazy_machine_reports_completion_by_its_initialization() {
    let mut machine = Kettle::default().state_machine();

    assert_eq!(
        block_on(machine.handle((), &mut ())),
        Some(&Termination::Completed)
    );
    assert_eq!(machine.inner().trace, ["complete heating"]);
    assert_eq!(machine.state(), &Water::Boiled);

    assert_eq!(block_on(machine.handle((), &mut ())), None);
    assert_eq!(machine.inner().trace, ["complete heating"]);
}

// MARK: Resumption

/// Return a running machine whose `handle(event)` future was dropped inside
/// the step that records `pause`, with the trace up to that step.
fn interrupted(event: Input, pause: &'static str) -> InitializedStateMachine<Laundry> {
    let mut machine = running();

    machine.inner_mut().pause = Some(pause);

    assert!(!poll_then_drop(machine.handle(event, &mut ()), 1));

    machine
}

/// Take the trace out of `machine`, leaving it empty.
fn take_trace(machine: &mut InitializedStateMachine<Laundry>) -> Vec<&'static str> {
    core::mem::take(&mut machine.inner_mut().trace)
}

#[test]
fn interrupted_completion_function_runs_again_before_the_next_event() {
    let mut machine = interrupted(Input::Rinse, "complete rinsing");

    assert_eq!(
        take_trace(&mut machine),
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter rinsing",
            "after transition",
            "before completion rinsing",
            "complete rinsing",
        ]
    );
    assert!(machine.is_pending());
    assert_eq!(machine.state(), &Spot::Rinsing);

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        machine.trace,
        [
            "complete rinsing",
            "after completion rinsing",
            "before transition",
            "exit rinsing",
            "effect spin",
            "enter spinning",
            "after transition",
            "before completion spinning",
            "after completion spinning",
            "dispatch spinning",
        ]
    );
    assert!(!machine.is_pending());
}

#[test]
fn interrupted_before_completion_hook_runs_again() {
    let mut machine = interrupted(Input::Rinse, "before completion rinsing");

    assert!(take_trace(&mut machine).ends_with(&["after transition", "before completion rinsing"]));

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        machine.trace,
        [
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
            "dispatch spinning",
        ]
    );
}

#[test]
fn interrupted_after_completion_hook_keeps_the_decided_outcome() {
    let mut machine = interrupted(Input::Rinse, "after completion rinsing");

    assert!(take_trace(&mut machine).ends_with(&["complete rinsing", "after completion rinsing"]));

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        machine.trace,
        [
            "after completion rinsing",
            "before transition",
            "exit rinsing",
            "effect spin",
            "enter spinning",
            "after transition",
            "before completion spinning",
            "after completion spinning",
            "dispatch spinning",
        ]
    );
}

#[test]
fn interrupted_entry_action_resumes_into_completion() {
    let mut machine = interrupted(Input::Rinse, "enter rinsing");

    assert_eq!(
        take_trace(&mut machine),
        [
            "dispatch spinning",
            "before transition",
            "exit spinning",
            "enter rinsing",
        ]
    );

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        machine.trace,
        [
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
            "dispatch spinning",
        ]
    );
}

#[test]
fn interrupted_completion_effect_runs_again_once() {
    let mut machine = interrupted(Input::Rinse, "effect spin");

    assert!(take_trace(&mut machine).ends_with(&["exit rinsing", "effect spin"]));

    block_on(machine.handle(Input::Ignore, &mut ()));

    assert_eq!(
        machine.trace,
        [
            "effect spin",
            "enter spinning",
            "after transition",
            "before completion spinning",
            "after completion spinning",
            "dispatch spinning",
        ]
    );
}

#[test]
fn resume_completes_a_pending_completion_chain() {
    let mut machine = interrupted(Input::Rinse, "complete rinsing");

    take_trace(&mut machine);

    assert_eq!(block_on(machine.resume(&mut ())), None);
    assert_eq!(
        machine.trace,
        [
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
    assert!(!machine.is_pending());
}

#[test]
fn resume_reports_the_completion_of_the_root_machine() {
    let mut machine = interrupted(Input::Quit, "effect spin");

    take_trace(&mut machine);

    assert_eq!(
        block_on(machine.resume(&mut ())),
        Some(&Termination::Completed)
    );
    assert_eq!(machine.trace, ["effect spin", "after transition"]);
    assert!(machine.is_terminated());
}
