use sotu::prelude::*;
pub enum Event {
    Press,
    Finish,
}
pub enum Done {
    Finished,
}
pub struct Button {
    pub presses: u32,
}
#[automatically_derived]
impl ::core::default::Default for Button {
    #[inline]
    fn default() -> Button {
        Button {
            presses: ::core::default::Default::default(),
        }
    }
}
impl Button {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Press => Transition(State::idle().into(), ()),
            Event::Finish => Transition(Target::ExitPoint(Done::Finished), ()),
        }
    }
    fn count(&mut self) {
        self.presses += 1;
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
impl ::sotu::Machine for Button {
    type State = State;
    type ExitPoint = Done;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::idle())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Button> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Button> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::awaitable::IntoStateMachine for Button {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::awaitable::State<Button> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Button,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Button>> {
        async move {
            match self {
                State::Idle {} => Button::idle(event),
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Button,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                State::Idle {} => Button::count(shared_storage),
            }
        }
    }
}
impl ::sotu::private::Submachine for Button {
    type Event = Event;
    type Mode = ::sotu::private::Awaitable;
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
        <<Self as ::sotu::awaitable::IntoStateMachine>::Superstate<
            'sub,
        > as ::sotu::awaitable::Superstate<Self>>::__initial_entries(superstate)
    }
}
fn main() {
    let _machine = Button::default().state_machine();
}
