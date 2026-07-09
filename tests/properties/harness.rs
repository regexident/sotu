//! The parts that every fixture machine shares.
//!
//! The payload bits of an event decide which functions of a fixture fail and
//! which guards hold. The model reads the same bits, so both sides see one
//! event.

use proptest::prelude::*;
use test_strategy::Arbitrary;

use crate::model::{CallKind, Event};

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
/// composite states. The effect function belongs to no state, so no scope
/// limits it.
pub fn fails(bits: u32, kind: CallKind, composite: bool) -> bool {
    let flag = match kind {
        CallKind::Event => FAIL_EVENT,
        CallKind::Entry => FAIL_ENTRY,
        CallKind::Exit => FAIL_EXIT,
        CallKind::Completion => FAIL_COMPLETION,
        CallKind::Effect => FAIL_EFFECT,
        CallKind::Recovery | CallKind::Dropped => return false,
    };

    if bits & flag == 0 {
        return false;
    }

    if kind == CallKind::Effect || bits & SCOPES == 0 {
        return true;
    }

    let scope = match composite {
        true => ONLY_COMPOSITE,
        false => ONLY_SIMPLE,
    };

    bits & scope != 0
}

// MARK: Events

/// The number of event kinds that a fixture answers. It is the argument of the
/// strategy of [`Input`].
#[derive(Default, Copy, Clone, Debug)]
pub struct Kinds(pub u32);

/// The event of every fixture. It has the same fields as the event of the
/// model.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug, Arbitrary)]
#[arbitrary(args = Kinds)]
pub struct Input {
    #[strategy(0..args.0)]
    pub kind: u32,
    #[strategy(payload())]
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
/// guard bits.
fn payload() -> impl Strategy<Value = u32> {
    (failures(), proptest::bits::u32::masked(GUARDS)).prop_map(|(failure, guards)| failure | guards)
}

#[cfg(test)]
mod tests {
    use test_strategy::proptest;

    use super::*;

    fn failing_kinds(bits: u32, composite: bool) -> Vec<CallKind> {
        [
            CallKind::Event,
            CallKind::Entry,
            CallKind::Exit,
            CallKind::Completion,
            CallKind::Effect,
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
    fn recovery_function_and_drops_never_fail() {
        for kind in [CallKind::Recovery, CallKind::Dropped] {
            assert!(!fails(u32::MAX, kind, false));
            assert!(!fails(u32::MAX, kind, true));
        }
    }

    #[proptest]
    fn input_has_a_kind_below_the_count_and_only_the_known_bits(
        #[strategy(any_with::<Input>(Kinds(5)))] input: Input,
    ) {
        let known = FAILURES.iter().sum::<u32>() | SCOPES | GUARDS;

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
