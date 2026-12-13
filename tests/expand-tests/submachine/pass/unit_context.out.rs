use sotu::prelude::*;
mod lamp {
    use sotu::prelude::*;
    pub struct Lamp {
        pub toggles: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Lamp {
        #[inline]
        fn default() -> Lamp {
            Lamp {
                toggles: ::core::default::Default::default(),
            }
        }
    }
    impl Lamp {
        fn off(&mut self) -> Outcome<Self> {
            self.toggles += 1;
            Handled
        }
        fn reset(&mut self) {
            self.toggles = 0;
        }
    }
    pub enum State {
        Off {},
    }
    impl State {
        pub fn off() -> Self {
            Self::Off {}
        }
    }
    impl ::sotu::Machine for Lamp {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::off())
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
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Lamp> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Lamp> {
            match self {
                State::Off {} => Lamp::off(shared_storage),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            shared_storage: &mut Lamp,
            _context: &mut (),
        ) {
            match self {
                State::Off {} => Lamp::reset(shared_storage),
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
pub struct Room {
    lamp: Option<lamp::Lamp>,
}
#[automatically_derived]
impl ::core::default::Default for Room {
    #[inline]
    fn default() -> Room {
        Room {
            lamp: ::core::default::Default::default(),
        }
    }
}
impl Room {
    fn lit(context: &mut u32) -> Outcome<Self> {
        *context += 1;
        Handled
    }
}
pub enum State {
    Lit(<lamp::Lamp as ::sotu::Machine>::State),
}
impl State {
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn lit(state: <lamp::Lamp as ::sotu::Machine>::State) -> Self {
        Self::Lit(state)
    }
}
pub enum Superstate<'sub> {
    Lit(::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>>),
}
impl Superstate<'_> {
    pub fn lit() -> ::sotu::StateTarget<Room> {
        ::sotu::private::composite_target::<
            Room,
        >(
            State::Lit(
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
    pub fn lit_via(
        entry_point: <lamp::Lamp as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Room> {
        let (target, effect) = <lamp::Lamp as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<lamp::Lamp>(target);
        ::sotu::private::entry_target::<
            Room,
        >(
            State::Lit(leaf),
            1usize,
            __RoomEntries::Lit {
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
pub struct __RoomMounts;
#[doc(hidden)]
pub struct __RoomExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __RoomExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __RoomExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __RoomExits<Own, Inner> {
        __RoomExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __RoomExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __RoomExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __RoomExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__RoomExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __RoomExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __RoomExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__RoomExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __RoomInnerExits<Lit> {
    Lit(Lit),
}
#[automatically_derived]
impl<Lit: ::core::marker::Copy> ::core::marker::Copy for __RoomInnerExits<Lit> {}
#[automatically_derived]
impl<Lit: ::core::clone::Clone> ::core::clone::Clone for __RoomInnerExits<Lit> {
    #[inline]
    fn clone(&self) -> __RoomInnerExits<Lit> {
        match self {
            __RoomInnerExits::Lit(__self_0) => {
                __RoomInnerExits::Lit(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Lit: ::core::cmp::Eq> ::core::cmp::Eq for __RoomInnerExits<Lit> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Lit>;
    }
}
#[automatically_derived]
impl<Lit> ::core::marker::StructuralPartialEq for __RoomInnerExits<Lit> {}
#[automatically_derived]
impl<Lit: ::core::cmp::PartialEq> ::core::cmp::PartialEq for __RoomInnerExits<Lit> {
    #[inline]
    fn eq(&self, other: &__RoomInnerExits<Lit>) -> bool {
        match (self, other) {
            (__RoomInnerExits::Lit(__self_0), __RoomInnerExits::Lit(__arg1_0)) => {
                __self_0 == __arg1_0
            }
        }
    }
}
#[automatically_derived]
impl<Lit: ::core::hash::Hash> ::core::hash::Hash for __RoomInnerExits<Lit> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __RoomInnerExits::Lit(__self_0) => ::core::hash::Hash::hash(__self_0, state),
        }
    }
}
#[automatically_derived]
impl<Lit: ::core::fmt::Debug> ::core::fmt::Debug for __RoomInnerExits<Lit> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __RoomInnerExits::Lit(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(f, "Lit", &__self_0)
            }
        }
    }
}
#[doc(hidden)]
pub enum __RoomEntries<LitEffect, LitEntries> {
    __Empty,
    Lit {
        effect: ::core::option::Option<LitEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: LitEntries,
    },
}
#[automatically_derived]
impl<
    LitEffect: ::core::marker::Copy,
    LitEntries: ::core::marker::Copy,
> ::core::marker::Copy for __RoomEntries<LitEffect, LitEntries> {}
#[automatically_derived]
impl<
    LitEffect: ::core::clone::Clone,
    LitEntries: ::core::clone::Clone,
> ::core::clone::Clone for __RoomEntries<LitEffect, LitEntries> {
    #[inline]
    fn clone(&self) -> __RoomEntries<LitEffect, LitEntries> {
        match self {
            __RoomEntries::__Empty => __RoomEntries::__Empty,
            __RoomEntries::Lit {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __RoomEntries::Lit {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<LitEffect: ::core::cmp::Eq, LitEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __RoomEntries<LitEffect, LitEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<LitEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<LitEntries>;
    }
}
#[automatically_derived]
impl<LitEffect, LitEntries> ::core::marker::StructuralPartialEq
for __RoomEntries<LitEffect, LitEntries> {}
#[automatically_derived]
impl<
    LitEffect: ::core::cmp::PartialEq,
    LitEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __RoomEntries<LitEffect, LitEntries> {
    #[inline]
    fn eq(&self, other: &__RoomEntries<LitEffect, LitEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __RoomEntries::Lit {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __RoomEntries::Lit {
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
impl<LitEffect: ::core::hash::Hash, LitEntries: ::core::hash::Hash> ::core::hash::Hash
for __RoomEntries<LitEffect, LitEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __RoomEntries::Lit {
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
impl<LitEffect: ::core::fmt::Debug, LitEntries: ::core::fmt::Debug> ::core::fmt::Debug
for __RoomEntries<LitEffect, LitEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __RoomEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __RoomEntries::Lit {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Lit",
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
impl ::sotu::private::Mounts<Room> for __RoomMounts {
    type Exits = __RoomExits<
        <Room as ::sotu::Machine>::Effect,
        __RoomInnerExits<
            <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                lamp::Lamp,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Room as ::sotu::Machine>::Effect) -> Self::Exits {
        __RoomExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __RoomExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Room as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__RoomInnerExits::Lit(child_exits)) => {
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
                ::core::option::Option::Some(__RoomInnerExits::Lit(child_exits)) => {
                    <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        lamp::Lamp,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __RoomEntries<
        <lamp::Lamp as ::sotu::Machine>::Effect,
        <<lamp::Lamp as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            lamp::Lamp,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __RoomEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __RoomEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __RoomEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __RoomEntries::Lit { inner: current, .. },
                    __RoomEntries::Lit { inner: added_inner, .. },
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
            __RoomEntries::Lit {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __RoomEntries::Lit {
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
                    Room,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Room {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __RoomMounts;
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::lit())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Room> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Room> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Room
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type Event = ();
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
    ) {
        match &mut exits.inner {
            ::core::option::Option::Some(__RoomInnerExits::Lit(child_exits)) => {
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
                            {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                    submachine,
                                    child_exits,
                                    child_progress,
                                    &mut child_context,
                                )
                            };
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
        context: &mut u32,
    ) {
        match entries {
            __RoomEntries::Lit { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            lamp::Lamp,
                        >::get_mut(&mut self.lamp) {
                            ::core::option::Option::Some(submachine) => {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        lamp::Lamp,
                    >::get_mut(&mut self.lamp) {
                        ::core::option::Option::Some(submachine) => {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
            __RoomEntries::__Empty => {}
        }
    }
}
impl ::sotu::blocking::State<Room> for State
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut u32,
    ) -> ::sotu::Outcome<Room> {
        match self {
            State::Lit(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match self {
            State::Lit(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match self {
            State::Lit(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                            lamp::Lamp,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Lit(state) => {
                ::core::option::Option::Some(
                    Superstate::Lit(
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
            (State::Lit(first), State::Lit(second)) => {
                <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                    lamp::Lamp,
                >>::same_state(first, second)
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Lit(node) => {
                match Room::__project_into_lit(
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
        shared_storage: &mut Room,
        event: (),
        context: &mut u32,
    ) -> ::sotu::private::Dispatched<Room, ()> {
        match self {
            State::Lit(node) => {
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
                let visited = Room::__project_into_lit(
                    event,
                    |event| {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                                lamp::Lamp,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            lamp::Lamp,
                                            Room,
                                        >(
                                            target,
                                            State::Lit,
                                            1usize,
                                            |child_entries| __RoomEntries::Lit {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __RoomExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __RoomInnerExits::Lit(child_exits),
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
                                        exits: __RoomExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __RoomInnerExits::Lit(child_exits),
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
            (State::Lit(source), State::Lit(target)) => {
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
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match (self, target) {
            (State::Lit(source), State::Lit(target)) => {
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
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            match phase {
                                ::sotu::private::TransitionPhase::Before => {
                                    <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                }
                                ::sotu::private::TransitionPhase::After => {
                                    <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_transition(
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
                            let mut child_context = (sotu::event::unit_context)(context);
                            <<lamp::Lamp as ::sotu::Machine>::State as ::sotu::blocking::State<
                                lamp::Lamp,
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
impl<'sub> ::sotu::blocking::Superstate<Room> for Superstate<'sub>
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        context: &mut u32,
    ) -> ::sotu::Outcome<Room> {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
            Superstate::Lit(::sotu::SubmachineNode::Mount) => Room::lit(context),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    lamp::Lamp,
                >::fill_default(&mut shared_storage.lamp)
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    lamp::Lamp,
                >::release(&mut shared_storage.lamp)
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut u32,
    ) {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        if let ::core::option::Option::Some(effect) = <lamp::Lamp as ::sotu::Machine>::initial_effect() {
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::call_effect(
                                submachine,
                                &effect,
                                &mut child_context,
                            );
                        }
                    }
                }
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    lamp::Lamp,
                >::get_mut(&mut shared_storage.lamp) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            lamp::Lamp,
                        >>::__run_initial_effect(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Room>>::Entries {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    lamp::Lamp,
                >(<lamp::Lamp as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    lamp::Lamp,
                    Room,
                >(
                    child_entries,
                    |inner| __RoomEntries::Lit {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <lamp::Lamp as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    lamp::Lamp,
                    Room,
                >(
                    child_entries,
                    |inner| __RoomEntries::Lit {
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
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Lit(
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
                Superstate::Lit(::sotu::SubmachineNode::Mount),
                Superstate::Lit(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Lit(::sotu::SubmachineNode::Inner(first)),
                Superstate::Lit(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<lamp::Lamp>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Room) {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    lamp::Lamp,
                >::release(&mut shared_storage.lamp)
            }
            Superstate::Lit(::sotu::SubmachineNode::Inner(state)) => {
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
            Superstate::Lit(::sotu::SubmachineNode::Inner(node)) => {
                match Room::__project_into_lit(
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
        shared_storage: &mut Room,
        event: (),
        context: &mut u32,
    ) -> ::sotu::private::Dispatched<Room, ()> {
        match self {
            Superstate::Lit(::sotu::SubmachineNode::Inner(node)) => {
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
                let visited = Room::__project_into_lit(
                    event,
                    |event| {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <<lamp::Lamp as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                lamp::Lamp,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <lamp::Lamp as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            lamp::Lamp,
                                            Room,
                                        >(
                                            target,
                                            State::Lit,
                                            1usize,
                                            |child_entries| __RoomEntries::Lit {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __RoomExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __RoomInnerExits::Lit(child_exits),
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
                                        exits: __RoomExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __RoomInnerExits::Lit(child_exits),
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
                    Room,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Room {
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
impl ::sotu::private::BlockingSubmachine for Room {}
impl ::sotu::private::ExitPointlessSubmachine for Room {}
impl Room {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_lit<Visited>(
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
pub struct __RoomMountLit;
impl ::sotu::private::Mount<Room> for __RoomMountLit
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = lamp::Lamp;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Room) -> ::core::option::Option<&mut lamp::Lamp> {
        ::sotu::private::MountField::<lamp::Lamp>::get_mut(&mut shared_storage.lamp)
    }
    fn release(shared_storage: &mut Room) {
        ::sotu::private::MountField::<lamp::Lamp>::release(&mut shared_storage.lamp);
    }
    fn wrap_state(
        state: <lamp::Lamp as ::sotu::Machine>::State,
    ) -> <Room as ::sotu::Machine>::State {
        State::Lit(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, lamp::Lamp>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Room>
    where
        Room: 'sub,
        lamp::Lamp: 'sub,
    {
        Superstate::Lit(node)
    }
}
impl ::sotu::private::BlockingMount<Room> for __RoomMountLit
where
    lamp::Lamp: ::sotu::private::BlockingSubmachine,
    lamp::Lamp: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Room,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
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
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
        operation: O,
    ) -> O::Output {
        {
            let mut child_context = (sotu::event::unit_context)(context);
            operation.run(&mut child_context)
        }
    }
}
fn main() {
    let mut context = 0;
    let mut machine = Room::default().state_machine();
    machine.step(&mut context);
}
