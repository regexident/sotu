use std::format;

use crate::tests::{Washer, WasherExitPoint};
use crate::{Response, Termination};

#[test]
fn debug_of_response_shows_the_variant_and_the_deferred_event() {
    assert_eq!(format!("{:?}", Response::<Washer>::Consumed), "Consumed");
    assert_eq!(
        format!("{:?}", Response::<Washer>::Transitioned),
        "Transitioned"
    );
    assert_eq!(format!("{:?}", Response::<Washer>::Discarded), "Discarded");
    assert_eq!(
        format!("{:?}", Response::<Washer>::Deferred(())),
        "Deferred(())"
    );
    assert_eq!(
        format!("{:?}", Response::<Washer>::Terminated),
        "Terminated"
    );
}

#[test]
fn debug_of_termination_shows_the_variant_and_the_exit_point() {
    assert_eq!(
        format!("{:?}", Termination::<Washer>::Completed),
        "Completed"
    );
    assert_eq!(
        format!(
            "{:?}",
            Termination::<Washer>::Exited(WasherExitPoint::Drained)
        ),
        "Exited(Drained)"
    );
    assert_eq!(
        format!("{:?}", Termination::<Washer>::Terminated),
        "Terminated"
    );
}
