//! Snapshots of the code that the macros generate and of the errors that they
//! report.
//!
//! Each input under `tests/expand/pass/` is expanded and compared with its
//! snapshot, and the expansion has to compile. Each input under
//! `tests/expand/fail/` has to fail, and its snapshot is the complete output of
//! the compiler. The output shows an error of the compiler for the code that
//! the macros generate, such as a missing trait implementation or a type
//! mismatch. No input shows only an error that a macro reports itself, because
//! the unit tests of the macros assert the message and the span of each such
//! error. The snapshots depend on the compiler version and on the version
//! of `cargo-expand`, so that the repository pins both. Write the snapshots
//! again with `TRYEXPAND=overwrite cargo test --test expand`, and read each
//! change before it is committed.
//!
//! The suite needs the macros, because each input uses them. Without the
//! feature `macros` the file has no test.

#![cfg(feature = "macros")]

/// The directory of the inputs that expand without an error. Each one is a
/// smoke test of one part of the macros. The directory holds at most five
/// inputs, because each snapshot makes a change of the generator more expensive
/// to review.
const PASS_DIRECTORY: &str = "tests/expand/pass";

/// The environment variable that turns incremental compilation on or off.
///
/// The number of errors in the last line of a failure snapshot changes with
/// incremental compilation: the compiler counts some duplicate errors only in
/// an incremental build. Local builds are incremental by default, and the CI
/// builds are not. Thus the suite turns incremental compilation off for each
/// build, and the snapshots are the same in each environment.
const INCREMENTAL_ENV: (&str, &str) = ("CARGO_INCREMENTAL", "0");

/// One test function runs both groups, because each group builds a project
/// with the dependencies of this crate in the target directory. Two test
/// functions would build in parallel in the same directory.
#[test]
fn expansions_match_their_snapshots() {
    let (key, value) = INCREMENTAL_ENV;

    tryexpand::expand([format!("{PASS_DIRECTORY}/*.rs")])
        .env(key, value)
        .and_check()
        .expect_pass();

    // The compiler checks the failing inputs, and an expansion alone does not
    // show the errors of the compiler, such as an error about a missing impl
    // in the generated code.
    tryexpand::check(["tests/expand/fail/*.rs"])
        .env(key, value)
        .expect_fail();
}
