#!/usr/bin/env bash
#
# Print the size of the code that the macros generate, and the cost of one more
# state.
#
# Usage:
#
#   bash scripts/expansion-report.sh
#   bash scripts/expansion-report.sh --help
#
# Run the script from any directory. It changes to the workspace root.
#
# The script generates the sample sources "flat_1", "flat_2", "flat_4",
# "flat_8" and "flat_16". Sample "flat_N" is a flat machine with N simple
# states. All samples have the same shape, so that only the number of states
# differs. Each state handles one event and makes a transition to the next
# state. The last state makes a transition to the first one.
#
# The script writes each sample as the library of a scratch crate in a
# temporary directory. The crate depends on the workspace crate "sotu" by path.
# The script expands the library with "cargo expand", which formats the result
# with "rustfmt". Then it prints these values for each sample:
#
# - lines: the lines of the whole expanded library.
# - written: the lines of the "impl" block that the user wrote. The macro
#   keeps this block in the expansion, so the count of the lines includes it.
# - per_state: the lines per additional state, which is the difference of the
#   line counts divided by the difference of the state counts. The script
#   derives it for each pair of neighbor samples.
# - generated: the same value for the lines without the written block. This is
#   the cost that the macro adds for a state.
#
# The macro emits a constant amount of code for each state, so the values of
# one column are the same for each pair of samples. A change of the value
# between the pairs means that the generated size of a state depends on the
# number of the other states.
#
# The line counts depend on the versions of "cargo-expand" and "rustfmt". The
# script prints the versions that it used. The build uses the directory
# "expansion-report" in the target directory of the workspace.
#
# The scratch crate is outside of the repository, so that it does not see the
# file "rust-toolchain.toml". The script reads the channel from that file and
# sets RUSTUP_TOOLCHAIN to it, so that the numbers do not depend on the default
# toolchain of the machine.
#
# Requirements: bash, awk, and the rustup toolchain that the file
# "rust-toolchain.toml" names, with the components "rust-src" and "rustfmt".
# The subcommand "cargo expand" needs to be installed. No nightly toolchain is
# necessary.
#
# The report is not a gate. The script fails only when a build or a tool fails.

set -euo pipefail

# The numbers of states of the samples. Keep the list in ascending order.
counts=(1 2 4 8 16)

usage() {
    echo "Usage: bash scripts/expansion-report.sh"
    echo
    echo "Print the number of lines that the macros generate for flat machines of"
    echo "1, 2, 4, 8 and 16 states, and the lines for each additional state."
    echo "See the header of the script for the details."
}

fail() {
    echo "expansion-report: $1" >&2
    exit 1
}

if [ "$#" -gt 1 ]; then
    usage >&2
    exit 2
fi

if [ "$#" -eq 1 ]; then
    if [ "$1" = "--help" ] || [ "$1" = "-h" ]; then
        usage
        exit 0
    fi

    usage >&2
    exit 2
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$root"

# The channel is the value of the key "channel" in the file.
channel="$(awk -F'"' '/^[[:space:]]*channel[[:space:]]*=/ { print $2; exit }' rust-toolchain.toml)"

if [ -z "$channel" ]; then
    fail "The file rust-toolchain.toml has no channel."
fi

export RUSTUP_TOOLCHAIN="$channel"

if ! cargo expand --version > /dev/null 2>&1; then
    fail "The subcommand 'cargo expand' is missing. Install it with 'cargo install cargo-expand'."
fi

target_dir="${CARGO_TARGET_DIR:-$root/target}/expansion-report"
scratch=""

cleanup() {
    if [ -n "$scratch" ]; then
        rm -rf "$scratch"
    fi
}

# Without a handler that exits, a signal can end the script before the exit
# trap runs. The handlers make the script exit, and then the exit trap runs.
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

scratch="$(mktemp -d "${TMPDIR:-/tmp}/expansion-report.XXXXXX")"

