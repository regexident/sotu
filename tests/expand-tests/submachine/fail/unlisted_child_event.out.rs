use sotu::prelude::*;
mod bell {
    use sotu::prelude::*;
    pub struct Bell;
    #[automatically_derived]
    impl ::core::default::Default for Bell {
        #[inline]
        fn default() -> Bell {
            Bell {}
        }
    }
    pub struct Ring;
    pub enum Event {
        Ring(Ring),
    }
    impl ::core::convert::From<Ring> for Event {
        fn from(value: Ring) -> Self {
            Self::Ring(value)
        }
    }
    impl ::sotu::event::Variant<Ring> for Event {
        fn from_variant(value: Ring) -> Self {
            Self::Ring(value)
        }
        fn into_variant(self) -> ::core::result::Result<Ring, Self> {
            match self {
                Self::Ring(value) => ::core::result::Result::Ok(value),
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Ring> {
            match self {
                Self::Ring(value) => ::core::option::Option::Some(value),
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Ring>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Ring>>::as_variant_ref(parent)
                .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
            let parent = match <SotuParentEvent as ::sotu::event::Variant<
                Ring,
            >>::into_variant(parent) {
                ::core::result::Result::Ok(value) => {
                    return ::core::result::Result::Ok(Self::Ring(value));
                }
                ::core::result::Result::Err(parent) => parent,
            };
            ::core::result::Result::Err(parent)
        }
        fn embed(self) -> SotuParentEvent {
            match self {
                Self::Ring(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Ring,
                    >>::from_variant(value)
                }
            }
        }
    }
    impl Bell {
        fn silent(event: &Event) -> Outcome<Self> {
            match event {
                Event::Ring(_) => Handled,
            }
        }
    }
    pub enum State {
        Silent {},
    }
    impl State {
        pub fn silent() -> Self {
            Self::Silent {}
        }
    }
    impl ::sotu::Machine for Bell {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::silent())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Bell> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Bell> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Bell {
        type Event = Event;
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Bell> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Bell,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Bell> {
            match self {
                State::Silent {} => Bell::silent(event),
            }
        }
    }
    impl ::sotu::private::Submachine for Bell {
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
    impl ::sotu::private::BlockingSubmachine for Bell {}
    impl ::sotu::private::ExitPointlessSubmachine for Bell {}
}
pub struct Enter;
pub enum Event {
    Enter(Enter),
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
        }
    }
    fn as_variant_ref(&self) -> ::core::option::Option<&Enter> {
        match self {
            Self::Enter(value) => ::core::option::Option::Some(value),
        }
    }
}
impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
where
    SotuParentEvent: ::sotu::event::Variant<Enter>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Enter>>::as_variant_ref(parent)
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
        ::core::result::Result::Err(parent)
    }
    fn embed(self) -> SotuParentEvent {
        match self {
            Self::Enter(value) => {
                <SotuParentEvent as ::sotu::event::Variant<Enter>>::from_variant(value)
            }
        }
    }
}
pub struct House {
    bell: Option<bell::Bell>,
}
#[automatically_derived]
impl ::core::default::Default for House {
    #[inline]
    fn default() -> House {
        House {
            bell: ::core::default::Default::default(),
        }
    }
}
impl House {
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Enter(_) => Transition(Superstate::ringing().into(), ()),
        }
    }
    fn ringing() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Idle {},
    Ringing(<bell::Bell as ::sotu::Machine>::State),
}
impl State {
    pub fn idle() -> Self {
        Self::Idle {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn ringing(state: <bell::Bell as ::sotu::Machine>::State) -> Self {
        Self::Ringing(state)
    }
}
pub enum Superstate<'sub> {
    Ringing(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, bell::Bell>>,
    ),
}
impl Superstate<'_> {
    pub fn ringing() -> ::sotu::StateTarget<House> {
        ::sotu::private::composite_target::<
            House,
        >(
            State::Ringing(
                ::sotu::StateTarget::into_leaf(
                    <bell::Bell as ::sotu::Machine>::initial(),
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
    pub fn ringing_via(
        entry_point: <bell::Bell as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<House> {
        let (target, effect) = <bell::Bell as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<bell::Bell>(target);
        ::sotu::private::entry_target::<
            House,
        >(
            State::Ringing(leaf),
            1usize,
            __HouseEntries::Ringing {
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
pub enum __HouseInnerExits<Ringing> {
    Ringing(Ringing),
}
#[automatically_derived]
impl<Ringing: ::core::marker::Copy> ::core::marker::Copy for __HouseInnerExits<Ringing> {}
#[automatically_derived]
impl<Ringing: ::core::clone::Clone> ::core::clone::Clone for __HouseInnerExits<Ringing> {
    #[inline]
    fn clone(&self) -> __HouseInnerExits<Ringing> {
        match self {
            __HouseInnerExits::Ringing(__self_0) => {
                __HouseInnerExits::Ringing(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Ringing: ::core::cmp::Eq> ::core::cmp::Eq for __HouseInnerExits<Ringing> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Ringing>;
    }
}
#[automatically_derived]
impl<Ringing> ::core::marker::StructuralPartialEq for __HouseInnerExits<Ringing> {}
#[automatically_derived]
impl<Ringing: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __HouseInnerExits<Ringing> {
    #[inline]
    fn eq(&self, other: &__HouseInnerExits<Ringing>) -> bool {
        match (self, other) {
            (
                __HouseInnerExits::Ringing(__self_0),
                __HouseInnerExits::Ringing(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Ringing: ::core::hash::Hash> ::core::hash::Hash for __HouseInnerExits<Ringing> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __HouseInnerExits::Ringing(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Ringing: ::core::fmt::Debug> ::core::fmt::Debug for __HouseInnerExits<Ringing> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HouseInnerExits::Ringing(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Ringing",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __HouseEntries<RingingEffect, RingingEntries> {
    __Empty,
    Ringing {
        effect: ::core::option::Option<RingingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: RingingEntries,
    },
}
#[automatically_derived]
impl<
    RingingEffect: ::core::marker::Copy,
    RingingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __HouseEntries<RingingEffect, RingingEntries> {}
#[automatically_derived]
impl<
    RingingEffect: ::core::clone::Clone,
    RingingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __HouseEntries<RingingEffect, RingingEntries> {
    #[inline]
    fn clone(&self) -> __HouseEntries<RingingEffect, RingingEntries> {
        match self {
            __HouseEntries::__Empty => __HouseEntries::__Empty,
            __HouseEntries::Ringing {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __HouseEntries::Ringing {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<RingingEffect: ::core::cmp::Eq, RingingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __HouseEntries<RingingEffect, RingingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<RingingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<RingingEntries>;
    }
}
#[automatically_derived]
impl<RingingEffect, RingingEntries> ::core::marker::StructuralPartialEq
for __HouseEntries<RingingEffect, RingingEntries> {}
#[automatically_derived]
impl<
    RingingEffect: ::core::cmp::PartialEq,
    RingingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __HouseEntries<RingingEffect, RingingEntries> {
    #[inline]
    fn eq(&self, other: &__HouseEntries<RingingEffect, RingingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __HouseEntries::Ringing {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __HouseEntries::Ringing {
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
    RingingEffect: ::core::hash::Hash,
    RingingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __HouseEntries<RingingEffect, RingingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __HouseEntries::Ringing {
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
    RingingEffect: ::core::fmt::Debug,
    RingingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __HouseEntries<RingingEffect, RingingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __HouseEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __HouseEntries::Ringing {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Ringing",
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
            <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                bell::Bell,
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
            ::core::option::Option::Some(__HouseInnerExits::Ringing(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        bell::Bell,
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
                ::core::option::Option::Some(__HouseInnerExits::Ringing(child_exits)) => {
                    <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        bell::Bell,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __HouseEntries<
        <bell::Bell as ::sotu::Machine>::Effect,
        <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            bell::Bell,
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
                    __HouseEntries::Ringing { inner: current, .. },
                    __HouseEntries::Ringing { inner: added_inner, .. },
                ) => {
                    <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        bell::Bell,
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
            __HouseEntries::Ringing {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __HouseEntries::Ringing {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    bell::Bell,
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
        ::core::convert::Into::into(State::idle())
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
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
            ::core::option::Option::Some(__HouseInnerExits::Ringing(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(1usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 1usize
                    && <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        bell::Bell,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        bell::Bell,
                    >::get_mut(&mut self.bell) {
                        ::core::option::Option::Some(submachine) => {
                            <bell::Bell as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<bell::Bell as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                bell::Bell,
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
            __HouseEntries::Ringing { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            bell::Bell,
                        >::get_mut(&mut self.bell) {
                            ::core::option::Option::Some(submachine) => {
                                <bell::Bell as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        bell::Bell,
                    >::get_mut(&mut self.bell) {
                        ::core::option::Option::Some(submachine) => {
                            <bell::Bell as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            State::Idle {} => House::idle(event),
            State::Ringing(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        match self {
            State::Idle { .. } => {}
            State::Ringing(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                        bell::Bell,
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
            State::Idle { .. } => {}
            State::Ringing(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                        bell::Bell,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Idle {} => ::core::option::Option::None,
            State::Ringing(state) => {
                ::core::option::Option::Some(
                    Superstate::Ringing(
                        match <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                            bell::Bell,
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
            (State::Idle { .. }, State::Idle { .. }) => true,
            (State::Ringing(first), State::Ringing(second)) => {
                <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                    bell::Bell,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            State::Ringing(node) => {
                match House::__project_into_ringing(
                    event,
                    |event| {
                        <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                            bell::Bell,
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
            State::Ringing(node) => {
                let mount_offset = <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    bell::Bell,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = House::__project_into_ringing(
                    event,
                    |event| {
                        <bell::Bell as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                            bell::Bell,
                        >>::__dispatch(node, submachine, event, context);
                        <bell::Bell as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            bell::Bell,
                                            House,
                                        >(
                                            target,
                                            State::Ringing,
                                            1usize,
                                            |child_entries| __HouseEntries::Ringing {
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
                                                __HouseInnerExits::Ringing(child_exits),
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
                                                __HouseInnerExits::Ringing(child_exits),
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
            (State::Ringing(source), State::Ringing(target)) => {
                if exit_levels
                    <= <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        bell::Bell,
                    >>::depth(source)
                {
                    1
                        + <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                            bell::Bell,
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
            (State::Ringing(source), State::Ringing(target)) => {
                if exit_levels
                    > <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        bell::Bell,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <bell::Bell as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <bell::Bell as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<bell::Bell as ::sotu::Machine>::State as ::sotu::blocking::State<
                            bell::Bell,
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
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut House,
        _event: &Event,
        _context: &mut (),
    ) -> ::sotu::Outcome<House> {
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => House::ringing(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut House,
        context: &mut (),
    ) {
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    bell::Bell,
                >::fill_default(&mut shared_storage.bell)
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        bell::Bell,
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
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    bell::Bell,
                >::release(&mut shared_storage.bell)
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        bell::Bell,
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
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    if let ::core::option::Option::Some(effect) = <bell::Bell as ::sotu::Machine>::initial_effect() {
                        <bell::Bell as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        bell::Bell,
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
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    bell::Bell,
                >(<bell::Bell as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    bell::Bell,
                    House,
                >(
                    child_entries,
                    |inner| __HouseEntries::Ringing {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <bell::Bell as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    bell::Bell,
                    House,
                >(
                    child_entries,
                    |inner| __HouseEntries::Ringing {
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
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Ringing(
                        match <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            bell::Bell,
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
                Superstate::Ringing(::sotu::SubmachineNode::Mount),
                Superstate::Ringing(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Ringing(::sotu::SubmachineNode::Inner(first)),
                Superstate::Ringing(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<bell::Bell>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut House) {
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    bell::Bell,
                >::release(&mut shared_storage.bell)
            }
            Superstate::Ringing(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) {
                    <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        bell::Bell,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            Superstate::Ringing(::sotu::SubmachineNode::Inner(node)) => {
                match House::__project_into_ringing(
                    event,
                    |event| {
                        <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            bell::Bell,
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
            Superstate::Ringing(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<bell::Bell>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    bell::Bell,
                >::get_mut(&mut shared_storage.bell) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = House::__project_into_ringing(
                    event,
                    |event| {
                        <bell::Bell as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<bell::Bell as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            bell::Bell,
                        >>::__dispatch(node, submachine, event, context);
                        <bell::Bell as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            bell::Bell,
                                            House,
                                        >(
                                            target,
                                            State::Ringing,
                                            1usize,
                                            |child_entries| __HouseEntries::Ringing {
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
                                                __HouseInnerExits::Ringing(child_exits),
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
                                                __HouseInnerExits::Ringing(child_exits),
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
    fn __project_into_ringing<Visited>(
        event: Event,
        visit: impl ::core::ops::FnOnce(
            <bell::Bell as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <bell::Bell as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, Event), Event> {
        match <<bell::Bell as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            Event,
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<bell::Bell as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        Event,
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
#[doc(hidden)]
pub struct __HouseMountRinging;
impl ::sotu::private::Mount<House> for __HouseMountRinging
where
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = bell::Bell;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut House) -> ::core::option::Option<&mut bell::Bell> {
        ::sotu::private::MountField::<bell::Bell>::get_mut(&mut shared_storage.bell)
    }
    fn release(shared_storage: &mut House) {
        ::sotu::private::MountField::<bell::Bell>::release(&mut shared_storage.bell);
    }
    fn wrap_state(
        state: <bell::Bell as ::sotu::Machine>::State,
    ) -> <House as ::sotu::Machine>::State {
        State::Ringing(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, bell::Bell>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, House>
    where
        House: 'sub,
        bell::Bell: 'sub,
    {
        Superstate::Ringing(node)
    }
}
impl ::sotu::private::BlockingMount<House> for __HouseMountRinging
where
    bell::Bell: ::sotu::private::BlockingSubmachine,
    bell::Bell: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut House,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, House>,
    ) {
        ::sotu::private::DefaultInstance::<
            bell::Bell,
        >::fill_default(&mut shared_storage.bell);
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
fn main() {}
