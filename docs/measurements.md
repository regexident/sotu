# Measurements

This file records the first measurements of the benchmarks, the binary size report and the expansion size report. Use them as the starting point when you compare a later change.

The numbers were taken at revision `43067c58772309245029805c15a02c2e920b4b53`. This is the revision before the commit that added this file. The working tree had no uncommitted change. The date is 2026-12-19.

## Machine and tools

| Item | Value |
| --- | --- |
| Machine | Apple M5 Pro, 18 cores, macOS 27.2.1 |
| rustc | 1.91.0 (f8297e351 2025-10-28), pinned by "rust-toolchain.toml" |
| cargo-expand | 1.0.127 (CI pins 1.0.121) |
| rustfmt | 1.8.0-stable (f8297e351a 2025-10-28) |
| llvm-size, llvm-nm | LLVM 21.1.2-rust-1.91.0-stable, from the component `llvm-tools` |
| criterion | 0.8.2 |

## Benchmarks

Command, run from the workspace root:

```plain
cargo bench --bench blocking
```

The time of each scenario is for the whole event sequence. The three numbers of each row are the lower bound, the estimate and the upper bound of the confidence interval of criterion. They come from the first of three runs at this revision.

| Scenario | Events | Time per sequence |
| --- | --- | --- |
| `flat/8_events` | 8 | 2.0531 ns, 2.0785 ns, 2.1102 ns |
| `hierarchy/6_events` | 6 | 26.148 ns, 26.262 ns, 26.378 ns |
| `completion/4_events` | 4 | 2.3208 ns, 2.3276 ns, 2.3355 ns |

Each scenario sends its events through a function that the compiler does not inline, and the table of events is hidden from the compiler. Before the measurement, the scenario runs the sequence once and checks the response to each event and the state at the end.

Read these numbers with care:

- The times of one machine are noisy. The estimates of three runs at this revision were 2.08, 2.21 and 2.41 ns for `flat`, 26.3, 27.4 and 28.0 ns for `hierarchy`, and 2.33, 2.41 and 2.39 ns for `completion`. Run `scripts/bench-compare.sh` again before you trust a small difference.
- The scenarios `flat` and `completion` take about 2 ns for the whole sequence, which is between 0.3 and 0.6 ns for each event. The machines are small, and the disassembly of the benchmarked function of `flat` shows that the engine does the work for each event: it reads the event, selects the answer and flips the state in a few instructions. The time is the real cost of these two machines, and it is too small to show a change of the engine that is not large.
- The scenario `hierarchy` takes more than ten times as long as `flat` for a shorter sequence. Use it first to judge a change of the engine.

## Binary size

Command, run from the workspace root:

```plain
bash scripts/size-report.sh
```

Output:

```plain
Sizes in bytes for thumbv7em-none-eabihf
(opt-level s, fat LTO, one codegen unit, panic abort)

sample             text   rodata      ram  wrapper    state
flat                 52        0        0        2        1
flat_fallible        58        0        0        2        1
hierarchy           734       12        0        2        1
```

The column `text` is the code of the sample. The column `wrapper` is `size_of` of the machine wrapper, which is the RAM of one machine. The column `state` is `size_of` of the `State` type.

The sample `flat_fallible` is the sample `flat` with an error type of its own, and `Other` fails in it. It has 6 bytes of code more than `flat`. The two machines differ in the failure path only, so these bytes are its cost in this sample. The report compares sizes and does not inspect the code, so it does not prove that `flat` has no failure path.

## Expansion size

Command, run from the workspace root:

```plain
bash scripts/expansion-report.sh
```

Output:

```plain
Expansion of flat machines, formatted with rustfmt
rustc:        rustc 1.91.0 (f8297e351 2025-10-28)
cargo-expand: cargo-expand 1.0.127
rustfmt:      rustfmt 1.8.0-stable (f8297e351a 2025-10-28)

lines: the whole expanded library. written: the impl block of the user.
per_state, generated: the lines per additional state, for the lines and
for the lines without written, between a sample and the one before it.

sample    states   lines  written  per_state  generated
flat_1         1     105        7          -          -
flat_2         2     112       12       7.00       2.00
flat_4         4     126       22       7.00       2.00
flat_8         8     154       42       7.00       2.00
flat_16       16     210       82       7.00       2.00
```

The cost of one more state is 7 lines of the expansion. Five of them are the function of the state that the user wrote, and the macro keeps it. The macro emits 2 lines for each state: one variant of the `State` enum and one arm of the match in `state_event`. The value is the same for each pair of samples, so the generated size of a state does not depend on the number of the other states.

The expansion of a machine of one state has 105 lines, and 7 of them are the block that the user wrote. A different version of `cargo-expand` or `rustfmt` can change the line counts. Compare only reports that print the same versions.
