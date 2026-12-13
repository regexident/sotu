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
        ::sotu::private::composite_target::<
            Office,
        >(
            State::Printing(
                ::sotu::StateTarget::into_leaf(
                    <printer::Printer as ::sotu::Machine>::initial(),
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
    pub fn printing_via(
        entry_point: <printer::Printer as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Office> {
        let (target, effect) = <printer::Printer as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<
            printer::Printer,
        >(target);
        ::sotu::private::entry_target::<
            Office,
        >(
            State::Printing(leaf),
            1usize,
            __OfficeEntries::Printing {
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
pub struct __OfficeMounts;
#[doc(hidden)]
pub struct __OfficeExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __OfficeExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __OfficeExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __OfficeExits<Own, Inner> {
        __OfficeExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __OfficeExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __OfficeExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __OfficeExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__OfficeExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __OfficeExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __OfficeExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__OfficeExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __OfficeInnerExits<Printing> {
    Printing(Printing),
}
#[automatically_derived]
impl<Printing: ::core::marker::Copy> ::core::marker::Copy
for __OfficeInnerExits<Printing> {}
#[automatically_derived]
impl<Printing: ::core::clone::Clone> ::core::clone::Clone
for __OfficeInnerExits<Printing> {
    #[inline]
    fn clone(&self) -> __OfficeInnerExits<Printing> {
        match self {
            __OfficeInnerExits::Printing(__self_0) => {
                __OfficeInnerExits::Printing(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Printing: ::core::cmp::Eq> ::core::cmp::Eq for __OfficeInnerExits<Printing> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Printing>;
    }
}
#[automatically_derived]
impl<Printing> ::core::marker::StructuralPartialEq for __OfficeInnerExits<Printing> {}
#[automatically_derived]
impl<Printing: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __OfficeInnerExits<Printing> {
    #[inline]
    fn eq(&self, other: &__OfficeInnerExits<Printing>) -> bool {
        match (self, other) {
            (
                __OfficeInnerExits::Printing(__self_0),
                __OfficeInnerExits::Printing(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Printing: ::core::hash::Hash> ::core::hash::Hash for __OfficeInnerExits<Printing> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __OfficeInnerExits::Printing(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Printing: ::core::fmt::Debug> ::core::fmt::Debug for __OfficeInnerExits<Printing> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __OfficeInnerExits::Printing(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Printing",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __OfficeEntries<PrintingEffect, PrintingEntries> {
    __Empty,
    Printing {
        effect: ::core::option::Option<PrintingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: PrintingEntries,
    },
}
#[automatically_derived]
impl<
    PrintingEffect: ::core::marker::Copy,
    PrintingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __OfficeEntries<PrintingEffect, PrintingEntries> {}
#[automatically_derived]
impl<
    PrintingEffect: ::core::clone::Clone,
    PrintingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __OfficeEntries<PrintingEffect, PrintingEntries> {
    #[inline]
    fn clone(&self) -> __OfficeEntries<PrintingEffect, PrintingEntries> {
        match self {
            __OfficeEntries::__Empty => __OfficeEntries::__Empty,
            __OfficeEntries::Printing {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __OfficeEntries::Printing {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<PrintingEffect: ::core::cmp::Eq, PrintingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __OfficeEntries<PrintingEffect, PrintingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<PrintingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<PrintingEntries>;
    }
}
#[automatically_derived]
impl<PrintingEffect, PrintingEntries> ::core::marker::StructuralPartialEq
for __OfficeEntries<PrintingEffect, PrintingEntries> {}
#[automatically_derived]
impl<
    PrintingEffect: ::core::cmp::PartialEq,
    PrintingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __OfficeEntries<PrintingEffect, PrintingEntries> {
    #[inline]
    fn eq(&self, other: &__OfficeEntries<PrintingEffect, PrintingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __OfficeEntries::Printing {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __OfficeEntries::Printing {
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
    PrintingEffect: ::core::hash::Hash,
    PrintingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __OfficeEntries<PrintingEffect, PrintingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __OfficeEntries::Printing {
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
    PrintingEffect: ::core::fmt::Debug,
    PrintingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __OfficeEntries<PrintingEffect, PrintingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __OfficeEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __OfficeEntries::Printing {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Printing",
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
impl ::sotu::private::Mounts<Office> for __OfficeMounts {
    type Exits = __OfficeExits<
        <Office as ::sotu::Machine>::Effect,
        __OfficeInnerExits<
            <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                printer::Printer,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Office as ::sotu::Machine>::Effect) -> Self::Exits {
        __OfficeExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __OfficeExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Office as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__OfficeInnerExits::Printing(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        printer::Printer,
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
    fn is_spent(exits: &Self::Exits) -> bool {
        exits.own.is_none()
            && match &exits.inner {
                ::core::option::Option::Some(
                    __OfficeInnerExits::Printing(child_exits),
                ) => {
                    <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        printer::Printer,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __OfficeEntries<
        <printer::Printer as ::sotu::Machine>::Effect,
        <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            printer::Printer,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __OfficeEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __OfficeEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __OfficeEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __OfficeEntries::Printing { inner: current, .. },
                    __OfficeEntries::Printing { inner: added_inner, .. },
                ) => {
                    <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        printer::Printer,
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
            __OfficeEntries::Printing {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __OfficeEntries::Printing {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    printer::Printer,
                >>::entry_step(
                    inner,
                    depth - 1usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                    leaf_depth - 1usize,
                )
            }
            _ => {
                <() as ::sotu::private::Mounts<
                    Office,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Office {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __OfficeMounts;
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
        match &mut exits.inner {
            ::core::option::Option::Some(__OfficeInnerExits::Printing(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(1usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 1usize
                    && <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        printer::Printer,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        printer::Printer,
                    >::get_mut(&mut self.printer) {
                        ::core::option::Option::Some(submachine) => {
                            {
                                let mut child_context = (map_context)(context);
                                <printer::Printer as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                    submachine,
                                    child_exits,
                                    child_progress,
                                    &mut child_context,
                                )
                            };
                            if <<printer::Printer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                printer::Printer,
                            >>::is_spent(child_exits) {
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
                ::sotu::blocking::IntoStateMachine::call_effect(self, effect, context);
                exits.own = ::core::option::Option::None;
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
        context: &mut Writer<'ctx, 'data>,
    ) {
        match entries {
            __OfficeEntries::Printing { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            printer::Printer,
                        >::get_mut(&mut self.printer) {
                            ::core::option::Option::Some(submachine) => {
                                let mut child_context = (map_context)(context);
                                <printer::Printer as ::sotu::blocking::IntoStateMachine>::call_effect(
                                    submachine,
                                    effect,
                                    &mut child_context,
                                )
                            }
                            ::core::option::Option::None => {}
                        };
                        *effect_slot = ::core::option::Option::None;
                    }
                } else if depth > 1usize {
                    match ::sotu::private::MountField::<
                        printer::Printer,
                    >::get_mut(&mut self.printer) {
                        ::core::option::Option::Some(submachine) => {
                            let mut child_context = (map_context)(context);
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
                                submachine,
                                inner,
                                depth - 1usize,
                                &mut child_context,
                            )
                        }
                        ::core::option::Option::None => {}
                    };
                }
            }
            __OfficeEntries::__Empty => {}
        }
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
        match self {
            State::Printing(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            printer::Printer,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        match self {
            State::Printing(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            printer::Printer,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Printing(state) => {
                ::core::option::Option::Some(
                    Superstate::Printing(
                        match <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            printer::Printer,
                        >>::superstate(state) {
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
            (State::Printing(first), State::Printing(second)) => {
                <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                    printer::Printer,
                >>::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Printing(node) => {
                match Office::__project_into_printing(
                    event,
                    |event| {
                        <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            printer::Printer,
                        >>::__is_addressed(node, event)
                    },
                ) {
                    ::core::result::Result::Ok(addressed) => addressed,
                    ::core::result::Result::Err(event) => (false, event),
                }
            }
        }
    }
    #[allow(unreachable_code)]
    fn __dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        event: (),
        context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Office, ()> {
        match self {
            State::Printing(node) => {
                let mount_offset = <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    printer::Printer,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Office::__project_into_printing(
                    event,
                    |event| {
                        {
                            let mut child_context = (map_context)(context);
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (map_context)(context);
                            <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                                printer::Printer,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (map_context)(context);
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        (outcome, event)
                    },
                );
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
                                            printer::Printer,
                                            Office,
                                        >(
                                            target,
                                            State::Printing,
                                            1usize,
                                            |child_entries| __OfficeEntries::Printing {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __OfficeExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __OfficeInnerExits::Printing(child_exits),
                                            ),
                                        },
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                    match exit_point {}
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: child_exits,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: __OfficeExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __OfficeInnerExits::Printing(child_exits),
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
        }
    }
    fn __internal_transition_nesting(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
    ) -> usize {
        match (self, target) {
            (State::Printing(source), State::Printing(target)) => {
                if exit_levels
                    <= <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        printer::Printer,
                    >>::depth(source)
                {
                    1
                        + <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            printer::Printer,
                        >>::__internal_transition_nesting(source, target, exit_levels)
                } else {
                    0
                }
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
        match (self, target) {
            (State::Printing(source), State::Printing(target)) => {
                if exit_levels
                    > <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        printer::Printer,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        {
                            let mut child_context = (map_context)(context);
                            match phase {
                                ::sotu::private::TransitionPhase::Before => {
                                    <printer::Printer as ::sotu::blocking::IntoStateMachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                }
                                ::sotu::private::TransitionPhase::After => {
                                    <printer::Printer as ::sotu::blocking::IntoStateMachine>::after_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                }
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        {
                            let mut child_context = (map_context)(context);
                            <<printer::Printer as ::sotu::Machine>::State as ::sotu::blocking::State<
                                printer::Printer,
                            >>::__internal_transition_hook(
                                source,
                                target,
                                exit_levels,
                                deeper,
                                phase,
                                submachine,
                                &mut child_context,
                            )
                        };
                    }
                    ::core::option::Option::None => {}
                }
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
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    printer::Printer,
                >::fill_default(&mut shared_storage.printer)
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            printer::Printer,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    printer::Printer,
                >::release(&mut shared_storage.printer)
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            printer::Printer,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Office,
        context: &mut Writer<'ctx, 'data>,
    ) {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        if let ::core::option::Option::Some(effect) = <printer::Printer as ::sotu::Machine>::initial_effect() {
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::call_effect(
                                submachine,
                                &effect,
                                &mut child_context,
                            );
                        }
                    }
                }
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    {
                        let mut child_context = (map_context)(context);
                        <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            printer::Printer,
                        >>::__run_initial_effect(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Office as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Office,
    >>::Entries {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    printer::Printer,
                >(<printer::Printer as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    printer::Printer,
                    Office,
                >(
                    child_entries,
                    |inner| __OfficeEntries::Printing {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <printer::Printer as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    printer::Printer,
                    Office,
                >(
                    child_entries,
                    |inner| __OfficeEntries::Printing {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Printing(
                        match <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            printer::Printer,
                        >>::superstate(superstate) {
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
                Superstate::Printing(::sotu::SubmachineNode::Mount),
                Superstate::Printing(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Printing(::sotu::SubmachineNode::Inner(first)),
                Superstate::Printing(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    printer::Printer,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Office) {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    printer::Printer,
                >::release(&mut shared_storage.printer)
            }
            Superstate::Printing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) {
                    <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        printer::Printer,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Inner(node)) => {
                match Office::__project_into_printing(
                    event,
                    |event| {
                        <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            printer::Printer,
                        >>::__is_addressed(node, event)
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
        shared_storage: &mut Office,
        event: (),
        context: &mut Writer<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Office, ()> {
        match self {
            Superstate::Printing(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<printer::Printer>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    printer::Printer,
                >::get_mut(&mut shared_storage.printer) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Office::__project_into_printing(
                    event,
                    |event| {
                        {
                            let mut child_context = (map_context)(context);
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (map_context)(context);
                            <<printer::Printer as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                printer::Printer,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (map_context)(context);
                            <printer::Printer as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        (outcome, event)
                    },
                );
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
                                            printer::Printer,
                                            Office,
                                        >(
                                            target,
                                            State::Printing,
                                            1usize,
                                            |child_entries| __OfficeEntries::Printing {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __OfficeExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __OfficeInnerExits::Printing(child_exits),
                                            ),
                                        },
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                    match exit_point {}
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: child_exits,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: __OfficeExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __OfficeInnerExits::Printing(child_exits),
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
impl Office {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_printing<Visited>(
        event: (),
        visit: impl ::core::ops::FnOnce(
            <printer::Printer as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <printer::Printer as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, ()), ()> {
        match <<printer::Printer as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<printer::Printer as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        (),
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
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
