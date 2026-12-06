use sotu::prelude::*;
pub struct Sink<'ctx, 'data> {
    pub output: &'ctx mut Vec<&'data str>,
}
pub struct Tracer;
impl Tracer {
    fn before_dispatch(
        &mut self,
        _node: StateOrSuperstate<'_, State, Superstate>,
        _event: &(),
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("before dispatch");
    }
    fn after_transition(
        &mut self,
        _source: &State,
        _target: &State,
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("after transition");
    }
    fn a() -> Outcome<Self> {
        Super
    }
    fn group() -> Outcome<Self> {
        LocalTransition(State::a().into(), ())
    }
}
pub enum State {
    A {},
}
impl State {
    pub fn a() -> Self {
        Self::A {}
    }
}
pub enum Superstate {
    Group {},
}
impl ::sotu::Machine for Tracer {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::a())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Tracer> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Tracer> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Tracer {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
    type Superstate<'sub> = Superstate where Self: 'sub;
    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<'_, State, Superstate>,
        event: &(),
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::DispatchHook::call_dispatch_hook(
            &(Self::before_dispatch),
            self,
            node,
            event,
            context,
        )
    }
    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &State,
        target: &State,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::TransitionHook::call_transition_hook(
            &(Self::after_transition),
            self,
            source,
            target,
            context,
        )
    }
}
impl ::sotu::blocking::State<Tracer> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Tracer,
        _event: &(),
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Tracer> {
        match self {
            State::A {} => Tracer::a(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::A {} => ::core::option::Option::Some(Superstate::Group {}),
        }
    }
}
impl ::sotu::blocking::Superstate<Tracer> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Tracer,
        _event: &(),
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Tracer> {
        match self {
            Superstate::Group {} => Tracer::group(),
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
impl ::sotu::private::Submachine for Tracer {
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
impl ::sotu::private::BlockingSubmachine for Tracer {}
impl ::sotu::private::ExitPointlessSubmachine for Tracer {}
fn main() {
    let mut lines = Vec::new();
    let mut sink = Sink { output: &mut lines };
    let mut machine = Tracer.state_machine();
    machine.step(&mut sink);
}
