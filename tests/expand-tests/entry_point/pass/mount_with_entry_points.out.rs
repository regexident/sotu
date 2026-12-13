use sotu::prelude::*;
mod latch {
    use sotu::prelude::*;
    pub struct Latch;
    #[automatically_derived]
    impl ::core::default::Default for Latch {
        #[inline]
        fn default() -> Latch {
            Latch {}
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
    pub enum Entry {
        Drawn,
    }
    impl Latch {
        fn enter(entry_point: Entry) -> (StateTarget<Self>, ()) {
            match entry_point {
                Entry::Drawn => (State::drawn().into(), ()),
            }
        }
        fn set(event: &Event) -> Outcome<Self> {
            match *event {}
        }
        fn drawn(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
    pub enum State {
        Set {},
        Drawn {},
    }
    impl State {
        pub fn set() -> Self {
            Self::Set {}
        }
        pub fn drawn() -> Self {
            Self::Drawn {}
        }
    }
    impl ::sotu::Machine for Latch {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::set())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Latch> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Latch> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Latch {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Latch> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Latch,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Latch> {
            match self {
                State::Set {} => Latch::set(event),
                State::Drawn {} => Latch::drawn(event),
            }
        }
    }
    impl ::sotu::private::Submachine for Latch {
        type Event = Event;
        type Mode = ::sotu::private::Blocking;
        type EntryPoint = Entry;
        fn __enter(
            entry_point: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            Latch::enter(entry_point)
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
    impl ::sotu::private::BlockingSubmachine for Latch {}
    impl ::sotu::private::ExitPointlessSubmachine for Latch {}
}
mod door {
    use sotu::prelude::*;
    use super::latch;
    pub struct Door {
        latch: Option<latch::Latch>,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                latch: ::core::default::Default::default(),
            }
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
    pub enum Entry {
        Unlatched,
    }
    /// The entry point of the door targets an entry point of its latch.
    impl Door {
        fn enter(entry_point: Entry) -> (StateTarget<Self>, ()) {
            match entry_point {
                Entry::Unlatched => (Superstate::latch_via(latch::Entry::Drawn), ()),
            }
        }
        fn latch(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
    pub enum State {
        Latch(<latch::Latch as ::sotu::Machine>::State),
    }
    impl State {
        /// Return the state that enters the mounted machine at the arbitrary leaf
        /// `state`, bypassing its initial transition and its entry points.
        ///
        /// This extends UML and weakens the encapsulation of the mounted machine,
        /// whose parent names one of its leaves. It exists so that history kept by
        /// the parent can restore the configuration of the mounted machine.
        pub fn latch(state: <latch::Latch as ::sotu::Machine>::State) -> Self {
            Self::Latch(state)
        }
    }
    pub enum Superstate<'sub> {
        Latch(
            ::sotu::SubmachineNode<
                ::sotu::private::SubmachineSuperstate<'sub, latch::Latch>,
            >,
        ),
    }
    impl Superstate<'_> {
        pub fn latch() -> ::sotu::StateTarget<Door> {
            use ::sotu::private::mount::MountOps as _;
            __DoorMountLatch::initial_target()
        }
        /// Return a target that enters the mounted machine through `entry_point`.
        ///
        /// The target names the mount node, so a transition to it exits and re-enters
        /// that node. After the entry action of the mount, the entry effect of the entry
        /// point runs through the effect handler of the mounted machine, which is then
        /// entered down to the target of its entry point handler instead of through its
        /// initial transition. A mounted machine without entry points has the
        /// uninhabited entry point type `Infallible`, so the function can not be called.
        pub fn latch_via(
            entry_point: <latch::Latch as ::sotu::private::Submachine>::EntryPoint,
        ) -> ::sotu::StateTarget<Door> {
            use ::sotu::private::mount::MountOps as _;
            __DoorMountLatch::entry_point_target(entry_point)
        }
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = (__DoorMountLatch, ());
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(Superstate::latch())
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
    impl ::sotu::blocking::IntoStateMachine for Door
    where
        latch::Latch: ::sotu::private::BlockingSubmachine,
        latch::Latch: ::sotu::private::ExitPointlessSubmachine,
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
    impl ::sotu::blocking::State<Door> for State
    where
        latch::Latch: ::sotu::private::BlockingSubmachine,
        latch::Latch: ::sotu::private::ExitPointlessSubmachine,
    {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            _event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Latch(_) => ::sotu::Outcome::Super,
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Latch(state) => {
                    __DoorMountLatch::enter_state(state, shared_storage, context)
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Latch(state) => {
                    __DoorMountLatch::exit_state(state, shared_storage, context)
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Latch(state) => __DoorMountLatch::state_superstate(state),
            }
        }
        fn same_state(&self, other: &Self) -> bool {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, other) {
                (State::Latch(first), State::Latch(second)) => {
                    __DoorMountLatch::same_state(first, second)
                }
            }
        }
        fn __is_addressed(&self, event: Event) -> (bool, Event) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Latch(node) => __DoorMountLatch::state_is_addressed(node, event),
            }
        }
        fn __dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            event: Event,
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Door, Event> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Latch(node) => {
                    __DoorMountLatch::dispatch_state(
                        node,
                        shared_storage,
                        event,
                        context,
                    )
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
                (State::Latch(source), State::Latch(target)) => {
                    __DoorMountLatch::internal_transition_nesting(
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
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, target) {
                (State::Latch(source), State::Latch(target)) => {
                    __DoorMountLatch::internal_transition_hook(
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
    impl<'sub> ::sotu::blocking::Superstate<Door> for Superstate<'sub>
    where
        latch::Latch: ::sotu::private::BlockingSubmachine,
        latch::Latch: ::sotu::private::ExitPointlessSubmachine,
    {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Inner(_)) => {
                    ::sotu::Outcome::Super
                }
                Superstate::Latch(::sotu::SubmachineNode::Mount) => Door::latch(event),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(node) => {
                    __DoorMountLatch::enter_superstate(node, shared_storage, context)
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(node) => {
                    __DoorMountLatch::exit_superstate(node, shared_storage, context)
                }
            }
        }
        fn __run_initial_effect<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(node) => {
                    __DoorMountLatch::run_initial_effect(node, shared_storage, context)
                }
            }
        }
        fn __initial_entries(
            &self,
        ) -> <<Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Door,
        >>::Entries {
            use ::sotu::private::mount::MountOps as _;
            match self {
                Superstate::Latch(node) => __DoorMountLatch::initial_entries(node),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    ::core::option::Option::None
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(superstate)) => {
                    __DoorMountLatch::superstate_parent(superstate)
                }
            }
        }
        fn same_state(&self, other: &Superstate<'_>) -> bool {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, other) {
                (Superstate::Latch(first), Superstate::Latch(second)) => {
                    __DoorMountLatch::same_superstate(first, second)
                }
            }
        }
        fn __leave_silently(&mut self, shared_storage: &mut Door) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(node) => {
                    __DoorMountLatch::leave_silently(node, shared_storage)
                }
            }
        }
        fn __is_addressed(&self, event: Event) -> (bool, Event) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Inner(node)) => {
                    __DoorMountLatch::superstate_is_addressed(node, event)
                }
                _ => (true, event),
            }
        }
        fn __dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            event: Event,
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Door, Event> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Inner(node)) => {
                    __DoorMountLatch::dispatch_superstate(
                        node,
                        shared_storage,
                        event,
                        context,
                    )
                }
                _ => {
                    let outcome = ::sotu::blocking::Superstate::<
                        Door,
                    >::call_handler(self, shared_storage, &event, context);
                    ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::from(outcome),
                        event: event,
                    }
                }
            }
        }
    }
    impl ::sotu::private::Submachine for Door {
        type Event = Event;
        type Mode = ::sotu::private::Blocking;
        type EntryPoint = Entry;
        fn __enter(
            entry_point: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            Door::enter(entry_point)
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
    #[doc(hidden)]
    pub struct __DoorMountLatch;
    impl ::sotu::private::Mount<Door> for __DoorMountLatch
    where
        latch::Latch: ::sotu::private::BlockingSubmachine,
        latch::Latch: ::sotu::private::ExitPointlessSubmachine,
    {
        type Child = latch::Latch;
        const DEPTH: usize = 1usize;
        type Position = ::sotu::private::First;
        fn instance(
            shared_storage: &mut Door,
        ) -> ::core::option::Option<&mut latch::Latch> {
            ::sotu::private::MountField::<
                latch::Latch,
            >::get_mut(&mut shared_storage.latch)
        }
        fn release(shared_storage: &mut Door) {
            ::sotu::private::MountField::<
                latch::Latch,
            >::release(&mut shared_storage.latch);
        }
        fn wrap_state(
            state: <latch::Latch as ::sotu::Machine>::State,
        ) -> <Door as ::sotu::Machine>::State {
            State::Latch(state)
        }
        fn wrap_superstate<'sub>(
            node: ::sotu::SubmachineNode<
                ::sotu::private::SubmachineSuperstate<'sub, latch::Latch>,
            >,
        ) -> ::sotu::private::SubmachineSuperstate<'sub, Door>
        where
            Door: 'sub,
            latch::Latch: 'sub,
        {
            Superstate::Latch(node)
        }
    }
    impl ::sotu::private::BlockingMount<Door> for __DoorMountLatch
    where
        latch::Latch: ::sotu::private::BlockingSubmachine,
        latch::Latch: ::sotu::private::ExitPointlessSubmachine,
    {
        type ExitPoints = ::sotu::private::ExitPointless;
        fn install<'ctx, 'data: 'ctx>(
            shared_storage: &mut Door,
            _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Door>,
        ) {
            ::sotu::private::DefaultInstance::<
                latch::Latch,
            >::fill_default(&mut shared_storage.latch);
        }
        fn with_context<
            'ctx,
            'data: 'ctx,
            O: ::sotu::private::ContextOperation<Self::Child>,
        >(
            context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Door>,
            operation: O,
        ) -> O::Output {
            operation.run(context)
        }
    }
}
pub struct Enter;
pub struct Restore;
pub enum Event {
    Enter(Enter),
    Restore(Restore),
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
impl ::core::convert::From<Restore> for Event {
    fn from(value: Restore) -> Self {
        Self::Restore(value)
    }
}
impl ::sotu::event::Variant<Restore> for Event {
    fn from_variant(value: Restore) -> Self {
        Self::Restore(value)
    }
    fn into_variant(self) -> ::core::result::Result<Restore, Self> {
        match self {
            Self::Restore(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Restore> {
        match self {
            Self::Restore(value) => ::core::option::Option::Some(value),
            _ => ::core::option::Option::None,
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<Enter>,
    SotuParentEvent: ::sotu::event::Variant<Restore>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Enter>>::as_variant_ref(parent)
            .is_some()
            || <SotuParentEvent as ::sotu::event::Variant<
                Restore,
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
            Restore,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Restore(value));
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
            Self::Restore(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Restore>>::from_variant(value)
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
    fn outside(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => {
                Transition(Superstate::door_via(door::Entry::Unlatched).into(), ())
            }
            Event::Restore(_) => {
                Transition(
                    State::door(door::State::latch(latch::State::drawn())).into(),
                    (),
                )
            }
        }
    }
    fn door() -> Outcome<Self> {
        Super
    }
}
pub enum State {
    Outside {},
    Door(<door::Door as ::sotu::Machine>::State),
}
impl State {
    pub fn outside() -> Self {
        Self::Outside {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn door(state: <door::Door as ::sotu::Machine>::State) -> Self {
        Self::Door(state)
    }
}
pub enum Superstate<'sub> {
    Door(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, door::Door>>,
    ),
}
impl Superstate<'_> {
    pub fn door() -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountDoor::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn door_via(
        entry_point: <door::Door as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<House> {
        use ::sotu::private::mount::MountOps as _;
        __HouseMountDoor::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for House {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__HouseMountDoor, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::outside())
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
            State::Outside {} => House::outside(event),
            State::Door(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Outside { .. } => {}
            State::Door(state) => {
                __HouseMountDoor::enter_state(state, shared_storage, context)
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
            State::Outside { .. } => {}
            State::Door(state) => {
                __HouseMountDoor::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Outside {} => ::core::option::Option::None,
            State::Door(state) => __HouseMountDoor::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Outside { .. }, State::Outside { .. }) => true,
            (State::Door(first), State::Door(second)) => {
                __HouseMountDoor::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Door(node) => __HouseMountDoor::state_is_addressed(node, event),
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
            State::Door(node) => {
                __HouseMountDoor::dispatch_state(node, shared_storage, event, context)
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
            (State::Door(source), State::Door(target)) => {
                __HouseMountDoor::internal_transition_nesting(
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
            (State::Door(source), State::Door(target)) => {
                __HouseMountDoor::internal_transition_hook(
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
        _event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
            Superstate::Door(::sotu::SubmachineNode::Mount) => House::door(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Door(node) => {
                __HouseMountDoor::enter_superstate(node, shared_storage, context)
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
            Superstate::Door(node) => {
                __HouseMountDoor::exit_superstate(node, shared_storage, context)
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
            Superstate::Door(node) => {
                __HouseMountDoor::run_initial_effect(node, shared_storage, context)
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
            Superstate::Door(node) => __HouseMountDoor::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(superstate)) => {
                __HouseMountDoor::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Door(first), Superstate::Door(second)) => {
                __HouseMountDoor::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut House) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Door(node) => {
                __HouseMountDoor::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Door(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountDoor::superstate_is_addressed(node, event)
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
            Superstate::Door(::sotu::SubmachineNode::Inner(node)) => {
                __HouseMountDoor::dispatch_superstate(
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
pub struct __HouseMountDoor;
impl ::sotu::private::Mount<House> for __HouseMountDoor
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
        State::Door(state)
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
        Superstate::Door(node)
    }
}
impl ::sotu::private::BlockingMount<House> for __HouseMountDoor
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
    machine.handle(Restore, &mut ());
}
