#![cfg(feature = "async")]

mod common;

use common::interrupt::poll_then_drop;
use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::awaitable::InitializedStateMachine;
use sotu::prelude::*;

// Every effect handler of an awaitable fixture records before its only await,
// and every action and hook is synchronous. A future can therefore only be
// suspended inside an effect, and each poll stops in the next one.

// MARK: Doors

mod door {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    /// A child that counts the effects it applies, both in its own storage and
    /// in its context.
    #[derive(Default)]
    pub struct Door {
        pub applied: u32,
    }

    pub struct Close;

    pub struct Swing;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
        Swing(Swing),
    }

    pub enum DoorExit {
        Closed,
    }

    pub enum DoorEffect {
        Closing,
    }

    #[state_machine(
        initial = State::ajar(),
        context = &'ctx mut u32,
        effect = DoorEffect,
        exit_point = DoorExit
    )]
    impl Door {
        #[state(exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => {
                    Transition(Target::ExitPoint(DoorExit::Closed), DoorEffect::Closing)
                }
                Event::Swing(_) => Transition(State::ajar().into(), DoorEffect::Closing),
            }
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }

        #[effect_handler]
        async fn apply(&mut self, effect: &DoorEffect, context: &mut &mut u32) {
            match effect {
                DoorEffect::Closing => {
                    self.applied += 1;
                    **context += 1;
                    trace::record("door effect closing");
                    pending_once().await;
                }
            }
        }
    }
}

mod blocking_door {
    use sotu::prelude::*;

    use super::trace;

    /// The blocking counterpart of the door, for an awaitable parent.
    #[derive(Default)]
    pub struct Door {
        pub applied: u32,
    }

    pub struct Close;

    pub struct Swing;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
        Swing(Swing),
    }

    pub enum DoorExit {
        Closed,
    }

    pub enum DoorEffect {
        Closing,
    }

    #[state_machine(
        initial = State::ajar(),
        context = &'ctx mut u32,
        effect = DoorEffect,
        exit_point = DoorExit
    )]
    impl Door {
        #[state(exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => {
                    Transition(Target::ExitPoint(DoorExit::Closed), DoorEffect::Closing)
                }
                Event::Swing(_) => Transition(State::ajar().into(), DoorEffect::Closing),
            }
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }

        #[effect_handler]
        fn apply(&mut self, effect: &DoorEffect, context: &mut &mut u32) {
            match effect {
                DoorEffect::Closing => {
                    self.applied += 1;
                    **context += 1;
                    trace::record("door effect closing");
                }
            }
        }
    }
}

// MARK: Halls

mod hall {
    use sotu::prelude::*;

    use super::{door, pending_once, trace};

    pub struct HallContext {
        pub door_effects: u32,
    }

    /// Lend the door the counter of its effects.
    pub fn map_context(context: &mut HallContext) -> &mut u32 {
        &mut context.door_effects
    }

    /// The outcome with which the exit point handler answers the door's exit.
    pub enum Answer {
        Enter,
        Decline,
        Halt,
    }

    /// A parent that mounts the door and answers its exit as `answer` says,
    /// with an effect type of its own.
    pub struct Hall {
        pub answer: Answer,
        pub door: Option<door::Door>,
    }

    impl Hall {
        pub fn new(answer: Answer) -> Self {
            Self { answer, door: None }
        }
    }

    #[derive(Event)]
    pub enum Event {
        Close(door::Close),
        Swing(door::Swing),
    }

    pub enum Effect {
        Entered,
        Halted,
    }

    #[state_machine(initial = Superstate::doorway(), context = HallContext, effect = Effect)]
    impl Hall {
        #[submachine(
            machine = door::Door,
            field = door,
            context = map_context,
            exit_action = exit_doorway,
            exit_point_handler = door_closed
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) | Event::Swing(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_closed(&self, exit_point: door::DoorExit) -> Outcome<Self> {
            match exit_point {
                door::DoorExit::Closed => match self.answer {
                    Answer::Enter => Transition(State::inside().into(), Effect::Entered),
                    Answer::Decline => Handled,
                    Answer::Halt => Transition(Target::Terminate, Effect::Halted),
                },
            }
        }

        #[state(entry_action = enter_inside)]
        fn inside() -> Outcome<Self> {
            Super
        }

        #[action]
        fn exit_doorway() {
            trace::record("doorway exit");
        }

        #[action]
        fn enter_inside() {
            trace::record("inside enter");
        }

        #[effect_handler]
        async fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Entered => "effect entered",
                Effect::Halted => "effect halted",
            });
            pending_once().await;
        }
    }
}

mod mixed_hall {
    use sotu::prelude::*;

