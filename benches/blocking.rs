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

// MARK: Mount

mod door {
    use sotu::prelude::*;

    pub struct Close;

    pub struct Tick;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
        Tick(Tick),
    }

    pub enum DoorExit {
        Closed,
    }

    #[derive(Default)]
    pub struct Door {
        pub openings: u32,
    }

    #[state_machine(initial = State::opened(), exit_point = DoorExit)]
    impl Door {
        #[state(entry_action = count_opening)]
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
                Event::Tick(_) => Super,
            }
        }

        #[action]
        fn count_opening(&mut self) {
            self.openings += 1;
        }
    }
}

mod washer {
    use sotu::prelude::*;

    use super::door;

    pub struct Start;

    #[derive(Event)]
    pub enum Event {
        Start(Start),
        Close(door::Close),
        Tick(door::Tick),
    }

    #[derive(Default)]
    pub struct Washer {
        pub cycles: u32,
        door: Option<door::Door>,
    }

    #[state_machine(initial = State::idle())]
    impl Washer {
        #[state]
        fn idle(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) => Transition(Superstate::loading().into(), ()),
                Event::Close(_) | Event::Tick(_) => Super,
            }
        }

        #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
        fn loading(event: &Event) -> Outcome<Self> {
            match event {
                Event::Start(_) | Event::Close(_) | Event::Tick(_) => Super,
            }
        }

        #[exit_point_handler]
        fn door_exited(exit_point: door::DoorExit) -> Outcome<Self> {
            match exit_point {
                door::DoorExit::Closed => Transition(State::washing().into(), ()),
            }
        }

        #[state]
        fn washing(&mut self, event: &Event) -> Outcome<Self> {
            match event {
                Event::Tick(_) => {
                    self.cycles += 1;

                    Transition(State::idle().into(), ())
                }
                Event::Start(_) | Event::Close(_) => Super,
            }
        }
    }
}

// MARK: Nested Mounts

mod lamp {
    use sotu::prelude::*;

    pub struct Toggle;

    #[derive(Event)]
    pub enum Event {
        Toggle(Toggle),
    }

    #[derive(Default)]
    pub struct Lamp;

    #[state_machine(initial = State::off())]
    impl Lamp {
        #[state]
        fn off(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Transition(State::on().into(), ()),
            }
        }

        #[state]
        fn on(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Transition(State::off().into(), ()),
            }
        }
    }
}

mod floor {
    use sotu::prelude::*;

    use super::lamp;

    #[derive(Event)]
    pub enum Event {
        Toggle(lamp::Toggle),
    }

    #[derive(Default)]
    pub struct Floor {
        lamp: Option<lamp::Lamp>,
    }

    #[state_machine(initial = Superstate::lighting())]
    impl Floor {
        #[submachine(machine = lamp::Lamp, field = lamp)]
        fn lighting(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Super,
            }
        }
    }
}

mod building {
    use sotu::prelude::*;

    use super::{floor, lamp};

    #[derive(Event)]
    pub enum Event {
        Toggle(lamp::Toggle),
    }

    #[derive(Default)]
    pub struct Building {
        floor: Option<floor::Floor>,
    }

    #[state_machine(initial = Superstate::occupied())]
    impl Building {
        #[submachine(machine = floor::Floor, field = floor)]
        fn occupied(event: &Event) -> Outcome<Self> {
            match event {
                Event::Toggle(_) => Super,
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

fn mount(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = washer::Washer::default().state_machine();

    group.bench_function("mount", |bencher| {
        bencher.iter(|| {
            black_box(machine.handle(washer::Start, &mut ()));
            black_box(machine.handle(door::Close, &mut ()));
            black_box(machine.handle(door::Tick, &mut ()));
        });
    });
}

fn mount_nested(group: &mut BenchmarkGroup<'_, WallTime>) {
    let mut machine = building::Building::default().state_machine();

    group.bench_function("mount_nested", |bencher| {
        bencher.iter(|| {
            black_box(machine.handle(lamp::Toggle, &mut ()));
        });
    });
}

fn blocking(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("blocking");

    flat(&mut group);
    hierarchy(&mut group);
    mount(&mut group);
    mount_nested(&mut group);

    group.finish();
}

criterion_group!(benches, blocking);
criterion_main!(benches);
