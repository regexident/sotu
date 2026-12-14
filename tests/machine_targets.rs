//! The targets that generated machines build, and the standard traits of
//! `Outcome`, `Target` and `StateTarget`.

use std::collections::HashSet;

use sotu::prelude::*;
use sotu::private::composite_target;

// MARK: Generated Targets

mod lamp {
    use sotu::prelude::*;

    pub struct Lamp;

    #[state_machine(initial = State::on(), state(derive(PartialEq, Debug)))]
    impl Lamp {
        #[state(superstate = powered)]
        fn on() -> Outcome<Self> {
            Transition(State::off().into(), ())
        }

        #[state(superstate = powered)]
        fn off() -> Outcome<Self> {
            Transition(State::on().into(), ())
        }

        #[superstate(initial = State::on())]
        fn powered() -> Outcome<Self> {
            Handled
        }
    }
}

mod shelf {
    use core::marker::PhantomData;

    use sotu::prelude::*;

    pub struct Shelf<T, U> {
        pub marker: PhantomData<(T, U)>,
    }

    // The superstate enum declares `T` alone, so it drops the bound that names
    // `U`.
    #[state_machine(initial = State::stocked(T::default()), state(derive(PartialEq, Debug)))]
    impl<T: Copy + Default + Into<U>, U> Shelf<T, U> {
        #[state(superstate = holding)]
        fn stocked(item: &mut T) -> Outcome<Self> {
            *item = T::default();

            Super
        }

        #[superstate(initial = State::stocked(T::default()))]
        fn holding(item: &mut T) -> Outcome<Self> {
            *item = T::default();

            Handled
        }
    }
}

#[test]
fn generated_leaf_conversion_names_the_leaf_and_differs_from_the_superstate_constructor() {
    use lamp::{Lamp, State, Superstate};

    assert_eq!(
        StateTarget::<Lamp>::from(State::on()),
        StateTarget::new(State::on())
    );
    assert_eq!(
        Target::<Lamp>::from(State::on()),
        Target::State(StateTarget::new(State::on()))
    );
    assert_ne!(Superstate::powered(), StateTarget::new(State::on()));
    assert_eq!(Superstate::powered().leaf(), &State::on());
}

#[test]
fn superstate_constructor_of_a_generic_machine_declares_the_remaining_bounds() {
    use shelf::{Shelf, State, Superstate};

    let target: StateTarget<Shelf<u8, u16>> = Superstate::holding();

    assert_eq!(target.into_leaf(), State::stocked(0));
}

// MARK: Standard Traits

/// A machine that implements none of the standard traits.
struct Plain;

impl Machine for Plain {
    type State = u8;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = u8;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(0)
    }
}

#[test]
fn outcome_of_a_machine_without_standard_traits_is_copy_and_hashable() {
    let outcomes: HashSet<_> = [
        Outcome::<Plain>::Handled,
        Outcome::Super,
        Outcome::Transition(StateTarget::new(1).into(), ()),
        Outcome::Transition(StateTarget::new(1).into(), ()),
        Outcome::LocalTransition(StateTarget::new(1).into(), ()),
        Outcome::Transition(Target::ExitPoint(1), ()),
    ]
    .into_iter()
    .collect();

    assert_eq!(
        outcomes,
        HashSet::from([
            Outcome::Handled,
            Outcome::Super,
            Outcome::Transition(StateTarget::new(1).into(), ()),
            Outcome::LocalTransition(StateTarget::new(1).into(), ()),
            Outcome::Transition(Target::ExitPoint(1), ()),
        ])
    );

    let outcome = Outcome::<Plain>::Transition(Target::Terminate, ());
    let copy = outcome;

    assert_eq!(outcome, copy);
}

#[test]
fn debug_output_names_variants_and_fields() {
    let outcomes: [Outcome<Plain>; 6] = [
        Handled,
        Super,
        Transition(StateTarget::new(1).into(), ()),
        LocalTransition(composite_target::<Plain>(2, 3).into(), ()),
        Transition(Target::ExitPoint(4), ()),
        Transition(Target::Terminate, ()),
    ];

    assert_eq!(
        format!("{outcomes:?}"),
        "[Handled, Super, \
         Transition(State(StateTarget { leaf: 1, vertex: Leaf }), ()), \
         LocalTransition(State(StateTarget { leaf: 2, vertex: Composite { depth: 3 } }), ()), \
         Transition(ExitPoint(4), ()), \
         Transition(Terminate, ())]"
    );
}
