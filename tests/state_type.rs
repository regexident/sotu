//! Tests of the generated `State` type: its visibility, its derives and its
//! documentation lint.
//!
//! The machines in this file are public and reachable from the crate root, and
//! the crate denies missing documentation. The generated `State` type and its
//! variants have no documentation, because the user cannot write it, so the type
//! has to allow the lint for the crate to compile.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

/// The events of the machines in this file.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Press;

// MARK: Documentation lint

/// A machine whose `State` type is reachable from the crate root.
pub mod reachable {
    use super::*;

    /// The machine.
    pub struct Lamp;

    #[state_machine(initial = State::Off)]
    impl Lamp {
        #[state]
        fn off(event: &Press) -> Outcome<Self> {
            let Press = event;

            Transition(State::On.into())
        }

        #[state]
        fn on(event: &Press) -> Outcome<Self> {
            let Press = event;

            Transition(State::Dim { level: 3 }.into())
        }

        // This state has data, so that its variant has a field without a
        // documentation comment.
        #[state]
        fn dim(event: &Press, level: &mut u8) -> Outcome<Self> {
            let Press = event;

            *level -= 1;

            if *level == 0 {
                Transition(State::Off.into())
            } else {
                Handled
            }
        }
    }
}

#[test]
fn public_machine_with_a_reachable_state_type_compiles_under_missing_docs() {
    let mut machine = reachable::Lamp.state_machine().init(&mut ());

    assert!(matches!(machine.state(), Some(reachable::State::Off)));

    // Off to On, On to Dim with level 3, and one press in Dim.
    for _ in 0..3 {
        let _ = machine
            .handle(Press, &mut ())
            .expect("the lamp cannot fail");
    }

    assert!(matches!(
        machine.state(),
        Some(reachable::State::Dim { level: 2 })
    ));
}

// MARK: Derives

/// A machine whose `State` type derives traits.
pub mod derived {
    use super::*;

    /// The machine.
    pub struct Lamp;

    #[state_machine(initial = State::Off, derive(Clone, PartialEq, Debug))]
    impl Lamp {
        #[state]
        fn off(event: &Press) -> Outcome<Self> {
            let Press = event;

            Handled
        }

        #[state]
        fn on(event: &Press) -> Outcome<Self> {
            let Press = event;

            Handled
        }
    }
}

#[test]
fn derive_key_gives_the_state_type_the_listed_traits() {
    use derived::State;

    let first = State::Off;
    let copy = first.clone();

    assert_eq!(first, copy);
    assert_ne!(first, State::On);
    assert_eq!(format!("{:?}", State::On), "On");
}

// MARK: Visibility

/// A machine in the crate whose `State` type is visible in the crate only.
mod restricted {
    use super::*;

    pub(crate) struct Lamp;

    #[state_machine(initial = State::Off, visibility = pub(crate))]
    impl Lamp {
        #[state]
        fn off(event: &Press) -> Outcome<Self> {
            let Press = event;

            Handled
        }
    }
}

// The compiler rejects a crate-private type in the interface of a public
// machine, so this machine has to be crate-private too. The test shows that the
// key leaves such a machine working. The tokens of the visibility are asserted
// in the unit tests of the generator.
#[test]
fn machine_with_a_crate_visible_state_type_runs() {
    let mut machine = restricted::Lamp.state_machine().init(&mut ());

    let _ = machine
        .handle(Press, &mut ())
        .expect("the lamp cannot fail");

    assert!(matches!(machine.state(), Some(restricted::State::Off)));
}
