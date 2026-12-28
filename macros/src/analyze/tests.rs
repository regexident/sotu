//! Unit tests of the analysis.
//!
//! The tests run the parse stage and the analysis on source text, without a
//! compiler run. The `span-locations` feature of `proc-macro2` makes the span
//! of an error report the source text that it covers.

use proc_macro2::{Span, TokenStream};
use quote::ToTokens;
use syn::{Error, Ident};

use super::{Analysis, Argument, Call, Composite, HistoryKind, Mode, State, StateKind, analyze};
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

// sotu[verify state.distinct-names]
#[test]
fn second_function_that_gives_a_state_name_again_is_reported_at_its_name_and_left_out() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn warm_up(event: &Input) {}
            #[state] fn on(event: &Input) {}
            #[state] fn warm__up(event: &Input) {}
            #[state] fn _warm_up(event: &Input) {}
        }",
    );
    let message = "Duplicate state `WarmUp`. \
                   Give each function a name that gives a different state name.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("warm__up".to_owned())),
            (message.to_owned(), Some("_warm_up".to_owned())),
        ]
    );
    assert_eq!(variants(&analysis), ["WarmUp", "On"]);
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
        "initial = State::Off, initial = State::On",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[state] fn __() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Duplicate key `initial`. Give each key one value only.".to_owned(),
                Some("initial".to_owned())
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

#[test]
fn second_vertex_attribute_of_a_function_is_reported_at_it_and_the_first_attribute_decides() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            #[composite_state(initial = State::Off)]
            fn off(event: &Input) {}

            #[composite_state(initial = State::Off)]
            #[final_state]
            fn on() {}

            #[final_state]
            #[state(entry = warm_up)]
            fn done() {}

            fn warm_up() {}
        }",
    );
    let message = "A function declares one vertex. \
                   Remove this attribute, or move it to another function.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            "#[composite_state(initial = State::Off)]",
            "#[final_state]",
            "#[state(entry = warm_up)]"
        ]
        .map(|attribute| (message.to_owned(), Some(attribute.to_owned())))
    );
    assert_eq!(
        analysis
            .model
            .states
            .iter()
            .map(|state| (state.variant.to_string(), state.kind))
            .collect::<Vec<_>>(),
        [
            ("Off".to_owned(), StateKind::Simple),
            ("Done".to_owned(), StateKind::Final)
        ]
    );
    assert_eq!(
        analysis
            .model
            .composites
            .iter()
            .map(|composite| composite.variant.to_string())
            .collect::<Vec<_>>(),
        ["On"]
    );
}

// MARK: Model of a machine

fn normalized(tokens: impl ToTokens) -> String {
    tokens.into_token_stream().to_string()
}

fn messages(analysis: &Analysis) -> Vec<String> {
    analysis.errors.iter().map(ToString::to_string).collect()
}

#[test]
fn two_state_block_gives_both_states_the_initial_target_and_the_event_type() {
    let analysis = analyze_source(
        "initial = State::Off",
        "impl Lamp {
            #[state]
            fn off(&mut self, event: &Command<'static>) -> Outcome<Self> { Handled }

            #[state]
            fn on(event: &Command<'static>) -> Outcome<Self> { Handled }
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(variants(&analysis), ["Off", "On"]);
    assert_eq!(
        analysis.model.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("Command < 'static >")
    );
}

#[test]
fn event_type_is_the_one_of_the_first_handler_that_declares_it() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off() {}
            #[state] fn on(event: &First) {}
            #[state] fn dim(event: &Second) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("First")
    );
}

#[test]
fn attribute_without_initial_is_reported_and_the_states_stay() {
    let analysis = analyze_source("", "impl Lamp { #[state] fn off(event: &Input) {} }");

    assert_eq!(
        messages(&analysis),
        ["Missing `initial`. Add the key, as in `#[state_machine(initial = State::Name)]`."]
    );
    assert!(analysis.model.initial.is_none());
    assert_eq!(variants(&analysis), ["Off"]);
}

#[test]
fn block_without_an_event_parameter_is_reported_once() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn off(&self) {} }");

    assert_eq!(
        messages(&analysis),
        ["The event type is not known. Give a handler the parameter `event: &Type`."]
    );
    assert!(analysis.model.event.is_none());
}

// MARK: Receivers and parameters

#[test]
fn receivers_by_reference_and_handlers_without_receiver_are_accepted() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(&self, event: &Input) {}
            #[state] fn second(&mut self, event: &Input) {}
            #[state] fn third(self: &Self, event: &Input) {}
            #[state] fn fourth(self: &mut Self) {}
            #[state] fn fifth(event: &Input) {}
            #[state] fn sixth() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(analysis.model.states.len(), 6);
}

#[test]
fn receiver_by_value_is_reported_at_the_receiver() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(self, event: &Input) {}
            #[state] fn second(mut self) {}
            #[state] fn third(self: Box<Self>) {}
        }",
    );
    let message = "Expected `&self` or `&mut self`. Take the receiver by reference.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("self".to_owned())),
            (message.to_owned(), Some("mut self".to_owned())),
            (message.to_owned(), Some("self: Box<Self>".to_owned())),
        ]
    );
    assert_eq!(variants(&analysis), ["First", "Second", "Third"]);
}

#[test]
fn event_parameter_that_is_not_a_shared_reference_is_reported_at_its_type() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(event: Input) {}
            #[state] fn second(event: &mut Input) {}
        }",
    );
    let message = "Expected a shared reference, as in `event: &Type`.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("Input".to_owned())),
            (message.to_owned(), Some("&mut Input".to_owned())),
        ]
    );
}

// MARK: State data

/// Returns the name and the type of each field of the state `variant`.
fn fields_of(analysis: &Analysis, variant: &str) -> Vec<(String, String)> {
    analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state")
        .fields
        .iter()
        .map(|field| (field.name.to_string(), normalized(&field.ty)))
        .collect()
}

#[test]
fn parameter_with_another_name_is_a_field_of_the_state_and_an_argument_of_the_call() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input, speed: &u8, log: &mut Vec<&'static str>) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fields_of(&analysis, "Off"),
        [
            ("speed".to_owned(), "u8".to_owned()),
            ("log".to_owned(), "Vec < & 'static str >".to_owned())
        ]
    );
    assert_eq!(
        handler_arguments(&analysis),
        [vec![
            Argument::Event,
            Argument::Field(Ident::new("speed", Span::call_site())),
            Argument::Field(Ident::new("log", Span::call_site())),
        ]]
    );
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("Input")
    );
}

#[test]
fn state_without_data_parameters_has_no_fields() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn off(event: &Input) {} }");

    assert!(fields_of(&analysis, "Off").is_empty());
}

#[test]
fn functions_of_one_state_share_a_field_of_the_same_name_and_type() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(entry = begin, exit = finish, completion = settle)]
            fn counting(event: &Input, count: &mut u32) {}
            fn begin(count: &mut u32, total: &u64) {}
            fn finish(count: &u32) {}
            fn settle(total: &u64, extra: &String) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fields_of(&analysis, "Counting"),
        [
            ("count".to_owned(), "u32".to_owned()),
            ("total".to_owned(), "u64".to_owned()),
            ("extra".to_owned(), "String".to_owned()),
        ]
    );
}

#[test]
fn fields_belong_to_the_state_that_names_the_function() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(exit = leave)] fn on(event: &Input, count: &u32) {}
            #[state(exit = leave)] fn off(event: &Input, total: &i8) {}
            fn leave() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fields_of(&analysis, "On"),
        [("count".to_owned(), "u32".to_owned())]
    );
    assert_eq!(
        fields_of(&analysis, "Off"),
        [("total".to_owned(), "i8".to_owned())]
    );
}

#[test]
fn name_with_two_types_in_one_state_is_reported_at_the_second_parameter() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(exit = finish)]
            fn counting(event: &Input, count: &mut u32) {}
            fn finish(count: &u64) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Conflicting types for `count`. \
             Use the same type for `count` in each function of the state."
                .to_owned(),
            Some("count: &u64".to_owned())
        )]
    );
    // The first type stays, so that the state has the field once.
    assert_eq!(
        fields_of(&analysis, "Counting"),
        [("count".to_owned(), "u32".to_owned())]
    );
    assert!(call_of(&analysis, "Counting", |state| &state.exit).is_none());
    assert!(call_of(&analysis, "Counting", |state| &state.handler).is_some());
}

#[test]
fn same_name_with_different_types_in_two_states_is_no_conflict() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn on(event: &Input, count: &u32) {}
            #[state] fn off(event: &Input, count: &u64) {}
        }",
    );

    assert!(analysis.errors.is_empty());
}

#[test]
fn data_parameter_that_is_not_a_reference_is_reported_at_its_type() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn on(event: &Input, count: u32, other: &u8) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Expected a reference, as in `count: &Type` or `count: &mut Type`.".to_owned(),
            Some("u32".to_owned())
        )]
    );
    // The valid parameter still gives its field.
    assert_eq!(
        fields_of(&analysis, "On"),
        [("other".to_owned(), "u8".to_owned())]
    );
}

// MARK: Order of the arguments

/// Returns the arguments of the handler of each state.
fn handler_arguments(analysis: &Analysis) -> Vec<Vec<Argument>> {
    analysis
        .model
        .states
        .iter()
        .map(|state| {
            state
                .handler
                .as_ref()
                .map(|call| call.arguments.clone())
                .expect("the handler of the state has no error")
        })
        .collect()
}

#[test]
fn handler_arguments_follow_the_order_of_the_parameters() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(&self, event: &Input, context: &mut Log) {}
            #[state] fn second(&mut self, context: &mut Log, event: &Input) {}
            #[state] fn third(context: &mut Log, event: &Input) {}
            #[state] fn fourth(event: &Input, context: &mut Log) {}
            #[state] fn fifth(&self, context: &mut Log) {}
            #[state] fn sixth(context: &mut Log) {}
            #[state] fn seventh() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        handler_arguments(&analysis),
        [
            vec![Argument::Receiver, Argument::Event, Argument::Context],
            vec![Argument::Receiver, Argument::Context, Argument::Event],
            vec![Argument::Context, Argument::Event],
            vec![Argument::Event, Argument::Context],
            vec![Argument::Receiver, Argument::Context],
            vec![Argument::Context],
            vec![],
        ]
    );
}