    use super::hall::{HallContext, map_context};
    use super::{blocking_door, pending_once, trace};

    /// An awaitable parent of the blocking door, which answers the door's exit
    /// by entering.
    #[derive(Default)]
    pub struct Hall {
        pub door: Option<blocking_door::Door>,
    }

    #[derive(Event)]
    pub enum Event {
        Close(blocking_door::Close),
        Swing(blocking_door::Swing),
    }

    pub enum Effect {
        Entered,
    }

    #[state_machine(initial = Superstate::doorway(), context = HallContext, effect = Effect)]
    impl Hall {
        #[submachine(
            machine = blocking_door::Door,
            field = door,
            context = map_context,
            exit_action = exit_doorway,
            exit_point_handler = door_closed
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) | Event::Swing(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_closed(exit_point: blocking_door::DoorExit) -> Outcome<Self> {
            match exit_point {
                blocking_door::DoorExit::Closed => {
                    Transition(State::inside().into(), Effect::Entered)
                }
            }
        }

        #[state(entry_action = enter_inside)]
        fn inside() -> Outcome<Self> {
            Super
        }

        #[action]
        fn exit_doorway() {
            trace::record("doorway exit");
        }

        #[action]
        fn enter_inside() {
            trace::record("inside enter");
        }

        #[effect_handler]
        async fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Entered => "effect entered",
            });
            pending_once().await;
        }
    }
}

// MARK: Three Levels

mod inner {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    /// The innermost of three levels, which exits on `Go`.
    #[derive(Default)]
    pub struct Inner;

    pub struct Go;

    /// An event that every level defers and no step records.
    pub struct Ignore;

    #[derive(Event)]
    pub enum Event {
        Go(Go),
        Ignore(Ignore),
    }

    pub enum InnerExit {
        Out,
    }

    pub enum InnerEffect {
        Leave,
    }

    #[state_machine(initial = State::deep(), effect = InnerEffect, exit_point = InnerExit)]
    impl Inner {
        #[state(exit_action = exit_deep)]
        fn deep(event: &Event) -> Outcome<Self> {
            match event {
                Event::Go(_) => Transition(Target::ExitPoint(InnerExit::Out), InnerEffect::Leave),
                Event::Ignore(_) => Super,
            }
        }

        #[action]
        fn exit_deep() {
            trace::record("exit deep");
        }

        #[effect_handler]
        async fn apply() {
            trace::record("effect inner");
            pending_once().await;
        }
    }
}

mod middle {
    use sotu::prelude::*;

    use super::{inner, pending_once, trace};

    /// A level that answers the exit of `Inner` with its own exit.
    #[derive(Default)]
    pub struct Middle {
        pub core: Option<inner::Inner>,
    }

    #[derive(Event)]
    pub enum Event {
        Go(inner::Go),
        Ignore(inner::Ignore),
    }

    pub enum MiddleExit {
        Out,
    }

    pub enum MiddleEffect {
        Pass,
    }

    #[state_machine(initial = Superstate::core(), effect = MiddleEffect, exit_point = MiddleExit)]
    impl Middle {
        #[submachine(
            machine = inner::Inner,
            field = core,
            exit_action = exit_core,
            exit_point_handler = core_exited
        )]
        fn core(event: &Event) -> Outcome<Self> {
            match event {
                Event::Go(_) | Event::Ignore(_) => Super,
            }
        }

        #[exit_point_handler]
        fn core_exited(exit_point: inner::InnerExit) -> Outcome<Self> {
            match exit_point {
                inner::InnerExit::Out => {
                    Transition(Target::ExitPoint(MiddleExit::Out), MiddleEffect::Pass)
                }
            }
        }

        #[action]
        fn exit_core() {
            trace::record("exit core");
        }

        #[effect_handler]
        async fn apply() {
            trace::record("effect middle");
            pending_once().await;
        }
    }
}

mod outer {
    use sotu::prelude::*;

    use super::{inner, middle, pending_once, trace};

    /// The root of three levels, which answers the exit of `Middle` with a
    /// transition to `done`.
    #[derive(Default)]
    pub struct Outer {
        pub shell: Option<middle::Middle>,
    }

    #[derive(Event)]
    pub enum Event {
        Go(inner::Go),
        Ignore(inner::Ignore),
    }

    pub enum OuterEffect {
        Arrive,
    }

