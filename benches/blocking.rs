//! Benchmarks of blocking machines built by `#[state_machine]`.
//!
//! Each scenario drives one machine through a fixed cycle of events, so every
//! iteration starts and ends in the same configuration. "benches/awaitable.rs"
//! defines the same scenarios for awaitable machines.
//!
//! Run them with `cargo bench --bench blocking`.

use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use sotu::prelude::*;

// MARK: Flat

mod flat {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Switch;

    #[state_machine(initial = State::off())]
    impl Switch {
        #[state]
        fn off() -> Outcome<Self> {
            Transition(State::on().into(), ())
        }

        #[state]
        fn on() -> Outcome<Self> {
            Transition(State::off().into(), ())
        }
    }
}

// MARK: Hierarchy

mod hierarchy {
    use sotu::prelude::*;

    pub struct Bubble;

    pub struct Cross;

    #[derive(Event)]
    pub enum Event {
        Bubble(Bubble),
        Cross(Cross),
    }

    /// Two leaves, each three superstates deep, whose chains meet only at
    /// `top`.
    #[derive(Default)]
    pub struct Tree {
        pub bubbles: u32,
    }

    #[state_machine(initial = State::left())]
    impl Tree {
        #[state(superstate = left_inner)]
        fn left(event: &Event) -> Outcome<Self> {
            match event {
                Event::Cross(_) => Transition(State::right().into(), ()),
                Event::Bubble(_) => Super,
            }
        }

        #[state(superstate = right_inner)]
        fn right(event: &Event) -> Outcome<Self> {
            match event {
                Event::Cross(_) => Transition(State::left().into(), ()),
                Event::Bubble(_) => Super,
            }
        }

        #[superstate(superstate = left_middle)]
        fn left_inner() -> Outcome<Self> {
            Super
        }

        #[superstate(superstate = top)]
        fn left_middle() -> Outcome<Self> {
            Super
        }

        #[superstate(superstate = right_middle)]
        fn right_inner() -> Outcome<Self> {
            Super
        }

        #[superstate(superstate = top)]
        fn right_middle() -> Outcome<Self> {
            Super
        }

        #[superstate]
        fn top(&mut self, event: &Event) -> Outcome<Self> {
            match event {
                Event::Bubble(_) => {
                    self.bubbles += 1;

                    Handled
                }
                Event::Cross(_) => Super,
            }
        }
    }
}

// MARK: Benchmarks

fn flat(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = flat::Switch.state_machine();

    group.bench_function("flat", |bencher| {
        bencher.iter(|| {
            black_box(machine.step(&mut ()));
        });
    });
}

fn hierarchy(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = hierarchy::Tree::default().state_machine();

    group.bench_function("hierarchy", |bencher| {
        bencher.iter(|| {
            black_box(machine.handle(hierarchy::Bubble, &mut ()));
            black_box(machine.handle(hierarchy::Cross, &mut ()));
            black_box(machine.handle(hierarchy::Cross, &mut ()));
        });
    });
}

fn blocking(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("blocking");

    flat(&mut group);
    hierarchy(&mut group);

    group.finish();
}

criterion_group!(benches, blocking);
criterion_main!(benches);