#[test]
fn identifiers_in_the_keys_name_the_event_and_the_context_parameters() {
    let analysis = analyze_source(
        "initial = State::Off, event = command: Command, context = sink: Sink<'ctx, 'data>",
        "impl Lamp {
            #[state] fn first(&self, command: &Command, sink: &mut Sink<'_, '_>) {}
            #[state] fn second(sink: &mut Sink<'_, '_>, command: &Command) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        handler_arguments(&analysis),
        [
            vec![Argument::Receiver, Argument::Event, Argument::Context],
            vec![Argument::Context, Argument::Event],
        ]
    );
    assert_eq!(
        analysis.model.context.map(normalized).as_deref(),
        Some("Sink < 'ctx , 'data >")
    );
}

#[test]
fn default_names_are_data_parameters_when_a_key_gives_other_names() {
    let analysis = analyze_source(
        "initial = State::Off, event = command: Command, context = sink: Sink<'ctx, 'data>",
        "impl Lamp {
            #[state] fn first(command: &Command, event: &u8, context: &mut u16) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fields_of(&analysis, "First"),
        [
            ("event".to_owned(), "u8".to_owned()),
            ("context".to_owned(), "u16".to_owned())
        ]
    );
    assert_eq!(
        handler_arguments(&analysis),
        [vec![
            Argument::Event,
            Argument::Field(Ident::new("event", Span::call_site())),
            Argument::Field(Ident::new("context", Span::call_site())),
        ]]
    );
}

#[test]
fn event_key_gives_the_event_type_without_a_handler_parameter() {
    let analysis = analyze_source(
        "initial = State::Off, event = Command<'static>",
        "impl Lamp {
            #[state] fn first() {}
            #[state] fn second(event: &Other) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("Command < 'static >")
    );
}

#[test]
fn event_parameter_with_the_name_from_the_key_must_be_a_shared_reference() {
    let analysis = analyze_source(
        "initial = State::Off, event = command: Command",
        "impl Lamp { #[state] fn first(command: Command) {} }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Expected a shared reference, as in `command: &Type`.".to_owned(),
            Some("Command".to_owned())
        )]
    );
}

// MARK: Entry, exit and completion functions

/// Returns the function and the arguments of the call that `select` picks for
/// the state `variant`.
fn call_of(
    analysis: &Analysis,
    variant: &str,
    select: fn(&State) -> &Option<Call>,
) -> Option<(String, Vec<Argument>)> {
    let state = analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state");

    select(state)
        .as_ref()
        .map(|call| (call.function.to_string(), call.arguments.clone()))
}

#[test]
fn keys_of_a_state_give_calls_of_plain_functions_of_the_block() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(entry = warm_up, exit = cool_down, completion = settle)]
            fn on(event: &Input) {}

            #[state]
            fn off(event: &Input) {}

            fn warm_up(&mut self, context: &mut Log) {}
            fn cool_down(context: &mut Log) {}
            fn settle(&self) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        call_of(&analysis, "On", |state| &state.entry),
        Some((
            "warm_up".to_owned(),
            vec![Argument::Receiver, Argument::Context]
        ))
    );
    assert_eq!(
        call_of(&analysis, "On", |state| &state.exit),
        Some(("cool_down".to_owned(), vec![Argument::Context]))
    );
    assert_eq!(
        call_of(&analysis, "On", |state| &state.completion),
        Some(("settle".to_owned(), vec![Argument::Receiver]))
    );
    assert_eq!(call_of(&analysis, "Off", |state| &state.entry), None);
    assert_eq!(call_of(&analysis, "Off", |state| &state.exit), None);
    assert_eq!(call_of(&analysis, "Off", |state| &state.completion), None);
}

#[test]
fn key_that_names_no_function_of_the_block_is_reported_at_the_value() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(entry = warm_up, exit = cool_down, completion = settle)]
            fn on(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        ["warm_up", "cool_down", "settle"].map(|name| (
            format!(
                "No function named `{name}` in this `impl` block. \
                 Name a function of the block, or remove the key."
            ),
            Some(name.to_owned())
        ))
    );
    assert_eq!(variants(&analysis), ["On"]);
    assert!(call_of(&analysis, "On", |state| &state.entry).is_none());
    assert!(call_of(&analysis, "On", |state| &state.handler).is_some());
}

#[test]
fn behavior_function_that_takes_the_event_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(entry = warm_up, exit = cool_down)]
            fn on(event: &Input) {}

            fn warm_up(event: &Input) {}
            fn cool_down(&self, event: &Input, context: &mut Log) {}
        }",
    );
    let message = "This function does not receive the event. Remove the parameter.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("event: &Input".to_owned())),
            (message.to_owned(), Some("event: &Input".to_owned())),
        ]
    );
    assert!(call_of(&analysis, "On", |state| &state.entry).is_none());
    assert!(call_of(&analysis, "On", |state| &state.exit).is_none());
}

#[test]
fn completion_function_and_behaviors_of_a_composite_state_that_take_the_event_are_reported() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(completion = settle)]
            fn off(event: &Input) {}

            #[composite_state(
                initial = State::Off,
                entry = warm_up,
                exit = cool_down,
                completion = finish,
            )]
            fn on(event: &Input) {}

            fn settle(event: &First) {}
            fn warm_up(&self, event: &Second) {}
            fn cool_down(event: &Third) {}
            fn finish(context: &mut Log, event: &Fourth) {}
        }",
    );
    let message = "This function does not receive the event. Remove the parameter.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            "event: &First",
            "event: &Second",
            "event: &Third",
            "event: &Fourth"
        ]
        .map(|parameter| (message.to_owned(), Some(parameter.to_owned())))
    );
    assert!(composite_call(&analysis, "On", |composite| &composite.entry).is_none());
    assert!(composite_call(&analysis, "On", |composite| &composite.exit).is_none());
    assert!(composite_call(&analysis, "On", |composite| &composite.completion).is_none());
    assert!(composite_call(&analysis, "On", |composite| &composite.handler).is_some());
}

#[test]
fn behavior_function_with_the_event_name_from_the_key_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        "initial = State::Off, event = signal: Input",
        "impl Lamp {
            #[state(entry = warm_up)]
            fn off(signal: &Input) {}

            fn warm_up(event: &Level, signal: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This function does not receive the event. Remove the parameter.".to_owned(),
            Some("signal: &Input".to_owned())
        )]
    );
}

#[test]
fn behavior_function_with_a_parameter_of_another_name_takes_a_field_of_its_state() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(entry = warm_up)]
            fn on(event: &Input) {}

            fn warm_up(&self, speed: &u8) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fields_of(&analysis, "On"),
        [("speed".to_owned(), "u8".to_owned())]
    );
    assert_eq!(
        call_of(&analysis, "On", |state| &state.entry),
        Some((
            "warm_up".to_owned(),
            vec![
                Argument::Receiver,
                Argument::Field(Ident::new("speed", Span::call_site()))
            ]
        ))
    );
}

#[test]
fn function_that_two_states_name_is_the_function_of_both() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(exit = leave)] fn on(event: &Input) {}
            #[state(exit = leave)] fn off(event: &Input) {}
            fn leave(&mut self) {}
        }",
    );

    assert!(analysis.errors.is_empty());

    for variant in ["On", "Off"] {
        assert_eq!(
            call_of(&analysis, variant, |state| &state.exit),
            Some(("leave".to_owned(), vec![Argument::Receiver])),
            "{variant}"
        );
    }
}

// MARK: Fallible functions

/// Returns the source text of the place that marks the handler of the state
/// `variant` as fallible.
fn fallible_place(analysis: &Analysis, variant: &str) -> Option<String> {
    let state = analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state");
    let call = state.handler.as_ref().expect("the handler has no error");

    call.fallible
        .map(|span| span.source_text().expect("the span has a source text"))
}

#[test]
fn return_type_whose_last_segment_is_result_makes_the_call_fallible_at_the_return_type() {
    let analysis = analyze_source(
        "initial = State::Off, error = Fault",
        "impl Lamp {
            #[state] fn plain(event: &Input) -> Result<Outcome<Self>, Local> {}
            #[state] fn path(event: &Input) -> core::result::Result<Outcome<Self>, Local> {}
            #[state] fn module(event: &Input) -> io::Result<Outcome<Self>> {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        fallible_place(&analysis, "Plain").as_deref(),
        Some("Result<Outcome<Self>, Local>")
    );
    assert_eq!(
        fallible_place(&analysis, "Path").as_deref(),
        Some("core::result::Result<Outcome<Self>, Local>")
    );
    assert_eq!(
        fallible_place(&analysis, "Module").as_deref(),
        Some("io::Result<Outcome<Self>>")
    );
}

#[test]
fn other_return_types_make_no_call_fallible() {
    let analysis = analyze_source(
        "initial = State::Off, error = Fault",
        "impl Lamp {
            #[state] fn unit(event: &Input) {}
            #[state] fn plain(event: &Input) -> Outcome<Self> {}
            #[state] fn alias(event: &Input) -> LampResult<Outcome<Self>> {}
            #[state] fn nested(event: &Input) -> Option<Result<Outcome<Self>, Local>> {}
            #[state] fn qualified(event: &Input) -> <Self as Machine>::Result {}
            #[state] fn tuple(event: &Input) -> (Result<u8, Local>, u8) {}
        }",
    );

    assert!(analysis.errors.is_empty());

    for variant in ["Unit", "Plain", "Alias", "Nested", "Qualified", "Tuple"] {
        assert_eq!(fallible_place(&analysis, variant), None, "{variant}");
    }
}

#[test]
fn model_has_the_error_type_of_the_key_and_none_without_it() {
    let with = analyze_source(
        "initial = State::Off, error = door::Fault<'static>",
        "impl Lamp { #[state] fn off(event: &Input) {} }",
    );
    let without = analyze_source(INITIAL, "impl Lamp { #[state] fn off(event: &Input) {} }");

    assert_eq!(
        with.model.error.map(normalized).as_deref(),
        Some("door :: Fault < 'static >")
    );
    assert!(without.model.error.is_none());
}

// MARK: Recovery

const RECOVERING: &str = "initial = State::Off, error = Fault, recovery = recover";

#[test]
fn recovery_key_gives_the_call_of_a_plain_function_of_the_block() {
    let analysis = analyze_source(
        RECOVERING,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn recover(&mut self, context: &mut Log, error: &Fault) -> Target<Self> {}
        }",
    );
    let call = analysis.model.recovery.expect("the model has the recovery");

    assert!(analysis.errors.is_empty());
    assert_eq!(call.function.to_string(), "recover");
    assert_eq!(
        call.arguments,
        [Argument::Receiver, Argument::Context, Argument::Error]
    );
    assert!(call.fallible.is_none());
}

