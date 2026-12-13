use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Push;
    pub struct Close;
    pub enum Event {
        Push(Push),
        Close(Close),
    }
    impl ::core::convert::From<Push> for Event {
        fn from(value: Push) -> Self {
            Self::Push(value)
        }
    }
    impl ::sotu::event::Variant<Push> for Event {
        fn from_variant(value: Push) -> Self {
            Self::Push(value)
        }
        fn into_variant(self) -> ::core::result::Result<Push, Self> {
            match self {
                Self::Push(value) => ::core::result::Result::Ok(value),
                other => ::core::result::Result::Err(other),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Push> {
            match self {
                Self::Push(value) => ::core::option::Option::Some(value),
                _ => ::core::option::Option::None,
            }
        }
    }
    impl ::core::convert::From<Close> for Event {
        fn from(value: Close) -> Self {
            Self::Close(value)
        }
    }
    impl ::sotu::event::Variant<Close> for Event {
        fn from_variant(value: Close) -> Self {
            Self::Close(value)
        }
        fn into_variant(self) -> ::core::result::Result<Close, Self> {
            match self {
                Self::Close(value) => ::core::result::Result::Ok(value),
                other => ::core::result::Result::Err(other),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Close> {
            match self {
                Self::Close(value) => ::core::option::Option::Some(value),
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Push>,
        SotuParentEvent: ::sotu::event::Variant<Close>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Push>>::as_variant_ref(parent)
                .is_some()
                || <SotuParentEvent as ::sotu::event::Variant<
                    Close,
                >>::as_variant_ref(parent)
                    .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
            let parent = match <SotuParentEvent as ::sotu::event::Variant<
                Push,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Push(value));
                }
                ::core::result::Result::Err(parent) => parent,
            };
            let parent = match <SotuParentEvent as ::sotu::event::Variant<
                Close,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Close(value));
                }
                ::core::result::Result::Err(parent) => parent,
            };
            ::core::result::Result::Err(parent)
        }
        fn embed(self) -> SotuParentEvent {
            match self {
                Self::Push(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Push,
                    >>::from_variant(value)
                }
                Self::Close(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Close,
                    >>::from_variant(value)
                }
            }
        }
    }
    pub enum Lock {
        Engaged,
    }
    pub struct Door {
        pub pushes: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                pushes: ::core::default::Default::default(),
            }
        }
    }
    impl Door {
        fn opened(&mut self, event: &Event) -> Outcome<Self> {
            match event {
                Event::Push(_) => {
                    self.pushes += 1;
                    Super
                }
                Event::Close(_) => Transition(Target::ExitPoint(Lock::Engaged), ()),
            }
        }
        fn frame() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Opened {},
    }
    impl State {
        pub fn opened() -> Self {
            Self::Opened {}
        }
    }
    pub enum Superstate {
        Frame {},
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = Lock;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::opened())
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
    impl ::sotu::blocking::IntoStateMachine for Door {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
    }
    impl ::sotu::blocking::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Opened {} => Door::opened(shared_storage, event),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Opened {} => ::core::option::Option::Some(Superstate::Frame {}),
            }
        }
    }
    impl ::sotu::blocking::Superstate<Door> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            _event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                Superstate::Frame {} => Door::frame(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Frame {} => ::core::option::Option::None,
            }
        }
        fn __depth(&self) -> usize {
            match self {
                Superstate::Frame { .. } => 1usize,
            }
        }
        fn __into_parent(self) -> ::core::option::Option<Self> {
            match self {
                Superstate::Frame {} => ::core::option::Option::None,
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
    impl ::sotu::private::BlockingSubmachine for Door {}
}
pub struct Start;
pub enum Event {
    Start(Start),
    Push(door::Push),
    Close(door::Close),
}
impl ::core::convert::From<Start> for Event {
    fn from(value: Start) -> Self {
        Self::Start(value)
    }
}
impl ::sotu::event::Variant<Start> for Event {
    fn from_variant(value: Start) -> Self {
        Self::Start(value)
    }
    fn into_variant(self) -> ::core::result::Result<Start, Self> {
        match self {
            Self::Start(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Start> {
        match self {
            Self::Start(value) => ::core::option::Option::Some(value),
            _ => ::core::option::Option::None,
        }
    }
}
impl ::core::convert::From<door::Push> for Event {
    fn from(value: door::Push) -> Self {
        Self::Push(value)
    }
}
impl ::sotu::event::Variant<door::Push> for Event {
    fn from_variant(value: door::Push) -> Self {
        Self::Push(value)
    }
    fn into_variant(self) -> ::core::result::Result<door::Push, Self> {
        match self {
            Self::Push(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&door::Push> {
        match self {
            Self::Push(value) => ::core::option::Option::Some(value),
            _ => ::core::option::Option::None,
        }
    }
}
impl ::core::convert::From<door::Close> for Event {
    fn from(value: door::Close) -> Self {
        Self::Close(value)
    }
}
impl ::sotu::event::Variant<door::Close> for Event {
    fn from_variant(value: door::Close) -> Self {
        Self::Close(value)
    }
    fn into_variant(self) -> ::core::result::Result<door::Close, Self> {
        match self {
            Self::Close(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&door::Close> {
        match self {
            Self::Close(value) => ::core::option::Option::Some(value),
            _ => ::core::option::Option::None,
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<Start>,
    SotuParentEvent: ::sotu::event::Variant<door::Push>,
    SotuParentEvent: ::sotu::event::Variant<door::Close>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Start>>::as_variant_ref(parent)
            .is_some()
            || <SotuParentEvent as ::sotu::event::Variant<
                door::Push,
            >>::as_variant_ref(parent)
                .is_some()
            || <SotuParentEvent as ::sotu::event::Variant<
                door::Close,
            >>::as_variant_ref(parent)
                .is_some()
    }
    fn project(
        parent: SotuParentEvent,
    ) -> ::core::result::Result<Self, SotuParentEvent> {
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            Start,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Start(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            door::Push,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Push(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            door::Close,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Close(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        ::core::result::Result::Err(parent)
    }
    fn embed(self) -> SotuParentEvent {
        match self {
            Self::Start(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Start>>::from_variant(value)
            }
            Self::Push(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Push,
                >>::from_variant(value)
            }
            Self::Close(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Close,
                >>::from_variant(value)
            }
        }
    }
}
pub struct Hall {
    pub door: Option<door::Door>,
    pub entries: u32,
}
#[automatically_derived]
impl ::core::default::Default for Hall {
    #[inline]
    fn default() -> Hall {
        Hall {
            door: ::core::default::Default::default(),
            entries: ::core::default::Default::default(),
        }
    }
}
impl Hall {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Start(_) => Transition(Superstate::loading().into(), ()),
            _ => Super,
        }
    }
    fn loading(submachine: &mut door::Door, event: &Event) -> Outcome<Self> {
        match event {
            Event::Push(_) if submachine.pushes > 3 => {
                Transition(State::idle().into(), ())
            }
            _ => Handled,
        }
    }
    async fn door_exited(&mut self, exit_point: door::Lock) -> Outcome<Self> {
        let door::Lock::Engaged = exit_point;
        self.entries += 1;
        Transition(State::idle().into(), ())
    }
    async fn enter_loading(&mut self) {
        self.entries += 1;
    }
    fn exit_loading(submachine: &mut door::Door) {
        submachine.pushes = 0;
    }
}
pub enum State {
    Idle {},
    Loading(<door::Door as ::sotu::Machine>::State),
}
impl State {
    pub fn idle() -> Self {
        Self::Idle {}
    }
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
        ::core::convert::Into::into(State::idle())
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
{
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = u32;
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut u32,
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
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        ::sotu::private::await_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::awaitable::State<Hall> for State
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        event: &Event,
        _context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                State::Idle {} => Hall::idle(event),
                State::Loading(_) => ::sotu::Outcome::Super,
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                State::Idle { .. } => {}
                State::Loading(state) => {
                    __HallMountLoading::enter_state(state, shared_storage, context).await
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                State::Idle { .. } => {}
                State::Loading(state) => {
                    __HallMountLoading::exit_state(state, shared_storage, context).await
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            State::Idle {} => ::core::option::Option::None,
            State::Loading(state) => __HallMountLoading::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match (self, other) {
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Loading(first), State::Loading(second)) => {
                __HallMountLoading::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            State::Loading(node) => __HallMountLoading::state_is_addressed(node, event),
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: Event,
        context: &mut u32,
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
                _ => {
                    let outcome = ::sotu::awaitable::State::<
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
            _ => 0,
        }
    }
    fn __internal_transition_hook<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
        phase: ::sotu::private::TransitionPhase,
        shared_storage: &mut Hall,
        context: &mut u32,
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
                _ => {}
            }
        }
    }
}
impl<'sub> ::sotu::awaitable::Superstate<Hall> for Superstate<'sub>
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: &Event,
        _context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Inner(_)) => {
                    ::sotu::Outcome::Super
                }
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    match ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        ::core::option::Option::Some(submachine) => {
                            Hall::loading(submachine, event)
                        }
                        ::core::option::Option::None => ::sotu::Outcome::Super,
                    }
                }
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    <__HallMountLoading as ::sotu::private::AwaitableMount<
                        Hall,
                    >>::install(shared_storage, context)
                        .await;
                    Hall::enter_loading(shared_storage).await;
                }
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
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    match ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        ::core::option::Option::Some(submachine) => {
                            Hall::exit_loading(submachine)
                        }
                        ::core::option::Option::None => {}
                    };
                    <__HallMountLoading as ::sotu::private::Mount<
                        Hall,
                    >>::release(shared_storage);
                }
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
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            use ::sotu::private::mount::AwaitableMountOps as _;
            match self {
                Superstate::Loading(node) => {
                    __HallMountLoading::run_initial_effect(node, shared_storage, context)
                        .await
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
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __HallMountLoading::superstate_parent(superstate)
            }
        }
    }
    fn __depth(&self) -> usize {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Loading(node) => __HallMountLoading::superstate_depth(node),
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match (self, other) {
            (Superstate::Loading(first), Superstate::Loading(second)) => {
                __HallMountLoading::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Hall) {
        use ::sotu::private::mount::AwaitableMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HallMountLoading::leave_silently(node, shared_storage)
            }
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
        context: &mut u32,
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
{
    type Child = door::Door;
    const DEPTH: usize = 1usize;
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
{
    type ExitPoints = ::sotu::private::ExitPointHandled;
    async fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Hall,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
    ) {
        ::sotu::private::DefaultInstance::<
            door::Door,
        >::fill_default(&mut shared_storage.door);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::AsyncContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
        operation: O,
    ) -> impl ::core::future::Future<Output = O::Output> {
        async move {
            {
                let mut child_context = (sotu::event::unit_context)(context);
                operation.run(&mut child_context).await
            }
        }
    }
}
impl ::sotu::private::AwaitableExitPointHandler<Hall> for __HallMountLoading
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    async fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        shared_storage: &mut Hall,
        exit_point: <Self::Child as ::sotu::Machine>::ExitPoint,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
    ) -> ::sotu::Outcome<Hall> {
        Hall::door_exited(shared_storage, exit_point).await
    }
}
fn main() {
    let _machine = Hall::default().state_machine();
}
