use std::format;

use crate::tests::{Washer, WasherError};
use crate::{Failed, Failure, Rejection};

#[test]
fn debug_names_the_variant_and_shows_every_field() {
    let rejected = Failure::<Washer>::Rejected {
        event: (),
        reason: Rejection::Poisoned,
    };
    let selection = Failure::<Washer>::Selection {
        error: WasherError::Jammed,
        event: (),
    };
    let completion = Failure::<Washer>::Completion {
        error: WasherError::Jammed,
    };
    let execution = Failure::<Washer>::Execution(Failed {
        error: WasherError::Jammed,
        recovered: true,
    });

    assert_eq!(
        format!("{rejected:?}"),
        "Rejected { event: (), reason: Poisoned }"
    );
    assert_eq!(
        format!("{selection:?}"),
        "Selection { error: Jammed, event: () }"
    );
    assert_eq!(format!("{completion:?}"), "Completion { error: Jammed }");
    assert_eq!(
        format!("{execution:?}"),
        "Execution(Failed { error: Jammed, recovered: true })"
    );
}
