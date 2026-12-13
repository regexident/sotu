use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Door {
        pub openings: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                openings: ::core::default::Default::default(),
            }
        }
    }
    pub struct Close;
    pub enum Event {
        Close(Close),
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
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Close> {
            match self {
                Self::Close(value) => ::core::option::Option::Some(value),
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Close>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Close>>::as_variant_ref(parent)
                .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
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
                Self::Close(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Close,
                    >>::from_variant(value)
                }
            }
        }
    }
    pub enum DoorExit {
        Closed,
    }
    impl Door {
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
            }
        }
    }
    pub enum State {
        Opened {},
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for State {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "Opened")
        }
    }
    impl State {
        pub fn opened() -> Self {
            Self::Opened {}
        }
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = DoorExit;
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
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Opened {} => Door::opened(event),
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
pub struct Sink<'ctx, 'data> {
    pub output: &'ctx mut Vec<&'data str>,
}
pub struct Start;
pub enum Event {
    Start(Start),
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
    SotuParentEvent: ::sotu::event::Variant<door::Close>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Start>>::as_variant_ref(parent)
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
            Self::Close(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Close,
                >>::from_variant(value)
            }
        }
    }
}
pub enum Done {
    Washed,
}
pub(crate) struct Washer {
    door: Option<door::Door>,
}
#[automatically_derived]
impl ::core::default::Default for Washer {
    #[inline]
    fn default() -> Washer {
        Washer {
            door: ::core::default::Default::default(),
        }
    }
}
impl Washer {
    fn before_dispatch(
        &mut self,
        _node: StateOrSuperstate<'_, Mode, Group<'_>>,
        _input: &Event,
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("before dispatch");
    }
    fn after_dispatch(
        &mut self,
        _node: StateOrSuperstate<'_, Mode, Group<'_>>,
        _input: &Event,
    ) {}
    fn before_transition(
        &mut self,
        _source: &Mode,
        _target: &Mode,
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("before transition");
    }
    fn after_transition(&mut self, _source: &Mode, _target: &Mode) {}
    fn idle(input: &Event) -> Outcome<Self> {
        match input {
            Event::Start(_) => Transition(Group::loading().into(), ()),
            Event::Close(_) => Handled,
        }
    }
    fn loading(child: &mut door::Door, input: &Event) -> Outcome<Self> {
        match input {
            Event::Start(_) if child.openings > 0 => Handled,
            _ => Super,
        }
    }
    fn door_exited(
        child: &mut door::Door,
        reason: door::DoorExit,
        sink: &mut Sink<'_, '_>,
    ) -> Outcome<Self> {
        sink.output.push("door exited");
        match reason {
            door::DoorExit::Closed if child.openings > 0 => {
                Transition(Mode::idle().into(), ())
            }
            door::DoorExit::Closed => Transition(Target::ExitPoint(Done::Washed), ()),
        }
    }
}
pub(crate) enum Mode {
    Idle {},
    Loading(<door::Door as ::sotu::Machine>::State),
}
#[automatically_derived]
impl ::core::fmt::Debug for Mode {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Mode::Idle {} => ::core::fmt::Formatter::write_str(f, "Idle"),
            Mode::Loading(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Loading",
                    &__self_0,
                )
            }
        }
    }
}
impl Mode {
    pub(crate) fn idle() -> Self {
        Self::Idle {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub(crate) fn loading(state: <door::Door as ::sotu::Machine>::State) -> Self {
        Self::Loading(state)
    }
}
pub(crate) enum Group<'sub> {
    Loading(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, door::Door>>,
    ),
}
#[automatically_derived]
impl<'sub> ::core::fmt::Debug for Group<'sub> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Group::Loading(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Loading",
                    &__self_0,
                )
            }
        }
    }
}
impl Group<'_> {
    pub(crate) fn loading() -> ::sotu::StateTarget<Washer> {
        use ::sotu::private::mount::MountOps as _;
        __WasherMountLoading::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub(crate) fn loading_via(
        entry_point: <door::Door as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Washer> {
        use ::sotu::private::mount::MountOps as _;
        __WasherMountLoading::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Washer {
    type State = Mode;
    type ExitPoint = Done;
    type Effect = ();
    type Mounts = (__WasherMountLoading, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Mode::idle())
    }
}
impl ::core::convert::From<Mode> for ::sotu::StateTarget<Washer> {
    fn from(leaf: Mode) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<Mode> for ::sotu::Target<Washer> {
    fn from(leaf: Mode) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Washer
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
    type Superstate<'sub> = Group<'sub> where Self: 'sub;
    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<'_, Mode, Group<'_>>,
        event: &Event,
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
    fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<'_, Mode, Group<'_>>,
        event: &Event,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::DispatchHook::call_dispatch_hook(
            &(Self::after_dispatch),
            self,
            node,
            event,
            context,
        )
    }
    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &Mode,
        target: &Mode,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::TransitionHook::call_transition_hook(
            &(Self::before_transition),
            self,
            source,
            target,
            context,
        )
    }
    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &Mode,
        target: &Mode,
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
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::private::run_next_due_exit::<Self>(self, exits, progress, context)
    }
    #[doc(hidden)]
    fn __run_entry_effect<'ctx, 'data: 'ctx>(
        &mut self,
        entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Entries,
        depth: usize,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::private::run_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::blocking::State<Washer> for Mode
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Washer,
        event: &Event,
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Washer> {
        match self {
            Mode::Idle {} => Washer::idle(event),
            Mode::Loading(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Mode::Idle { .. } => {}
            Mode::Loading(state) => {
                __WasherMountLoading::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Mode::Idle { .. } => {}
            Mode::Loading(state) => {
                __WasherMountLoading::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Mode::Idle {} => ::core::option::Option::None,
            Mode::Loading(state) => __WasherMountLoading::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Mode::Idle { .. }, Mode::Idle { .. }) => true,
            (Mode::Loading(first), Mode::Loading(second)) => {
                __WasherMountLoading::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Mode::Loading(node) => __WasherMountLoading::state_is_addressed(node, event),
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        event: Event,
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Washer, Event> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Mode::Loading(node) => {
                __WasherMountLoading::dispatch_state(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::State::<
                    Washer,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
    fn __internal_transition_nesting(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
    ) -> usize {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (Mode::Loading(source), Mode::Loading(target)) => {
                __WasherMountLoading::internal_transition_nesting(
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
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (Mode::Loading(source), Mode::Loading(target)) => {
                __WasherMountLoading::internal_transition_hook(
                    source,
                    target,
                    exit_levels,
                    nesting,
                    phase,
                    shared_storage,
                    context,
                )
            }
            _ => {}
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Washer> for Group<'sub>
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        event: &Event,
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Washer> {
        match self {
            Group::Loading(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                match ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    ::core::option::Option::Some(submachine) => {
                        Washer::loading(submachine, event)
                    }
                    ::core::option::Option::None => ::sotu::Outcome::Super,
                }
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(node) => {
                __WasherMountLoading::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(node) => {
                __WasherMountLoading::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(node) => {
                __WasherMountLoading::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Washer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Washer,
    >>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Group::Loading(node) => __WasherMountLoading::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => ::core::option::Option::None,
            Group::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __WasherMountLoading::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Group<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Group::Loading(first), Group::Loading(second)) => {
                __WasherMountLoading::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Washer) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(node) => {
                __WasherMountLoading::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __WasherMountLoading::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        event: Event,
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Washer, Event> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Group::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __WasherMountLoading::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Washer,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Washer {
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
impl ::sotu::private::BlockingSubmachine for Washer {}
#[doc(hidden)]
pub(crate) struct __WasherMountLoading;
impl ::sotu::private::Mount<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type Child = door::Door;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Washer) -> ::core::option::Option<&mut door::Door> {
        ::sotu::private::MountField::<door::Door>::get_mut(&mut shared_storage.door)
    }
    fn release(shared_storage: &mut Washer) {
        ::sotu::private::MountField::<door::Door>::release(&mut shared_storage.door);
    }
    fn wrap_state(
        state: <door::Door as ::sotu::Machine>::State,
    ) -> <Washer as ::sotu::Machine>::State {
        Mode::Loading(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, door::Door>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Washer>
    where
        Washer: 'sub,
        door::Door: 'sub,
    {
        Group::Loading(node)
    }
}
impl ::sotu::private::BlockingMount<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointHandled;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Washer,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
    ) {
        ::sotu::private::DefaultInstance::<
            door::Door,
        >::fill_default(&mut shared_storage.door);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
        operation: O,
    ) -> O::Output {
        {
            let mut child_context = (sotu::event::unit_context)(context);
            operation.run(&mut child_context)
        }
    }
}
impl ::sotu::private::ExitPointHandler<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        shared_storage: &mut Washer,
        exit_point: <Self::Child as ::sotu::Machine>::ExitPoint,
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
    ) -> ::sotu::Outcome<Washer> {
        match ::sotu::private::MountField::<
            door::Door,
        >::get_mut(&mut shared_storage.door) {
            ::core::option::Option::Some(submachine) => {
                Washer::door_exited(submachine, exit_point, context)
            }
            ::core::option::Option::None => ::sotu::Outcome::Super,
        }
    }
}
fn main() {
    let mut lines = Vec::new();
    let mut sink = Sink { output: &mut lines };
    let mut machine = Washer::default().state_machine();
    machine.handle(Start, &mut sink);
    machine.handle(door::Close, &mut sink);
}