#[test]
fn recovery_function_may_leave_out_its_parameters_and_name_the_error_as_it_likes() {
    let without = analyze_source(
        RECOVERING,
        "impl Lamp { #[state] fn off(event: &Input) {} fn recover() -> Target<Self> {} }",
    );
    let named = analyze_source(
        RECOVERING,
        "impl Lamp { #[state] fn off(event: &Input) {} fn recover(cause: &Fault) {} }",
    );

    assert_eq!(
        without.model.recovery.map(|call| call.arguments),
        Some(vec![])
    );
    assert_eq!(
        named.model.recovery.map(|call| call.arguments),
        Some(vec![Argument::Error])
    );
}

#[test]
fn recovery_function_that_returns_a_result_is_not_converted() {
    let analysis = analyze_source(
        RECOVERING,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn recover() -> Result<Target<Self>, Fault> {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert!(
        analysis
            .model
            .recovery
            .is_some_and(|call| call.fallible.is_none())
    );
}

#[test]
fn recovery_without_error_is_reported_at_the_key_and_gives_no_call() {
    let analysis = analyze_source(
        "initial = State::Off, recovery = recover",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn recover() -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "`recovery` needs `error`. \
             Add the key `error = Type`, or remove the key `recovery`."
                .to_owned(),
            Some("recovery".to_owned())
        )]
    );
    assert!(analysis.model.recovery.is_none());
    assert_eq!(variants(&analysis), ["Off"]);
}

#[test]
fn recovery_key_that_names_no_function_is_reported_at_the_value() {
    let analysis = analyze_source(
        RECOVERING,
        "impl Lamp { #[state] fn off(event: &Input) {} }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "No function named `recover` in this `impl` block. \
             Name a function of the block, or remove the key."
                .to_owned(),
            Some("recover".to_owned())
        )]
    );
    assert!(analysis.model.recovery.is_none());
}

#[test]
fn recovery_without_error_and_without_function_reports_both_problems() {
    let analysis = analyze_source(
        "initial = State::Off, recovery = recover",
        "impl Lamp { #[state] fn off(event: &Input) {} }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "No function named `recover` in this `impl` block. \
                 Name a function of the block, or remove the key."
                    .to_owned(),
                Some("recover".to_owned())
            ),
            (
                "`recovery` needs `error`. \
                 Add the key `error = Type`, or remove the key `recovery`."
                    .to_owned(),
                Some("recovery".to_owned())
            ),
        ]
    );
}

#[test]
fn recovery_function_with_a_second_further_parameter_or_the_event_is_reported() {
    let analysis = analyze_source(
        RECOVERING,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn recover(error: &Fault, other: &Fault, event: &Input) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unexpected parameter `other`. \
                 This function takes the error as its only further parameter."
                    .to_owned(),
                Some("other: &Fault".to_owned())
            ),
            (
                "This function does not receive the event. Remove the parameter.".to_owned(),
                Some("event: &Input".to_owned())
            ),
        ]
    );
    assert!(analysis.model.recovery.is_none());
}

// MARK: Effect

const EFFECTIVE: &str = "initial = State::Off, effect = Heating";

#[test]
fn effect_key_and_function_give_the_effect_type_and_the_call() {
    let analysis = analyze_source(
        EFFECTIVE,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[effect] fn apply(&mut self, context: &mut Log, heating: Heating) {}
            fn helper() {}
        }",
    );
    let effect = analysis.model.effect.expect("the model has the effect");
    let call = effect.call.expect("the model has the call");

    assert!(analysis.errors.is_empty());
    assert_eq!(normalized(effect.ty), "Heating");
    assert_eq!(call.function.to_string(), "apply");
    assert_eq!(
        call.arguments,
        [Argument::Receiver, Argument::Context, Argument::Effect]
    );
    assert!(call.fallible.is_none());
}

#[test]
fn effect_function_may_return_a_result_and_take_the_effect_under_any_name() {
    let analysis = analyze_source(
        EFFECTIVE,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[effect] fn apply(what: Heating) -> Result<(), Local> {}
        }",
    );
    let call = analysis
        .model
        .effect
        .and_then(|effect| effect.call)
        .expect("the model has the call");

    assert!(analysis.errors.is_empty());
    assert_eq!(call.arguments, [Argument::Effect]);
    assert!(call.fallible.is_some());
}

#[test]
fn machine_without_the_key_and_the_attribute_has_no_effect() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn off(event: &Input) {} }");

    assert!(analysis.errors.is_empty());
    assert!(analysis.model.effect.is_none());
}

#[test]
fn effect_key_without_an_effect_function_is_reported_at_the_key() {
    let analysis = analyze_source(
        EFFECTIVE,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn apply(heating: Heating) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "The key `effect` needs a function with the attribute `#[effect]`. \
             Add the attribute to a function of the block, or remove the key."
                .to_owned(),
            Some("effect".to_owned())
        )]
    );

    // The machine keeps its effect type, so that transitions with effects
    // still have a type to name.
    let effect = analysis.model.effect.expect("the model has the effect");

    assert_eq!(normalized(effect.ty), "Heating");
    assert!(effect.call.is_none());
}

#[test]
fn effect_function_without_the_key_is_reported_at_the_attribute() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[effect] fn apply(heating: Heating) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "The attribute `effect` needs the key `effect`. \
             Add `effect = Type` to `#[state_machine]`, or remove this attribute."
                .to_owned(),
            Some("#[effect]".to_owned())
        )]
    );
    assert!(analysis.model.effect.is_none());
}

#[test]
fn second_effect_function_is_reported_at_its_attribute() {
    let analysis = analyze_source(
        EFFECTIVE,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[effect] fn first(heating: Heating) {}
            #[effect] fn second(heating: Heating) {}
            #[effect] fn third(heating: Heating) {}
        }",
    );
    let message = "A machine has one effect function. \
                   Remove this attribute, or the attribute `#[effect]` of the other function.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("#[effect]".to_owned())),
            (message.to_owned(), Some("#[effect]".to_owned())),
        ]
    );
    assert_eq!(
        analysis.errors[0].span().start().line + 1,
        analysis.errors[1].span().start().line
    );

    let call = analysis
        .model
        .effect
        .and_then(|effect| effect.call)
        .expect("the first function gives the call");

    assert_eq!(call.function.to_string(), "first");
}

#[test]
fn effect_function_with_a_second_further_parameter_or_the_event_is_reported() {
    let analysis = analyze_source(
        EFFECTIVE,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[effect] fn apply(heating: Heating, other: Heating, event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unexpected parameter `other`. \
                 This function takes the effect as its only further parameter."
                    .to_owned(),
                Some("other: Heating".to_owned())
            ),
            (
                "This function does not receive the event. Remove the parameter.".to_owned(),
                Some("event: &Input".to_owned())
            ),
        ]
    );
}

// MARK: Entry point

const ENTRANT: &str = "initial = State::Off, entry_point = Entry";

#[test]
fn entry_point_key_and_function_give_the_entry_point_type_and_the_call() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry) -> Target<Self> {}
            fn helper() {}
        }",
    );
    let entry_point = analysis
        .model
        .entry_point
        .expect("the model has the entry point");
    let call = entry_point.call.expect("the model has the call");

    assert!(analysis.errors.is_empty());
    assert_eq!(normalized(entry_point.ty), "Entry");
    assert_eq!(call.function.to_string(), "enter");
    assert_eq!(call.arguments, [Argument::EntryPoint]);
    assert!(call.fallible.is_none());
}

#[test]
fn entry_point_function_may_omit_its_parameter() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter() -> Target<Self> {}
        }",
    );
    let call = analysis
        .model
        .entry_point
        .and_then(|entry_point| entry_point.call)
        .expect("the model has the call");

    assert!(analysis.errors.is_empty());
    assert!(call.arguments.is_empty());
}

#[test]
fn entry_point_function_cannot_fail_so_that_its_result_is_never_converted() {
    let analysis = analyze_source(
        "initial = State::Off, error = Fault, entry_point = Entry",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry) -> Result<Target<Self>, Fault> {}
        }",
    );
    let call = analysis
        .model
        .entry_point
        .and_then(|entry_point| entry_point.call)
        .expect("the model has the call");

    assert!(analysis.errors.is_empty());
    assert!(call.fallible.is_none());
}

#[test]
fn machine_without_the_key_and_the_attribute_has_no_entry_point() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn off(event: &Input) {} }");

    assert!(analysis.errors.is_empty());
    assert!(analysis.model.entry_point.is_none());
}

#[test]
fn entry_point_key_without_an_entry_point_function_is_reported_at_the_key() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            fn enter(which: Entry) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "The key `entry_point` needs a function with the attribute `#[entry_point]`. \
             Add the attribute to a function of the block, or remove the key."
                .to_owned(),
            Some("entry_point".to_owned())
        )]
    );

    // The machine keeps its entry point type, so that a parent that names an
    // entry point still has a type to name.
    let entry_point = analysis
        .model
        .entry_point
        .expect("the model has the entry point");

    assert_eq!(normalized(entry_point.ty), "Entry");
    assert!(entry_point.call.is_none());
}

#[test]
fn entry_point_function_without_the_key_is_reported_at_the_attribute() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "The attribute `entry_point` needs the key `entry_point`. \
             Add `entry_point = Type` to `#[state_machine]`, or remove this attribute."
                .to_owned(),
            Some("#[entry_point]".to_owned())
        )]
    );
    assert!(analysis.model.entry_point.is_none());
}

// uml[verify sm.sub.entry-point-kind]
#[test]
fn second_entry_point_function_is_reported_at_its_attribute() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn first(which: Entry) -> Target<Self> {}
            #[entry_point] fn second(which: Entry) -> Target<Self> {}
            #[entry_point] fn third(which: Entry) -> Target<Self> {}
        }",
    );
    let message = "A machine has one entry point function. \
                   Remove this attribute, or the attribute `#[entry_point]` of the other function.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("#[entry_point]".to_owned())),
            (message.to_owned(), Some("#[entry_point]".to_owned())),
        ]
    );
    assert_eq!(
        analysis.errors[0].span().start().line + 1,
        analysis.errors[1].span().start().line
    );

    let call = analysis
        .model
        .entry_point
        .and_then(|entry_point| entry_point.call)
        .expect("the first function gives the call");

    assert_eq!(call.function.to_string(), "first");
}

#[test]
fn entry_point_function_with_a_receiver_is_reported_at_the_receiver() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(&self, which: Entry) -> Target<Self> {}
        }",
    );
    let message = "An entry point function has no receiver. Remove the receiver.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(message.to_owned(), Some("&self".to_owned()))]
    );
    assert!(
        analysis
            .model
            .entry_point
            .is_some_and(|entry_point| entry_point.call.is_none())
    );
}

