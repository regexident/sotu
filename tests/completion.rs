use core::convert::Infallible;

use sotu::blocking::{IntoStateMachine, IntoStateMachineExt, State, Superstate};
use sotu::{Machine, Outcome, StateOrSuperstate, StateTarget, Target};

// MARK: Laundry Machine

// `Washed` and `Folded` are final states inside the superstates `Washing` and
// `Folding`, and `Done` is a top-level final state. `Soaking` and `Rinsing`
// form a completion chain that ends at `Spinning`, which has no completion
// function. Every node records its hooks, actions and completion functions, so
// a trace shows the exact order in which a completion runs.

#[derive(Default)]
struct Laundry {
    trace: Vec<&'static str>,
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

#[allow(dead_code)]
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
    /// Record `kind` followed by the name of `node`.
    ///
    /// The trace holds `&'static str` so that it compares directly against
    /// string literals, and the few strings a test records are leaked for it.
    fn record(&mut self, kind: &str, name: &str) {
        self.trace.push(format!("{kind} {name}").leak());
    }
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

    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Spot, Area>,
        _event: &Input,
        _context: &mut (),
    ) {
        self.record("dispatch", node_name(&node));
    }

    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Spot,
        _target: &Spot,
        _context: &mut (),
    ) {
        self.trace.push("before transition");
    }

    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &Spot,
        _target: &Spot,
        _context: &mut (),
    ) {
        self.trace.push("after transition");
    }

    fn before_completion<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Spot, Area>,
        _context: &mut (),
    ) {
        self.record("before completion", node_name(&node));
    }

    fn after_completion<'ctx, 'data: 'ctx>(
        &mut self,
        node: StateOrSuperstate<'_, Spot, Area>,
        _context: &mut (),
    ) {
        self.record("after completion", node_name(&node));
    }

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Note, _context: &mut ()) {
        match effect {
            Note::Quiet => {}
            Note::Spin => self.trace.push("effect spin"),
        }
    }
}

impl State<Laundry> for Spot {
    fn call_handler<'ctx, 'data: 'ctx>(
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
                shared_storage.record("handler", self.name());

                Outcome::Super
            }
            Spot::Soaking | Spot::Rinsing | Spot::Draining | Spot::Broken => Outcome::Handled,
        }
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        if !self.is_final() {
            shared_storage.record("enter", self.name());
        }
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        if !self.is_final() {
            shared_storage.record("exit", self.name());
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

    fn call_completion<'ctx, 'data: 'ctx>(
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

        shared_storage.record("complete", self.name());

        outcome
    }
}

impl Superstate<Laundry> for Area {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Laundry> {
        match self {
            Area::Folding => {
                shared_storage.record("handler", self.name());

                match event {
                    Input::Ignore => Outcome::Handled,
                    _ => Outcome::Super,
                }
            }
            Area::Washing => Outcome::Super,
        }
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        shared_storage.record("enter", self.name());
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Laundry,
        _context: &mut (),
    ) {
        shared_storage.record("exit", self.name());
    }

    fn same_state(&self, other: &Area) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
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

// MARK: Leaf Completion

#[test]
fn initialization_runs_the_completion_chain_of_the_initial_leaf() {
    let machine = Laundry::default()
        .uninitialized_state_machine()
        .init(&mut ());

    assert_eq!(machine.trace, INIT);
    assert_eq!(machine.state(), &Spot::Spinning);
    assert_eq!(machine.termination(), None);
}
