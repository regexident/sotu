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
    impl Door {
        fn closed() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Closed {},
    }
    impl State {
        pub fn closed() -> Self {
            Self::Closed {}
        }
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
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::awaitable::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            _event: &(),
            _context: &mut (),
        ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Door>> {
            async move {
                match self {
                    State::Closed {} => Door::closed(),
                }
            }
        }
    }
    impl ::sotu::private::Submachine for Door {
        type Event = ();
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
pub struct Hall {
    door: Option<door::Door>,
}
#[automatically_derived]
impl ::core::default::Default for Hall {
    #[inline]
    fn default() -> Hall {
        Hall {
            door: ::core::default::Default::default(),
        }
    }
}
impl Hall {
    fn idle() -> Outcome<Self> {
        Transition(Superstate::loading().into(), ())
    }
    fn loading() -> Outcome<Self> {
        Handled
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
            State::Idle {} => Hall::idle(),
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
            State::Idle {} => ::core::option::Option::None,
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
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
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
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => __HallMountLoading::superstate_depth(node),
        }
    }
    fn __into_parent(self) -> ::core::option::Option<Self> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                __HallMountLoading::superstate_into_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Loading(first), Superstate::Loading(second)) => {
                __HallMountLoading::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Hall) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Loading(node) => {
                __HallMountLoading::leave_silently(node, shared_storage)
            }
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
fn main() {}
