use sotu::prelude::*;
mod pump {
    use sotu::prelude::*;
    pub struct Pump {
        pub transitions: u32,
    }
    #[automatically_derived]
    impl ::core::default::Default for Pump {
        #[inline]
        fn default() -> Pump {
            Pump {
                transitions: ::core::default::Default::default(),
            }
        }
    }
    impl Pump {
        fn count(&mut self, _source: &State, _target: &State) {
            self.transitions += 1;
        }
        fn off() -> Outcome<Self> {
            Transition(State::on().into(), ())
        }
        fn on() -> Outcome<Self> {
            Transition(State::off().into(), ())
        }
    }
    pub enum State {
        Off {},
        On {},
    }
    impl State {
        pub fn off() -> Self {
            Self::Off {}
        }
        pub fn on() -> Self {
            Self::On {}
        }
    }
    impl ::sotu::Machine for Pump {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::off())
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Pump> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Pump> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Pump {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
        fn before_transition<'ctx, 'data: 'ctx>(
            &mut self,
            source: &State,
            target: &State,
            context: &mut (),
        ) {
            ::sotu::blocking::TransitionHook::call_transition_hook(
                &(Self::count),
                self,
                source,
                target,
                context,
            )
        }
        fn after_transition<'ctx, 'data: 'ctx>(
            &mut self,
            source: &State,
            target: &State,
            context: &mut (),
        ) {
            ::sotu::blocking::TransitionHook::call_transition_hook(
                &(Self::count),
                self,
                source,
                target,
                context,
            )
        }
    }
    impl ::sotu::blocking::State<Pump> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Pump,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Pump> {
            match self {
                State::Off {} => Pump::off(),
                State::On {} => Pump::on(),
            }
        }
    }
    impl ::sotu::private::Submachine for Pump {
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
    impl ::sotu::private::BlockingSubmachine for Pump {}
    impl ::sotu::private::ExitPointlessSubmachine for Pump {}
}
pub struct Station {
    pump: Option<pump::Pump>,
}
#[automatically_derived]
impl ::core::default::Default for Station {
    #[inline]
    fn default() -> Station {
        Station {
            pump: ::core::default::Default::default(),
        }
    }
}
impl Station {
    fn pumping() -> Outcome<Self> {
        Handled
    }
    fn closed() -> Outcome<Self> {
        Handled
    }
}
pub enum State {
    Closed {},
    Pumping(<pump::Pump as ::sotu::Machine>::State),
}
impl State {
    pub fn closed() -> Self {
        Self::Closed {}
    }
    /// Return the state that enters the mounted machine at the arbitrary leaf
    /// `state`, bypassing its initial transition and its entry points.
    ///
    /// This extends UML and weakens the encapsulation of the mounted machine,
    /// whose parent names one of its leaves. It exists so that history kept by
    /// the parent can restore the configuration of the mounted machine.
    pub fn pumping(state: <pump::Pump as ::sotu::Machine>::State) -> Self {
        Self::Pumping(state)
    }
}
pub enum Superstate<'sub> {
    Pumping(
        ::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, pump::Pump>>,
    ),
}
impl Superstate<'_> {
    pub fn pumping() -> ::sotu::StateTarget<Station> {
        ::sotu::private::composite_target::<
            Station,
        >(
            State::Pumping(
                ::sotu::StateTarget::into_leaf(
                    <pump::Pump as ::sotu::Machine>::initial(),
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
    pub fn pumping_via(
        entry_point: <pump::Pump as ::sotu::private::Submachine>::EntryPoint,
    ) -> ::sotu::StateTarget<Station> {
        let (target, effect) = <pump::Pump as ::sotu::private::Submachine>::__enter(
            entry_point,
        );
        let (leaf, vertex, inner) = ::sotu::private::target_parts::<pump::Pump>(target);
        ::sotu::private::entry_target::<
            Station,
        >(
            State::Pumping(leaf),
            1usize,
            __StationEntries::Pumping {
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
pub struct __StationMounts;
#[doc(hidden)]
pub struct __StationExits<Own, Inner> {
    pub own: ::core::option::Option<Own>,
    pub inner: ::core::option::Option<Inner>,
}
#[automatically_derived]
impl<Own: ::core::marker::Copy, Inner: ::core::marker::Copy> ::core::marker::Copy
for __StationExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::clone::Clone, Inner: ::core::clone::Clone> ::core::clone::Clone
for __StationExits<Own, Inner> {
    #[inline]
    fn clone(&self) -> __StationExits<Own, Inner> {
        __StationExits {
            own: ::core::clone::Clone::clone(&self.own),
            inner: ::core::clone::Clone::clone(&self.inner),
        }
    }
}
#[automatically_derived]
impl<Own: ::core::cmp::Eq, Inner: ::core::cmp::Eq> ::core::cmp::Eq
for __StationExits<Own, Inner> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Own>>;
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<Inner>>;
    }
}
#[automatically_derived]
impl<Own, Inner> ::core::marker::StructuralPartialEq for __StationExits<Own, Inner> {}
#[automatically_derived]
impl<Own: ::core::cmp::PartialEq, Inner: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __StationExits<Own, Inner> {
    #[inline]
    fn eq(&self, other: &__StationExits<Own, Inner>) -> bool {
        self.own == other.own && self.inner == other.inner
    }
}
#[automatically_derived]
impl<Own: ::core::hash::Hash, Inner: ::core::hash::Hash> ::core::hash::Hash
for __StationExits<Own, Inner> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        ::core::hash::Hash::hash(&self.own, state);
        ::core::hash::Hash::hash(&self.inner, state)
    }
}
#[automatically_derived]
impl<Own: ::core::fmt::Debug, Inner: ::core::fmt::Debug> ::core::fmt::Debug
for __StationExits<Own, Inner> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(
            f,
            "__StationExits",
            "own",
            &self.own,
            "inner",
            &&self.inner,
        )
    }
}
#[doc(hidden)]
pub enum __StationInnerExits<Pumping> {
    Pumping(Pumping),
}
#[automatically_derived]
impl<Pumping: ::core::marker::Copy> ::core::marker::Copy
for __StationInnerExits<Pumping> {}
#[automatically_derived]
impl<Pumping: ::core::clone::Clone> ::core::clone::Clone
for __StationInnerExits<Pumping> {
    #[inline]
    fn clone(&self) -> __StationInnerExits<Pumping> {
        match self {
            __StationInnerExits::Pumping(__self_0) => {
                __StationInnerExits::Pumping(::core::clone::Clone::clone(__self_0))
            }
        }
    }
}
#[automatically_derived]
impl<Pumping: ::core::cmp::Eq> ::core::cmp::Eq for __StationInnerExits<Pumping> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Pumping>;
    }
}
#[automatically_derived]
impl<Pumping> ::core::marker::StructuralPartialEq for __StationInnerExits<Pumping> {}
#[automatically_derived]
impl<Pumping: ::core::cmp::PartialEq> ::core::cmp::PartialEq
for __StationInnerExits<Pumping> {
    #[inline]
    fn eq(&self, other: &__StationInnerExits<Pumping>) -> bool {
        match (self, other) {
            (
                __StationInnerExits::Pumping(__self_0),
                __StationInnerExits::Pumping(__arg1_0),
            ) => __self_0 == __arg1_0,
        }
    }
}
#[automatically_derived]
impl<Pumping: ::core::hash::Hash> ::core::hash::Hash for __StationInnerExits<Pumping> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        match self {
            __StationInnerExits::Pumping(__self_0) => {
                ::core::hash::Hash::hash(__self_0, state)
            }
        }
    }
}
#[automatically_derived]
impl<Pumping: ::core::fmt::Debug> ::core::fmt::Debug for __StationInnerExits<Pumping> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __StationInnerExits::Pumping(__self_0) => {
                ::core::fmt::Formatter::debug_tuple_field1_finish(
                    f,
                    "Pumping",
                    &__self_0,
                )
            }
        }
    }
}
#[doc(hidden)]
pub enum __StationEntries<PumpingEffect, PumpingEntries> {
    __Empty,
    Pumping {
        effect: ::core::option::Option<PumpingEffect>,
        vertex: ::core::option::Option<::core::primitive::usize>,
        inner: PumpingEntries,
    },
}
#[automatically_derived]
impl<
    PumpingEffect: ::core::marker::Copy,
    PumpingEntries: ::core::marker::Copy,
