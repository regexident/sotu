//! Machines implemented by hand, each with a superstate and an effect.
//!
//! The imports of each module are limited to the items that such a machine
//! needs, so the file compiles only while the traits ask for nothing else.
//! Actions and effects record into the machine's own storage.

// MARK: Blocking

mod blocking_blinky {
    use core::convert::Infallible;

    use sotu::blocking::{IntoStateMachine, IntoStateMachineExt, State, Superstate};
    use sotu::{Machine, Outcome, StateTarget};

    struct Blinky {
        log: Vec<Step>,
        toggles: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Step {
        Exit(Light),
        Enter(Light),
        ExitPowered,
        EnterPowered,
        Effect(Log),
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Light {
        On,
        Off,
        Broken,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Log {
        Toggled(u8),
        Failed,
    }

    enum Event {
        Toggle,
        Fail,
    }

    enum BlinkyState {
        On,
        Off,
        Broken,
    }

    enum BlinkySuperstate {
        Powered,
    }

    impl BlinkyState {
        fn light(&self) -> Light {
            match self {
                BlinkyState::On => Light::On,
                BlinkyState::Off => Light::Off,
                BlinkyState::Broken => Light::Broken,
            }
        }
    }

    impl Machine for Blinky {
        type State = BlinkyState;
        type ExitPoint = Infallible;
        type Effect = Log;
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(BlinkyState::On)
        }
    }

    impl IntoStateMachine for Blinky {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = BlinkySuperstate;

        fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
            self.log.push(Step::Effect(*effect));
        }
    }

    impl State<Blinky> for BlinkyState {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            event: &Event,
            _context: &mut (),
        ) -> Outcome<Blinky> {
            let target = match (self, event) {
                (BlinkyState::On, Event::Toggle) => BlinkyState::Off,
                (BlinkyState::Off, Event::Toggle) => BlinkyState::On,
                (BlinkyState::On | BlinkyState::Off, Event::Fail) => return Outcome::Super,
                (BlinkyState::Broken, _) => return Outcome::Handled,
            };

            shared_storage.toggles += 1;

            Outcome::Transition(
                StateTarget::new(target).into(),
                Log::Toggled(shared_storage.toggles),
            )
        }

        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::Enter(self.light()));
        }

        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::Exit(self.light()));
        }

        fn superstate(&mut self) -> Option<BlinkySuperstate> {
            match self {
                BlinkyState::On | BlinkyState::Off => Some(BlinkySuperstate::Powered),
                BlinkyState::Broken => None,
            }
        }
    }

    impl Superstate<Blinky> for BlinkySuperstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Blinky,
            event: &Event,
            _context: &mut (),
        ) -> Outcome<Blinky> {
            match event {
                Event::Fail => {
                    Outcome::Transition(StateTarget::new(BlinkyState::Broken).into(), Log::Failed)
                }
                Event::Toggle => Outcome::Super,
            }
        }

        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::EnterPowered);
        }

        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::ExitPowered);
        }

        fn same_state(&self, other: &BlinkySuperstate) -> bool {
            matches!(other, BlinkySuperstate::Powered)
        }
    }

    #[test]
    fn effect_runs_with_storage_between_exits_and_entries() {
        let blinky = Blinky {
            log: Vec::new(),
            toggles: 0,
        };
        let mut machine = blinky.uninitialized_state_machine().init(&mut ());
        machine.inner_mut().log.clear();

        machine.handle(Event::Toggle, &mut ());
        machine.handle(Event::Fail, &mut ());

        assert_eq!(
            machine.inner().log,
            [
                Step::Exit(Light::On),
                Step::Effect(Log::Toggled(1)),
                Step::Enter(Light::Off),
                Step::Exit(Light::Off),
                Step::ExitPowered,
                Step::Effect(Log::Failed),
                Step::Enter(Light::Broken),
            ]
        );
    }
}

// MARK: Awaitable

