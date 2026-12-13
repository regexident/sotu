use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Door;
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {}
        }
    }
    pub struct Open;
    pub struct Close;
    pub enum Event {
        Open(Open),
        Close(Close),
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
                other => ::core::result::Result::Err(other),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Open> {
            match self {
                Self::Open(value) => ::core::option::Option::Some(value),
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
        SotuParentEvent: ::sotu::event::Variant<Open>,
        SotuParentEvent: ::sotu::event::Variant<Close>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Open>>::as_variant_ref(parent)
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
                Open,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Open(value));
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
                Self::Open(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Open,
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
    impl Door {
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(State::closed().into(), ()),
                Event::Open(_) => Super,
            }
        }
        fn closed(event: &Event) -> Outcome<Self> {
            match event {
                Event::Open(_) => Transition(State::opened().into(), ()),
                Event::Close(_) => Super,
            }
        }
        fn frame() -> Outcome<Self> {
            Super
        }
    }
    pub enum State {
        Opened {},
        Closed {},
    }
    impl State {
        pub fn opened() -> Self {
            Self::Opened {}
        }
        pub fn closed() -> Self {
            Self::Closed {}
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
            _shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Opened {} => Door::opened(event),
                State::Closed {} => Door::closed(event),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Opened {} => ::core::option::Option::Some(Superstate::Frame {}),
                State::Closed {} => ::core::option::Option::Some(Superstate::Frame {}),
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
    impl ::sotu::private::ExitPointlessSubmachine for Door {}
}
pub struct Enter;
pub enum Event {
    Enter(Enter),
    Open(door::Open),
    Close(door::Close),
}
impl ::core::convert::From<Enter> for Event {
    fn from(value: Enter) -> Self {
        Self::Enter(value)
    }
}
impl ::sotu::event::Variant<Enter> for Event {
    fn from_variant(value: Enter) -> Self {
        Self::Enter(value)
    }
    fn into_variant(self) -> ::core::result::Result<Enter, Self> {
        match self {
            Self::Enter(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Enter> {
        match self {
            Self::Enter(value) => ::core::option::Option::Some(value),
            _ => ::core::option::Option::None,
        }
    }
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
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&door::Open> {
        match self {
            Self::Open(value) => ::core::option::Option::Some(value),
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
    SotuParentEvent: ::sotu::event::Variant<Enter>,
    SotuParentEvent: ::sotu::event::Variant<door::Open>,
    SotuParentEvent: ::sotu::event::Variant<door::Close>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Enter>>::as_variant_ref(parent)
            .is_some()
            || <SotuParentEvent as ::sotu::event::Variant<
                door::Open,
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
            Enter,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Enter(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            door::Open,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Open(value));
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
            Self::Enter(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Enter>>::from_variant(value)
            }
            Self::Open(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Open,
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
pub struct House {
    door: Option<door::Door>,
}
#[automatically_derived]
impl ::core::default::Default for House {
    #[inline]
    fn default() -> House {
        House {
            door: ::core::default::Default::default(),
        }
    }
}
impl House {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => Transition(Superstate::loading().into(), ()),
            _ => Handled,
        }
    }
    /// Events the door lists reach the door before the mount handler.
    fn loading(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => Transition(State::idle().into(), ()),
            _ => Handled,
        }
    }
}
pub enum State {
    Idle {},
    /// Events the door lists reach the door before the mount handler.
    Loading(<door::Door as ::sotu::Machine>::State),
}
impl State {
    pub fn idle() -> Self {
        Self::Idle {}
    }
    /// Events the door lists reach the door before the mount handler.
    ///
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
    /// Events the door lists reach the door before the mount handler.
    Loading(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, door::Door>>,
    ),
}
impl Superstate<'_> {
    pub fn loading() -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountLoading::initial_target()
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
    ) -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountLoading::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for House {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__HouseMountLoading, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::idle())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<House> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<House> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for House
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut (),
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
        context: &mut (),
    ) {
        ::sotu::private::run_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::blocking::State<House> for State
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            State::Idle {} => House::idle(event),
            State::Loading(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle { .. } => {}
            State::Loading(state) => {
                __HouseMountLoading::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle { .. } => {}
            State::Loading(state) => {
                __HouseMountLoading::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle {} => ::core::option::Option::None,
            State::Loading(state) => __HouseMountLoading::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Loading(first), State::Loading(second)) => {
                __HouseMountLoading::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Loading(node) => __HouseMountLoading::state_is_addressed(node, event),
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        event: Event,
        context: &mut (),
    ) -> ::sotu::private::Dispatched<House, Event> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Loading(node) => {
                __HouseMountLoading::dispatch_state(node, shared_storage, event, context)
            }
            _ => {
                let outcome = ::sotu::blocking::State::<
                    House,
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
            (State::Loading(source), State::Loading(target)) => {
                __HouseMountLoading::internal_transition_nesting(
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
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Loading(source), State::Loading(target)) => {
                __HouseMountLoading::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<House> for Superstate<'sub>
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Loading(::sotu::SubmachineNode::Mount) => House::loading(event),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HouseMountLoading::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HouseMountLoading::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HouseMountLoading::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<House as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        House,
    >>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Loading(node) => __HouseMountLoading::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __HouseMountLoading::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Loading(first), Superstate::Loading(second)) => {
                __HouseMountLoading::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut House) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HouseMountLoading::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountLoading::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        event: Event,
        context: &mut (),
    ) -> ::sotu::private::Dispatched<House, Event> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountLoading::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    House,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for House {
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
impl ::sotu::private::BlockingSubmachine for House {}
impl ::sotu::private::ExitPointlessSubmachine for House {}
#[doc(hidden)]
pub struct __HouseMountLoading;
impl ::sotu::private::Mount<House> for __HouseMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = door::Door;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut House) -> ::core::option::Option<&mut door::Door> {
        ::sotu::private::MountField::<door::Door>::get_mut(&mut shared_storage.door)
    }
    fn release(shared_storage: &mut House) {
        ::sotu::private::MountField::<door::Door>::release(&mut shared_storage.door);
    }
    fn wrap_state(
        state: <door::Door as ::sotu::Machine>::State,
    ) -> <House as ::sotu::Machine>::State {
        State::Loading(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, door::Door>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, House>
    where
        House: 'sub,
        door::Door: 'sub,
    {
        Superstate::Loading(node)
    }
}
impl ::sotu::private::BlockingMount<House> for __HouseMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut House,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, House>,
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
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, House>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = House::default().state_machine();
    machine.handle(Enter, &mut ());
    machine.handle(door::Close, &mut ());
    machine.handle(door::Open, &mut ());
}