> ::core::marker::Copy for __StationEntries<PumpingEffect, PumpingEntries> {}
#[automatically_derived]
impl<
    PumpingEffect: ::core::clone::Clone,
    PumpingEntries: ::core::clone::Clone,
> ::core::clone::Clone for __StationEntries<PumpingEffect, PumpingEntries> {
    #[inline]
    fn clone(&self) -> __StationEntries<PumpingEffect, PumpingEntries> {
        match self {
            __StationEntries::__Empty => __StationEntries::__Empty,
            __StationEntries::Pumping {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                __StationEntries::Pumping {
                    effect: ::core::clone::Clone::clone(__self_0),
                    vertex: ::core::clone::Clone::clone(__self_1),
                    inner: ::core::clone::Clone::clone(__self_2),
                }
            }
        }
    }
}
#[automatically_derived]
impl<PumpingEffect: ::core::cmp::Eq, PumpingEntries: ::core::cmp::Eq> ::core::cmp::Eq
for __StationEntries<PumpingEffect, PumpingEntries> {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<::core::option::Option<PumpingEffect>>;
        let _: ::core::cmp::AssertParamIsEq<
            ::core::option::Option<::core::primitive::usize>,
        >;
        let _: ::core::cmp::AssertParamIsEq<PumpingEntries>;
    }
}
#[automatically_derived]
impl<PumpingEffect, PumpingEntries> ::core::marker::StructuralPartialEq
for __StationEntries<PumpingEffect, PumpingEntries> {}
#[automatically_derived]
impl<
    PumpingEffect: ::core::cmp::PartialEq,
    PumpingEntries: ::core::cmp::PartialEq,
