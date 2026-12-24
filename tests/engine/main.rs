//! Scenario tests of the engine with hand-written machines.
//!
//! The machines of this crate use only public items of the library, so the
//! crate also shows that a hand-written machine needs no other item. Each file
//! in the directory `scenarios` holds the scenarios of one topic. The module of
//! a driver includes the files and gives them the wrapper types and the helpers
//! that they call, so a scenario file names no item of a driver.
//!
//! Some scenarios test what a release build does after a logic error that a
//! debug build reports with an assertion. They run only with `--release`.

mod awaitable;
mod blocking;
mod machine;