    #[state_machine(
        initial = Superstate::shell(),
        effect = OuterEffect,
        before_transition = Self::before
    )]
    impl Outer {
        fn before(&mut self, _source: &State, _target: &State) {
            trace::record("before transition");
        }

        #[submachine(
            machine = middle::Middle,
            field = shell,
            exit_action = exit_shell,
            exit_point_handler = shell_exited
        )]
        fn shell(event: &Event) -> Outcome<Self> {
            match event {
                Event::Go(_) | Event::Ignore(_) => Super,
            }
        }

        #[exit_point_handler]
        fn shell_exited(exit_point: middle::MiddleExit) -> Outcome<Self> {
            match exit_point {
                middle::MiddleExit::Out => Transition(State::done().into(), OuterEffect::Arrive),
            }
        }

        #[state(entry_action = enter_done)]
        fn done() -> Outcome<Self> {
            Super
        }

        #[action]
        fn exit_shell() {
            trace::record("exit shell");
        }

        #[action]
        fn enter_done() {
            trace::record("enter done");
        }

        #[effect_handler]
        async fn apply() {
            trace::record("effect outer");
            pending_once().await;
        }
    }
}

// MARK: Unit Parent

mod slow_door {
    use sotu::prelude::*;

    use super::{pending_once, trace};

    /// A door whose only effect suspends once.
    #[derive(Default)]
    pub struct Door;

    pub struct Close;

    /// An event that every level defers and no step records.
    pub struct Ignore;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
        Ignore(Ignore),
    }

    pub enum DoorExit {
        Closed,
    }

    pub enum DoorEffect {
        Closing,
    }

    #[state_machine(initial = State::ajar(), effect = DoorEffect, exit_point = DoorExit)]
    impl Door {
        #[state(exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => {
                    Transition(Target::ExitPoint(DoorExit::Closed), DoorEffect::Closing)
                }
                Event::Ignore(_) => Super,
            }
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }

        #[effect_handler]
        async fn apply() {
            trace::record("door effect closing");
            pending_once().await;
        }
    }
}

mod unit_parent {
    use sotu::prelude::*;

    use super::{slow_door, trace};

    /// A parent without an effect type, awaitable through its flag alone.
    #[derive(Default)]
    pub struct Hall {
        pub door: Option<slow_door::Door>,
    }

    #[derive(Event)]
    pub enum Event {
        Close(slow_door::Close),
        Ignore(slow_door::Ignore),
    }

    #[state_machine(initial = Superstate::doorway(), awaitable)]
    impl Hall {
        #[submachine(
            machine = slow_door::Door,
            field = door,
            exit_action = exit_doorway,
            exit_point_handler = door_closed
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) | Event::Ignore(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_closed(exit_point: slow_door::DoorExit) -> Outcome<Self> {
            match exit_point {
                slow_door::DoorExit::Closed => Transition(State::inside().into(), ()),
            }
        }

        #[state(entry_action = enter_inside)]
        fn inside() -> Outcome<Self> {
            Super
        }

        #[action]
        fn exit_doorway() {
            trace::record("doorway exit");
        }

        #[action]
        fn enter_inside() {
            trace::record("inside enter");
        }
    }
}

// MARK: Crossing Tests

/// Return an initialized `Hall` that answers the door's exit as `answer` says,
/// together with its context, with an empty trace.
fn started_hall(answer: hall::Answer) -> (InitializedStateMachine<hall::Hall>, hall::HallContext) {
    let mut context = hall::HallContext { door_effects: 0 };
    let machine = block_on(
        hall::Hall::new(answer)
            .uninitialized_state_machine()
            .init(&mut context),
    );

    trace::take();

    (machine, context)
}

#[test]
fn exit_point_crossing_runs_child_effect_before_mount_exit() {
    let (mut machine, mut context) = started_hall(hall::Answer::Enter);

    block_on(machine.handle(door::Close, &mut context));

    assert_eq!(
        trace::take(),
        [
            "door exit ajar",
            "door effect closing",
            "doorway exit",
            "effect entered",
            "inside enter",
        ]
    );
}

#[test]
fn awaitable_parent_runs_blocking_child_effect_in_order() {
    let mut context = hall::HallContext { door_effects: 0 };
    let mut machine = block_on(
        mixed_hall::Hall::default()
            .uninitialized_state_machine()
            .init(&mut context),
    );

    trace::take();

    block_on(machine.handle(blocking_door::Close, &mut context));

    assert_eq!(
        trace::take(),
        [
            "door exit ajar",
            "door effect closing",
            "doorway exit",
            "effect entered",
            "inside enter",
        ]
    );
}

#[test]
fn child_internal_effect_uses_child_storage_and_mapped_context() {
    let (mut machine, mut context) = started_hall(hall::Answer::Enter);

    block_on(machine.handle(door::Swing, &mut context));

    assert_eq!(trace::take(), ["door exit ajar", "door effect closing"]);
    assert_eq!(context.door_effects, 1);
    assert_eq!(machine.door.as_ref().map(|door| door.applied), Some(1));
}

