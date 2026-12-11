use sotu::prelude::*;
pub enum Event {
    Next,
}
pub struct Linked;
#[automatically_derived]
impl ::core::default::Default for Linked {
    #[inline]
    fn default() -> Linked {
        Linked {}
    }
}
impl Linked {
    fn member(count: &mut u32, event: &Event) -> Outcome<Self> {
        *count += 1;
        match event {
            Event::Next => Super,
        }
    }
    fn alone(event: &Event) -> Outcome<Self> {
        match event {
            Event::Next => Transition(State::member(0).into(), ()),
        }
    }
    fn group(count: &u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Next if *count > 1 => Transition(State::alone().into(), ()),
            Event::Next => Handled,
        }
    }
}
pub enum State {
    Member { count: u32 },
    Alone {},
}
impl State {
    pub fn member(count: u32) -> Self {
        Self::Member { count }
    }
    pub fn alone() -> Self {
        Self::Alone {}
    }
}
pub enum Superstate<'sub> {
    Group { count: &'sub u32 },
}
impl ::sotu::Machine for Linked {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::member(0))
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Linked> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Linked> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Linked {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
}
impl ::sotu::blocking::State<Linked> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Linked,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<Linked> {
        match self {
            State::Member { count } => Linked::member(count, event),
            State::Alone {} => Linked::alone(event),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Member { count } => {
                ::core::option::Option::Some(Superstate::Group { count })
            }
            State::Alone {} => ::core::option::Option::None,
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Linked> for Superstate<'sub> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Linked,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<Linked> {
        match self {
            Superstate::Group { count } => Linked::group(count, event),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            Superstate::Group { .. } => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        match (self, other) {
            (Superstate::Group { .. }, Superstate::Group { .. }) => true,
        }
    }
}
impl ::sotu::private::Submachine for Linked {
    type Event = Event;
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
impl ::sotu::private::BlockingSubmachine for Linked {}
impl ::sotu::private::ExitPointlessSubmachine for Linked {}
fn main() {
    let mut machine = Linked.state_machine();
    machine.handle(Event::Next, &mut ());
}
