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
    pub enum Event {}
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event {
        fn accepts(_parent: &SotuParentEvent) -> bool {
            false
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
            ::core::result::Result::Err(parent)
        }
        fn embed(self) -> SotuParentEvent {
            match self {}
        }
    }
    impl Door {
        fn opened(event: &Event) -> Outcome<Self> {
            match *event {}
        }
        fn frame(event: &Event) -> Outcome<Self> {
            match *event {}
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
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                Superstate::Frame {} => Door::frame(event),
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
    impl ::sotu::private::ExitPointlessSubmachine for Door {}
}
pub struct Hall {
    pub door: Option<door::Door>,
    pub visits: u32,
}
#[automatically_derived]
impl ::core::default::Default for Hall {
    #[inline]
    fn default() -> Hall {
        Hall {
            door: ::core::default::Default::default(),
            visits: ::core::default::Default::default(),
        }
    }
}
impl Hall {
    fn idle(visits: &mut u32) -> Outcome<Self> {
        *visits += 1;
        Super
    }
    fn loading() -> Outcome<Self> {
        Handled
    }
    fn lobby(visits: &u32) -> Outcome<Self> {
        if *visits > 1 { Handled } else { Super }
    }
    fn region() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Idle { visits: u32 },
    Loading(<door::Door as ::sotu::Machine>::State),
}
impl State {
    pub fn idle(visits: u32) -> Self {
        Self::Idle { visits }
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
    Lobby { visits: &'sub u32 },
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
        ::core::convert::Into::into(State::idle(0))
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
impl ::sotu::blocking::IntoStateMachine for Hall
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = ();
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
impl ::sotu::blocking::State<Hall> for State
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Hall> {
        match self {
            State::Idle { visits } => Hall::idle(visits),
            State::Loading(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle { .. } => {}
            State::Loading(state) => {
                __HallMountLoading::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle { .. } => {}
            State::Loading(state) => {
                __HallMountLoading::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle { visits } => {
                ::core::option::Option::Some(Superstate::Lobby { visits })
            }
            State::Loading(state) => __HallMountLoading::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Loading(first), State::Loading(second)) => {
                __HallMountLoading::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Loading(node) => __HallMountLoading::state_is_addressed(node, event),
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Hall, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Loading(node) => {
                __HallMountLoading::dispatch_state(node, shared_storage, event, context)
            }
            _ => {
                let outcome = ::sotu::blocking::State::<
                    Hall,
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
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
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
            }
            _ => {}
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Hall> for Superstate<'sub>
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Hall> {
        match self {
            Superstate::Lobby { visits } => Hall::lobby(visits),
            Superstate::Region {} => Hall::region(),
            Superstate::Loading(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Loading(::sotu::SubmachineNode::Mount) => Hall::loading(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lobby { .. } => {}
            Superstate::Region { .. } => {}
            Superstate::Loading(node) => {
                __HallMountLoading::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lobby { .. } => {}
            Superstate::Region { .. } => {}
            Superstate::Loading(node) => {
                __HallMountLoading::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HallMountLoading::run_initial_effect(node, shared_storage, context)
            }
            _ => {
                if let ::core::option::Option::Some(effect) = <Self as ::sotu::blocking::Superstate<
                    Hall,
                >>::initial_effect(self) {
                    <Hall as ::sotu::blocking::IntoStateMachine>::call_effect(
                        shared_storage,
                        &effect,
                        context,
                    );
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
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lobby { .. } => {
                ::core::option::Option::Some(Superstate::Region {})
            }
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
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lobby { .. } => 2usize,
            Superstate::Region { .. } => 1usize,
            Superstate::Loading(node) => __HallMountLoading::superstate_depth(node),
        }
    }
    fn __into_parent(self) -> ::core::option::Option<Self> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lobby { .. } => {
                ::core::option::Option::Some(Superstate::Region {})
            }
            Superstate::Region {} => ::core::option::Option::None,
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::Some(Superstate::Region {})
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __HallMountLoading::superstate_into_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Lobby { .. }, Superstate::Lobby { .. }) => true,
            (Superstate::Region { .. }, Superstate::Region { .. }) => true,
            (Superstate::Loading(first), Superstate::Loading(second)) => {
                __HallMountLoading::same_superstate(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Hall) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HallMountLoading::leave_silently(node, shared_storage)
            }
            _ => {}
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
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
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Hall, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                __HallMountLoading::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Hall,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Hall {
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
impl ::sotu::private::BlockingSubmachine for Hall {}
impl ::sotu::private::ExitPointlessSubmachine for Hall {}
#[doc(hidden)]
pub struct __HallMountLoading;
impl ::sotu::private::Mount<Hall> for __HallMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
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
impl ::sotu::private::BlockingMount<Hall> for __HallMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
    door::Door: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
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
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Hall>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let _machine = Hall::default().state_machine();
}
