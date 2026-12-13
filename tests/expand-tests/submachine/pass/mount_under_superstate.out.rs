use sotu::prelude::*;
mod fan {
    use sotu::prelude::*;
    pub struct Fan;
    #[automatically_derived]
    impl ::core::default::Default for Fan {
        #[inline]
        fn default() -> Fan {
            Fan {}
        }
    }
    impl Fan {
        fn slow() -> Outcome<Self> {
            Super
        }
        fn fast() -> Outcome<Self> {
            Super
        }
        fn spinning() -> Outcome<Self> {
            Handled
        }
    }
    pub enum State {
        Slow {},
        Fast {},
    }
    impl State {
        pub fn slow() -> Self {
            Self::Slow {}
        }
        pub fn fast() -> Self {
            Self::Fast {}
        }
    }
    pub enum Superstate {
        Spinning {},
    }
    impl ::sotu::Machine for Fan {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::slow())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Fan> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Fan> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Fan {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate where Self: 'sub;
    }
    impl ::sotu::blocking::State<Fan> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Fan> {
            match self {
                State::Slow {} => Fan::slow(),
                State::Fast {} => Fan::fast(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                State::Slow {} => ::core::option::Option::Some(Superstate::Spinning {}),
                State::Fast {} => ::core::option::Option::Some(Superstate::Spinning {}),
            }
        }
    }
    impl ::sotu::blocking::Superstate<Fan> for Superstate {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Fan,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Fan> {
            match self {
                Superstate::Spinning {} => Fan::spinning(),
            }
        }
        fn superstate(&mut self) -> ::core::option::Option<Superstate> {
            match self {
                Superstate::Spinning {} => ::core::option::Option::None,
            }
        }
        fn same_state(&self, other: &Superstate) -> bool {
            match (self, other) {
                (Superstate::Spinning { .. }, Superstate::Spinning { .. }) => true,
            }
        }
    }
    impl ::sotu::private::Submachine for Fan {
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
    impl ::sotu::private::BlockingSubmachine for Fan {}
    impl ::sotu::private::ExitPointlessSubmachine for Fan {}
}
pub struct Room {
    fan: fan::Fan,
}
#[automatically_derived]
impl ::core::default::Default for Room {
    #[inline]
    fn default() -> Room {
        Room {
            fan: ::core::default::Default::default(),
        }
    }
}
impl Room {
    fn lit() -> Outcome<Self> {
        Super
    }
    /// The fan keeps its storage between activations.
    fn cool() -> Outcome<Self> {
        LocalTransition(State::cooling(fan::State::fast()).into(), ())
    }
    fn powered() -> Outcome<Self> {
        LocalTransition(State::lit().into(), ())
    }
}
pub enum State {
    Lit {},
    /// The fan keeps its storage between activations.
    Cooling(<fan::Fan as ::sotu::Machine>::State),
}
impl State {
    pub fn lit() -> Self {
        Self::Lit {}
    }
    /// The fan keeps its storage between activations.
    ///
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn cooling(state: <fan::Fan as ::sotu::Machine>::State) -> Self {
        Self::Cooling(state)
    }
}
pub enum Superstate<'sub> {
    Powered {},
    /// The fan keeps its storage between activations.
    Cooling(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, fan::Fan>>,
    ),
}
impl Superstate<'_> {
    pub fn cooling() -> ::sotu::StateTarget<Room> {
        ::sotu::private::composite_target::<
            Room,
        >(
            State::Cooling(
                ::sotu::StateTarget::into_leaf(<fan::Fan as ::sotu::Machine>::initial()),
            ),
            2usize,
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
    pub fn cooling_via(
        entry_point: <fan::Fan as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Room> {
        let (target, effect) = <fan::Fan as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<fan::Fan>(target);
        ::sotu::private::entry_target::<
            Room,
        >(
            State::Cooling(leaf),
            2usize,
            __RoomEntries::Cooling {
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
pub enum __RoomInnerExits<Cooling> {
    Cooling(Cooling),
}
#[automatically_derived]
impl<Cooling: ::core::marker::Copy> ::core::marker::Copy for __RoomInnerExits<Cooling> {}
#[automatically_derived]
impl<Cooling: ::core::clone::Clone> ::core::clone::Clone for __RoomInnerExits<Cooling> {
    #[inline]
    fn clone(&self) -> __RoomInnerExits<Cooling> {
        match self {
            __RoomInnerExits::Cooling(__self_0) => {
                __RoomInnerExits::Cooling(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Cooling: ::core::cmp::Eq> ::core::cmp::Eq for __RoomInnerExits<Cooling> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Cooling>;
    }
}
#[automatically_derived]
impl<Cooling> ::core::marker::StructuralPartialEq for __RoomInnerExits<Cooling> {}
#[automatically_derived]
impl<Cooling: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __RoomInnerExits<Cooling> {
    #[inline]
    fn eq(&self, other: &__RoomInnerExits<Cooling>) -> bool {
        match (self, other) {
            (
                __RoomInnerExits::Cooling(__self_0),
                __RoomInnerExits::Cooling(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Cooling: ::core::hash::Hash> ::core::hash::Hash for __RoomInnerExits<Cooling> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __RoomInnerExits::Cooling(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Cooling: ::core::fmt::Debug> ::core::fmt::Debug for __RoomInnerExits<Cooling> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __RoomInnerExits::Cooling(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Cooling",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __RoomEntries<CoolingEffect, CoolingEntries> {
    __Empty,
    Cooling {
        effect: ::core::option::Option<CoolingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: CoolingEntries,
    },
}
#[automatically_derived]
impl<
    CoolingEffect: ::core::marker::Copy,
    CoolingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __RoomEntries<CoolingEffect, CoolingEntries> {}
#[automatically_derived]
impl<
    CoolingEffect: ::core::clone::Clone,
    CoolingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __RoomEntries<CoolingEffect, CoolingEntries> {
    #[inline]
    fn clone(&self) -> __RoomEntries<CoolingEffect, CoolingEntries> {
        match self {
            __RoomEntries::__Empty => __RoomEntries::__Empty,
            __RoomEntries::Cooling {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __RoomEntries::Cooling {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<CoolingEffect: ::core::cmp::Eq, CoolingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __RoomEntries<CoolingEffect, CoolingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<CoolingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<CoolingEntries>;
    }
}
#[automatically_derived]
impl<CoolingEffect, CoolingEntries> ::core::marker::StructuralPartialEq
for __RoomEntries<CoolingEffect, CoolingEntries> {}
#[automatically_derived]
impl<
    CoolingEffect: ::core::cmp::PartialEq,
    CoolingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __RoomEntries<CoolingEffect, CoolingEntries> {
    #[inline]
    fn eq(&self, other: &__RoomEntries<CoolingEffect, CoolingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __RoomEntries::Cooling {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __RoomEntries::Cooling {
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
    CoolingEffect: ::core::hash::Hash,
    CoolingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __RoomEntries<CoolingEffect, CoolingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __RoomEntries::Cooling {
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
    CoolingEffect: ::core::fmt::Debug,
    CoolingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __RoomEntries<CoolingEffect, CoolingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __RoomEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __RoomEntries::Cooling {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Cooling",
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
            <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                fan::Fan,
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
            ::core::option::Option::Some(__RoomInnerExits::Cooling(child_exits)) => {
                progress.active_depth >= 2usize
                    && <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        fan::Fan,
                    >>::has_due_exit(
                        child_exits,
                        ::sotu::private::ExitProgress {
                            active_depth: progress.active_depth.saturating_sub(2usize),
                            boundary_depth: progress
                                .boundary_depth
                                .saturating_sub(2usize),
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
                ::core::option::Option::Some(__RoomInnerExits::Cooling(child_exits)) => {
                    <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        fan::Fan,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __RoomEntries<
        <fan::Fan as ::sotu::Machine>::Effect,
        <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            fan::Fan,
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
                    __RoomEntries::Cooling { inner: current, .. },
                    __RoomEntries::Cooling { inner: added_inner, .. },
                ) => {
                    <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        fan::Fan,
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
            __RoomEntries::Cooling {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 2usize => ::sotu::private::EntryStep::EntryEffect,
            __RoomEntries::Cooling {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 2usize => {
                <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    fan::Fan,
                >>::entry_step(
                    inner,
                    depth - 2usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(2usize)),
                    leaf_depth - 2usize,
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
        ::core::convert::Into::into(State::cooling(fan::State::slow()))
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
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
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
            ::core::option::Option::Some(__RoomInnerExits::Cooling(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(2usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(2usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 2usize
                    && <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        fan::Fan,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        fan::Fan,
                    >::get_mut(&mut self.fan) {
                        ::core::option::Option::Some(submachine) => {
                            <fan::Fan as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<fan::Fan as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                fan::Fan,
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
            __RoomEntries::Cooling { effect: effect_slot, inner: inner, .. } => {
                if depth == 2usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            fan::Fan,
                        >::get_mut(&mut self.fan) {
                            ::core::option::Option::Some(submachine) => {
                                <fan::Fan as ::sotu::blocking::IntoStateMachine>::call_effect(
                                    submachine,
                                    effect,
                                    context,
                                )
                            }
                            ::core::option::Option::None => {}
                        };
                        *effect_slot = ::core::option::Option::None;
                    }
                } else if depth > 2usize {
                    match ::sotu::private::MountField::<
                        fan::Fan,
                    >::get_mut(&mut self.fan) {
                        ::core::option::Option::Some(submachine) => {
                            <fan::Fan as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
                                submachine,
                                inner,
                                depth - 2usize,
                                context,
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
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Room> {
        match self {
            State::Lit {} => Room::lit(),
            State::Cooling(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match self {
            State::Lit { .. } => {}
            State::Cooling(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                        fan::Fan,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match self {
            State::Lit { .. } => {}
            State::Cooling(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                        fan::Fan,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Lit {} => ::core::option::Option::Some(Superstate::Powered {}),
            State::Cooling(state) => {
                ::core::option::Option::Some(
                    Superstate::Cooling(
                        match <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                            fan::Fan,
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
            (State::Lit { .. }, State::Lit { .. }) => true,
            (State::Cooling(first), State::Cooling(second)) => {
                <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                    fan::Fan,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Cooling(node) => {
                match Room::__project_into_cooling(
                    event,
                    |event| {
                        <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                            fan::Fan,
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
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Room, ()> {
        match self {
            State::Cooling(node) => {
                let mount_offset = <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    fan::Fan,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Room::__project_into_cooling(
                    event,
                    |event| {
                        <fan::Fan as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                            fan::Fan,
                        >>::__dispatch(node, submachine, event, context);
                        <fan::Fan as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            fan::Fan,
                                            Room,
                                        >(
                                            target,
                                            State::Cooling,
                                            2usize,
                                            |child_entries| __RoomEntries::Cooling {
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
                                                __RoomInnerExits::Cooling(child_exits),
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
                                                __RoomInnerExits::Cooling(child_exits),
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
                    Room,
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
            (State::Cooling(source), State::Cooling(target)) => {
                if exit_levels
                    <= <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        fan::Fan,
                    >>::depth(source)
                {
                    1
                        + <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                            fan::Fan,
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
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match (self, target) {
            (State::Cooling(source), State::Cooling(target)) => {
                if exit_levels
                    > <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        fan::Fan,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <fan::Fan as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <fan::Fan as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<fan::Fan as ::sotu::Machine>::State as ::sotu::blocking::State<
                            fan::Fan,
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
impl<'sub> ::sotu::blocking::Superstate<Room> for Superstate<'sub>
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Room,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Room> {
        match self {
            Superstate::Powered {} => Room::powered(),
            Superstate::Cooling(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => Room::cool(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match self {
            Superstate::Powered { .. } => {}
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    fan::Fan,
                >::fill_default(&mut shared_storage.fan)
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        fan::Fan,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match self {
            Superstate::Powered { .. } => {}
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<fan::Fan>::release(&mut shared_storage.fan)
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        fan::Fan,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Room,
        context: &mut (),
    ) {
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    if let ::core::option::Option::Some(effect) = <fan::Fan as ::sotu::Machine>::initial_effect() {
                        <fan::Fan as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        fan::Fan,
                    >>::__run_initial_effect(state, submachine, context);
                }
            }
            _ => {
                if let ::core::option::Option::Some(effect) = <Self as ::sotu::blocking::Superstate<
                    Room,
                >>::initial_effect(self) {
                    <Room as ::sotu::blocking::IntoStateMachine>::call_effect(
                        shared_storage,
                        &effect,
                        context,
                    );
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<Room>>::Entries {
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    fan::Fan,
                >(<fan::Fan as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    fan::Fan,
                    Room,
                >(
                    child_entries,
                    |inner| __RoomEntries::Cooling {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <fan::Fan as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    fan::Fan,
                    Room,
                >(
                    child_entries,
                    |inner| __RoomEntries::Cooling {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            _ => {
                <<Room as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    Room,
                >>::no_entries()
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            Superstate::Powered {} => ::core::option::Option::None,
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::Some(Superstate::Powered {})
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Cooling(
                        match <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            fan::Fan,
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
            (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
            (
                Superstate::Cooling(::sotu::SubmachineNode::Mount),
                Superstate::Cooling(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Cooling(::sotu::SubmachineNode::Inner(first)),
                Superstate::Cooling(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<fan::Fan>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Room) {
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<fan::Fan>::release(&mut shared_storage.fan)
            }
            Superstate::Cooling(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) {
                    <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        fan::Fan,
                    >>::__leave_silently(state, submachine);
                }
            }
            _ => {}
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Inner(node)) => {
                match Room::__project_into_cooling(
                    event,
                    |event| {
                        <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            fan::Fan,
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
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Room, ()> {
        match self {
            Superstate::Cooling(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<fan::Fan>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    fan::Fan,
                >::get_mut(&mut shared_storage.fan) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Room::__project_into_cooling(
                    event,
                    |event| {
                        <fan::Fan as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<fan::Fan as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            fan::Fan,
                        >>::__dispatch(node, submachine, event, context);
                        <fan::Fan as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            fan::Fan,
                                            Room,
                                        >(
                                            target,
                                            State::Cooling,
                                            2usize,
                                            |child_entries| __RoomEntries::Cooling {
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
                                                __RoomInnerExits::Cooling(child_exits),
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
                                                __RoomInnerExits::Cooling(child_exits),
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
    fn __project_into_cooling<Visited>(
        event: (),
        visit: impl ::core::ops::FnOnce(
            <fan::Fan as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <fan::Fan as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, ()), ()> {
        match <<fan::Fan as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<fan::Fan as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        (),
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
#[doc(hidden)]
pub struct __RoomMountCooling;
impl ::sotu::private::Mount<Room> for __RoomMountCooling
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = fan::Fan;
    const DEPTH: usize = 2usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Room) -> ::core::option::Option<&mut fan::Fan> {
        ::sotu::private::MountField::<fan::Fan>::get_mut(&mut shared_storage.fan)
    }
    fn release(shared_storage: &mut Room) {
        ::sotu::private::MountField::<fan::Fan>::release(&mut shared_storage.fan);
    }
    fn wrap_state(
        state: <fan::Fan as ::sotu::Machine>::State,
    ) -> <Room as ::sotu::Machine>::State {
        State::Cooling(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, fan::Fan>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Room>
    where
        Room: 'sub,
        fan::Fan: 'sub,
    {
        Superstate::Cooling(node)
    }
}
impl ::sotu::private::BlockingMount<Room> for __RoomMountCooling
where
    fan::Fan: ::sotu::private::BlockingSubmachine,
    fan::Fan: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Room,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
    ) {
        ::sotu::private::DefaultInstance::<
            fan::Fan,
        >::fill_default(&mut shared_storage.fan);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Room>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Room::default().state_machine();
    machine.step(&mut ());
}
