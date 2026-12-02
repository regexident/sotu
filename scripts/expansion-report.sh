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
# The script also generates the sample sources "submachines_1", "submachines_2",
# "submachines_4", "submachines_6" and "submachines_8". Sample "submachines_N"
# is a parent with N submachine states that run a child of the same type, and
# each state has a field of its own for the child. The child has two states and
# is part of every sample, so the lines of the sample "submachines_1" include
# it. The written lines of these samples are the lines of the impl block and the
# lines of the struct with the N fields. The script prints the same columns for
# these samples, and then the lines written and the lines generated for each
# additional submachine state, between the samples with 4 and 8 states. The
# sample with 6 states shows that the two halves of that range have the same
# cost. The first pair of samples can differ from the later pairs by a line,
# because the sample "submachines_1" has one state only.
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

# The numbers of submachine states of the submachine samples, in ascending
# order. The samples with "cost_from" and "cost_to" states give the cost of one
# more submachine state. The sample with 6 states shows that the cost between
# 4 and 6 is the cost between 6 and 8.
submachine_counts=(1 2 4 6 8)
cost_from=4
cost_to=8

usage() {
    echo "Usage: bash scripts/expansion-report.sh"
    echo
    echo "Print the number of lines that the macros generate for flat machines of"
    echo "1, 2, 4, 8 and 16 states, and the lines for each additional state. Print"
    echo "the same for parents with 1, 2, 4, 6 and 8 submachine states."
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

# Write the source of the sample with $1 submachine states to the file $2.
#
# The child machine has two states and lives in the module "child", so that the
# first "impl Machine" block of the file is the parent. The parent has one
# submachine state for each of the $1 fields, which all hold a child of the same
# type. Each handler makes a transition to the next submachine state, and the
# last one makes a transition to the first one.
write_submachines_sample() {
    local count="$1" file="$2" index next

    {
        echo "use sotu::prelude::*;"
        echo
        echo "pub mod child {"
        echo "    use sotu::prelude::*;"
        echo
        echo "    pub struct Turn;"
        echo
        echo "    #[derive(Event)]"
        echo "    pub enum Knob {"
        echo "        Turn(Turn),"
        echo "    }"
        echo
        echo "    #[derive(Default)]"
        echo "    pub struct Child;"
        echo
        echo "    #[state_machine(initial = State::Shut)]"
        echo "    impl Child {"
        echo "        #[state]"
        echo "        fn shut(event: &Knob) -> Outcome<Self> {"
        echo "            match event {"
        echo "                Knob::Turn(_) => Transition(State::Open.into()),"
        echo "            }"
        echo "        }"
        echo
        echo "        #[state]"
        echo "        fn open(event: &Knob) -> Outcome<Self> {"
        echo "            match event {"
        echo "                Knob::Turn(_) => Transition(State::Shut.into()),"
        echo "            }"
        echo "        }"
        echo "    }"
        echo "}"
        echo
        echo "pub struct Machine {"

        for ((index = 1; index <= count; index++)); do
            echo "    child$index: child::Child,"
        done

        echo "}"
        echo
        echo "#[derive(Event)]"
        echo "pub enum Input {"
        echo "    Turn(child::Turn),"
        echo "}"
        echo
        echo "#[state_machine(initial = State::s1())]"
        echo "impl Machine {"

        for ((index = 1; index <= count; index++)); do
            next=$((index % count + 1))

            echo "    #[submachine_state(machine = child::Child, field = child$index)]"
            echo "    fn s$index(event: &Input) -> Outcome<Self> {"
            echo "        match event {"
            echo "            Input::Turn(_) => Transition(State::s$next()),"
            echo "        }"
            echo "    }"

            if [ "$index" -lt "$count" ]; then
                echo
            fi
        done

        echo "}"
    } > "$file"
}

# Print the lines that the user wrote in the parent, in the file $1: the first
# "impl Machine" block, and the first "pub struct Machine" block if the struct
# has fields. A block ends at the first closing brace in column 0.
written_lines() {
    awk '
        /^impl Machine \{$/ && !impl_done { inside = 1; impl_done = 1 }
        /^pub struct Machine \{$/ && !struct_done { inside = 1; struct_done = 1 }
        inside { lines++ }
        inside && /^\}$/ { inside = 0 }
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

submachine_lines_of=()
submachine_written_of=()

for count in "${submachine_counts[@]}"; do
    write_submachines_sample "$count" "$scratch/src/lib.rs"

    expansion="$scratch/submachines_$count.rs"

    cargo expand --quiet --lib --color never \
        --manifest-path "$scratch/Cargo.toml" \
        --target-dir "$target_dir" > "$expansion" ||
        fail "The expansion of the sample submachines_$count failed."

    submachine_lines_of+=("$(wc -l < "$expansion" | tr -d ' ')")
    submachine_written_of+=("$(written_lines "$expansion")")
done

# Print the rows of one series of samples. The caller sets the arrays
# "table_counts", "table_lines" and "table_written" to the values of the series.
# The name of a sample is the prefix $1 and the count of the sample.
print_table() {
    local prefix="$1" index count lines written per_state generated
    local previous_count="" previous_lines="" previous_written=""

    printf '%-14s %7s %7s %8s %10s %10s\n' sample states lines written per_state generated

    for index in "${!table_counts[@]}"; do
        count="${table_counts[$index]}"
        lines="${table_lines[$index]}"
        written="${table_written[$index]}"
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

        printf '%-14s %7s %7s %8s %10s %10s\n' "${prefix}_$count" "$count" "$lines" "$written" "$per_state" "$generated"

        previous_count="$count"
        previous_lines="$lines"
        previous_written="$written"
    done
}

echo "Expansion of flat machines, formatted with rustfmt"
echo "rustc:        $(rustc --version)"
echo "cargo-expand: $(cargo expand --version)"
echo "rustfmt:      $(rustfmt --version)"
echo
echo "lines: the whole expanded library. written: the impl block of the user."
echo "per_state, generated: the lines per additional state, for the lines and"
echo "for the lines without written, between a sample and the one before it."
echo

table_counts=("${counts[@]}")
table_lines=("${lines_of[@]}")
table_written=("${written_of[@]}")

print_table flat

echo
echo "Expansion of machines with submachine states, formatted with rustfmt"
echo
echo "Sample submachines_N is a parent with N submachine states that run a child"
echo "of the same type. written: the impl block and the struct of the parent, with"
echo "one field for each submachine state. The columns per_state and generated"
echo "are the lines per additional submachine state."
echo

table_counts=("${submachine_counts[@]}")
table_lines=("${submachine_lines_of[@]}")
table_written=("${submachine_written_of[@]}")

print_table submachines

# The cost of one more submachine state is the difference between the samples
# with $cost_from and $cost_to submachine states, divided by their distance.
last=""
before=""

for index in "${!submachine_counts[@]}"; do
    if [ "${submachine_counts[$index]}" = "$cost_from" ]; then
        before="$index"
    fi

    if [ "${submachine_counts[$index]}" = "$cost_to" ]; then
        last="$index"
    fi
done

if [ -z "$before" ] || [ -z "$last" ]; then
    fail "The list submachine_counts has no sample with $cost_from or with $cost_to states."
fi

awk -v count="${submachine_counts[$last]}" -v previous_count="${submachine_counts[$before]}" \
    -v lines="${submachine_lines_of[$last]}" -v previous_lines="${submachine_lines_of[$before]}" \
    -v written="${submachine_written_of[$last]}" -v previous_written="${submachine_written_of[$before]}" \
    'BEGIN {
        states = count - previous_count
        printf "\nPer additional submachine state, from %d to %d: %.2f lines written, %.2f lines generated.\n", \
            previous_count, count, (written - previous_written) / states, \
            ((lines - written) - (previous_lines - previous_written)) / states
    }'
