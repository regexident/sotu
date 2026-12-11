use sotu::prelude::*;

// MARK: Lamp

// Every configuration change completes the active leaf, so `before` and
// `after` fire for `off` on initialization even though `off` has no completion
// function. `after` takes the context and counts the completions in it.

mod lamp {
    use sotu::prelude::*;

    pub struct Toggle;

    #[derive(Event)]
    pub enum Event {
        Toggle(Toggle),
    }

    #[derive(Default)]
    pub struct Lamp {
        pub log: Vec<&'static str>,
    }

    fn label(
        node: &StateOrSuperstate<'_, State, ()>,
        off: &'static str,
        on: &'static str,
    ) -> &'static str {
        match node {
            StateOrSuperstate::State(State::Off {}) => off,
            StateOrSuperstate::State(State::On {}) => on,
            StateOrSuperstate::Superstate(()) => unreachable!("the lamp has no superstates"),
        }
    }

    #[state_machine(
        initial = State::off(),
        context = u32,
        before_completion = Self::before,
        after_completion = Self::after
    )]
    impl Lamp {
        fn before(&mut self, node: StateOrSuperstate<'_, State, ()>) {
            self.log.push(label(&node, "before off", "before on"));
        }

        fn after(&mut self, node: StateOrSuperstate<'_, State, ()>, context: &mut u32) {
            self.log.push(label(&node, "after off", "after on"));

            *context += 1;
        }

        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Transition(State::on().into(), ()),
            }
        }

        #[state(completion = on_done)]
        fn on(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Transition(State::off().into(), ()),
            }
        }

        #[completion]
        fn on_done(&mut self) -> Outcome<Self> {
            self.log.push("complete on");

            Handled
        }
    }
}

#[test]
fn generated_completion_hooks_surround_the_completion_function() {
    let mut context = 0u32;

    let mut machine = lamp::Lamp::default()
        .uninitialized_state_machine()
        .init(&mut context);

    assert_eq!(machine.log, ["before off", "after off"]);
    assert_eq!(context, 1);

    machine.inner_mut().log.clear();
    machine.handle(lamp::Toggle, &mut context);

    assert_eq!(machine.log, ["before on", "complete on", "after on"]);
    assert_eq!(context, 2);
}

// MARK: Awaitable Lamp

// The same lamp with `async` hooks and no `awaitable` key, so only the hooks
// make the machine awaitable.

#[cfg(feature = "async")]
mod awaitable {
    use futures::executor::block_on;
    use sotu::prelude::*;

    mod lamp {
        use sotu::prelude::*;

        pub use super::super::lamp::{Event, Toggle};

        #[derive(Default)]
        pub struct Lamp {
            pub log: Vec<&'static str>,
        }

        fn label(
            node: &StateOrSuperstate<'_, State, ()>,
            off: &'static str,
            on: &'static str,
        ) -> &'static str {
            match node {
                StateOrSuperstate::State(State::Off {}) => off,
                StateOrSuperstate::State(State::On {}) => on,
                StateOrSuperstate::Superstate(()) => unreachable!("the lamp has no superstates"),
            }
        }

        #[state_machine(
            initial = State::off(),
            context = u32,
            before_completion = Self::before,
            after_completion = Self::after
        )]
        impl Lamp {
            async fn before(&mut self, node: StateOrSuperstate<'_, State, ()>) {
                self.log.push(label(&node, "before off", "before on"));
            }

            async fn after(&mut self, node: StateOrSuperstate<'_, State, ()>, context: &mut u32) {
                self.log.push(label(&node, "after off", "after on"));

                *context += 1;
            }

            #[state]
            fn off(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Toggle(_) => Transition(State::on().into(), ()),
                }
            }

            #[state(completion = on_done)]
            fn on(event: &Event) -> Outcome<Self> {
                match event {
                    Event::Toggle(_) => Transition(State::off().into(), ()),
                }
            }

            #[completion]
            fn on_done(&mut self) -> Outcome<Self> {
                self.log.push("complete on");

                Handled
            }
        }
    }

    #[test]
    fn async_completion_hooks_are_awaited() {
        let mut context = 0u32;

        let mut machine = block_on(
            lamp::Lamp::default()
                .uninitialized_state_machine()
                .init(&mut context),
        );

        assert_eq!(machine.log, ["before off", "after off"]);
        assert_eq!(context, 1);

        machine.inner_mut().log.clear();
        block_on(machine.handle(lamp::Toggle, &mut context));

        assert_eq!(machine.log, ["before on", "complete on", "after on"]);
        assert_eq!(context, 2);
    }
}