#[test]
fn entry_point_function_with_a_mutable_or_owned_receiver_is_reported_once_each() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(&mut self, which: Entry) -> Target<Self> {}
        }",
    );
    let owned = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(self, which: Entry) -> Target<Self> {}
        }",
    );
    let message = "An entry point function has no receiver. Remove the receiver.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(message.to_owned(), Some("&mut self".to_owned()))]
    );
    assert_eq!(
        owned.errors.iter().map(located).collect::<Vec<_>>(),
        [(message.to_owned(), Some("self".to_owned()))]
    );
}

#[test]
fn entry_point_function_with_a_context_parameter_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        "initial = State::Off, entry_point = Entry, context = Log",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry, context: &mut Log) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "An entry point function has no context. Remove the parameter.".to_owned(),
            Some("context: &mut Log".to_owned())
        )]
    );
}

#[test]
fn entry_point_function_with_a_second_further_parameter_is_reported() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry, other: Entry) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unexpected parameter `other`. \
             This function takes the entry point as its only further parameter."
                .to_owned(),
            Some("other: Entry".to_owned())
        )]
    );
}

#[test]
fn entry_point_function_with_an_event_parameter_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        ENTRANT,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[entry_point] fn enter(which: Entry, event: &Input) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This function does not receive the event. Remove the parameter.".to_owned(),
            Some("event: &Input".to_owned())
        )]
    );
}

#[test]
fn model_is_public_and_derives_nothing_without_the_keys() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn first(event: &Input) {} }");

    assert_eq!(normalized(&analysis.model.visibility), "pub");
    assert!(analysis.model.derives.is_empty());
}

#[test]
fn model_takes_the_visibility_and_the_derives_from_the_keys() {
    let analysis = analyze_source(
        "initial = State::Off, visibility = pub(crate), derive(Clone, Debug)",
        "impl Lamp { #[state] fn first(event: &Input) {} }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(normalized(&analysis.model.visibility), "pub (crate)");
    assert_eq!(
        analysis
            .model
            .derives
            .iter()
            .map(normalized)
            .collect::<Vec<_>>(),
        ["Clone", "Debug"]
    );
}

#[test]
fn model_has_the_exit_point_type_of_the_key_and_none_without_it() {
    let with = analyze_source(
        "initial = State::Off, exit_point = Exit",
        "impl Lamp { #[state] fn first(event: &Input) {} }",
    );
    let without = analyze_source(INITIAL, "impl Lamp { #[state] fn first(event: &Input) {} }");

    assert!(with.errors.is_empty());
    assert_eq!(
        with.model.exit_point.map(|ty| normalized(&ty)).as_deref(),
        Some("Exit")
    );
    assert!(without.model.exit_point.is_none());
}

#[test]
fn model_has_no_context_type_without_the_key() {
    let analysis = analyze_source(INITIAL, "impl Lamp { #[state] fn first(event: &Input) {} }");

    assert!(analysis.model.context.is_none());
}

#[test]
fn context_parameter_that_is_not_a_mutable_reference_is_reported_at_its_type() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(event: &Input, context: &Log) {}
            #[state] fn second(context: Log) {}
        }",
    );
    let message = "Expected a mutable reference, as in `context: &mut Type`.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("&Log".to_owned())),
            (message.to_owned(), Some("Log".to_owned())),
        ]
    );
    assert!(
        analysis
            .model
            .states
            .iter()
            .all(|state| state.handler.is_none())
    );
}

#[test]
fn parameter_that_is_not_a_plain_name_is_reported_at_the_pattern() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn first(event: &Input, (left, right): (u8, u8)) {}
            #[state] fn second(ref event: &Input) {}
        }",
    );
    let message = "Expected a plain name for this parameter, as in `event: &Type`.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("(left, right)".to_owned())),
            (message.to_owned(), Some("ref event".to_owned())),
        ]
    );
}

// MARK: Several errors

#[test]
fn unknown_key_and_missing_function_are_both_reported_and_the_state_stays() {
    let analysis = analyze_source(
        "initial = State::Off, speed = 3",
        "impl Lamp {
            #[state(entry = warm_up)]
            fn off(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `speed`. The accepted keys are `initial`, `event`, `context`, \
                 `effect`, `error`, `recovery`, `entry_point`, `exit_point`, `visibility`, \
                 `derive`."
                    .to_owned(),
                Some("speed".to_owned())
            ),
            (
                "No function named `warm_up` in this `impl` block. \
                 Name a function of the block, or remove the key."
                    .to_owned(),
                Some("warm_up".to_owned())
            ),
        ]
    );
    assert_eq!(variants(&analysis), ["Off"]);
    assert_eq!(
        analysis.model.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

#[test]
fn errors_in_independent_places_are_all_reported_and_every_valid_state_stays() {
    let analysis = analyze_source(
        "recovery = recover, speed = 3",
        "impl Lamp {
            #[state(exit = leave)]
            fn off(self, event: &Input) {}
            #[state]
            fn on(event: &Input, count: &u8) {}
            #[state]
            fn off_(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis
            .errors
            .iter()
            .map(|error| error.span().source_text())
            .collect::<Vec<_>>(),
        [
            Some("speed".to_owned()),
            Some("self".to_owned()),
            Some("leave".to_owned()),
            Some("off_".to_owned()),
            Some("recover".to_owned()),
            Some("recovery".to_owned()),
            None,
        ]
    );
    assert_eq!(variants(&analysis), ["Off", "On"]);
}

#[test]
fn key_with_a_value_that_is_not_valid_is_not_reported_again_as_missing() {
    let initial = analyze_source(
        "initial = +",
        "impl Lamp { #[state] fn off(event: &Input) {} }",
    );
    let event = analyze_source(
        "initial = State::Off, event = 3",
        "impl Lamp { #[state] fn off() {} }",
    );
    let error = analyze_source(
        "initial = State::Off, error = 3, recovery = recover",
        "impl Lamp { #[state] fn off(event: &Input) {} fn recover() -> Target<Self> {} }",
    );

    for (analysis, text) in [(&initial, "+"), (&event, "3"), (&error, "3")] {
        assert_eq!(
            analysis
                .errors
                .iter()
                .map(|error| error.span().source_text())
                .collect::<Vec<_>>(),
            [Some(text.to_owned())]
        );
    }

    assert!(error.model.recovery.is_none());
}

// MARK: Composite states

/// A machine with two levels of composite states, a state in the top region and
/// a state in each composite state.
const HIERARCHY: &str = "impl Lamp {
    #[state]
    fn idle(event: &Input) {}

    #[composite_state(initial = Target::from(CompositeState::Inner).with(Effect::Start))]
    fn outer(event: &Input) {}

    #[composite_state(parent = outer, initial = State::Deep)]
    fn inner(event: &Input) {}

    #[state(parent = inner)]
    fn deep(event: &Input) {}

    #[state(parent = outer)]
    fn shallow(event: &Input) {}
}";

#[test]
fn model_lists_the_parent_of_each_node_and_the_initial_target_of_each_composite_state() {
    let analysis = analyze_source(INITIAL, HIERARCHY);
    let name = |parent: &Option<Ident>| parent.as_ref().map(ToString::to_string);

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis
            .model
            .states
            .iter()
            .map(|state| (state.variant.to_string(), name(&state.parent)))
            .collect::<Vec<_>>(),
        [
            ("Idle".to_owned(), None),
            ("Deep".to_owned(), Some("Inner".to_owned())),
            ("Shallow".to_owned(), Some("Outer".to_owned())),
        ]
    );
    assert_eq!(
        analysis
            .model
            .composites
            .iter()
            .map(|composite| (
                composite.variant.to_string(),
                name(&composite.parent),
                composite.initial.clone().map(normalized),
            ))
            .collect::<Vec<_>>(),
        [
            (
                "Outer".to_owned(),
                None,
                Some(
                    "Target :: from (CompositeState :: Inner) . with (Effect :: Start)".to_owned()
                )
            ),
            (
                "Inner".to_owned(),
                Some("Outer".to_owned()),
                Some("State :: Deep".to_owned())
            ),
        ]
    );
}

#[test]
fn parent_may_come_after_the_node_that_names_it() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(parent = outer)]
            fn deep(event: &Input) {}

            #[composite_state(initial = State::Deep)]
            fn outer() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis.model.states[0]
            .parent
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("Outer")
    );
}

/// Returns the function and the arguments of the call that `select` picks for
/// the composite state `variant`.
fn composite_call(
    analysis: &Analysis,
    variant: &str,
    select: fn(&Composite) -> &Option<Call>,
) -> Option<(String, Vec<Argument>)> {
    let composite = analysis
        .model
        .composites
        .iter()
        .find(|composite| composite.variant == variant)
        .expect("the model has the composite state");

    select(composite)
        .as_ref()
        .map(|call| (call.function.to_string(), call.arguments.clone()))
}

#[test]
fn composite_state_has_a_handler_and_the_calls_of_its_keys() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(
                initial = State::Off,
                entry = warm_up,
                exit = cool_down,
                completion = settle,
            )]
            fn on(&self, event: &Input, context: &mut Log) {}

            #[composite_state(initial = State::Off)]
            fn dim() {}

            #[state]
            fn off() {}

            fn warm_up(&mut self) {}
            fn cool_down(context: &mut Log) {}
            fn settle(&self, context: &mut Log) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        composite_call(&analysis, "On", |composite| &composite.handler),
        Some((
            "on".to_owned(),
            vec![Argument::Receiver, Argument::Event, Argument::Context]
        ))
    );
    assert_eq!(
        composite_call(&analysis, "On", |composite| &composite.entry),
        Some(("warm_up".to_owned(), vec![Argument::Receiver]))
    );
    assert_eq!(
        composite_call(&analysis, "On", |composite| &composite.exit),
        Some(("cool_down".to_owned(), vec![Argument::Context]))
    );
    assert_eq!(
        composite_call(&analysis, "On", |composite| &composite.completion),
        Some((
            "settle".to_owned(),
            vec![Argument::Receiver, Argument::Context]
        ))
    );
    assert_eq!(
        composite_call(&analysis, "Dim", |composite| &composite.entry),
        None
    );
}

