# Measurements

This file records the measurements of the benchmarks, the binary size report and the expansion size report. Use them as the starting point when you compare a later change.

The blocking benchmark numbers and the sizes of the samples `flat`, `flat_fallible` and `hierarchy` were taken at revision `43067c58772309245029805c15a02c2e920b4b53`. The working tree had no uncommitted change. The date is 2026-12-19.

The awaitable benchmark numbers and the size of the sample `awaitable_hierarchy` were taken at revision `3f4bb26e6b706a2e3350d2b699c1941dfd564d27`. This is the revision before the commit that updated this section, and the date is 2026-12-17. The awaitable benchmark of that revision sends its events in the way that the blocking benchmark did before 2026-12-19 (see "Benchmarks").

The benchmark `history/6_events`, the sizes of the samples `history` and `history_none`, and the comparison in the section "History" were taken at revision `9c9c30989de9647bd6f1e9a1f2217bfbd9dd9b81`, with the revision `75f8c3e86e59985ea157768c1c2896ebab200c47` as the revision before history. The working tree had no uncommitted change. The date is 2026-12-19.

The numbers in the section "Submachine states" were taken at revision `58f3dba01570076467b64c4b53e092617b43d8cf`. The working tree had no uncommitted change. The date is 2026-12-20. That section also has the output of `scripts/size-report.sh` and of `scripts/expansion-report.sh` at that revision.

The sizes in the section "Binary size of the current revision" were taken at revision `00794e543c82f04730c42759c9e21a62c4b1d9e5`. The working tree had no uncommitted change. The date is 2026-12-22. Use them as the baseline for the binary size, because the size tables of the earlier sections come from older revisions.

The expansion sizes of the flat machines in the section "Expansion size" are from revision `43067c58772309245029805c15a02c2e920b4b53` and were not taken again. The macro changed after that revision, so run `scripts/expansion-report.sh` again before you use them as a baseline.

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
cargo bench --bench awaitable
```

The time of each scenario is for the whole event sequence. The three numbers of each row are the lower bound, the estimate and the upper bound of the confidence interval of criterion. The blocking numbers come from the first of three runs at their revision. The awaitable scenarios have the machines and the events of the blocking scenarios. Their behaviors never suspend.

| Scenario | Events | Blocking time per sequence | Awaitable time per sequence |
| --- | --- | --- | --- |
| `flat/8_events` | 8 | 2.0531 ns, 2.0785 ns, 2.1102 ns | 149.06 ns, 150.16 ns, 151.48 ns |
| `hierarchy/6_events` | 6 | 26.148 ns, 26.262 ns, 26.378 ns | 166.17 ns, 168.02 ns, 170.14 ns |
| `completion/4_events` | 4 | 2.3208 ns, 2.3276 ns, 2.3355 ns | 190.83 ns, 192.40 ns, 194.33 ns |
| `history/6_events` | 6 | 30.621 ns, 30.820 ns, 31.027 ns | 232.20 ns, 233.28 ns, 234.61 ns |

The row `history/6_events` is from revision `9c9c30989de9647bd6f1e9a1f2217bfbd9dd9b81`, the first of two runs. The other rows are from the older revisions that are named above. The history scenario has a machine with the states `Idle`, `Ready` and `Verse` and the composite states `Deck` and `Track`, and `Deck` records deep history. The sequence is `Open`, `Swap`, `Close`, `Open`, `Swap`, `Close`, and each event is a transition. The blocking scenario checks this before the measurement. The awaitable scenario checks it too, but it sends the events in a loop of the benchmark function, like the other awaitable scenarios.

Each blocking scenario sends its events through a function that the compiler does not inline, and the table of events is hidden from the compiler. Before the measurement, the scenario runs the sequence once and checks the response to each event and the state at the end. The awaitable scenarios do not do this yet: they use a loop in the benchmark function, and the compiler can inline the engine into it. For this reason the awaitable and blocking times are not comparable until the awaitable benchmark uses the same method.

Read these numbers with care:

- The times of one machine are noisy. The estimates of three blocking runs at their revision were 2.08, 2.21 and 2.41 ns for `flat`, 26.3, 27.4 and 28.0 ns for `hierarchy`, and 2.33, 2.41 and 2.39 ns for `completion`. Run `scripts/bench-compare.sh` again before you trust a small difference.
- The blocking scenarios `flat` and `completion` take about 2 ns for the whole sequence, which is between 0.3 and 0.6 ns for each event. The machines are small, and the disassembly of the benchmarked function of `flat` shows that the engine does the work for each event: it reads the event, selects the answer and flips the state in a few instructions. The time is the real cost of these two machines, and it is too small to show a change of the engine that is not large.
- The blocking scenario `hierarchy` takes more than ten times as long as `flat` for a shorter sequence. Use it first to judge a change of the blocking engine.
- The awaitable scenarios take between 150 ns and 192 ns for each sequence, and the three times are close to each other.
- The future of an awaitable `handle` or `reset` holds the active leaf while the step runs. The scenarios do not measure the size of the future.

## Binary size

Command, run from the workspace root:

```plain
bash scripts/size-report.sh
```

Output:

```plain
Sizes in bytes for thumbv7em-none-eabihf
(opt-level s, fat LTO, one codegen unit, panic abort)

