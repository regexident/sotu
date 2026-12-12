use sotu::prelude::*;
pub enum Event {
    Tick,
    Reset,
}
pub struct Blinker {
    pub ticks: u32,
}
#[automatically_derived]
impl ::core::default::Default for Blinker {
    #[inline]
    fn default() -> Blinker {
        Blinker {
            ticks: ::core::default::Default::default(),
        }
    }
}
impl Blinker {
    async fn outer(&mut self, counter: &u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => {
                self.ticks = *counter;
                Handled
            }
            Event::Reset => Transition(State::off().into(), ()),
        }
    }
    async fn blinking(counter: &mut u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => {
                *counter += 1;
                Super
            }
            Event::Reset => Super,
        }
    }
    async fn on(counter: &mut u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick if *counter > 3 => Transition(State::off().into(), ()),
            Event::Tick | Event::Reset => Super,
        }
    }
    fn off(event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => Handled,
            Event::Reset => Transition(State::on(0).into(), ()),
        }
    }
}
pub enum State {
    On { counter: u32 },
    Off {},
}
impl State {
    pub fn on(counter: u32) -> Self {
        Self::On { counter }
    }
    pub fn off() -> Self {
        Self::Off {}
    }
}
pub enum Superstate<'sub> {
    Outer { counter: &'sub u32 },
    Blinking { counter: &'sub mut u32 },
}
impl ::sotu::Machine for Blinker {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::on(0))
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
impl ::sotu::awaitable::IntoStateMachine for Blinker {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
}
impl ::sotu::awaitable::State<Blinker> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Blinker,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Blinker>> {
        async move {
            match self {
                State::On { counter } => Blinker::on(counter, event).await,
                State::Off {} => Blinker::off(event),
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::On { counter } => {
                ::core::option::Option::Some(Superstate::Blinking { counter })
            }
            State::Off {} => ::core::option::Option::None,
        }
    }
}
impl<'sub> ::sotu::awaitable::Superstate<Blinker> for Superstate<'sub> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Blinker,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Blinker>> {
        async move {
            match self {
                Superstate::Outer { counter } => {
                    Blinker::outer(shared_storage, counter, event).await
                }
                Superstate::Blinking { counter } => {
                    Blinker::blinking(counter, event).await
                }
            }
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        match self {
            Superstate::Outer { .. } => ::core::option::Option::None,
            Superstate::Blinking { counter } => {
                ::core::option::Option::Some(Superstate::Outer { counter })
            }
        }
    }
    fn __depth(&self) -> usize {
        match self {
            Superstate::Outer { .. } => 1usize,
            Superstate::Blinking { .. } => 2usize,
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        match (self, other) {
            (Superstate::Outer { .. }, Superstate::Outer { .. }) => true,
            (Superstate::Blinking { .. }, Superstate::Blinking { .. }) => true,
            _ => false,
        }
    }
}
impl ::sotu::private::Submachine for Blinker {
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
impl ::sotu::private::ExitPointlessSubmachine for Blinker {}
fn main() {
    let _machine = Blinker::default().state_machine();
}
