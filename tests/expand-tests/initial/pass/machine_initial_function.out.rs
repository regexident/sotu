use sotu::prelude::*;
struct Lamp;
enum Log {
    Booted,
}
impl Lamp {
    fn start() -> (StateTarget<Self>, Log) {
        (State::off().into(), Log::Booted)
    }
    fn off() -> Outcome<Self> {
        Handled
    }
    fn apply(effect: &Log) {}
}
pub enum State {
    Off {},
}
impl State {
    pub fn off() -> Self {
        Self::Off {}
    }
}
impl ::sotu::Machine for Lamp {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = Log;
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        Self::start().0
    }
    fn initial_effect() -> ::core::option::Option<Self::Effect> {
        ::core::option::Option::Some(Self::start().1)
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
            State::Off {} => Lamp::off(),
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
