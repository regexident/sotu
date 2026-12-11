use sotu::prelude::*;
pub(crate) struct Switch;
impl Switch {
    fn off() -> Outcome<Self> {
        Transition(State::on().into(), ())
    }
    fn on() -> Outcome<Self> {
        Super
    }
    fn wired() -> Outcome<Self> {
        Handled
    }
}
pub(crate) enum State {
    Off {},
    On {},
}
impl State {
    pub(crate) fn off() -> Self {
        Self::Off {}
    }
    pub(crate) fn on() -> Self {
        Self::On {}
    }
}
pub(crate) enum Superstate {
    Wired {},
}
impl Superstate {
    pub(crate) fn wired() -> ::sotu::StateTarget<Switch> {
        ::sotu::private::composite_target::<
            Switch,
        >(
            ::sotu::StateTarget::into_leaf(
                ::core::convert::Into::<::sotu::StateTarget<Switch>>::into(State::off()),
            ),
            1usize,
        )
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
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate where Self: 'sub;
}
impl ::sotu::blocking::State<Switch> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Switch,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Switch> {
        match self {
            State::Off {} => Switch::off(),
            State::On {} => Switch::on(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::Off {} => ::core::option::Option::Some(Superstate::Wired {}),
            State::On {} => ::core::option::Option::Some(Superstate::Wired {}),
        }
    }
}
impl ::sotu::blocking::Superstate<Switch> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Switch,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Switch> {
        match self {
            Superstate::Wired {} => Switch::wired(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            Superstate::Wired {} => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate) -> bool {
        match (self, other) {
            (Superstate::Wired { .. }, Superstate::Wired { .. }) => true,
        }
    }
}
impl ::sotu::private::Submachine for Switch {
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
impl ::sotu::private::BlockingSubmachine for Switch {}
impl ::sotu::private::ExitPointlessSubmachine for Switch {}
fn main() {
    let mut machine = Switch.state_machine();
    machine.step(&mut ());
}
