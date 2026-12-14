#![deny(warnings)]

//! Compiles parents whose event enum has no variants together with a mount, so
//! that every warning in their expansion fails the build.

mod gate {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Gate;

    #[derive(Event)]
    pub enum Event {}

    #[state_machine(initial = State::shut())]
    impl Gate {
        #[state]
        fn shut(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

mod yard {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Yard {
        pub gate: Option<super::gate::Gate>,
    }

    #[derive(Event)]
    pub enum Event {}

    #[state_machine(initial = Superstate::gated())]
    impl Yard {
        #[submachine(machine = super::gate::Gate, field = gate)]
        fn gated(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

#[cfg(feature = "async")]
mod dock {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Dock {
        pub gate: Option<super::gate::Gate>,
    }

    #[derive(Event)]
    pub enum Event {}

    #[state_machine(initial = Superstate::gated(), awaitable)]
    impl Dock {
        #[submachine(machine = super::gate::Gate, field = gate)]
        fn gated(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

#[test]
fn blocking_parent_with_uninhabited_event_mounts_child() {
    use sotu::prelude::*;

    let machine = yard::Yard::default()
        .uninitialized_state_machine()
        .init(&mut ());

    assert!(machine.gate.is_some());
}

#[cfg(feature = "async")]
#[test]
fn awaitable_parent_with_uninhabited_event_mounts_child() {
    use futures::executor::block_on;
    use sotu::prelude::*;

    let mut machine = dock::Dock::default().state_machine();

    block_on(machine.init(&mut ()));

    assert!(machine.gate.is_some());
}