#[test]
fn data_parameter_of_a_composite_state_function_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(
                initial = State::Off,
                entry = warm_up,
                exit = cool_down,
                completion = settle,
            )]
            fn on(&self, count: &mut u32, event: &Input) {}

            #[state]
            fn off(brightness: &u8) {}

            fn warm_up(level: &u8, context: &mut Log) {}
            fn cool_down(&mut self) {}
            fn settle(done: bool) {}
        }",
    );
    let message = "Only simple states carry data. Remove this parameter.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        ["count: &mut u32", "level: &u8", "done: bool"]
            .map(|parameter| (message.to_owned(), Some(parameter.to_owned())))
    );
    assert!(composite_call(&analysis, "On", |composite| &composite.handler).is_none());
    assert!(composite_call(&analysis, "On", |composite| &composite.entry).is_none());
    assert_eq!(
        composite_call(&analysis, "On", |composite| &composite.exit),
        Some(("cool_down".to_owned(), vec![Argument::Receiver]))
    );
    assert!(composite_call(&analysis, "On", |composite| &composite.completion).is_none());
    assert_eq!(
        fields_of(&analysis, "Off"),
        [("brightness".to_owned(), "u8".to_owned())]
    );
}

#[test]
fn handler_of_a_composite_state_gives_the_event_type_in_source_order() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off)]
            fn on(event: &First) {}

            #[state]
            fn off(event: &Second) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("First")
    );
}

// sotu[verify vp.initial-required]
#[test]
fn machine_and_composite_state_without_initial_are_reported_at_the_attribute_of_each() {
    let analysis = analyze_source(
        "",
        "impl Lamp {
            #[composite_state(entry = warm_up)]
            fn on() {}

            #[composite_state(initial = State::Off)]
            fn dim() {}

            #[state]
            fn off(event: &Input) {}

            fn warm_up() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "A composite state needs `initial`. \
                 Add the key, as in `#[composite_state(initial = State::Name)]`."
                    .to_owned(),
                Some("#[composite_state(entry = warm_up)]".to_owned())
            ),
            (
                "Missing `initial`. \
                 Add the key, as in `#[state_machine(initial = State::Name)]`."
                    .to_owned(),
                None
            ),
        ]
    );
    assert_eq!(
        analysis
            .model
            .composites
            .iter()
            .map(|composite| (composite.variant.to_string(), composite.initial.is_some()))
            .collect::<Vec<_>>(),
        [("On".to_owned(), false), ("Dim".to_owned(), true)]
    );
}

#[test]
fn composite_state_attribute_without_a_key_list_is_reported_at_the_attribute() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state]
            fn on() {}

            #[state(parent = on)]
            fn off(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A composite state needs `initial`. \
             Add the key, as in `#[composite_state(initial = State::Name)]`."
                .to_owned(),
            Some("#[composite_state]".to_owned())
        )]
    );
    assert!(analysis.model.composites[0].initial.is_none());
}

#[test]
fn composite_initial_that_is_not_valid_is_not_reported_again_as_missing() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = +)]
            fn on() {}

            #[state]
            fn off(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis
            .errors
            .iter()
            .map(|error| error.span().source_text())
            .collect::<Vec<_>>(),
        [Some("+".to_owned())]
    );
    assert!(analysis.model.composites[0].initial.is_none());
}

#[test]
fn parent_that_is_no_composite_state_is_reported_at_the_value_and_the_node_stays_in_the_top_region()
{
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(parent = off)]
            fn on(event: &Input) {}

            #[state(parent = helper)]
            fn dim(event: &Input) {}

            #[composite_state(parent = missing, initial = State::On)]
            fn outer() {}

            #[state]
            fn off(event: &Input) {}

            fn helper() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "`off` is not a composite state. \
                 Name a function with the attribute `#[composite_state]`, \
                 or remove the key `parent`."
                    .to_owned(),
                Some("off".to_owned())
            ),
            (
                "No composite state named `helper`. \
                 Name a function with the attribute `#[composite_state]`, \
                 or remove the key `parent`."
                    .to_owned(),
                Some("helper".to_owned())
            ),
            (
                "No composite state named `missing`. \
                 Name a function with the attribute `#[composite_state]`, \
                 or remove the key `parent`."
                    .to_owned(),
                Some("missing".to_owned())
            ),
        ]
    );
    assert!(
        analysis
            .model
            .states
            .iter()
            .all(|state| state.parent.is_none())
    );
    assert!(analysis.model.composites[0].parent.is_none());
}

#[test]
fn each_cycle_of_the_parent_relation_is_reported_once_at_a_value_of_the_cycle() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(parent = second, initial = State::On)]
            fn first() {}

            #[composite_state(parent = first, initial = State::On)]
            fn second() {}

            #[composite_state(parent = third, initial = State::On)]
            fn third() {}

            #[composite_state(parent = fifth, initial = State::On)]
            fn fourth() {}

            #[composite_state(parent = sixth, initial = State::On)]
            fn fifth() {}

            #[composite_state(parent = fourth, initial = State::On)]
            fn sixth() {}

            #[composite_state(parent = fourth, initial = State::On)]
            fn seventh() {}

            #[state(parent = first)]
            fn on(event: &Input) {}
        }",
    );
    let message = "Composite states contain each other. \
                   Name another composite state here, or remove the key `parent`.";

    // The error of a cycle stands at the value of the first state of the cycle
    // in source order. The other value of a cycle of two would be `first`, and
    // `seventh` only leads into a cycle.
    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        ["second", "third", "fifth"].map(|value| (message.to_owned(), Some(value.to_owned())))
    );
    assert_eq!(
        analysis
            .model
            .composites
            .iter()
            .map(|composite| (
                composite.variant.to_string(),
                composite.parent.as_ref().map(ToString::to_string)
            ))
            .collect::<Vec<_>>(),
        [
            ("First", None),
            ("Second", Some("First")),
            ("Third", None),
            ("Fourth", None),
            ("Fifth", Some("Sixth")),
            ("Sixth", Some("Fourth")),
            ("Seventh", Some("Fourth")),
        ]
        .map(|(variant, parent)| (variant.to_owned(), parent.map(ToOwned::to_owned)))
    );
}

#[test]
fn parent_chain_without_a_cycle_is_not_reported() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(parent = second, initial = State::On)]
            fn first() {}

            #[composite_state(parent = third, initial = State::On)]
            fn second() {}

            #[composite_state(initial = State::On)]
            fn third() {}

            #[state(parent = first)]
            fn on(event: &Input) {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis
            .model
            .composites
            .iter()
            .map(|composite| composite.parent.as_ref().map(ToString::to_string))
            .collect::<Vec<_>>(),
        [Some("Second".to_owned()), Some("Third".to_owned()), None]
    );
}

// sotu[verify state.distinct-names]
#[test]
fn second_composite_function_that_gives_a_name_again_is_reported_at_its_name_and_left_out() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off)]
            fn warm_up() {}

            #[composite_state(initial = State::Off)]
            fn warm__up() {}

            #[state]
            fn off(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate state `WarmUp`. \
             Give each function a name that gives a different state name."
                .to_owned(),
            Some("warm__up".to_owned())
        )]
    );
    assert_eq!(analysis.model.composites.len(), 1);
}

// sotu[verify state.distinct-names]
#[test]
fn state_that_gives_the_name_of_a_composite_state_in_the_top_region_is_reported_and_stays() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off)]
            fn warm_up() {}

            #[state]
            fn off(event: &Input) {}

            #[state]
            fn warm__up(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate state `WarmUp`. \
             Give each function a name that gives a different state name."
                .to_owned(),
            Some("warm__up".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Off", "WarmUp"]);
    assert_eq!(analysis.model.composites.len(), 1);
}

// sotu[verify state.distinct-names]
#[test]
fn composite_state_that_gives_the_name_of_a_state_in_one_region_is_reported_and_stays() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off)]
            fn outer() {}

            #[state(parent = outer)]
            fn off(event: &Input) {}

            #[composite_state(parent = outer, initial = State::Off)]
            fn _off() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate state `Off`. \
             Give each function a name that gives a different state name."
                .to_owned(),
            Some("_off".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Off"]);
    assert_eq!(analysis.model.composites.len(), 2);
}

// sotu[verify state.distinct-names]
#[test]
fn state_and_composite_state_of_one_name_in_different_regions_are_accepted() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off)]
            fn outer() {}

            #[state]
            fn off(event: &Input) {}

            #[composite_state(parent = outer, initial = State::Off)]
            fn _off() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(variants(&analysis), ["Off"]);
    assert_eq!(analysis.model.composites.len(), 2);
}

#[test]
fn key_of_a_composite_state_that_names_no_function_is_reported_and_the_state_stays() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[composite_state(initial = State::Off, entry = missing)]
            fn on() {}

            #[state]
            fn off(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "No function named `missing` in this `impl` block. \
             Name a function of the block, or remove the key."
                .to_owned(),
            Some("missing".to_owned())
        )]
    );
    assert_eq!(analysis.model.composites.len(), 1);
    assert!(analysis.model.composites[0].entry.is_none());
}

// MARK: Final states

#[test]
fn final_state_is_a_state_of_the_final_kind_with_a_parent_and_no_function_calls() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn idle(event: &Input) {}

            #[composite_state(initial = State::Idle)]
            fn outer() {}

            #[final_state(parent = outer)]
            fn done() {}

            #[final_state]
            fn stop() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        analysis
            .model
            .states
            .iter()
            .map(|state| (
                state.variant.to_string(),
                state.function.to_string(),
                state.kind,
                state.parent.as_ref().map(ToString::to_string),
            ))
            .collect::<Vec<_>>(),
        [
            ("Idle", "idle", StateKind::Simple, None),
            ("Done", "done", StateKind::Final, Some("Outer")),
            ("Stop", "stop", StateKind::Final, None),
        ]
        .map(|(variant, function, kind, parent)| (
            variant.to_owned(),
            function.to_owned(),
            kind,
            parent.map(ToOwned::to_owned)
        ))
    );
    assert_eq!(analysis.model.composites.len(), 1);

    for state in &analysis.model.states[1..] {
        assert!(state.handler.is_none());
        assert!(state.entry.is_none());
        assert!(state.exit.is_none());
        assert!(state.completion.is_none());
        assert!(state.fields.is_empty());
    }
}

#[test]
fn function_of_a_final_state_adds_no_field_and_no_call_whatever_its_signature() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn idle(event: &Input) {}

            #[final_state]
            fn done(&mut self, count: &mut u32, event: &Other) -> u8 { 1 }
        }",
    );
    let done = &analysis.model.states[1];

    assert_eq!(done.variant, "Done");
    assert_eq!(done.kind, StateKind::Final);
    assert!(done.fields.is_empty());
    assert!(done.handler.is_none());
    assert_eq!(
        analysis.model.event.map(normalized).as_deref(),
        Some("Input")
    );
}

