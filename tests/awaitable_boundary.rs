#![cfg(feature = "async")]

mod common;

use sotu::private::AwaitableSubmachine;

// MARK: Blocking Machine

mod nested {
    use sotu::prelude::*;

    #[derive(Debug, PartialEq, Eq)]
    pub struct Bump;

    #[derive(Event, Debug, PartialEq, Eq)]
    pub enum Event {
        Bump(Bump),
    }

    #[derive(Default)]
    pub struct Nested {
        pub trace: Vec<&'static str>,
    }

    #[state_machine(
        initial = State::on(0),
        state(derive(Debug, PartialEq, Eq)),
        superstate(derive(Debug, PartialEq, Eq)),
        before_dispatch = Self::record_before_dispatch,
        after_dispatch = Self::record_after_dispatch,
        before_transition = Self::record_before_transition,
        after_transition = Self::record_after_transition
    )]
    impl Nested {
        fn record_before_dispatch(
            &mut self,
            _node: StateOrSuperstate<'_, State, Superstate<'_>>,
            _event: &Event,
        ) {
            self.trace.push("before dispatch");
        }

        fn record_after_dispatch(
            &mut self,
            _node: StateOrSuperstate<'_, State, Superstate<'_>>,
            _event: &Event,
        ) {
            self.trace.push("after dispatch");
        }

        fn record_before_transition(&mut self, _source: &State, _target: &State) {
            self.trace.push("before transition");
        }

        fn record_after_transition(&mut self, _source: &State, _target: &State) {
            self.trace.push("after transition");
        }

        #[state(
            superstate = inner,
            entry_action = enter_on,
            exit_action = exit_on
        )]
        fn on(counter: &mut u32, event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => {
                    *counter += 1;

                    Transition(State::off().into(), ())
                }
            }
        }

        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => Handled,
            }
        }

        #[superstate(
            superstate = outer,
            entry_action = enter_inner,
            exit_action = exit_inner
        )]
        fn inner(counter: &mut u32, event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => {
                    *counter += 10;

                    Super
                }
            }
        }

        #[superstate]
        fn outer(counter: &u32, event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => {
                    if *counter == 0 {
                        Handled
                    } else {
                        Transition(State::off().into(), ())
                    }
                }
            }
        }

        #[action]
        fn enter_on(&mut self) {
            self.trace.push("enter on");
        }

        #[action]
        fn exit_on(&mut self) {
            self.trace.push("exit on");
        }

        #[action]
        fn enter_inner(&mut self) {
            self.trace.push("enter inner");
        }

        #[action]
        fn exit_inner(&mut self) {
            self.trace.push("exit inner");
        }
    }
}

#[test]
fn blocking_machine_bridges_hierarchy_queries() {
    use nested::{Nested, State, Superstate};

    let mut state = State::on(7);

    assert_eq!(<Nested as AwaitableSubmachine>::state_depth(&mut state), 3);
    assert_eq!(
        <Nested as AwaitableSubmachine>::state_depth(&mut State::off()),
        1
    );

    let Some(inner) = <Nested as AwaitableSubmachine>::state_superstate(&mut state) else {
        panic!("`on` has no superstate");
    };

    assert_eq!(<Nested as AwaitableSubmachine>::superstate_depth(&inner), 2);

    // The parent takes the borrowed storage over from its child.
    let Some(outer) = <Nested as AwaitableSubmachine>::superstate_parent(inner) else {
        panic!("`inner` has no parent");
    };

    assert_eq!(<Nested as AwaitableSubmachine>::superstate_depth(&outer), 1);
    assert!(matches!(&outer, Superstate::Outer { counter } if **counter == 7));
    assert!(<Nested as AwaitableSubmachine>::superstate_parent(outer).is_none());

    assert!(<Nested as AwaitableSubmachine>::state_superstate(&mut State::off()).is_none());

    let mut first = State::on(1);
    let mut second = State::on(2);

    assert!(<Nested as AwaitableSubmachine>::state_same(&first, &second));
    assert!(!<Nested as AwaitableSubmachine>::state_same(
        &first,
        &State::off()
    ));

    let first_inner = <Nested as AwaitableSubmachine>::state_superstate(&mut first);
    let second_inner = <Nested as AwaitableSubmachine>::state_superstate(&mut second);

    let (Some(first_inner), Some(second_inner)) = (first_inner, second_inner) else {
        panic!("`on` has no superstate");
    };

    assert!(<Nested as AwaitableSubmachine>::superstate_same(
        &first_inner,
        &second_inner
    ));

    let Some(second_outer) = <Nested as AwaitableSubmachine>::superstate_parent(second_inner)
    else {
        panic!("`inner` has no parent");
    };

    assert!(!<Nested as AwaitableSubmachine>::superstate_same(
        &first_inner,
        &second_outer
    ));
}

