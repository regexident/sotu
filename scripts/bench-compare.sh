#!/usr/bin/env bash
#
# Compare the run time of the working tree with the run time of a git revision.
#
# Usage:
#
#   bash scripts/bench-compare.sh <revision>
#   bash scripts/bench-compare.sh --help
#
# The revision is anything that "git rev-parse" resolves to a commit, for
# example HEAD, main, a tag or a commit hash. Run the script from any
# directory. It changes to the workspace root.
#
# The script does these steps:
#
# 1. It checks out the revision into a temporary worktree.
# 2. It runs the criterion benchmarks of the worktree and saves the result as a
#    baseline.
# 3. It runs the criterion benchmarks of the working tree against that
#    baseline, and prints the verdict of criterion for each scenario.
# 4. It removes the worktree, also when a step fails.
#
# The working tree can have uncommitted changes. The comparison includes them.
# The step 3 runs the benchmarks of the working tree, so a scenario that the
# revision does not have is measured and has no verdict.
#
# The two runs must not share a target directory. Cargo gives the artifacts of
# the two source trees the same names and compares only modification times, so
# the run of the working tree would use the libraries of the revision. The
# worktree builds into a temporary directory, so each run of the script builds
# the revision from the start. The working tree builds into the directory
# "bench-compare" of the target directory, which only this script uses. The
# target directory is "$CARGO_TARGET_DIR" when CARGO_TARGET_DIR is set, and
# "target" of the workspace otherwise.
#
# Both runs share the directory "criterion" of the target directory, so the run
# of the working tree finds the baseline of the worktree. The baseline of a
# benchmark target has the name
# "compare-<short hash of the revision>-<target>". The targets have scenarios
# with the same names, and criterion keeps the results of a scenario by name, so
# each target needs a baseline of its own. A second run for the same revision
# replaces the baselines. The results of the working tree also stay in the
# criterion directory, as the results of the last run.
#
# Requirements: bash, git, and a Rust toolchain with cargo. The revision needs
# the files benches/blocking.rs and benches/awaitable.rs. A revision from
# before one of these files existed is not a valid argument. The script uses
# the file Cargo.lock of the working tree for the worktree too, so that both
# runs use the same versions of the dependencies. The file is not part of the
# repository.
#
# The numbers of one machine are not stable. Close other programs before the
# run, and run the script again before you trust a small difference.

set -euo pipefail

# The benchmark targets that the script runs. Each one is a file in benches/.
benches=(blocking awaitable)

usage() {
    echo "Usage: bash scripts/bench-compare.sh <revision>"
    echo
    echo "Compare the run time of the working tree with the run time of a git"
    echo "revision. See the header of the script for the details."
}

fail() {
    echo "bench-compare: $1" >&2
    exit 1
}

if [ "$#" -ne 1 ]; then
    usage >&2
    exit 2
fi

if [ "$1" = "--help" ] || [ "$1" = "-h" ]; then
    usage
    exit 0
fi

revision="$1"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$root"

commit="$(git rev-parse --verify --quiet "$revision^{commit}")" ||
    fail "The revision '$revision' is not a commit. Give a branch, a tag or a commit hash."

for bench in "${benches[@]}"; do
    git cat-file -e "$commit:benches/$bench.rs" 2>/dev/null ||
        fail "The revision '$revision' has no file benches/$bench.rs. Give a revision that has the benchmarks."
done

target_dir="${CARGO_TARGET_DIR:-$root/target}"
baseline_prefix="compare-$(git rev-parse --short "$commit")"
scratch=""
worktree_added=0

cleanup() {
    if [ "$worktree_added" -eq 1 ]; then
        if ! git worktree remove --force "$scratch/worktree"; then
            echo "bench-compare: The worktree $scratch/worktree was not removed. Remove it with 'git worktree remove --force'." >&2
        fi
    fi

    if [ -n "$scratch" ]; then
        rm -rf "$scratch"
    fi

    git worktree prune
}

# Without a handler that exits, a signal can end the script before the exit
# trap runs. The handlers make the script exit, and then the exit trap runs.
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

scratch="$(mktemp -d "${TMPDIR:-/tmp}/bench-compare.XXXXXX")"

git worktree add --quiet --detach "$scratch/worktree" "$commit"
worktree_added=1

if [ -f "$root/Cargo.lock" ]; then
    cp "$root/Cargo.lock" "$scratch/worktree/Cargo.lock"
fi

export CRITERION_HOME="$target_dir/criterion"

for bench in "${benches[@]}"; do
    echo "Baseline: benchmark '$bench' at $revision ($commit)"

    log="$scratch/baseline-$bench.log"
    baseline="$baseline_prefix-$bench"

    # The output of the baseline run is long and has no verdict, so the script
    # keeps it in a file and prints it only when the run fails.
    if ! (cd "$scratch/worktree" && CARGO_TARGET_DIR="$scratch/target" cargo bench --quiet --bench "$bench" -- --save-baseline "$baseline") >"$log" 2>&1; then
        cat "$log" >&2
        fail "The baseline run of '$bench' failed."
    fi
done

for bench in "${benches[@]}"; do
    echo
    echo "Working tree: benchmark '$bench' compared with $revision ($commit)"

    log="$scratch/compare-$bench.log"
    baseline="$baseline_prefix-$bench"

    # The option --baseline-lenient lets a scenario that the revision does not
    # have run without a verdict. The option --baseline would stop the run.
    (cd "$root" && CARGO_TARGET_DIR="$target_dir/bench-compare" cargo bench --quiet --bench "$bench" -- --baseline-lenient "$baseline") 2>&1 | tee "$log"

    # Criterion prints one "change:" line for each scenario with a baseline.
    # None means that the baseline was not found, and the run compared nothing.
    if ! grep -q "change:" "$log"; then
        fail "The run of '$bench' compared no scenario with the baseline '$baseline'."
    fi
done
