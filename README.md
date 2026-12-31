# SOTU – State of the Union

## Failures

UML specifies no failure semantics. Its rules describe a run in which no behavior fails and no step stops before its end. In SOTU, a function of a machine can fail, and the machine can recover from the failure. An awaitable step can also be dropped before it finishes. The rules for these cases are an extension of UML. The extension does not change a run in which every function succeeds and every step finishes.

## Submachine states

A submachine state runs a child machine. The child is a machine in its own right, and it never sees its parent. The parent keeps the child in a field of the type `Submachine<C>`. The field holds the data, the configuration and the history of the child. The variant of the submachine state in the `State` type of the parent is a unit variant. To read the state of the child, call `state()` on the field.

When the parent exits the submachine state, or when a transition of the child goes to an exit point, the field keeps the leaf of the child, with its data, as a record. A deep history of the parent that restores the submachine state enters the child at this leaf. Each other entry of the state and the end of the run drop the record. The record is lost if the entry behavior of the submachine state fails, also when a deep history restores the state. It is also lost if a behavior of the child fails during the restore, or if the parent later abandons the restored child without an exit.

A child that has exit points needs a continuation. The continuation is a function without receiver that maps an exit point of the child to a target of the parent. It cannot fail and it reads no state. To decide at run time, map the exit point to a choice. If the continuation maps an exit point to the terminate pseudostate, the child and the submachine state exit, and the machine ends without further exit behaviors. The child can also reach an exit point while the parent enters it, and the continuation applies in the same way. It also applies if the recovery of the child ends at an exit point. The parent then continues and does not recover, and the caller still receives the error of the child. If a behavior of the continuation fails, the parent recovers, and the caller receives this later error.

`Submachine::discard` drops the configuration or the record of the child without exit behaviors and keeps its history. `Submachine::reset` drops the configuration, the record and the history. The documentation of the module `sotu::submachine` has the full rules.

The valve in this example leaves through the exit point `Closed`. The continuation `after_valve` maps this exit point to the state `Idle` of the plant:

```rust
use sotu::prelude::*;
use sotu::Submachine;

mod valve {
    use sotu::prelude::*;

    pub struct Turn;

    #[derive(Event)]
    pub enum Knob {
        Turn(Turn),
    }

    pub enum Exit {
        Closed,
    }

    #[derive(Default)]
    pub struct Valve;

    #[state_machine(initial = State::Shut, exit_point = Exit, derive(Debug, PartialEq))]
    impl Valve {
        #[state]
        fn shut(event: &Knob) -> Outcome<Self> {
            match event {
                Knob::Turn(_) => Transition(State::Open.into()),
            }
        }

        #[state]
        fn open(event: &Knob) -> Outcome<Self> {
            match event {
                Knob::Turn(_) => Transition(Target::exit(Exit::Closed)),
            }
        }
    }
}

pub struct Start;

#[derive(Event)]
pub enum Signal {
    Start(Start),
    Turn(valve::Turn),
}

pub struct Plant {
    valve: Submachine<valve::Valve>,
}

#[state_machine(initial = State::Idle, derive(Debug, PartialEq))]
impl Plant {
    #[state]
    fn idle(event: &Signal) -> Outcome<Self> {
        match event {
            Signal::Start(_) => Transition(State::running()),
            Signal::Turn(_) => Unhandled,
        }
    }

    #[submachine_state(machine = valve::Valve, field = valve, exit_point = after_valve)]
    fn running() -> Outcome<Self> {
        Unhandled
    }

    fn after_valve(exit_point: valve::Exit) -> Target<Self> {
        match exit_point {
            valve::Exit::Closed => State::Idle.into(),
        }
    }
}

fn main() {
    let valve = Submachine::new(valve::Valve);
    let mut plant = Plant { valve }.state_machine().init(&mut ());

    let response = plant.handle(Signal::Start(Start), &mut ());
    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(plant.state(), Some(&State::Running));
    assert_eq!(plant.valve.state(), Some(&valve::State::Shut));

    let response = plant.handle(Signal::Turn(valve::Turn), &mut ());
    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(plant.valve.state(), Some(&valve::State::Open));

    let response = plant.handle(Signal::Turn(valve::Turn), &mut ());
    assert!(matches!(response, Ok(Response::Transitioned)));
    assert_eq!(plant.state(), Some(&State::Idle));
    assert_eq!(plant.valve.state(), None);
}
```
