use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Open;
    pub enum Event {
        Open(Open),
    }
    impl ::core::convert::From<Open> for Event {
        fn from(value: Open) -> Self {
            Self::Open(value)
        }
    }
    impl ::sotu::event::Variant<Open> for Event {
        fn from_variant(value: Open) -> Self {
            Self::Open(value)
        }
        fn into_variant(self) -> ::core::result::Result<Open, Self> {
            match self {
                Self::Open(value) => ::core::result::Result::Ok(value),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Open> {
            match self {
                Self::Open(value) => ::core::option::Option::Some(value),
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Open>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Open>>::as_variant_ref(parent)
                .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
            let parent = match <SotuParentEvent as ::sotu::event::Variant<
                Open,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Open(value));
                }
                ::core::result::Result::Err(parent) => parent,
            };
            ::core::result::Result::Err(parent)
        }
        fn embed(self) -> SotuParentEvent {
            match self {
                Self::Open(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Open,
                    >>::from_variant(value)
                }
            }
        }
    }
    pub struct Door {
        pub openings: u32,
    }
    impl Door {
        async fn closed(event: &Event) -> Outcome<Self> {
            match event {
                Event::Open(_) => Transition(State::ajar().into(), ()),
            }
        }
        fn ajar(event: &Event) -> Outcome<Self> {
            match event {
                Event::Open(_) => Super,
            }
        }
        async fn frame() -> Outcome<Self> {
            Handled
        }
        async fn count(&mut self) {
            self.openings += 1;
        }
    }
    pub enum State {
        Closed {},
        Ajar {},
    }
    impl State {
        pub fn closed() -> Self {
            Self::Closed {}
        }
        pub fn ajar() -> Self {
            Self::Ajar {}
        }
    }
    pub enum Superstate {
        Frame {},
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::closed())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Door> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Door> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::awaitable::IntoStateMachine for Door {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
    }
    impl ::sotu::awaitable::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Door>> {
            async move {
                match self {
                    State::Closed {} => Door::closed(event).await,
                    State::Ajar {} => Door::ajar(event),
                }
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            _context: &mut (),
        ) -> impl ::core::future::Future<Output = ()> {
            async move {
                match self {
                    State::Closed {} => Door::count(shared_storage).await,
                    State::Ajar {} => {}
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Closed {} => ::core::option::Option::Some(Superstate::Frame {}),
                State::Ajar {} => ::core::option::Option::Some(Superstate::Frame {}),
            }
        }
    }
    impl ::sotu::awaitable::Superstate<Door> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            _event: &Event,
            _context: &mut (),
        ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Door>> {
            async move {
                match self {
                    Superstate::Frame {} => Door::frame().await,
                }
            }
        }
        fn superstate(self) -> ::core::option::Option<Self> {
            match self {
                Superstate::Frame {} => ::core::option::Option::None,
            }
        }
        fn __depth(&self) -> usize {
            match self {
                Superstate::Frame { .. } => 1usize,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Frame { .. }, Superstate::Frame { .. }) => true,
            }
        }
    }
    impl ::sotu::private::Submachine for Door {
        type Event = Event;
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
    impl ::sotu::private::ExitPointlessSubmachine for Door {}
}
pub enum Event {
    Open(door::Open),
}
impl ::core::convert::From<door::Open> for Event {
    fn from(value: door::Open) -> Self {
        Self::Open(value)
    }
}
impl ::sotu::event::Variant<door::Open> for Event {
    fn from_variant(value: door::Open) -> Self {
        Self::Open(value)
    }
    fn into_variant(self) -> ::core::result::Result<door::Open, Self> {
        match self {
            Self::Open(value) => ::core::result::Result::Ok(value),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&door::Open> {
        match self {
            Self::Open(value) => ::core::option::Option::Some(value),
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<door::Open>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<door::Open>>::as_variant_ref(parent)
            .is_some()
    }
    fn project(
        parent: SotuParentEvent,
    ) -> ::core::result::Result<Self, SotuParentEvent> {
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            door::Open,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Open(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        ::core::result::Result::Err(parent)
    }
    fn embed(self) -> SotuParentEvent {
        match self {
            Self::Open(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Open,
                >>::from_variant(value)
            }
        }
    }
}
pub struct Hall {
    pub door: Option<door::Door>,
    pub trace: Vec<&'static str>,
}
impl Hall {
    fn make_door(&mut self, _context: &mut ()) -> door::Door {
        self.trace.push("make door");
        door::Door { openings: 0 }
    }
}
impl Hall {
    async fn before(
        &mut self,
        _node: StateOrSuperstate<'_, State, Superstate<'_>>,
        _event: &Event,
    ) {
        self.trace.push("before");
    }
    fn after(&mut self, _source: &State, _target: &State) {
        self.trace.push("after");
    }
    fn loading(event: &Event) -> Outcome<Self> {
        match event {
            Event::Open(_) => Handled,
        }
    }
    fn region() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Loading(<door::Door as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn loading(state: <door::Door as ::sotu::Machine>::State) -> Self {
        Self::Loading(state)
    }
}
pub enum Superstate<'sub> {
    Region {},
    Loading(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, door::Door>>,
    ),
}
impl Superstate<'_> {
    pub fn loading() -> ::sotu::StateTarget<Hall> {
        use ::sotu::private::mount::MountOps as _;
        __HallMountLoading::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn loading_via(
        entry_point: <door::Door as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Hall> {
        use ::sotu::private::mount::MountOps as _;
        __HallMountLoading::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Hall {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__HallMountLoading, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::loading())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Hall> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Hall> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::awaitable::IntoStateMachine for Hall
where
    door::Door: ::sotu::private::AwaitableSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<
            '_,
            State,
            <Self as ::sotu::awaitable::IntoStateMachine>::Superstate<'_>,
        >,
        event: &Event,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        ::sotu::awaitable::DispatchHook::call_dispatch_hook(
            &(Self::before),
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
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        ::sotu::awaitable::TransitionHook::call_transition_hook(
            &(Self::after),
            self,
            source,
            target,
            context,
        )
    }
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        ::sotu::private::await_next_due_exit::<Self>(self, exits, progress, context)
    }
    #[doc(hidden)]
    fn __run_entry_effect<'ctx, 'data: 'ctx>(
        &mut self,
        entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Entries,
        depth: usize,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        ::sotu::private::await_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::awaitable::State<Hall> for State
where
    door::Door: ::sotu::private::AwaitableSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        _event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                State::Loading(_) => ::sotu::Outcome::Super,
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                State::Loading(state) => {
                    __HallMountLoading::enter_state(state, shared_storage, context).await
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                State::Loading(state) => {
                    __HallMountLoading::exit_state(state, shared_storage, context).await
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            State::Loading(state) => __HallMountLoading::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match (self, other) {
            (State::Loading(first), State::Loading(second)) => {
                __HallMountLoading::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            State::Loading(node) => __HallMountLoading::state_is_addressed(node, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: Event,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::private::Dispatched<Hall, Event>> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                State::Loading(node) => {
                    __HallMountLoading::dispatch_state(
                            node,
                            shared_storage,
                            event,
                            context,
                        )
                        .await
                }
            }
        }
    }
    fn __internal_transition_nesting(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
    ) -> usize {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match (self, target) {
            (State::Loading(source), State::Loading(target)) => {
                __HallMountLoading::internal_transition_nesting(
                    source,
                    target,
                    exit_levels,
                )
            }
        }
    }
    fn __internal_transition_hook<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
        phase: ::sotu::private::TransitionPhase,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match (self, target) {
                (State::Loading(source), State::Loading(target)) => {
                    __HallMountLoading::internal_transition_hook(
                            source,
                            target,
                            exit_levels,
                            nesting,
                            phase,
                            shared_storage,
                            context,
                        )
                        .await
                }
            }
        }
    }
}
impl<'sub> ::sotu::awaitable::Superstate<Hall> for Superstate<'sub>
where
    door::Door: ::sotu::private::AwaitableSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        event: &Event,
        _context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                Superstate::Region {} => Hall::region(),
                Superstate::Loading(::sotu::SubmachineNode::Inner(_)) => {
                    ::sotu::Outcome::Super
                }
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    Hall::loading(event)
                }
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Region { .. } => {}
                Superstate::Loading(node) => {
                    __HallMountLoading::enter_superstate(node, shared_storage, context)
                        .await
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Region { .. } => {}
                Superstate::Loading(node) => {
                    __HallMountLoading::exit_superstate(node, shared_storage, context)
                        .await
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Loading(node) => {
                    __HallMountLoading::run_initial_effect(node, shared_storage, context)
                        .await
                }
                _ => {
                    if let ::core::option::Option::Some(effect) = <Self as ::sotu::awaitable::Superstate<
                        Hall,
                    >>::initial_effect(self) {
                        <Hall as ::sotu::awaitable::IntoStateMachine>::call_effect(
                                shared_storage,
                                &effect,
                                context,
                            )
                            .await;
                    }
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Hall as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Hall>>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Loading(node) => __HallMountLoading::initial_entries(node),
            _ => {
                <<Hall as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    Hall,
                >>::no_entries()
            }
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Region {} => ::core::option::Option::None,
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::Some(Superstate::Region {})
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __HallMountLoading::superstate_parent(superstate)
            }
        }
    }
    fn __depth(&self) -> usize {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Region { .. } => 1usize,
            Superstate::Loading(node) => __HallMountLoading::superstate_depth(node),
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match (self, other) {
            (Superstate::Region { .. }, Superstate::Region { .. }) => true,
            (Superstate::Loading(first), Superstate::Loading(second)) => {
                __HallMountLoading::same_superstate(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Hall) {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HallMountLoading::leave_silently(node, shared_storage)
            }
            _ => {}
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __HallMountLoading::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: Event,
        context: &mut (),
    ) -> impl ::core::future::Future<Output = ::sotu::private::Dispatched<Hall, Event>> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                    __HallMountLoading::dispatch_superstate(
                            node,
                            shared_storage,
                            event,
                            context,
                        )
                        .await
                }
                _ => {
                    let outcome = ::sotu::awaitable::Superstate::<
                        Hall,
                    >::call_handler(self, shared_storage, &event, context)
                        .await;
                    ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::from(outcome),
                        event: event,
                    }
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Hall {
    type Event = Event;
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
impl ::sotu::private::ExitPointlessSubmachine for Hall {}
#[doc(hidden)]
pub struct __HallMountLoading;
impl ::sotu::private::Mount<Hall> for __HallMountLoading
where
    door::Door: ::sotu::private::AwaitableSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = door::Door;
    const DEPTH: usize = 2usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Hall) -> ::core::option::Option<&mut door::Door> {
        ::sotu::private::MountField::<door::Door>::get_mut(&mut shared_storage.door)
    }
    fn release(shared_storage: &mut Hall) {
        ::sotu::private::MountField::<door::Door>::release(&mut shared_storage.door);
    }
    fn wrap_state(
        state: <door::Door as ::sotu::Machine>::State,
    ) -> <Hall as ::sotu::Machine>::State {
        State::Loading(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, door::Door>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Hall>
    where
        Hall: 'sub,
        door::Door: 'sub,
    {
        Superstate::Loading(node)
    }
}
impl ::sotu::private::AwaitableMount<Hall> for __HallMountLoading
where
    door::Door: ::sotu::private::AwaitableSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    async fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Hall,
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
    ) {
        if ::sotu::private::FactoryInstance::<
            door::Door,
        >::is_vacant(&shared_storage.door) {
            let instance = (Hall::make_door)(shared_storage, context);
            ::sotu::private::FactoryInstance::<
                door::Door,
            >::install(&mut shared_storage.door, instance);
        }
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::AsyncContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
        operation: O,
    ) -> impl ::core::future::Future<Output = O::Output> {
        async move { operation.run(context).await }
    }
}
fn main() {
    let _machine = Hall {
        door: None,
        trace: Vec::new(),
    }
        .state_machine();
}
