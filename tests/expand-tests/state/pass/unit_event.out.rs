use sotu::prelude::*;
struct Ticker {
    ticks: u32,
}
#[automatically_derived]
impl ::core::default::Default for Ticker {
    #[inline]
    fn default() -> Ticker {
        Ticker {
            ticks: ::core::default::Default::default(),
        }
    }
}
impl Ticker {
    fn ticking(&mut self) -> Outcome<Self> {
        self.ticks += 1;
        Handled
    }
}
pub enum State {
    Ticking {},
}
impl State {
    pub fn ticking() -> Self {
        Self::Ticking {}
    }
}
impl ::sotu::Machine for Ticker {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::ticking())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Ticker> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Ticker> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Ticker {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Ticker> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Ticker,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Ticker> {
        match self {
            State::Ticking {} => Ticker::ticking(shared_storage),
        }
    }
}
impl ::sotu::private::Submachine for Ticker {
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
impl ::sotu::private::BlockingSubmachine for Ticker {}
impl ::sotu::private::ExitPointlessSubmachine for Ticker {}
fn main() {
    let mut machine = Ticker::default().state_machine();
    machine.step(&mut ());
    match (&machine.ticks, &1) {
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
