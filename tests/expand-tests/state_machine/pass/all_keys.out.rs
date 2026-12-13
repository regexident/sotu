use sotu::prelude::*;
mod door {
    use sotu::prelude::*;
    pub struct Door {
        pub openings: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Door {
        #[inline]
        fn default() -> Door {
            Door {
                openings: ::core::default::Default::default(),
            }
        }
    }
    pub struct Close;
    pub enum Event {
        Close(Close),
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
            }
        }
        fn as_variant_ref(&self) -> ::core::option::Option<&Close> {
            match self {
                Self::Close(value) => ::core::option::Option::Some(value),
            }
        }
    }
    impl<SotuParentEvent> ::sotu::event::SubEvent<SotuParentEvent> for Event
    where
        SotuParentEvent: ::sotu::event::Variant<Close>,
    {
        fn accepts(parent: &SotuParentEvent) -> bool {
            <SotuParentEvent as ::sotu::event::Variant<Close>>::as_variant_ref(parent)
                .is_some()
        }
        fn project(
            parent: SotuParentEvent,
        ) -> ::core::result::Result<Self, SotuParentEvent> {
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
                Self::Close(value) => {
                    <SotuParentEvent as ::sotu::event::Variant<
                        Close,
                    >>::from_variant(value)
                }
            }
        }
    }
    pub enum DoorExit {
        Closed,
    }
    impl Door {
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
            }
        }
    }
    pub enum State {
        Opened {},
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for State {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "Opened")
        }
    }
    impl State {
        pub fn opened() -> Self {
            Self::Opened {}
        }
    }
    impl ::sotu::Machine for Door {
        type State = State;
        type ExitPoint = DoorExit;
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
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Door> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Door,
            event: &Event,
            _context: &mut (),
        ) -> ::sotu::Outcome<Door> {
            match self {
                State::Opened {} => Door::opened(event),
            }
        }
    }
    impl ::sotu::private::Submachine for Door {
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
    impl ::sotu::private::BlockingSubmachine for Door {}
}
pub struct Sink<'ctx, 'data> {
    pub output: &'ctx mut Vec<&'data str>,
}
pub struct Start;
pub enum Event {
    Start(Start),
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
    SotuParentEvent: ::sotu::event::Variant<door::Close>,
{
    fn accepts(parent: &SotuParentEvent) -> bool {
        <SotuParentEvent as ::sotu::event::Variant<Start>>::as_variant_ref(parent)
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
            Self::Close(value) => {
                <SotuParentEvent as ::sotu::event::Variant<
                    door::Close,
                >>::from_variant(value)
            }
        }
    }
}
pub enum Done {
    Washed,
}
pub(crate) struct Washer {
    door: Option<door::Door>,
}
#[automatically_derived]
impl ::core::default::Default for Washer {
    #[inline]
    fn default() -> Washer {
        Washer {
            door: ::core::default::Default::default(),
        }
    }
}
impl Washer {
    fn before_dispatch(
        &mut self,
        _node: StateOrSuperstate<'_, Mode, Group<'_>>,
        _input: &Event,
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("before dispatch");
    }
    fn after_dispatch(
        &mut self,
        _node: StateOrSuperstate<'_, Mode, Group<'_>>,
        _input: &Event,
    ) {}
    fn before_transition(
        &mut self,
        _source: &Mode,
        _target: &Mode,
        sink: &mut Sink<'_, '_>,
    ) {
        sink.output.push("before transition");
    }
    fn after_transition(&mut self, _source: &Mode, _target: &Mode) {}
    fn idle(input: &Event) -> Outcome<Self> {
        match input {
            Event::Start(_) => Transition(Group::loading().into(), ()),
            Event::Close(_) => Handled,
        }
    }
    fn loading(child: &mut door::Door, input: &Event) -> Outcome<Self> {
        match input {
            Event::Start(_) if child.openings > 0 => Handled,
            _ => Super,
        }
    }
    fn door_exited(
        child: &mut door::Door,
        reason: door::DoorExit,
        sink: &mut Sink<'_, '_>,
    ) -> Outcome<Self> {
        sink.output.push("door exited");
        match reason {
            door::DoorExit::Closed if child.openings > 0 => {
                Transition(Mode::idle().into(), ())
            }
            door::DoorExit::Closed => Transition(Target::ExitPoint(Done::Washed), ()),
        }
    }
}
pub(crate) enum Mode {
    Idle {},
    Loading(<door::Door as ::sotu::Machine>::State),
}
#[automatically_derived]
impl ::core::fmt::Debug for Mode {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Mode::Idle {} => ::core::fmt::Formatter::write_str(f, "Idle"),
            Mode::Loading(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Loading",
                    &__self_0,
                )
            }
        }
    }
}
impl Mode {
    pub(crate) fn idle() -> Self {
        Self::Idle {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub(crate) fn loading(state: <door::Door as ::sotu::Machine>::State) -> Self {
        Self::Loading(state)
    }
}
pub(crate) enum Group<'sub> {
    Loading(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, door::Door>>,
    ),
}
#[automatically_derived]
impl<'sub> ::core::fmt::Debug for Group<'sub> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Group::Loading(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Loading",
                    &__self_0,
                )
            }
        }
    }
}
impl Group<'_> {
    pub(crate) fn loading() -> ::sotu::StateTarget<Washer> {
        ::sotu::private::composite_target::<
            Washer,
        >(
            Mode::Loading(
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
    pub(crate) fn loading_via(
        entry_point: <door::Door as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Washer> {
        let (target, effect) = <door::Door as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<door::Door>(target);
        ::sotu::private::entry_target::<
            Washer,
        >(
            Mode::Loading(leaf),
            1usize,
            __WasherEntries::Loading {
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
pub(crate) struct __WasherMounts;
#[doc(hidden)]
pub(crate) struct __WasherExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __WasherExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __WasherExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __WasherExits<Own, Inner> {
        __WasherExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __WasherExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __WasherExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __WasherExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__WasherExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __WasherExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __WasherExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__WasherExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub(crate) enum __WasherInnerExits<Loading> {
    Loading(Loading),
}
#[automatically_derived]
impl<Loading: ::core::marker::Copy> ::core::marker::Copy
for __WasherInnerExits<Loading> {}
#[automatically_derived]
impl<Loading: ::core::clone::Clone> ::core::clone::Clone
for __WasherInnerExits<Loading> {
    #[inline]
    fn clone(&self) -> __WasherInnerExits<Loading> {
        match self {
            __WasherInnerExits::Loading(__self_0) => {
                __WasherInnerExits::Loading(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::cmp::Eq> ::core::cmp::Eq for __WasherInnerExits<Loading> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Loading>;
    }
}
#[automatically_derived]
impl<Loading> ::core::marker::StructuralPartialEq for __WasherInnerExits<Loading> {}
#[automatically_derived]
impl<Loading: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __WasherInnerExits<Loading> {
    #[inline]
    fn eq(&self, other: &__WasherInnerExits<Loading>) -> bool {
        match (self, other) {
            (
                __WasherInnerExits::Loading(__self_0),
                __WasherInnerExits::Loading(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::hash::Hash> ::core::hash::Hash for __WasherInnerExits<Loading> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __WasherInnerExits::Loading(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Loading: ::core::fmt::Debug> ::core::fmt::Debug for __WasherInnerExits<Loading> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __WasherInnerExits::Loading(__self_0) => {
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
pub enum __WasherEntries<LoadingEffect, LoadingEntries> {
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
> ::core::marker::Copy for __WasherEntries<LoadingEffect, LoadingEntries> {}
#[automatically_derived]
impl<
    LoadingEffect: ::core::clone::Clone,
    LoadingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __WasherEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn clone(&self) -> __WasherEntries<LoadingEffect, LoadingEntries> {
        match self {
            __WasherEntries::__Empty => __WasherEntries::__Empty,
            __WasherEntries::Loading {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __WasherEntries::Loading {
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
for __WasherEntries<LoadingEffect, LoadingEntries> {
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
for __WasherEntries<LoadingEffect, LoadingEntries> {}
#[automatically_derived]
impl<
    LoadingEffect: ::core::cmp::PartialEq,
    LoadingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __WasherEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn eq(&self, other: &__WasherEntries<LoadingEffect, LoadingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __WasherEntries::Loading {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __WasherEntries::Loading {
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
> ::core::hash::Hash for __WasherEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __WasherEntries::Loading {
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
> ::core::fmt::Debug for __WasherEntries<LoadingEffect, LoadingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __WasherEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __WasherEntries::Loading {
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
impl ::sotu::private::Mounts<Washer> for __WasherMounts {
    type Exits = __WasherExits<
        <Washer as ::sotu::Machine>::Effect,
        __WasherInnerExits<
            <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                door::Door,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Washer as ::sotu::Machine>::Effect) -> Self::Exits {
        __WasherExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __WasherExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Washer as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__WasherInnerExits::Loading(child_exits)) => {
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
                ::core::option::Option::Some(
                    __WasherInnerExits::Loading(child_exits),
                ) => {
                    <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        door::Door,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __WasherEntries<
        <door::Door as ::sotu::Machine>::Effect,
        <<door::Door as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            door::Door,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __WasherEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __WasherEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __WasherEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __WasherEntries::Loading { inner: current, .. },
                    __WasherEntries::Loading { inner: added_inner, .. },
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
            __WasherEntries::Loading {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __WasherEntries::Loading {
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
                    Washer,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Washer {
    type State = Mode;
    type ExitPoint = Done;
    type Effect = ();
    type Mounts = __WasherMounts;
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Mode::idle())
    }
}
impl ::core::convert::From<Mode> for ::sotu::StateTarget<Washer> {
    fn from(leaf: Mode) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<Mode> for ::sotu::Target<Washer> {
    fn from(leaf: Mode) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Washer
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type Event = Event;
    type Context<'ctx, 'data: 'ctx> = Sink<'ctx, 'data>;
    type Superstate<'sub> = Group<'sub> where Self: 'sub;
    fn before_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<'_, Mode, Group<'_>>,
        event: &Event,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::DispatchHook::call_dispatch_hook(
            &(Self::before_dispatch),
            self,
            node,
            event,
            context,
        )
    }
    fn after_dispatch<'ctx, 'data: 'ctx>(
        &mut self,
        node: ::sotu::StateOrSuperstate<'_, Mode, Group<'_>>,
        event: &Event,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::DispatchHook::call_dispatch_hook(
            &(Self::after_dispatch),
            self,
            node,
            event,
            context,
        )
    }
    fn before_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &Mode,
        target: &Mode,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::TransitionHook::call_transition_hook(
            &(Self::before_transition),
            self,
            source,
            target,
            context,
        )
    }
    fn after_transition<'ctx, 'data: 'ctx>(
        &mut self,
        source: &Mode,
        target: &Mode,
        context: &mut Sink<'ctx, 'data>,
    ) {
        ::sotu::blocking::TransitionHook::call_transition_hook(
            &(Self::after_transition),
            self,
            source,
            target,
            context,
        )
    }
    #[doc(hidden)]
    fn __run_next_due_exit<'ctx, 'data: 'ctx>(
        &mut self,
        exits: &mut <<Self as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            Self,
        >>::Exits,
        progress: ::sotu::private::ExitProgress,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match &mut exits.inner {
            ::core::option::Option::Some(__WasherInnerExits::Loading(child_exits)) => {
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
                                <door::Door as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                    submachine,
                                    child_exits,
                                    child_progress,
                                    &mut child_context,
                                )
                            };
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
        context: &mut Sink<'ctx, 'data>,
    ) {
        match entries {
            __WasherEntries::Loading { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            door::Door,
                        >::get_mut(&mut self.door) {
                            ::core::option::Option::Some(submachine) => {
                                let mut child_context = (sotu::event::unit_context)(
                                    context,
                                );
                                <door::Door as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        door::Door,
                    >::get_mut(&mut self.door) {
                        ::core::option::Option::Some(submachine) => {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
            __WasherEntries::__Empty => {}
        }
    }
}
impl ::sotu::blocking::State<Washer> for Mode
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Washer,
        event: &Event,
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Washer> {
        match self {
            Mode::Idle {} => Washer::idle(event),
            Mode::Loading(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            Mode::Idle { .. } => {}
            Mode::Loading(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            Mode::Idle { .. } => {}
            Mode::Loading(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                            door::Door,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        match self {
            Mode::Idle {} => ::core::option::Option::None,
            Mode::Loading(state) => {
                ::core::option::Option::Some(
                    Group::Loading(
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
            (Mode::Idle { .. }, Mode::Idle { .. }) => true,
            (Mode::Loading(first), Mode::Loading(second)) => {
                <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                    door::Door,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: Event) -> (bool, Event) {
        match self {
            Mode::Loading(node) => {
                match Washer::__project_into_loading(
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
        shared_storage: &mut Washer,
        event: Event,
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Washer, Event> {
        match self {
            Mode::Loading(node) => {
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
                let visited = Washer::__project_into_loading(
                    event,
                    |event| {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::State(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                                door::Door,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            door::Door,
                                            Washer,
                                        >(
                                            target,
                                            Mode::Loading,
                                            1usize,
                                            |child_entries| __WasherEntries::Loading {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __WasherExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __WasherInnerExits::Loading(child_exits),
                                            ),
                                        },
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(
                                    exit_point,
                                    child_exits,
                                ) => {
                                    match ::sotu::private::MountField::<
                                        door::Door,
                                    >::get_mut(&mut shared_storage.door) {
                                        ::core::option::Option::Some(submachine) => {
                                            match Washer::door_exited(submachine, exit_point, context) {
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
                                                            __WasherInnerExits::Loading(child_exits),
                                                        );
                                                    }
                                                    answered
                                                }
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            ::sotu::private::NodeOutcome::DeferToMount {
                                                mount_offset,
                                            }
                                        }
                                    }
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: child_exits,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: __WasherExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __WasherInnerExits::Loading(child_exits),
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
                    Washer,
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
            (Mode::Loading(source), Mode::Loading(target)) => {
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
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match (self, target) {
            (Mode::Loading(source), Mode::Loading(target)) => {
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
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            match phase {
                                ::sotu::private::TransitionPhase::Before => {
                                    <door::Door as ::sotu::blocking::IntoStateMachine>::before_transition(
                                        submachine,
                                        source,
                                        target,
                                        &mut child_context,
                                    )
                                }
                                ::sotu::private::TransitionPhase::After => {
                                    <door::Door as ::sotu::blocking::IntoStateMachine>::after_transition(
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
                            <<door::Door as ::sotu::Machine>::State as ::sotu::blocking::State<
                                door::Door,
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
            _ => {}
        }
    }
}
impl<'sub> ::sotu::blocking::Superstate<Washer> for Group<'sub>
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        event: &Event,
        _context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::Outcome<Washer> {
        match self {
            Group::Loading(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                match ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    ::core::option::Option::Some(submachine) => {
                        Washer::loading(submachine, event)
                    }
                    ::core::option::Option::None => ::sotu::Outcome::Super,
                }
            }
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    door::Door,
                >::fill_default(&mut shared_storage.door)
            }
            Group::Loading(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
                        >>::call_entry_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    door::Door,
                >::release(&mut shared_storage.door)
            }
            Group::Loading(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
                        >>::call_exit_action(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Washer,
        context: &mut Sink<'ctx, 'data>,
    ) {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        if let ::core::option::Option::Some(effect) = <door::Door as ::sotu::Machine>::initial_effect() {
                            <door::Door as ::sotu::blocking::IntoStateMachine>::call_effect(
                                submachine,
                                &effect,
                                &mut child_context,
                            );
                        }
                    }
                }
            }
            Group::Loading(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    door::Door,
                >::get_mut(&mut shared_storage.door) {
                    {
                        let mut child_context = (sotu::event::unit_context)(context);
                        <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            door::Door,
                        >>::__run_initial_effect(state, submachine, &mut child_context)
                    };
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Washer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Washer,
    >>::Entries {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    door::Door,
                >(<door::Door as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    door::Door,
                    Washer,
                >(
                    child_entries,
                    |inner| __WasherEntries::Loading {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Group::Loading(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <door::Door as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    door::Door,
                    Washer,
                >(
                    child_entries,
                    |inner| __WasherEntries::Loading {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Group<'_>> {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => ::core::option::Option::None,
            Group::Loading(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Group::Loading(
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
    fn same_state(&self, other: &Group<'_>) -> bool {
        match (self, other) {
            (
                Group::Loading(::sotu::SubmachineNode::Mount),
                Group::Loading(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Group::Loading(::sotu::SubmachineNode::Inner(first)),
                Group::Loading(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<door::Door>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Washer) {
        match self {
            Group::Loading(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    door::Door,
                >::release(&mut shared_storage.door)
            }
            Group::Loading(::sotu::SubmachineNode::Inner(state)) => {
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
            Group::Loading(::sotu::SubmachineNode::Inner(node)) => {
                match Washer::__project_into_loading(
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
        shared_storage: &mut Washer,
        event: Event,
        context: &mut Sink<'ctx, 'data>,
    ) -> ::sotu::private::Dispatched<Washer, Event> {
        match self {
            Group::Loading(::sotu::SubmachineNode::Inner(node)) => {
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
                let visited = Washer::__project_into_loading(
                    event,
                    |event| {
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                                submachine,
                                ::sotu::StateOrSuperstate::Superstate(&*node),
                                &event,
                                &mut child_context,
                            )
                        };
                        let ::sotu::private::Dispatched { outcome, event } = {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <<door::Door as ::sotu::blocking::IntoStateMachine>::Superstate<
                                '_,
                            > as ::sotu::blocking::Superstate<
                                door::Door,
                            >>::__dispatch(node, submachine, event, &mut child_context)
                        };
                        {
                            let mut child_context = (sotu::event::unit_context)(context);
                            <door::Door as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            door::Door,
                                            Washer,
                                        >(
                                            target,
                                            Mode::Loading,
                                            1usize,
                                            |child_entries| __WasherEntries::Loading {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __WasherExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __WasherInnerExits::Loading(child_exits),
                                            ),
                                        },
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(
                                    exit_point,
                                    child_exits,
                                ) => {
                                    match ::sotu::private::MountField::<
                                        door::Door,
                                    >::get_mut(&mut shared_storage.door) {
                                        ::core::option::Option::Some(submachine) => {
                                            match Washer::door_exited(submachine, exit_point, context) {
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
                                                            __WasherInnerExits::Loading(child_exits),
                                                        );
                                                    }
                                                    answered
                                                }
                                            }
                                        }
                                        ::core::option::Option::None => {
                                            ::sotu::private::NodeOutcome::DeferToMount {
                                                mount_offset,
                                            }
                                        }
                                    }
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: child_exits,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: __WasherExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __WasherInnerExits::Loading(child_exits),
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
                    Washer,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Washer {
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
impl ::sotu::private::BlockingSubmachine for Washer {}
impl Washer {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_loading<Visited>(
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
pub(crate) struct __WasherMountLoading;
impl ::sotu::private::Mount<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type Child = door::Door;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(shared_storage: &mut Washer) -> ::core::option::Option<&mut door::Door> {
        ::sotu::private::MountField::<door::Door>::get_mut(&mut shared_storage.door)
    }
    fn release(shared_storage: &mut Washer) {
        ::sotu::private::MountField::<door::Door>::release(&mut shared_storage.door);
    }
    fn wrap_state(
        state: <door::Door as ::sotu::Machine>::State,
    ) -> <Washer as ::sotu::Machine>::State {
        Mode::Loading(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, door::Door>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Washer>
    where
        Washer: 'sub,
        door::Door: 'sub,
    {
        Group::Loading(node)
    }
}
impl ::sotu::private::BlockingMount<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointHandled;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Washer,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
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
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
        operation: O,
    ) -> O::Output {
        {
            let mut child_context = (sotu::event::unit_context)(context);
            operation.run(&mut child_context)
        }
    }
}
impl ::sotu::private::ExitPointHandler<Washer> for __WasherMountLoading
where
    door::Door: ::sotu::private::BlockingSubmachine,
{
    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
        shared_storage: &mut Washer,
        exit_point: <Self::Child as ::sotu::Machine>::ExitPoint,
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Washer>,
    ) -> ::sotu::Outcome<Washer> {
        match ::sotu::private::MountField::<
            door::Door,
        >::get_mut(&mut shared_storage.door) {
            ::core::option::Option::Some(submachine) => {
                Washer::door_exited(submachine, exit_point, context)
            }
            ::core::option::Option::None => ::sotu::Outcome::Super,
        }
    }
}
fn main() {
    let mut lines = Vec::new();
    let mut sink = Sink { output: &mut lines };
    let mut machine = Washer::default().state_machine();
    machine.handle(Start, &mut sink);
    machine.handle(door::Close, &mut sink);
}
