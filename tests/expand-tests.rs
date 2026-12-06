// MARK: Helpers

/// Applies the stderr normalizations shared by every fail test to a `tryexpand`
/// suite.
///
/// Row and column numbers in the compiler output move whenever a fixture or
/// the crate's source changes, so they are replaced with placeholders. The
/// number of errors that cargo reports for awaitable and submachine bounds
/// includes duplicates that rustc suppresses, and how many of those it counts
/// differs between host platforms, so it is replaced with a placeholder as well.
/// Diagnostics that point into the standard library name the toolchain's host
/// directory together with its absolute location on disk, so both are dropped
/// to keep snapshots identical across hosts.
///
/// The host path is matched in a single pass because a later filter would
/// otherwise rewrite the replacement produced by an earlier one.
///
/// This is a macro rather than a function because the suite builder types are
/// private to `tryexpand`, so no function signature can name them.
macro_rules! apply_filters_stderr {
    ($suite:expr) => {
        $suite
            .filter_stderr(r"\.rs:\d+:\d+", ".rs:<ROW>:<COL>")
            .filter_stderr(r"due to \d+ previous errors", "due to <N> previous errors")
            .filter_stderr(
                r"/[^ \n]*/toolchains/[^/]+/lib/rustlib/",
                "/toolchain/lib/rustlib/",
            )
    };
}

mod event {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/event/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/event/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod state_machine {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/state_machine/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/state_machine/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod state {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/state/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/state/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod superstate {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/superstate/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/superstate/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod submachine {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/submachine/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/submachine/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod action {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/action/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/action/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod effect {
    #[test]
    pub fn pass() {
        // One suite builds with one set of features, and only the input with an
        // `async` effect handler needs `async`.
        tryexpand::expand([
            "tests/expand-tests/effect/pass/handler_forms.rs",
            "tests/expand-tests/effect/pass/mount_with_effects.rs",
        ])
        .and_check();

        tryexpand::expand(["tests/expand-tests/effect/pass/async_effect_handler.rs"])
            .args(["--features", "async"])
            .and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/effect/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod entry_point {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/entry_point/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/entry_point/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod initial {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/initial/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/initial/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod api {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/api/pass/**/*.rs"]).and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/api/fail/**/*.rs"]).and_check()
        )
        .expect_fail();
    }
}

mod serde {
    #[test]
    pub fn pass() {
        // The expansion crate sees only the regular dependencies, which do not
        // enable the derive macros of `serde`. Their expansions name a private
        // module of `serde` that carries its release number.
        tryexpand::expand(["tests/expand-tests/serde/pass/**/*.rs"])
            .args(["--features", "serde,serde/derive"])
            .filter_stdout(r"__private\d+", "__private")
            .and_check();
    }
}

mod awaitable {
    #[test]
    pub fn pass() {
        tryexpand::expand(["tests/expand-tests/awaitable/pass/**/*.rs"])
            .args(["--features", "async"])
            .and_check();
    }

    #[test]
    pub fn fail() {
        apply_filters_stderr!(
            tryexpand::expand(["tests/expand-tests/awaitable/fail/**/*.rs"])
                .args(["--features", "async"])
                .and_check()
        )
        .expect_fail();
    }
}
