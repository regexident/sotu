//! Snapshots of the code that the macros generate and of the errors that they
//! report.
//!
//! Each input under `tests/expand/pass/` is expanded and compared with its
//! snapshot, and the expansion has to compile. Each input under
//! `tests/expand/fail/` has to fail, and its snapshot is the complete output of
//! the compiler. The output shows the errors of the macros, the errors of the
//! compiler for the code that the macros generate, and any error that follows
//! from them. The snapshots depend on the compiler version and on the version
//! of `cargo-expand`, so that the repository pins both. Write the snapshots
//! again with `TRYEXPAND=overwrite cargo test --test expand`, and read each
//! change before it is committed.
//!
//! The suite needs the macros, because each input uses them. Without the
//! feature `macros` the file has no test.

#![cfg(feature = "macros")]

use std::collections::BTreeSet;
use std::fs;

/// The directory of the inputs that expand without an error.
const PASS_DIRECTORY: &str = "tests/expand/pass";

/// The inputs that expand without an error. Each one is a smoke test of one
/// part of the macros, and the suite has no others, because each snapshot makes
/// every change of the generator more expensive to review.
const PASS_INPUTS: [&str; 5] = ["flat", "hierarchy", "composition", "awaitable", "event"];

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
    // that follows from an error of a macro.
    tryexpand::check(["tests/expand/fail/*.rs"])
        .env(key, value)
        .expect_fail();
}

#[test]
fn pass_inputs_are_among_the_five_that_the_suite_allows() {
    let inputs: BTreeSet<String> = fs::read_dir(PASS_DIRECTORY)
        .expect("the directory of the pass inputs exists")
        .map(|entry| entry.expect("the directory can be read").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?;

            // The snapshot of an expansion has the name of its input, followed
            // by `.out.rs`.
            (!name.contains('.')).then(|| name.to_owned())
        })
        .collect();
    let allowed: BTreeSet<String> = PASS_INPUTS.map(str::to_owned).into();

    assert!(
        inputs.is_subset(&allowed),
        "the pass inputs {inputs:?} are not among {allowed:?}"
    );
}
