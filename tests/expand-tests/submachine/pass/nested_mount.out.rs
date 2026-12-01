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
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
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
        pub fn nested(state: <inner::Inner as ::sotu::Machine>::State) -> Self {
            Self::Nested(state)
        }
    }
    pub enum Superstate<'sub> {
        Nested(
            ::sotu::SubmachineNode<
                <inner::Inner as ::sotu::private::Submachine>::Superstate<'sub>,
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
    }
    impl ::sotu::Machine for Outer {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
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
    impl ::sotu::blocking::IntoStateMachine for Outer {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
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
                                        exits: _,
                                    } => {
                                        ::sotu::private::NodeOutcome::Transition {
                                            target: ::sotu::private::lift_target::<
                                                inner::Inner,
                                                Outer,
                                            >(target, State::Nested, 1usize),
                                            kind,
                                            handler_offset,
                                            exits: <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                                Outer,
                                            >>::empty_exits(),
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                        match exit_point {}
                                    }
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: _,
                                        handler_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::Terminate {
                                            exits: <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                                Outer,
                                            >>::empty_exits(),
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
        fn __before_internal_transition<'ctx, 'data: 'ctx>(
            &mut self,
            target: &mut Self,
            exit_levels: usize,
            nesting: usize,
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
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::before_transition(
                                submachine,
                                source,
                                target,
                                context,
                            );
                        }
                        ::core::option::Option::Some(deeper) => {
                            <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
                            >>::__before_internal_transition(
                                source,
                                target,
                                exit_levels,
                                deeper,
                                submachine,
                                context,
                            );
                        }
                        ::core::option::Option::None => {}
                    }
                }
            }
        }
        fn __after_internal_transition<'ctx, 'data: 'ctx>(
            &mut self,
            target: &mut Self,
            exit_levels: usize,
            nesting: usize,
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
                            <inner::Inner as ::sotu::blocking::IntoStateMachine>::after_transition(
                                submachine,
                                source,
                                target,
                                context,
                            );
                        }
                        ::core::option::Option::Some(deeper) => {
                            <<inner::Inner as ::sotu::Machine>::State as ::sotu::blocking::State<
                                inner::Inner,
                            >>::__after_internal_transition(
                                source,
                                target,
                                exit_levels,
                                deeper,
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
                                        exits: _,
                                    } => {
                                        ::sotu::private::NodeOutcome::Transition {
                                            target: ::sotu::private::lift_target::<
                                                inner::Inner,
                                                Outer,
                                            >(target, State::Nested, 1usize),
                                            kind,
                                            handler_offset,
                                            exits: <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                                Outer,
                                            >>::empty_exits(),
                                        }
                                    }
                                    ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                        match exit_point {}
                                    }
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: _,
                                        handler_offset,
                                    } => {
                                        ::sotu::private::NodeOutcome::Terminate {
                                            exits: <<Outer as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                                Outer,
                                            >>::empty_exits(),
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
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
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
            if !<<inner::Inner as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
                (),
            >>::accepts(&event) {
                return ::core::result::Result::Err(event);
            }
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
    pub fn holding(state: <outer::Outer as ::sotu::Machine>::State) -> Self {
        Self::Holding(state)
    }
}
pub enum Superstate<'sub> {
    Holding(
        ::sotu::SubmachineNode<
            <outer::Outer as ::sotu::private::Submachine>::Superstate<'sub>,
        >,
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
}
impl ::sotu::Machine for Nest {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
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
impl ::sotu::blocking::IntoStateMachine for Nest {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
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
                                    exits: _,
                                } => {
                                    ::sotu::private::NodeOutcome::Transition {
                                        target: ::sotu::private::lift_target::<
                                            outer::Outer,
                                            Nest,
                                        >(target, State::Holding, 1usize),
                                        kind,
                                        handler_offset,
                                        exits: <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                            Nest,
                                        >>::empty_exits(),
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                    match exit_point {}
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: _,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                            Nest,
                                        >>::empty_exits(),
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
    fn __before_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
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
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::before_transition(
                            submachine,
                            source,
                            target,
                            context,
                        );
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
                        >>::__before_internal_transition(
                            source,
                            target,
                            exit_levels,
                            deeper,
                            submachine,
                            context,
                        );
                    }
                    ::core::option::Option::None => {}
                }
            }
        }
    }
    fn __after_internal_transition<'ctx, 'data: 'ctx>(
        &mut self,
        target: &mut Self,
        exit_levels: usize,
        nesting: usize,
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
                        <outer::Outer as ::sotu::blocking::IntoStateMachine>::after_transition(
                            submachine,
                            source,
                            target,
                            context,
                        );
                    }
                    ::core::option::Option::Some(deeper) => {
                        <<outer::Outer as ::sotu::Machine>::State as ::sotu::blocking::State<
                            outer::Outer,
                        >>::__after_internal_transition(
                            source,
                            target,
                            exit_levels,
                            deeper,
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
                                    exits: _,
                                } => {
                                    ::sotu::private::NodeOutcome::Transition {
                                        target: ::sotu::private::lift_target::<
                                            outer::Outer,
                                            Nest,
                                        >(target, State::Holding, 1usize),
                                        kind,
                                        handler_offset,
                                        exits: <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                            Nest,
                                        >>::empty_exits(),
                                    }
                                }
                                ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => {
                                    match exit_point {}
                                }
                                ::sotu::private::NodeOutcome::Terminate {
                                    exits: _,
                                    handler_offset,
                                } => {
                                    ::sotu::private::NodeOutcome::Terminate {
                                        exits: <<Nest as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<
                                            Nest,
                                        >>::empty_exits(),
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
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate<'sub> where Self: 'sub;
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
        if !<<outer::Outer as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<
            (),
        >>::accepts(&event) {
            return ::core::result::Result::Err(event);
        }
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
fn main() {
    let mut machine = Nest::default().state_machine();
    machine.step(&mut ());
}
