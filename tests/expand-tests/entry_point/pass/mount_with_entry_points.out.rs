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
            ::sotu::private::composite_target::<
                Door,
            >(
                State::Latch(
                    ::sotu::StateTarget::into_leaf(
                        <latch::Latch as ::sotu::Machine>::initial(),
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
        pub fn latch_via(
            entry_point: <latch::Latch as ::sotu::private::Submachine>::EntryPoint,
        ) -> ::sotu::StateTarget<Door> {
            let (target, effect) = <latch::Latch as ::sotu::private::Submachine>::__enter(
                entry_point,
            );
            let (leaf, vertex, inner) = ::sotu::private::target_parts::<
                latch::Latch,
            >(target);
            ::sotu::private::entry_target::<
                Door,
            >(
                State::Latch(leaf),
                1usize,
                __DoorEntries::Latch {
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
    pub struct __DoorMounts;
    #[doc(hidden)]
    pub struct __DoorExits<Own, Inner> {
        pub own: ::core::option::Option<Own>,
        pub inner: ::core::option::Option<Inner>,
    }
    #[automatically_derived]
    impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
    for __DoorExits<Own, Inner> {}
    #[automatically_derived]
    impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
    for __DoorExits<Own, Inner> {
        #[inline]
        fn clone(&self) -> __DoorExits<Own, Inner> {
            __DoorExits {
                own: ::core::clone::Clone::clone(&self.own),
                inner: ::core::clone::Clone::clone(&self.inner),
            }
        }
    }
    #[automatically_derived]
    impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
    for __DoorExits<Own, Inner> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
        }
    }
    #[automatically_derived]
    impl<Own, Inner> ::core::marker::StructuralPartialEq for __DoorExits<Own, Inner> {}
    #[automatically_derived]
    impl<
        Own: ::core::cmp::PartialEq,
        Inner: ::core::cmp::PartialEq,
    > ::core::cmp::PartialEq for __DoorExits<Own, Inner> {
        #[inline]
        fn eq(&self, other: &__DoorExits<Own, Inner>) -> bool {
            self.own == other.own && self.inner == other.inner
        }
    }
    #[automatically_derived]
    impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
    for __DoorExits<Own, Inner> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            ::core::hash::Hash::hash(&self.own, state);
            ::core::hash::Hash::hash(&self.inner, state)
        }
    }
    #[automatically_derived]
    impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
    for __DoorExits<Own, Inner> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "__DoorExits",
                "own",
                &self.own,
                "inner",
                &&self.inner,
            )
        }
    }
    #[doc(hidden)]
    pub enum __DoorInnerExits<Latch> {
        Latch(Latch),
    }
    #[automatically_derived]
    impl<Latch: ::core::marker::Copy> ::core::marker::Copy for __DoorInnerExits<Latch> {}
    #[automatically_derived]
    impl<Latch: ::core::clone::Clone> ::core::clone::Clone for __DoorInnerExits<Latch> {
        #[inline]
        fn clone(&self) -> __DoorInnerExits<Latch> {
            match self {
                __DoorInnerExits::Latch(__self_0) => {
                    __DoorInnerExits::Latch(::core::clone::Clone::clone(__self_0))
                }
            }
        }
    }
    #[automatically_derived]
    impl<Latch: ::core::cmp::Eq> ::core::cmp::Eq for __DoorInnerExits<Latch> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<Latch>;
        }
    }
    #[automatically_derived]
    impl<Latch> ::core::marker::StructuralPartialEq for __DoorInnerExits<Latch> {}
    #[automatically_derived]
    impl<Latch: ::core::cmp::PartialEq> ::core::cmp::PartialEq
    for __DoorInnerExits<Latch> {
        #[inline]
        fn eq(&self, other: &__DoorInnerExits<Latch>) -> bool {
            match (self, other) {
                (
                    __DoorInnerExits::Latch(__self_0),
                    __DoorInnerExits::Latch(__arg1_0),
                ) => __self_0 == __arg1_0,
            }
        }
    }
    #[automatically_derived]
    impl<Latch: ::core::hash::Hash> ::core::hash::Hash for __DoorInnerExits<Latch> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            match self {
                __DoorInnerExits::Latch(__self_0) => {
                    ::core::hash::Hash::hash(__self_0, state)
                }
            }
        }
    }
    #[automatically_derived]
    impl<Latch: ::core::fmt::Debug> ::core::fmt::Debug for __DoorInnerExits<Latch> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                __DoorInnerExits::Latch(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Latch",
                        &__self_0,
                    )
                }
            }
        }
    }
    #[doc(hidden)]
    pub enum __DoorEntries<LatchEffect, LatchEntries> {
        __Empty,
        Latch {
            effect: ::core::option::Option<LatchEffect>,
            vertex: ::core::option::Option<::core::primitive::usize>,
            inner: LatchEntries,
        },
    }
    #[automatically_derived]
    impl<
        LatchEffect: ::core::marker::Copy,
        LatchEntries: ::core::marker::Copy,
    > ::core::marker::Copy for __DoorEntries<LatchEffect, LatchEntries> {}
    #[automatically_derived]
    impl<
        LatchEffect: ::core::clone::Clone,
        LatchEntries: ::core::clone::Clone,
    > ::core::clone::Clone for __DoorEntries<LatchEffect, LatchEntries> {
        #[inline]
        fn clone(&self) -> __DoorEntries<LatchEffect, LatchEntries> {
            match self {
                __DoorEntries::__Empty => __DoorEntries::__Empty,
                __DoorEntries::Latch {
                    effect: __self_0,
                    vertex: __self_1,
                    inner: __self_2,
                } => {
                    __DoorEntries::Latch {
                        effect: ::core::clone::Clone::clone(__self_0),
                        vertex: ::core::clone::Clone::clone(__self_1),
                        inner: ::core::clone::Clone::clone(__self_2),
                    }
                }
            }
        }
    }
    #[automatically_derived]
    impl<LatchEffect: ::core::cmp::Eq, LatchEntries: ::core::cmp::Eq> ::core::cmp::Eq
    for __DoorEntries<LatchEffect, LatchEntries> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<LatchEffect>>;
            let _: ::core::cmp::AssertParamIsEq<
                ::core::option::Option<::core::primitive::usize>,
            >;
            let _: ::core::cmp::AssertParamIsEq<LatchEntries>;
        }
    }
    #[automatically_derived]
    impl<LatchEffect, LatchEntries> ::core::marker::StructuralPartialEq
    for __DoorEntries<LatchEffect, LatchEntries> {}
    #[automatically_derived]
    impl<
        LatchEffect: ::core::cmp::PartialEq,
        LatchEntries: ::core::cmp::PartialEq,
    > ::core::cmp::PartialEq for __DoorEntries<LatchEffect, LatchEntries> {
        #[inline]
        fn eq(&self, other: &__DoorEntries<LatchEffect, LatchEntries>) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr
                && match (self, other) {
                    (
                        __DoorEntries::Latch {
                            effect: __self_0,
                            vertex: __self_1,
                            inner: __self_2,
                        },
                        __DoorEntries::Latch {
                            effect: __arg1_0,
                            vertex: __arg1_1,
                            inner: __arg1_2,
                        },
                    ) => {
                        __self_0 == __arg1_0 && __self_1 == __arg1_1
                            && __self_2 == __arg1_2
                    }
                    _ => true,
                }
        }
    }
    #[automatically_derived]
    impl<
        LatchEffect: ::core::hash::Hash,
        LatchEntries: ::core::hash::Hash,
    > ::core::hash::Hash for __DoorEntries<LatchEffect, LatchEntries> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            ::core::hash::Hash::hash(&__self_discr, state);
            match self {
                __DoorEntries::Latch {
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
        LatchEffect: ::core::fmt::Debug,
        LatchEntries: ::core::fmt::Debug,
    > ::core::fmt::Debug for __DoorEntries<LatchEffect, LatchEntries> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                __DoorEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
                __DoorEntries::Latch {
                    effect: __self_0,
                    vertex: __self_1,
                    inner: __self_2,
                } => {
                    ::core::fmt::Formatter::debug_struct_field3_finish(
                        f,
                        "Latch",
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
    impl ::sotu::private::Mounts<Door> for __DoorMounts {
        type Exits = __DoorExits<
            <Door as ::sotu::Machine>::Effect,
            __DoorInnerExits<
                <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    latch::Latch,
                >>::Exits,
            >,
        >;
        fn exits(effect: <Door as ::sotu::Machine>::Effect) -> Self::Exits {
            __DoorExits {
                own: ::core::option::Option::Some(effect),
                inner: ::core::option::Option::None,
            }
        }
        fn empty_exits() -> Self::Exits {
            __DoorExits {
                own: ::core::option::Option::None,
                inner: ::core::option::Option::None,
            }
        }
        fn own_effect(
            exits: &Self::Exits,
        ) -> ::core::option::Option<&<Door as ::sotu::Machine>::Effect> {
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
                ::core::option::Option::Some(__DoorInnerExits::Latch(child_exits)) => {
                    progress.active_depth >= 1usize
                        && <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            latch::Latch,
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
                        __DoorInnerExits::Latch(child_exits),
                    ) => {
                        <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            latch::Latch,
                        >>::is_spent(child_exits)
                    }
                    ::core::option::Option::None => true,
                }
        }
        type Entries = __DoorEntries<
            <latch::Latch as ::sotu::Machine>::Effect,
            <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                latch::Latch,
            >>::Entries,
        >;
        fn no_entries() -> Self::Entries {
            __DoorEntries::__Empty
        }
        fn has_no_entries(entries: &Self::Entries) -> bool {
            #[allow(non_exhaustive_omitted_patterns)]
            match entries {
                __DoorEntries::__Empty => true,
                _ => false,
            }
        }
        fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
            if #[allow(non_exhaustive_omitted_patterns)]
            match entries {
                __DoorEntries::__Empty => true,
                _ => false,
            } {
                *entries = added;
            } else {
                match (entries, added) {
                    (
                        __DoorEntries::Latch { inner: current, .. },
                        __DoorEntries::Latch { inner: added_inner, .. },
                    ) => {
                        <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            latch::Latch,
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
                __DoorEntries::Latch {
                    effect: ::core::option::Option::Some(_),
                    ..
                } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
                __DoorEntries::Latch {
                    vertex: child_vertex,
                    inner: inner,
                    ..
                } if depth > 1usize => {
                    <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        latch::Latch,
                    >>::entry_step(
                        inner,
                        depth - 1usize,
                        child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                        leaf_depth - 1usize,
                    )
                }
                _ => {
                    <() as ::sotu::private::Mounts<
                        Door,
                    >>::entry_step(&(), depth, vertex_depth, leaf_depth)
                }
            }
        }
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = __DoorMounts;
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
            match &mut exits.inner {
                ::core::option::Option::Some(__DoorInnerExits::Latch(child_exits)) => {
                    let child_progress = ::sotu::private::ExitProgress {
                        active_depth: progress.active_depth.saturating_sub(1usize),
                        boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                        outermost: progress.outermost && exits.own.is_none(),
                    };
                    if progress.active_depth >= 1usize
                        && <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            latch::Latch,
                        >>::has_due_exit(child_exits, child_progress)
                    {
                        match ::sotu::private::MountField::<
                            latch::Latch,
                        >::get_mut(&mut self.latch) {
                            ::core::option::Option::Some(submachine) => {
                                <latch::Latch as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                    submachine,
                                    child_exits,
                                    child_progress,
                                    context,
                                );
                                if <<latch::Latch as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                    latch::Latch,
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
                    ::sotu::blocking::IntoStateMachine::call_effect(
                        self,
                        effect,
                        context,
                    );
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
            context: &mut (),
        ) {
            match entries {
                __DoorEntries::Latch { effect: effect_slot, inner: inner, .. } => {
                    if depth == 1usize {
                        if let ::core::option::Option::Some(effect) = effect_slot {
                            match ::sotu::private::MountField::<
                                latch::Latch,
                            >::get_mut(&mut self.latch) {
                                ::core::option::Option::Some(submachine) => {
                                    <latch::Latch as ::sotu::blocking::IntoStateMachine>::call_effect(
                                        submachine,
                                        effect,
                                        context,
                                    )
                                }
                                ::core::option::Option::None => {}
                            };
                            *effect_slot = ::core::option::Option::None;
                        }
                    } else if depth > 1usize {
                        match ::sotu::private::MountField::<
                            latch::Latch,
                        >::get_mut(&mut self.latch) {
                            ::core::option::Option::Some(submachine) => {
                                <latch::Latch as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
                                    submachine,
                                    inner,
                                    depth - 1usize,
                                    context,
                                )
                            }
                            ::core::option::Option::None => {}
                        };
                    }
                }
                __DoorEntries::__Empty => {}
            }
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
            match self {
                State::Latch(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                            latch::Latch,
                        >>::call_entry_action(state, submachine, context);
                    }
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            match self {
                State::Latch(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                            latch::Latch,
                        >>::call_exit_action(state, submachine, context);
                    }
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            match self {
                State::Latch(state) => {
                    ::core::option::Option::Some(
                        Superstate::Latch(
                            match <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                                latch::Latch,
                            >>::superstate(state) {
                                ::core::option::Option::Some(superstate) => {
                                    ::sotu::SubmachineNode::Inner(superstate)
                                }
                                ::core::option::Option::None => {
                                    ::sotu::SubmachineNode::Mount
                                }
                            },
                        ),
                    )
                }
            }
        }
        fn same_state(&self, other: &Self) -> bool {
            match (self, other) {
                (State::Latch(first), State::Latch(second)) => {
                    <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                        latch::Latch,
                    >>::same_state(first, second)
                }
            }
        }
        fn __is_addressed(&self, event: Event) -> (bool, Event) {
            match self {
                State::Latch(node) => {
                    match Door::__project_into_latch(
                        event,
                        |event| {
                            <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                                latch::Latch,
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
            shared_storage: &mut Door,
            event: Event,
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Door, Event> {
            match self {
                State::Latch(node) => {
                    let mount_offset = <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        latch::Latch,
                    >>::depth(node);
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Door::__project_into_latch(
                        event,
                        |event| {
                            <latch::Latch as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                context,
                            );
                            let ::sotu::private::Dispatched { outcome, event } = <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                                latch::Latch,
                            >>::__dispatch(node, submachine, event, context);
                            <latch::Latch as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                context,
                            );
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
                                                latch::Latch,
                                                Door,
                                            >(
                                                target,
                                                State::Latch,
                                                1usize,
                                                |child_entries| __DoorEntries::Latch {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __DoorExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __DoorInnerExits::Latch(child_exits),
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
                                            exits: __DoorExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __DoorInnerExits::Latch(child_exits),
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
                (State::Latch(source), State::Latch(target)) => {
                    if exit_levels
                        <= <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                            latch::Latch,
                        >>::depth(source)
                    {
                        1
                            + <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                                latch::Latch,
                            >>::__internal_transition_nesting(
                                source,
                                target,
                                exit_levels,
                            )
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
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            match (self, target) {
                (State::Latch(source), State::Latch(target)) => {
                    if exit_levels
                        > <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                            latch::Latch,
                        >>::depth(source)
                    {
                        return;
                    }
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) else {
                        return;
                    };
                    match nesting.checked_sub(1) {
                        ::core::option::Option::Some(0) => {
                            match phase {
                                ::sotu::private::TransitionPhase::Before => {
                                    <latch::Latch as ::sotu::blocking::IntoStateMachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        context,
                                    )
                                }
                                ::sotu::private::TransitionPhase::After => {
                                    <latch::Latch as ::sotu::blocking::IntoStateMachine>::after_transition(
                                        submachine,
                                        source,
                                        target,
                                        context,
                                    )
                                }
                            };
                        }
                        ::core::option::Option::Some(deeper) => {
                            <<latch::Latch as ::sotu::Machine>::State as ::sotu::blocking::State<
                                latch::Latch,
                            >>::__internal_transition_hook(
                                source,
                                target,
                                exit_levels,
                                deeper,
                                phase,
                                submachine,
                                context,
                            );
                        }
                        ::core::option::Option::None => {}
                    }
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
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::DefaultInstance::<
                        latch::Latch,
                    >::fill_default(&mut shared_storage.latch)
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            latch::Latch,
                        >>::call_entry_action(state, submachine, context);
                    }
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::MountField::<
                        latch::Latch,
                    >::release(&mut shared_storage.latch)
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            latch::Latch,
                        >>::call_exit_action(state, submachine, context);
                    }
                }
            }
        }
        fn __run_initial_effect<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Door,
            context: &mut (),
        ) {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        if let ::core::option::Option::Some(effect) = <latch::Latch as ::sotu::Machine>::initial_effect() {
                            <latch::Latch as ::sotu::blocking::IntoStateMachine>::call_effect(
                                submachine,
                                &effect,
                                context,
                            );
                        }
                    }
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            latch::Latch,
                        >>::__run_initial_effect(state, submachine, context);
                    }
                }
            }
        }
        fn __initial_entries(
            &self,
        ) -> <<Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Door,
        >>::Entries {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    let (_, _, child_entries) = ::sotu::private::target_parts::<
                        latch::Latch,
                    >(<latch::Latch as ::sotu::Machine>::initial());
                    ::sotu::private::lift_entries::<
                        latch::Latch,
                        Door,
                    >(
                        child_entries,
                        |inner| __DoorEntries::Latch {
                            effect: ::core::option::Option::None,
                            vertex: ::core::option::Option::None,
                            inner: inner,
                        },
                    )
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(state)) => {
                    let child_entries = <latch::Latch as ::sotu::private::Submachine>::__superstate_initial_entries(
                        state,
                    );
                    ::sotu::private::lift_entries::<
                        latch::Latch,
                        Door,
                    >(
                        child_entries,
                        |inner| __DoorEntries::Latch {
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
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    ::core::option::Option::None
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(superstate)) => {
                    ::core::option::Option::Some(
                        Superstate::Latch(
                            match <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                latch::Latch,
                            >>::superstate(superstate) {
                                ::core::option::Option::Some(parent) => {
                                    ::sotu::SubmachineNode::Inner(parent)
                                }
                                ::core::option::Option::None => {
                                    ::sotu::SubmachineNode::Mount
                                }
                            },
                        ),
                    )
                }
            }
        }
        fn same_state(&self, other: &Superstate<'_>) -> bool {
            match (self, other) {
                (
                    Superstate::Latch(::sotu::SubmachineNode::Mount),
                    Superstate::Latch(::sotu::SubmachineNode::Mount),
                ) => true,
                (
                    Superstate::Latch(::sotu::SubmachineNode::Inner(first)),
                    Superstate::Latch(::sotu::SubmachineNode::Inner(second)),
                ) => {
                    <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        latch::Latch,
                    >>::same_state(first, second)
                }
                _ => false,
            }
        }
        fn __leave_silently(&mut self, shared_storage: &mut Door) {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::MountField::<
                        latch::Latch,
                    >::release(&mut shared_storage.latch)
                }
                Superstate::Latch(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) {
                        <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            latch::Latch,
                        >>::__leave_silently(state, submachine);
                    }
                }
            }
        }
        fn __is_addressed(&self, event: Event) -> (bool, Event) {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Inner(node)) => {
                    match Door::__project_into_latch(
                        event,
                        |event| {
                            <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                latch::Latch,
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
            shared_storage: &mut Door,
            event: Event,
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Door, Event> {
            match self {
                Superstate::Latch(::sotu::SubmachineNode::Inner(node)) => {
                    let mount_offset = <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::SuperstateExt<latch::Latch>>::depth(node);
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        latch::Latch,
                    >::get_mut(&mut shared_storage.latch) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Door::__project_into_latch(
                        event,
                        |event| {
                            <latch::Latch as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                context,
                            );
                            let ::sotu::private::Dispatched { outcome, event } = <<latch::Latch as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                latch::Latch,
                            >>::__dispatch(node, submachine, event, context);
                            <latch::Latch as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                context,
                            );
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
                                                latch::Latch,
                                                Door,
                                            >(
                                                target,
                                                State::Latch,
                                                1usize,
                                                |child_entries| __DoorEntries::Latch {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __DoorExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __DoorInnerExits::Latch(child_exits),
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
                                            exits: __DoorExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __DoorInnerExits::Latch(child_exits),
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
    impl Door {
        #[doc(hidden)]
        #[allow(unreachable_code)]
        fn __project_into_latch<Visited>(
            event: Event,
            visit: impl ::core::ops::FnOnce(
                <latch::Latch as ::sotu::private::Submachine>::Event,
            ) -> (Visited, <latch::Latch as ::sotu::private::Submachine>::Event),
        ) -> ::core::result::Result<(Visited, Event), Event> {
            match <<latch::Latch as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                Event,
            >>::project(event) {
                ::core::result::Result::Ok(child_event) => {
                    let (visited, child_event) = visit(child_event);
                    ::core::result::Result::Ok((
                        visited,
                        <<latch::Latch as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                            Event,
                        >>::embed(child_event),
                    ))
                }
                ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
            }
        }
    }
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
        ::sotu::private::composite_target::<
            House,
        >(
            State::Door(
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
    pub fn door_via(
        entry_point: <door::Door as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<House> {
        let (target, effect) = <door::Door as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<door::Door>(target);
        ::sotu::private::entry_target::<
            House,
        >(
            State::Door(leaf),
            1usize,
            __HouseEntries::Door {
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
pub struct __HouseMounts;
#[doc(hidden)]
pub struct __HouseExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __HouseExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __HouseExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __HouseExits<Own, Inner> {
        __HouseExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __HouseExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __HouseExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __HouseExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__HouseExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __HouseExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __HouseExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__HouseExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __HouseInnerExits<Door> {
    Door(Door),
}
#[automatically_derived]
impl<Door: ::core::marker::Copy> ::core::marker::Copy for __HouseInnerExits<Door> {}
#[automatically_derived]
impl<Door: ::core::clone::Clone> ::core::clone::Clone for __HouseInnerExits<Door> {
    #[inline]
    fn clone(&self) -> __HouseInnerExits<Door> {
        match self {
            __HouseInnerExits::Door(__self_0) => {
                __HouseInnerExits::Door(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Door: ::core::cmp::Eq> ::core::cmp::Eq for __HouseInnerExits<Door> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Door>;
    }
}
#[automatically_derived]
impl<Door> ::core::marker::StructuralPartialEq for __HouseInnerExits<Door> {}
#[automatically_derived]
impl<Door: ::core::cmp::PartialEq> ::core::cmp::PartialEq for __HouseInnerExits<Door> {
    #[inline]
    fn eq(&self, other: &__HouseInnerExits<Door>) -> bool {
        match (self, other) {
            (__HouseInnerExits::Door(__self_0), __HouseInnerExits::Door(__arg1_0)) => {
                __self_0 == __arg1_0
            }
        }
    }
}
#[automatically_derived]
impl<Door: ::core::hash::Hash> ::core::hash::Hash for __HouseInnerExits<Door> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __HouseInnerExits::Door(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Door: ::core::fmt::Debug> ::core::fmt::Debug for __HouseInnerExits<Door> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HouseInnerExits::Door(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(f, "Door", &__self_0)
            }
        }
    }
}
#[doc(hidden)]
pub enum __HouseEntries<DoorEffect, DoorEntries> {
    __Empty,
    Door {
        effect: ::core::option::Option<DoorEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: DoorEntries,
    },
}
#[automatically_derived]
impl<
    DoorEffect: ::core::marker::Copy,
    DoorEntries: ::core::marker::Copy,
> ::core::marker::Copy for __HouseEntries<DoorEffect, DoorEntries> {}
#[automatically_derived]
impl<
    DoorEffect: ::core::clone::Clone,
    DoorEntries: ::core::clone::Clone,
> ::core::clone::Clone for __HouseEntries<DoorEffect, DoorEntries> {
    #[inline]
    fn clone(&self) -> __HouseEntries<DoorEffect, DoorEntries> {
        match self {
            __HouseEntries::__Empty => __HouseEntries::__Empty,
            __HouseEntries::Door {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __HouseEntries::Door {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<DoorEffect: ::core::cmp::Eq, DoorEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __HouseEntries<DoorEffect, DoorEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<DoorEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<DoorEntries>;
    }
}
#[automatically_derived]
impl<DoorEffect, DoorEntries> ::core::marker::StructuralPartialEq
for __HouseEntries<DoorEffect, DoorEntries> {}
#[automatically_derived]
impl<
    DoorEffect: ::core::cmp::PartialEq,
    DoorEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __HouseEntries<DoorEffect, DoorEntries> {
    #[inline]
    fn eq(&self, other: &__HouseEntries<DoorEffect, DoorEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __HouseEntries::Door {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __HouseEntries::Door {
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
impl<DoorEffect: ::core::hash::Hash, DoorEntries: ::core::hash::Hash> ::core::hash::Hash
for __HouseEntries<DoorEffect, DoorEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __HouseEntries::Door {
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
impl<DoorEffect: ::core::fmt::Debug, DoorEntries: ::core::fmt::Debug> ::core::fmt::Debug
for __HouseEntries<DoorEffect, DoorEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HouseEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __HouseEntries::Door {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Door",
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
impl ::sotu::private::Mounts<House> for __HouseMounts {
    type Exits = __HouseExits<
        <House as ::sotu::Machine>::Effect,
        __HouseInnerExits<
            <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                door::Door,
            >>::Exits,
        >,
    >;
    fn exits(effect: <House as ::sotu::Machine>::Effect) -> Self::Exits {
        __HouseExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __HouseExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<House as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__HouseInnerExits::Door(child_exits)) => {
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
    fn is_spent(exits: &Self::Exits) -> bool {
        exits.own.is_none()
            && match &exits.inner {
                ::core::option::Option::Some(__HouseInnerExits::Door(child_exits)) => {
                    <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        door::Door,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __HouseEntries<
        <door::Door as ::sotu::Machine>::Effect,
        <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            door::Door,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __HouseEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __HouseEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __HouseEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __HouseEntries::Door { inner: current, .. },
                    __HouseEntries::Door { inner: added_inner, .. },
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
            __HouseEntries::Door {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __HouseEntries::Door {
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
                    House,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for House {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __HouseMounts;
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
        match &mut exits.inner {
            ::core::option::Option::Some(__HouseInnerExits::Door(child_exits)) => {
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
                            <door::Door as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                door::Door,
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
        context: &mut (),
    ) {
        match entries {
            __HouseEntries::Door { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            door::Door,
                        >::get_mut(&mut self.door) {
                            ::core::option::Option::Some(submachine) => {
                                <door::Door as ::sotu::blocking::IntoStateMachine>::call_effect(
                                    submachine,
                                    effect,
                                    context,
                                )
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
                            <door::Door as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
                                submachine,
                                inner,
                                depth - 1usize,
                                context,
                            )
                        }
                        ::core::option::Option::None => {}
                    };
                }
            }
            __HouseEntries::__Empty => {}
        }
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
        match self {
            State::Outside { .. } => {}
            State::Door(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                        door::Door,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        match self {
            State::Outside { .. } => {}
            State::Door(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                        door::Door,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Outside {} => ::core::option::Option::None,
            State::Door(state) => {
                ::core::option::Option::Some(
                    Superstate::Door(
                        match <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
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
            (State::Outside { .. }, State::Outside { .. }) => true,
            (State::Door(first), State::Door(second)) => {
                <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    door::Door,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            State::Door(node) => {
                match House::__project_into_door(
                    event,
                    |event| {
                        <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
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
        shared_storage: &mut House,
        event: Event,
        context: &mut (),
    ) -> ::sotu::private::Dispatched<House, Event> {
        match self {
            State::Door(node) => {
                let mount_offset = <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    door::Door,
                >>::depth(node);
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
                let visited = House::__project_into_door(
                    event,
                    |event| {
                        <door::Door as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
                        >>::__dispatch(node, submachine, event, context);
                        <door::Door as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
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
                                            door::Door,
                                            House,
                                        >(
                                            target,
                                            State::Door,
                                            1usize,
                                            |child_entries| __HouseEntries::Door {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __HouseExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __HouseInnerExits::Door(child_exits),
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
                                        exits: __HouseExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __HouseInnerExits::Door(child_exits),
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
        match (self, target) {
            (State::Door(source), State::Door(target)) => {
                if exit_levels
                    <= <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        door::Door,
                    >>::depth(source)
                {
                    1
                        + <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
                        >>::__internal_transition_nesting(source, target, exit_levels)
                } else {
                    0
                }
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
        match (self, target) {
            (State::Door(source), State::Door(target)) => {
                if exit_levels
                    > <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        door::Door,
                    >>::depth(source)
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
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <door::Door as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <door::Door as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
                        >>::__internal_transition_hook(
                            source,
                            target,
                            exit_levels,
                            deeper,
                            phase,
                            submachine,
                            context,
                        );
                    }
                    ::core::option::Option::None => {}
                }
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
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    door::Door,
                >::fill_default(&mut shared_storage.door)
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        door::Door,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    door::Door,
                >::release(&mut shared_storage.door)
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        door::Door,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    if let ::core::option::Option::Some(effect) = <door::Door as ::sotu::Machine>::initial_effect() {
                        <door::Door as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        door::Door,
                    >>::__run_initial_effect(state, submachine, context);
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<House as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        House,
    >>::Entries {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    door::Door,
                >(<door::Door as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    door::Door,
                    House,
                >(
                    child_entries,
                    |inner| __HouseEntries::Door {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <door::Door as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    door::Door,
                    House,
                >(
                    child_entries,
                    |inner| __HouseEntries::Door {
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
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Door(
                        match <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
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
                Superstate::Door(::sotu::SubmachineNode::Mount),
                Superstate::Door(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Door(::sotu::SubmachineNode::Inner(first)),
                Superstate::Door(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<door::Door>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut House) {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    door::Door,
                >::release(&mut shared_storage.door)
            }
            Superstate::Door(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        door::Door,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Inner(node)) => {
                match House::__project_into_door(
                    event,
                    |event| {
                        <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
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
        shared_storage: &mut House,
        event: Event,
        context: &mut (),
    ) -> ::sotu::private::Dispatched<House, Event> {
        match self {
            Superstate::Door(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<door::Door>>::depth(node);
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
                let visited = House::__project_into_door(
                    event,
                    |event| {
                        <door::Door as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
                        >>::__dispatch(node, submachine, event, context);
                        <door::Door as ::sotu::blocking::IntoStateMachine>::after_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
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
                                            door::Door,
                                            House,
                                        >(
                                            target,
                                            State::Door,
                                            1usize,
                                            |child_entries| __HouseEntries::Door {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __HouseExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __HouseInnerExits::Door(child_exits),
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
                                        exits: __HouseExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __HouseInnerExits::Door(child_exits),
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
impl House {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_door<Visited>(
        event: Event,
        visit: impl ::core::ops::FnOnce(
            <door::Door as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <door::Door as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, Event), Event> {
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
}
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
