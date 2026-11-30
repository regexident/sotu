mod common;

#[cfg(debug_assertions)]
use std::panic::{AssertUnwindSafe, catch_unwind};

use common::trace;
use sotu::blocking::{
    InitializedStateMachine, IntoStateMachine, IntoStateMachineExt, State, Superstate,
};
use sotu::{Machine, Outcome, StateTarget, Target, Termination};

// MARK: Fixture

/// A machine with the leaves `Left` and `Right` inside the superstate `Group`
/// and the top-level leaf `Outside`, whose steps are all traced.
struct Probe;

#[derive(Debug, PartialEq, Eq)]
enum ProbeState {
    Left,
    Right,
    Outside,
}

enum ProbeSuperstate {
    Group,
}

#[derive(Debug, PartialEq, Eq)]
enum Note {
    Move,
    Out,
    Leave,
    Stop,
}

#[derive(Debug, PartialEq, Eq)]
enum Done {
    Finished,
}

enum Input {
    Move,
    Out,
    Leave,
    Stop,
    LocalStop,
    #[expect(dead_code, reason = "no blocking test sends this event")]
    Stay,
}

impl Machine for Probe {
    type State = ProbeState;
    type ExitPoint = Done;
    type Effect = Note;
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(ProbeState::Left)
    }
}

impl IntoStateMachine for Probe {
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = ProbeSuperstate;

    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &ProbeState,
        _target: &ProbeState,
        _context: &mut (),
    ) {
        trace::record("before transition");
    }

    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        _source: &ProbeState,
        _target: &ProbeState,
        _context: &mut (),
    ) {
        trace::record("after transition");
    }

    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Note, _context: &mut ()) {
        trace::record(match effect {
            Note::Move => "effect move",
            Note::Out => "effect out",
            Note::Leave => "effect leave",
            Note::Stop => "effect stop",
        });
    }
}

impl State<Probe> for ProbeState {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        event: &Input,
        _context: &mut (),
    ) -> Outcome<Probe> {
        if *self != ProbeState::Left {
            return Outcome::Handled;
        }

        match event {
            Input::Move => {
                Outcome::Transition(StateTarget::new(ProbeState::Right).into(), Note::Move)
            }
            Input::Out => {
                Outcome::Transition(StateTarget::new(ProbeState::Outside).into(), Note::Out)
            }
            Input::Leave => Outcome::Transition(Target::ExitPoint(Done::Finished), Note::Leave),
            Input::Stop => Outcome::Transition(Target::Terminate, Note::Stop),
            Input::LocalStop => Outcome::LocalTransition(Target::Terminate, Note::Stop),
            Input::Stay => Outcome::Handled,
        }
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record(match self {
            ProbeState::Left => "enter left",
            ProbeState::Right => "enter right",
            ProbeState::Outside => "enter outside",
        });
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record(match self {
            ProbeState::Left => "exit left",
            ProbeState::Right => "exit right",
            ProbeState::Outside => "exit outside",
        });
    }

    fn superstate(&mut self) -> Option<ProbeSuperstate> {
        match self {
            ProbeState::Left | ProbeState::Right => Some(ProbeSuperstate::Group),
            ProbeState::Outside => None,
        }
    }
}

impl Superstate<Probe> for ProbeSuperstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _event: &Input,
        _context: &mut (),
    ) -> Outcome<Probe> {
        Outcome::Super
    }

    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record("enter group");
    }

    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        trace::record("exit group");
    }

    fn same_state(&self, _other: &ProbeSuperstate) -> bool {
        true
    }
}

/// Return an initialized machine in `Left` with an empty trace.
fn initialized_probe() -> InitializedStateMachine<Probe> {
    let machine = Probe.uninitialized_state_machine().init(&mut ());

    trace::take();

    machine
}

// MARK: Effect Order

#[test]
fn effect_runs_between_exit_and_entry_of_siblings() {
    let mut machine = initialized_probe();

    machine.handle(Input::Move, &mut ());

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit left",
            "effect move",
            "enter right",
            "after transition",
        ]
    );
    assert_eq!(machine.state(), &ProbeState::Right);
}

#[test]
fn effect_runs_after_the_whole_exit_set() {
    let mut machine = initialized_probe();

    machine.handle(Input::Out, &mut ());

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit left",
            "exit group",
            "effect out",
            "enter outside",
            "after transition",
        ]
    );
}

#[test]
fn root_exit_point_runs_effect_after_every_exit_action() {
    let mut machine = initialized_probe();

    assert_eq!(
        machine.handle(Input::Leave, &mut ()),
        Some(&Termination::Exited(Done::Finished))
    );
    assert_eq!(trace::take(), ["exit left", "exit group", "effect leave"]);
}

// MARK: Terminate Pseudostate

#[test]
fn terminate_runs_its_effect_without_exit_actions_or_hooks() {
    let mut machine = initialized_probe();

    assert_eq!(
        machine.handle(Input::Stop, &mut ()),
        Some(&Termination::Terminated)
    );
    assert_eq!(trace::take(), ["effect stop"]);
}

#[cfg(debug_assertions)]
#[test]
fn local_terminate_panics_before_any_effect() {
    let mut machine = initialized_probe();

    let payload = catch_unwind(AssertUnwindSafe(|| {
        machine.handle(Input::LocalStop, &mut ());
    }))
    .expect_err("the local transition did not panic");
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));

    assert_eq!(
        message,
        Some("local transition to the terminate pseudostate")
    );
    assert_eq!(trace::take(), Vec::<&str>::new());
}

#[cfg(not(debug_assertions))]
#[test]
fn local_terminate_runs_as_terminate_in_release_builds() {
    let mut machine = initialized_probe();

    assert_eq!(
        machine.handle(Input::LocalStop, &mut ()),
        Some(&Termination::Terminated)
    );
    assert_eq!(trace::take(), ["effect stop"]);
}

// MARK: Outcome Comparison

#[test]
fn outcomes_that_differ_only_in_their_effect_are_unequal() {
    let to_right = |effect| -> Outcome<Probe> {
        Outcome::Transition(StateTarget::new(ProbeState::Right).into(), effect)
    };
    let local_to_right = |effect| -> Outcome<Probe> {
        Outcome::LocalTransition(StateTarget::new(ProbeState::Right).into(), effect)
    };

    assert!(to_right(Note::Move) == to_right(Note::Move));
    assert!(to_right(Note::Move) != to_right(Note::Out));
    assert!(local_to_right(Note::Move) == local_to_right(Note::Move));
    assert!(local_to_right(Note::Move) != local_to_right(Note::Out));
}
