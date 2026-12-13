use sotu::prelude::*;
mod printer {
    use sotu::prelude::*;
    /// The context of the printer, borrowed from the parent's context.
    pub struct Sink<'ctx, 'data> {
        pub lines: &'ctx mut Vec<&'data str>,
    }
    pub struct Printer;
    #[automatically_derived]
    impl ::core::default::Default for Printer {
        #[inline]
        fn default() -> Printer {
            Printer {}
        }
    }
    impl Printer {
        fn before(
            &mut self,
            _node: StateOrSuperstate<'_, State, Superstate>,
            _event: &(),
            context: &mut Sink<'_, '_>,
        ) {
            context.lines.push("dispatch");
        }
        fn after(
            &mut self,
            _source: &State,
            _target: &State,
            context: &mut Sink<'_, '_>,
        ) {
            context.lines.push("transition");
        }
        fn idle() -> Outcome<Self> {
            Transition(State::printing().into(), ())
        }
        fn printing(context: &mut Sink<'_, '_>) -> Outcome<Self> {
            context.lines.push("page");
            Super
        }
        fn powered() -> Outcome<Self> {
            Handled
        }
        fn warm(context: &mut Sink<'_, '_>) {
            context.lines.push("warm");
        }
    }
    pub enum State {
        Idle {},
        Printing {},
    }
    impl State {
        pub fn idle() -> Self {
            Self::Idle {}
        }
        pub fn printing() -> Self {
            Self::Printing {}
        }
    }
    pub enum Superstate {
        Powered {},
    }
    impl ::sotu::Machine for Printer {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::idle())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Printer> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Printer> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Printer {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
        type Superstate<'sub> = Superstate where Self: 'sub;
        fn before_dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            node: ::sotu::StateOrSuperstate<'_, State, Superstate>,
            event: &(),
            context: &mut Sink<'ctx, 'data>,
        ) {
            ::sotu::blocking::DispatchHook::call_dispatch_hook(
                &(Self::before),
                self,
                node,
                event,
                context,
            )
        }
        fn after_transition<'ctx, 'data: 'ctx>(
            &mut self,
            source: &State,
            target: &State,
            context: &mut Sink<'ctx, 'data>,
        ) {
            ::sotu::blocking::TransitionHook::call_transition_hook(
                &(Self::after),
                self,
                source,
                target,
                context,
            )
        }
    }
    impl ::sotu::blocking::State<Printer> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Printer,
            _event: &(),
            context: &mut Sink<'ctx, 'data>,
        ) -> ::sotu::Outcome<Printer> {
            match self {
                State::Idle {} => Printer::idle(),
                State::Printing {} => Printer::printing(context),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Printer,
            context: &mut Sink<'ctx, 'data>,
        ) {
            match self {
                State::Idle {} => Printer::warm(context),
                State::Printing {} => {}
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Idle {} => ::core::option::Option::Some(Superstate::Powered {}),
                State::Printing {} => {
                    ::core::option::Option::Some(Superstate::Powered {})
                }
            }
        }
    }
    impl ::sotu::blocking::Superstate<Printer> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Printer,
            _event: &(),
            _context: &mut Sink<'ctx, 'data>,
        ) -> ::sotu::Outcome<Printer> {
            match self {
                Superstate::Powered {} => Printer::powered(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Powered {} => ::core::option::Option::None,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
            }
        }
    }
    impl ::sotu::private::Submachine for Printer {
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
    impl ::sotu::private::BlockingSubmachine for Printer {}
    impl ::sotu::private::ExitPointlessSubmachine for Printer {}
}
/// The context of the office, which the printer borrows for each callback.
pub struct Writer<'ctx, 'data> {
    lines: &'ctx mut Vec<&'data str>,
}
fn map_context<'a, 'ctx, 'data>(
    writer: &'a mut Writer<'ctx, 'data>,
) -> printer::Sink<'a, 'data> {
    printer::Sink {
        lines: &mut *writer.lines,
    }
}
pub struct Office {
    printer: printer::Printer,
}
#[automatically_derived]
impl ::core::default::Default for Office {
    #[inline]
    fn default() -> Office {
        Office {
            printer: ::core::default::Default::default(),
        }
    }
}
impl Office {
    fn printing() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Printing(<printer::Printer as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn printing(state: <printer::Printer as ::sotu::Machine>::State) -> Self {
        Self::Printing(state)
    }
}
pub enum Superstate<'sub> {
    Printing(
        ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, printer::Printer>,
        >,
    ),
}
impl Superstate<'_> {
    pub fn printing() -> ::sotu::StateTarget<Office> {
        use ::sotu::private::mount::MountOps as _;
        __OfficeMountPrinting::initial_target()
    }
    /// Return a target that enters the mounted machine through `entry_point`.
    ///
    /// The target names the mount node, so a transition to it exits and re-enters
    /// that node. After the entry action of the mount, the entry effect of the entry
    /// point runs through the effect handler of the mounted machine, which is then
    /// entered down to the target of its entry point handler instead of through its
    /// initial transition. A mounted machine without entry points has the
    /// uninhabited entry point type `Infallible`, so the function can not be called.
    pub fn printing_via(
        entry_point: <printer::Printer as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Office> {
        use ::sotu::private::mount::MountOps as _;
        __OfficeMountPrinting::entry_point_target(entry_point)
    }
}
impl ::sotu::Machine for Office {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = (__OfficeMountPrinting, ());
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::printing())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Office> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Office> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Office
where
    printer::Printer: ::sotu::private::BlockingSubmachine,
    printer::Printer: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Writer<'ctx, 'data>;
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut Writer<'ctx, 'data>,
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
        context: &mut Writer<'ctx, 'data>,
    ) {
        ::sotu::private::run_entry_effect::<Self>(self, entries, depth, context)
    }
}
impl ::sotu::blocking::State<Office> for State
where
    printer::Printer: ::sotu::private::BlockingSubmachine,
    printer::Printer: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Office,
        _event: &(),
        _context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::Outcome<Office> {
        match self {
            State::Printing(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Printing(state) => {
                __OfficeMountPrinting::enter_state(state, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Printing(state) => {
                __OfficeMountPrinting::exit_state(state, shared_storage, context)
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Printing(state) => __OfficeMountPrinting::state_superstate(state),
        }
    }
    fn same_state(&self, other: &Self) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (State::Printing(first), State::Printing(second)) => {
                __OfficeMountPrinting::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Printing(node) => {
                __OfficeMountPrinting::state_is_addressed(node, event)
            }
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        event: (),
        context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Office, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            State::Printing(node) => {
                __OfficeMountPrinting::dispatch_state(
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
            (State::Printing(source), State::Printing(target)) => {
                __OfficeMountPrinting::internal_transition_nesting(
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
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, target) {
            (State::Printing(source), State::Printing(target)) => {
                __OfficeMountPrinting::internal_transition_hook(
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
impl<'sub> ::sotu::blocking::Superstate<Office> for Superstate<'sub>
where
    printer::Printer: ::sotu::private::BlockingSubmachine,
    printer::Printer: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Office,
        _event: &(),
        _context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::Outcome<Office> {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Printing(::sotu::SubmachineNode::Mount) => Office::printing(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(node) => {
                __OfficeMountPrinting::enter_superstate(node, shared_storage, context)
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(node) => {
                __OfficeMountPrinting::exit_superstate(node, shared_storage, context)
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(node) => {
                __OfficeMountPrinting::run_initial_effect(node, shared_storage, context)
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Office as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Office,
    >>::Entries {
        use ::sotu::private::mount::MountOps as _;
        match self {
            Superstate::Printing(node) => __OfficeMountPrinting::initial_entries(node),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(superstate)) => {
                __OfficeMountPrinting::superstate_parent(superstate)
            }
        }
    }
    fn same_state(&self, other: &Superstate<'_>) -> bool {
        use ::sotu::private::mount::BlockingMountOps as _;
        match (self, other) {
            (Superstate::Printing(first), Superstate::Printing(second)) => {
                __OfficeMountPrinting::same_superstate(first, second)
            }
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Office) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(node) => {
                __OfficeMountPrinting::leave_silently(node, shared_storage)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Inner(node)) => {
                __OfficeMountPrinting::superstate_is_addressed(node, event)
            }
            _ => (true, event),
        }
    }
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        event: (),
        context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Office, ()> {
        use ::sotu::private::mount::BlockingMountOps as _;
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Inner(node)) => {
                __OfficeMountPrinting::dispatch_superstate(
                    node,
                    shared_storage,
                    event,
                    context,
                )
            }
            _ => {
                let outcome = ::sotu::blocking::Superstate::<
                    Office,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Office {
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
impl ::sotu::private::BlockingSubmachine for Office {}
impl ::sotu::private::ExitPointlessSubmachine for Office {}
#[doc(hidden)]
pub struct __OfficeMountPrinting;
impl ::sotu::private::Mount<Office> for __OfficeMountPrinting
where
    printer::Printer: ::sotu::private::BlockingSubmachine,
    printer::Printer: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = printer::Printer;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(
        shared_storage: &mut Office,
    ) -> ::core::option::Option<&mut printer::Printer> {
        ::sotu::private::MountField::<
            printer::Printer,
        >::get_mut(&mut shared_storage.printer)
    }
    fn release(shared_storage: &mut Office) {
        ::sotu::private::MountField::<
            printer::Printer,
        >::release(&mut shared_storage.printer);
    }
    fn wrap_state(
        state: <printer::Printer as ::sotu::Machine>::State,
    ) -> <Office as ::sotu::Machine>::State {
        State::Printing(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, printer::Printer>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Office>
    where
        Office: 'sub,
        printer::Printer: 'sub,
    {
        Superstate::Printing(node)
    }
}
impl ::sotu::private::BlockingMount<Office> for __OfficeMountPrinting
where
    printer::Printer: ::sotu::private::BlockingSubmachine,
    printer::Printer: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Office,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Office>,
    ) {
        ::sotu::private::DefaultInstance::<
            printer::Printer,
        >::fill_default(&mut shared_storage.printer);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Office>,
        operation: O,
    ) -> O::Output {
        {
            let mut child_context = (map_context)(context);
            operation.run(&mut child_context)
        }
    }
}
fn main() {
    let mut lines = Vec::new();
    let mut machine = Office::default().state_machine();
    for _ in 0..2 {
        let mut writer = Writer { lines: &mut lines };
        machine.step(&mut writer);
    }
}
