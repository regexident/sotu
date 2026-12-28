//! Tests of the types that `#[state_machine]` generates: the visibility, the
//! derives and the documentation lint of `State`, and the history storage of a
//! machine without history.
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

// MARK: Machines without history

/// A token without `Clone`, `Copy`, `Debug` or `Default`.
pub struct Token(u8);

/// A machine without history whose state data is not `Clone`.
mod without_history {
    use super::*;

    pub enum Input {
        Hold,
        Count,
        Leave,
    }

    pub struct Plain;

    #[state_machine(initial = State::Idle, event = Input)]
    impl Plain {
        #[state]
        fn idle(event: &Input) -> Outcome<Self> {
            match event {
                Input::Hold => Transition(State::Holding { token: Token(3) }.into()),
                _ => Unhandled,
            }
        }

        #[composite_state(initial = State::Holding { token: Token(1) })]
        fn outer(event: &Input) -> Outcome<Self> {
            match event {
                Input::Leave => Transition(State::Idle.into()),
                _ => Unhandled,
            }
        }

        #[state(parent = outer)]
        fn holding(event: &Input, token: &mut Token) -> Outcome<Self> {
            match event {
                Input::Count => {
                    token.0 += 1;

                    Handled
                }
                _ => Unhandled,
            }
        }
    }
}

/// Requires `M` to declare no history storage.
fn requires_no_history<M: sotu::Machine<History = ()>>() {}

#[test]
fn machine_without_history_needs_no_clone_for_its_data_and_has_no_storage() {
    use without_history::{Input, Plain, State};

    requires_no_history::<Plain>();

    let mut context = ();
    let mut machine = Plain.state_machine().init(&mut context);

    assert!(matches!(
        machine.handle(Input::Hold, &mut context),
        Ok(Response::Transitioned)
    ));
    assert!(matches!(
        machine.handle(Input::Count, &mut context),
        Ok(Response::Consumed)
    ));
    assert!(matches!(
        machine.state(),
        Some(State::Holding { token: Token(4) })
    ));
    assert!(matches!(
        machine.handle(Input::Leave, &mut context),
        Ok(Response::Transitioned)
    ));
    assert!(matches!(machine.state(), Some(State::Idle)));
}