// uml[verify sm.meta.final-state-no-regions]
#[test]
fn parent_that_names_a_final_state_is_reported_at_the_value_and_gives_no_region() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(parent = done)]
            fn idle(event: &Input) {}

            #[final_state(parent = done)]
            fn stop() {}

            #[final_state]
            fn done() {}
        }",
    );
    let message = "`done` is not a composite state. \
                   Name a function with the attribute `#[composite_state]`, \
                   or remove the key `parent`.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("done".to_owned())),
            (message.to_owned(), Some("done".to_owned())),
        ]
    );
    assert!(analysis.model.composites.is_empty());
    assert!(
        analysis
            .model
            .states
            .iter()
            .all(|state| state.parent.is_none())
    );
}

#[test]
fn parameters_return_type_and_body_of_a_final_state_function_are_each_reported_at_their_place() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn idle(event: &Input) {}

            #[final_state]
            fn first(&self, context: &mut Log) {}

            #[final_state]
            fn second() -> Outcome<Self> {}

            #[final_state]
            fn third() { log(); }

            #[final_state]
            fn fourth(count: u32) -> u8 { 1 }

            #[final_state]
            fn fifth() {}
        }",
    );
    let message = "A final state has no outgoing transitions and no behavior.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            ("Remove this parameter.", "&self"),
            ("Remove this parameter.", "context: &mut Log"),
            ("Remove the return type.", "Outcome<Self>"),
            ("Remove the statements of the body.", "{ log(); }"),
            ("Remove this parameter.", "count: u32"),
            ("Remove the return type.", "u8"),
            ("Remove the statements of the body.", "{ 1 }"),
        ]
        .map(|(action, place)| (format!("{message} {action}"), Some(place.to_owned())))
    );
    assert_eq!(
        variants(&analysis),
        ["Idle", "First", "Second", "Third", "Fourth", "Fifth"]
    );
}

// uml[verify sm.meta.final-state-no-exit-behavior]
// uml[verify sm.meta.final-state-no-submachine]
// uml[verify sm.meta.final-state-no-entry-behavior]
#[test]
fn key_that_a_final_state_refuses_is_reported_at_the_key_and_the_state_keeps_its_parent() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn idle(event: &Input) {}

            #[composite_state(initial = State::Idle)]
            fn outer() {}

            #[final_state(entry = warm_up, parent = outer)]
            fn first() {}

            #[final_state(exit = cool_down)]
            fn second() {}

            #[final_state(completion = settle)]
            fn third() {}

            #[final_state(initial = State::Idle)]
            fn fourth() {}

            #[final_state(history = deep)]
            fn fifth() {}

            #[final_state(machine = Inner)]
            fn sixth() {}

            fn warm_up() {}
            fn cool_down() {}
            fn settle() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            "entry",
            "exit",
            "completion",
            "initial",
            "history",
            "machine"
        ]
        .map(|key| (
            format!("A final state has no `{key}`. Remove the key `{key}`."),
            Some(key.to_owned())
        ))
    );
    assert_eq!(
        analysis
            .model
            .states
            .iter()
            .filter(|state| state.kind == StateKind::Final)
            .map(|state| (
                state.variant.to_string(),
                state.parent.as_ref().map(ToString::to_string)
            ))
            .collect::<Vec<_>>(),
        [
            ("First", Some("Outer")),
            ("Second", None),
            ("Third", None),
            ("Fourth", None),
            ("Fifth", None),
            ("Sixth", None),
        ]
        .map(|(variant, parent)| (variant.to_owned(), parent.map(ToOwned::to_owned)))
    );
}

#[test]
fn key_that_no_attribute_accepts_is_reported_as_unknown_also_on_a_final_state() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn idle(event: &Input) {}

            #[final_state(speed = 3, entry = warm_up)]
            fn done() {}

            fn warm_up() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `speed`. The accepted keys are `parent`.".to_owned(),
                Some("speed".to_owned())
            ),
            (
                "A final state has no `entry`. Remove the key `entry`.".to_owned(),
                Some("entry".to_owned())
            ),
        ]
    );
}

#[test]
fn final_state_that_gives_a_state_name_again_is_reported_at_its_name_and_left_out() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state]
            fn done(event: &Input) {}

            #[final_state]
            fn done_() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate state `Done`. \
             Give each function a name that gives a different state name."
                .to_owned(),
            Some("done_".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Done"]);
    assert_eq!(analysis.model.states[0].kind, StateKind::Simple);
}

// MARK: Mode

const AWAITING: &str = "initial = State::Off, error = Fault, effect = Heating, recovery = recover";

/// The functions that a machine uses, each with the marker `@role@` at the place
/// of the keyword `async`. `lamp_with_async` fills in the markers.
const LAMP: &str = "impl Lamp {
    #[composite_state(
        initial = State::On,
        entry = enter,
        exit = leave,
        completion = settle,
    )]
    @composite_state@fn ready(&mut self, event: &Input) -> Outcome<Self> {}

    #[state(parent = ready)]
    @state@fn on(&mut self, event: &Input) -> Outcome<Self> {}

    #[state(entry = warm_up, exit = cool_down, completion = finish)]
    fn off(event: &Input) -> Outcome<Self> {}

    @composite_entry@fn enter(&mut self) {}
    @composite_exit@fn leave(&mut self) {}
    @composite_completion@fn settle(&mut self) -> Outcome<Self> {}
    @state_entry@fn warm_up(&mut self) {}
    @state_exit@fn cool_down(&mut self) {}
    @state_completion@fn finish(&mut self) -> Outcome<Self> {}

    #[choice(parent = ready)]
    @choice@fn pick(&self) -> Target<Self> {}

    #[effect]
    @effect@fn apply(&mut self, heating: Heating) {}

    @recovery@fn recover(&mut self, error: &Fault) -> Target<Self> {}
}";

const ROLES: [&str; 11] = [
    "composite_state",
    "state",
    "composite_entry",
    "composite_exit",
    "composite_completion",
    "state_entry",
    "state_exit",
    "state_completion",
    "choice",
    "effect",
    "recovery",
];

/// Returns `LAMP` in which only the function of `role` is an `async fn`.
fn lamp_with_async(role: &str) -> String {
    ROLES.iter().fold(LAMP.to_owned(), |source, name| {
        source.replace(
            &format!("@{name}@"),
            if *name == role { "async " } else { "" },
        )
    })
}

#[test]
fn machine_whose_functions_are_all_plain_is_blocking() {
    let analysis = analyze_source(AWAITING, &lamp_with_async("none"));

    assert!(analysis.errors.is_empty());
    assert_eq!(analysis.model.mode, Mode::Blocking);
}

#[test]
fn each_kind_of_function_that_the_machine_uses_makes_it_awaitable_if_it_is_async() {
    for role in ROLES {
        let analysis = analyze_source(AWAITING, &lamp_with_async(role));

        assert!(analysis.errors.is_empty(), "{role}");
        assert_eq!(analysis.model.mode, Mode::Awaitable, "{role}");
    }
}

#[test]
fn async_function_that_no_key_names_and_that_has_no_attribute_leaves_the_machine_blocking() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            async fn helper() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(analysis.model.mode, Mode::Blocking);
}

#[test]
fn async_function_of_a_final_state_leaves_the_machine_blocking_because_nothing_calls_it() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[final_state] async fn done() {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(analysis.model.mode, Mode::Blocking);
}

#[test]
fn async_function_that_breaks_a_rule_still_decides_the_mode() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp { #[state] async fn off(event: Input) {} }",
    );

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(analysis.model.mode, Mode::Awaitable);
}

#[test]
fn call_of_an_async_function_awaits_it_and_the_call_of_a_plain_function_does_not() {
    let analysis = analyze_source(
        AWAITING,
        "impl Lamp {
            #[state(entry = warm_up, exit = cool_down)]
            async fn off(event: &Input) -> Outcome<Self> {}

            #[state]
            fn on(event: &Input) -> Outcome<Self> {}

            async fn warm_up(&mut self) {}
            fn cool_down(&mut self) {}

            #[effect]
            async fn apply(&mut self, heating: Heating) {}

            fn recover(&mut self, error: &Fault) -> Target<Self> {}
        }",
    );
    let asynchronous = |select: fn(&State) -> &Option<Call>, variant: &str| {
        let state = analysis
            .model
            .states
            .iter()
            .find(|state| state.variant == variant)
            .expect("the model has the state");

        select(state)
            .as_ref()
            .map(|call| call.asynchronous)
            .expect("the model has the call")
    };
    let effect = analysis
        .model
        .effect
        .as_ref()
        .and_then(|effect| effect.call.as_ref());

    assert!(analysis.errors.is_empty());
    assert!(asynchronous(|state| &state.handler, "Off"));
    assert!(!asynchronous(|state| &state.handler, "On"));
    assert!(asynchronous(|state| &state.entry, "Off"));
    assert!(!asynchronous(|state| &state.exit, "Off"));
    assert_eq!(effect.map(|call| call.asynchronous), Some(true));
    assert_eq!(
        analysis.model.recovery.map(|call| call.asynchronous),
        Some(false)
    );
}

// MARK: Choices

/// The variant, the parent and the call of a choice, as text. The call has the
/// function name and the arguments.
type ChoiceText = (String, Option<String>, Option<(String, Vec<Argument>)>);

/// Returns the variant, the parent and the call of each choice of the model.
fn choices(analysis: &Analysis) -> Vec<ChoiceText> {
    analysis
        .model
        .choices
        .iter()
        .map(|choice| {
            (
                choice.variant.to_string(),
                choice.parent.as_ref().map(ToString::to_string),
                choice
                    .call
                    .as_ref()
                    .map(|call| (call.function.to_string(), call.arguments.clone())),
            )
        })
        .collect()
}

#[test]
fn choice_functions_give_choices_with_their_parents_and_calls_in_source_order() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[choice(parent = outer)]
            fn pick_level(&self, context: &mut Log) -> Target<Self> {}

            #[composite_state(initial = State::Off)]
            fn outer() {}

            #[state(parent = outer)]
            fn off(event: &Input) {}

            #[choice]
            fn route(&mut self, context: &mut Log) -> Target<Self> {}

            #[choice]
            fn plain() -> Target<Self> {}
        }",
    );

    assert!(analysis.errors.is_empty());
    assert_eq!(
        choices(&analysis),
        [
            (
                "PickLevel".to_owned(),
                Some("Outer".to_owned()),
                Some((
                    "pick_level".to_owned(),
                    vec![Argument::Receiver, Argument::Context]
                ))
            ),
            (
                "Route".to_owned(),
                None,
                Some((
                    "route".to_owned(),
                    vec![Argument::Receiver, Argument::Context]
                ))
            ),
            ("Plain".to_owned(), None, Some(("plain".to_owned(), vec![]))),
        ]
    );
    assert_eq!(variants(&analysis), ["Off"]);
}

