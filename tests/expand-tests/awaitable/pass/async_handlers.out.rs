use sotu::prelude::*;
pub enum Event {
    Tick,
    Reset,
}
pub struct Blinker {
    pub ticks: u32,
}
#[automatically_derived]
impl ::core::default::Default for Blinker {
    #[inline]
    fn default() -> Blinker {
        Blinker {
            ticks: ::core::default::Default::default(),
        }
    }
}
impl Blinker {
    async fn outer(&mut self, counter: &u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => {
                self.ticks = *counter;
                Handled
            }
            Event::Reset => Transition(State::off().into(), ()),
        }
    }
    async fn blinking(counter: &mut u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => {
                *counter += 1;
                Super
            }
            Event::Reset => Super,
        }
    }
    async fn on(counter: &mut u32, event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick if *counter > 3 => Transition(State::off().into(), ()),
            Event::Tick | Event::Reset => Super,
        }
    }
    fn off(event: &Event) -> Outcome<Self> {
        match event {
            Event::Tick => Handled,
            Event::Reset => Transition(State::on(0).into(), ()),
        }
    }
}
pub enum State {
    On { counter: u32 },
    Off {},
}
impl State {
    pub fn on(counter: u32) -> Self {
        Self::On { counter }
    }
    pub fn off() -> Self {
        Self::Off {}
    }
}
pub enum Superstate<'sub> {
    Outer { counter: &'sub u32 },
    Blinking { counter: &'sub mut u32 },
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
impl ::sotu::awaitable::IntoStateMachine for Blinker {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
}
impl ::sotu::awaitable::State<Blinker> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Blinker,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Blinker>> {
        async move {
            match self {
                State::On { counter } => Blinker::on(counter, event).await,
                State::Off {} => Blinker::off(event),
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::On { counter } => {
                ::core::option::Option::Some(Superstate::Blinking { counter })
            }
            State::Off {} => ::core::option::Option::None,
        }
    }
}
impl<'sub> ::sotu::awaitable::Superstate<Blinker> for Superstate<'sub> {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Blinker,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Blinker>> {
        async move {
            match self {
                Superstate::Outer { counter } => {
                    Blinker::outer(shared_storage, counter, event).await
                }
                Superstate::Blinking { counter } => {
                    Blinker::blinking(counter, event).await
                }
            }
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        match self {
            Superstate::Outer { .. } => ::core::option::Option::None,
            Superstate::Blinking { counter } => {
                ::core::option::Option::Some(Superstate::Outer { counter })
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        match (self, other) {
            (Superstate::Outer { .. }, Superstate::Outer { .. }) => true,
            (Superstate::Blinking { .. }, Superstate::Blinking { .. }) => true,
            _ => false,
        }
    }
}
impl ::sotu::private::Submachine for Blinker {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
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
        > as ::sotu::awaitable::Superstate<Self>>::__initial_entries(superstate)
    }
}
impl ::sotu::private::ExitPointlessSubmachine for Blinker {}
impl ::sotu::private::AwaitableSubmachine for Blinker {
    fn state_superstate<'sub>(
        state: &'sub mut <Self as ::sotu::Machine>::State,
    ) -> ::core::option::Option<<Self as ::sotu::private::Submachine>::Superstate<'sub>>
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::superstate(state)
    }
    fn state_same(
        first: &<Self as ::sotu::Machine>::State,
        second: &<Self as ::sotu::Machine>::State,
    ) -> bool {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::same_state(first, second)
    }
    fn superstate_same<'first, 'second>(
        first: &<Self as ::sotu::private::Submachine>::Superstate<'first>,
        second: &<Self as ::sotu::private::Submachine>::Superstate<'second>,
    ) -> bool
    where
        Self: 'first + 'second,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Blinker>>::same_state(first, second)
    }
    fn state_depth(state: &mut <Self as ::sotu::Machine>::State) -> usize {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::StateExt<
            Blinker,
        >>::depth(state)
    }
    fn state_is_addressed(
        state: &<Self as ::sotu::Machine>::State,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event) {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::__is_addressed(state, event)
    }
    fn superstate_is_addressed<'sub>(
        superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event)
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Blinker>>::__is_addressed(superstate, event)
    }
    fn superstate_depth<'sub>(
        superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
    ) -> usize
    where
        Self: 'sub,
    {
        superstate.__depth()
    }
    fn superstate_parent<'sub>(
        superstate: <Self as ::sotu::private::Submachine>::Superstate<'sub>,
    ) -> ::core::option::Option<<Self as ::sotu::private::Submachine>::Superstate<'sub>>
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Blinker>>::superstate(superstate)
    }
    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        event: <Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<
        Output = ::sotu::private::Dispatched<
            Self,
            <Self as ::sotu::private::Submachine>::Event,
        >,
    > {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::__dispatch(state, shared_storage, event, context)
    }
    fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        event: <Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<
        Output = ::sotu::private::Dispatched<
            Self,
            <Self as ::sotu::private::Submachine>::Event,
        >,
    >
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Blinker,
        >>::__dispatch(superstate, shared_storage, event, context)
    }
    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::call_entry_action(state, shared_storage, context)
    }
    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::call_exit_action(state, shared_storage, context)
    }
    fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Blinker,
        >>::call_entry_action(superstate, shared_storage, context)
    }
    fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Blinker,
        >>::call_exit_action(superstate, shared_storage, context)
    }
    fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            if let ::core::option::Option::Some(effect) = <Blinker as ::sotu::Machine>::initial_effect() {
                <Blinker as ::sotu::awaitable::IntoStateMachine>::call_effect(
                        shared_storage,
                        &effect,
                        context,
                    )
                    .await;
            }
        }
    }
    fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Blinker,
        >>::__run_initial_effect(superstate, shared_storage, context)
    }
    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        effect: &<Self as ::sotu::Machine>::Effect,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::call_effect(
            shared_storage,
            effect,
            context,
        )
    }
    fn run_entry_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Entries,
        depth: usize,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::__run_entry_effect(
            shared_storage,
            entries,
            depth,
            context,
        )
    }
    fn run_next_due_exit<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::__run_next_due_exit(
            shared_storage,
            exits,
            progress,
            context,
        )
    }
    fn leave_superstate_silently<'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
    )
    where
        Self: 'sub,
    {
        <<Blinker as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Blinker,
        >>::__leave_silently(superstate, shared_storage)
    }
    fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut Self,
        node: ::sotu::StateOrSuperstate<
            '_,
            <Self as ::sotu::Machine>::State,
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
        event: &<Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::before_dispatch(
            shared_storage,
            node,
            event,
            context,
        )
    }
    fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut Self,
        node: ::sotu::StateOrSuperstate<
            '_,
            <Self as ::sotu::Machine>::State,
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
        event: &<Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::after_dispatch(
            shared_storage,
            node,
            event,
            context,
        )
    }
    fn before_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        source: &<Self as ::sotu::Machine>::State,
        target: &<Self as ::sotu::Machine>::State,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::before_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }
    fn after_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        source: &<Self as ::sotu::Machine>::State,
        target: &<Self as ::sotu::Machine>::State,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Blinker as ::sotu::awaitable::IntoStateMachine>::after_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }
    fn internal_transition_nesting(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
    ) -> usize {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::__internal_transition_nesting(source, target, exit_levels)
    }
    fn before_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            ::sotu::private::TransitionPhase::Before,
            shared_storage,
            context,
        )
    }
    fn after_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Blinker as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Blinker,
        >>::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            ::sotu::private::TransitionPhase::After,
            shared_storage,
            context,
        )
    }
}
impl<'sub> Superstate<'sub> {
    fn __depth(&self) -> usize {
        match self {
            Superstate::Outer { .. } => 1usize,
            Superstate::Blinking { .. } => 2usize,
        }
    }
}
fn main() {
    let _machine = Blinker::default().state_machine();
}
