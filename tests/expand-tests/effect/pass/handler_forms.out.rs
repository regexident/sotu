use sotu::prelude::*;
/// The effect handler borrows the shared storage mutably and declares the
/// context ahead of the effect.
mod exclusive {
    use sotu::prelude::*;
    pub struct Log(pub &'static str);
    pub struct Lamp {
        entries: Vec<&'static str>,
    }
    #[automatically_derived]
    impl ::core::default::Default for Lamp {
        #[inline]
        fn default() -> Lamp {
            Lamp {
                entries: ::core::default::Default::default(),
            }
        }
    }
    impl Lamp {
        fn apply(&mut self, context: &mut Vec<&'static str>, effect: &Log) {
            self.entries.push(effect.0);
            context.push(effect.0);
        }
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log("idle"))
        }
    }
    pub enum State {
        Idle {},
    }
    impl State {
        pub fn idle() -> Self {
            Self::Idle {}
        }
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = Log;
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::idle())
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
        type Context<'ctx, 'data: 'ctx> = Vec<&'static str>;
        type Superstate<'sub> = () where Self: 'sub;
        fn call_effect<'ctx, 'data: 'ctx>(
            &mut self,
            effect: &Log,
            context: &mut Vec<&'static str>,
        ) {
            Lamp::apply(self, context, effect)
        }
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut Vec<&'static str>,
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Idle {} => Lamp::idle(),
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
/// The effect handler borrows the shared storage immutably and takes the effect
/// only.
mod shared {
    use sotu::prelude::*;
    pub struct Log(pub u8);
    pub struct Lamp {
        pub limit: u8,
    }
    impl Lamp {
        fn apply(&self, effect: &Log) {
            if !(effect.0 <= self.limit) {
                ::core::panicking::panic("assertion failed: effect.0 <= self.limit")
            }
        }
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log(0))
        }
    }
    pub enum State {
        Idle {},
    }
    impl State {
        pub fn idle() -> Self {
            Self::Idle {}
        }
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = Log;
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::idle())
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
        type Superstate<'sub> = () where Self: 'sub;
        fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
            Lamp::apply(self, effect)
        }
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Idle {} => Lamp::idle(),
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
/// The effect handler has no receiver and renames its effect input.
mod detached {
    use sotu::prelude::*;
    pub struct Log(pub u8);
    pub struct Lamp;
    impl Lamp {
        fn apply(change: &Log) {
            match (&change.0, &0) {
                (left_val, right_val) => {
                    if !(*left_val == *right_val) {
                        let kind = ::core::panicking::AssertKind::Eq;
                        ::core::panicking::assert_failed(
                            kind,
                            &*left_val,
                            &*right_val,
                            ::core::option::Option::None,
                        );
                    }
                }
            };
        }
        fn idle() -> Outcome<Self> {
            Transition(State::idle().into(), Log(0))
        }
    }
    pub enum State {
        Idle {},
    }
    impl State {
        pub fn idle() -> Self {
            Self::Idle {}
        }
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = Log;
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::idle())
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
        type Superstate<'sub> = () where Self: 'sub;
        fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
            Lamp::apply(effect)
        }
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Idle {} => Lamp::idle(),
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
    let mut exclusive = exclusive::Lamp::default().state_machine();
    exclusive.handle((), &mut Vec::new());
    let mut shared = shared::Lamp { limit: 1 }.state_machine();
    shared.handle((), &mut ());
    let mut detached = detached::Lamp.state_machine();
    detached.handle((), &mut ());
}
