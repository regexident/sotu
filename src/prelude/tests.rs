use crate::prelude::*;
use crate::tests::{Washer, WasherError, WasherExitPoint};

fn answer(selector: u8) -> Outcome<Washer> {
    match selector {
        0 => Handled,
        1 => Unhandled,
        2 => Defer,
        3 => Transition(Target::terminate()),
        _ => LocalTransition(Target::terminate()),
    }
}

#[test]
fn glob_import_brings_the_five_outcome_variants_into_scope() {
    assert!(matches!(answer(0), Outcome::Handled));
    assert!(matches!(answer(1), Outcome::Unhandled));
    assert!(matches!(answer(2), Outcome::Defer));
    assert!(matches!(answer(3), Outcome::Transition(_)));
    assert!(matches!(answer(4), Outcome::LocalTransition(_)));
}

#[test]
fn glob_import_brings_response_termination_and_failure_into_scope() {
    let response = Response::<Washer>::Deferred(());
    let termination = Termination::<Washer>::Exited(WasherExitPoint::Drained);
    let failure = Failure::<Washer>::Completion {
        error: WasherError::Jammed,
    };

    assert!(matches!(response, Response::Deferred(())));
    assert!(matches!(
        termination,
        Termination::Exited(WasherExitPoint::Drained)
    ));
    assert!(matches!(
        failure,
        Failure::Completion {
            error: WasherError::Jammed
        }
    ));
}

#[test]
fn glob_import_brings_never_into_scope_as_an_uninhabited_type() {
    // The pattern is irrefutable only if `Never` has no values.
    let Ok(value) = Ok::<u8, Never>(7);

    assert_eq!(value, 7);
}
