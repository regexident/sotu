use sotu::prelude::*;
struct Lamp;
struct Log;
impl Lamp {
    fn powered() -> Outcome<Self> {
        Super
    }
    fn off() -> Outcome<Self> {
        Handled
    }
    fn on() -> Outcome<Self> {
        Handled
    }
    fn apply(effect: &Log) {}
}
pub enum State {
    Off {},
    On {},
}
impl State {
    pub fn off() -> Self {
        Self::Off {}
    }
    pub fn on() -> Self {
        Self::On {}
    }
}
pub enum Superstate {
    Powered {},
}
impl Superstate {
    pub fn powered() -> ::sotu::StateTarget<Lamp> {
        ::sotu::private::composite_target::<
            Lamp,
        >(
            ::sotu::StateTarget::into_leaf(
                ::core::convert::Into::<::sotu::StateTarget<Lamp>>::into(State::on()),
            ),
            1usize,
        )
    }
}
impl ::sotu::Machine for Lamp {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = Log;
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::off())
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
            State::Off {} => Lamp::off(),
            State::On {} => Lamp::on(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::Off {} => ::core::option::Option::None,
            State::On {} => ::core::option::Option::Some(Superstate::Powered {}),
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
            Superstate::Powered {} => Lamp::powered(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            Superstate::Powered {} => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate) -> bool {
        match (self, other) {
            (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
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
fn main() {}
