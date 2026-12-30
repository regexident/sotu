//! The parts that every fixture machine shares: the event, the context that
//! carries the trace, the state-local data and the error.
//!
//! A fixture function appends one [`Call`] to the trace of the context before
//! it answers or fails. The payload bits of an event decide which functions
//! fail and which guards hold. The model reads the same bits, so both sides see
//! one event.

use std::cell::RefCell;
use std::mem;

use proptest::prelude::*;
use test_strategy::Arbitrary;

use crate::common::Pause;
use crate::model::{Call, CallKind, Event, Name};

// MARK: Payload bits

/// Makes the handlers fail.
pub const FAIL_EVENT: u32 = 1 << 0;
/// Makes the entry behaviors fail.
pub const FAIL_ENTRY: u32 = 1 << 1;
/// Makes the exit behaviors fail.
pub const FAIL_EXIT: u32 = 1 << 2;
/// Makes the completion functions fail.
pub const FAIL_COMPLETION: u32 = 1 << 3;
/// Makes the effect function fail.
pub const FAIL_EFFECT: u32 = 1 << 4;
/// Makes the choice functions fail. Only the events of a fixture with choices
/// carry this bit.
pub const FAIL_CHOICE: u32 = 1 << 11;
/// Makes the exit behaviors of submachine states fail, and no other function.
/// The exit behaviors of a child then run without a failure before the one of
/// the submachine state fails. Only the events of a fixture with submachine
/// states carry this bit.
pub const FAIL_SUBMACHINE_EXIT: u32 = 1 << 12;
/// Limits a failure to the functions of simple states.
pub const ONLY_SIMPLE: u32 = 1 << 5;
/// Limits a failure to the functions of composite states.
pub const ONLY_COMPOSITE: u32 = 1 << 6;
/// A bit that a rule of a fixture can ask for.
pub const GUARD_A: u32 = 1 << 7;
/// A bit that a rule of a fixture can ask for.
pub const GUARD_B: u32 = 1 << 8;
/// A bit that a rule of a fixture can ask for.
pub const GUARD_C: u32 = 1 << 9;
/// A bit that a rule of a fixture can ask for.
pub const GUARD_D: u32 = 1 << 10;

const FAILURES: [u32; 5] = [
    FAIL_EVENT,
    FAIL_ENTRY,
    FAIL_EXIT,
    FAIL_COMPLETION,
    FAIL_EFFECT,
];
const SCOPES: u32 = ONLY_SIMPLE | ONLY_COMPOSITE;
const GUARDS: u32 = GUARD_A | GUARD_B | GUARD_C | GUARD_D;

/// Returns `true` if a call of the kind `kind` fails when the payload is
/// `bits`.
///
/// A failure flag makes every function of its kind fail. A scope flag limits
/// the failure to the functions of simple states or to the functions of
/// composite states. The effect function and the choice functions belong to no
/// state, so no scope limits them.
pub fn fails(bits: u32, kind: CallKind, composite: bool) -> bool {
    let flag = match kind {
        CallKind::Event => FAIL_EVENT,
        CallKind::Entry => FAIL_ENTRY,
        CallKind::Exit => FAIL_EXIT,
        CallKind::Completion => FAIL_COMPLETION,
        CallKind::Effect => FAIL_EFFECT,
        CallKind::Choice => FAIL_CHOICE,
        CallKind::Recovery | CallKind::Dropped => return false,
    };

    if bits & flag == 0 {
        return false;
    }

    if matches!(kind, CallKind::Effect | CallKind::Choice) || bits & SCOPES == 0 {
        return true;
    }

    let scope = match composite {
        true => ONLY_COMPOSITE,
        false => ONLY_SIMPLE,
    };

    bits & scope != 0
}

// MARK: Events

/// What a fixture answers: the number of event kinds, and whether the fixture
/// has choice functions. It is the argument of the strategy of [`Input`].
///
/// Only the events for a fixture with choices can carry the bit
/// [`FAIL_CHOICE`], and only the events for a fixture with submachine states the
/// bit [`FAIL_SUBMACHINE_EXIT`]. A fixture without them draws the same events
/// that it drew before the bits existed.
#[derive(Default, Copy, Clone, Debug)]
pub struct Kinds {
    pub count: u32,
    pub choices: bool,
    pub submachines: bool,
}

