use sotu::prelude::*;
pub struct Log(pub &'static str);
pub struct Lamp {
    entries: Vec<&'static str>,
}
#[automatically_derived]
impl ::core::default::Default for Lamp {
    #[inline]
    fn default() -> Lamp {
        Lamp {
            entries: ::core::default::Default::default(),
        }
    }
}
/// The effect handler is the only `async` item, which makes the machine
/// awaitable.
impl Lamp {
    async fn apply(&mut self, effect: &Log) {
        self.entries.push(effect.0);
    }
    fn idle() -> Outcome<Self> {
        Transition(State::idle().into(), Log("idle"))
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
impl ::sotu::Machine for Lamp {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = Log;
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::idle())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Lamp> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Lamp> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::awaitable::IntoStateMachine for Lamp {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
    fn call_effect<'ctx, 'data: 'ctx>(
        &mut self,
        effect: &Log,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move { Lamp::apply(self, effect).await }
    }
}
impl ::sotu::awaitable::State<Lamp> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        _event: &(),
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Lamp>> {
        async move {
            match self {
                State::Idle {} => Lamp::idle(),
            }
        }
    }
}
impl ::sotu::private::Submachine for Lamp {
    type Event = ();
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
impl ::sotu::private::ExitPointlessSubmachine for Lamp {}
fn main() {
    let _machine = Lamp::default().state_machine();
}
