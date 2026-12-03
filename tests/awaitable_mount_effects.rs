#![cfg(feature = "async")]

mod common;

use common::pending_once::pending_once;
use common::trace;
use futures::executor::block_on;
use sotu::awaitable::InitializedStateMachine;
use sotu::prelude::*;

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
