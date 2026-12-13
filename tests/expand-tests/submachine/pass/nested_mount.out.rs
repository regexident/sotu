use sotu::prelude::*;
mod inner {
    use sotu::prelude::*;
    pub struct Inner;
    #[automatically_derived]
    impl ::core::default::Default for Inner {
        #[inline]
        fn default() -> Inner {
            Inner {}
        }
    }
    impl Inner {
        fn leaf() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Leaf {},
    }
    impl State {
        pub fn leaf() -> Self {
            Self::Leaf {}
        }
    }
    impl ::sotu::Machine for Inner {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::leaf())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Inner> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Inner> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Inner {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Inner> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Inner,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Inner> {
            match self {
                State::Leaf {} => Inner::leaf(),
            }
        }
    }
    impl ::sotu::private::Submachine for Inner {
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
    impl ::sotu::private::BlockingSubmachine for Inner {}
    impl ::sotu::private::ExitPointlessSubmachine for Inner {}
}
mod outer {
    use sotu::prelude::*;
    use super::inner;
    pub struct Outer {
        inner: Option<inner::Inner>,
    }
    #[automatically_derived]
    impl ::core::default::Default for Outer {
        #[inline]
        fn default() -> Outer {
            Outer {
                inner: ::core::default::Default::default(),
            }
        }
    }
    impl Outer {
        fn nested() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Nested(<inner::Inner as ::sotu::Machine>::State),
    }
    impl State {
        /// Return the state that enters the mounted machine at the arbitrary leaf
        /// `state`, bypassing its initial transition and its entry points.
        ///
        /// This extends UML and weakens the encapsulation of the mounted machine,
        /// whose parent names one of its leaves. It exists so that history kept by
        /// the parent can restore the configuration of the mounted machine.
        pub fn nested(state: <inner::Inner as ::sotu::Machine>::State) -> Self {
            Self::Nested(state)
        }
    }
    pub enum Superstate<'sub> {
        Nested(
            ::sotu::SubmachineNode<
                ::sotu::private::SubmachineSuperstate<'sub, inner::Inner>,
            >,
        ),
    }
    impl Superstate<'_> {
        pub fn nested() -> ::sotu::StateTarget<Outer> {
            use ::sotu::private::mount::MountOps as _;
            __OuterMountNested::initial_target()
        }
        /// Return a target that enters the mounted machine through `entry_point`.
        ///
        /// The target names the mount node, so a transition to it exits and re-enters
        /// that node. After the entry action of the mount, the entry effect of the entry
        /// point runs through the effect handler of the mounted machine, which is then
        /// entered down to the target of its entry point handler instead of through its
        /// initial transition. A mounted machine without entry points has the
        /// uninhabited entry point type `Infallible`, so the function can not be called.
        pub fn nested_via(
            entry_point: <inner::Inner as ::sotu::private::Submachine>::EntryPoint,
        ) -> ::sotu::StateTarget<Outer> {
            use ::sotu::private::mount::MountOps as _;
            __OuterMountNested::entry_point_target(entry_point)
        }
    }
    impl ::sotu::Machine for Outer {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = (__OuterMountNested, ());
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(Superstate::nested())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Outer> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Outer> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Outer
    where
        inner::Inner: ::sotu::private::BlockingSubmachine,
        inner::Inner: ::sotu::private::ExitPointlessSubmachine,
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
    impl ::sotu::blocking::State<Outer> for State
    where
        inner::Inner: ::sotu::private::BlockingSubmachine,
        inner::Inner: ::sotu::private::ExitPointlessSubmachine,
    {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Outer,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Outer> {
            match self {
                State::Nested(_) => ::sotu::Outcome::Super,
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Nested(state) => {
                    __OuterMountNested::enter_state(state, shared_storage, context)
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Nested(state) => {
                    __OuterMountNested::exit_state(state, shared_storage, context)
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Nested(state) => __OuterMountNested::state_superstate(state),
            }
        }
        fn same_state(&self, other: &Self) -> bool {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, other) {
                (State::Nested(first), State::Nested(second)) => {
                    __OuterMountNested::same_state(first, second)
                }
            }
        }
        fn __is_addressed(&self, event: ()) -> (bool, ()) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Nested(node) => {
                    __OuterMountNested::state_is_addressed(node, event)
                }
            }
        }
        fn __dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            event: (),
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Outer, ()> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                State::Nested(node) => {
                    __OuterMountNested::dispatch_state(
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
                (State::Nested(source), State::Nested(target)) => {
                    __OuterMountNested::internal_transition_nesting(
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
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, target) {
                (State::Nested(source), State::Nested(target)) => {
                    __OuterMountNested::internal_transition_hook(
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
    impl<'sub> ::sotu::blocking::Superstate<Outer> for Superstate<'sub>
    where
        inner::Inner: ::sotu::private::BlockingSubmachine,
        inner::Inner: ::sotu::private::ExitPointlessSubmachine,
    {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Outer,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Outer> {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Inner(_)) => {
                    ::sotu::Outcome::Super
                }
                Superstate::Nested(::sotu::SubmachineNode::Mount) => Outer::nested(),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(node) => {
                    __OuterMountNested::enter_superstate(node, shared_storage, context)
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(node) => {
                    __OuterMountNested::exit_superstate(node, shared_storage, context)
                }
            }
        }
        fn __run_initial_effect<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(node) => {
                    __OuterMountNested::run_initial_effect(node, shared_storage, context)
                }
            }
        }
        fn __initial_entries(
            &self,
        ) -> <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Outer,
        >>::Entries {
            use ::sotu::private::mount::MountOps as _;
            match self {
                Superstate::Nested(node) => __OuterMountNested::initial_entries(node),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    ::core::option::Option::None
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(superstate)) => {
                    __OuterMountNested::superstate_parent(superstate)
                }
            }
        }
        fn same_state(&self, other: &Superstate<'_>) -> bool {
            use ::sotu::private::mount::BlockingMountOps as _;
            match (self, other) {
                (Superstate::Nested(first), Superstate::Nested(second)) => {
                    __OuterMountNested::same_superstate(first, second)
                }
            }
        }
        fn __leave_silently(&mut self, shared_storage: &mut Outer) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(node) => {
                    __OuterMountNested::leave_silently(node, shared_storage)
                }
            }
        }
        fn __is_addressed(&self, event: ()) -> (bool, ()) {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Inner(node)) => {
                    __OuterMountNested::superstate_is_addressed(node, event)
                }
                _ => (true, event),
            }
        }
        fn __dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            event: (),
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Outer, ()> {
            use ::sotu::private::mount::BlockingMountOps as _;
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Inner(node)) => {
                    __OuterMountNested::dispatch_superstate(
                        node,
                        shared_storage,
                        event,
                        context,
                    )
                }
                _ => {
                    let outcome = ::sotu::blocking::Superstate::<
                        Outer,
                    >::call_handler(self, shared_storage, &event, context);
                    ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::from(outcome),
                        event: event,
                    }
                }
            }
        }
    }
    impl ::sotu::private::Submachine for Outer {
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
    impl ::sotu::private::BlockingSubmachine for Outer {}
    impl ::sotu::private::ExitPointlessSubmachine for Outer {}
    #[doc(hidden)]
    pub struct __OuterMountNested;
    impl ::sotu::private::Mount<Outer> for __OuterMountNested
    where
        inner::Inner: ::sotu::private::BlockingSubmachine,
        inner::Inner: ::sotu::private::ExitPointlessSubmachine,
    {
        type Child = inner::Inner;
        const DEPTH: usize = 1usize;
        type Position = ::sotu::private::First;
        fn instance(
            shared_storage: &mut Outer,
        ) -> ::core::option::Option<&mut inner::Inner> {
            ::sotu::private::MountField::<
                inner::Inner,
            >::get_mut(&mut shared_storage.inner)
        }
        fn release(shared_storage: &mut Outer) {
            ::sotu::private::MountField::<
                inner::Inner,
            >::release(&mut shared_storage.inner);
        }
        fn wrap_state(
            state: <inner::Inner as ::sotu::Machine>::State,
        ) -> <Outer as ::sotu::Machine>::State {
            State::Nested(state)
        }
        fn wrap_superstate<'sub>(
            node: ::sotu::SubmachineNode<
                ::sotu::private::SubmachineSuperstate<'sub, inner::Inner>,
            >,
        ) -> ::sotu::private::SubmachineSuperstate<'sub, Outer>
        where
            Outer: 'sub,
            inner::Inner: 'sub,
        {
            Superstate::Nested(node)
        }
    }
    impl ::sotu::private::BlockingMount<Outer> for __OuterMountNested
    where
        inner::Inner: ::sotu::private::BlockingSubmachine,
        inner::Inner: ::sotu::private::ExitPointlessSubmachine,
    {
        type ExitPoints = ::sotu::private::ExitPointless;
        fn install<'ctx, 'data: 'ctx>(
            shared_storage: &mut Outer,
            _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Outer>,
        ) {
            ::sotu::private::DefaultInstance::<
                inner::Inner,
            >::fill_default(&mut shared_storage.inner);
        }
        fn with_context<
            'ctx,
            'data: 'ctx,
            O: ::sotu::private::ContextOperation<Self::Child>,
        >(
            context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Outer>,
            operation: O,
        ) -> O::Output {
            operation.run(context)
        }
    }
}
pub struct Nest {
    outer: Option<outer::Outer>,
}
#[automatically_derived]
impl ::core::default::Default for Nest {
    #[inline]
    fn default() -> Nest {
        Nest {
            outer: ::core::default::Default::default(),
        }
    }
}
impl Nest {
    fn holding() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Holding(<outer::Outer as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn holding(state: <outer::Outer as ::sotu::Machine>::State) -> Self {
        Self::Holding(state)
    }
}
pub enum Superstate<'sub> {
    Holding(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, outer::Outer>>,
    ),
}
impl Superstate<'_> {
    pub fn holding() -> ::sotu::StateTarget<Nest> {
        use ::sotu::private::mount::MountOps as _;
        __NestMountHolding::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn holding_via(
        entry_point: <outer::Outer as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Nest> {
        use ::sotu::private::mount::MountOps as _;
        __NestMountHolding::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Nest {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__NestMountHolding, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::holding())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Nest> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Nest> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Nest
where
    outer::Outer: ::sotu::private::BlockingSubmachine,
    outer::Outer: ::sotu::private::ExitPointlessSubmachine,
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
impl ::sotu::blocking::State<Nest> for State
where
    outer::Outer: ::sotu::private::BlockingSubmachine,
    outer::Outer: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Nest,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Nest> {
        match self {
            State::Holding(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Holding(state) => {
                __NestMountHolding::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Holding(state) => {
                __NestMountHolding::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Holding(state) => __NestMountHolding::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Holding(first), State::Holding(second)) => {
                __NestMountHolding::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Holding(node) => __NestMountHolding::state_is_addressed(node, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Nest, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Holding(node) => {
                __NestMountHolding::dispatch_state(node, shared_storage, event, context)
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
            (State::Holding(source), State::Holding(target)) => {
                __NestMountHolding::internal_transition_nesting(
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
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Holding(source), State::Holding(target)) => {
                __NestMountHolding::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<Nest> for Superstate<'sub>
where
    outer::Outer: ::sotu::private::BlockingSubmachine,
    outer::Outer: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Nest,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Nest> {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Holding(::sotu::SubmachineNode::Mount) => Nest::holding(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(node) => {
                __NestMountHolding::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(node) => {
                __NestMountHolding::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(node) => {
                __NestMountHolding::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Nest>>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Holding(node) => __NestMountHolding::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(superstate)) => {
                __NestMountHolding::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Holding(first), Superstate::Holding(second)) => {
                __NestMountHolding::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Nest) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(node) => {
                __NestMountHolding::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Inner(node)) => {
                __NestMountHolding::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Nest, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Inner(node)) => {
                __NestMountHolding::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Nest,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Nest {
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
impl ::sotu::private::BlockingSubmachine for Nest {}
impl ::sotu::private::ExitPointlessSubmachine for Nest {}
#[doc(hidden)]
pub struct __NestMountHolding;
impl ::sotu::private::Mount<Nest> for __NestMountHolding
where
    outer::Outer: ::sotu::private::BlockingSubmachine,
    outer::Outer: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = outer::Outer;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Nest) -> ::core::option::Option<&mut outer::Outer> {
        ::sotu::private::MountField::<outer::Outer>::get_mut(&mut shared_storage.outer)
    }
    fn release(shared_storage: &mut Nest) {
        ::sotu::private::MountField::<outer::Outer>::release(&mut shared_storage.outer);
    }
    fn wrap_state(
        state: <outer::Outer as ::sotu::Machine>::State,
    ) -> <Nest as ::sotu::Machine>::State {
        State::Holding(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, outer::Outer>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Nest>
    where
        Nest: 'sub,
        outer::Outer: 'sub,
    {
        Superstate::Holding(node)
    }
}
impl ::sotu::private::BlockingMount<Nest> for __NestMountHolding
where
    outer::Outer: ::sotu::private::BlockingSubmachine,
    outer::Outer: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Nest,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Nest>,
    ) {
        ::sotu::private::DefaultInstance::<
            outer::Outer,
        >::fill_default(&mut shared_storage.outer);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Nest>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Nest::default().state_machine();
    machine.step(&mut ());
}
