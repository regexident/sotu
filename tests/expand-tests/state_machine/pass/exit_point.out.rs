use sotu::prelude::*;
pub struct Finisher;
pub enum Done {
    Finished,
}
impl Finisher {
    fn running() -> Outcome<Self> {
        Super
    }
    fn group() -> Outcome<Self> {
        Transition(Target::ExitPoint(Done::Finished), ())
    }
}
pub enum State {
    Running {},
}
impl State {
    pub fn running() -> Self {
        Self::Running {}
    }
}
pub enum Superstate {
    Group {},
}
impl ::sotu::Machine for Finisher {
    type State = State;
    type ExitPoint = Done;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::running())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Finisher> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Finisher> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Finisher {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate where Self: 'sub;
}
impl ::sotu::blocking::State<Finisher> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Finisher,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Finisher> {
        match self {
            State::Running {} => Finisher::running(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::Running {} => ::core::option::Option::Some(Superstate::Group {}),
        }
    }
}
impl ::sotu::blocking::Superstate<Finisher> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Finisher,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Finisher> {
        match self {
            Superstate::Group {} => Finisher::group(),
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
impl ::sotu::private::Submachine for Finisher {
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
impl ::sotu::private::BlockingSubmachine for Finisher {}
fn main() {
    let mut machine = Finisher.state_machine();
    machine.step(&mut ());
}