# Write the source of the sample with $1 states to the file $2.
write_flat_sample() {
    local count="$1" file="$2" index next

    {
        echo "use sotu::prelude::*;"
        echo
        echo "pub struct Machine;"
        echo
        echo "pub enum Input {"
        echo "    Press,"
        echo "}"
        echo
        echo "#[state_machine(initial = State::S1)]"
        echo "impl Machine {"

        for ((index = 1; index <= count; index++)); do
            next=$((index % count + 1))

            echo "    #[state]"
            echo "    fn s$index(event: &Input) -> Outcome<Self> {"
            echo "        match event {"
            echo "            Input::Press => Transition(State::S$next.into()),"
            echo "        }"
            echo "    }"

            if [ "$index" -lt "$count" ]; then
                echo
            fi
        done

        echo "}"
    } > "$file"
}

# Print the lines of the "impl Machine" block that the user wrote, which is the
# first such item in the file $1. It ends at the first closing brace in column 0.
written_lines() {
    awk '
        /^impl Machine \{$/ { inside = 1 }
        inside { lines++ }
        inside && /^\}$/ { exit }
        END { print lines + 0 }
    ' "$1"
}

# Write the manifest of the scratch crate. The empty table "workspace" makes
# the crate the root of a workspace of its own, so that cargo does not look for
# a parent workspace.
{
    echo "[package]"
    echo 'name = "expansion-sample"'
    echo 'version = "0.1.0"'
    echo 'edition = "2024"'
    echo "publish = false"
    echo
    echo "[workspace]"
    echo
    echo "[dependencies]"
    echo "sotu = { path = \"$root\" }"
} > "$scratch/Cargo.toml"

# The lockfile of the workspace keeps the versions of the dependencies. Cargo
# removes the entries that the scratch crate does not need. The file is not
# part of the repository, so it can be absent.
if [ -f "$root/Cargo.lock" ]; then
    cp "$root/Cargo.lock" "$scratch/Cargo.lock"
fi

mkdir "$scratch/src"

lines_of=()
written_of=()

for count in "${counts[@]}"; do
    write_flat_sample "$count" "$scratch/src/lib.rs"

    expansion="$scratch/flat_$count.rs"

    # The output has no color, because the script counts its lines. The target
    # directory is shared, so that the dependencies build once.
    cargo expand --quiet --lib --color never \
        --manifest-path "$scratch/Cargo.toml" \
        --target-dir "$target_dir" > "$expansion" ||
        fail "The expansion of the sample flat_$count failed."

    lines_of+=("$(wc -l < "$expansion" | tr -d ' ')")
    written_of+=("$(written_lines "$expansion")")
done

echo "Expansion of flat machines, formatted with rustfmt"
echo "rustc:        $(rustc --version)"
echo "cargo-expand: $(cargo expand --version)"
echo "rustfmt:      $(rustfmt --version)"
echo
echo "lines: the whole expanded library. written: the impl block of the user."
echo "per_state, generated: the lines per additional state, for the lines and"
echo "for the lines without written, between a sample and the one before it."
echo

printf '%-8s %7s %7s %8s %10s %10s\n' sample states lines written per_state generated

previous_count=""
previous_lines=""
previous_written=""

for index in "${!counts[@]}"; do
    count="${counts[$index]}"
    lines="${lines_of[$index]}"
    written="${written_of[$index]}"
    per_state="-"
    generated="-"

    if [ -n "$previous_count" ]; then
        per_state="$(awk -v lines="$lines" -v previous_lines="$previous_lines" \
            -v count="$count" -v previous_count="$previous_count" \
            'BEGIN { printf "%.2f", (lines - previous_lines) / (count - previous_count) }')"
        generated="$(awk -v lines="$lines" -v previous_lines="$previous_lines" \
            -v written="$written" -v previous_written="$previous_written" \
            -v count="$count" -v previous_count="$previous_count" \
            'BEGIN { printf "%.2f", ((lines - written) - (previous_lines - previous_written)) / (count - previous_count) }')"
    fi

    printf '%-8s %7s %7s %8s %10s %10s\n' "flat_$count" "$count" "$lines" "$written" "$per_state" "$generated"

    previous_count="$count"
    previous_lines="$lines"
    previous_written="$written"
done
