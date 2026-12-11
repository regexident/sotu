use sotu::prelude::*;
pub struct Flip;
pub enum Event {
    Flip(Flip),
}
impl ::core::convert::From<Flip> for Event {
    fn from(value: Flip) -> Self {
        Self::Flip(value)
    }
}
impl ::sotu::event::Variant<Flip> for Event {
    fn from_variant(value: Flip) -> Self {
        Self::Flip(value)
    }
    fn into_variant(self) -> ::core::result::Result<Flip, Self> {
        match self {
            Self::Flip(value) => ::core::result::Result::Ok(value),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Flip> {
        match self {
            Self::Flip(value) => ::core::option::Option::Some(value),
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<Flip>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Flip>>::as_variant_ref(parent)
            .is_some()
    }
    fn project(
        parent: SotuParentEvent,
    ) -> ::core::result::Result<Self, SotuParentEvent> {
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            Flip,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Flip(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        ::core::result::Result::Err(parent)
    }
    fn embed(self) -> SotuParentEvent {
        match self {
            Self::Flip(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Flip>>::from_variant(value)
            }
        }
    }
}
pub struct Switch;
#[automatically_derived]
impl ::core::default::Default for Switch {
    #[inline]
    fn default() -> Switch {
        Switch {}
    }
}
impl Switch {
    fn off(input: &Event) -> Outcome<Self> {
        match input {
            Event::Flip(_) => Transition(State::on().into(), ()),
        }
    }
    fn on(input: &Event, event: &mut u32) -> Outcome<Self> {
        *event += 1;
        match input {
            Event::Flip(_) => Transition(State::off().into(), ()),
        }
    }
}
pub enum State {
    Off {},
    On { event: u32 },
}
impl State {
    pub fn off() -> Self {
        Self::Off {}
    }
    pub fn on() -> Self {
        Self::On {
            event: ::core::default::Default::default(),
        }
    }
}
impl ::sotu::Machine for Switch {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::off())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Switch> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Switch> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Switch {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Switch> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Switch,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<Switch> {
        match self {
            State::Off {} => Switch::off(event),
            State::On { event } => Switch::on(event, event),
        }
    }
}
impl ::sotu::private::Submachine for Switch {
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
impl ::sotu::private::BlockingSubmachine for Switch {}
impl ::sotu::private::ExitPointlessSubmachine for Switch {}
fn main() {
    let mut machine = Switch.state_machine();
    machine.handle(Flip, &mut ());
}