sample                   text   rodata      ram  wrapper    state
flat                       52        0        0        2        1
flat_fallible              58        0        0        2        1
hierarchy                 734       12        0        2        1
awaitable_hierarchy      2736       12        0        2        1
```

The column `text` is the code of the sample. The column `wrapper` is `size_of` of the machine wrapper, which is the RAM of one machine. The column `state` is `size_of` of the `State` type.

The sample `flat_fallible` is the sample `flat` with an error type of its own, and `Other` fails in it. It has 6 bytes of code more than `flat`. The two machines differ in the failure path only, so these bytes are its cost in this sample. The report compares sizes and does not inspect the code, so it does not prove that `flat` has no failure path.

The sample `awaitable_hierarchy` is the awaitable twin of `hierarchy`: the same machine with an `async fn` for each function. Its entry function polls the future in a loop with a waker that does nothing, and the code of this loop is part of the `text` number. The awaitable sample needs 2002 more bytes of code than the blocking one, which is 3.7 times as much. The wrapper and the `State` type have the same size in both modes. The report does not show the size of the futures, which exist only while a step runs.

## History

The commands are the ones of "Benchmarks" and "Binary size". The numbers in this section come from the revision `9c9c30989de9647bd6f1e9a1f2217bfbd9dd9b81`, and the numbers of the comparison come from the revision `75f8c3e86e59985ea157768c1c2896ebab200c47`, which is the revision before the first commit of history. All commits in between belong to history. Both revisions were measured on the machine of "Machine and tools", each benchmark twice. Nothing was optimized.

Size report at the revision `9c9c30989de9647bd6f1e9a1f2217bfbd9dd9b81`:

```plain
Sizes in bytes for thumbv7em-none-eabihf
(opt-level s, fat LTO, one codegen unit, panic abort)

