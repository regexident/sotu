use sotu::prelude::*;
mod pump {
    use sotu::prelude::*;
    pub struct Pump {
        pub transitions: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Pump {
        #[inline]
        fn default() -> Pump {
            Pump {
                transitions: ::core::default::Default::default(),
            }
        }
    }
    impl Pump {
        fn count(&mut self, _source: &State, _target: &State) {
            self.transitions += 1;
        }
        fn off() -> Outcome<Self> {
            Transition(State::on().into(), ())
        }
        fn on() -> Outcome<Self> {
            Transition(State::off().into(), ())
        }
    }
    pub enum State {
        Off {},
        On {},
    }
    impl State {
        pub fn off() -> Self {
            Self::Off {}
        }
        pub fn on() -> Self {
            Self::On {}
        }
    }
    impl ::sotu::Machine for Pump {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::off())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Pump> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Pump> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Pump {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
        fn before_transition<'ctx, 'data: 'ctx>(
            &mut self,
            source: &State,
            target: &State,
            context: &mut (),
        ) {
            ::sotu::blocking::TransitionHook::call_transition_hook(
                &(Self::count),
                self,
                source,
                target,
                context,
            )
        }
        fn after_transition<'ctx, 'data: 'ctx>(
            &mut self,
            source: &State,
            target: &State,
            context: &mut (),
        ) {
            ::sotu::blocking::TransitionHook::call_transition_hook(
                &(Self::count),
                self,
                source,
                target,
                context,
            )
        }
    }
    impl ::sotu::blocking::State<Pump> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Pump,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Pump> {
            match self {
                State::Off {} => Pump::off(),
                State::On {} => Pump::on(),
            }
        }
    }
    impl ::sotu::private::Submachine for Pump {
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
    impl ::sotu::private::BlockingSubmachine for Pump {}
    impl ::sotu::private::ExitPointlessSubmachine for Pump {}
}
pub struct Station {
    pump: Option<pump::Pump>,
}
#[automatically_derived]
impl ::core::default::Default for Station {
    #[inline]
    fn default() -> Station {
        Station {
            pump: ::core::default::Default::default(),
        }
    }
}
impl Station {
    fn pumping() -> Outcome<Self> {
        Handled
    }
    fn closed() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Closed {},
    Pumping(<pump::Pump as ::sotu::Machine>::State),
}
impl State {
    pub fn closed() -> Self {
        Self::Closed {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn pumping(state: <pump::Pump as ::sotu::Machine>::State) -> Self {
        Self::Pumping(state)
    }
}
pub enum Superstate<'sub> {
    Pumping(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, pump::Pump>>,
    ),
}
impl Superstate<'_> {
    pub fn pumping() -> ::sotu::StateTarget<Station> {
        use ::sotu::private::mount::MountOps as _;
        __StationMountPumping::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn pumping_via(
        entry_point: <pump::Pump as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Station> {
        use ::sotu::private::mount::MountOps as _;
        __StationMountPumping::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Station {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__StationMountPumping, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::pumping())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Station> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Station> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Station
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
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
impl ::sotu::blocking::State<Station> for State
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Station,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Station> {
        match self {
            State::Closed {} => Station::closed(),
            State::Pumping(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Closed { .. } => {}
            State::Pumping(state) => {
                __StationMountPumping::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Closed { .. } => {}
            State::Pumping(state) => {
                __StationMountPumping::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Closed {} => ::core::option::Option::None,
            State::Pumping(state) => __StationMountPumping::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Closed { .. }, State::Closed { .. }) => true,
            (State::Pumping(first), State::Pumping(second)) => {
                __StationMountPumping::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Pumping(node) => {
                __StationMountPumping::state_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Station, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Pumping(node) => {
                __StationMountPumping::dispatch_state(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::State::<
                    Station,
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
            (State::Pumping(source), State::Pumping(target)) => {
                __StationMountPumping::internal_transition_nesting(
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
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Pumping(source), State::Pumping(target)) => {
                __StationMountPumping::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<Station> for Superstate<'sub>
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Station,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Station> {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => Station::pumping(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(node) => {
                __StationMountPumping::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(node) => {
                __StationMountPumping::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(node) => {
                __StationMountPumping::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Station as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Station,
    >>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Pumping(node) => __StationMountPumping::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(superstate)) => {
                __StationMountPumping::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Pumping(first), Superstate::Pumping(second)) => {
                __StationMountPumping::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Station) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(node) => {
                __StationMountPumping::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(node)) => {
                __StationMountPumping::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Station, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(node)) => {
                __StationMountPumping::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Station,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Station {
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
impl ::sotu::private::BlockingSubmachine for Station {}
impl ::sotu::private::ExitPointlessSubmachine for Station {}
#[doc(hidden)]
pub struct __StationMountPumping;
impl ::sotu::private::Mount<Station> for __StationMountPumping
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = pump::Pump;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(
        shared_storage: &mut Station,
    ) -> ::core::option::Option<&mut pump::Pump> {
        ::sotu::private::MountField::<pump::Pump>::get_mut(&mut shared_storage.pump)
    }
    fn release(shared_storage: &mut Station) {
        ::sotu::private::MountField::<pump::Pump>::release(&mut shared_storage.pump);
    }
    fn wrap_state(
        state: <pump::Pump as ::sotu::Machine>::State,
    ) -> <Station as ::sotu::Machine>::State {
        State::Pumping(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, pump::Pump>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Station>
    where
        Station: 'sub,
        pump::Pump: 'sub,
    {
        Superstate::Pumping(node)
    }
}
impl ::sotu::private::BlockingMount<Station> for __StationMountPumping
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Station,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Station>,
    ) {
        ::sotu::private::DefaultInstance::<
            pump::Pump,
        >::fill_default(&mut shared_storage.pump);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Station>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Station::default().state_machine();
    machine.step(&mut ());
}
