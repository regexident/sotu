use sotu::prelude::*;
mod bell {
    use sotu::prelude::*;
    pub struct Bell;
    #[automatically_derived]
    impl ::core::default::Default for Bell {
        #[inline]
        fn default() -> Bell {
            Bell {}
        }
    }
    pub struct Ring;
    pub enum Event {
        Ring(Ring),
    }
    impl ::core::convert::From<Ring> for Event {
        fn from(value: Ring) -> Self {
            Self::Ring(value)
        }
    }
    impl ::sotu::event::Variant<Ring> for Event {
        fn from_variant(value: Ring) -> Self {
            Self::Ring(value)
        }
        fn into_variant(self) -> ::core::result::Result<Ring, Self> {
            match self {
                Self::Ring(value) => ::core::result::Result::Ok(value),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Ring> {
            match self {
                Self::Ring(value) => ::core::option::Option::Some(value),
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Ring>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Ring>>::as_variant_ref(parent)
                .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
            let parent = match <SotuParentEvent as ::sotu::event::Variant<
                Ring,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Ring(value));
                }
                ::core::result::Result::Err(parent) => parent,
            };
            ::core::result::Result::Err(parent)
        }
        fn embed(self) -> SotuParentEvent {
            match self {
                Self::Ring(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Ring,
                    >>::from_variant(value)
                }
            }
        }
    }
    impl Bell {
        fn silent(event: &Event) -> Outcome<Self> {
            match event {
                Event::Ring(_) => Handled,
            }
        }
    }
    pub enum State {
        Silent {},
    }
    impl State {
        pub fn silent() -> Self {
            Self::Silent {}
        }
    }
    impl ::sotu::Machine for Bell {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::silent())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Bell> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Bell> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Bell {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Bell> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Bell,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Bell> {
            match self {
                State::Silent {} => Bell::silent(event),
            }
        }
    }
    impl ::sotu::private::Submachine for Bell {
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
    impl ::sotu::private::BlockingSubmachine for Bell {}
    impl ::sotu::private::ExitPointlessSubmachine for Bell {}
}
pub struct Enter;
pub enum Event {
    Enter(Enter),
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
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Enter> {
        match self {
            Self::Enter(value) => ::core::option::Option::Some(value),
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<Enter>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Enter>>::as_variant_ref(parent)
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
        ::core::result::Result::Err(parent)
    }
    fn embed(self) -> SotuParentEvent {
        match self {
            Self::Enter(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Enter>>::from_variant(value)
            }
        }
    }
}
pub struct House {
    bell: Option<bell::Bell>,
}
#[automatically_derived]
impl ::core::default::Default for House {
    #[inline]
    fn default() -> House {
        House {
            bell: ::core::default::Default::default(),
        }
    }
}
impl House {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => Transition(Superstate::ringing().into(), ()),
        }
    }
    fn ringing() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Idle {},
    Ringing(<bell::Bell as ::sotu::Machine>::State),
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
    pub fn ringing(state: <bell::Bell as ::sotu::Machine>::State) -> Self {
        Self::Ringing(state)
    }
}
pub enum Superstate<'sub> {
    Ringing(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, bell::Bell>>,
    ),
}
impl Superstate<'_> {
    pub fn ringing() -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountRinging::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn ringing_via(
        entry_point: <bell::Bell as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountRinging::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for House {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__HouseMountRinging, ());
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            State::Idle {} => House::idle(event),
            State::Ringing(_) => ::sotu::Outcome::Super,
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
            State::Ringing(state) => {
                __HouseMountRinging::enter_state(state, shared_storage, context)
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
            State::Ringing(state) => {
                __HouseMountRinging::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Idle {} => ::core::option::Option::None,
            State::Ringing(state) => __HouseMountRinging::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Ringing(first), State::Ringing(second)) => {
                __HouseMountRinging::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Ringing(node) => __HouseMountRinging::state_is_addressed(node, event),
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
            State::Ringing(node) => {
                __HouseMountRinging::dispatch_state(node, shared_storage, event, context)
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
            (State::Ringing(source), State::Ringing(target)) => {
                __HouseMountRinging::internal_transition_nesting(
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
            (State::Ringing(source), State::Ringing(target)) => {
                __HouseMountRinging::internal_transition_hook(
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        _event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => House::ringing(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Ringing(node) => {
                __HouseMountRinging::enter_superstate(node, shared_storage, context)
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
            Superstate::Ringing(node) => {
                __HouseMountRinging::exit_superstate(node, shared_storage, context)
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
            Superstate::Ringing(node) => {
                __HouseMountRinging::run_initial_effect(node, shared_storage, context)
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
            Superstate::Ringing(node) => __HouseMountRinging::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(superstate)) => {
                __HouseMountRinging::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Ringing(first), Superstate::Ringing(second)) => {
                __HouseMountRinging::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut House) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Ringing(node) => {
                __HouseMountRinging::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountRinging::superstate_is_addressed(node, event)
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
            Superstate::Ringing(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountRinging::dispatch_superstate(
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
pub struct __HouseMountRinging;
impl ::sotu::private::Mount<House> for __HouseMountRinging
where
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = bell::Bell;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut House) -> ::core::option::Option<&mut bell::Bell> {
        ::sotu::private::MountField::<bell::Bell>::get_mut(&mut shared_storage.bell)
    }
    fn release(shared_storage: &mut House) {
        ::sotu::private::MountField::<bell::Bell>::release(&mut shared_storage.bell);
    }
    fn wrap_state(
        state: <bell::Bell as ::sotu::Machine>::State,
    ) -> <House as ::sotu::Machine>::State {
        State::Ringing(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, bell::Bell>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, House>
    where
        House: 'sub,
        bell::Bell: 'sub,
    {
        Superstate::Ringing(node)
    }
}
impl ::sotu::private::BlockingMount<House> for __HouseMountRinging
where
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut House,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, House>,
    ) {
        ::sotu::private::DefaultInstance::<
            bell::Bell,
        >::fill_default(&mut shared_storage.bell);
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
fn main() {}
