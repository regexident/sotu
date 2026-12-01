#!/usr/bin/env bash
#
# Print the size of each size sample for an embedded target.
#
# Usage:
#
#   bash scripts/size-report.sh
#   bash scripts/size-report.sh --help
#
# Run the script from any directory. It changes to the workspace root.
#
# The samples are the features of the crate "test-crates/size-samples". The
# script builds the crate once for each sample, so that the samples share no
# code. The build is for the target thumbv7em-none-eabihf, with the settings in
# the manifest of the crate: opt-level "s", fat LTO, one codegen unit and
# panic "abort". Cargo reads these settings only from the root of a workspace,
# and the crate is the root of a workspace of its own.
#
# The sample flat_fallible is the sample flat with an error type of its own.
# The difference of the two rows is the cost of the failure path, and the row
# of flat shows that a machine with the error type `Never` does not pay it.
#
# The sample history is a machine whose composite state records deep history.
# The sample history_none has the same states and transitions without history.
# The difference of the two rows is the cost of history.
#
# The sample submachine is a machine with one submachine state that runs a
# child machine of two states. The row shows the cost of the code that runs a
# child. It also holds the code of the child, which is small.
#
# For each sample, the script prints these values in bytes:
#
# - text: the code, which is the sum of the sections ".text*".
# - rodata: the constants, which is the sum of the sections ".rodata*".
# - ram: the statics, which is the sum of the sections ".data*" and ".bss*".
# - wrapper: `size_of` of the machine wrapper, `StateMachine<M>`. This is the
#   RAM that one machine needs.
# - state: `size_of` of the `State` type of the machine.
#
# The sections come from the object of the sample crate in the static library.
# The static library holds other objects, for example the one of
# "compiler_builtins". They are not part of the sample, and the linker takes
# one of them only when the program needs it.
#
# The `size_of` values come from the symbols of the section ".layout". The
# crate exports one symbol for each type, and the size of the symbol is the
# size of the type on the target. A program that runs on the host would print
# the sizes of the host, which are wrong for a target with 4-byte pointers.
#
# Requirements: bash, awk, and a Rust toolchain with cargo, the target
# thumbv7em-none-eabihf and the rustup component "llvm-tools". The file
# "rust-toolchain.toml" lists the target and the component. The script runs
# "llvm-size" and "llvm-nm" from the sysroot of the active toolchain, so that
# no cargo subcommand is necessary.
#
# The report is not a gate. The script fails only when a build or a tool fails.

set -euo pipefail

target="thumbv7em-none-eabihf"

# The features of the crate "test-crates/size-samples", one for each sample.
samples=(flat flat_fallible hierarchy awaitable_hierarchy history history_none submachine)

usage() {
    echo "Usage: bash scripts/size-report.sh"
    echo
    echo "Print the code size and the RAM size of each size sample for $target."
    echo "See the header of the script for the details."
}

fail() {
    echo "size-report: $1" >&2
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

sysroot="$(rustc --print sysroot)"
host="$(rustc -vV | awk '/^host:/ { print $2 }')"
tools="$sysroot/lib/rustlib/$host/bin"

for tool in llvm-size llvm-nm; do
    if [ ! -x "$tools/$tool" ]; then
        fail "The tool '$tool' is missing in $tools. Install the rustup component with 'rustup component add llvm-tools'."
    fi
done

target_dir="${CARGO_TARGET_DIR:-$root/target}/size-samples"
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

scratch="$(mktemp -d "${TMPDIR:-/tmp}/size-report.XXXXXX")"

# Print "<text> <rodata> <ram>" for the object of the sample crate in the
# static library $1.
section_sizes() {
    "$tools/llvm-size" --format=sysv "$1" | awk '
        # The line of an object ends with "(ex <archive>):".
        / \(ex .*\):$/ {
            mine = ($1 ~ /^size_samples-/)
            objects += mine
            next
        }
        mine && $1 ~ /^\.text(\.|$)/ { text += $2 }
        mine && $1 ~ /^\.rodata(\.|$)/ { rodata += $2 }
        mine && $1 ~ /^\.(data|bss)(\.|$)/ { ram += $2 }
        END {
            if (objects != 1) {
                exit 1
            }
            print text + 0, rodata + 0, ram + 0
        }
    '
}

# Print the size of the symbol $2 in the static library $1.
symbol_size() {
    "$tools/llvm-nm" --print-size --defined-only --radix=d "$1" |
        awk -v name="$2" '$4 == name { print $2 + 0; found = 1 } END { exit !found }'
}

rows=()

for sample in "${samples[@]}"; do
    cargo build --quiet --release --target "$target" \
        --manifest-path "$root/test-crates/size-samples/Cargo.toml" \
        --target-dir "$target_dir" \
        --features "$sample"

    # Each build replaces the static library, so the script keeps a copy.
    archive="$scratch/$sample.a"
    cp "$target_dir/$target/release/libsize_samples.a" "$archive"

    upper="$(echo "$sample" | tr '[:lower:]' '[:upper:]')"

    sizes="$(section_sizes "$archive")" ||
        fail "The static library of the sample '$sample' has no single object of the sample crate."
    wrapper="$(symbol_size "$archive" "LAYOUT_${upper}_WRAPPER")" ||
        fail "The static library of the sample '$sample' has no symbol LAYOUT_${upper}_WRAPPER."
    state="$(symbol_size "$archive" "LAYOUT_${upper}_STATE")" ||
        fail "The static library of the sample '$sample' has no symbol LAYOUT_${upper}_STATE."

    rows+=("$sample $sizes $wrapper $state")
done

echo "Sizes in bytes for $target"
echo "(opt-level s, fat LTO, one codegen unit, panic abort)"
echo

printf '%-20s %8s %8s %8s %8s %8s\n' sample text rodata ram wrapper state

for row in "${rows[@]}"; do
    # The word splitting is intended: the row has six fields.
    # shellcheck disable=SC2086
    printf '%-20s %8s %8s %8s %8s %8s\n' $row
done
