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

## Initial Transitions

The transition that leaves the initial pseudostate of a machine or a superstate can carry an effect too. Name an `#[initial]` function with `initial = function` and return the target together with the effect. The effect of the machine's own initial transition runs through the effect handler on every initialization and restart, before the first entry action. A machine restored from serialized data runs no initial effect.

```rust
use sotu::prelude::*;

#[derive(Default)]
struct Lamp {
    log: Vec<&'static str>,
}

enum Effect {
    Boot,
}

#[state_machine(initial = start, effect = Effect)]
impl Lamp {
    #[initial]
    fn start() -> (StateTarget<Self>, Effect) {
        (Superstate::powered().into(), Effect::Boot)
    }

    #[superstate(initial = State::on(), entry_action = enter_powered)]
    fn powered(event: &()) -> Outcome<Self> {
        Super
    }

    #[state(superstate = powered, entry_action = enter_on)]
    fn on(event: &()) -> Outcome<Self> {
        Super
    }

    #[action]
    fn enter_powered(&mut self) {
        self.log.push("enter powered");
    }

    #[action]
    fn enter_on(&mut self) {
        self.log.push("enter on");
    }

    #[effect_handler]
    fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::Boot => self.log.push("boot"),
        }
    }
}

let machine = Lamp::default().uninitialized_state_machine().init(&mut ());

assert_eq!(machine.log, ["boot", "enter powered", "enter on"]);
assert!(matches!(machine.state(), State::On {}));
```

## Entry Points

A machine that is mounted by others can offer entry points, which are named ways in other than its initial state. The child declares them with `entry_point = Type` and one `#[entry_point_handler]` that returns the target inside the child and the effect of the transition. The parent enters through one with `Superstate::name_via(entry_point)`. The mount's entry action runs first, then the entry effect, and the child's initial state is skipped.

```rust
mod door {
    use sotu::prelude::*;

    #[derive(Event)]
    pub enum Event {}

    pub enum DoorEntry {
        Ajar,
    }

    pub enum DoorEffect {
        Creak,
    }

    #[derive(Default)]
    pub struct Door;

    #[state_machine(
        initial = State::opened(),
        entry_point = DoorEntry,
        effect = DoorEffect,
        context = Vec<&'static str>,
    )]
    impl Door {
        #[entry_point_handler]
        fn enter(entry_point: DoorEntry) -> (StateTarget<Self>, DoorEffect) {
            match entry_point {
                DoorEntry::Ajar => (State::ajar().into(), DoorEffect::Creak),
            }
        }

        #[state(entry_action = enter_opened)]
        fn opened(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[state(entry_action = enter_ajar)]
        fn ajar(event: &Event) -> Outcome<Self> {
            match *event {}
        }

        #[action]
        fn enter_opened(context: &mut Vec<&'static str>) {
            context.push("enter opened");
        }

        #[action]
        fn enter_ajar(context: &mut Vec<&'static str>) {
            context.push("enter ajar");
        }

        #[effect_handler]
        fn apply(effect: &DoorEffect, context: &mut Vec<&'static str>) {
            match effect {
                DoorEffect::Creak => context.push("creak"),
            }
        }
    }
}

mod hall {
    use sotu::prelude::*;

    use super::door;

    pub struct Enter;

    #[derive(Event)]
    pub enum Event {
        Enter(Enter),
    }

    #[derive(Default)]
    pub struct Hall {
        pub door: Option<door::Door>,
    }

    #[state_machine(initial = State::outside(), context = Vec<&'static str>)]
    impl Hall {
        #[state]
        fn outside(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter(_) => Transition(
                    Superstate::doorway_via(door::DoorEntry::Ajar).into(),
                    (),
                ),
            }
        }

        #[submachine(machine = door::Door, field = door, entry_action = enter_doorway)]
        fn doorway(event: &Event) -> Outcome<Self> {
            match event {
                Event::Enter(_) => Super,
            }
        }

        #[action]
        fn enter_doorway(context: &mut Vec<&'static str>) {
            context.push("enter doorway");
        }
    }
}

use sotu::prelude::*;
use hall::{Enter, Hall, State};

fn main() {
    let mut log = Vec::new();
    let mut machine = Hall::default().state_machine();

    machine.handle(Enter, &mut log);

    assert_eq!(log, ["enter doorway", "creak", "enter ajar"]);
    assert!(matches!(machine.state(), State::Doorway(door::State::Ajar {})));
}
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