#[test]
fn declined_crossing_runs_no_effect_and_no_exit_action() {
    let (mut machine, mut context) = started_hall(hall::Answer::Decline);

    block_on(machine.handle(door::Close, &mut context));

    assert_eq!(trace::take(), Vec::<&str>::new());
    assert!(matches!(
        machine.state(),
        hall::State::Doorway(door::State::Ajar {})
    ));
    assert_eq!(machine.door.as_ref().map(|door| door.applied), Some(0));
}

#[test]
fn terminate_after_crossing_runs_child_effect_then_handler_effect() {
    let (mut machine, mut context) = started_hall(hall::Answer::Halt);

    let termination = block_on(machine.handle(door::Close, &mut context));

    assert_eq!(termination, Some(&Termination::Terminated));
    assert_eq!(
        trace::take(),
        ["door exit ajar", "door effect closing", "effect halted"]
    );
}

// MARK: Two Level Tests

/// Return an initialized `Outer` with an empty trace.
fn started_outer() -> InitializedStateMachine<outer::Outer> {
    let machine = block_on(
        outer::Outer::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );

    trace::take();

    machine
}

/// Drop the future of a two level crossing after `polls` polls, which suspends
/// it in the effect of that number, then resume it and return the whole trace.
fn trace_of_interrupted_crossing(polls: usize) -> Vec<&'static str> {
    let mut machine = started_outer();

    let completed = poll_then_drop(machine.handle(inner::Go, &mut ()), polls);

    assert!(!completed);

    block_on(machine.handle(inner::Ignore, &mut ()));

    trace::take()
}

#[test]
fn two_level_crossing_runs_three_effects_innermost_first() {
    let mut machine = started_outer();

    block_on(machine.handle(inner::Go, &mut ()));

    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit deep",
            "effect inner",
            "exit core",
            "effect middle",
            "exit shell",
            "effect outer",
            "enter done",
        ]
    );
}

#[test]
fn dropped_inner_effect_resumes_once() {
    assert_eq!(
        trace_of_interrupted_crossing(1),
        [
            "before transition",
            "exit deep",
            "effect inner",
            "effect inner",
            "exit core",
            "effect middle",
            "exit shell",
            "effect outer",
            "enter done",
        ]
    );
}

#[test]
fn dropped_middle_effect_resumes_once() {
    assert_eq!(
        trace_of_interrupted_crossing(2),
        [
            "before transition",
            "exit deep",
            "effect inner",
            "exit core",
            "effect middle",
            "effect middle",
            "exit shell",
            "effect outer",
            "enter done",
        ]
    );
}

#[test]
fn dropped_outer_effect_resumes_once() {
    assert_eq!(
        trace_of_interrupted_crossing(3),
        [
            "before transition",
            "exit deep",
            "effect inner",
            "exit core",
            "effect middle",
            "exit shell",
            "effect outer",
            "effect outer",
            "enter done",
        ]
    );
}

#[test]
fn resume_completes_interrupted_exit_point_crossing() {
    let mut machine = started_outer();

    // The first poll suspends inside the effect of `Inner`.
    assert!(!poll_then_drop(machine.handle(inner::Go, &mut ()), 1));
    assert!(machine.is_pending());
    assert!(matches!(machine.state(), outer::State::Shell(_)));
    assert!(machine.shell.is_some());

    assert_eq!(block_on(machine.resume(&mut ())), None);

    assert!(!machine.is_pending());
    assert!(matches!(machine.state(), outer::State::Done {}));
    assert!(machine.shell.is_none());
    assert_eq!(
        trace::take(),
        [
            "before transition",
            "exit deep",
            "effect inner",
            "effect inner",
            "exit core",
            "effect middle",
            "exit shell",
            "effect outer",
            "enter done",
        ]
    );
}

// MARK: Unit Parent Tests

#[test]
fn unit_parent_adds_no_resumption_point_after_child_effect() {
    let mut machine = block_on(
        unit_parent::Hall::default()
            .uninitialized_state_machine()
            .init(&mut ()),
    );

    trace::take();

    let completed = poll_then_drop(machine.handle(slow_door::Close, &mut ()), 1);

    assert!(!completed);

    // The resumed child effect suspends once, so two polls complete the call
    // only if nothing after it suspends.
    let completed = poll_then_drop(machine.handle(slow_door::Ignore, &mut ()), 2);

    assert!(completed);
    assert_eq!(
        trace::take(),
        [
            "door exit ajar",
            "door effect closing",
            "door effect closing",
            "doorway exit",
            "inside enter",
        ]
    );
}
