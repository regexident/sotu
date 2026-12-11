use sotu::prelude::*;
pub struct Gate;
#[automatically_derived]
impl ::core::default::Default for Gate {
    #[inline]
    fn default() -> Gate {
        Gate {}
    }
}
impl Gate {
    /// The gate stands open.
    fn waiting(ticks: &mut u32) -> Outcome<Self> {
        *ticks += 1;
        Transition(State::closed().into(), ())
    }
    fn shut() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    /// The gate stands open.
    DoorOpen { ticks: u32 },
    Closed {},
}
impl State {
    pub fn door_open(ticks: u32) -> Self {
        Self::DoorOpen { ticks }
    }
    pub fn closed() -> Self {
        Self::Closed {}
    }
}
impl ::sotu::Machine for Gate {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::door_open(0))
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Gate> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Gate> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Gate {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Gate> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Gate,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Gate> {
        match self {
            State::DoorOpen { ticks } => Gate::waiting(ticks),
            State::Closed {} => Gate::shut(),
        }
    }
}
impl ::sotu::private::Submachine for Gate {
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
impl ::sotu::private::BlockingSubmachine for Gate {}
impl ::sotu::private::ExitPointlessSubmachine for Gate {}
fn main() {
    let mut machine = Gate.state_machine();
    machine.step(&mut ());
}
