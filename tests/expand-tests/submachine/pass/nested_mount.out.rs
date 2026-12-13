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
            ::sotu::private::composite_target::<
                Outer,
            >(
                State::Nested(
                    ::sotu::StateTarget::into_leaf(
                        <inner::Inner as ::sotu::Machine>::initial(),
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
        pub fn nested_via(
            entry_point: <inner::Inner as ::sotu::private::Submachine>::EntryPoint,
        ) -> ::sotu::StateTarget<Outer> {
            let (target, effect) = <inner::Inner as ::sotu::private::Submachine>::__enter(
                entry_point,
            );
            let (leaf, vertex, inner) = ::sotu::private::target_parts::<
                inner::Inner,
            >(target);
            ::sotu::private::entry_target::<
                Outer,
            >(
                State::Nested(leaf),
                1usize,
                __OuterEntries::Nested {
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
    pub struct __OuterMounts;
    #[doc(hidden)]
    pub struct __OuterExits<Own, Inner> {
        pub own: ::core::option::Option<Own>,
        pub inner: ::core::option::Option<Inner>,
    }
    #[automatically_derived]
    impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
    for __OuterExits<Own, Inner> {}
    #[automatically_derived]
    impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
    for __OuterExits<Own, Inner> {
        #[inline]
        fn clone(&self) -> __OuterExits<Own, Inner> {
            __OuterExits {
                own: ::core::clone::Clone::clone(&self.own),
                inner: ::core::clone::Clone::clone(&self.inner),
            }
        }
    }
    #[automatically_derived]
    impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
    for __OuterExits<Own, Inner> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
        }
    }
    #[automatically_derived]
    impl<Own, Inner> ::core::marker::StructuralPartialEq for __OuterExits<Own, Inner> {}
    #[automatically_derived]
    impl<
        Own: ::core::cmp::PartialEq,
        Inner: ::core::cmp::PartialEq,
    > ::core::cmp::PartialEq for __OuterExits<Own, Inner> {
        #[inline]
        fn eq(&self, other: &__OuterExits<Own, Inner>) -> bool {
            self.own == other.own && self.inner == other.inner
        }
    }
    #[automatically_derived]
    impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
    for __OuterExits<Own, Inner> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            ::core::hash::Hash::hash(&self.own, state);
            ::core::hash::Hash::hash(&self.inner, state)
        }
    }
    #[automatically_derived]
    impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
    for __OuterExits<Own, Inner> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "__OuterExits",
                "own",
                &self.own,
                "inner",
                &&self.inner,
            )
        }
    }
    #[doc(hidden)]
    pub enum __OuterInnerExits<Nested> {
        Nested(Nested),
    }
    #[automatically_derived]
    impl<Nested: ::core::marker::Copy> ::core::marker::Copy
    for __OuterInnerExits<Nested> {}
    #[automatically_derived]
    impl<Nested: ::core::clone::Clone> ::core::clone::Clone
    for __OuterInnerExits<Nested> {
        #[inline]
        fn clone(&self) -> __OuterInnerExits<Nested> {
            match self {
                __OuterInnerExits::Nested(__self_0) => {
                    __OuterInnerExits::Nested(::core::clone::Clone::clone(__self_0))
                }
            }
        }
    }
    #[automatically_derived]
    impl<Nested: ::core::cmp::Eq> ::core::cmp::Eq for __OuterInnerExits<Nested> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<Nested>;
        }
    }
    #[automatically_derived]
    impl<Nested> ::core::marker::StructuralPartialEq for __OuterInnerExits<Nested> {}
    #[automatically_derived]
    impl<Nested: ::core::cmp::PartialEq> ::core::cmp::PartialEq
    for __OuterInnerExits<Nested> {
        #[inline]
        fn eq(&self, other: &__OuterInnerExits<Nested>) -> bool {
            match (self, other) {
                (
                    __OuterInnerExits::Nested(__self_0),
                    __OuterInnerExits::Nested(__arg1_0),
                ) => __self_0 == __arg1_0,
            }
        }
    }
    #[automatically_derived]
    impl<Nested: ::core::hash::Hash> ::core::hash::Hash for __OuterInnerExits<Nested> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            match self {
                __OuterInnerExits::Nested(__self_0) => {
                    ::core::hash::Hash::hash(__self_0, state)
                }
            }
        }
    }
    #[automatically_derived]
    impl<Nested: ::core::fmt::Debug> ::core::fmt::Debug for __OuterInnerExits<Nested> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                __OuterInnerExits::Nested(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Nested",
                        &__self_0,
                    )
                }
            }
        }
    }
    #[doc(hidden)]
    pub enum __OuterEntries<NestedEffect, NestedEntries> {
        __Empty,
        Nested {
            effect: ::core::option::Option<NestedEffect>,
            vertex: ::core::option::Option<::core::primitive::usize>,
            inner: NestedEntries,
        },
    }
    #[automatically_derived]
    impl<
        NestedEffect: ::core::marker::Copy,
        NestedEntries: ::core::marker::Copy,
    > ::core::marker::Copy for __OuterEntries<NestedEffect, NestedEntries> {}
    #[automatically_derived]
    impl<
        NestedEffect: ::core::clone::Clone,
        NestedEntries: ::core::clone::Clone,
    > ::core::clone::Clone for __OuterEntries<NestedEffect, NestedEntries> {
        #[inline]
        fn clone(&self) -> __OuterEntries<NestedEffect, NestedEntries> {
            match self {
                __OuterEntries::__Empty => __OuterEntries::__Empty,
                __OuterEntries::Nested {
                    effect: __self_0,
                    vertex: __self_1,
                    inner: __self_2,
                } => {
                    __OuterEntries::Nested {
                        effect: ::core::clone::Clone::clone(__self_0),
                        vertex: ::core::clone::Clone::clone(__self_1),
                        inner: ::core::clone::Clone::clone(__self_2),
                    }
                }
            }
        }
    }
    #[automatically_derived]
    impl<NestedEffect: ::core::cmp::Eq, NestedEntries: ::core::cmp::Eq> ::core::cmp::Eq
    for __OuterEntries<NestedEffect, NestedEntries> {
        #[inline]
        #[doc(hidden)]
        #[coverage(off)]
        fn assert_receiver_is_total_eq(&self) -> () {
            let _: ::core::cmp::AssertParamIsEq<::core::option::Option<NestedEffect>>;
            let _: ::core::cmp::AssertParamIsEq<
                ::core::option::Option<::core::primitive::usize>,
            >;
            let _: ::core::cmp::AssertParamIsEq<NestedEntries>;
        }
    }
    #[automatically_derived]
    impl<NestedEffect, NestedEntries> ::core::marker::StructuralPartialEq
    for __OuterEntries<NestedEffect, NestedEntries> {}
    #[automatically_derived]
    impl<
        NestedEffect: ::core::cmp::PartialEq,
        NestedEntries: ::core::cmp::PartialEq,
    > ::core::cmp::PartialEq for __OuterEntries<NestedEffect, NestedEntries> {
        #[inline]
        fn eq(&self, other: &__OuterEntries<NestedEffect, NestedEntries>) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr
                && match (self, other) {
                    (
                        __OuterEntries::Nested {
                            effect: __self_0,
                            vertex: __self_1,
                            inner: __self_2,
                        },
                        __OuterEntries::Nested {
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
        NestedEffect: ::core::hash::Hash,
        NestedEntries: ::core::hash::Hash,
    > ::core::hash::Hash for __OuterEntries<NestedEffect, NestedEntries> {
        #[inline]
        fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            ::core::hash::Hash::hash(&__self_discr, state);
            match self {
                __OuterEntries::Nested {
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
        NestedEffect: ::core::fmt::Debug,
        NestedEntries: ::core::fmt::Debug,
    > ::core::fmt::Debug for __OuterEntries<NestedEffect, NestedEntries> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                __OuterEntries::__Empty => {
                    ::core::fmt::Formatter::write_str(f, "__Empty")
                }
                __OuterEntries::Nested {
                    effect: __self_0,
                    vertex: __self_1,
                    inner: __self_2,
                } => {
                    ::core::fmt::Formatter::debug_struct_field3_finish(
                        f,
                        "Nested",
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
    impl ::sotu::private::Mounts<Outer> for __OuterMounts {
        type Exits = __OuterExits<
            <Outer as ::sotu::Machine>::Effect,
            __OuterInnerExits<
                <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    inner::Inner,
                >>::Exits,
            >,
        >;
        fn exits(effect: <Outer as ::sotu::Machine>::Effect) -> Self::Exits {
            __OuterExits {
                own: ::core::option::Option::Some(effect),
                inner: ::core::option::Option::None,
            }
        }
        fn empty_exits() -> Self::Exits {
            __OuterExits {
                own: ::core::option::Option::None,
                inner: ::core::option::Option::None,
            }
        }
        fn own_effect(
            exits: &Self::Exits,
        ) -> ::core::option::Option<&<Outer as ::sotu::Machine>::Effect> {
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
                ::core::option::Option::Some(__OuterInnerExits::Nested(child_exits)) => {
                    progress.active_depth >= 1usize
                        && <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            inner::Inner,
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
                        __OuterInnerExits::Nested(child_exits),
                    ) => {
                        <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            inner::Inner,
                        >>::is_spent(child_exits)
                    }
                    ::core::option::Option::None => true,
                }
        }
        type Entries = __OuterEntries<
            <inner::Inner as ::sotu::Machine>::Effect,
            <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                inner::Inner,
            >>::Entries,
        >;
        fn no_entries() -> Self::Entries {
            __OuterEntries::__Empty
        }
        fn has_no_entries(entries: &Self::Entries) -> bool {
            #[allow(non_exhaustive_omitted_patterns)]
            match entries {
                __OuterEntries::__Empty => true,
                _ => false,
            }
        }
        fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
            if #[allow(non_exhaustive_omitted_patterns)]
            match entries {
                __OuterEntries::__Empty => true,
                _ => false,
            } {
                *entries = added;
            } else {
                match (entries, added) {
                    (
                        __OuterEntries::Nested { inner: current, .. },
                        __OuterEntries::Nested { inner: added_inner, .. },
                    ) => {
                        <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            inner::Inner,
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
                __OuterEntries::Nested {
                    effect: ::core::option::Option::Some(_),
                    ..
                } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
                __OuterEntries::Nested {
                    vertex: child_vertex,
                    inner: inner,
                    ..
                } if depth > 1usize => {
                    <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        inner::Inner,
                    >>::entry_step(
                        inner,
                        depth - 1usize,
                        child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                        leaf_depth - 1usize,
                    )
                }
                _ => {
                    <() as ::sotu::private::Mounts<
                        Outer,
                    >>::entry_step(&(), depth, vertex_depth, leaf_depth)
                }
            }
        }
    }
    impl ::sotu::Machine for Outer {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = __OuterMounts;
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
            match &mut exits.inner {
                ::core::option::Option::Some(__OuterInnerExits::Nested(child_exits)) => {
                    let child_progress = ::sotu::private::ExitProgress {
                        active_depth: progress.active_depth.saturating_sub(1usize),
                        boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                        outermost: progress.outermost && exits.own.is_none(),
                    };
                    if progress.active_depth >= 1usize
                        && <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                            inner::Inner,
                        >>::has_due_exit(child_exits, child_progress)
                    {
                        match ::sotu::private::MountField::<
                            inner::Inner,
                        >::get_mut(&mut self.inner) {
                            ::core::option::Option::Some(submachine) => {
                                <inner::Inner as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                    submachine,
                                    child_exits,
                                    child_progress,
                                    context,
                                );
                                if <<inner::Inner as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                    inner::Inner,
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
                __OuterEntries::Nested { effect: effect_slot, inner: inner, .. } => {
                    if depth == 1usize {
                        if let ::core::option::Option::Some(effect) = effect_slot {
                            match ::sotu::private::MountField::<
                                inner::Inner,
                            >::get_mut(&mut self.inner) {
                                ::core::option::Option::Some(submachine) => {
                                    <inner::Inner as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                            inner::Inner,
                        >::get_mut(&mut self.inner) {
                            ::core::option::Option::Some(submachine) => {
                                <inner::Inner as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
                __OuterEntries::__Empty => {}
            }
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
            match self {
                State::Nested(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                            inner::Inner,
                        >>::call_entry_action(state, submachine, context);
                    }
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            match self {
                State::Nested(state) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                            inner::Inner,
                        >>::call_exit_action(state, submachine, context);
                    }
                }
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
            match self {
                State::Nested(state) => {
                    ::core::option::Option::Some(
                        Superstate::Nested(
                            match <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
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
                (State::Nested(first), State::Nested(second)) => {
                    <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                        inner::Inner,
                    >>::same_state(first, second)
                }
            }
        }
        fn __is_addressed(&self, event: ()) -> (bool, ()) {
            match self {
                State::Nested(node) => {
                    match Outer::__project_into_nested(
                        event,
                        |event| {
                            <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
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
            shared_storage: &mut Outer,
            event: (),
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Outer, ()> {
            match self {
                State::Nested(node) => {
                    let mount_offset = <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        inner::Inner,
                    >>::depth(node);
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Outer::__project_into_nested(
                        event,
                        |event| {
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                context,
                            );
                            let ::sotu::private::Dispatched { outcome, event } = <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
                            >>::__dispatch(node, submachine, event, context);
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                                inner::Inner,
                                                Outer,
                                            >(
                                                target,
                                                State::Nested,
                                                1usize,
                                                |child_entries| __OuterEntries::Nested {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __OuterExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __OuterInnerExits::Nested(child_exits),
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
                                            exits: __OuterExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __OuterInnerExits::Nested(child_exits),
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
                (State::Nested(source), State::Nested(target)) => {
                    if exit_levels
                        <= <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                            inner::Inner,
                        >>::depth(source)
                    {
                        1
                            + <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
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
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            match (self, target) {
                (State::Nested(source), State::Nested(target)) => {
                    if exit_levels
                        > <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                            inner::Inner,
                        >>::depth(source)
                    {
                        return;
                    }
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) else {
                        return;
                    };
                    match nesting.checked_sub(1) {
                        ::core::option::Option::Some(0) => {
                            match phase {
                                ::sotu::private::TransitionPhase::Before => {
                                    <inner::Inner as ::sotu::blocking::IntoStateMachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        context,
                                    )
                                }
                                ::sotu::private::TransitionPhase::After => {
                                    <inner::Inner as ::sotu::blocking::IntoStateMachine>::after_transition(
                                        submachine,
                                        source,
                                        target,
                                        context,
                                    )
                                }
                            };
                        }
                        ::core::option::Option::Some(deeper) => {
                            <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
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
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::DefaultInstance::<
                        inner::Inner,
                    >::fill_default(&mut shared_storage.inner)
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            inner::Inner,
                        >>::call_entry_action(state, submachine, context);
                    }
                }
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::MountField::<
                        inner::Inner,
                    >::release(&mut shared_storage.inner)
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            inner::Inner,
                        >>::call_exit_action(state, submachine, context);
                    }
                }
            }
        }
        fn __run_initial_effect<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Outer,
            context: &mut (),
        ) {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        if let ::core::option::Option::Some(effect) = <inner::Inner as ::sotu::Machine>::initial_effect() {
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::call_effect(
                                submachine,
                                &effect,
                                context,
                            );
                        }
                    }
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            inner::Inner,
                        >>::__run_initial_effect(state, submachine, context);
                    }
                }
            }
        }
        fn __initial_entries(
            &self,
        ) -> <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Outer,
        >>::Entries {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    let (_, _, child_entries) = ::sotu::private::target_parts::<
                        inner::Inner,
                    >(<inner::Inner as ::sotu::Machine>::initial());
                    ::sotu::private::lift_entries::<
                        inner::Inner,
                        Outer,
                    >(
                        child_entries,
                        |inner| __OuterEntries::Nested {
                            effect: ::core::option::Option::None,
                            vertex: ::core::option::Option::None,
                            inner: inner,
                        },
                    )
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(state)) => {
                    let child_entries = <inner::Inner as ::sotu::private::Submachine>::__superstate_initial_entries(
                        state,
                    );
                    ::sotu::private::lift_entries::<
                        inner::Inner,
                        Outer,
                    >(
                        child_entries,
                        |inner| __OuterEntries::Nested {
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
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    ::core::option::Option::None
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(superstate)) => {
                    ::core::option::Option::Some(
                        Superstate::Nested(
                            match <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                inner::Inner,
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
                    Superstate::Nested(::sotu::SubmachineNode::Mount),
                    Superstate::Nested(::sotu::SubmachineNode::Mount),
                ) => true,
                (
                    Superstate::Nested(::sotu::SubmachineNode::Inner(first)),
                    Superstate::Nested(::sotu::SubmachineNode::Inner(second)),
                ) => {
                    <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        inner::Inner,
                    >>::same_state(first, second)
                }
                _ => false,
            }
        }
        fn __leave_silently(&mut self, shared_storage: &mut Outer) {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Mount) => {
                    ::sotu::private::MountField::<
                        inner::Inner,
                    >::release(&mut shared_storage.inner)
                }
                Superstate::Nested(::sotu::SubmachineNode::Inner(state)) => {
                    if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) {
                        <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            inner::Inner,
                        >>::__leave_silently(state, submachine);
                    }
                }
            }
        }
        fn __is_addressed(&self, event: ()) -> (bool, ()) {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Inner(node)) => {
                    match Outer::__project_into_nested(
                        event,
                        |event| {
                            <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                inner::Inner,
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
            shared_storage: &mut Outer,
            event: (),
            context: &mut (),
        ) -> ::sotu::private::Dispatched<Outer, ()> {
            match self {
                Superstate::Nested(::sotu::SubmachineNode::Inner(node)) => {
                    let mount_offset = <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::SuperstateExt<inner::Inner>>::depth(node);
                    let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                        inner::Inner,
                    >::get_mut(&mut shared_storage.inner) else {
                        return ::sotu::private::Dispatched {
                            outcome: ::sotu::private::NodeOutcome::DeferToMount {
                                mount_offset,
                            },
                            event: event,
                        };
                    };
                    let visited = Outer::__project_into_nested(
                        event,
                        |event| {
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                context,
                            );
                            let ::sotu::private::Dispatched { outcome, event } = <<inner::Inner as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                inner::Inner,
                            >>::__dispatch(node, submachine, event, context);
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                                inner::Inner,
                                                Outer,
                                            >(
                                                target,
                                                State::Nested,
                                                1usize,
                                                |child_entries| __OuterEntries::Nested {
                                                    effect: ::core::option::Option::None,
                                                    vertex: ::core::option::Option::None,
                                                    inner: child_entries,
                                                },
                                            ),
                                            kind,
                                            handler_offset,
                                            exits: __OuterExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __OuterInnerExits::Nested(child_exits),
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
                                            exits: __OuterExits {
                                                own: ::core::option::Option::None,
                                                inner: ::core::option::Option::Some(
                                                    __OuterInnerExits::Nested(child_exits),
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
    impl Outer {
        #[doc(hidden)]
        #[allow(unreachable_code)]
        fn __project_into_nested<Visited>(
            event: (),
            visit: impl ::core::ops::FnOnce(
                <inner::Inner as ::sotu::private::Submachine>::Event,
            ) -> (Visited, <inner::Inner as ::sotu::private::Submachine>::Event),
        ) -> ::core::result::Result<(Visited, ()), ()> {
            match <<inner::Inner as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                (),
            >>::project(event) {
                ::core::result::Result::Ok(child_event) => {
                    let (visited, child_event) = visit(child_event);
                    ::core::result::Result::Ok((
                        visited,
                        <<inner::Inner as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                            (),
                        >>::embed(child_event),
                    ))
                }
                ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
            }
        }
    }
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
        ::sotu::private::composite_target::<
            Nest,
        >(
            State::Holding(
                ::sotu::StateTarget::into_leaf(
                    <outer::Outer as ::sotu::Machine>::initial(),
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
    pub fn holding_via(
        entry_point: <outer::Outer as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Nest> {
        let (target, effect) = <outer::Outer as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<
            outer::Outer,
        >(target);
        ::sotu::private::entry_target::<
            Nest,
        >(
            State::Holding(leaf),
            1usize,
            __NestEntries::Holding {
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
pub struct __NestMounts;
#[doc(hidden)]
pub struct __NestExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __NestExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __NestExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __NestExits<Own, Inner> {
        __NestExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __NestExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __NestExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __NestExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__NestExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __NestExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __NestExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__NestExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __NestInnerExits<Holding> {
    Holding(Holding),
}
#[automatically_derived]
impl<Holding: ::core::marker::Copy> ::core::marker::Copy for __NestInnerExits<Holding> {}
#[automatically_derived]
impl<Holding: ::core::clone::Clone> ::core::clone::Clone for __NestInnerExits<Holding> {
    #[inline]
    fn clone(&self) -> __NestInnerExits<Holding> {
        match self {
            __NestInnerExits::Holding(__self_0) => {
                __NestInnerExits::Holding(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Holding: ::core::cmp::Eq> ::core::cmp::Eq for __NestInnerExits<Holding> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Holding>;
    }
}
#[automatically_derived]
impl<Holding> ::core::marker::StructuralPartialEq for __NestInnerExits<Holding> {}
#[automatically_derived]
impl<Holding: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __NestInnerExits<Holding> {
    #[inline]
    fn eq(&self, other: &__NestInnerExits<Holding>) -> bool {
        match (self, other) {
            (
                __NestInnerExits::Holding(__self_0),
                __NestInnerExits::Holding(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Holding: ::core::hash::Hash> ::core::hash::Hash for __NestInnerExits<Holding> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __NestInnerExits::Holding(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Holding: ::core::fmt::Debug> ::core::fmt::Debug for __NestInnerExits<Holding> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __NestInnerExits::Holding(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Holding",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __NestEntries<HoldingEffect, HoldingEntries> {
    __Empty,
    Holding {
        effect: ::core::option::Option<HoldingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: HoldingEntries,
    },
}
#[automatically_derived]
impl<
    HoldingEffect: ::core::marker::Copy,
    HoldingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __NestEntries<HoldingEffect, HoldingEntries> {}
#[automatically_derived]
impl<
    HoldingEffect: ::core::clone::Clone,
    HoldingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __NestEntries<HoldingEffect, HoldingEntries> {
    #[inline]
    fn clone(&self) -> __NestEntries<HoldingEffect, HoldingEntries> {
        match self {
            __NestEntries::__Empty => __NestEntries::__Empty,
            __NestEntries::Holding {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __NestEntries::Holding {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<HoldingEffect: ::core::cmp::Eq, HoldingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __NestEntries<HoldingEffect, HoldingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<HoldingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<HoldingEntries>;
    }
}
#[automatically_derived]
impl<HoldingEffect, HoldingEntries> ::core::marker::StructuralPartialEq
for __NestEntries<HoldingEffect, HoldingEntries> {}
#[automatically_derived]
impl<
    HoldingEffect: ::core::cmp::PartialEq,
    HoldingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __NestEntries<HoldingEffect, HoldingEntries> {
    #[inline]
    fn eq(&self, other: &__NestEntries<HoldingEffect, HoldingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __NestEntries::Holding {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __NestEntries::Holding {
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
    HoldingEffect: ::core::hash::Hash,
    HoldingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __NestEntries<HoldingEffect, HoldingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __NestEntries::Holding {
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
    HoldingEffect: ::core::fmt::Debug,
    HoldingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __NestEntries<HoldingEffect, HoldingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __NestEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __NestEntries::Holding {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Holding",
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
impl ::sotu::private::Mounts<Nest> for __NestMounts {
    type Exits = __NestExits<
        <Nest as ::sotu::Machine>::Effect,
        __NestInnerExits<
            <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                outer::Outer,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Nest as ::sotu::Machine>::Effect) -> Self::Exits {
        __NestExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __NestExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Nest as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__NestInnerExits::Holding(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        outer::Outer,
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
                ::core::option::Option::Some(__NestInnerExits::Holding(child_exits)) => {
                    <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        outer::Outer,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __NestEntries<
        <outer::Outer as ::sotu::Machine>::Effect,
        <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            outer::Outer,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __NestEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __NestEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __NestEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __NestEntries::Holding { inner: current, .. },
                    __NestEntries::Holding { inner: added_inner, .. },
                ) => {
                    <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        outer::Outer,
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
            __NestEntries::Holding {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __NestEntries::Holding {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    outer::Outer,
                >>::entry_step(
                    inner,
                    depth - 1usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                    leaf_depth - 1usize,
                )
            }
            _ => {
                <() as ::sotu::private::Mounts<
                    Nest,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Nest {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __NestMounts;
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
        match &mut exits.inner {
            ::core::option::Option::Some(__NestInnerExits::Holding(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(1usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 1usize
                    && <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        outer::Outer,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        outer::Outer,
                    >::get_mut(&mut self.outer) {
                        ::core::option::Option::Some(submachine) => {
                            <outer::Outer as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<outer::Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                outer::Outer,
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
            __NestEntries::Holding { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            outer::Outer,
                        >::get_mut(&mut self.outer) {
                            ::core::option::Option::Some(submachine) => {
                                <outer::Outer as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        outer::Outer,
                    >::get_mut(&mut self.outer) {
                        ::core::option::Option::Some(submachine) => {
                            <outer::Outer as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
            __NestEntries::__Empty => {}
        }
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
        match self {
            State::Holding(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                        outer::Outer,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        match self {
            State::Holding(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                        outer::Outer,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Holding(state) => {
                ::core::option::Option::Some(
                    Superstate::Holding(
                        match <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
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
            (State::Holding(first), State::Holding(second)) => {
                <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                    outer::Outer,
                >>::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Holding(node) => {
                match Nest::__project_into_holding(
                    event,
                    |event| {
                        <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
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
        shared_storage: &mut Nest,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Nest, ()> {
        match self {
            State::Holding(node) => {
                let mount_offset = <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    outer::Outer,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Nest::__project_into_holding(
                    event,
                    |event| {
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
                        >>::__dispatch(node, submachine, event, context);
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            outer::Outer,
                                            Nest,
                                        >(
                                            target,
                                            State::Holding,
                                            1usize,
                                            |child_entries| __NestEntries::Holding {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __NestExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __NestInnerExits::Holding(child_exits),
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
                                        exits: __NestExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __NestInnerExits::Holding(child_exits),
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
            (State::Holding(source), State::Holding(target)) => {
                if exit_levels
                    <= <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        outer::Outer,
                    >>::depth(source)
                {
                    1
                        + <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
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
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        match (self, target) {
            (State::Holding(source), State::Holding(target)) => {
                if exit_levels
                    > <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        outer::Outer,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <outer::Outer as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <outer::Outer as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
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
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    outer::Outer,
                >::fill_default(&mut shared_storage.outer)
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        outer::Outer,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    outer::Outer,
                >::release(&mut shared_storage.outer)
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        outer::Outer,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Nest,
        context: &mut (),
    ) {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    if let ::core::option::Option::Some(effect) = <outer::Outer as ::sotu::Machine>::initial_effect() {
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        outer::Outer,
                    >>::__run_initial_effect(state, submachine, context);
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Nest>>::Entries {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    outer::Outer,
                >(<outer::Outer as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    outer::Outer,
                    Nest,
                >(
                    child_entries,
                    |inner| __NestEntries::Holding {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <outer::Outer as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    outer::Outer,
                    Nest,
                >(
                    child_entries,
                    |inner| __NestEntries::Holding {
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
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Holding(
                        match <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            outer::Outer,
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
                Superstate::Holding(::sotu::SubmachineNode::Mount),
                Superstate::Holding(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Holding(::sotu::SubmachineNode::Inner(first)),
                Superstate::Holding(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<
                    outer::Outer,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Nest) {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    outer::Outer,
                >::release(&mut shared_storage.outer)
            }
            Superstate::Holding(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) {
                    <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        outer::Outer,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Inner(node)) => {
                match Nest::__project_into_holding(
                    event,
                    |event| {
                        <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            outer::Outer,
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
        shared_storage: &mut Nest,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Nest, ()> {
        match self {
            Superstate::Holding(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<outer::Outer>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    outer::Outer,
                >::get_mut(&mut shared_storage.outer) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Nest::__project_into_holding(
                    event,
                    |event| {
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<outer::Outer as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            outer::Outer,
                        >>::__dispatch(node, submachine, event, context);
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            outer::Outer,
                                            Nest,
                                        >(
                                            target,
                                            State::Holding,
                                            1usize,
                                            |child_entries| __NestEntries::Holding {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __NestExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __NestInnerExits::Holding(child_exits),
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
                                        exits: __NestExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __NestInnerExits::Holding(child_exits),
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
impl Nest {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_holding<Visited>(
        event: (),
        visit: impl ::core::ops::FnOnce(
            <outer::Outer as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <outer::Outer as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, ()), ()> {
        match <<outer::Outer as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<outer::Outer as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        (),
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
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
