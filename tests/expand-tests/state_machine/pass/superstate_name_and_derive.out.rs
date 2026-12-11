use sotu::prelude::*;
pub struct Blinker;
impl Blinker {
    fn on(count: &mut u8) -> Outcome<Self> {
        if *count > 9 { Transition(State::on(0).into(), ()) } else { Super }
    }
    fn blinking(count: &mut u8) -> Outcome<Self> {
        *count += 1;
        Handled
    }
}
pub enum State {
    On { count: u8 },
}
impl State {
    pub fn on(count: u8) -> Self {
        Self::On { count }
    }
}
pub enum Group<'sub> {
    Blinking { count: &'sub mut u8 },
}
#[automatically_derived]
impl<'sub> ::core::fmt::Debug for Group<'sub> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Group::Blinking { count: __self_0 } => {
                ::core::fmt::Formatter::debug_struct_field1_finish(
                    f,
                    "Blinking",
                    "count",
                    &__self_0,
                )
            }
        }
    }
}
impl Group<'_> {
    pub fn blinking() -> ::sotu::StateTarget<Blinker> {
        ::sotu::private::composite_target::<
            Blinker,
        >(
            ::sotu::StateTarget::into_leaf(
                ::core::convert::Into::<::sotu::StateTarget<Blinker>>::into(State::on(0)),
            ),
            1usize,
        )
    }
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
impl ::sotu::blocking::IntoStateMachine for Blinker {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Group<'sub> where Self: 'sub;
}
impl ::sotu::blocking::State<Blinker> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Blinker,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Blinker> {
        match self {
            State::On { count } => Blinker::on(count),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        match self {
            State::On { count } => {
                ::core::option::Option::Some(Group::Blinking { count })
            }
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Blinker> for Group<'sub> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Blinker,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Blinker> {
        match self {
            Group::Blinking { count } => Blinker::blinking(count),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        match self {
            Group::Blinking { .. } => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Group<'_>) -> bool {
        match (self, other) {
            (Group::Blinking { .. }, Group::Blinking { .. }) => true,
        }
    }
}
impl ::sotu::private::Submachine for Blinker {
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
impl ::sotu::private::BlockingSubmachine for Blinker {}
impl ::sotu::private::ExitPointlessSubmachine for Blinker {}
fn main() {
    let mut machine = Blinker.state_machine();
    machine.step(&mut ());
}
