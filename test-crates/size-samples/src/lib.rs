//! Machines that "scripts/size-report.sh" measures.
//!
//! Each sample is a machine with trivial behaviors, so that the size of the
//! engine dominates the result. A sample has one feature of this crate and one
//! entry function. The function creates the machine on the first call and
//! handles one event on every call. The caller owns the machine, so the
//! compiler cannot see the state of the machine between two calls and keeps
//! the whole engine that the machine needs.
//!
//! The crate also exports the sizes of the machine types as symbols in the
//! section ".layout". The size of such a symbol is the value of `size_of` for
//! the target, and the report reads it with `llvm-nm`. A host program would
//! print the sizes of the host, which are wrong for an embedded target.

#![no_std]

use core::panic::PanicInfo;

/// Exports `size_of::<$type>()` as the size of the symbol `$name`.
///
/// The section is not one that the report counts as code or data, and nothing
/// reads the value of the static.
// The attributes keep the symbol name and the section. They are `unsafe`
// attributes in edition 2024, and neither one makes the code unsafe.
#[cfg(any(feature = "flat", feature = "flat_fallible", feature = "hierarchy"))]
macro_rules! export_size {
    ($name:ident, $type:ty) => {
        #[unsafe(no_mangle)]
        #[unsafe(link_section = ".layout")]
        pub static $name: [u8; size_of::<$type>()] = [0; size_of::<$type>()];
    };
}

/// Maps the answer of a machine to a number that is different for each kind of
/// answer.
///
/// The entry functions return this number, so that the compiler keeps the code
/// that tells the answers apart.
#[cfg(any(feature = "flat", feature = "flat_fallible", feature = "hierarchy"))]
fn response_code<M: sotu::Machine>(result: Result<sotu::Response<M>, sotu::Failure<M>>) -> u8 {
    use sotu::Response;

    match result {
        Ok(Response::Consumed) => 1,
        Ok(Response::Transitioned) => 2,
        Ok(Response::Discarded) => 3,
        Ok(Response::Deferred(_)) => 4,
        Ok(Response::Terminated) => 5,
        Err(_) => 0,
    }
}

#[cfg(feature = "flat")]
pub mod flat;

#[cfg(feature = "flat_fallible")]
pub mod flat_fallible;

#[cfg(feature = "hierarchy")]
pub mod hierarchy;

// A staticlib for a target without an operating system needs a panic handler.
// The machines have no panic path, so the loop is only there to link.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
