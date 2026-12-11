use sotu::prelude::*;
mod borrowing {
    use sotu::prelude::*;
    pub struct Blinker;
    #[automatically_derived]
    impl ::core::default::Default for Blinker {
        #[inline]
        fn default() -> Blinker {
            Blinker {}
        }
    }
    impl Blinker {
        fn on() -> Outcome<Self> {
            Super
        }
        fn blinking(counter: &mut u32) -> Outcome<Self> {
            *counter += 1;
            Handled
        }
        fn without_initial(counter: &mut u32) -> Outcome<Self> {
            if *counter > 0 { Handled } else { Super }
        }
    }
    pub enum State {
        On { counter: u32 },
    }
    impl State {
        pub fn on(counter: u32) -> Self {
            Self::On { counter }
        }
    }
    pub enum Superstate<'sub> {
        Blinking { counter: &'sub mut u32 },
        WithoutInitial { counter: &'sub mut u32 },
    }
    impl Superstate<'_> {
        pub fn blinking() -> ::sotu::StateTarget<Blinker> {
            ::sotu::private::composite_target::<
                Blinker,
            >(
                ::sotu::StateTarget::into_leaf(
                    ::core::convert::Into::<
                        ::sotu::StateTarget<Blinker>,
                    >::into(State::on(0)),
                ),
                1usize,
            )
        }
    }
    impl ::sotu::Machine for Blinker {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(Superstate::blinking())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Blinker> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Blinker> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Blinker {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    }
    impl ::sotu::blocking::State<Blinker> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Blinker,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Blinker> {
            match self {
                State::On { .. } => Blinker::on(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            match self {
                State::On { counter } => {
                    ::core::option::Option::Some(Superstate::Blinking { counter })
                }
            }
        }
    }
    impl<'sub> ::sotu::blocking::Superstate<Blinker> for Superstate<'sub> {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Blinker,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Blinker> {
            match self {
                Superstate::Blinking { counter } => Blinker::blinking(counter),
                Superstate::WithoutInitial { counter } => {
                    Blinker::without_initial(counter)
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            match self {
                Superstate::Blinking { .. } => ::core::option::Option::None,
                Superstate::WithoutInitial { counter } => {
                    ::core::option::Option::Some(Superstate::Blinking {
                        counter: &mut **counter,
                    })
                }
            }
        }
        fn same_state(&self, other: &Superstate<'_>) -> bool {
            match (self, other) {
                (Superstate::Blinking { .. }, Superstate::Blinking { .. }) => true,
                (
                    Superstate::WithoutInitial { .. },
                    Superstate::WithoutInitial { .. },
                ) => true,
                _ => false,
            }
        }
    }
    impl ::sotu::private::Submachine for Blinker {
        type Event = ();
        type Mode = ::sotu::private::Blocking;
        type EntryPoint = ::core::convert::Infallible;
        fn __enter(
            entry_point: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            match entry_point {}
        }
        fn __superstate_initial_entries<'sub>(
            superstate: &::sotu::private::SubmachineSuperstate<'sub, Self>,
        ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
        where
            Self: 'sub,
        {
            <<Self as ::sotu::blocking::IntoStateMachine>::Superstate<
                'sub,
            > as ::sotu::blocking::Superstate<Self>>::__initial_entries(superstate)
        }
    }
    impl ::sotu::private::BlockingSubmachine for Blinker {}
    impl ::sotu::private::ExitPointlessSubmachine for Blinker {}
}
mod field_less {
    use sotu::prelude::*;
    pub struct Lamp;
    #[automatically_derived]
    impl ::core::default::Default for Lamp {
        #[inline]
        fn default() -> Lamp {
            Lamp {}
        }
    }
    impl Lamp {
        fn member() -> Outcome<Self> {
            Super
        }
        fn group() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Member {},
    }
    impl State {
        pub fn member() -> Self {
            Self::Member {}
        }
    }
    pub enum Superstate {
        Group {},
    }
    impl Superstate {
        pub fn group() -> ::sotu::StateTarget<Lamp> {
            ::sotu::private::composite_target::<
                Lamp,
            >(
                ::sotu::StateTarget::into_leaf(
                    ::core::convert::Into::<
                        ::sotu::StateTarget<Lamp>,
                    >::into(State::member()),
                ),
                1usize,
            )
        }
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(Superstate::group())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Lamp> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Lamp> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Lamp {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Member {} => Lamp::member(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Member {} => ::core::option::Option::Some(Superstate::Group {}),
            }
        }
    }
    impl ::sotu::blocking::Superstate<Lamp> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                Superstate::Group {} => Lamp::group(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Group {} => ::core::option::Option::None,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Group { .. }, Superstate::Group { .. }) => true,
            }
        }
    }
    impl ::sotu::private::Submachine for Lamp {
        type Event = ();
        type Mode = ::sotu::private::Blocking;
        type EntryPoint = ::core::convert::Infallible;
        fn __enter(
            entry_point: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            match entry_point {}
        }
        fn __superstate_initial_entries<'sub>(
            superstate: &::sotu::private::SubmachineSuperstate<'sub, Self>,
        ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
        where
            Self: 'sub,
        {
            <<Self as ::sotu::blocking::IntoStateMachine>::Superstate<
                'sub,
            > as ::sotu::blocking::Superstate<Self>>::__initial_entries(superstate)
        }
    }
    impl ::sotu::private::BlockingSubmachine for Lamp {}
    impl ::sotu::private::ExitPointlessSubmachine for Lamp {}
}
fn main() {
    let mut blinker = borrowing::Blinker.state_machine();
    let mut lamp = field_less::Lamp.state_machine();
    blinker.step(&mut ());
    lamp.step(&mut ());
}