> ::core::cmp::PartialEq for __StationEntries<PumpingEffect, PumpingEntries> {
    #[inline]
    fn eq(&self, other: &__StationEntries<PumpingEffect, PumpingEntries>) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
            && match (self, other) {
                (
                    __StationEntries::Pumping {
                        effect: __self_0,
                        vertex: __self_1,
                        inner: __self_2,
                    },
                    __StationEntries::Pumping {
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
    PumpingEffect: ::core::hash::Hash,
    PumpingEntries: ::core::hash::Hash,
> ::core::hash::Hash for __StationEntries<PumpingEffect, PumpingEntries> {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state);
        match self {
            __StationEntries::Pumping {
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
    PumpingEffect: ::core::fmt::Debug,
    PumpingEntries: ::core::fmt::Debug,
> ::core::fmt::Debug for __StationEntries<PumpingEffect, PumpingEntries> {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            __StationEntries::__Empty => ::core::fmt::Formatter::write_str(f, "__Empty"),
            __StationEntries::Pumping {
                effect: __self_0,
                vertex: __self_1,
                inner: __self_2,
            } => {
                ::core::fmt::Formatter::debug_struct_field3_finish(
                    f,
                    "Pumping",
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
impl ::sotu::private::Mounts<Station> for __StationMounts {
    type Exits = __StationExits<
        <Station as ::sotu::Machine>::Effect,
        __StationInnerExits<
            <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                pump::Pump,
            >>::Exits,
        >,
    >;
    fn exits(effect: <Station as ::sotu::Machine>::Effect) -> Self::Exits {
        __StationExits {
            own: ::core::option::Option::Some(effect),
            inner: ::core::option::Option::None,
        }
    }
    fn empty_exits() -> Self::Exits {
        __StationExits {
            own: ::core::option::Option::None,
            inner: ::core::option::Option::None,
        }
    }
    fn own_effect(
        exits: &Self::Exits,
    ) -> ::core::option::Option<&<Station as ::sotu::Machine>::Effect> {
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
            ::core::option::Option::Some(__StationInnerExits::Pumping(child_exits)) => {
                progress.active_depth >= 1usize
                    && <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        pump::Pump,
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
                    __StationInnerExits::Pumping(child_exits),
                ) => {
                    <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        pump::Pump,
                    >>::is_spent(child_exits)
                }
                ::core::option::Option::None => true,
            }
    }
    type Entries = __StationEntries<
        <pump::Pump as ::sotu::Machine>::Effect,
        <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
            pump::Pump,
        >>::Entries,
    >;
    fn no_entries() -> Self::Entries {
        __StationEntries::__Empty
    }
    fn has_no_entries(entries: &Self::Entries) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __StationEntries::__Empty => true,
            _ => false,
        }
    }
    fn merge_entries(entries: &mut Self::Entries, added: Self::Entries) {
        if #[allow(non_exhaustive_omitted_patterns)]
        match entries {
            __StationEntries::__Empty => true,
            _ => false,
        } {
            *entries = added;
        } else {
            match (entries, added) {
                (
                    __StationEntries::Pumping { inner: current, .. },
                    __StationEntries::Pumping { inner: added_inner, .. },
                ) => {
                    <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        pump::Pump,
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
            __StationEntries::Pumping {
                effect: ::core::option::Option::Some(_),
                ..
            } if depth == 1usize => ::sotu::private::EntryStep::EntryEffect,
            __StationEntries::Pumping {
                vertex: child_vertex,
                inner: inner,
                ..
            } if depth > 1usize => {
                <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                    pump::Pump,
                >>::entry_step(
                    inner,
                    depth - 1usize,
                    child_vertex.unwrap_or(vertex_depth.saturating_sub(1usize)),
                    leaf_depth - 1usize,
                )
            }
            _ => {
                <() as ::sotu::private::Mounts<
                    Station,
                >>::entry_step(&(), depth, vertex_depth, leaf_depth)
            }
        }
    }
}
impl ::sotu::Machine for Station {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = __StationMounts;
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Superstate::pumping())
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Station> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Station> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Station
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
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
            ::core::option::Option::Some(__StationInnerExits::Pumping(child_exits)) => {
                let child_progress = ::sotu::private::ExitProgress {
                    active_depth: progress.active_depth.saturating_sub(1usize),
                    boundary_depth: progress.boundary_depth.saturating_sub(1usize),
                    outermost: progress.outermost && exits.own.is_none(),
                };
                if progress.active_depth >= 1usize
                    && <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                        pump::Pump,
                    >>::has_due_exit(child_exits, child_progress)
                {
                    match ::sotu::private::MountField::<
                        pump::Pump,
                    >::get_mut(&mut self.pump) {
                        ::core::option::Option::Some(submachine) => {
                            <pump::Pump as ::sotu::blocking::IntoStateMachine>::__run_next_due_exit(
                                submachine,
                                child_exits,
                                child_progress,
                                context,
                            );
                            if <<pump::Pump as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                pump::Pump,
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
            __StationEntries::Pumping { effect: effect_slot, inner: inner, .. } => {
                if depth == 1usize {
                    if let ::core::option::Option::Some(effect) = effect_slot {
                        match ::sotu::private::MountField::<
                            pump::Pump,
                        >::get_mut(&mut self.pump) {
                            ::core::option::Option::Some(submachine) => {
                                <pump::Pump as ::sotu::blocking::IntoStateMachine>::call_effect(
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
                        pump::Pump,
                    >::get_mut(&mut self.pump) {
                        ::core::option::Option::Some(submachine) => {
                            <pump::Pump as ::sotu::blocking::IntoStateMachine>::__run_entry_effect(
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
            __StationEntries::__Empty => {}
        }
    }
}
impl ::sotu::blocking::State<Station> for State
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Station,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Station> {
        match self {
            State::Closed {} => Station::closed(),
            State::Pumping(_) => ::sotu::Outcome::Super,
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match self {
            State::Closed { .. } => {}
            State::Pumping(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                        pump::Pump,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match self {
            State::Closed { .. } => {}
            State::Pumping(state) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                        pump::Pump,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate<'_>> {
        match self {
            State::Closed {} => ::core::option::Option::None,
            State::Pumping(state) => {
                ::core::option::Option::Some(
                    Superstate::Pumping(
                        match <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                            pump::Pump,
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
            (State::Closed { .. }, State::Closed { .. }) => true,
            (State::Pumping(first), State::Pumping(second)) => {
                <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                    pump::Pump,
                >>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            State::Pumping(node) => {
                match Station::__project_into_pumping(
                    event,
                    |event| {
                        <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                            pump::Pump,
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
        shared_storage: &mut Station,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Station, ()> {
        match self {
            State::Pumping(node) => {
                let mount_offset = <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                    pump::Pump,
                >>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Station::__project_into_pumping(
                    event,
                    |event| {
                        <pump::Pump as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::State(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                            pump::Pump,
                        >>::__dispatch(node, submachine, event, context);
                        <pump::Pump as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            pump::Pump,
                                            Station,
                                        >(
                                            target,
                                            State::Pumping,
                                            1usize,
                                            |child_entries| __StationEntries::Pumping {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __StationExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __StationInnerExits::Pumping(child_exits),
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
                                        exits: __StationExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __StationInnerExits::Pumping(child_exits),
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
                    Station,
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
            (State::Pumping(source), State::Pumping(target)) => {
                if exit_levels
                    <= <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        pump::Pump,
                    >>::depth(source)
                {
                    1
                        + <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                            pump::Pump,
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
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match (self, target) {
            (State::Pumping(source), State::Pumping(target)) => {
                if exit_levels
                    > <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::StateExt<
                        pump::Pump,
                    >>::depth(source)
                {
                    return;
                }
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) else {
                    return;
                };
                match nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        match phase {
                            ::sotu::private::TransitionPhase::Before => {
                                <pump::Pump as ::sotu::blocking::IntoStateMachine>::before_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                            ::sotu::private::TransitionPhase::After => {
                                <pump::Pump as ::sotu::blocking::IntoStateMachine>::after_transition(
                                    submachine,
                                    source,
                                    target,
                                    context,
                                )
                            }
                        };
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<pump::Pump as ::sotu::Machine>::State as ::sotu::blocking::State<
                            pump::Pump,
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
impl<'sub> ::sotu::blocking::Superstate<Station> for Superstate<'sub>
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Station,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Station> {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(_)) => {
                ::sotu::Outcome::Super
            }
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => Station::pumping(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::DefaultInstance::<
                    pump::Pump,
                >::fill_default(&mut shared_storage.pump)
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        pump::Pump,
                    >>::call_entry_action(state, submachine, context);
                }
            }
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    pump::Pump,
                >::release(&mut shared_storage.pump)
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        pump::Pump,
                    >>::call_exit_action(state, submachine, context);
                }
            }
        }
    }
    fn __run_initial_effect<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Station,
        context: &mut (),
    ) {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    if let ::core::option::Option::Some(effect) = <pump::Pump as ::sotu::Machine>::initial_effect() {
                        <pump::Pump as ::sotu::blocking::IntoStateMachine>::call_effect(
                            submachine,
                            &effect,
                            context,
                        );
                    }
                }
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        pump::Pump,
                    >>::__run_initial_effect(state, submachine, context);
                }
            }
        }
    }
    fn __initial_entries(
        &self,
    ) -> <<Station as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
        Station,
    >>::Entries {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                let (_, _, child_entries) = ::sotu::private::target_parts::<
                    pump::Pump,
                >(<pump::Pump as ::sotu::Machine>::initial());
                ::sotu::private::lift_entries::<
                    pump::Pump,
                    Station,
                >(
                    child_entries,
                    |inner| __StationEntries::Pumping {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: inner,
                    },
                )
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(state)) => {
                let child_entries = <pump::Pump as ::sotu::private::Submachine>::__superstate_initial_entries(
                    state,
                );
                ::sotu::private::lift_entries::<
                    pump::Pump,
                    Station,
                >(
                    child_entries,
                    |inner| __StationEntries::Pumping {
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
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                ::core::option::Option::None
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(superstate)) => {
                ::core::option::Option::Some(
                    Superstate::Pumping(
                        match <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            pump::Pump,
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
                Superstate::Pumping(::sotu::SubmachineNode::Mount),
                Superstate::Pumping(::sotu::SubmachineNode::Mount),
            ) => true,
            (
                Superstate::Pumping(::sotu::SubmachineNode::Inner(first)),
                Superstate::Pumping(::sotu::SubmachineNode::Inner(second)),
            ) => {
                <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::Superstate<pump::Pump>>::same_state(first, second)
            }
            _ => false,
        }
    }
    fn __leave_silently(&mut self, shared_storage: &mut Station) {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Mount) => {
                ::sotu::private::MountField::<
                    pump::Pump,
                >::release(&mut shared_storage.pump)
            }
            Superstate::Pumping(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) {
                    <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                        '_,
                    > as ::sotu::blocking::Superstate<
                        pump::Pump,
                    >>::__leave_silently(state, submachine);
                }
            }
        }
    }
    fn __is_addressed(&self, event: ()) -> (bool, ()) {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(node)) => {
                match Station::__project_into_pumping(
                    event,
                    |event| {
                        <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            pump::Pump,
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
        shared_storage: &mut Station,
        event: (),
        context: &mut (),
    ) -> ::sotu::private::Dispatched<Station, ()> {
        match self {
            Superstate::Pumping(::sotu::SubmachineNode::Inner(node)) => {
                let mount_offset = <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                    '_,
                > as ::sotu::blocking::SuperstateExt<pump::Pump>>::depth(node);
                let ::core::option::Option::Some(submachine) = ::sotu::private::MountField::<
                    pump::Pump,
                >::get_mut(&mut shared_storage.pump) else {
                    return ::sotu::private::Dispatched {
                        outcome: ::sotu::private::NodeOutcome::DeferToMount {
                            mount_offset,
                        },
                        event: event,
                    };
                };
                let visited = Station::__project_into_pumping(
                    event,
                    |event| {
                        <pump::Pump as ::sotu::blocking::IntoStateMachine>::before_dispatch(
                            submachine,
                            ::sotu::StateOrSuperstate::Superstate(&*node),
                            &event,
                            context,
                        );
                        let ::sotu::private::Dispatched { outcome, event } = <<pump::Pump as ::sotu::blocking::IntoStateMachine>::Superstate<
                            '_,
                        > as ::sotu::blocking::Superstate<
                            pump::Pump,
                        >>::__dispatch(node, submachine, event, context);
                        <pump::Pump as ::sotu::blocking::IntoStateMachine>::after_dispatch(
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
                                            pump::Pump,
                                            Station,
                                        >(
                                            target,
                                            State::Pumping,
                                            1usize,
                                            |child_entries| __StationEntries::Pumping {
                                                effect: ::core::option::Option::None,
                                                vertex: ::core::option::Option::None,
                                                inner: child_entries,
                                            },
                                        ),
                                        kind,
                                        handler_offset,
                                        exits: __StationExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __StationInnerExits::Pumping(child_exits),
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
                                        exits: __StationExits {
                                            own: ::core::option::Option::None,
                                            inner: ::core::option::Option::Some(
                                                __StationInnerExits::Pumping(child_exits),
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
                    Station,
                >::call_handler(self, shared_storage, &event, context);
                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: event,
                }
            }
        }
    }
}
impl ::sotu::private::Submachine for Station {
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
impl ::sotu::private::BlockingSubmachine for Station {}
impl ::sotu::private::ExitPointlessSubmachine for Station {}
impl Station {
    #[doc(hidden)]
    #[allow(unreachable_code)]
    fn __project_into_pumping<Visited>(
        event: (),
        visit: impl ::core::ops::FnOnce(
            <pump::Pump as ::sotu::private::Submachine>::Event,
        ) -> (Visited, <pump::Pump as ::sotu::private::Submachine>::Event),
    ) -> ::core::result::Result<(Visited, ()), ()> {
        match <<pump::Pump as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::project(event) {
            ::core::result::Result::Ok(child_event) => {
                let (visited, child_event) = visit(child_event);
                ::core::result::Result::Ok((
                    visited,
                    <<pump::Pump as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                        (),
                    >>::embed(child_event),
                ))
            }
            ::core::result::Result::Err(event) => ::core::result::Result::Err(event),
        }
    }
}
#[doc(hidden)]
pub struct __StationMountPumping;
impl ::sotu::private::Mount<Station> for __StationMountPumping
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    type Child = pump::Pump;
    const DEPTH: usize = 1usize;
    type Position = ::sotu::private::First;
    fn instance(
        shared_storage: &mut Station,
    ) -> ::core::option::Option<&mut pump::Pump> {
        ::sotu::private::MountField::<pump::Pump>::get_mut(&mut shared_storage.pump)
    }
    fn release(shared_storage: &mut Station) {
        ::sotu::private::MountField::<pump::Pump>::release(&mut shared_storage.pump);
    }
    fn wrap_state(
        state: <pump::Pump as ::sotu::Machine>::State,
    ) -> <Station as ::sotu::Machine>::State {
        State::Pumping(state)
    }
    fn wrap_superstate<'sub>(
        node: ::sotu::SubmachineNode<
            ::sotu::private::SubmachineSuperstate<'sub, pump::Pump>,
        >,
    ) -> ::sotu::private::SubmachineSuperstate<'sub, Station>
    where
        Station: 'sub,
        pump::Pump: 'sub,
    {
        Superstate::Pumping(node)
    }
}
impl ::sotu::private::BlockingMount<Station> for __StationMountPumping
where
    pump::Pump: ::sotu::private::BlockingSubmachine,
    pump::Pump: ::sotu::private::ExitPointlessSubmachine,
{
    type ExitPoints = ::sotu::private::ExitPointless;
    fn install<'ctx, 'data: 'ctx>(
        shared_storage: &mut Station,
        _context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Station>,
    ) {
        ::sotu::private::DefaultInstance::<
            pump::Pump,
        >::fill_default(&mut shared_storage.pump);
    }
    fn with_context<
        'ctx,
        'data: 'ctx,
        O: ::sotu::private::ContextOperation<Self::Child>,
    >(
        context: &mut ::sotu::private::SubmachineContext<'ctx, 'data, Station>,
        operation: O,
    ) -> O::Output {
        operation.run(context)
    }
}
fn main() {
    let mut machine = Station::default().state_machine();
    machine.step(&mut ());
}