/// The event of every fixture. It has the same fields as the event of the
/// model.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug, Arbitrary)]
#[arbitrary(args = Kinds)]
pub struct Input {
    #[strategy(0..args.count)]
    pub kind: u32,
    #[strategy(payload(args.choices, args.submachines))]
    pub bits: u32,
}

impl From<Input> for Event {
    fn from(input: Input) -> Self {
        Self {
            kind: input.kind,
            bits: input.bits,
        }
    }
}

/// The failure flags that a call of `reset` runs with.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Arbitrary)]
pub struct Failing(#[strategy(failures())] pub u32);

/// Returns the strategy of the failure flags. Most values set none, so that
/// most steps run to the end.
fn failures() -> impl Strategy<Value = u32> {
    let kinds = proptest::sample::select(FAILURES.to_vec());
    let scopes = proptest::sample::select(vec![0, ONLY_SIMPLE, ONLY_COMPOSITE]);

    prop_oneof![
        12 => Just(0),
        3 => (kinds, scopes).prop_map(|(kind, scope)| kind | scope),
        1 => proptest::bits::u32::masked(SCOPES | FAILURES.iter().sum::<u32>()),
    ]
}

/// Returns the strategy of the payload of an event: the failure flags and the
/// guard bits, for a fixture with `choices` also the flag that fails the choice
/// functions, and for a fixture with `submachines` also the flag that fails the
/// exit behaviors of the submachine states.
fn payload(choices: bool, submachines: bool) -> BoxedStrategy<u32> {
    let flags = (failures(), proptest::bits::u32::masked(GUARDS))
        .prop_map(|(failure, guards)| failure | guards);

    let flags = match choices {
        false => flags.boxed(),
        true => (flags, prop_oneof![7 => Just(0), 1 => Just(FAIL_CHOICE)])
            .prop_map(|(flags, choice)| flags | choice)
            .boxed(),
    };

    match submachines {
        false => flags,
        true => (
            flags,
            prop_oneof![7 => Just(0), 1 => Just(FAIL_SUBMACHINE_EXIT)],
        )
            .prop_map(|(flags, exit)| flags | exit)
            .boxed(),
    }
}

// MARK: Suspension

/// Returns how often each call of a step suspends if the payload of the step is
/// `bits`.
///
/// The number depends on the payload only, so that random events also vary the
/// suspension of the awaitable fixtures. A step that has no payload bit set
/// never suspends.
pub fn pauses(bits: u32) -> usize {
    bits.count_ones() as usize % 4
}

// MARK: Errors

/// The error of every fixture: the call that failed.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Fault(pub Call);

// MARK: State-local data

thread_local! {
    /// The drops that happened since the context last took them. A drop has no
    /// access to the context, so it leaves its entry here and the next call of
    /// the context moves it into the trace.
    static DROPPED: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the drops that no trace has taken yet.
pub fn discard_drops() {
    DROPPED.with(|dropped| dropped.borrow_mut().clear());
}

/// The state-local data of a fixture state.
///
/// A slot records its drop in the trace only after its state was entered. A
/// target that the engine does not enter, for example after a failing exit
/// behavior, drops its slot without an entry in the trace. The model creates the
/// data when it enters the state, so it has no entry for such a slot.
///
/// A clone is a slot that is not entered. History keeps a clone of the data of
/// the leaf that exited. The model has no entry for the drop of such a copy
/// either, and the entry behavior of the restored state enters the copy.
#[derive(Debug)]
pub struct Slot {
    name: Name,
    pub value: u32,
    entered: bool,
}

impl Slot {
    /// Returns the data that a target gives to the state `name`.
    pub fn new(name: Name, value: u32) -> Self {
        Self {
            name,
            value,
            entered: false,
        }
    }

    /// Returns the data of the state `name`, which is active already.
    pub fn entered(name: Name, value: u32) -> Self {
        Self {
            entered: true,
            ..Self::new(name, value)
        }
    }

    /// Marks the state as entered. The entry behavior calls this first.
    pub fn enter(&mut self) {
        self.entered = true;
    }
}

impl Clone for Slot {
    fn clone(&self) -> Self {
        Self::new(self.name, self.value)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if self.entered {
            let call = Call::dropped(self.name, self.value);

            DROPPED.with(|dropped| dropped.borrow_mut().push(call));
        }
    }
}

// MARK: Context

/// The context of every fixture: the trace, the event of the current step and
/// the failure flags.
///
/// The completion functions and the recovery function receive no event, so
/// they read it here.
#[derive(Default)]
pub struct Log {
    calls: Vec<Call>,
    pub event: Input,
    fail: u32,
    pauses: usize,
}

impl Log {
    /// Starts a step that handles `event` and fails the calls that the flags
    /// `fail` select.
    pub fn begin(&mut self, event: Input, fail: u32) {
        self.event = event;
        self.fail = fail;
    }

    /// Makes each call of the awaitable fixtures suspend `count` times in the
    /// step. The count is `0` until the step sets it.
    pub fn set_pauses(&mut self, count: usize) {
        self.pauses = count;
    }

    /// Ends the step and returns its trace.
    pub fn finish(&mut self) -> Vec<Call> {
        self.flush();
        self.event = Input::default();
        self.fail = 0;
        self.pauses = 0;

        mem::take(&mut self.calls)
    }

    /// Like [`Log::simple`], and then suspends as often as the step asks.
    ///
    /// The call suspends also if it fails, so that every call of a step has the
    /// same number of suspension points.
    pub async fn simple_paused(&mut self, call: Call) -> Result<(), Fault> {
        let result = self.simple(call);

        self.pause().await;

        result
    }

    /// Like [`Log::composite`], and then suspends as often as the step asks.
    pub async fn composite_paused(&mut self, call: Call) -> Result<(), Fault> {
        let result = self.composite(call);

        self.pause().await;

        result
    }

    /// Like [`Log::submachine_exit`], and then suspends as often as the step
    /// asks.
    pub async fn submachine_exit_paused(&mut self, call: Call) -> Result<(), Fault> {
        let result = self.submachine_exit(call);

        self.pause().await;

        result
    }

    /// Like [`Log::note`], and then suspends as often as the step asks.
    pub async fn note_paused(&mut self, call: Call) {
        self.note(call);
        self.pause().await;
    }

    fn pause(&self) -> Pause {
        Pause::times(self.pauses)
    }

    /// Appends `call` for a function of a simple state, or for the effect
    /// function, and fails if the flags select it.
    pub fn simple(&mut self, call: Call) -> Result<(), Fault> {
        self.record(call, false)
    }

    /// Appends `call` for a function of a composite state and fails if the flags
    /// select it.
    pub fn composite(&mut self, call: Call) -> Result<(), Fault> {
        self.record(call, true)
    }

    /// Appends `call` for the exit behavior of a submachine state and fails if
    /// the flags select it, as for a simple state or with
    /// [`FAIL_SUBMACHINE_EXIT`].
    pub fn submachine_exit(&mut self, call: Call) -> Result<(), Fault> {
        if self.fail & FAIL_SUBMACHINE_EXIT == 0 {
            return self.simple(call);
        }

        self.note(call);

        Err(Fault(call))
    }

    /// Appends `call` for a function that cannot fail.
    pub fn note(&mut self, call: Call) {
        self.flush();
        self.calls.push(call);
    }

    fn record(&mut self, call: Call, composite: bool) -> Result<(), Fault> {
        self.note(call);

        match fails(self.fail, call.kind, composite) {
            true => Err(Fault(call)),
            false => Ok(()),
        }
    }

    /// Moves the drops that happened since the last call in front of the next
    /// entry, so that the trace shows them at their place.
    fn flush(&mut self) {
        DROPPED.with(|dropped| self.calls.append(&mut dropped.borrow_mut()));
    }
}

// MARK: Calls of the fixture functions

/// Calls the method of [`Log`] that the source names, in a function of a
/// blocking fixture.
///
/// `awaitable_log!` takes the same source, so that one macro of a fixture can
/// write the machines of both engines.
macro_rules! blocking_log {
    ($log:ident.$method:ident($call:expr)) => {
        $log.$method($call)
    };
}

/// Like `blocking_log!` for a function of an awaitable fixture: calls the method
/// of [`Log`] that also suspends, and awaits it.
macro_rules! awaitable_log {
    ($log:ident.simple($call:expr)) => {
        $log.simple_paused($call).await
    };
    ($log:ident.composite($call:expr)) => {
        $log.composite_paused($call).await
    };
    ($log:ident.submachine_exit($call:expr)) => {
        $log.submachine_exit_paused($call).await
    };
    ($log:ident.note($call:expr)) => {
        $log.note_paused($call).await
    };
}

// MARK: Calls of the engines

/// Runs a call of a blocking engine in a test of a fixture that a macro writes
/// for both engines. Returns the output of `$call` and `0`, because a blocking
/// call cannot return [`Poll::Pending`].
///
/// `awaitable_run!` takes the same source.
macro_rules! blocking_run {
    ($call:expr) => {
        ($call, 0)
    };
}

/// Like `blocking_run!` for a call of an awaitable engine: polls the future of
/// `$call` until it completes, and returns its output together with the number
/// of polls that returned [`Poll::Pending`].
macro_rules! awaitable_run {
    ($call:expr) => {
        $crate::common::poll_counting($call)
    };
}

pub(crate) use {awaitable_log, awaitable_run, blocking_log, blocking_run};

#[cfg(test)]
mod tests {
    use test_strategy::proptest;

    use super::*;
    use crate::common::poll_counting;

    fn failing_kinds(bits: u32, composite: bool) -> Vec<CallKind> {
        [
            CallKind::Event,
            CallKind::Entry,
            CallKind::Exit,
            CallKind::Completion,
            CallKind::Effect,
            CallKind::Choice,
        ]
        .into_iter()
        .filter(|kind| fails(bits, *kind, composite))
        .collect()
    }

    #[test]
    fn failure_flag_makes_only_the_functions_of_its_kind_fail() {
        assert_eq!(failing_kinds(FAIL_EXIT, false), [CallKind::Exit]);
        assert_eq!(
            failing_kinds(FAIL_ENTRY | FAIL_COMPLETION, true),
            [CallKind::Entry, CallKind::Completion]
        );
        assert_eq!(failing_kinds(GUARD_A | GUARD_D, true), []);
    }

    #[test]
    fn scope_flag_limits_a_failure_but_not_the_effect_function() {
        let bits = FAIL_EVENT | FAIL_EFFECT | ONLY_COMPOSITE;

        assert_eq!(
            failing_kinds(bits, true),
            [CallKind::Event, CallKind::Effect]
        );
        assert_eq!(failing_kinds(bits, false), [CallKind::Effect]);
        assert_eq!(
            failing_kinds(FAIL_EVENT | ONLY_SIMPLE | ONLY_COMPOSITE, false),
            [CallKind::Event]
        );
    }

    #[test]
    fn choice_flag_fails_only_the_choice_functions_whatever_the_scope() {
        assert_eq!(failing_kinds(FAIL_CHOICE, false), [CallKind::Choice]);
        assert_eq!(failing_kinds(FAIL_CHOICE, true), [CallKind::Choice]);
        assert_eq!(
            failing_kinds(FAIL_CHOICE | ONLY_SIMPLE, true),
            [CallKind::Choice]
        );
    }

    #[test]
    fn recovery_function_and_drops_never_fail() {
        for kind in [CallKind::Recovery, CallKind::Dropped] {
            assert!(!fails(u32::MAX, kind, false));
            assert!(!fails(u32::MAX, kind, true));
        }
    }

    #[test]
    fn log_returns_the_calls_in_order_and_fails_the_selected_one() {
        let mut log = Log::default();

        log.begin(Input { kind: 3, bits: 0 }, FAIL_EXIT | ONLY_SIMPLE);

        assert_eq!(log.simple(Call::entry("A")), Ok(()));
        assert_eq!(log.composite(Call::exit("Outer")), Ok(()));
        assert_eq!(log.simple(Call::exit("A")), Err(Fault(Call::exit("A"))));
        assert_eq!(log.simple(Call::effect("E")), Ok(()));
        assert_eq!(
            log.finish(),
            [
                Call::entry("A"),
                Call::exit("Outer"),
                Call::exit("A"),
                Call::effect("E"),
            ]
        );
        assert_eq!(log.event, Input::default());
        assert_eq!(log.simple(Call::exit("A")), Ok(()));
    }

    #[test]
    fn pauses_count_the_payload_bits_modulo_four() {
        assert_eq!(pauses(0), 0);
        assert_eq!(pauses(GUARD_A), 1);
        assert_eq!(pauses(GUARD_A | GUARD_B | GUARD_C), 3);
        assert_eq!(pauses(GUARD_A | GUARD_B | GUARD_C | GUARD_D), 0);
        assert_eq!(pauses(u32::MAX), 0);
        assert_eq!(pauses(u32::MAX >> 1), 3);
    }

    #[test]
    fn paused_call_suspends_after_it_wrote_its_entry_and_fails_after_the_suspension() {
        let mut log = Log::default();

        log.begin(Input { kind: 0, bits: 0 }, FAIL_EXIT | ONLY_SIMPLE);
        log.set_pauses(2);

        assert_eq!(
            poll_counting(log.simple_paused(Call::entry("A"))),
            (Ok(()), 2)
        );
        assert_eq!(
            poll_counting(log.simple_paused(Call::exit("A"))),
            (Err(Fault(Call::exit("A"))), 2)
        );
        assert_eq!(
            poll_counting(log.composite_paused(Call::exit("Outer"))),
            (Ok(()), 2)
        );
        assert_eq!(poll_counting(log.note_paused(Call::recovery())), ((), 2));
        assert_eq!(
            log.finish(),
            [
                Call::entry("A"),
                Call::exit("A"),
                Call::exit("Outer"),
                Call::recovery(),
            ]
        );
    }

    #[test]
    fn finish_ends_the_suspension_of_the_step() {
        let mut log = Log::default();

        log.set_pauses(3);
        log.finish();

        assert_eq!(
            poll_counting(log.simple_paused(Call::entry("A"))),
            (Ok(()), 0)
        );
    }

    #[test]
    fn slot_puts_its_drop_between_the_calls_around_it_once_entered() {
        discard_drops();

        let mut log = Log::default();
        let mut entered = Slot::new("Counted", 7);
        let never_entered = Slot::new("Skipped", 9);

        entered.enter();
        entered.value += 1;
        log.note(Call::exit("Counted").with_data(entered.value));
        drop(entered);
        drop(never_entered);
        log.note(Call::effect("Taken"));

        assert_eq!(
            log.finish(),
            [
                Call::exit("Counted").with_data(8),
                Call::dropped("Counted", 8),
                Call::effect("Taken"),
            ]
        );
    }

    #[test]
    fn clone_of_an_entered_slot_keeps_the_value_and_drops_without_an_entry_call() {
        discard_drops();

        let mut log = Log::default();
        let entered = Slot::entered("Counted", 4);
        let copy = entered.clone();

        assert_eq!(copy.value, 4);

        drop(copy);

        assert_eq!(log.finish(), []);

        drop(entered);

        assert_eq!(log.finish(), [Call::dropped("Counted", 4)]);
    }

    #[test]
    fn clone_of_a_slot_records_its_drop_once_the_state_entered_it() {
        discard_drops();

        let mut log = Log::default();
        let mut copy = Slot::entered("Counted", 4).clone();

        discard_drops();
        copy.enter();
        drop(copy);

        assert_eq!(log.finish(), [Call::dropped("Counted", 4)]);
    }

    #[test]
    fn slot_of_an_active_state_records_its_drop_without_an_entry_call() {
        discard_drops();

        let mut log = Log::default();

        drop(Slot::entered("Counted", 4));

        assert_eq!(log.finish(), [Call::dropped("Counted", 4)]);
    }

    #[proptest]
    fn input_has_a_kind_below_the_count_and_only_the_known_bits(
        #[strategy(any_with::<Input>(Kinds { count: 5, choices: false, submachines: false }))]
        input: Input,
    ) {
        let known = FAILURES.iter().sum::<u32>() | SCOPES | GUARDS;

        prop_assert!(input.kind < 5);
        prop_assert_eq!(input.bits & !known, 0);
    }

    #[proptest]
    fn input_for_a_fixture_with_choices_may_also_carry_the_choice_flag(
        #[strategy(any_with::<Input>(Kinds { count: 5, choices: true, submachines: false }))] input: Input,
    ) {
        let known = FAILURES.iter().sum::<u32>() | SCOPES | GUARDS | FAIL_CHOICE;

        prop_assert!(input.kind < 5);
        prop_assert_eq!(input.bits & !known, 0);
    }

    #[proptest]
    fn failing_flags_hold_only_failure_and_scope_bits(
        #[strategy(any::<Failing>())] failing: Failing,
    ) {
        let known = FAILURES.iter().sum::<u32>() | SCOPES;

        prop_assert_eq!(failing.0 & !known, 0);
    }
}