#[test]
fn blocking_machine_bridges_dispatch_as_ready_future() {
    use futures::FutureExt as _;
    use nested::{Bump, Event, Nested, State};
    use sotu::StateOrSuperstate;
    use sotu::private::{Dispatched, NodeOutcome, TransitionKind};

    let mut storage = Nested::default();
    let mut state = State::on(0);

    let mut reference_storage = Nested::default();
    let mut reference_state = State::on(0);

    let expected = <State as sotu::blocking::State<Nested>>::__dispatch(
        &mut reference_state,
        &mut reference_storage,
        Event::Bump(Bump),
        &mut (),
    );

    assert_eq!(
        expected,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: State::off().into(),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
            },
            event: Event::Bump(Bump),
        }
    );

    // A blocking machine runs to completion when the future is created, so
    // the future is ready on its first poll.
    let dispatched = <Nested as AwaitableSubmachine>::dispatch_state(
        &mut state,
        &mut storage,
        Event::Bump(Bump),
        &mut (),
    )
    .now_or_never();

    assert_eq!(dispatched, Some(expected));
    assert_eq!(state, reference_state);
    assert_eq!(state, State::on(1));
    assert_eq!(
        <Nested as AwaitableSubmachine>::state_is_addressed(&state, Event::Bump(Bump)),
        (true, Event::Bump(Bump))
    );

    // The superstates dispatch to their own handlers and defer upwards.
    let Some(mut inner) = <Nested as AwaitableSubmachine>::state_superstate(&mut state) else {
        panic!("`on` has no superstate");
    };

    let dispatched = <Nested as AwaitableSubmachine>::dispatch_superstate(
        &mut inner,
        &mut storage,
        Event::Bump(Bump),
        &mut (),
    )
    .now_or_never();

    assert_eq!(
        dispatched,
        Some(Dispatched {
            outcome: NodeOutcome::Super,
            event: Event::Bump(Bump),
        })
    );

    let Some(mut outer) = <Nested as AwaitableSubmachine>::superstate_parent(inner) else {
        panic!("`inner` has no parent");
    };

    let dispatched = <Nested as AwaitableSubmachine>::dispatch_superstate(
        &mut outer,
        &mut storage,
        Event::Bump(Bump),
        &mut (),
    )
    .now_or_never();

    assert_eq!(
        dispatched,
        Some(Dispatched {
            outcome: NodeOutcome::Transition {
                target: State::off().into(),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
            },
            event: Event::Bump(Bump),
        })
    );

    assert_eq!(
        <Nested as AwaitableSubmachine>::superstate_is_addressed(&outer, Event::Bump(Bump)),
        (true, Event::Bump(Bump))
    );

    // Actions and hooks run on the shared storage when their futures are
    // created, in the order the boundary is called.
    let mut storage = Nested::default();
    let mut state = State::on(0);
    let event = Event::Bump(Bump);

    assert_eq!(
        <Nested as AwaitableSubmachine>::enter_state(&mut state, &mut storage, &mut ())
            .now_or_never(),
        Some(())
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::exit_state(&mut state, &mut storage, &mut ())
            .now_or_never(),
        Some(())
    );

    let Some(mut inner) = <Nested as AwaitableSubmachine>::state_superstate(&mut state) else {
        panic!("`on` has no superstate");
    };

    assert_eq!(
        <Nested as AwaitableSubmachine>::enter_superstate(&mut inner, &mut storage, &mut ())
            .now_or_never(),
        Some(())
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::exit_superstate(&mut inner, &mut storage, &mut ())
            .now_or_never(),
        Some(())
    );

    assert_eq!(
        <Nested as AwaitableSubmachine>::before_dispatch(
            &mut storage,
            StateOrSuperstate::Superstate(&inner),
            &event,
            &mut ()
        )
        .now_or_never(),
        Some(())
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::after_dispatch(
            &mut storage,
            StateOrSuperstate::Superstate(&inner),
            &event,
            &mut ()
        )
        .now_or_never(),
        Some(())
    );

    assert_eq!(
        <Nested as AwaitableSubmachine>::before_transition(
            &mut storage,
            &State::on(0),
            &State::off(),
            &mut ()
        )
        .now_or_never(),
        Some(())
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::after_transition(
            &mut storage,
            &State::on(0),
            &State::off(),
            &mut ()
        )
        .now_or_never(),
        Some(())
    );

    assert_eq!(
        storage.trace,
        [
            "enter on",
            "exit on",
            "enter inner",
            "exit inner",
            "before dispatch",
            "after dispatch",
            "before transition",
            "after transition",
        ]
    );

    // A machine without mounts has no instances to run transition hooks of.
    let mut storage = Nested::default();
    let mut source = State::on(0);
    let mut target = State::off();

    assert_eq!(
        <Nested as AwaitableSubmachine>::internal_transition_nesting(&mut source, &mut target, 3),
        0
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::before_internal_transition(
            &mut source,
            &mut target,
            3,
            0,
            &mut storage,
            &mut ()
        )
        .now_or_never(),
        Some(())
    );
    assert_eq!(
        <Nested as AwaitableSubmachine>::after_internal_transition(
            &mut source,
            &mut target,
            3,
            0,
            &mut storage,
            &mut ()
        )
        .now_or_never(),
        Some(())
    );
    assert!(storage.trace.is_empty());
}

