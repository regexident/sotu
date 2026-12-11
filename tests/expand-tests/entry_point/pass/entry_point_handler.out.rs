use sotu::prelude::*;
struct Gate {
    creaks: u32,
}
#[automatically_derived]
impl ::core::default::Default for Gate {
    #[inline]
    fn default() -> Gate {
        Gate {
            creaks: ::core::default::Default::default(),
        }
    }
}
enum Side {
    Open,
}
enum Effect {
    Creak,
}
/// The input of the entry point handler is renamed by `entry_point_identifier`.
impl Gate {
    fn enter(side: Side) -> (StateTarget<Self>, Effect) {
        match side {
            Side::Open => (State::open().into(), Effect::Creak),
        }
    }
    fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::Creak => self.creaks += 1,
        }
    }
    fn closed() -> Outcome<Self> {
        Handled
    }
    fn open() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Closed {},
    Open {},
}
impl State {
    pub fn closed() -> Self {
        Self::Closed {}
    }
    pub fn open() -> Self {
        Self::Open {}
    }
}
impl ::sotu::Machine for Gate {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = Effect;
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::closed())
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
    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Effect, _context: &mut ()) {
        Gate::apply(self, effect)
    }
}
impl ::sotu::blocking::State<Gate> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Gate,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Gate> {
        match self {
            State::Closed {} => Gate::closed(),
            State::Open {} => Gate::open(),
        }
    }
}
impl ::sotu::private::Submachine for Gate {
    type Event = ();
    type Mode = ::sotu::private::Blocking;
    type EntryPoint = Side;
    fn __enter(
        entry_point: Self::EntryPoint,
    ) -> (::sotu::StateTarget<Self>, Self::Effect) {
        Gate::enter(entry_point)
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
    let mut machine = Gate::default().state_machine();
    machine.step(&mut ());
}
