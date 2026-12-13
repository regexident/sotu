use sotu::prelude::*;
mod lamp {
    use sotu::prelude::*;
    pub struct Lamp {
        pub dispatches: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Lamp {
        #[inline]
        fn default() -> Lamp {
            Lamp {
                dispatches: ::core::default::Default::default(),
            }
        }
    }
    impl Lamp {
        fn count(
            &mut self,
            _node: StateOrSuperstate<'_, State, Superstate>,
            _event: &(),
        ) {
            self.dispatches += 1;
        }
        fn dim() -> Outcome<Self> {
            Super
        }
        fn glowing() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Dim {},
    }
    impl State {
        pub fn dim() -> Self {
            Self::Dim {}
        }
    }
    pub enum Superstate {
        Glowing {},
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::dim())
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
        type Superstate<'sub> = Superstate where Self: 'sub;
        fn before_dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            node: ::sotu::StateOrSuperstate<'_, State, Superstate>,
            event: &(),
            context: &mut (),
        ) {
            ::sotu::blocking::DispatchHook::call_dispatch_hook(
                &(Self::count),
                self,
                node,
                event,
                context,
            )
        }
        fn after_dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            node: ::sotu::StateOrSuperstate<'_, State, Superstate>,
            event: &(),
            context: &mut (),
        ) {
            ::sotu::blocking::DispatchHook::call_dispatch_hook(
                &(Self::count),
                self,
                node,
                event,
                context,
            )
        }
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Dim {} => Lamp::dim(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Dim {} => ::core::option::Option::Some(Superstate::Glowing {}),
            }
        }
    }
    impl ::sotu::blocking::Superstate<Lamp> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                Superstate::Glowing {} => Lamp::glowing(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Glowing {} => ::core::option::Option::None,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Glowing { .. }, Superstate::Glowing { .. }) => true,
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
pub struct Desk {
    lamp: Option<lamp::Lamp>,
}
#[automatically_derived]
impl ::core::default::Default for Desk {
    #[inline]
    fn default() -> Desk {
        Desk {
            lamp: ::core::default::Default::default(),
        }
    }
}
impl Desk {
    fn lighting() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Lighting(<lamp::Lamp as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn lighting(state: <lamp::Lamp as ::sotu::Machine>::State) -> Self {
        Self::Lighting(state)
    }
}
pub enum Superstate<'sub> {
    Lighting(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>>,
    ),
}
impl Superstate<'_> {
    pub fn lighting() -> ::sotu::StateTarget<Desk> {
        use ::sotu::private::mount::MountOps as _;
        __DeskMountLighting::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn lighting_via(
        entry_point: <lamp::Lamp as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Desk> {
        use ::sotu::private::mount::MountOps as _;
        __DeskMountLighting::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Desk {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__DeskMountLighting, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::lighting())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Desk> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Desk> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Desk
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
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
impl ::sotu::blocking::State<Desk> for State
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Desk,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Desk> {
        match self {
            State::Lighting(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lighting(state) => {
                __DeskMountLighting::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lighting(state) => {
                __DeskMountLighting::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lighting(state) => __DeskMountLighting::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Lighting(first), State::Lighting(second)) => {
                __DeskMountLighting::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lighting(node) => __DeskMountLighting::state_is_addressed(node, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Desk, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Lighting(node) => {
                __DeskMountLighting::dispatch_state(node, shared_storage, event, context)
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
            (State::Lighting(source), State::Lighting(target)) => {
                __DeskMountLighting::internal_transition_nesting(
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
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Lighting(source), State::Lighting(target)) => {
                __DeskMountLighting::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<Desk> for Superstate<'sub>
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Desk,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Desk> {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => Desk::lighting(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(node) => {
                __DeskMountLighting::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(node) => {
                __DeskMountLighting::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(node) => {
                __DeskMountLighting::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Desk as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Desk>>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Lighting(node) => __DeskMountLighting::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(superstate)) => {
                __DeskMountLighting::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Lighting(first), Superstate::Lighting(second)) => {
                __DeskMountLighting::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Desk) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(node) => {
                __DeskMountLighting::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Inner(node)) => {
                __DeskMountLighting::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Desk, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Inner(node)) => {
                __DeskMountLighting::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Desk,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Desk {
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
impl ::sotu::private::BlockingSubmachine for Desk {}
impl ::sotu::private::ExitPointlessSubmachine for Desk {}
#[doc(hidden)]
pub struct __DeskMountLighting;
impl ::sotu::private::Mount<Desk> for __DeskMountLighting
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = lamp::Lamp;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Desk) -> ::core::option::Option<&mut lamp::Lamp> {
        ::sotu::private::MountField::<lamp::Lamp>::get_mut(&mut shared_storage.lamp)
    }
    fn release(shared_storage: &mut Desk) {
        ::sotu::private::MountField::<lamp::Lamp>::release(&mut shared_storage.lamp);
    }
    fn wrap_state(
        state: <lamp::Lamp as ::sotu::Machine>::State,
    ) -> <Desk as ::sotu::Machine>::State {
        State::Lighting(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Desk>
    where
        Desk: 'sub,
        lamp::Lamp: 'sub,
    {
        Superstate::Lighting(node)
    }
}
impl ::sotu::private::BlockingMount<Desk> for __DeskMountLighting
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Desk,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Desk>,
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
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Desk>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Desk::default().state_machine();
    machine.step(&mut ());
}
