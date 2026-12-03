mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Machines

mod door {
    use sotu::prelude::*;

    use super::trace;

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

mod hall {
    use sotu::prelude::*;

    use super::{door, trace};

    pub struct HallContext {
        pub door_effects: u32,
    }

    /// Lend the door the counter of its effects.
    fn map_context(context: &mut HallContext) -> &mut u32 {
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
        fn apply(effect: &Effect) {
            trace::record(match effect {
                Effect::Entered => "effect entered",
                Effect::Halted => "effect halted",
            });
        }
    }
}

mod inner {
    use sotu::prelude::*;

    use super::trace;

    /// The innermost of three levels, which exits on `Go`.
    #[derive(Default)]
    pub struct Inner;

    pub struct Go;

    #[derive(Event)]
    pub enum Event {
        Go(Go),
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
            }
        }

        #[action]
        fn exit_deep() {
            trace::record("exit deep");
        }

        #[effect_handler]
        fn apply() {
            trace::record("effect inner");
        }
    }
}

mod middle {
    use sotu::prelude::*;

    use super::{inner, trace};

    /// A level that answers the exit of `Inner` with its own exit.
    #[derive(Default)]
    pub struct Middle {
        pub core: Option<inner::Inner>,
    }

    #[derive(Event)]
    pub enum Event {
        Go(inner::Go),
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
                Event::Go(_) => Super,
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
        fn apply() {
            trace::record("effect middle");
        }
    }
}

mod outer {
    use sotu::prelude::*;

    use super::{inner, middle, trace};

    /// The root of three levels, which answers the exit of `Middle` with a
    /// transition to `done`.
    #[derive(Default)]
    pub struct Outer {
        pub shell: Option<middle::Middle>,
    }

    #[derive(Event)]
    pub enum Event {
        Go(inner::Go),
    }

    pub enum OuterEffect {
        Arrive,
    }

    #[state_machine(initial = Superstate::shell(), effect = OuterEffect)]
    impl Outer {
        #[submachine(
            machine = middle::Middle,
            field = shell,
            exit_action = exit_shell,
            exit_point_handler = shell_exited
        )]
        fn shell(event: &Event) -> Outcome<Self> {
            match event {
                Event::Go(_) => Super,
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
        fn apply() {
            trace::record("effect outer");
        }
    }
}

mod plain_door {
    use sotu::prelude::*;

    use super::trace;

    /// A door whose machine declares no effect type.
    #[derive(Default)]
    pub struct Door;

    pub struct Close;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
    }

    pub enum DoorExit {
        Closed,
    }

    #[state_machine(
        initial = State::ajar(),
        context = &'ctx mut u32,
        exit_point = DoorExit
    )]
    impl Door {
        #[state(exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
            }
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }
    }
}

mod plain_hall {
    use sotu::prelude::*;

    use super::{plain_door, trace};

    #[derive(Default)]
    pub struct HallContext {
        pub door_effects: u32,
    }

    fn map_context(context: &mut HallContext) -> &mut u32 {
        &mut context.door_effects
    }

    /// A hall whose machine declares no effect type.
    #[derive(Default)]
    pub struct Hall {
        pub door: Option<plain_door::Door>,
    }

    #[derive(Event)]
    pub enum Event {
        Close(plain_door::Close),
    }

    #[state_machine(initial = Superstate::doorway(), context = HallContext)]
    impl Hall {
        #[submachine(
            machine = plain_door::Door,
            field = door,
            context = map_context,
            exit_action = exit_doorway,
            exit_point_handler = door_closed
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_closed(exit_point: plain_door::DoorExit) -> Outcome<Self> {
            match exit_point {
                plain_door::DoorExit::Closed => Transition(State::inside().into(), ()),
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

mod unit_door {
    use sotu::prelude::*;

    use super::trace;

    /// A door whose effect type is `()`.
    #[derive(Default)]
    pub struct Door;

    pub struct Close;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
    }

    pub enum DoorExit {
        Closed,
    }

    #[state_machine(
        initial = State::ajar(),
        context = &'ctx mut u32,
        effect = (),
        exit_point = DoorExit
    )]
    impl Door {
        #[state(exit_action = exit_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
            }
        }

