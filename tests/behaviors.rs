//! Tests of the functions that `#[state]` names with the keys `entry`, `exit`
//! and `completion`.
//!
//! The context of the machine borrows a buffer from the caller. Each function
//! appends one line to the buffer, so that the buffer shows the order of the
//! calls.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

/// The context of the washer: a buffer that the caller owns.
struct Sink<'ctx, 'data: 'ctx> {
    lines: &'ctx mut Vec<&'data str>,
}

/// The events of the washer.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Command {
    Start,
    Work,
    Skip,
    Stop,
}

/// A machine with a state for each combination of the three functions: the
/// state `idle` has an entry and an exit behavior, `rinse` has an entry behavior
/// and a completion function, `skim` has a completion function only, and `busy`
/// has an exit behavior only.
struct Washer {
    entries: u32,
}

#[state_machine(
    initial = State::Idle,
    event = command: Command,
    context = sink: Sink<'ctx, 'data>,
)]
impl Washer {
    #[state(entry = idle_entry, exit = idle_exit)]
    fn idle(command: &Command) -> Outcome<Self> {
        match command {
            Command::Start => Transition(State::Rinse.into()),
            Command::Work => Transition(State::Busy.into()),
            Command::Skip => Transition(State::Skim.into()),
            Command::Stop => Unhandled,
        }
    }

    #[state(entry = rinse_entry, completion = rinse_completion)]
    fn rinse() -> Outcome<Self> {
        Unhandled
    }

    #[state(completion = skim_completion)]
    fn skim() -> Outcome<Self> {
        Unhandled
    }

    #[state(exit = busy_exit)]
    fn busy(command: &Command) -> Outcome<Self> {
        match command {
            Command::Stop => Transition(State::Idle.into()),
            _ => Handled,
        }
    }

    fn idle_entry(&mut self, sink: &mut Sink<'_, '_>) {
        self.entries += 1;
        sink.lines.push("idle entry");
    }

    fn idle_exit(sink: &mut Sink<'_, '_>) {
        sink.lines.push("idle exit");
    }

    fn rinse_entry(sink: &mut Sink<'_, '_>) {
        sink.lines.push("rinse entry");
    }

    fn rinse_completion(sink: &mut Sink<'_, '_>) -> Outcome<Self> {
        sink.lines.push("rinse completion");

        Transition(State::Idle.into())
    }

    fn skim_completion(&self, sink: &mut Sink<'_, '_>) -> Outcome<Self> {
        sink.lines.push("skim completion");

        if self.entries > 1 {
            Transition(State::Idle.into())
        } else {
            Unhandled
        }
    }

    fn busy_exit(sink: &mut Sink<'_, '_>) {
        sink.lines.push("busy exit");
    }
}

/// Drives a new washer with `commands` and returns the lines that its
/// functions wrote, the entry count and the name of the state at the end.
fn run(commands: &[Command]) -> (Vec<&'static str>, u32, &'static str) {
    let mut lines = Vec::new();
    let mut sink = Sink { lines: &mut lines };
    let mut machine = Washer { entries: 0 }.state_machine().init(&mut sink);

    for command in commands {
        let _ = machine
            .handle(*command, &mut sink)
            .expect("the washer cannot fail");
    }

    let state = match machine.state() {
        Some(State::Idle) => "Idle",
        Some(State::Rinse) => "Rinse",
        Some(State::Skim) => "Skim",
        Some(State::Busy) => "Busy",
        None => "None",
    };
    let entries = machine.entries;

    (lines, entries, state)
}

// uml[verify sm.entry.state-entry-behavior]
// uml[verify sm.entry.state-exit-behavior]
#[test]
fn entry_behavior_runs_when_a_transition_enters_the_state_and_exit_behavior_when_it_leaves() {
    let (lines, entries, state) = run(&[Command::Work, Command::Work, Command::Stop]);

    assert_eq!(
        lines,
        ["idle entry", "idle exit", "busy exit", "idle entry"]
    );
    assert_eq!(entries, 2);
    assert_eq!(state, "Idle");
}

#[test]
fn entry_behavior_of_the_initial_state_runs_in_init_with_the_borrowed_context() {
    let (lines, entries, state) = run(&[]);

    assert_eq!(lines, ["idle entry"]);
    assert_eq!(entries, 1);
    assert_eq!(state, "Idle");
}

#[test]
fn state_without_an_entry_function_runs_none_on_entry() {
    let (lines, _, state) = run(&[Command::Work]);

    // The entry of `Busy` writes no line, and its exit has not run yet.
    assert_eq!(lines, ["idle entry", "idle exit"]);
    assert_eq!(state, "Busy");
}

// uml[verify sm.trans.completion-simple-state]
#[test]
fn completion_function_runs_right_after_the_entry_behavior_and_its_transition_is_taken() {
    let (lines, entries, state) = run(&[Command::Start]);

    assert_eq!(
        lines,
        [
            "idle entry",
            "idle exit",
            "rinse entry",
            "rinse completion",
            "idle entry",
        ]
    );
    assert_eq!(entries, 2);
    assert_eq!(state, "Idle");
}

#[test]
fn completion_function_of_a_state_without_entry_behavior_runs_on_entry() {
    let (lines, entries, state) = run(&[Command::Skip]);

    // `entries` is 1 when `Skim` completes, so the function answers `Unhandled`
    // and the machine stays in `Skim`.
    assert_eq!(lines, ["idle entry", "idle exit", "skim completion"]);
    assert_eq!(entries, 1);
    assert_eq!(state, "Skim");
}

#[test]
fn completion_function_that_reads_the_machine_sees_the_entry_count() {
    let (lines, entries, state) = run(&[Command::Start, Command::Skip]);

    // The first entry into `Idle` happens in `init`, the second after the
    // completion of `Rinse`. With two entries `Skim` completes into `Idle`.
    assert_eq!(
        lines,
        [
            "idle entry",
            "idle exit",
            "rinse entry",
            "rinse completion",
            "idle entry",
            "idle exit",
            "skim completion",
            "idle entry",
        ]
    );
    assert_eq!(entries, 3);
    assert_eq!(state, "Idle");
}
