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
        ::sotu::private::composite_target::<
            Desk,
        >(
            State::Lighting(
                ::sotu::StateTarget::into_leaf(
                    <lamp::Lamp as ::sotu::Machine>::initial(),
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
    pub fn lighting_via(
        entry_point: <lamp::Lamp as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Desk> {
        let (target, effect) = <lamp::Lamp as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<lamp::Lamp>(target);
        ::sotu::private::entry_target::<
            Desk,
        >(
            State::Lighting(leaf),
            1usize,
            __DeskEntries::Lighting {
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
pub struct __DeskMounts;
#[doc(hidden)]
pub struct __DeskExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __DeskExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __DeskExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __DeskExits<Own, Inner> {
        __DeskExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __DeskExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __DeskExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __DeskExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__DeskExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __DeskExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __DeskExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__DeskExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __DeskInnerExits<Lighting> {
    Lighting(Lighting),
}
#[automatically_derived]
impl<Lighting: ::core::marker::Copy> ::core::marker::Copy
for __DeskInnerExits<Lighting> {}
#[automatically_derived]
impl<Lighting: ::core::clone::Clone> ::core::clone::Clone
for __DeskInnerExits<Lighting> {
    #[inline]
    fn clone(&self) -> __DeskInnerExits<Lighting> {
        match self {
            __DeskInnerExits::Lighting(__self_0) => {
                __DeskInnerExits::Lighting(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Lighting: ::core::cmp::Eq> ::core::cmp::Eq for __DeskInnerExits<Lighting> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Lighting>;
    }
}
#[automatically_derived]
impl<Lighting> ::core::marker::StructuralPartialEq for __DeskInnerExits<Lighting> {}
#[automatically_derived]
impl<Lighting: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __DeskInnerExits<Lighting> {
    #[inline]
    fn eq(&self, other: &__DeskInnerExits<Lighting>) -> bool {
        match (self, other) {
            (
                __DeskInnerExits::Lighting(__self_0),
                __DeskInnerExits::Lighting(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Lighting: ::core::hash::Hash> ::core::hash::Hash for __DeskInnerExits<Lighting> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __DeskInnerExits::Lighting(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Lighting: ::core::fmt::Debug> ::core::fmt::Debug for __DeskInnerExits<Lighting> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __DeskInnerExits::Lighting(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Lighting",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __DeskEntries<LightingEffect, LightingEntries> {
    __Empty,
    Lighting {
        effect: ::core::option::Option<LightingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: LightingEntries,
    },
}
#[automatically_derived]
impl<
    LightingEffect: ::core::marker::Copy,
    LightingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __DeskEntries<LightingEffect, LightingEntries> {}
#[automatically_derived]
impl<
    LightingEffect: ::core::clone::Clone,
    LightingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __DeskEntries<LightingEffect, LightingEntries> {
    #[inline]
    fn clone(&self) -> __DeskEntries<LightingEffect, LightingEntries> {
        match self {
            __DeskEntries::__Empty => __DeskEntries::__Empty,
            __DeskEntries::Lighting {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __DeskEntries::Lighting {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<LightingEffect: ::core::cmp::Eq, LightingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __DeskEntries<LightingEffect, LightingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<LightingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<LightingEntries>;
    }
}
#[automatically_derived]
impl<LightingEffect, LightingEntries> ::core::marker::StructuralPartialEq
for __DeskEntries<LightingEffect, LightingEntries> {}
#[automatically_derived]
impl<
    LightingEffect: ::core::cmp::PartialEq,
    LightingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __DeskEntries<LightingEffect, LightingEntries> {
    #[inline]
    fn eq(&self, other: &__DeskEntries<LightingEffect, LightingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __DeskEntries::Lighting {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __DeskEntries::Lighting {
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
    LightingEffect: ::core::hash::Hash,
    LightingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __DeskEntries<LightingEffect, LightingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __DeskEntries::Lighting {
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
    LightingEffect: ::core::fmt::Debug,
    LightingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __DeskEntries<LightingEffect, LightingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __DeskEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __DeskEntries::Lighting {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Lighting",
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
impl ::sotu::private::Mounts<Desk> for __DeskMounts {
    type Exits = __DeskExits<
        <Desk as ::sotu::Machine>::Effect,
        __DeskInnerExits<
            <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                lamp::Lamp,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Desk as ::sotu::Machine>::Effect) -> Self::Exits {
        __DeskExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __DeskExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Desk as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__DeskInnerExits::Lighting(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        lamp::Lamp,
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
                ::core::option::Option::Some(__DeskInnerExits::Lighting(child_exits)) => {
                    <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        lamp::Lamp,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __DeskEntries<
        <lamp::Lamp as ::sotu::Machine>::Effect,
        <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            lamp::Lamp,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __DeskEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __DeskEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __DeskEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __DeskEntries::Lighting { inner: current, .. },
                    __DeskEntries::Lighting { inner: added_inner, .. },
                ) => {
                    <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        lamp::Lamp,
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
            __DeskEntries::Lighting {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __DeskEntries::Lighting {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    lamp::Lamp,
                >>::entry_step(
                    inner,
                    depth - 1usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                    leaf_depth - 1usize,
                )
            }
            _ => {
                <() as ::sotu::private::Mounts<
                    Desk,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Desk {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __DeskMounts;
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
        match &mut exits.inner {
            ::core::option::Option::Some(__DeskInnerExits::Lighting(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(1usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 1usize
                    && <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        lamp::Lamp,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        lamp::Lamp,
                    >::get_mut(&mut self.lamp) {
                        ::core::option::Option::Some(submachine) => {
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                lamp::Lamp,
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
            __DeskEntries::Lighting { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            lamp::Lamp,
                        >::get_mut(&mut self.lamp) {
                            ::core::option::Option::Some(submachine) => {
                                <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        lamp::Lamp,
                    >::get_mut(&mut self.lamp) {
                        ::core::option::Option::Some(submachine) => {
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
            __DeskEntries::__Empty => {}
        }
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
        match self {
            State::Lighting(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                        lamp::Lamp,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        match self {
            State::Lighting(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                        lamp::Lamp,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Lighting(state) => {
                ::core::option::Option::Some(
                    Superstate::Lighting(
                        match <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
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
            (State::Lighting(first), State::Lighting(second)) => {
                <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                    lamp::Lamp,
                >>::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Lighting(node) => {
                match Desk::__project_into_lighting(
                    event,
                    |event| {
                        <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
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
        shared_storage: &mut Desk,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Desk, ()> {
        match self {
            State::Lighting(node) => {
                let mount_offset = <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    lamp::Lamp,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Desk::__project_into_lighting(
                    event,
                    |event| {
                        <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
                        >>::__dispatch(node, submachine, event, context);
                        <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            lamp::Lamp,
                                            Desk,
                                        >(
                                            target,
                                            State::Lighting,
                                            1usize,
                                            |child_entries| __DeskEntries::Lighting {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __DeskExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __DeskInnerExits::Lighting(child_exits),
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
                                        exits: __DeskExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __DeskInnerExits::Lighting(child_exits),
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
            (State::Lighting(source), State::Lighting(target)) => {
                if exit_levels
                    <= <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        lamp::Lamp,
                    >>::depth(source)
                {
                    1
                        + <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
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
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        match (self, target) {
            (State::Lighting(source), State::Lighting(target)) => {
                if exit_levels
                    > <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        lamp::Lamp,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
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
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    lamp::Lamp,
                >::fill_default(&mut shared_storage.lamp)
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        lamp::Lamp,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    lamp::Lamp,
                >::release(&mut shared_storage.lamp)
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        lamp::Lamp,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Desk,
        context: &mut (),
    ) {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    if let ::core::option::Option::Some(effect) = <lamp::Lamp as ::sotu::Machine>::initial_effect() {
                        <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        lamp::Lamp,
                    >>::__run_initial_effect(state, submachine, context);
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Desk as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Desk>>::Entries {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    lamp::Lamp,
                >(<lamp::Lamp as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    lamp::Lamp,
                    Desk,
                >(
                    child_entries,
                    |inner| __DeskEntries::Lighting {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <lamp::Lamp as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    lamp::Lamp,
                    Desk,
                >(
                    child_entries,
                    |inner| __DeskEntries::Lighting {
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
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Lighting(
                        match <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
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
                Superstate::Lighting(::sotu::SubmachineNode::Mount),
                Superstate::Lighting(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Lighting(::sotu::SubmachineNode::Inner(first)),
                Superstate::Lighting(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<lamp::Lamp>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Desk) {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    lamp::Lamp,
                >::release(&mut shared_storage.lamp)
            }
            Superstate::Lighting(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        lamp::Lamp,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Inner(node)) => {
                match Desk::__project_into_lighting(
                    event,
                    |event| {
                        <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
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
        shared_storage: &mut Desk,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Desk, ()> {
        match self {
            Superstate::Lighting(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<lamp::Lamp>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Desk::__project_into_lighting(
                    event,
                    |event| {
                        <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
                        >>::__dispatch(node, submachine, event, context);
                        <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            lamp::Lamp,
                                            Desk,
                                        >(
                                            target,
                                            State::Lighting,
                                            1usize,
                                            |child_entries| __DeskEntries::Lighting {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __DeskExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __DeskInnerExits::Lighting(child_exits),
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
                                        exits: __DeskExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __DeskInnerExits::Lighting(child_exits),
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
impl Desk {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_lighting<Visited>(
        event: (),
        visit: impl ::core::ops::FnOnce(
            <lamp::Lamp as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <lamp::Lamp as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, ()), ()> {
        match <<lamp::Lamp as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<lamp::Lamp as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        (),
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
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
