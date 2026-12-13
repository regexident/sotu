use sotu::prelude::*;
mod fan {
    use sotu::prelude::*;
    pub struct Fan;
    #[automatically_derived]
    impl ::core::default::Default for Fan {
        #[inline]
        fn default() -> Fan {
            Fan {}
        }
    }
    impl Fan {
        fn slow() -> Outcome<Self> {
            Super
        }
        fn fast() -> Outcome<Self> {
            Super
        }
        fn spinning() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Slow {},
        Fast {},
    }
    impl State {
        pub fn slow() -> Self {
            Self::Slow {}
        }
        pub fn fast() -> Self {
            Self::Fast {}
        }
    }
    pub enum Superstate {
        Spinning {},
    }
    impl ::sotu::Machine for Fan {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::slow())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Fan> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Fan> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Fan {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
    }
    impl ::sotu::blocking::State<Fan> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Fan> {
            match self {
                State::Slow {} => Fan::slow(),
                State::Fast {} => Fan::fast(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Slow {} => ::core::option::Option::Some(Superstate::Spinning {}),
                State::Fast {} => ::core::option::Option::Some(Superstate::Spinning {}),
            }
        }
    }
    impl ::sotu::blocking::Superstate<Fan> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Fan> {
            match self {
                Superstate::Spinning {} => Fan::spinning(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Spinning {} => ::core::option::Option::None,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Spinning { .. }, Superstate::Spinning { .. }) => true,
            }
        }
    }
    impl ::sotu::private::Submachine for Fan {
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
    impl ::sotu::private::BlockingSubmachine for Fan {}
    impl ::sotu::private::ExitPointlessSubmachine for Fan {}
}
pub struct Room {
    fan: fan::Fan,
}
#[automatically_derived]
impl ::core::default::Default for Room {
    #[inline]
    fn default() -> Room {
        Room {
            fan: ::core::default::Default::default(),
        }
    }
}
impl Room {
    fn lit() -> Outcome<Self> {
        Super
    }
    /// The fan keeps its storage between activations.
    fn cool() -> Outcome<Self> {
        LocalTransition(State::cooling(fan::State::fast()).into(), ())
    }
    fn powered() -> Outcome<Self> {
        LocalTransition(State::lit().into(), ())
    }
}
pub enum State {
    Lit {},
    /// The fan keeps its storage between activations.
    Cooling(<fan::Fan as ::sotu::Machine>::State),
}
impl State {
    pub fn lit() -> Self {
        Self::Lit {}
    }
    /// The fan keeps its storage between activations.
    ///
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn cooling(state: <fan::Fan as ::sotu::Machine>::State) -> Self {
        Self::Cooling(state)
    }
}
pub enum Superstate<'sub> {
    Powered {},
    /// The fan keeps its storage between activations.
    Cooling(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, fan::Fan>>,
    ),
}
impl Superstate<'_> {
    pub fn cooling() -> ::sotu::StateTarget<Room> {
        use ::sotu::private::mount::MountOps as _;
        __RoomMountCooling::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn cooling_via(
        entry_point: <fan::Fan as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Room> {
        use ::sotu::private::mount::MountOps as _;
        __RoomMountCooling::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Room {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__RoomMountCooling, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::cooling(fan::State::slow()))
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Room> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Room> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Room
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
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
impl ::sotu::blocking::State<Room> for State
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Room> {
        match self {
            State::Lit {} => Room::lit(),
            State::Cooling(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit { .. } => {}
            State::Cooling(state) => {
                __RoomMountCooling::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit { .. } => {}
            State::Cooling(state) => {
                __RoomMountCooling::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit {} => ::core::option::Option::Some(Superstate::Powered {}),
            State::Cooling(state) => __RoomMountCooling::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Lit { .. }, State::Lit { .. }) => true,
            (State::Cooling(first), State::Cooling(second)) => {
                __RoomMountCooling::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Cooling(node) => __RoomMountCooling::state_is_addressed(node, event),
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Room, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Cooling(node) => {
                __RoomMountCooling::dispatch_state(node, shared_storage, event, context)
            }
            _ => {
                let outcome = ::sotu::blocking::State::<
                    Room,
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
            (State::Cooling(source), State::Cooling(target)) => {
                __RoomMountCooling::internal_transition_nesting(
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
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Cooling(source), State::Cooling(target)) => {
                __RoomMountCooling::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<Room> for Superstate<'sub>
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Room> {
        match self {
            Superstate::Powered {} => Room::powered(),
            Superstate::Cooling(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => Room::cool(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Powered { .. } => {}
            Superstate::Cooling(node) => {
                __RoomMountCooling::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Powered { .. } => {}
            Superstate::Cooling(node) => {
                __RoomMountCooling::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Cooling(node) => {
                __RoomMountCooling::run_initial_effect(node, shared_storage, context)
            }
            _ => {
                if let ::core::option::Option::Some(effect) = <Self as ::sotu::blocking::Superstate<
                    Room,
                >>::initial_effect(self) {
                    <Room as ::sotu::blocking::IntoStateMachine>::call_effect(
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
    ) -> <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Room>>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Cooling(node) => __RoomMountCooling::initial_entries(node),
            _ => {
                <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    Room,
                >>::no_entries()
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Powered {} => ::core::option::Option::None,
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::Some(Superstate::Powered {})
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(superstate)) => {
                __RoomMountCooling::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
            (Superstate::Cooling(first), Superstate::Cooling(second)) => {
                __RoomMountCooling::same_superstate(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Room) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Cooling(node) => {
                __RoomMountCooling::leave_silently(node, shared_storage)
            }
            _ => {}
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Inner(node)) => {
                __RoomMountCooling::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Room, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Inner(node)) => {
                __RoomMountCooling::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Room,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Room {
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
impl ::sotu::private::BlockingSubmachine for Room {}
impl ::sotu::private::ExitPointlessSubmachine for Room {}
#[doc(hidden)]
pub struct __RoomMountCooling;
impl ::sotu::private::Mount<Room> for __RoomMountCooling
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = fan::Fan;
    const DEPTH: usize = 2usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Room) -> ::core::option::Option<&mut fan::Fan> {
        ::sotu::private::MountField::<fan::Fan>::get_mut(&mut shared_storage.fan)
    }
    fn release(shared_storage: &mut Room) {
        ::sotu::private::MountField::<fan::Fan>::release(&mut shared_storage.fan);
    }
    fn wrap_state(
        state: <fan::Fan as ::sotu::Machine>::State,
    ) -> <Room as ::sotu::Machine>::State {
        State::Cooling(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, fan::Fan>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Room>
    where
        Room: 'sub,
        fan::Fan: 'sub,
    {
        Superstate::Cooling(node)
    }
}
impl ::sotu::private::BlockingMount<Room> for __RoomMountCooling
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Room,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
    ) {
        ::sotu::private::DefaultInstance::<
            fan::Fan,
        >::fill_default(&mut shared_storage.fan);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Room::default().state_machine();
    machine.step(&mut ());
}
