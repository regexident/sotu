//! Machines with primitive leaves and exit points that implement only
//! [`Machine`], for tests of the vocabulary that needs no running machine.

use sotu::{Machine, StateTarget};

/// A machine whose leaf states are bytes.
pub struct Bytes;

impl Machine for Bytes {
    type State = u8;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = u8;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(0)
    }
}

/// A machine whose leaf states are words, as a parent of [`Bytes`] has them.
pub struct Words;

impl Machine for Words {
    type State = u16;
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type ExitPoint = u8;
    type Effect = ();
    type Mounts = ();

    fn initial() -> StateTarget<Self> {
        StateTarget::new(0)
    }
}
