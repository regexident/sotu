//! Composition with a machine from another crate.
//!
//! The package "test-crates/door" defines a machine that knows no parent. Two
//! parents run it in a submachine state. `Hall` carries the event types of the
//! door and has the context of the door. `House` has events and a context of
//! its own, so it needs the keys `events` and `context`.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;
use sotu::{EventMap, Submachine};

/// What one event did.
#[derive(Eq, PartialEq, Debug)]
pub struct Step {
    transitioned: bool,
    parent: &'static str,
    door: Option<door::State>,
    trace: Vec<&'static str>,
}

// MARK: Derived event map and shared context

mod hall {
    use super::*;

    /// Comes to the door.
    #[derive(Debug)]
    pub struct Arrive;

    /// The events of the hall: its own event and each event type of the door.
    #[derive(Event, Debug)]
    pub enum Signal {
        Arrive(Arrive),
        Push(door::Push),
        Walk(door::Walk),
    }

    /// A parent that gives the door its own context.
    pub struct Hall {
        pub door: Submachine<door::Door>,
    }

    #[state_machine(initial = State::Outside, event = Signal, context = frame: door::Frame<'data>)]
    impl Hall {
        #[state]
        fn outside(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Arrive(_) => Transition(State::passage_via(door::Entry::Unlocked)),
                _ => Unhandled,
            }
        }

        #[submachine_state(
            machine = door::Door,
            field = door,
            entry = passage_entry,
            exit_point = after_door,
        )]
        fn passage() -> Outcome<Self> {
            Unhandled
        }

        fn passage_entry(frame: &mut door::Frame<'_>) {
            frame.log.push("passage.entry");
        }

        fn after_door(exit_point: door::Exit) -> Target<Self> {
            match exit_point {
                door::Exit::Through => State::Inside.into(),
            }
        }

        #[state(entry = inside_entry)]
        fn inside() -> Outcome<Self> {
            Unhandled
        }

        fn inside_entry(frame: &mut door::Frame<'_>) {
            frame.log.push("inside.entry");
        }
    }

    /// Sends the script to a new hall and returns what each event did.
    pub fn run() -> Vec<Step> {
        let mut lines = Vec::new();
        let mut machine = Hall {
            door: Submachine::new(door::Door),
        }
        .state_machine()
        .init(&mut door::Frame { log: &mut lines });

        [
            Signal::from(Arrive),
            Signal::from(door::Push),
            Signal::from(door::Walk),
        ]
        .map(|event| {
            let mut trace = Vec::new();
            let response = machine
                .handle(event, &mut door::Frame { log: &mut trace })
                .expect("the hall cannot fail");

            Step {
                transitioned: matches!(response, sotu::Response::Transitioned),
                parent: match machine.state() {
                    Some(State::Outside) => "Outside",
                    Some(State::Passage) => "Passage",
                    Some(State::Inside) => "Inside",
                    None => "None",
                },
                door: machine.door.state().copied(),
                trace,
            }
        })
        .into()
    }
}

// MARK: Own event map and own context

mod house {
    use super::*;

    /// The events of the house. None of them holds an event type of the door.
    #[derive(Debug)]
    pub enum Signal {
        Arrive,
        Shove,
        Stroll,
    }

    /// The context of the house. The context of the door is one part of it.
    pub struct Rooms<'data> {
        pub doorway: door::Frame<'data>,
    }

    struct DoorMap;

    impl EventMap<Signal, door::Signal> for DoorMap {
        fn project(event: Signal) -> Result<door::Signal, Signal> {
            match event {
                Signal::Shove => Ok(door::Push.into()),
                Signal::Stroll => Ok(door::Walk.into()),
                Signal::Arrive => Err(event),
            }
        }

        fn embed(event: door::Signal) -> Signal {
            match event {
                door::Signal::Push(_) => Signal::Shove,
                door::Signal::Walk(_) => Signal::Stroll,
            }
        }
    }

    /// A parent that converts its events and lends a part of its context.
    pub struct House {
        pub door: Submachine<door::Door>,
    }

    #[state_machine(initial = State::Outside, event = Signal, context = rooms: Rooms<'data>)]
    impl House {
        #[state]
        fn outside(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Arrive => Transition(State::passage_via(door::Entry::Unlocked)),
                _ => Unhandled,
            }
        }

        #[submachine_state(
            machine = door::Door,
            field = door,
            entry = passage_entry,
            events = DoorMap,
            context = doorway,
            exit_point = after_door,
        )]
        fn passage() -> Outcome<Self> {
            Unhandled
        }

        fn doorway<'a, 'ctx, 'data: 'ctx>(
            rooms: &'a mut Rooms<'data>,
        ) -> &'a mut door::Frame<'data> {
            &mut rooms.doorway
        }

        fn passage_entry(rooms: &mut Rooms<'_>) {
            rooms.doorway.log.push("passage.entry");
        }

        fn after_door(exit_point: door::Exit) -> Target<Self> {
            match exit_point {
                door::Exit::Through => State::Inside.into(),
            }
        }

        #[state(entry = inside_entry)]
        fn inside() -> Outcome<Self> {
            Unhandled
        }

        fn inside_entry(rooms: &mut Rooms<'_>) {
            rooms.doorway.log.push("inside.entry");
        }
    }

    /// Returns the context of the house whose door writes to `log`.
    fn rooms<'data>(log: &'data mut Vec<&'static str>) -> Rooms<'data> {
        Rooms {
            doorway: door::Frame { log },
        }
    }

    /// Sends the script to a new house and returns what each event did.
    pub fn run() -> Vec<Step> {
        let mut lines = Vec::new();
        let mut machine = House {
            door: Submachine::new(door::Door),
        }
        .state_machine()
        .init(&mut rooms(&mut lines));

        [Signal::Arrive, Signal::Shove, Signal::Stroll]
            .map(|event| {
                let mut trace = Vec::new();
                let response = machine
                    .handle(event, &mut rooms(&mut trace))
                    .expect("the house cannot fail");

                Step {
                    transitioned: matches!(response, sotu::Response::Transitioned),
                    parent: match machine.state() {
                        Some(State::Outside) => "Outside",
                        Some(State::Passage) => "Passage",
                        Some(State::Inside) => "Inside",
                        None => "None",
                    },
                    door: machine.door.state().copied(),
                    trace,
                }
            })
            .into()
    }
}

// sotu[verify submachine.context]
#[test]
fn a_door_of_another_crate_runs_the_same_in_a_parent_with_and_without_its_types() {
    // `Hall` gives the door its own context. `House` gives it the part that
    // the function of the key `context` returns. The entry point of the door
    // skips `Shut`, and its effect runs before the entry of `Ajar`.
    let expected = [
        Step {
            transitioned: true,
            parent: "Passage",
            door: Some(door::State::Ajar),
            trace: vec!["passage.entry", "door.unlatch", "ajar.entry"],
        },
        Step {
            transitioned: true,
            parent: "Passage",
            door: Some(door::State::Open),
            trace: vec!["ajar.exit", "door.swing", "open.entry"],
        },
        Step {
            transitioned: true,
            parent: "Inside",
            door: None,
            trace: vec!["open.exit", "inside.entry"],
        },
    ];

    assert_eq!(hall::run(), expected);
    assert_eq!(house::run(), expected);
}
