use sotu::prelude::*;

/// The effect handler borrows the shared storage mutably and declares the
/// context ahead of the effect.
mod exclusive {
    use sotu::prelude::*;

    pub struct Log(pub &'static str);

    #[derive(Default)]
    pub struct Lamp {
        entries: Vec<&'static str>,
    }

    #[state_machine(initial = State::idle(), context = Vec<&'static str>, effect = Log)]
    impl Lamp {
        #[effect_handler]
        fn apply(&mut self, context: &mut Vec<&'static str>, effect: &Log) {
            self.entries.push(effect.0);
            context.push(effect.0);
        }

        #[state]
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log("idle"))
        }
    }
}

/// The effect handler borrows the shared storage immutably and takes the effect
/// only.
mod shared {
    use sotu::prelude::*;

    pub struct Log(pub u8);

    pub struct Lamp {
        pub limit: u8,
    }

    #[state_machine(initial = State::idle(), effect = Log)]
    impl Lamp {
        #[effect_handler]
        fn apply(&self, effect: &Log) {
            assert!(effect.0 <= self.limit);
        }

        #[state]
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log(0))
        }
    }
}

/// The effect handler has no receiver and renames its effect input.
mod detached {
    use sotu::prelude::*;

    pub struct Log(pub u8);

    pub struct Lamp;

    #[state_machine(initial = State::idle(), effect = Log, effect_identifier = change)]
    impl Lamp {
        #[effect_handler]
        fn apply(change: &Log) {
            assert_eq!(change.0, 0);
        }

        #[state]
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log(0))
        }
    }
}

fn main() {
    let mut exclusive = exclusive::Lamp::default().state_machine();
    exclusive.handle((), &mut Vec::new());

    let mut shared = shared::Lamp { limit: 1 }.state_machine();
    shared.handle((), &mut ());

    let mut detached = detached::Lamp.state_machine();
    detached.handle((), &mut ());
}
