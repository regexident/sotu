use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub enum DoorExit {
        Closed,
    }
    pub struct Door {
        pub openings: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                openings: ::core::default::Default::default(),
            }
        }
    }
    impl Door {
        fn closed() -> Outcome<Self> {
            Transition(Target::ExitPoint(DoorExit::Closed), ())
        }
    }
    pub enum State {
        Closed {},
    }
    impl State {
        pub fn closed() -> Self {
            Self::Closed {}
        }
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = DoorExit;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::closed())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Door> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Door> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Door {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Closed {} => Door::closed(),
            }
        }
    }
    impl ::sotu::private::Submachine for Door {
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
    impl ::sotu::private::BlockingSubmachine for Door {}
}
pub struct House {
    visits: u32,
    door: Option<door::Door>,
}
#[automatically_derived]
impl ::core::default::Default for House {
    #[inline]
    fn default() -> House {
        House {
            visits: ::core::default::Default::default(),
            door: ::core::default::Default::default(),
        }
    }
}
fn main() {}
