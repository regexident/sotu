use sotu::prelude::*;
struct Door {
    openings: u32,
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
enum Event {
    Toggle,
}
impl Door {
    /// The door is closed.
    ///
    /// Toggling it opens it.
    #[inline]
    fn door_closed(&mut self, event: &Event) -> Outcome<Self> {
        self.count_opening();
        match event {
            Event::Toggle => Transition(State::door_open().into(), ()),
        }
    }
    /// The door is open.
    fn door_open(event: &Event) -> Outcome<Self> {
        match event {
            Event::Toggle => Transition(State::door_closed().into(), ()),
        }
    }
    /// Count one opening of the door.
    fn count_opening(&mut self) {
        self.openings += 1;
    }
}
pub enum State {
    /// The door is closed.
    ///
    /// Toggling it opens it.
    DoorClosed {},
    /// The door is open.
    DoorOpen {},
}
impl State {
    pub fn door_closed() -> Self {
        Self::DoorClosed {}
    }
    pub fn door_open() -> Self {
        Self::DoorOpen {}
    }
}
impl ::sotu::Machine for Door {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::door_closed())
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
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Door> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Door,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<Door> {
        match self {
            State::DoorClosed {} => Door::door_closed(shared_storage, event),
            State::DoorOpen {} => Door::door_open(event),
        }
    }
}
impl ::sotu::private::Submachine for Door {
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
impl ::sotu::private::BlockingSubmachine for Door {}
impl ::sotu::private::ExitPointlessSubmachine for Door {}
fn main() {
    let mut machine = Door::default().state_machine();
    machine.handle(Event::Toggle, &mut ());
    match (&machine.openings, &1) {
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
