//! The tests of the awaitable driver.
//!
//! The file `suspension` tests the properties that only a suspending engine
//! has, and the file `dropped` tests the steps whose future is dropped. Both
//! poll the futures of the wrappers by hand.

use std::vec::Vec;

use sotu::Never;
use sotu::awaitable::{StateMachine, Uninitialized};

use pending::block_on;

use crate::machine::{Answer, Call, Destination, Effect, Node, Rig, State, ToDeep};

mod dropped;
mod pending;
mod rig;
mod suspension;

/// The event that moves the active leaf `Deep` to `Beside` with an effect.
fn deep_to_beside() -> [(Node, Answer); 1] {
    [(
        Node::State(State::Deep),
        Answer::Transition(Destination::State(State::Beside), Some(Effect::Taken)),
    )]
}

/// Initializes a machine that never suspends and returns it in `Deep` with an
/// empty trace.
fn started_in_deep() -> (StateMachine<Rig<ToDeep, Never>>, Vec<Call>) {
    let mut trace = Vec::new();
    let machine = block_on(0, Uninitialized::new(Rig::new()).init(&mut trace));

    trace.clear();

    (machine, trace)
}
