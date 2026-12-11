use sotu::prelude::*;
pub enum Event {
    Flip,
}
pub struct Lamp {
    pub flips: u32,
}
#[automatically_derived]
impl ::core::default::Default for Lamp {
    #[inline]
    fn default() -> Lamp {
        Lamp {
            flips: ::core::default::Default::default(),
        }
    }
}
impl Lamp {
    fn powered() -> Outcome<Self> {
        Super
    }
    fn on(lit: &mut bool, event: &Event) -> Outcome<Self> {
        match event {
            Event::Flip if *lit => Transition(State::off().into(), ()),
            Event::Flip => Handled,
        }
    }
    fn off(event: &Event) -> Outcome<Self> {
        match event {
            Event::Flip => Transition(State::on(false).into(), ()),
        }
    }
    async fn power_up(&mut self) {
        self.flips += 1;
    }
    fn power_down(&mut self) {
        self.flips += 1;
    }
    async fn light(&mut self, lit: &mut bool) {
        *lit = true;
        self.flips += 1;
    }
    fn dim(lit: &mut bool) {
        *lit = false;
    }
}
pub enum State {
    On { lit: bool },
    Off {},
}
impl State {
    pub fn on(lit: bool) -> Self {
        Self::On { lit }
    }
    pub fn off() -> Self {
        Self::Off {}
    }
}
pub enum Superstate {
    Powered {},
}
impl ::sotu::Machine for Lamp {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::off())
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
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate where Self: 'sub;
}
impl ::sotu::awaitable::State<Lamp> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Lamp>> {
        async move {
            match self {
                State::On { lit } => Lamp::on(lit, event),
                State::Off {} => Lamp::off(event),
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Lamp,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                State::On { lit } => Lamp::light(shared_storage, lit).await,
                State::Off {} => {}
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                State::On { lit } => Lamp::dim(lit),
                State::Off {} => {}
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::On { .. } => ::core::option::Option::Some(Superstate::Powered {}),
            State::Off {} => ::core::option::Option::None,
        }
    }
}
impl ::sotu::awaitable::Superstate<Lamp> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        _event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Lamp>> {
        async move {
            match self {
                Superstate::Powered {} => Lamp::powered(),
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Lamp,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                Superstate::Powered {} => Lamp::power_up(shared_storage).await,
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Lamp,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                Superstate::Powered {} => Lamp::power_down(shared_storage),
            }
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        match self {
            Superstate::Powered {} => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate) -> bool {
        match (self, other) {
            (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
        }
    }
}
impl ::sotu::private::Submachine for Lamp {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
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
        > as ::sotu::awaitable::Superstate<Self>>::__initial_entries(superstate)
    }
}
impl ::sotu::private::ExitPointlessSubmachine for Lamp {}
impl ::sotu::private::AwaitableSubmachine for Lamp {
    fn state_superstate<'sub>(
        state: &'sub mut <Self as ::sotu::Machine>::State,
    ) -> ::core::option::Option<<Self as ::sotu::private::Submachine>::Superstate<'sub>>
    where
        Self: 'sub,
    {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
        >>::superstate(state)
    }
    fn state_same(
        first: &<Self as ::sotu::Machine>::State,
        second: &<Self as ::sotu::Machine>::State,
    ) -> bool {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
        >>::same_state(first, second)
    }
    fn superstate_same<'first, 'second>(
        first: &<Self as ::sotu::private::Submachine>::Superstate<'first>,
        second: &<Self as ::sotu::private::Submachine>::Superstate<'second>,
    ) -> bool
    where
        Self: 'first + 'second,
    {
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Lamp>>::same_state(first, second)
    }
    fn state_depth(state: &mut <Self as ::sotu::Machine>::State) -> usize {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::StateExt<
            Lamp,
        >>::depth(state)
    }
    fn state_is_addressed(
        state: &<Self as ::sotu::Machine>::State,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event) {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
        >>::__is_addressed(state, event)
    }
    fn superstate_is_addressed<'sub>(
        superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event)
    where
        Self: 'sub,
    {
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Lamp>>::__is_addressed(superstate, event)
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Lamp>>::superstate(superstate)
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
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Lamp,
        >>::__dispatch(superstate, shared_storage, event, context)
    }
    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
        >>::call_entry_action(state, shared_storage, context)
    }
    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Lamp,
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Lamp,
        >>::call_exit_action(superstate, shared_storage, context)
    }
    fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            if let ::core::option::Option::Some(effect) = <Lamp as ::sotu::Machine>::initial_effect() {
                <Lamp as ::sotu::awaitable::IntoStateMachine>::call_effect(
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Lamp,
        >>::__run_initial_effect(superstate, shared_storage, context)
    }
    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        effect: &<Self as ::sotu::Machine>::Effect,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Lamp as ::sotu::awaitable::IntoStateMachine>::call_effect(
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::__run_entry_effect(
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::__run_next_due_exit(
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
        <<Lamp as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Lamp,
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::before_dispatch(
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::after_dispatch(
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::before_transition(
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
        <Lamp as ::sotu::awaitable::IntoStateMachine>::after_transition(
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
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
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
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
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
        <<Lamp as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Lamp,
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
impl Superstate {
    fn __depth(&self) -> usize {
        match self {
            Superstate::Powered { .. } => 1usize,
        }
    }
}
fn main() {
    let _machine = Lamp::default().state_machine();
}
