//! Tests of the data of a state: the further parameters of the functions of a
//! state, which become the fields of its variant of `State`.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

// MARK: Counter

mod counter {
    use super::*;

    /// The context of the counter: a log that the caller owns.
    pub struct Log<'ctx, 'data: 'ctx> {
        pub lines: &'ctx mut Vec<(&'data str, u32)>,
    }

    /// The events of the counter.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum Tick {
        Add,
        Stop,
        Restart(u32),
    }

    /// A machine whose state `counting` has the data `count`.
    pub struct Counter;

    #[state_machine(
        initial = State::Counting { count: 5 },
        event = tick: Tick,
        context = log: Log<'ctx, 'data>,
        derive(Debug, PartialEq),
    )]
    impl Counter {
        #[state(entry = begin, exit = finish)]
        fn counting(tick: &Tick, count: &mut u32) -> Outcome<Self> {
            match tick {
                Tick::Add => {
                    *count += 1;

                    Handled
                }
                Tick::Stop => Transition(State::Done.into()),
                Tick::Restart(_) => Unhandled,
            }
        }

        #[state]
        fn done(tick: &Tick) -> Outcome<Self> {
            match tick {
                Tick::Restart(start) => Transition(State::Counting { count: *start }.into()),
                Tick::Add | Tick::Stop => Unhandled,
            }
        }

        fn begin(count: &u32, log: &mut Log<'_, '_>) {
            log.lines.push(("begin", *count));
        }

        fn finish(log: &mut Log<'_, '_>, count: &u32) {
            log.lines.push(("finish", *count));
        }
    }
}

#[test]
fn state_is_entered_with_its_data_and_the_exit_behavior_sees_the_final_value() {
    use counter::{Counter, Log, State, Tick};

    let mut lines = Vec::new();
    let mut log = Log { lines: &mut lines };
    let mut machine = Counter.state_machine().init(&mut log);

    let _ = machine
        .handle(Tick::Add, &mut log)
        .expect("counter cannot fail");
    let _ = machine
        .handle(Tick::Add, &mut log)
        .expect("counter cannot fail");

    assert_eq!(machine.state(), Some(&State::Counting { count: 7 }));

    let _ = machine
        .handle(Tick::Stop, &mut log)
        .expect("counter cannot fail");

    assert_eq!(machine.state(), Some(&State::Done));
    assert_eq!(lines, [("begin", 5), ("finish", 7)]);
}

#[test]
fn target_that_names_the_state_gives_the_data_that_the_entry_behavior_sees() {
    use counter::{Counter, Log, State, Tick};

    let mut lines = Vec::new();
    let mut log = Log { lines: &mut lines };
    let mut machine = Counter.state_machine().init(&mut log);

    let _ = machine
        .handle(Tick::Stop, &mut log)
        .expect("counter cannot fail");
    let _ = machine
        .handle(Tick::Restart(40), &mut log)
        .expect("counter cannot fail");
    let _ = machine
        .handle(Tick::Add, &mut log)
        .expect("counter cannot fail");

    assert_eq!(machine.state(), Some(&State::Counting { count: 41 }));
    assert_eq!(lines, [("begin", 5), ("finish", 5), ("begin", 40)]);
}

#[test]
fn derive_key_compares_equal_data_equal_and_unequal_data_unequal() {
    use counter::State;

    assert_eq!(State::Counting { count: 3 }, State::Counting { count: 3 });
    assert_ne!(State::Counting { count: 3 }, State::Counting { count: 4 });
    assert_ne!(State::Counting { count: 0 }, State::Done);
    assert_eq!(
        format!("{:?}", State::Counting { count: 3 }),
        "Counting { count: 3 }"
    );
}

// MARK: Generics

mod stash {
    use core::marker::PhantomData;

    use super::*;

    /// The event of the stash: one item.
    #[derive(Debug)]
    pub struct Item<T>(pub T);

    /// A machine over a lifetime and two type parameters. Only `T` appears in
    /// the data of a state, so that `State` declares `T` and nothing else.
    pub struct Stash<'a, T, U> {
        pub label: &'a str,
        pub kinds: PhantomData<(T, U)>,
    }

    #[state_machine(
        initial = State::Empty,
        event = item: Item<T>,
        derive(Debug, PartialEq),
    )]
    impl<'a, T: Copy + Default, U> Stash<'a, T, U> {
        #[state]
        fn empty(item: &Item<T>) -> Outcome<Self> {
            Transition(
                State::Holding {
                    items: vec![item.0],
                }
                .into(),
            )
        }

        #[state(exit = report)]
        fn holding(item: &Item<T>, items: &mut Vec<T>) -> Outcome<Self> {
            items.push(item.0);

            Handled
        }

        fn report(&self, items: &mut Vec<T>) {
            assert!(!self.label.is_empty() && !items.is_empty());

            items.clear();
        }
    }
}

#[test]
fn state_over_a_type_parameter_keeps_the_bounds_and_holds_its_data() {
    use core::marker::PhantomData;

    use stash::{Item, Stash, State};

    let mut machine = Stash::<u8, ()> {
        label: "box",
        kinds: PhantomData,
    }
    .state_machine()
    .init(&mut ());

    let _ = machine
        .handle(Item(4_u8), &mut ())
        .expect("stash cannot fail");
    let _ = machine
        .handle(Item(9_u8), &mut ())
        .expect("stash cannot fail");

    assert_eq!(machine.state(), Some(&State::Holding { items: vec![4, 9] }));
}

