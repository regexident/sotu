# sotu: state of the union

Composable hierarchical state machines for Rust.

## State Machine

The storage is an ordinary struct. Each function marked `#[state]` becomes a variant of the generated `State` enum, and every event is a type of its own.

```rust
use sotu::prelude::*;

#[derive(Default)]
struct Lamp {
    toggles: u32,
}

struct Toggle;

#[derive(Event)]
enum Event {
    Toggle(Toggle),
}

#[state_machine(initial = State::off(), state(derive(PartialEq, Debug)))]
impl Lamp {
    #[state]
    fn off(&mut self, event: &Event) -> Outcome<Self> {
        match event {
            Event::Toggle(_) => {
                self.toggles += 1;

                Transition(State::on().into(), ())
            }
        }
    }

    #[state]
    fn on(&mut self, event: &Event) -> Outcome<Self> {
        match event {
            Event::Toggle(_) => {
                self.toggles += 1;

                Transition(State::off().into(), ())
            }
        }
    }
}

let mut machine = Lamp::default().state_machine();

machine.handle(Toggle, &mut ());
machine.handle(Toggle, &mut ());

assert_eq!(machine.state(), &State::Off {});
assert_eq!(machine.toggles, 2);
```

The second field of `Transition` is its effect, a value that runs between the exit and the entry actions of the transition. The effect of a machine declared with `#[state_machine]` is `()` unless the machine declares `effect = Type`.

## Hierarchical State Machine

A washer mounts a door while it loads. The door is a complete machine with its own exit point. The washer lists the door's `Close` event in its own event enum, and its `exit_point_handler` turns the door's exit into a transition of the washer. The washer holds the door in an `Option` field, so leaving the mount drops it.

```rust
mod door {
    use sotu::prelude::*;

    pub struct Close;

    #[derive(Event)]
    pub enum Event {
        Close(Close),
    }

    pub enum DoorExit {
        Closed,
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(initial = State::opened(), exit_point = DoorExit)]
    impl Door {
        #[state]
        fn opened(event: &Event) -> Outcome<Self> {
            match event {
                Event::Close(_) => Transition(Target::ExitPoint(DoorExit::Closed), ()),
            }
        }
    }
}

mod washer {
    use sotu::prelude::*;

    use super::door;

    pub struct Start;
    pub struct Tick;

    #[derive(Event)]
    pub enum Event {
        Start(Start),
        Close(door::Close),
        Tick(Tick),
    }

    #[derive(Default)]
    pub struct Washer {
        pub door: Option<door::Door>,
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
        fn washing(event: &Event) -> Outcome<Self> {
            match event {
                Event::Tick(_) => Transition(State::idle().into(), ()),
                Event::Start(_) | Event::Close(_) => Super,
            }
        }
    }
}

use sotu::prelude::*;
use washer::{Start, State, Tick, Washer};

fn main() {
    let mut machine = Washer::default().state_machine();
    
    machine.handle(Start, &mut ());
    
    assert!(matches!(machine.state(), State::Loading(door::State::Opened {})));
    
    machine.handle(door::Close, &mut ());
    
    assert!(machine.door.is_none());
    assert!(matches!(machine.state(), State::Washing {}));
    
    machine.handle(Tick, &mut ());
    
    assert!(matches!(machine.state(), State::Idle {}));
}
```

While the door is mounted, the washer's state embeds the door's state.
`Superstate::loading()` returns a target that names the mount itself, and the
machine enters the mount at the door's initial state.

## Transition Effects

An effect is a value that a transition carries from its handler to the machine. The machine declares its type with `effect = Type` and interprets every effect in its single `#[effect_handler]`, which receives the storage like any other handler. A transition runs the exit actions of the states it leaves, then its effect, then the entry actions of the states it enters. In the sample below the effect lands between the two actions.

```rust
use sotu::prelude::*;

#[derive(Default)]
struct Washer {
    log: Vec<&'static str>,
}

struct Start;

#[derive(Event)]
enum Event {
    Start(Start),
}

enum Effect {
    Fill,
}

#[state_machine(initial = State::idle(), effect = Effect)]
impl Washer {
    #[state(exit_action = exit_idle)]
    fn idle(event: &Event) -> Outcome<Self> {
        match event {
            Event::Start(_) => Transition(State::washing().into(), Effect::Fill),
        }
    }

    #[state(entry_action = enter_washing)]
    fn washing(event: &Event) -> Outcome<Self> {
        match event {
            Event::Start(_) => Handled,
        }
    }

    #[action]
    fn exit_idle(&mut self) {
        self.log.push("exit idle");
    }

    #[action]
    fn enter_washing(&mut self) {
        self.log.push("enter washing");
    }

    #[effect_handler]
    fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::Fill => self.log.push("fill"),
        }
    }
}

let mut machine = Washer::default().state_machine();

machine.handle(Start, &mut ());

assert_eq!(machine.log, ["exit idle", "fill", "enter washing"]);
```

## Termination

A machine terminates either through an exit point at its root or through `Target::Terminate`. A root exit point runs the exit action of every active level. `Target::Terminate` can be returned by any handler or exit point handler at any depth. It runs the effect of the transition, terminates the whole root machine, runs no exit action, exit point handler or transition hook, and drops mounted `Option` instances innermost first. As an exception, an exit point handler that returns it first runs the exit actions of the levels below its mount node. The `handle` method returns the `Termination` record, either `Exited(x)` or `Terminated`, from the call that terminated the machine. A terminated machine ignores events until `restart` returns it to its initial state.

## Feature flags

| Feature  | Default | Effect |
|----------|---------|--------|
| `macros` | yes | Re-exports `#[state_machine]`, its item attributes and `#[derive(Event)]`. |
| `async`  | no  | Adds the `awaitable` module and lets handlers, actions and hooks be `async fn`. |
| `serde`  | no  | Implements `Serialize` for the machine wrappers, and `Deserialize` for the uninitialized and lazily initialized ones. |

## License

Licensed under `MIT OR Apache-2.0`. See `LICENSE-MIT` and `LICENSE-APACHE`.