#[test]
fn choice_may_share_its_name_with_a_state_but_not_with_another_choice() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn rinse(event: &Input) {}
            #[choice] fn rinse_() -> Target<Self> {}
            #[choice] fn dim() -> Target<Self> {}
            #[choice] fn _dim() -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate choice `Dim`. \
             Give each function a name that gives a different choice name."
                .to_owned(),
            Some("_dim".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Rinse"]);
    assert_eq!(
        choices(&analysis)
            .iter()
            .map(|(variant, ..)| variant.as_str())
            .collect::<Vec<_>>(),
        ["Rinse", "Dim"]
    );
}

#[test]
fn choice_whose_function_name_gives_no_variant_is_reported_as_a_choice_name() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn on(event: &Input) {}
            #[choice] fn __() -> Target<Self> {}
            #[choice] fn _1st() -> Target<Self> {}
            #[choice] fn route() -> Target<Self> {}
        }",
    );
    let message = "This function name does not give a valid choice name. \
                   Start the name with a letter, after any underscores.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("__".to_owned())),
            (message.to_owned(), Some("_1st".to_owned())),
        ]
    );
    assert_eq!(variants(&analysis), ["On"]);
    assert_eq!(
        choices(&analysis)
            .iter()
            .map(|(variant, ..)| variant.as_str())
            .collect::<Vec<_>>(),
        ["Route"]
    );
}

#[test]
fn event_parameter_of_a_choice_function_is_reported_at_the_parameter_and_the_choice_stays() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice(parent = outer)] fn route(&self, event: &Input) -> Target<Self> {}
            #[composite_state(initial = State::Off)] fn outer() {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This function does not receive the event. Remove the parameter.".to_owned(),
            Some("event: &Input".to_owned())
        )]
    );
    assert_eq!(
        choices(&analysis),
        [("Route".to_owned(), Some("Outer".to_owned()), None)]
    );
}

#[test]
fn event_parameter_that_the_key_names_is_reported_on_a_choice_function_too() {
    let analysis = analyze_source(
        "initial = State::Off, event = signal: Input",
        "impl Lamp {
            #[state] fn off(signal: &Input) {}
            #[choice] fn route(signal: &Input, context: &mut Log) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This function does not receive the event. Remove the parameter.".to_owned(),
            Some("signal: &Input".to_owned())
        )]
    );
    assert_eq!(choices(&analysis), [("Route".to_owned(), None, None)]);
}

#[test]
fn data_parameter_of_a_choice_function_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice] fn route(&self, count: &u32) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Only simple states carry data. Remove this parameter.".to_owned(),
            Some("count: &u32".to_owned())
        )]
    );
    assert_eq!(choices(&analysis), [("Route".to_owned(), None, None)]);
}

#[test]
fn context_of_a_choice_function_must_be_a_mutable_reference() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice] fn route(context: &Log) -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Expected a mutable reference, as in `context: &mut Type`.".to_owned(),
            Some("&Log".to_owned())
        )]
    );
}

#[test]
fn parent_of_a_choice_that_is_no_composite_state_is_reported_at_the_value_and_the_choice_stays() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[final_state] fn done() {}
            #[choice(parent = off)] fn by_state() -> Target<Self> {}
            #[choice(parent = done)] fn by_final() -> Target<Self> {}
            #[choice(parent = by_state)] fn by_choice() -> Target<Self> {}
        }",
    );
    let message = |name: &str| {
        format!(
            "`{name}` is not a composite state. \
             Name a function with the attribute `#[composite_state]`, \
             or remove the key `parent`."
        )
    };

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        ["off", "done", "by_state"].map(|name| (message(name), Some(name.to_owned())))
    );
    assert_eq!(
        choices(&analysis)
            .iter()
            .map(|(variant, parent, _)| (variant.as_str(), parent.as_deref()))
            .collect::<Vec<_>>(),
        [("ByState", None), ("ByFinal", None), ("ByChoice", None)]
    );
}

#[test]
fn parent_of_a_choice_that_names_no_function_is_reported_at_the_value() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice(parent = missing)] fn route() -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "No composite state named `missing`. \
             Name a function with the attribute `#[composite_state]`, \
             or remove the key `parent`."
                .to_owned(),
            Some("missing".to_owned())
        )]
    );
    assert_eq!(choices(&analysis).len(), 1);
}

#[test]
fn state_that_names_a_choice_as_its_parent_is_reported_at_the_value() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(parent = route)] fn off(event: &Input) {}
            #[choice] fn route() -> Target<Self> {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "`route` is not a composite state. \
             Name a function with the attribute `#[composite_state]`, \
             or remove the key `parent`."
                .to_owned(),
            Some("route".to_owned())
        )]
    );
}

#[test]
fn choice_function_that_returns_a_result_is_fallible_at_the_return_type() {
    let analysis = analyze_source(
        "initial = State::Off, error = Fault",
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice] fn route() -> Result<Target<Self>, Local> {}
            #[choice] fn direct() -> Target<Self> {}
        }",
    );
    let places: Vec<_> = analysis
        .model
        .choices
        .iter()
        .map(|choice| {
            choice
                .call
                .as_ref()
                .and_then(|call| call.fallible)
                .map(|span| span.source_text().expect("the span has a source text"))
        })
        .collect();

    assert!(analysis.errors.is_empty());
    assert_eq!(
        places,
        [Some("Result<Target<Self>, Local>".to_owned()), None]
    );
}

#[test]
fn call_of_an_async_choice_function_awaits_it_and_the_call_of_a_plain_one_does_not() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[choice] async fn slow() -> Target<Self> {}
            #[choice] fn quick() -> Target<Self> {}
        }",
    );
    let asynchronous: Vec<_> = analysis
        .model
        .choices
        .iter()
        .map(|choice| choice.call.as_ref().map(|call| call.asynchronous))
        .collect();

    assert!(analysis.errors.is_empty());
    assert_eq!(asynchronous, [Some(true), Some(false)]);
    assert_eq!(analysis.model.mode, Mode::Awaitable);
}

// MARK: History

/// The kind and the default history target of a composite state.
type Recorded = (HistoryKind, Option<String>);

/// Returns the variant, the kind and the default history target of each
/// composite state, with `None` for a state without history.
fn histories(analysis: &Analysis) -> Vec<(String, Option<Recorded>)> {
    analysis
        .model
        .composites
        .iter()
        .map(|composite| {
            (
                composite.variant.to_string(),
                composite
                    .history
                    .as_ref()
                    .map(|history| (history.kind, history.default.clone().map(normalized))),
            )
        })
        .collect()
}

#[test]
fn model_keeps_the_history_kind_and_default_target_of_each_composite_state() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state] fn off(event: &Input) {}
            #[composite_state(initial = State::Off)] fn plain() {}
            #[composite_state(initial = State::Off, history = shallow)] fn recent() {}
            #[composite_state(initial = State::Off, history = deep(State::Off))] fn last() {}
        }",
    );

    assert!(analysis.errors.is_empty(), "{:?}", analysis.errors);
    assert_eq!(
        histories(&analysis),
        [
            ("Plain".to_owned(), None),
            ("Recent".to_owned(), Some((HistoryKind::Shallow, None))),
            (
                "Last".to_owned(),
                Some((HistoryKind::Deep, Some("State :: Off".to_owned())))
            ),
        ]
    );
}

#[test]
fn history_value_that_is_not_valid_is_reported_once_and_leaves_a_composite_state_without_history() {
    let analysis = analyze_source(
        INITIAL,
        "impl Lamp {
            #[state(parent = outer)] fn off(event: &Input) {}
            #[composite_state(initial = State::Off, history = recent)] fn outer() {}
        }",
    );

    // The state and the composite state stay in the model, so that the
    // generator emits every impl and the compiler reports no error that follows
    // from the one mistake.
    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Expected `shallow` or `deep`. \
             Write the value as `shallow`, `deep`, `shallow(target)` or `deep(target)`."
                .to_owned(),
            Some("recent".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Off"]);
    assert_eq!(histories(&analysis), [("Outer".to_owned(), None)]);
    assert!(analysis.model.composites[0].initial.is_some());
}

// MARK: Submachine states

/// Returns the child machine of the state `variant` as the type and the field,
/// or `None` for a submachine state without a child.
fn child_of(analysis: &Analysis, variant: &str) -> Option<(String, String)> {
    let state = analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state");

    state
        .submachine
        .as_ref()
        .map(|child| (normalized(&child.machine), child.field.to_string()))
}

fn kind_of(analysis: &Analysis, variant: &str) -> StateKind {
    analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state")
        .kind
}

#[test]
fn submachine_state_gives_a_state_with_its_child_its_parent_and_its_functions() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[composite_state(initial = State::Idle)]
            fn cycle() {}

            #[state(parent = cycle)]
            fn idle(event: &Input) {}

            #[submachine_state(
                parent = cycle,
                machine = door::Door,
                field = front,
                entry = lock,
                exit = unlock,
                completion = done,
            )]
            fn loading(&self, event: &Input) {}

            #[submachine_state(machine = door::Door, field = rear)]
            fn unloading(event: &Input) {}

            fn lock(&mut self, context: &mut Log) {}
            fn unlock(&mut self) {}
            fn done(&self) {}
        }",
    );

    assert!(analysis.errors.is_empty(), "{:?}", analysis.errors);
    assert_eq!(variants(&analysis), ["Idle", "Loading", "Unloading"]);
    assert_eq!(kind_of(&analysis, "Loading"), StateKind::Submachine);
    assert_eq!(kind_of(&analysis, "Idle"), StateKind::Simple);
    // Two states of one child type have their own field.
    assert_eq!(
        child_of(&analysis, "Loading"),
        Some(("door :: Door".to_owned(), "front".to_owned()))
    );
    assert_eq!(
        child_of(&analysis, "Unloading"),
        Some(("door :: Door".to_owned(), "rear".to_owned()))
    );
    assert_eq!(child_of(&analysis, "Idle"), None);
    assert_eq!(
        analysis.model.states[1]
            .parent
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("Cycle")
    );
    assert_eq!(
        call_of(&analysis, "Loading", |state| &state.handler),
        Some((
            "loading".to_owned(),
            vec![Argument::Receiver, Argument::Event]
        ))
    );
    assert_eq!(
        call_of(&analysis, "Loading", |state| &state.entry),
        Some((
            "lock".to_owned(),
            vec![Argument::Receiver, Argument::Context]
        ))
    );
    assert_eq!(
        call_of(&analysis, "Loading", |state| &state.exit),
        Some(("unlock".to_owned(), vec![Argument::Receiver]))
    );
    assert_eq!(
        call_of(&analysis, "Loading", |state| &state.completion),
        Some(("done".to_owned(), vec![Argument::Receiver]))
    );
}

