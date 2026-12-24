//! The tests of the awaitable driver.
//!
//! The file `suspension` tests the properties that only a suspending engine
//! has. It polls the futures of the wrappers by hand.

mod pending;
mod rig;
mod suspension;
