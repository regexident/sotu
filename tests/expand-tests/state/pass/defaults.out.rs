use sotu::prelude::*;
pub struct Dial;
#[automatically_derived]
impl ::core::default::Default for Dial {
    #[inline]
    fn default() -> Dial {
        Dial {}
    }
}
impl Dial {
    fn all_defaults(lit: &mut bool, level: &u8) -> Outcome<Self> {
        *lit = *level > 0;
        Transition(State::mixed(2, 0, 'a').into(), ())
    }
    fn mixed(first: &u8, middle: &mut u16, last: &mut u32) -> Outcome<Self> {
        *middle += u16::from(*first);
        *last += u32::from(*middle);
        Handled
    }
}
pub enum State {
    AllDefaults { lit: bool, level: u8 },
    Mixed { first: u8, middle: u16, last: u32, tail: char },
}
impl State {
    pub fn all_defaults() -> Self {
        Self::AllDefaults {
            lit: ::core::default::Default::default(),
            level: 3 + 4,
        }
    }
    pub fn mixed(first: u8, last: u32, tail: char) -> Self {
        Self::Mixed {
            first,
            middle: ::core::default::Default::default(),
            last,
            tail,
        }
    }
}
impl ::sotu::Machine for Dial {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::all_defaults())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Dial> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Dial> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Dial {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Dial> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Dial,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Dial> {
        match self {
            State::AllDefaults { lit, level } => Dial::all_defaults(lit, level),
            State::Mixed { first, middle, last, .. } => Dial::mixed(first, middle, last),
        }
    }
}
impl ::sotu::private::Submachine for Dial {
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
impl ::sotu::private::BlockingSubmachine for Dial {}
impl ::sotu::private::ExitPointlessSubmachine for Dial {}
fn main() {
    let mut machine = Dial.state_machine();
    machine.step(&mut ());
}
