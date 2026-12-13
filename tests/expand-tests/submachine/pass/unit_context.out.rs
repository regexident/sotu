use sotu::prelude::*;
mod lamp {
    use sotu::prelude::*;
    pub struct Lamp {
        pub toggles: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Lamp {
        #[inline]
        fn default() -> Lamp {
            Lamp {
                toggles: ::core::default::Default::default(),
            }
        }
    }
    impl Lamp {
        fn off(&mut self) -> Outcome<Self> {
            self.toggles += 1;
            Handled
        }
        fn reset(&mut self) {
            self.toggles = 0;
        }
    }
    pub enum State {
        Off {},
    }
    impl State {
        pub fn off() -> Self {
            Self::Off {}
        }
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
    impl ::sotu::blocking::IntoStateMachine for Lamp {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Off {} => Lamp::off(shared_storage),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            match self {
                State::Off {} => Lamp::reset(shared_storage),
            }
        }
    }
    impl ::sotu::private::Submachine for Lamp {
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
    impl ::sotu::private::BlockingSubmachine for Lamp {}
    impl ::sotu::private::ExitPointlessSubmachine for Lamp {}
}
pub struct Room {
    lamp: Option<lamp::Lamp>,
}
#[automatically_derived]
impl ::core::default::Default for Room {
    #[inline]
    fn default() -> Room {
        Room {
            lamp: ::core::default::Default::default(),
        }
    }
}
impl Room {
    fn lit(context: &mut u32) -> Outcome<Self> {
        *context += 1;
        Handled
    }
}
pub enum State {
    Lit(<lamp::Lamp as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn lit(state: <lamp::Lamp as ::sotu::Machine>::State) -> Self {
        Self::Lit(state)
    }
}
pub enum Superstate<'sub> {
    Lit(::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>>),
}
impl Superstate<'_> {
    pub fn lit() -> ::sotu::StateTarget<Room> {
        use ::sotu::private::mount::MountOps as _;
        __RoomMountLit::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn lit_via(
        entry_point: <lamp::Lamp as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Room> {
        use ::sotu::private::mount::MountOps as _;
        __RoomMountLit::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Room {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__RoomMountLit, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::lit())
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
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = ();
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
        context: &mut u32,
    ) {
        ::sotu::private::run_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::blocking::State<Room> for State
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut u32,
    ) -> ::sotu::Outcome<Room> {
        match self {
            State::Lit(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit(state) => {
                __RoomMountLit::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit(state) => {
                __RoomMountLit::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit(state) => __RoomMountLit::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Lit(first), State::Lit(second)) => {
                __RoomMountLit::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit(node) => __RoomMountLit::state_is_addressed(node, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        event: (),
        context: &mut u32,
    ) -> ::sotu::private::Dispatched<Room, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lit(node) => {
                __RoomMountLit::dispatch_state(node, shared_storage, event, context)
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
            (State::Lit(source), State::Lit(target)) => {
                __RoomMountLit::internal_transition_nesting(source, target, exit_levels)
            }
        }
    }
    fn __internal_transition_hook<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
        phase: ::sotu::private::TransitionPhase,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Lit(source), State::Lit(target)) => {
                __RoomMountLit::internal_transition_hook(
                    source,
                    target,
                    exit_levels,
                    nesting,
                    phase,
                    shared_storage,
                    context,
                )
            }
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Room> for Superstate<'sub>
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        context: &mut u32,
    ) -> ::sotu::Outcome<Room> {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
            Superstate::Lit(::sotu::SubmachineNode::Mount) => Room::lit(context),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(node) => {
                __RoomMountLit::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(node) => {
                __RoomMountLit::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(node) => {
                __RoomMountLit::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Room>>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Lit(node) => __RoomMountLit::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(superstate)) => {
                __RoomMountLit::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Lit(first), Superstate::Lit(second)) => {
                __RoomMountLit::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Room) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(node) => __RoomMountLit::leave_silently(node, shared_storage),
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Inner(node)) => {
                __RoomMountLit::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        event: (),
        context: &mut u32,
    ) -> ::sotu::private::Dispatched<Room, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Inner(node)) => {
                __RoomMountLit::dispatch_superstate(node, shared_storage, event, context)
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
pub struct __RoomMountLit;
impl ::sotu::private::Mount<Room> for __RoomMountLit
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = lamp::Lamp;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Room) -> ::core::option::Option<&mut lamp::Lamp> {
        ::sotu::private::MountField::<lamp::Lamp>::get_mut(&mut shared_storage.lamp)
    }
    fn release(shared_storage: &mut Room) {
        ::sotu::private::MountField::<lamp::Lamp>::release(&mut shared_storage.lamp);
    }
    fn wrap_state(
        state: <lamp::Lamp as ::sotu::Machine>::State,
    ) -> <Room as ::sotu::Machine>::State {
        State::Lit(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Room>
    where
        Room: 'sub,
        lamp::Lamp: 'sub,
    {
        Superstate::Lit(node)
    }
}
impl ::sotu::private::BlockingMount<Room> for __RoomMountLit
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Room,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
    ) {
        ::sotu::private::DefaultInstance::<
            lamp::Lamp,
        >::fill_default(&mut shared_storage.lamp);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
        operation: O,
    ) -> O::Output {
        {
            let mut child_context = (sotu::event::unit_context)(context);
            operation.run(&mut child_context)
        }
    }
}
fn main() {
    let mut context = 0;
    let mut machine = Room::default().state_machine();
    machine.step(&mut context);
}
