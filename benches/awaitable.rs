//! Benchmarks of awaitable machines built by `#[state_machine]`.
//!
//! The scenarios are those of "benches/blocking.rs", with every machine
//! declared `awaitable`. No handler or action ever waits, so each future is
//! polled once with a no-op waker and completes, and no executor enters the
//! measurement.
//!
//! Run them with `cargo bench --features async --bench awaitable`.

use std::hint::black_box;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use sotu::prelude::*;

// MARK: Flat

mod flat {
    use sotu::prelude::*;

    #[derive(Default)]
    pub struct Switch;

    #[state_machine(initial = State::off(), awaitable)]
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

    #[state_machine(initial = State::left(), awaitable)]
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

// MARK: Polling

/// Poll `future` once and return its output.
///
/// # Panics
///
/// Panics if `future` is pending, which no machine of these benchmarks causes.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);

    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("a benchmark machine waited"),
    }
}

// MARK: Benchmarks

fn flat(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = flat::Switch.state_machine();

    group.bench_function("flat", |bencher| {
        bencher.iter(|| {
            black_box(ready(machine.step(&mut ())).is_some());
        });
    });
}

fn hierarchy(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = hierarchy::Tree::default().state_machine();

    group.bench_function("hierarchy", |bencher| {
        bencher.iter(|| {
            black_box(ready(machine.handle(hierarchy::Bubble, &mut ())).is_some());
            black_box(ready(machine.handle(hierarchy::Cross, &mut ())).is_some());
            black_box(ready(machine.handle(hierarchy::Cross, &mut ())).is_some());
        });
    });
}

fn awaitable(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("awaitable");

    flat(&mut group);
    hierarchy(&mut group);

    group.finish();
}

criterion_group!(benches, awaitable);
criterion_main!(benches);