sample                   text   rodata      ram  wrapper    state
flat                       52        0        0        2        1
flat_fallible              58        0        0        2        1
hierarchy                 846       12        0        2        1
awaitable_hierarchy      3356       12        0        2        1
history                   940        0        0        3        1
history_none              824        0        0        2        1
```

The sample `history_none` is the machine of the sample `history` without history: the states and the transitions are the same, and `Open` enters `Deck` by its initial transition. The sample `history` has 116 bytes of code more than `history_none`, which is 14.1 percent, and its wrapper is 1 byte larger. In both samples, the composite states are `Deck` and `Track`. In the sample `history`, `Deck` records deep history and `Track` records none.

The machines that declare no history also became larger. The table gives `text` at the two revisions:

| Sample | Before history | After history | Difference |
| --- | --- | --- | --- |
| `flat` | 52 | 52 | 0 |
| `flat_fallible` | 58 | 58 | 0 |
| `hierarchy` | 738 | 846 | 108 (14.6 percent) |
| `awaitable_hierarchy` | 2924 | 3356 | 432 (14.8 percent) |

The two flat machines have no composite state, and their size did not change. The two hierarchical machines have composite states without history, and they became about 15 percent larger. The report does not tell which part of the engine causes this. The size of the wrapper and of the `State` type did not change in these samples.

The estimates of the benchmarks in nanoseconds, for the first and for the second run at each revision:

| Scenario | Blocking before | Blocking after | Awaitable before | Awaitable after |
| --- | --- | --- | --- | --- |
| `flat/8_events` | 2.36, 2.38 | 2.40, 2.62 | 155.44, 155.66 | 182.51, 188.74 |
| `hierarchy/6_events` | 28.11, 28.85 | 31.32, 30.43 | 174.20, 173.88 | 188.92, 184.37 |
| `completion/4_events` | 2.51, 2.44 | 2.43, 2.41 | 200.74, 201.56 | 232.89, 234.05 |
| `choice/4_events` | 8.72, 8.28 | 8.19, 8.23 | 125.84, 125.74 | 137.89, 138.24 |
| `history/6_events` | - | 30.82, 30.99 | - | 233.28, 231.86 |

The blocking times of `flat`, `completion` and `choice` are the same before and after history within the noise of the machine. The blocking scenario `hierarchy` takes about 8 to 11 percent more time, and each awaitable scenario takes between 8 and 17 percent more time. The scenario `history` takes as long as the scenario `hierarchy` in the blocking engine (30.8 ns and 31.0 ns, against 31.3 ns and 30.4 ns). In the awaitable engine it takes 232 ns and 233 ns, and the scenario `hierarchy` takes 189 ns and 184 ns. The scenarios have different machines, so these two numbers show the order of magnitude and not the cost of one history target.

The times of one machine are noisy, and two runs at each revision are not enough to tell a difference of a few percent from noise. The difference in the awaitable scenarios is larger than the spread between the runs.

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

## Submachine states

The commands are the ones of "Benchmarks", "Binary size" and "Expansion size". The numbers come from the revision `58f3dba01570076467b64c4b53e092617b43d8cf` and from the machine of "Machine and tools". Nothing was optimized.

### Benchmarks

The scenario `submachine/8_events` has a parent with the states `Idle` and `Running`. `Running` is a submachine state that runs a child with two states. The sequence is `Start`, `Turn`, `Ping`, `Turn`, `Other`, `Stop`, `Other`, `Ping`. The responses are a transition, a transition, consumed, a transition, discarded, a transition, discarded and discarded. Both `Turn` events go to the child first, and the child makes a transition. The first `Ping` reaches the handler of `Running` after the child did not handle it. The scenario checks the response to each event and the state at the end before the measurement.

The three numbers of a row are the lower bound, the estimate and the upper bound of the confidence interval of criterion. The rows are the first and the second run.

| Scenario | Engine | Time per sequence |
| --- | --- | --- |
| `submachine/8_events` | Blocking, first run | 11.544 ns, 11.583 ns, 11.622 ns |
| `submachine/8_events` | Blocking, second run | 12.582 ns, 12.658 ns, 12.734 ns |
| `submachine/8_events` | Awaitable, first run | 266.81 ns, 267.20 ns, 267.71 ns |
| `submachine/8_events` | Awaitable, second run | 266.40 ns, 266.68 ns, 267.06 ns |

The two blocking runs differ by 9 percent, and the two awaitable runs differ by less than 1 percent. The other scenarios were not measured again, so this section has no comparison with them. The machines of the scenarios differ, and a sequence has a different number of events in most of them. For this reason the numbers do not give the cost of one submachine state. They show only that the scenario runs in the order of magnitude of the scenarios `hierarchy` and `history` of the same engine.

### Binary size

Output of `bash scripts/size-report.sh`:

```plain
Sizes in bytes for thumbv7em-none-eabihf
(opt-level s, fat LTO, one codegen unit, panic abort)

sample                   text   rodata      ram  wrapper    state
flat                       52        0        0        2        1
flat_fallible              52        0        0        2        1
hierarchy                 792       12        0        2        1
awaitable_hierarchy      4048       12        0        2        1
history                  1158       12        0        3        1
history_none              802        0        0        2        1
submachine                 66        0        0        2        1
```

The sample `submachine` is a machine with the states `Idle` and `Running`, and `Running` runs a child with two states. It has 66 bytes of code, which is 14 bytes more than `flat`. The wrapper has 2 bytes and the `State` type has 1 byte. The disassembly of the entry function shows one function that calls no other function of the sample, so the compiler inlined the engine and the child. The behaviors of the sample do nothing. A machine with real behaviors in the child and in the parent can need more code.

The other rows differ from the rows of the earlier sections, because they come from a later revision. For example `flat_fallible` has 52 bytes here. The report compares the samples of one run only. The section "Binary size of the current revision" has the sizes of a later revision.

### Expansion size

Output of `bash scripts/expansion-report.sh`, the part for the submachine samples:

```plain
Expansion of machines with submachine states, formatted with rustfmt

