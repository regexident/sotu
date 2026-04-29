//! Unit tests of the analysis.
//!
//! The tests run the parse stage and the analysis on source text, without a
//! compiler run. The `span-locations` feature of `proc-macro2` makes the span
//! of an error report the source text that it covers.

use proc_macro2::TokenStream;
use syn::Error;

use super::{Analysis, analyze};
use crate::parse::{Parsed, parse};

fn analyze_source(attribute: &str, item: &str) -> Analysis {
    let attribute: TokenStream = attribute
        .parse()
        .expect("the test attribute is valid tokens");
    let item: TokenStream = item.parse().expect("the test item is valid tokens");

    match parse(attribute, item) {
        Parsed::Impl(syntax) => analyze(*syntax),
        Parsed::Rejected { errors, .. } => panic!("rejected: {errors:?}"),
    }
}

const INITIAL: &str = "initial = State::Off";

/// Returns the message of `error` and the source text that its span covers.
fn located(error: &Error) -> (String, Option<String>) {
    (error.to_string(), error.span().source_text())
}

fn variants(analysis: &Analysis) -> Vec<String> {
    analysis
        .model
        .states
        .iter()
        .map(|state| state.variant.to_string())
        .collect()
}

// MARK: States

#[test]
fn each_state_function_gives_one_state_in_source_order() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn helper() {}
            #[state] fn on() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(variants(&analysis), ["Off", "On"]);
}

#[test]
fn function_name_in_snake_case_gives_a_variant_name_in_pascal_case() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn warming_up(event: &Input) {}
            #[state] fn step2() {}
            #[state] fn r#type() {}
            #[state] fn _hidden() {}
            #[state] fn many__gaps_() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        variants(&analysis),
        ["WarmingUp", "Step2", "Type", "Hidden", "ManyGaps"]
    );
}

#[test]
fn variant_has_the_span_of_its_function_name() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp { #[state] fn warming_up(event: &Input) {} }",
    );

    assert_eq!(
        analysis.model.states[0].variant.span().source_text(),
        Some("warming_up".to_owned())
    );
}

#[test]
fn function_name_without_a_valid_variant_is_reported_at_the_name_and_skipped() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn __() {}
            #[state] fn _1st() {}
            #[state] fn self_() {}
            #[state] fn on(event: &Input) {}
        }",
    );
    let message = "This function name does not give a valid state name. \
                   Start the name with a letter, after any underscores.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("__".to_owned())),
            (message.to_owned(), Some("_1st".to_owned())),
            (message.to_owned(), Some("self_".to_owned())),
        ]
    );
    assert_eq!(variants(&analysis), ["On"]);
}

// MARK: Errors of the parse stage

#[test]
fn errors_of_the_parse_stage_come_first_and_the_states_stay() {
    let analysis = analyze_source(
        "initial = State::Off, speed = 3",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[state] fn __() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `speed`. The accepted keys are `initial`.".to_owned(),
                Some("speed".to_owned())
            ),
            (
                "This function name does not give a valid state name. \
                 Start the name with a letter, after any underscores."
                    .to_owned(),
                Some("__".to_owned())
            ),
        ]
    );
    assert_eq!(variants(&analysis), ["Off"]);
}
