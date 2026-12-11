mod common;

use common::trace;
use sotu::prelude::*;

// MARK: Kettle

// `Boiled` is a final state at the top level, so entering it completes the
// machine. `Poured` is a final state inside `pouring`, which records every
// event that reaches it, so a trace shows where dispatch from `Poured` starts.

mod kettle {
    use sotu::prelude::*;

    use super::trace;

    pub struct Kettle;

    pub struct Boil;

    pub struct Pour;

    pub struct Ignore;

    #[derive(Event)]
    pub enum Event {
        Boil(Boil),
        Pour(Pour),
        Ignore(Ignore),
    }

    #[state_machine(initial = State::heating(), state(derive(Debug, PartialEq)))]
    impl Kettle {
        #[state]
        fn heating(event: &Event) -> Outcome<Self> {
            match event {
                Event::Boil(_) => Transition(State::boiled().into(), ()),
                Event::Pour(_) => Transition(State::filling().into(), ()),
                Event::Ignore(_) => Handled,
            }
        }

        #[final_state]
        fn boiled() {}

        #[superstate]
        fn pouring(event: &Event) -> Outcome<Self> {
            match event {
                Event::Boil(_) | Event::Pour(_) | Event::Ignore(_) => {
                    trace::record("pouring handler");

                    Handled
                }
            }
        }

        #[state(superstate = pouring)]
        fn filling(event: &Event) -> Outcome<Self> {
            match event {
                Event::Pour(_) => Transition(State::poured().into(), ()),
                Event::Boil(_) | Event::Ignore(_) => Super,
            }
        }

        /// The cup is full.
        #[final_state(superstate = pouring)]
        fn poured() {}
    }
}

// MARK: Mug

// A machine whose initial state is a top-level final state.

mod mug {
    use sotu::prelude::*;

    pub struct Mug;

    #[state_machine(initial = State::empty())]
    impl Mug {
        #[final_state]
        fn empty() {}
    }
}

#[test]
fn generated_top_level_final_state_completes_the_machine() {
    let mut machine = kettle::Kettle.state_machine();

    let termination = machine.handle(kettle::Boil, &mut ());

    assert_eq!(termination, Some(&Termination::Completed));
    assert_eq!(machine.state(), &kettle::State::Boiled {});
}

#[test]
fn generated_final_state_defers_dispatch_to_its_superstate() {
    let mut machine = kettle::Kettle.state_machine();

    machine.handle(kettle::Pour, &mut ());
    machine.handle(kettle::Pour, &mut ());

    assert_eq!(machine.state(), &kettle::State::Poured {});
    assert!(trace::take().is_empty());

    let termination = machine.handle(kettle::Ignore, &mut ());

    assert_eq!(trace::take(), ["pouring handler"]);
    assert_eq!(termination, None);
}

#[test]
fn generated_final_state_handler_defers_to_its_parent() {
    let mut state = kettle::State::poured();

    let outcome = state.call_handler(
        &mut kettle::Kettle,
        &kettle::Event::Ignore(kettle::Ignore),
        &mut (),
    );

    assert!(matches!(outcome, Outcome::Super));
    assert!(state.is_final());
    assert!(!kettle::State::filling().is_final());
}

#[test]
fn machine_initialized_into_a_final_state_completes() {
    let machine = mug::Mug.uninitialized_state_machine().init(&mut ());

    assert_eq!(machine.termination(), Some(&Termination::Completed));
}

// MARK: Awaitable Kettle

// The kettle above with the `awaitable` key, sharing its events.

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::prelude::*;

    use super::kettle::{Boil, Ignore, Pour};
    use super::trace;

    mod kettle {
        use sotu::prelude::*;

        use super::super::kettle::Event;
        use super::trace;

        pub struct Kettle;

        #[state_machine(initial = State::heating(), state(derive(Debug, PartialEq)), awaitable)]
        impl Kettle {
            #[state]
            fn heating(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Boil(_) => Transition(State::boiled().into(), ()),
                    Event::Pour(_) => Transition(State::filling().into(), ()),
                    Event::Ignore(_) => Handled,
                }
            }

            #[final_state]
            fn boiled() {}

            #[superstate]
            fn pouring(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Boil(_) | Event::Pour(_) | Event::Ignore(_) => {
                        trace::record("pouring handler");

                        Handled
                    }
                }
            }

            #[state(superstate = pouring)]
            fn filling(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Pour(_) => Transition(State::poured().into(), ()),
                    Event::Boil(_) | Event::Ignore(_) => Super,
                }
            }

            /// The cup is full.
            #[final_state(superstate = pouring)]
            fn poured() {}
        }
    }

    #[test]
    fn generated_top_level_final_state_completes_the_machine() {
        let mut machine = kettle::Kettle.state_machine();

        let termination = block_on(machine.handle(Boil, &mut ()));

        assert_eq!(termination, Some(&Termination::Completed));
        assert_eq!(machine.state(), &kettle::State::Boiled {});
    }

    #[test]
    fn generated_final_state_defers_dispatch_to_its_superstate() {
        let mut machine = kettle::Kettle.state_machine();

        block_on(machine.handle(Pour, &mut ()));
        block_on(machine.handle(Pour, &mut ()));

        assert_eq!(machine.state(), &kettle::State::Poured {});
        assert!(trace::take().is_empty());

        let termination = block_on(machine.handle(Ignore, &mut ()));

        assert_eq!(trace::take(), ["pouring handler"]);
        assert_eq!(termination, None);
    }
}