Sample submachines_N is a parent with N submachine states that run a child
of the same type. written: the impl block and the struct of the parent, with
one field for each submachine state. The columns per_state and generated
are the lines per additional submachine state.

sample          states   lines  written  per_state  generated
submachines_1        1     461       10          -          -
submachines_2        2     536       16      75.00      69.00
submachines_4        4     684       28      74.00      68.00
submachines_6        6     832       40      74.00      68.00
submachines_8        8     980       52      74.00      68.00

Per additional submachine state, from 4 to 8: 6.00 lines written, 68.00 lines generated.
```

The cost of one more submachine state is 74 lines of the expansion between 4 and 8 states. Six lines are the function of the state and the field of the child, which the user wrote. The macro emits 68 lines for the state. The cost is the same between 4 and 6 states and between 6 and 8 states, so the generated size of a submachine state does not depend on the number of the other submachine states. The step from 1 to 2 states costs one line more.

A simple state of the flat samples costs 2 generated lines. A submachine state costs 68 generated lines. All submachine samples have the same child of two states, so the sample `submachines_1` has 461 lines for one submachine state and the child.

The line counts of the flat machines in this run are 115, 122, 136, 164 and 220 lines for 1, 2, 4, 8 and 16 states. They differ from the table in "Expansion size" because the macro changed after that table, and the cost of 7 lines and 2 generated lines for each state did not change.

## Binary size of the current revision

The command is the one of "Binary size". The numbers come from the revision `00794e543c82f04730c42759c9e21a62c4b1d9e5` and from the machine of "Machine and tools". The working tree had no uncommitted change. The date is 2026-12-22. Nothing was optimized. The benchmarks and the expansion sizes of the section "Submachine states" were not taken again at this revision.

Output of `bash scripts/size-report.sh`:

```plain
Sizes in bytes for thumbv7em-none-eabihf
(opt-level s, fat LTO, one codegen unit, panic abort)

sample                   text   rodata      ram  wrapper    state
flat                       52        0        0        2        1
flat_fallible              52        0        0        2        1
hierarchy                 778       12        0        2        1
awaitable_hierarchy      4118       12        0        2        1
history                  1146       12        0        3        1
history_none              788        0        0        2        1
submachine                108        0        0        3        1
```

The sample `submachine` is the machine of the section "Submachine states": `Idle` and `Running`, and `Running` runs a child with two states. The parent keeps the child in a field of the type `Submachine<Valve>`, and the variant of `Running` in the type `State` of the parent is a unit variant. The wrapper has 3 bytes. This is 1 byte more than the wrapper of `flat`, because the wrapper holds the field of the child, and the field holds the configuration of the child. The `State` type has 1 byte.

The table gives `text` at the revision `58f3dba01570076467b64c4b53e092617b43d8cf` of the section "Submachine states" and at the revision of this section:

| Sample | Earlier revision | This revision | Difference |
| --- | --- | --- | --- |
| `flat` | 52 | 52 | 0 |
| `flat_fallible` | 52 | 52 | 0 |
| `hierarchy` | 792 | 778 | -14 (-1.8 percent) |
| `awaitable_hierarchy` | 4048 | 4118 | 70 (1.7 percent) |
| `history` | 1158 | 1146 | -12 (-1.0 percent) |
| `history_none` | 802 | 788 | -14 (-1.7 percent) |
| `submachine` | 66 | 108 | 42 (63.6 percent) |

The sizes of `rodata`, `ram` and `state` did not change in any sample. The `wrapper` of `submachine` changed from 2 to 3 bytes, and the `wrapper` of the other samples did not change. The report does not tell which part of the code causes the other differences.