// MARK: Awaitable Machine

mod awaiting {
    use sotu::prelude::*;

    use crate::common::pending_once::pending_once;

    #[derive(Debug, PartialEq, Eq)]
    pub struct Bump;

    #[derive(Event, Debug, PartialEq, Eq)]
    pub enum Event {
        Bump(Bump),
    }

    #[derive(Default)]
    pub struct Awaiting {
        pub trace: Vec<&'static str>,
    }

    #[state_machine(
        initial = State::on(0),
        state(derive(Debug, PartialEq, Eq)),
        superstate(derive(Debug, PartialEq, Eq)),
        awaitable
    )]
    impl Awaiting {
        #[state(
            superstate = inner,
            entry_action = enter_on,
            exit_action = exit_on
        )]
        async fn on(counter: &mut u32, event: &Event) -> Outcome<Self> {
            pending_once().await;

            match event {
                Event::Bump(_) => {
                    *counter += 1;

                    Transition(State::off().into(), ())
                }
            }
        }

        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => Handled,
            }
        }

        #[superstate(superstate = outer)]
        async fn inner(counter: &mut u32, event: &Event) -> Outcome<Self> {
            pending_once().await;

            match event {
                Event::Bump(_) => {
                    *counter += 10;

                    Super
                }
            }
        }

        #[superstate]
        fn outer(counter: &u32, event: &Event) -> Outcome<Self> {
            match event {
                Event::Bump(_) => {
                    if *counter == 0 {
                        Handled
                    } else {
                        Transition(State::off().into(), ())
                    }
                }
            }
        }

        #[action]
        async fn enter_on(&mut self) {
            pending_once().await;

            self.trace.push("enter on");
        }

        #[action]
        fn exit_on(&mut self) {
            self.trace.push("exit on");
        }
    }
}