        #[action]
        fn exit_ajar() {
            trace::record("door exit ajar");
        }

        #[effect_handler]
        fn apply() {}
    }
}

mod unit_hall {
    use sotu::prelude::*;

    use super::{trace, unit_door};

    #[derive(Default)]
    pub struct HallContext {
        pub door_effects: u32,
    }

    fn map_context(context: &mut HallContext) -> &mut u32 {
        &mut context.door_effects
    }

    /// A hall whose effect type is `()`.
    #[derive(Default)]
    pub struct Hall {
        pub door: Option<unit_door::Door>,
    }

    #[derive(Event)]
    pub enum Event {
        Close(unit_door::Close),
    }

    #[state_machine(initial = Superstate::doorway(), context = HallContext, effect = ())]
    impl Hall {
        #[submachine(
            machine = unit_door::Door,
            field = door,
            context = map_context,
            exit_action = exit_doorway,
            exit_point_handler = door_closed
        )]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_closed(exit_point: unit_door::DoorExit) -> Outcome<Self> {
            match exit_point {
                unit_door::DoorExit::Closed => Transition(State::inside().into(), ()),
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
        fn apply() {}
    }
}

// MARK: Tests

/// Return an initialized `Hall` that answers the door's exit as `answer` says,
/// together with its context, with an empty trace.
fn started_hall(answer: hall::Answer) -> (InitializedStateMachine<hall::Hall>, hall::HallContext) {
    let mut context = hall::HallContext { door_effects: 0 };
    let machine = hall::Hall::new(answer)
        .uninitialized_state_machine()
        .init(&mut context);

    trace::take();

    (machine, context)
}

#[test]
fn exit_point_crossing_runs_child_effect_before_mount_exit() {
    let (mut machine, mut context) = started_hall(hall::Answer::Enter);

    machine.handle(door::Close, &mut context);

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
fn two_level_crossing_runs_three_effects_innermost_first() {
    let mut machine = outer::Outer::default()
        .uninitialized_state_machine()
        .init(&mut ());

    trace::take();

    machine.handle(inner::Go, &mut ());

    assert_eq!(
        trace::take(),
        [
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
fn child_internal_effect_uses_child_storage_and_mapped_context() {
    let (mut machine, mut context) = started_hall(hall::Answer::Enter);

    machine.handle(door::Swing, &mut context);

    assert_eq!(trace::take(), ["door exit ajar", "door effect closing"]);
    assert_eq!(context.door_effects, 1);
    assert_eq!(machine.door.as_ref().map(|door| door.applied), Some(1));
}

#[test]
fn declined_crossing_runs_no_effect_and_no_exit_action() {
    let (mut machine, mut context) = started_hall(hall::Answer::Decline);

    machine.handle(door::Close, &mut context);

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

    let termination = machine.handle(door::Close, &mut context);

    assert_eq!(termination, Some(&Termination::Terminated));
    assert_eq!(
        trace::take(),
        ["door exit ajar", "door effect closing", "effect halted"]
    );
}

#[test]
fn unit_effect_machine_matches_machine_without_effects() {
    let expected = ["door exit ajar", "doorway exit", "inside enter"];

    let mut context = plain_hall::HallContext::default();
    let mut machine = plain_hall::Hall::default()
        .uninitialized_state_machine()
        .init(&mut context);

    trace::take();

    machine.handle(plain_door::Close, &mut context);

    assert_eq!(trace::take(), expected);

    let mut context = unit_hall::HallContext::default();
    let mut machine = unit_hall::Hall::default()
        .uninitialized_state_machine()
        .init(&mut context);

    trace::take();

    machine.handle(unit_door::Close, &mut context);

    assert_eq!(trace::take(), expected);
}
