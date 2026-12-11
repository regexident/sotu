use sotu::prelude::*;
pub struct Sink<'ctx, 'data> {
    pub output: &'ctx mut Vec<&'data str>,
}
pub struct Writer;
impl Writer {
    fn writing(sink: &mut Sink<'_, '_>) -> Outcome<Self> {
        sink.output.push("writing");
        Handled
    }
    fn enter(sink: &mut Sink<'_, '_>) {
        sink.output.push("enter");
    }
}
pub enum State {
    Writing {},
}
impl State {
    pub fn writing() -> Self {
        Self::Writing {}
    }
}
impl ::sotu::Machine for Writer {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::writing())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Writer> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Writer> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Writer {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Writer> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Writer,
        _event: &(),
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Writer> {
        match self {
            State::Writing {} => Writer::writing(context),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Writer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            State::Writing {} => Writer::enter(context),
        }
    }
}
impl ::sotu::private::Submachine for Writer {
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
impl ::sotu::private::BlockingSubmachine for Writer {}
impl ::sotu::private::ExitPointlessSubmachine for Writer {}
fn main() {
    let mut lines = Vec::new();
    let mut sink = Sink { output: &mut lines };
    let mut machine = Writer.state_machine();
    machine.step(&mut sink);
}