#[test]
fn awaitable_machine_exposes_boundary() {
    use core::pin::pin;
    use core::task::{Context, Waker};

    use awaiting::{Awaiting, Bump, Event, State, Superstate};
    use futures::executor::block_on;
    use sotu::private::{Dispatched, NodeOutcome, TransitionKind};

    let mut storage = Awaiting::default();
    let mut state = State::on(7);

    assert_eq!(
        <Awaiting as AwaitableSubmachine>::state_depth(&mut state),
        3
    );
    assert_eq!(
        <Awaiting as AwaitableSubmachine>::state_depth(&mut State::off()),
        1
    );
    assert!(<Awaiting as AwaitableSubmachine>::state_same(
        &state,
        &State::on(8)
    ));
    assert!(!<Awaiting as AwaitableSubmachine>::state_same(
        &state,
        &State::off()
    ));

    // The walk up the hierarchy consumes each superstate and moves the
    // borrowed storage into its parent.
    let Some(mut inner) = <Awaiting as AwaitableSubmachine>::state_superstate(&mut state) else {
        panic!("`on` has no superstate");
    };

    assert_eq!(
        <Awaiting as AwaitableSubmachine>::superstate_depth(&inner),
        2
    );

    // An awaitable dispatch awaits the handler, so it suspends once.
    let dispatched = {
        let mut context = Context::from_waker(Waker::noop());
        let mut unit = ();

        let mut dispatch = pin!(<Awaiting as AwaitableSubmachine>::dispatch_superstate(
            &mut inner,
            &mut storage,
            Event::Bump(Bump),
            &mut unit,
        ));

        assert!(dispatch.as_mut().poll(&mut context).is_pending());

        block_on(dispatch)
    };

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Super,
            event: Event::Bump(Bump),
        }
    );

    let Some(outer) = <Awaiting as AwaitableSubmachine>::superstate_parent(inner) else {
        panic!("`inner` has no parent");
    };

    assert_eq!(
        <Awaiting as AwaitableSubmachine>::superstate_depth(&outer),
        1
    );
    assert!(matches!(&outer, Superstate::Outer { counter } if **counter == 17));
    assert!(<Awaiting as AwaitableSubmachine>::superstate_same(
        &outer, &outer
    ));
    assert!(<Awaiting as AwaitableSubmachine>::superstate_parent(outer).is_none());

    let mut reference_storage = Awaiting::default();
    let mut reference_state = State::on(0);

    let expected = block_on(<State as sotu::awaitable::State<Awaiting>>::__dispatch(
        &mut reference_state,
        &mut reference_storage,
        Event::Bump(Bump),
        &mut (),
    ));

    let mut other_state = State::on(0);

    let dispatched = block_on(<Awaiting as AwaitableSubmachine>::dispatch_state(
        &mut other_state,
        &mut storage,
        Event::Bump(Bump),
        &mut (),
    ));

    assert_eq!(
        dispatched,
        Dispatched {
            outcome: NodeOutcome::Transition {
                target: State::off().into(),
                kind: TransitionKind::External,
                handler_offset: 0,
                exits: Some(()),
            },
            event: Event::Bump(Bump),
        }
    );
    assert_eq!(dispatched, expected);
    assert_eq!(other_state, reference_state);

    block_on(<Awaiting as AwaitableSubmachine>::enter_state(
        &mut other_state,
        &mut storage,
        &mut (),
    ));
    block_on(<Awaiting as AwaitableSubmachine>::exit_state(
        &mut other_state,
        &mut storage,
        &mut (),
    ));

    assert_eq!(storage.trace, ["enter on", "exit on"]);
    assert_eq!(
        <Awaiting as AwaitableSubmachine>::state_is_addressed(&other_state, Event::Bump(Bump)),
        (true, Event::Bump(Bump))
    );
    assert_eq!(
        <Awaiting as AwaitableSubmachine>::internal_transition_nesting(
            &mut state,
            &mut other_state,
            1
        ),
        0
    );
}