// A parameter that only a bound or a `where` clause names is no parameter of
// `State`, because an enum must use each of its parameters. The trait impls
// keep the full generics of the block.

/// The event of the machines with bounds: one value.
#[derive(Debug)]
pub struct Input<T>(pub T);

mod inline {
    use core::marker::PhantomData;

    use super::*;

    /// A machine whose bound names a second parameter, in the parameter list.
    pub struct Inline<T, U> {
        pub converted: Vec<U>,
        pub kinds: PhantomData<T>,
    }

    #[state_machine(initial = State::Empty, event = input: Input<T>, derive(Debug, PartialEq))]
    impl<T: Into<U> + Copy, U> Inline<T, U> {
        #[state]
        fn empty(input: &Input<T>) -> Outcome<Self> {
            Transition(
                State::Holding {
                    items: vec![input.0],
                }
                .into(),
            )
        }

        #[state]
        fn holding(&mut self, input: &Input<T>, items: &mut Vec<T>) -> Outcome<Self> {
            items.push(input.0);
            self.converted.push(input.0.into());

            Handled
        }
    }
}

mod clause {
    use core::marker::PhantomData;

    use super::*;

    /// A machine whose bound names a second parameter, in a `where` clause.
    pub struct Clause<T, U> {
        pub converted: Vec<U>,
        pub kinds: PhantomData<T>,
    }

    #[state_machine(initial = State::Empty, event = input: Input<T>, derive(Debug, PartialEq))]
    impl<T, U> Clause<T, U>
    where
        T: Into<U> + Copy,
        U: Default,
    {
        #[state]
        fn empty(input: &Input<T>) -> Outcome<Self> {
            Transition(
                State::Holding {
                    items: vec![input.0],
                }
                .into(),
            )
        }

        #[state]
        fn holding(&mut self, input: &Input<T>, items: &mut Vec<T>) -> Outcome<Self> {
            items.push(input.0);
            self.converted.push(input.0.into());

            Handled
        }
    }
}

#[test]
fn bound_in_the_parameter_list_that_names_another_parameter_compiles_and_runs() {
    use core::marker::PhantomData;

    use inline::{Inline, State};

    let mut machine = Inline::<u8, u32> {
        converted: Vec::new(),
        kinds: PhantomData,
    }
    .state_machine()
    .init(&mut ());

    let _ = machine
        .handle(Input(1_u8), &mut ())
        .expect("inline cannot fail");
    let _ = machine
        .handle(Input(2_u8), &mut ())
        .expect("inline cannot fail");

    assert_eq!(machine.state(), Some(&State::Holding { items: vec![1, 2] }));
    assert_eq!(machine.converted, [2_u32]);
}

#[test]
fn where_clause_that_names_another_parameter_compiles_and_runs() {
    use core::marker::PhantomData;

    use clause::Clause;

    let mut machine = Clause::<u8, u32> {
        converted: Vec::new(),
        kinds: PhantomData,
    }
    .state_machine()
    .init(&mut ());

    let _ = machine
        .handle(Input(5_u8), &mut ())
        .expect("clause cannot fail");
    let _ = machine
        .handle(Input(6_u8), &mut ())
        .expect("clause cannot fail");

    assert_eq!(machine.converted, [6_u32]);
}

// MARK: Names

mod shadow {
    use super::*;

    /// A machine whose data has the names that the generated code uses for its
    /// own parameters.
    pub struct Shadow;

    #[state_machine(
        initial = State::Holding { event: 0, context: 0, state: 0, error: 0, effect: 0 },
        event = note: u32,
        context = sink: Vec<u32>,
        derive(Debug, PartialEq),
    )]
    impl Shadow {
        #[state]
        fn holding(
            note: &u32,
            sink: &mut Vec<u32>,
            event: &mut u32,
            context: &mut u32,
            state: &mut u32,
            error: &mut u32,
            effect: &mut u32,
        ) -> Outcome<Self> {
            *event += *note;
            *context += 2 * *note;
            *state += 3 * *note;
            *error += 4 * *note;
            *effect += 5 * *note;
            sink.push(*note);

            Handled
        }
    }
}

#[test]
fn fields_that_have_the_names_of_the_generated_parameters_do_not_hide_them() {
    use shadow::{Shadow, State};

    let mut sink = Vec::new();
    let mut machine = Shadow.state_machine().init(&mut sink);

    let _ = machine
        .handle(3_u32, &mut sink)
        .expect("shadow cannot fail");
    let _ = machine
        .handle(1_u32, &mut sink)
        .expect("shadow cannot fail");

    // Each field adds a multiple of the event. A field that hid the event in
    // the call of the handler would add a multiple of the field itself.
    assert_eq!(
        machine.state(),
        Some(&State::Holding {
            event: 4,
            context: 8,
            state: 12,
            error: 16,
            effect: 20
        })
    );
    assert_eq!(sink, [3, 1]);
}