#[cfg(feature = "async")]
mod awaitable_blinky {
    use core::convert::Infallible;

    use futures::executor::block_on;
    use sotu::awaitable::{IntoStateMachine, IntoStateMachineExt, State, Superstate};
    use sotu::{Machine, Outcome, StateTarget};

    struct Blinky {
        log: Vec<Step>,
        toggles: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Step {
        Exit(Light),
        Enter(Light),
        ExitPowered,
        EnterPowered,
        Effect(Log),
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Light {
        On,
        Off,
        Broken,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Log {
        Toggled(u8),
        Failed,
    }

    enum Event {
        Toggle,
        Fail,
    }

    enum BlinkyState {
        On,
        Off,
        Broken,
    }

    enum BlinkySuperstate {
        Powered,
    }

    impl BlinkyState {
        fn light(&self) -> Light {
            match self {
                BlinkyState::On => Light::On,
                BlinkyState::Off => Light::Off,
                BlinkyState::Broken => Light::Broken,
            }
        }
    }

    impl Machine for Blinky {
        type State = BlinkyState;
        type ExitPoint = Infallible;
        type Effect = Log;
        type Mounts = ();

        fn initial() -> StateTarget<Self> {
            StateTarget::new(BlinkyState::On)
        }
    }

    impl IntoStateMachine for Blinky {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = BlinkySuperstate;

        async fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
            self.log.push(Step::Effect(*effect));
        }
    }

    impl State<Blinky> for BlinkyState {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            event: &Event,
            _context: &mut (),
        ) -> Outcome<Blinky> {
            let target = match (self, event) {
                (BlinkyState::On, Event::Toggle) => BlinkyState::Off,
                (BlinkyState::Off, Event::Toggle) => BlinkyState::On,
                (BlinkyState::On | BlinkyState::Off, Event::Fail) => return Outcome::Super,
                (BlinkyState::Broken, _) => return Outcome::Handled,
            };

            shared_storage.toggles += 1;

            Outcome::Transition(
                StateTarget::new(target).into(),
                Log::Toggled(shared_storage.toggles),
            )
        }

        async fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::Enter(self.light()));
        }

        async fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::Exit(self.light()));
        }

        fn superstate(&mut self) -> Option<BlinkySuperstate> {
            match self {
                BlinkyState::On | BlinkyState::Off => Some(BlinkySuperstate::Powered),
                BlinkyState::Broken => None,
            }
        }
    }

    impl Superstate<Blinky> for BlinkySuperstate {
        async fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Blinky,
            event: &Event,
            _context: &mut (),
        ) -> Outcome<Blinky> {
            match event {
                Event::Fail => {
                    Outcome::Transition(StateTarget::new(BlinkyState::Broken).into(), Log::Failed)
                }
                Event::Toggle => Outcome::Super,
            }
        }

        async fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::EnterPowered);
        }

        async fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Blinky,
            _context: &mut (),
        ) {
            shared_storage.log.push(Step::ExitPowered);
        }

        fn same_state(&self, other: &BlinkySuperstate) -> bool {
            matches!(other, BlinkySuperstate::Powered)
        }
    }

    #[test]
    fn effect_runs_with_storage_between_exits_and_entries() {
        let blinky = Blinky {
            log: Vec::new(),
            toggles: 0,
        };
        let mut machine = block_on(blinky.uninitialized_state_machine().init(&mut ()));
        machine.inner_mut().log.clear();

        block_on(machine.handle(Event::Toggle, &mut ()));
        block_on(machine.handle(Event::Fail, &mut ()));

        assert_eq!(
            machine.inner().log,
            [
                Step::Exit(Light::On),
                Step::Effect(Log::Toggled(1)),
                Step::Enter(Light::Off),
                Step::Exit(Light::Off),
                Step::ExitPowered,
                Step::Effect(Log::Failed),
                Step::Enter(Light::Broken),
            ]
        );
    }
}
