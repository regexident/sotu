use sotu::prelude::*;
pub struct Sink<'ctx, 'data> {
    pub output: &'ctx mut Vec<&'data str>,
}
pub struct Writer;
impl Writer {
    fn writing(context: &mut Sink<'_, '_>) -> Outcome<Self> {
        context.output.push("writing");
        Super
    }
    fn idle() -> Outcome<Self> {
        Handled
    }
    fn group(&mut self, context: &mut Sink<'_, '_>) -> Outcome<Self> {
        context.output.push("group");
        Transition(State::idle().into(), ())
    }
    fn enter(context: &mut Sink<'_, '_>) {
        context.output.push("enter");
    }
    fn leave(&mut self) {}
}
pub enum State {
    Writing {},
    Idle {},
}
impl State {
    pub fn writing() -> Self {
        Self::Writing {}
    }
    pub fn idle() -> Self {
        Self::Idle {}
    }
}
pub enum Superstate {
    Group {},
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
    type Superstate<'sub> = Superstate where Self: 'sub;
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
            State::Idle {} => Writer::idle(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Writer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            State::Writing {} => Writer::enter(context),
            State::Idle {} => {}
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Writer,
        _context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            State::Writing {} => Writer::leave(shared_storage),
            State::Idle {} => {}
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::Writing {} => ::core::option::Option::Some(Superstate::Group {}),
            State::Idle {} => ::core::option::Option::None,
        }
    }
}
impl ::sotu::blocking::Superstate<Writer> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Writer,
        _event: &(),
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Writer> {
        match self {
            Superstate::Group {} => Writer::group(shared_storage, context),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            Superstate::Group {} => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate) -> bool {
        match (self, other) {
            (Superstate::Group { .. }, Superstate::Group { .. }) => true,
        }
    }
}
impl ::sotu::private::Submachine for Writer {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
    type Superstate<'sub> = Superstate where Self: 'sub;
    type EntryPoint = ::core::convert::Infallible;
    fn __enter(
        entry_point: Self::EntryPoint,
    ) -> (::sotu::StateTarget<Self>, Self::Effect) {
        match entry_point {}
    }
    fn __superstate_initial_entries<'sub>(
        superstate: &Self::Superstate<'sub>,
    ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <Self::Superstate<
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