// MARK: Mounts

mod door {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Door;

    #[derive(Event)]
    pub enum Event {}

    #[state_machine(initial = State::opened())]
    impl Door {
        #[state(superstate = panel)]
        fn opened(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[superstate(superstate = frame)]
        fn panel(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[superstate]
        fn frame(event: &Event) -> Outcome<Self> {
            match *event {}
        }
    }
}

mod hall {
    use sotu::prelude::*;

    use super::door;

    #[derive(Default)]
    pub struct Hall {
        pub loading_door: Option<door::Door>,
        pub lobby_door: Option<door::Door>,
    }

    #[state_machine(initial = State::idle())]
    impl Hall {
        #[state]
        fn idle() -> Outcome<Self> {
            Handled
        }

        #[submachine(machine = door::Door, field = loading_door, superstate = region)]
        fn loading() -> Outcome<Self> {
            Handled
        }

        #[submachine(machine = door::Door, field = lobby_door)]
        fn lobby() -> Outcome<Self> {
            Handled
        }

        #[superstate]
        fn region() -> Outcome<Self> {
            Handled
        }
    }
}

fn chain_length(superstate: hall::Superstate<'_>) -> usize {
    let mut length = 1;
    let mut current = superstate;

    while let Some(parent) = <hall::Hall as AwaitableSubmachine>::superstate_parent(current) {
        length += 1;
        current = parent;
    }

    length
}

#[test]
fn superstate_depth_is_static_per_variant() {
    use hall::Superstate::{Loading, Lobby, Region};
    use sotu::SubmachineNode::{Inner, Mount};

    let depth = |superstate| <hall::Hall as AwaitableSubmachine>::superstate_depth(&superstate);

    // A mount is as deep as the superstates that enclose it, and the
    // superstates of its child count on top of the mount node.
    assert_eq!(depth(Region {}), 1);
    assert_eq!(depth(Loading(Mount)), 2);
    assert_eq!(depth(Loading(Inner(door::Superstate::Frame {}))), 3);
    assert_eq!(depth(Loading(Inner(door::Superstate::Panel {}))), 4);
    assert_eq!(depth(Lobby(Mount)), 1);
    assert_eq!(depth(Lobby(Inner(door::Superstate::Frame {}))), 2);
    assert_eq!(depth(Lobby(Inner(door::Superstate::Panel {}))), 3);

    // The static depth of a variant is the length of the chain of parents
    // that is built above it.
    assert_eq!(chain_length(Region {}), 1);
    assert_eq!(chain_length(Loading(Mount)), 2);
    assert_eq!(chain_length(Loading(Inner(door::Superstate::Frame {}))), 3);
    assert_eq!(chain_length(Loading(Inner(door::Superstate::Panel {}))), 4);
    assert_eq!(chain_length(Lobby(Mount)), 1);
    assert_eq!(chain_length(Lobby(Inner(door::Superstate::Frame {}))), 2);
    assert_eq!(chain_length(Lobby(Inner(door::Superstate::Panel {}))), 3);

    // A leaf is one level deeper than its superstate.
    let mut opened = hall::State::loading(door::State::opened());

    let Some(superstate) = <hall::Hall as AwaitableSubmachine>::state_superstate(&mut opened)
    else {
        panic!("a mounted leaf has a superstate");
    };

    assert_eq!(
        <hall::Hall as AwaitableSubmachine>::superstate_depth(&superstate),
        4
    );
    assert_eq!(
        <hall::Hall as AwaitableSubmachine>::state_depth(&mut opened),
        5
    );
}