#[test]
fn submachine_state_without_machine_is_reported_at_the_attribute_and_keeps_its_variant() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[submachine_state(field = door)]
            fn loading(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Missing `machine`. Add the key, as in `#[submachine_state(machine = Child)]`."
                .to_owned(),
            Some("#[submachine_state(field = door)]".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Loading"]);
    assert_eq!(kind_of(&analysis, "Loading"), StateKind::Submachine);
    assert_eq!(child_of(&analysis, "Loading"), None);
}

#[test]
fn submachine_state_without_field_is_reported_at_the_attribute_and_keeps_its_variant() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[submachine_state(machine = door::Door)]
            fn loading(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Missing `field`. Add the key, as in `#[submachine_state(field = child)]`.".to_owned(),
            Some("#[submachine_state(machine = door::Door)]".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Loading"]);
    assert_eq!(child_of(&analysis, "Loading"), None);
}

#[test]
fn submachine_state_without_either_key_reports_each_missing_key_once() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[submachine_state]
            fn loading(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Missing `machine`. Add the key, as in `#[submachine_state(machine = Child)]`."
                    .to_owned(),
                Some("#[submachine_state]".to_owned())
            ),
            (
                "Missing `field`. Add the key, as in `#[submachine_state(field = child)]`."
                    .to_owned(),
                Some("#[submachine_state]".to_owned())
            ),
        ]
    );
}

#[test]
fn submachine_key_with_a_value_that_is_not_valid_is_not_reported_again_as_missing() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[submachine_state(machine = 3, field = door)]
            fn loading(event: &Input) {}
        }",
    );

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(variants(&analysis), ["Loading"]);
}

// uml[verify sm.meta.submachine-no-regions]
// sotu[verify am.submachine-regions]
#[test]
fn parent_that_names_a_submachine_state_is_reported_at_the_value_and_gives_no_region() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state(parent = loading)]
            fn idle(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door)]
            fn loading(event: &Input) {}

            #[submachine_state(parent = loading, machine = door::Door, field = rear)]
            fn unloading(event: &Input) {}
        }",
    );
    let message = "`loading` is not a composite state. \
                   Name a function with the attribute `#[composite_state]`, \
                   or remove the key `parent`.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (message.to_owned(), Some("loading".to_owned())),
            (message.to_owned(), Some("loading".to_owned())),
        ]
    );
    assert!(
        analysis
            .model
            .states
            .iter()
            .all(|state| state.parent.is_none())
    );
}

#[test]
fn data_parameter_of_a_submachine_state_function_is_reported_at_the_parameter() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[submachine_state(
                machine = door::Door,
                field = door,
                entry = lock,
                exit = unlock,
                completion = done,
            )]
            fn loading(&self, count: &mut u32, event: &Input) {}

            fn lock(level: &u8, context: &mut Log) {}
            fn unlock(&mut self) {}
            fn done(done: bool) {}
        }",
    );
    let message = "Only simple states carry data. Remove this parameter.";

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        ["count: &mut u32", "level: &u8", "done: bool"]
            .map(|parameter| (message.to_owned(), Some(parameter.to_owned())))
    );
    assert!(call_of(&analysis, "Loading", |state| &state.handler).is_none());
    assert!(call_of(&analysis, "Loading", |state| &state.entry).is_none());
    assert_eq!(
        call_of(&analysis, "Loading", |state| &state.exit),
        Some(("unlock".to_owned(), vec![Argument::Receiver]))
    );
    assert!(call_of(&analysis, "Loading", |state| &state.completion).is_none());
    assert!(analysis.model.states[0].fields.is_empty());
}

#[test]
fn submachine_state_function_that_is_async_makes_the_machine_awaitable() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn idle(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door, entry = lock)]
            fn loading(event: &Input) {}

            async fn lock(&mut self) {}
        }",
    );

    assert!(analysis.errors.is_empty(), "{:?}", analysis.errors);
    assert_eq!(analysis.model.mode, Mode::Awaitable);
}

#[test]
fn function_of_the_key_exit_point_that_is_plain_keeps_the_machine_blocking() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn idle(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door, exit_point = land)]
            fn loading(event: &Input) {}

            fn land(point: Exit) -> Target<Self> {}
            async fn unused(&self) {}
        }",
    );

    assert_eq!(analysis.model.mode, Mode::Blocking);
}

// MARK: Continuation

/// The continuation of a submachine state: `None` if the state has no key
/// `exit_point`, and else the function and the arguments, or `None` for a
/// continuation without a valid call.
type Continued = Option<Option<(String, Vec<Argument>)>>;

/// An error message with the source text that its span covers.
type Located = (String, Option<String>);

/// Returns the continuation of the submachine state `variant`.
fn continuation_of(analysis: &Analysis, variant: &str) -> Continued {
    let state = analysis
        .model
        .states
        .iter()
        .find(|state| state.variant == variant)
        .expect("the model has the state");
    let continuation = state.submachine.as_ref()?.continuation.as_ref()?;

    Some(
        continuation
            .call
            .as_ref()
            .map(|call| (call.function.to_string(), call.arguments.clone())),
    )
}

/// Analyzes a machine whose submachine state `Loading` names the function
/// `land`, which `function` defines, and returns the errors with their places
/// and the continuation of the state.
fn analyze_continuation_of(function: &str) -> (Vec<Located>, Continued) {
    let analysis = analyze_source(
        INITIAL,
        &format!(
            "impl Washer {{
                #[state]
                fn idle(event: &Input) {{}}

                #[submachine_state(machine = door::Door, field = door, exit_point = land)]
                fn loading(event: &Input) {{}}

                {function}
            }}"
        ),
    );

    (
        analysis.errors.iter().map(located).collect(),
        continuation_of(&analysis, "Loading"),
    )
}

/// Returns the error that a continuation with the signature `signature` must
/// get: one error with the text of the rule, at the signature.
fn continuation_error(signature: &str) -> Vec<Located> {
    vec![(
        "The continuation `land` must be `fn(ExitPoint) -> Target<Self>`. \
         Remove the receiver, the context, the `Result` and `async`. \
         To decide at run time, return a target that is a choice."
            .to_owned(),
        Some(signature.to_owned()),
    )]
}

#[test]
fn key_exit_point_gives_the_call_with_the_exit_point_only() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn idle(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door, exit_point = land)]
            fn loading(event: &Input) {}

            #[submachine_state(machine = door::Door, field = rear)]
            fn draining(event: &Input) {}

            fn land(point: Exit) -> Target<Self> {}
        }",
    );

    assert!(analysis.errors.is_empty(), "{:?}", analysis.errors);
    assert_eq!(
        continuation_of(&analysis, "Loading"),
        Some(Some(("land".to_owned(), vec![Argument::ExitPoint])))
    );
    assert_eq!(continuation_of(&analysis, "Draining"), None);

    let call = analysis.model.states[1]
        .submachine
        .as_ref()
        .and_then(|child| child.continuation.as_ref())
        .and_then(|continuation| continuation.call.as_ref())
        .expect("the continuation has a call");

    assert!(!call.asynchronous);
    assert!(call.fallible.is_none());
}

#[test]
fn key_exit_point_with_the_name_of_no_function_is_reported_at_the_name() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn idle(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door, exit_point = land)]
            fn loading(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "No function named `land` in this `impl` block. \
             Name a function of the block, or remove the key."
                .to_owned(),
            Some("land".to_owned())
        )]
    );
    assert_eq!(continuation_of(&analysis, "Loading"), Some(None));
}

#[test]
fn continuation_with_a_receiver_is_reported_at_the_signature() {
    let signature = "fn land(&self, point: Exit) -> Target<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_with_a_context_parameter_is_reported_at_the_signature() {
    let signature = "fn land(point: Exit, context: &mut Log) -> Target<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_with_an_event_parameter_is_reported_at_the_signature() {
    let signature = "fn land(point: Exit, event: &Input) -> Target<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_that_returns_a_result_is_reported_at_the_signature() {
    let signature = "fn land(point: Exit) -> Result<Target<Self>, Error>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_that_returns_an_outcome_is_reported_at_the_signature() {
    let signature = "fn land(point: Exit) -> Outcome<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_that_is_async_is_reported_at_the_signature_and_leaves_the_machine_blocking() {
    let signature = "async fn land(point: Exit) -> Target<Self>";
    let analysis = analyze_source(
        INITIAL,
        &format!(
            "impl Washer {{
                #[state]
                fn idle(event: &Input) {{}}

                #[submachine_state(machine = door::Door, field = door, exit_point = land)]
                fn loading(event: &Input) {{}}

                {signature} {{}}
            }}"
        ),
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        continuation_error(signature)
    );
    assert_eq!(analysis.model.mode, Mode::Blocking);
}

#[test]
fn continuation_without_a_parameter_is_reported_at_the_signature() {
    let signature = "fn land() -> Target<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_with_a_second_parameter_is_reported_at_the_signature() {
    let signature = "fn land(point: Exit, other: Exit) -> Target<Self>";
    let (errors, continuation) = analyze_continuation_of(&format!("{signature} {{}}"));

    assert_eq!(errors, continuation_error(signature));
    assert_eq!(continuation, Some(None));
}

#[test]
fn continuation_of_a_state_without_a_child_is_not_kept() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn idle(event: &Input) {}

            #[submachine_state(field = door, exit_point = land)]
            fn loading(event: &Input) {}

            fn land(point: Exit, event: &Input) -> Target<Self> {}
        }",
    );

    // The missing key and the event parameter are both reported.
    assert_eq!(analysis.errors.len(), 2);
    assert_eq!(continuation_of(&analysis, "Loading"), None);
}

#[test]
fn submachine_state_and_state_with_one_variant_name_are_reported_at_the_second_function() {
    let analysis = analyze_source(
        INITIAL,
        "impl Washer {
            #[state]
            fn loading(event: &Input) {}

            #[submachine_state(machine = door::Door, field = door)]
            fn _loading(event: &Input) {}
        }",
    );

    assert_eq!(
        analysis.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate state `Loading`. \
             Give each function a name that gives a different state name."
                .to_owned(),
            Some("_loading".to_owned())
        )]
    );
    assert_eq!(variants(&analysis), ["Loading"]);
}
