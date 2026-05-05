//! Tests of the keys `event` and `context` of generated machines.
//!
//! The context of the first machine borrows a buffer from the caller, with the
//! lifetimes `'ctx` and `'data`. The crate denies warnings and missing
//! documentation, because a user crate can deny the same lints for the code
//! that the macro generates.

#![cfg(feature = "macros")]
#![deny(warnings, missing_docs, clippy::all)]

use sotu::prelude::*;

// MARK: Borrowed context

mod recorder {
    use super::*;

    /// The context of the recorder: a buffer that the caller owns.
    pub struct Sink<'ctx, 'data: 'ctx> {
        pub lines: &'ctx mut Vec<&'data str>,
    }

    /// The events of the recorder.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum Note {
        Next,
        Write(&'static str),
    }

    /// A machine whose handlers take their parameters in each possible order.
    pub struct Recorder {
        pub calls: u32,
    }

    #[state_machine(
        initial = State::Everything,
        event = note: Note,
        context = sink: Sink<'ctx, 'data>,
    )]
    impl Recorder {
        #[state]
        fn everything(&mut self, sink: &mut Sink<'_, '_>, note: &Note) -> Outcome<Self> {
            self.calls += 1;
            sink.lines.push("everything");

            match note {
                Note::Next => Transition(State::NoteFirst.into()),
                Note::Write(text) => {
                    sink.lines.push(text);

                    Handled
                }
            }
        }

        #[state]
        fn note_first(note: &Note, sink: &mut Sink<'_, '_>) -> Outcome<Self> {
            sink.lines.push("note_first");

            match note {
                Note::Next => Transition(State::SinkFirst.into()),
                Note::Write(_) => Handled,
            }
        }

        #[state]
        fn sink_first(sink: &mut Sink<'_, '_>, note: &Note) -> Outcome<Self> {
            sink.lines.push("sink_first");

            match note {
                Note::Next => Transition(State::ReceiverAndNote.into()),
                Note::Write(_) => Handled,
            }
        }

        #[state]
        fn receiver_and_note(&self, note: &Note) -> Outcome<Self> {
            match note {
                Note::Next if self.calls > 0 => Transition(State::SinkOnly.into()),
                _ => Handled,
            }
        }

        #[state]
        fn sink_only(sink: &mut Sink<'_, '_>) -> Outcome<Self> {
            sink.lines.push("sink_only");

            Transition(State::Everything.into())
        }
    }

    /// Sends `notes` to `machine` and returns the name of the state after each.
    pub fn drive<'ctx, 'data: 'ctx>(
        machine: &mut sotu::blocking::StateMachine<Recorder>,
        sink: &mut Sink<'ctx, 'data>,
        notes: &[Note],
    ) -> Vec<&'static str> {
        notes
            .iter()
            .map(|note| {
                let _ = machine
                    .handle(*note, sink)
                    .expect("the recorder cannot fail");

                match machine.state() {
                    Some(State::Everything) => "Everything",
                    Some(State::NoteFirst) => "NoteFirst",
                    Some(State::SinkFirst) => "SinkFirst",
                    Some(State::ReceiverAndNote) => "ReceiverAndNote",
                    Some(State::SinkOnly) => "SinkOnly",
                    None => "None",
                }
            })
            .collect()
    }
}

#[test]
fn handlers_receive_the_borrowed_context_and_the_event_in_any_order() {
    use recorder::{Note, Recorder, Sink, drive};

    let mut lines = Vec::new();
    let mut sink = Sink { lines: &mut lines };
    let mut machine = Recorder { calls: 0 }.state_machine().init(&mut sink);

    let states = drive(
        &mut machine,
        &mut sink,
        &[
            Note::Write("first"),
            Note::Next,
            Note::Write("ignored"),
            Note::Next,
            Note::Next,
            Note::Next,
        ],
    );

    assert_eq!(
        states,
        [
            "Everything",
            "NoteFirst",
            "NoteFirst",
            "SinkFirst",
            "ReceiverAndNote",
            "SinkOnly",
        ]
    );
    assert_eq!(machine.calls, 2);
    assert_eq!(
        lines,
        [
            "everything",
            "first",
            "everything",
            "note_first",
            "note_first",
            "sink_first",
        ]
    );
}

#[test]
fn context_that_borrows_a_buffer_can_be_replaced_between_calls() {
    use recorder::{Note, Recorder, Sink};

    let mut first = Vec::new();
    let mut second = Vec::new();
    let mut machine = Recorder { calls: 0 }
        .state_machine()
        .init(&mut Sink { lines: &mut first });

    let _ = machine
        .handle(Note::Write("one"), &mut Sink { lines: &mut first })
        .expect("the recorder cannot fail");
    let _ = machine
        .handle(Note::Write("two"), &mut Sink { lines: &mut second })
        .expect("the recorder cannot fail");

    assert_eq!(first, ["everything", "one"]);
    assert_eq!(second, ["everything", "two"]);
}

// MARK: Default names

mod plain {
    use super::*;

    /// A machine with the default names `event` and `context` and the context
    /// type `()`.
    pub struct Plain {
        pub seen: Vec<u8>,
    }

    #[state_machine(initial = State::Only)]
    impl Plain {
        #[state]
        fn only(&mut self, context: &mut (), event: &u8) -> Outcome<Self> {
            let () = context;

            self.seen.push(*event);

            Handled
        }
    }
}

#[test]
fn default_names_and_the_unit_context_need_no_keys() {
    let mut machine = plain::Plain { seen: Vec::new() }
        .state_machine()
        .init(&mut ());

    let _ = machine.handle(3_u8, &mut ()).expect("plain cannot fail");
    let _ = machine.handle(5_u8, &mut ()).expect("plain cannot fail");

    assert_eq!(machine.seen, [3, 5]);
}
