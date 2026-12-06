use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Push;
    pub struct Close;
    pub enum Event {
        Push(Push),
        Close(Close),
    }
    impl ::core::convert::From<Push> for Event {
        fn from(value: Push) -> Self {
            Self::Push(value)
        }
    }
    impl ::sotu::event::Variant<Push> for Event {
        fn from_variant(value: Push) -> Self {
            Self::Push(value)
        }
        fn into_variant(self) -> ::core::result::Result<Push, Self> {
            match self {
                Self::Push(value) => ::core::result::Result::Ok(value),
                other => ::core::result::Result::Err(other),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Push> {
            match self {
                Self::Push(value) => ::core::option::Option::Some(value),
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
        SotuParentEvent: ::sotu::event::Variant<Push>,
        SotuParentEvent: ::sotu::event::Variant<Close>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Push>>::as_variant_ref(parent)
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
                Push,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Push(value));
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
                Self::Push(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Push,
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
    pub enum Lock {
        Engaged,
    }
    pub struct Door {
        pub pushes: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                pushes: ::core::default::Default::default(),
            }
        }
    }
    impl Door {
        fn opened(&mut self, event: &Event) -> Outcome<Self> {
            match event {
                Event::Push(_) => {
                    self.pushes += 1;
                    Super
                }
                Event::Close(_) => Transition(Target::ExitPoint(Lock::Engaged), ()),
            }
        }
        fn frame() -> Outcome<Self> {
            Handled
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
        type ExitPoint = Lock;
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
            shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Opened {} => Door::opened(shared_storage, event),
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
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
        type EntryPoint = ::core::convert::Infallible;
        fn __enter(
            entry_point: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            match entry_point {}
        }
        fn __superstate_initial_entries<'sub>(
            superstate: &Self::Superstate<'sub>,
        ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
        where
            Self: 'sub,
        {
            <Self::Superstate<
                'sub,
            > as ::sotu::blocking::Superstate<Self>>::__initial_entries(superstate)
        }
    }
    impl ::sotu::private::BlockingSubmachine for Door {}
    impl ::sotu::private::AwaitableSubmachine for Door {
        fn state_superstate<'sub>(
            state: &'sub mut <Self as ::sotu::Machine>::State,
        ) -> ::core::option::Option<
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >
        where
            Self: 'sub,
        {
            <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                Door,
            >>::superstate(state)
        }
        fn state_same(
            first: &<Self as ::sotu::Machine>::State,
            second: &<Self as ::sotu::Machine>::State,
        ) -> bool {
            <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                Door,
            >>::same_state(first, second)
        }
        fn superstate_same<'first, 'second>(
            first: &<Self as ::sotu::private::Submachine>::Superstate<'first>,
            second: &<Self as ::sotu::private::Submachine>::Superstate<'second>,
        ) -> bool
        where
            Self: 'first + 'second,
        {
            <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                '_,
            > as ::sotu::blocking::Superstate<Door>>::same_state(first, second)
        }
        fn state_depth(state: &mut <Self as ::sotu::Machine>::State) -> usize {
            <<Door as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                Door,
            >>::depth(state)
        }
        fn state_is_addressed(
            state: &<Self as ::sotu::Machine>::State,
            event: <Self as ::sotu::private::Submachine>::Event,
        ) -> (bool, <Self as ::sotu::private::Submachine>::Event) {
            <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                Door,
            >>::__is_addressed(state, event)
        }
        fn superstate_is_addressed<'sub>(
            superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
            event: <Self as ::sotu::private::Submachine>::Event,
        ) -> (bool, <Self as ::sotu::private::Submachine>::Event)
        where
            Self: 'sub,
        {
            <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                '_,
            > as ::sotu::blocking::Superstate<Door>>::__is_addressed(superstate, event)
        }
        fn superstate_depth<'sub>(
            superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
        ) -> usize
        where
            Self: 'sub,
        {
            superstate.__depth()
        }
        fn superstate_parent<'sub>(
            superstate: <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        ) -> ::core::option::Option<
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >
        where
            Self: 'sub,
        {
            match superstate {
                Superstate::Frame {} => ::core::option::Option::None,
            }
        }
        fn dispatch_state<'ctx, 'data: 'ctx>(
            state: &mut <Self as ::sotu::Machine>::State,
            shared_storage: &mut Self,
            event: <Self as ::sotu::private::Submachine>::Event,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<
            Output = ::sotu::private::Dispatched<
                Self,
                <Self as ::sotu::private::Submachine>::Event,
            >,
        > {
            ::core::future::ready(
                <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    Door,
                >>::__dispatch(state, shared_storage, event, context),
            )
        }
        fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            shared_storage: &mut Self,
            event: <Self as ::sotu::private::Submachine>::Event,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<
            Output = ::sotu::private::Dispatched<
                Self,
                <Self as ::sotu::private::Submachine>::Event,
            >,
        >
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    Door,
                >>::__dispatch(superstate, shared_storage, event, context),
            )
        }
        fn enter_state<'ctx, 'data: 'ctx>(
            state: &mut <Self as ::sotu::Machine>::State,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    Door,
                >>::call_entry_action(state, shared_storage, context),
            )
        }
        fn exit_state<'ctx, 'data: 'ctx>(
            state: &mut <Self as ::sotu::Machine>::State,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    Door,
                >>::call_exit_action(state, shared_storage, context),
            )
        }
        fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()>
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    Door,
                >>::call_entry_action(superstate, shared_storage, context),
            )
        }
        fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()>
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    Door,
                >>::call_exit_action(superstate, shared_storage, context),
            )
        }
        fn run_initial_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            if let ::core::option::Option::Some(effect) = <Door as ::sotu::Machine>::initial_effect() {
                <Door as ::sotu::blocking::IntoStateMachine>::call_effect(
                    shared_storage,
                    &effect,
                    context,
                );
            }
            ::core::future::ready(())
        }
        fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()>
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    Door,
                >>::__run_initial_effect(superstate, shared_storage, context),
            )
        }
        fn call_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            effect: &<Self as ::sotu::Machine>::Effect,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::call_effect(
                    shared_storage,
                    effect,
                    context,
                ),
            )
        }
        fn run_entry_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                Self,
            >>::Entries,
            depth: usize,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
                    shared_storage,
                    entries,
                    depth,
                    context,
                ),
            )
        }
        fn run_next_due_exit<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                Self,
            >>::Exits,
            progress: ::sotu::private::ExitProgress,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                    shared_storage,
                    exits,
                    progress,
                    context,
                ),
            )
        }
        fn leave_superstate_silently<'sub>(
            superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            shared_storage: &mut Self,
        )
        where
            Self: 'sub,
        {
            <<Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                '_,
            > as ::sotu::blocking::Superstate<
                Door,
            >>::__leave_silently(superstate, shared_storage)
        }
        fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
            shared_storage: &mut Self,
            node: ::sotu::StateOrSuperstate<
                '_,
                <Self as ::sotu::Machine>::State,
                <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            >,
            event: &<Self as ::sotu::private::Submachine>::Event,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()>
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                    shared_storage,
                    node,
                    event,
                    context,
                ),
            )
        }
        fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
            shared_storage: &mut Self,
            node: ::sotu::StateOrSuperstate<
                '_,
                <Self as ::sotu::Machine>::State,
                <Self as ::sotu::private::Submachine>::Superstate<'sub>,
            >,
            event: &<Self as ::sotu::private::Submachine>::Event,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()>
        where
            Self: 'sub,
        {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                    shared_storage,
                    node,
                    event,
                    context,
                ),
            )
        }
        fn before_transition<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            source: &<Self as ::sotu::Machine>::State,
            target: &<Self as ::sotu::Machine>::State,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::before_transition(
                    shared_storage,
                    source,
                    target,
                    context,
                ),
            )
        }
        fn after_transition<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            source: &<Self as ::sotu::Machine>::State,
            target: &<Self as ::sotu::Machine>::State,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <Door as ::sotu::blocking::IntoStateMachine>::after_transition(
                    shared_storage,
                    source,
                    target,
                    context,
                ),
            )
        }
        fn internal_transition_nesting(
            source: &mut <Self as ::sotu::Machine>::State,
            target: &mut <Self as ::sotu::Machine>::State,
            exit_levels: usize,
        ) -> usize {
            <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                Door,
            >>::__internal_transition_nesting(source, target, exit_levels)
        }
        fn before_internal_transition<'ctx, 'data: 'ctx>(
            source: &mut <Self as ::sotu::Machine>::State,
            target: &mut <Self as ::sotu::Machine>::State,
            exit_levels: usize,
            nesting: usize,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    Door,
                >>::__before_internal_transition(
                    source,
                    target,
                    exit_levels,
                    nesting,
                    shared_storage,
                    context,
                ),
            )
        }
        fn after_internal_transition<'ctx, 'data: 'ctx>(
            source: &mut <Self as ::sotu::Machine>::State,
            target: &mut <Self as ::sotu::Machine>::State,
            exit_levels: usize,
            nesting: usize,
            shared_storage: &mut Self,
            context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
        ) -> impl ::core::future::Future<Output = ()> {
            ::core::future::ready(
                <<Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    Door,
                >>::__after_internal_transition(
                    source,
                    target,
                    exit_levels,
                    nesting,
                    shared_storage,
                    context,
                ),
            )
        }
    }
    impl Superstate {
        fn __depth(&self) -> usize {
            match self {
                Superstate::Frame { .. } => 1usize,
            }
        }
    }
}
pub struct Start;
pub enum Event {
    Start(Start),
    Push(door::Push),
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
impl ::core::convert::From<door::Push> for Event {
    fn from(value: door::Push) -> Self {
        Self::Push(value)
    }
}
impl ::sotu::event::Variant<door::Push> for Event {
    fn from_variant(value: door::Push) -> Self {
        Self::Push(value)
    }
    fn into_variant(self) -> ::core::result::Result<door::Push, Self> {
        match self {
            Self::Push(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&door::Push> {
        match self {
            Self::Push(value) => ::core::option::Option::Some(value),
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
    SotuParentEvent: ::sotu::event::Variant<door::Push>,
    SotuParentEvent: ::sotu::event::Variant<door::Close>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Start>>::as_variant_ref(parent)
            .is_some()
            || <SotuParentEvent as ::sotu::event::Variant<
                door::Push,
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
            Start,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Start(value));
            }
            ::core::result::Result::Err(parent) => parent,
        };
        let parent = match <SotuParentEvent as ::sotu::event::Variant<
            door::Push,
        >>::into_variant(parent) {
            ::core::result::Result::Ok(value) => {
                return ::core::result::Result::Ok(Self::Push(value));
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
            Self::Push(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Push,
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
pub struct Hall {
    pub door: Option<door::Door>,
    pub entries: u32,
}
#[automatically_derived]
impl ::core::default::Default for Hall {
    #[inline]
    fn default() -> Hall {
        Hall {
            door: ::core::default::Default::default(),
            entries: ::core::default::Default::default(),
        }
    }
}
impl Hall {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Start(_) => Transition(Superstate::loading().into(), ()),
            _ => Super,
        }
    }
    fn loading(submachine: &mut door::Door, event: &Event) -> Outcome<Self> {
        match event {
            Event::Push(_) if submachine.pushes > 3 => {
                Transition(State::idle().into(), ())
            }
            _ => Handled,
        }
    }
    async fn door_exited(&mut self, exit_point: door::Lock) -> Outcome<Self> {
        let door::Lock::Engaged = exit_point;
        self.entries += 1;
        Transition(State::idle().into(), ())
    }
    async fn enter_loading(&mut self) {
        self.entries += 1;
    }
    fn exit_loading(submachine: &mut door::Door) {
        submachine.pushes = 0;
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
    Loading(
        ::sotu::SubmachineNode<
            <door::Door as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
    ),
}
impl Superstate<'_> {
    pub fn loading() -> ::sotu::StateTarget<Hall> {
        ::sotu::private::composite_target::<
            Hall,
        >(
            State::Loading(
                ::sotu::StateTarget::into_leaf(
                    <door::Door as ::sotu::Machine>::initial(),
                ),
            ),
            1usize,
        )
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
        let (target, effect) = <door::Door as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<door::Door>(target);
        ::sotu::private::entry_target::<
            Hall,
        >(
            State::Loading(leaf),
            1usize,
            __HallEntries::Loading {
                effect: ::core::option::Option::Some(effect),
                vertex: ::core::option::Option::Some(
                    ::core::option::Option::unwrap_or(
                        vertex,
                        ::core::primitive::usize::MAX,
                    ),
                ),
                inner: inner,
            },
        )
    }
}
#[doc(hidden)]
pub struct __HallMounts;
#[doc(hidden)]
pub struct __HallExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __HallExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __HallExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __HallExits<Own, Inner> {
        __HallExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __HallExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __HallExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __HallExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__HallExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __HallExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __HallExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__HallExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __HallInnerExits<Loading> {
    Loading(Loading),
}
#[automatically_derived]
impl<Loading: ::core::marker::Copy> ::core::marker::Copy for __HallInnerExits<Loading> {}
#[automatically_derived]
impl<Loading: ::core::clone::Clone> ::core::clone::Clone for __HallInnerExits<Loading> {
    #[inline]
    fn clone(&self) -> __HallInnerExits<Loading> {
        match self {
            __HallInnerExits::Loading(__self_0) => {
                __HallInnerExits::Loading(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::cmp::Eq> ::core::cmp::Eq for __HallInnerExits<Loading> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Loading>;
    }
}
#[automatically_derived]
impl<Loading> ::core::marker::StructuralPartialEq for __HallInnerExits<Loading> {}
#[automatically_derived]
impl<Loading: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __HallInnerExits<Loading> {
    #[inline]
    fn eq(&self, other: &__HallInnerExits<Loading>) -> bool {
        match (self, other) {
            (
                __HallInnerExits::Loading(__self_0),
                __HallInnerExits::Loading(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::hash::Hash> ::core::hash::Hash for __HallInnerExits<Loading> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __HallInnerExits::Loading(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::fmt::Debug> ::core::fmt::Debug for __HallInnerExits<Loading> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HallInnerExits::Loading(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Loading",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __HallEntries<LoadingEffect, LoadingEntries> {
    __Empty,
    Loading {
        effect: ::core::option::Option<LoadingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: LoadingEntries,
    },
}
#[automatically_derived]
impl<
    LoadingEffect: ::core::marker::Copy,
    LoadingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __HallEntries<LoadingEffect, LoadingEntries> {}
#[automatically_derived]
impl<
    LoadingEffect: ::core::clone::Clone,
    LoadingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __HallEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn clone(&self) -> __HallEntries<LoadingEffect, LoadingEntries> {
        match self {
            __HallEntries::__Empty => __HallEntries::__Empty,
            __HallEntries::Loading {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __HallEntries::Loading {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<LoadingEffect: ::core::cmp::Eq, LoadingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __HallEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<LoadingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<LoadingEntries>;
    }
}
#[automatically_derived]
impl<LoadingEffect, LoadingEntries> ::core::marker::StructuralPartialEq
for __HallEntries<LoadingEffect, LoadingEntries> {}
#[automatically_derived]
impl<
    LoadingEffect: ::core::cmp::PartialEq,
    LoadingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __HallEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn eq(&self, other: &__HallEntries<LoadingEffect, LoadingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __HallEntries::Loading {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __HallEntries::Loading {
                        effect: __arg1_0,
                        vertex: __arg1_1,
                        inner: __arg1_2,
                    },
                ) => __self_0 == __arg1_0 && __self_1 == __arg1_1 && __self_2 == __arg1_2,
                _ => true,
            }
    }
}
#[automatically_derived]
impl<
    LoadingEffect: ::core::hash::Hash,
    LoadingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __HallEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __HallEntries::Loading {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::hash::Hash::hash(__self_0, state);
                ::core::hash::Hash::hash(__self_1, state);
                ::core::hash::Hash::hash(__self_2, state)
            }
            _ => {}
        }
    }
}
#[automatically_derived]
impl<
    LoadingEffect: ::core::fmt::Debug,
    LoadingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __HallEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HallEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __HallEntries::Loading {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Loading",
                    "effect",
                    __self_0,
                    "vertex",
                    __self_1,
                    "inner",
                    &__self_2,
                )
            }
        }
    }
}
impl ::sotu::private::Mounts<Hall> for __HallMounts {
    type Exits = __HallExits<
        <Hall as ::sotu::Machine>::Effect,
        __HallInnerExits<
            <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                door::Door,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Hall as ::sotu::Machine>::Effect) -> Self::Exits {
        __HallExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __HallExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Hall as ::sotu::Machine>::Effect> {
        exits.own.as_ref()
    }
    fn clear_own_effect(exits: &mut Self::Exits) {
        exits.own = ::core::option::Option::None;
    }
    fn has_due_exit(
        exits: &Self::Exits,
        progress: ::sotu::private::ExitProgress,
    ) -> bool {
        let inner_is_due = match &exits.inner {
            ::core::option::Option::Some(__HallInnerExits::Loading(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        door::Door,
                    >>::has_due_exit(
                        child_exits,
                        ::sotu::private::ExitProgress {
                            active_depth: progress.active_depth.saturating_sub(1usize),
                            boundary_depth: progress
                                .boundary_depth
                                .saturating_sub(1usize),
                            outermost: progress.outermost && exits.own.is_none(),
                        },
                    )
            }
            ::core::option::Option::None => false,
        };
        inner_is_due || (exits.own.is_some() && progress.own_effect_is_due())
    }
    type Entries = __HallEntries<
        <door::Door as ::sotu::Machine>::Effect,
        <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            door::Door,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __HallEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __HallEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __HallEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __HallEntries::Loading { inner: current, .. },
                    __HallEntries::Loading { inner: added_inner, .. },
                ) => {
                    <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        door::Door,
                    >>::merge_entries(current, added_inner)
                }
                _ => {}
            }
        }
    }
    fn entry_step(
        entries: &Self::Entries,
        depth: usize,
        vertex_depth: usize,
        leaf_depth: usize,
    ) -> ::sotu::private::EntryStep {
        match entries {
            __HallEntries::Loading {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __HallEntries::Loading {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    door::Door,
                >>::entry_step(
                    inner,
                    depth - 1usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                    leaf_depth - 1usize,
                )
            }
            _ => {
                <() as ::sotu::private::Mounts<
                    Hall,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Hall {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __HallMounts;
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
impl ::sotu::awaitable::IntoStateMachine for Hall
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    type Event = Event;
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
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match &mut exits.inner {
                ::core::option::Option::Some(__HallInnerExits::Loading(child_exits)) => {
                    let child_progress = ::sotu::private::ExitProgress {
                        active_depth: progress.active_depth.saturating_sub(1usize),
                        boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                        outermost: progress.outermost && exits.own.is_none(),
                    };
                    if progress.active_depth >= 1usize
                        && <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            door::Door,
                        >>::has_due_exit(child_exits, child_progress)
                    {
                        match ::sotu::private::MountField::<
                            door::Door,
                        >::get_mut(&mut self.door) {
                            ::core::option::Option::Some(submachine) => {
                                {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::run_next_due_exit(
                                            submachine,
                                            child_exits,
                                            child_progress,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                if !<<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                    door::Door,
                                >>::has_due_exit(
                                    child_exits,
                                    ::sotu::private::ExitProgress {
                                        active_depth: ::core::primitive::usize::MAX,
                                        boundary_depth: ::core::primitive::usize::MAX,
                                        outermost: true,
                                    },
                                ) {
                                    exits.inner = ::core::option::Option::None;
                                }
                            }
                            ::core::option::Option::None => {
                                exits.inner = ::core::option::Option::None;
                            }
                        }
                        return;
                    }
                }
                ::core::option::Option::None => {}
            }
            if progress.own_effect_is_due() {
                if let ::core::option::Option::Some(effect) = &exits.own {
                    ::sotu::awaitable::IntoStateMachine::call_effect(
                            self,
                            effect,
                            context,
                        )
                        .await;
                    exits.own = ::core::option::Option::None;
                }
            }
        }
    }
    #[doc(hidden)]
    fn __run_entry_effect<'ctx, 'data: 'ctx>(
        &mut self,
        entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Entries,
        depth: usize,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match entries {
                __HallEntries::Loading { effect: effect_slot, inner: inner, .. } => {
                    if depth == 1usize {
                        if let ::core::option::Option::Some(effect) = effect_slot {
                            match ::sotu::private::MountField::<
                                door::Door,
                            >::get_mut(&mut self.door) {
                                ::core::option::Option::Some(submachine) => {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::call_effect(
                                            submachine,
                                            effect,
                                            &mut child_context,
                                        )
                                        .await
                                }
                                ::core::option::Option::None => {}
                            };
                            *effect_slot = ::core::option::Option::None;
                        }
                    } else if depth > 1usize {
                        match ::sotu::private::MountField::<
                            door::Door,
                        >::get_mut(&mut self.door) {
                            ::core::option::Option::Some(submachine) => {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::private::AwaitableSubmachine>::run_entry_effect(
                                        submachine,
                                        inner,
                                        depth - 1usize,
                                        &mut child_context,
                                    )
                                    .await
                            }
                            ::core::option::Option::None => {}
                        };
                    }
                }
                __HallEntries::__Empty => {}
            }
        }
    }
}
impl ::sotu::awaitable::State<Hall> for State
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Hall,
        event: &Event,
        _context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                State::Idle {} => Hall::idle(event),
                State::Loading(_) => ::sotu::Outcome::Super,
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                State::Idle { .. } => {}
                State::Loading(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::enter_state(
                                    state,
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        };
                    }
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                State::Idle { .. } => {}
                State::Loading(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::exit_state(
                                    state,
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        };
                    }
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Idle {} => ::core::option::Option::None,
            State::Loading(state) => {
                ::core::option::Option::Some(
                    Superstate::Loading(
                        match <door::Door as ::sotu::private::AwaitableSubmachine>::state_superstate(
                            state,
                        ) {
                            ::core::option::Option::Some(superstate) => {
                                ::sotu::SubmachineNode::Inner(superstate)
                            }
                            ::core::option::Option::None => ::sotu::SubmachineNode::Mount,
                        },
                    ),
                )
            }
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        match (self, other) {
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Loading(first), State::Loading(second)) => {
                <door::Door as ::sotu::private::AwaitableSubmachine>::state_same(
                    first,
                    second,
                )
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            State::Loading(node) => {
                match Hall::__project_into_loading(
                    event,
                    |event| {
                        <door::Door as ::sotu::private::AwaitableSubmachine>::state_is_addressed(
                            node,
                            event,
                        )
                    },
                ) {
                    ::core::result::Result::Ok(addressed) => addressed,
                    ::core::result::Result::Err(event) => (false, event),
                }
            }
            _ => (true, event),
        }
    }
    #[allow(unreachable_code)]
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: Event,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::private::Dispatched<Hall, Event>> {
        async move {
            match self {
                State::Loading(node) => {
                    let mount_offset = <door::Door as ::sotu::private::AwaitableSubmachine>::state_depth(
                        node,
                    );
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Hall::__project_awaited_into_loading(
                            event,
                            async |event| {
                                {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::before_dispatch(
                                            submachine,
                                            ::sotu::StateOrSuperstate::State(&*node),
                                            &event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                let ::sotu::private::Dispatched { outcome, event } = {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::dispatch_state(
                                            node,
                                            submachine,
                                            event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::after_dispatch(
                                            submachine,
                                            ::sotu::StateOrSuperstate::State(&*node),
                                            &event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                (outcome, event)
                            },
                        )
                        .await;
                    match visited {
                        ::core::result::Result::Ok((outcome, event)) => {
                            ::sotu::private::Dispatched {
                                outcome: match outcome {
                                    ::sotu::private::NodeOutcome::Handled => {
                                        ::sotu::private::NodeOutcome::Handled
                                    }
                                    ::sotu::private::NodeOutcome::Super => {
                                        ::sotu::private::NodeOutcome::Super
                                    }
                                    ::sotu::private::NodeOutcome::Transition {
                                        target,
                                        kind,
                                        handler_offset,
                                        exits: child_exits,
                                    } => {
                                        ::sotu::private::NodeOutcome::Transition {
                                            target: ::sotu::private::lift_target::<
                                                door::Door,
                                                Hall,
                                            >(
                                                target,
                                                State::Loading,
                                                1usize,
                                                |child_entries| __HallEntries::Loading {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __HallExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __HallInnerExits::Loading(child_exits),
                                                ),
                                            },
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::ExitPoint(
                                        exit_point,
                                        child_exits,
                                    ) => {
                                        match Hall::door_exited(shared_storage, exit_point).await {
                                            ::sotu::Outcome::Super => {
                                                ::sotu::private::NodeOutcome::DeferToMount {
                                                    mount_offset,
                                                }
                                            }
                                            answer => {
                                                let mut answered = ::sotu::private::NodeOutcome::from(
                                                        answer,
                                                    )
                                                    .with_handler_offset(mount_offset);
                                                if let ::sotu::private::NodeOutcome::Transition {
                                                    exits: answered_exits,
                                                    ..
                                                }
                                                | ::sotu::private::NodeOutcome::ExitPoint(_, answered_exits)
                                                | ::sotu::private::NodeOutcome::Terminate {
                                                    exits: answered_exits,
                                                    ..
                                                } = &mut answered {
                                                    answered_exits.inner = ::core::option::Option::Some(
                                                        __HallInnerExits::Loading(child_exits),
                                                    );
                                                }
                                                answered
                                            }
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: child_exits,
                                        handler_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::Terminate {
                                            exits: __HallExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __HallInnerExits::Loading(child_exits),
                                                ),
                                            },
                                            handler_offset,
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::DeferToMount {
                                        mount_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::DeferToMount {
                                            mount_offset,
                                        }
                                    }
                                },
                                event: event,
                            }
                        }
                        ::core::result::Result::Err(event) => {
                            ::sotu::private::Dispatched {
                                outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                    mount_offset,
                                },
                                event: event,
                            }
                        }
                    }
                }
                _ => {
                    let outcome = ::sotu::awaitable::State::<
                        Hall,
                    >::call_handler(self, shared_storage, &event, context)
                        .await;
                    ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::from(outcome),
                        event: event,
                    }
                }
            }
        }
    }
    fn __internal_transition_nesting(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
    ) -> usize {
        match (self, target) {
            (State::Loading(source), State::Loading(target)) => {
                if exit_levels
                    <= <door::Door as ::sotu::private::AwaitableSubmachine>::state_depth(
                        source,
                    )
                {
                    1
                        + <door::Door as ::sotu::private::AwaitableSubmachine>::internal_transition_nesting(
                            source,
                            target,
                            exit_levels,
                        )
                } else {
                    0
                }
            }
            _ => 0,
        }
    }
    fn __before_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match (self, target) {
                (State::Loading(source), State::Loading(target)) => {
                    if exit_levels
                        > <door::Door as ::sotu::private::AwaitableSubmachine>::state_depth(
                            source,
                        )
                    {
                        return;
                    }
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) else {
                        return;
                    };
                    match nesting.checked_sub(1) {
                        ::core::option::Option::Some(0) => {
                            {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::private::AwaitableSubmachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                    .await
                            };
                        }
                        ::core::option::Option::Some(deeper) => {
                            {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::private::AwaitableSubmachine>::before_internal_transition(
                                        source,
                                        target,
                                        exit_levels,
                                        deeper,
                                        submachine,
                                        &mut child_context,
                                    )
                                    .await
                            };
                        }
                        ::core::option::Option::None => {}
                    }
                }
                _ => {}
            }
        }
    }
    fn __after_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match (self, target) {
                (State::Loading(source), State::Loading(target)) => {
                    if exit_levels
                        > <door::Door as ::sotu::private::AwaitableSubmachine>::state_depth(
                            source,
                        )
                    {
                        return;
                    }
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) else {
                        return;
                    };
                    match nesting.checked_sub(1) {
                        ::core::option::Option::Some(0) => {
                            {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::private::AwaitableSubmachine>::after_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                    .await
                            };
                        }
                        ::core::option::Option::Some(deeper) => {
                            {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::private::AwaitableSubmachine>::after_internal_transition(
                                        source,
                                        target,
                                        exit_levels,
                                        deeper,
                                        submachine,
                                        &mut child_context,
                                    )
                                    .await
                            };
                        }
                        ::core::option::Option::None => {}
                    }
                }
                _ => {}
            }
        }
    }
}
impl<'sub> ::sotu::awaitable::Superstate<Hall> for Superstate<'sub>
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: &Event,
        _context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::Outcome<Hall>> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Inner(_)) => {
                    ::sotu::Outcome::Super
                }
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    match ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        ::core::option::Option::Some(submachine) => {
                            Hall::loading(submachine, event)
                        }
                        ::core::option::Option::None => ::sotu::Outcome::Super,
                    }
                }
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::DefaultInstance::<
                        door::Door,
                    >::fill_default(&mut shared_storage.door);
                    Hall::enter_loading(shared_storage).await;
                }
                Superstate::Loading(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::enter_superstate(
                                    state,
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        };
                    }
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    match ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        ::core::option::Option::Some(submachine) => {
                            Hall::exit_loading(submachine)
                        }
                        ::core::option::Option::None => {}
                    };
                    ::sotu::private::MountField::<
                        door::Door,
                    >::release(&mut shared_storage.door);
                }
                Superstate::Loading(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::exit_superstate(
                                    state,
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        };
                    }
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::run_initial_effect(
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        }
                    }
                }
                Superstate::Loading(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::private::AwaitableSubmachine>::run_superstate_initial_effect(
                                    state,
                                    submachine,
                                    &mut child_context,
                                )
                                .await
                        };
                    }
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Hall as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Hall>>::Entries {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    door::Door,
                >(<door::Door as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    door::Door,
                    Hall,
                >(
                    child_entries,
                    |inner| __HallEntries::Loading {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <door::Door as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    door::Door,
                    Hall,
                >(
                    child_entries,
                    |inner| __HallEntries::Loading {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
        }
    }
    fn superstate(self) -> ::core::option::Option<Self> {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Loading(
                        match <door::Door as ::sotu::private::AwaitableSubmachine>::superstate_parent(
                            superstate,
                        ) {
                            ::core::option::Option::Some(parent) => {
                                ::sotu::SubmachineNode::Inner(parent)
                            }
                            ::core::option::Option::None => ::sotu::SubmachineNode::Mount,
                        },
                    ),
                )
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        match (self, other) {
            (
                Superstate::Loading(::sotu::SubmachineNode::Mount),
                Superstate::Loading(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Loading(::sotu::SubmachineNode::Inner(first)),
                Superstate::Loading(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <door::Door as ::sotu::private::AwaitableSubmachine>::superstate_same(
                    first,
                    second,
                )
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Hall) {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    door::Door,
                >::release(&mut shared_storage.door)
            }
            Superstate::Loading(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <door::Door as ::sotu::private::AwaitableSubmachine>::leave_superstate_silently(
                        state,
                        submachine,
                    );
                }
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                match Hall::__project_into_loading(
                    event,
                    |event| {
                        <door::Door as ::sotu::private::AwaitableSubmachine>::superstate_is_addressed(
                            node,
                            event,
                        )
                    },
                ) {
                    ::core::result::Result::Ok(addressed) => addressed,
                    ::core::result::Result::Err(event) => (false, event),
                }
            }
            _ => (true, event),
        }
    }
    #[allow(unreachable_code)]
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Hall,
        event: Event,
        context: &mut u32,
    ) -> impl ::core::future::Future<Output = ::sotu::private::Dispatched<Hall, Event>> {
        async move {
            match self {
                Superstate::Loading(::sotu::SubmachineNode::Inner(node)) => {
                    let mount_offset = <door::Door as ::sotu::private::AwaitableSubmachine>::superstate_depth(
                        node,
                    );
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        door::Door,
                    >::get_mut(&mut shared_storage.door) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Hall::__project_awaited_into_loading(
                            event,
                            async |event| {
                                {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::before_dispatch(
                                            submachine,
                                            ::sotu::StateOrSuperstate::Superstate(&*node),
                                            &event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                let ::sotu::private::Dispatched { outcome, event } = {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::dispatch_superstate(
                                            node,
                                            submachine,
                                            event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                {
                                    let mut child_context = (sotu::event::unit_context)(
                                        context,
                                    );
                                    <door::Door as ::sotu::private::AwaitableSubmachine>::after_dispatch(
                                            submachine,
                                            ::sotu::StateOrSuperstate::Superstate(&*node),
                                            &event,
                                            &mut child_context,
                                        )
                                        .await
                                };
                                (outcome, event)
                            },
                        )
                        .await;
                    match visited {
                        ::core::result::Result::Ok((outcome, event)) => {
                            ::sotu::private::Dispatched {
                                outcome: match outcome {
                                    ::sotu::private::NodeOutcome::Handled => {
                                        ::sotu::private::NodeOutcome::Handled
                                    }
                                    ::sotu::private::NodeOutcome::Super => {
                                        ::sotu::private::NodeOutcome::Super
                                    }
                                    ::sotu::private::NodeOutcome::Transition {
                                        target,
                                        kind,
                                        handler_offset,
                                        exits: child_exits,
                                    } => {
                                        ::sotu::private::NodeOutcome::Transition {
                                            target: ::sotu::private::lift_target::<
                                                door::Door,
                                                Hall,
                                            >(
                                                target,
                                                State::Loading,
                                                1usize,
                                                |child_entries| __HallEntries::Loading {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __HallExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __HallInnerExits::Loading(child_exits),
                                                ),
                                            },
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::ExitPoint(
                                        exit_point,
                                        child_exits,
                                    ) => {
                                        match Hall::door_exited(shared_storage, exit_point).await {
                                            ::sotu::Outcome::Super => {
                                                ::sotu::private::NodeOutcome::DeferToMount {
                                                    mount_offset,
                                                }
                                            }
                                            answer => {
                                                let mut answered = ::sotu::private::NodeOutcome::from(
                                                        answer,
                                                    )
                                                    .with_handler_offset(mount_offset);
                                                if let ::sotu::private::NodeOutcome::Transition {
                                                    exits: answered_exits,
                                                    ..
                                                }
                                                | ::sotu::private::NodeOutcome::ExitPoint(_, answered_exits)
                                                | ::sotu::private::NodeOutcome::Terminate {
                                                    exits: answered_exits,
                                                    ..
                                                } = &mut answered {
                                                    answered_exits.inner = ::core::option::Option::Some(
                                                        __HallInnerExits::Loading(child_exits),
                                                    );
                                                }
                                                answered
                                            }
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: child_exits,
                                        handler_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::Terminate {
                                            exits: __HallExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __HallInnerExits::Loading(child_exits),
                                                ),
                                            },
                                            handler_offset,
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::DeferToMount {
                                        mount_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::DeferToMount {
                                            mount_offset,
                                        }
                                    }
                                },
                                event: event,
                            }
                        }
                        ::core::result::Result::Err(event) => {
                            ::sotu::private::Dispatched {
                                outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                    mount_offset,
                                },
                                event: event,
                            }
                        }
                    }
                }
                _ => {
                    let outcome = ::sotu::awaitable::Superstate::<
                        Hall,
                    >::call_handler(self, shared_storage, &event, context)
                        .await;
                    ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::from(outcome),
                        event: event,
                    }
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Hall {
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = u32;
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    type EntryPoint = ::core::convert::Infallible;
    fn __enter(
        entry_point: Self::EntryPoint,
    ) -> (::sotu::StateTarget<Self>, Self::Effect) {
        match entry_point {}
    }
    fn __superstate_initial_entries<'sub>(
        superstate: &Self::Superstate<'sub>,
    ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <Self::Superstate<
            'sub,
        > as ::sotu::awaitable::Superstate<Self>>::__initial_entries(superstate)
    }
}
impl ::sotu::private::ExitPointlessSubmachine for Hall {}
impl ::sotu::private::AwaitableSubmachine for Hall
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn state_superstate<'sub>(
        state: &'sub mut <Self as ::sotu::Machine>::State,
    ) -> ::core::option::Option<<Self as ::sotu::private::Submachine>::Superstate<'sub>>
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::superstate(state)
    }
    fn state_same(
        first: &<Self as ::sotu::Machine>::State,
        second: &<Self as ::sotu::Machine>::State,
    ) -> bool {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::same_state(first, second)
    }
    fn superstate_same<'first, 'second>(
        first: &<Self as ::sotu::private::Submachine>::Superstate<'first>,
        second: &<Self as ::sotu::private::Submachine>::Superstate<'second>,
    ) -> bool
    where
        Self: 'first + 'second,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Hall>>::same_state(first, second)
    }
    fn state_depth(state: &mut <Self as ::sotu::Machine>::State) -> usize {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::StateExt<
            Hall,
        >>::depth(state)
    }
    fn state_is_addressed(
        state: &<Self as ::sotu::Machine>::State,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event) {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::__is_addressed(state, event)
    }
    fn superstate_is_addressed<'sub>(
        superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
        event: <Self as ::sotu::private::Submachine>::Event,
    ) -> (bool, <Self as ::sotu::private::Submachine>::Event)
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Hall>>::__is_addressed(superstate, event)
    }
    fn superstate_depth<'sub>(
        superstate: &<Self as ::sotu::private::Submachine>::Superstate<'sub>,
    ) -> usize
    where
        Self: 'sub,
    {
        superstate.__depth()
    }
    fn superstate_parent<'sub>(
        superstate: <Self as ::sotu::private::Submachine>::Superstate<'sub>,
    ) -> ::core::option::Option<<Self as ::sotu::private::Submachine>::Superstate<'sub>>
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<Hall>>::superstate(superstate)
    }
    fn dispatch_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        event: <Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<
        Output = ::sotu::private::Dispatched<
            Self,
            <Self as ::sotu::private::Submachine>::Event,
        >,
    > {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::__dispatch(state, shared_storage, event, context)
    }
    fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        event: <Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<
        Output = ::sotu::private::Dispatched<
            Self,
            <Self as ::sotu::private::Submachine>::Event,
        >,
    >
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Hall,
        >>::__dispatch(superstate, shared_storage, event, context)
    }
    fn enter_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::call_entry_action(state, shared_storage, context)
    }
    fn exit_state<'ctx, 'data: 'ctx>(
        state: &mut <Self as ::sotu::Machine>::State,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::call_exit_action(state, shared_storage, context)
    }
    fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Hall,
        >>::call_entry_action(superstate, shared_storage, context)
    }
    fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Hall,
        >>::call_exit_action(superstate, shared_storage, context)
    }
    fn run_initial_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        async move {
            if let ::core::option::Option::Some(effect) = <Hall as ::sotu::Machine>::initial_effect() {
                <Hall as ::sotu::awaitable::IntoStateMachine>::call_effect(
                        shared_storage,
                        &effect,
                        context,
                    )
                    .await;
            }
        }
    }
    fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Hall,
        >>::__run_initial_effect(superstate, shared_storage, context)
    }
    fn call_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        effect: &<Self as ::sotu::Machine>::Effect,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Hall as ::sotu::awaitable::IntoStateMachine>::call_effect(
            shared_storage,
            effect,
            context,
        )
    }
    fn run_entry_effect<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        entries: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Entries,
        depth: usize,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Hall as ::sotu::awaitable::IntoStateMachine>::__run_entry_effect(
            shared_storage,
            entries,
            depth,
            context,
        )
    }
    fn run_next_due_exit<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Hall as ::sotu::awaitable::IntoStateMachine>::__run_next_due_exit(
            shared_storage,
            exits,
            progress,
            context,
        )
    }
    fn leave_superstate_silently<'sub>(
        superstate: &mut <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        shared_storage: &mut Self,
    )
    where
        Self: 'sub,
    {
        <<Hall as ::sotu::awaitable::IntoStateMachine>::Superstate<
            '_,
        > as ::sotu::awaitable::Superstate<
            Hall,
        >>::__leave_silently(superstate, shared_storage)
    }
    fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut Self,
        node: ::sotu::StateOrSuperstate<
            '_,
            <Self as ::sotu::Machine>::State,
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
        event: &<Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <Hall as ::sotu::awaitable::IntoStateMachine>::before_dispatch(
            shared_storage,
            node,
            event,
            context,
        )
    }
    fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
        shared_storage: &mut Self,
        node: ::sotu::StateOrSuperstate<
            '_,
            <Self as ::sotu::Machine>::State,
            <Self as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
        event: &<Self as ::sotu::private::Submachine>::Event,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()>
    where
        Self: 'sub,
    {
        <Hall as ::sotu::awaitable::IntoStateMachine>::after_dispatch(
            shared_storage,
            node,
            event,
            context,
        )
    }
    fn before_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        source: &<Self as ::sotu::Machine>::State,
        target: &<Self as ::sotu::Machine>::State,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Hall as ::sotu::awaitable::IntoStateMachine>::before_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }
    fn after_transition<'ctx, 'data: 'ctx>(
        shared_storage: &mut Self,
        source: &<Self as ::sotu::Machine>::State,
        target: &<Self as ::sotu::Machine>::State,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <Hall as ::sotu::awaitable::IntoStateMachine>::after_transition(
            shared_storage,
            source,
            target,
            context,
        )
    }
    fn internal_transition_nesting(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
    ) -> usize {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::__internal_transition_nesting(source, target, exit_levels)
    }
    fn before_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::__before_internal_transition(
            source,
            target,
            exit_levels,
            nesting,
            shared_storage,
            context,
        )
    }
    fn after_internal_transition<'ctx, 'data: 'ctx>(
        source: &mut <Self as ::sotu::Machine>::State,
        target: &mut <Self as ::sotu::Machine>::State,
        exit_levels: usize,
        nesting: usize,
        shared_storage: &mut Self,
        context: &mut <Self as ::sotu::private::Submachine>::Context<'ctx, 'data>,
    ) -> impl ::core::future::Future<Output = ()> {
        <<Hall as ::sotu::Machine>::State as ::sotu::awaitable::State<
            Hall,
        >>::__after_internal_transition(
            source,
            target,
            exit_levels,
            nesting,
            shared_storage,
            context,
        )
    }
}
impl<'sub> Superstate<'sub>
where
    door::Door: ::sotu::private::AwaitableSubmachine,
{
    fn __depth(&self) -> usize {
        match self {
            Superstate::Loading(::sotu::SubmachineNode::Mount) => 1usize,
            Superstate::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                1usize
                    + <door::Door as ::sotu::private::AwaitableSubmachine>::superstate_depth(
                        superstate,
                    )
            }
        }
    }
}
impl Hall {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_loading<Visited>(
        event: Event,
        visit: impl ::core::ops::FnOnce(
            <door::Door as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <door::Door as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, Event), Event> {
        if !<<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            Event,
        >>::accepts(&event) {
            return ::core::result::Result::Err(event);
        }
        match <<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            Event,
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        Event,
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
    #[doc(hidden)]
    #[allow(unreachable_code)]
    async fn __project_awaited_into_loading<Visited>(
        event: Event,
        visit: impl ::core::ops::AsyncFnOnce(
            <door::Door as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <door::Door as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, Event), Event> {
        if !<<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            Event,
        >>::accepts(&event) {
            return ::core::result::Result::Err(event);
        }
        match <<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            Event,
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event).await;
                ::core::result::Result::Ok((
                    visited,
                    <<door::Door as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        Event,
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
fn main() {
    let _machine = Hall::default().state_machine();
}
