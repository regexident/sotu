//! Unit tests of the parse stage.
//!
//! The tests parse source text outside a compiler run. The `span-locations`
//! feature of `proc-macro2` makes the span of an error report the source text
//! that it covers, so that an assertion on that text shows the token that the
//! error is attached to.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::Error;

use super::{HistoryKind, MACHINE_KEYS, Parsed, Syntax, Vertex, parse, parse_entries};

const NOT_AN_IMPL: &str = "Expected an inherent `impl` block. \
                           Apply `#[state_machine]` to an `impl` block without a trait.";

fn tokens(source: &str) -> TokenStream {
    source.parse().expect("the test source is valid tokens")
}

fn parse_source(attribute: &str, item: &str) -> Parsed {
    parse(tokens(attribute), tokens(item))
}

fn syntax_of(attribute: &str, item: &str) -> Syntax {
    match parse_source(attribute, item) {
        Parsed::Impl(syntax) => *syntax,
        Parsed::Rejected { errors, .. } => panic!("rejected: {errors:?}"),
    }
}

/// Returns the message of `error` and the source text that its span covers.
fn located(error: &Error) -> (String, Option<String>) {
    (error.to_string(), error.span().source_text())
}

/// Returns the first sentence of the message of `error` and the source text
/// that its span covers.
fn problem(error: &Error) -> (String, Option<String>) {
    let message = error.to_string();
    let first = message
        .split_inclusive(". ")
        .next()
        .map_or(&*message, str::trim_end);

    (first.to_owned(), error.span().source_text())
}

fn normalized(tokens: impl ToTokens) -> String {
    tokens.into_token_stream().to_string()
}

// MARK: The item

#[test]
fn item_that_is_not_an_impl_block_is_returned_unchanged_with_an_error_at_the_item() {
    let Parsed::Rejected { item, errors } = parse_source("", "struct Lamp;") else {
        panic!("a struct is not an `impl` block");
    };

    assert_eq!(normalized(item), "struct Lamp ;");
    assert_eq!(
        errors.iter().map(located).collect::<Vec<_>>(),
        [(NOT_AN_IMPL.to_owned(), Some("struct Lamp;".to_owned()))]
    );
}

#[test]
fn impl_block_of_a_trait_is_rejected_at_the_item() {
    let Parsed::Rejected { errors, .. } =
        parse_source("", "impl Drop for Lamp { fn drop(&mut self) {} }")
    else {
        panic!("an `impl` block of a trait is not inherent");
    };

    assert_eq!(
        errors.iter().map(located).collect::<Vec<_>>(),
        [(
            NOT_AN_IMPL.to_owned(),
            Some("impl Drop for Lamp { fn drop(&mut self) {} }".to_owned())
        )]
    );
}

#[test]
fn tokens_that_are_not_an_item_are_returned_with_the_syntax_error() {
    let Parsed::Rejected { item, errors } = parse_source("", "impl Lamp { fn }") else {
        panic!("a function without a name is not an item");
    };

    assert_eq!(normalized(item), "impl Lamp { fn }");
    assert_eq!(errors.len(), 1);
}

// MARK: Attributes of functions

#[test]
fn state_attribute_is_removed_and_other_attributes_and_functions_stay() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state]
            #[inline]
            fn off() {}

            fn helper() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { #[inline] fn off() {} fn helper() {} }"))
    );
}

#[test]
fn key_of_a_state_attribute_is_reported_at_the_key_and_the_attribute_is_removed() {
    let syntax = syntax_of("", "impl Lamp { #[state(speed = 3)] fn off() {} }");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unknown key `speed`. \
             The accepted keys are `parent`, `entry`, `exit`, `completion`."
                .to_owned(),
            Some("speed".to_owned())
        )]
    );
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { fn off() {} }"))
    );
}

/// Returns the names that the keys of the `#[state]` attribute of each function
/// give, with `None` for a function without the attribute.
type Keys = Option<[Option<String>; 3]>;

fn state_keys(syntax: &Syntax) -> Vec<(String, Keys)> {
    syntax
        .functions
        .iter()
        .map(|function| {
            let name = |name: &Option<syn::Ident>| name.as_ref().map(ToString::to_string);

            (
                function.signature.ident.to_string(),
                match &function.vertex {
                    Some(Vertex::State(state)) => Some([
                        name(&state.entry),
                        name(&state.exit),
                        name(&state.completion),
                    ]),
                    Some(
                        Vertex::Composite(_)
                        | Vertex::Submachine(_)
                        | Vertex::Final { .. }
                        | Vertex::Choice { .. },
                    )
                    | None => None,
                },
            )
        })
        .collect()
}

#[test]
fn state_attribute_keys_name_the_entry_the_exit_and_the_completion_function() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state(entry = warm_up, exit = cool_down, completion = settle)]
            fn on() {}

            #[state(exit = cool_down)]
            fn off() {}

            #[state]
            fn dim() {}

            fn warm_up() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        state_keys(&syntax),
        [
            (
                "on".to_owned(),
                Some([
                    Some("warm_up".to_owned()),
                    Some("cool_down".to_owned()),
                    Some("settle".to_owned())
                ])
            ),
            (
                "off".to_owned(),
                Some([None, Some("cool_down".to_owned()), None])
            ),
            ("dim".to_owned(), Some([None, None, None])),
            ("warm_up".to_owned(), None),
        ]
    );
}

#[test]
fn repeated_key_of_a_state_attribute_is_reported_at_the_second_key() {
    let syntax = syntax_of(
        "",
        "impl Lamp { #[state(entry = first, entry = second)] fn on() {} }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `entry`. Give each key one value only.".to_owned(),
            Some("entry".to_owned())
        )]
    );
    assert_eq!(
        state_keys(&syntax),
        [(
            "on".to_owned(),
            Some([Some("first".to_owned()), None, None])
        )]
    );
}

#[test]
fn key_of_a_state_attribute_with_a_value_that_is_no_name_is_reported_once() {
    let syntax = syntax_of("", "impl Lamp { #[state(entry = 3)] fn on() {} }");

    assert_eq!(syntax.errors.len(), 1);
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { fn on() {} }"))
    );
}

#[test]
fn second_state_attribute_of_a_function_is_reported_at_the_second_attribute() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state(entry = first)]
            #[state(entry = second)]
            fn on() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some("#[state(entry = second)]".to_owned())
        )]
    );
    assert_eq!(
        state_keys(&syntax),
        [(
            "on".to_owned(),
            Some([Some("first".to_owned()), None, None])
        )]
    );
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { fn on() {} }"))
    );
}

#[test]
fn state_attribute_with_a_value_is_reported_at_the_attribute() {
    let syntax = syntax_of("", "impl Lamp { #[state = 3] fn off() {} }");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This attribute takes no value with `=`. Write `#[state]`.".to_owned(),
            Some("#[state = 3]".to_owned())
        )]
    );
}

#[test]
fn state_attribute_on_an_item_that_is_not_a_function_is_not_removed() {
    let syntax = syntax_of("", "impl Lamp { #[state] const LIMIT: u8 = 3; }");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { #[state] const LIMIT: u8 = 3; }"))
    );
}

// MARK: Keys of the machine

#[test]
fn initial_key_gives_its_expression_to_the_syntax() {
    let syntax = syntax_of("initial = State::Warm { degrees: 20 }", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Warm { degrees : 20 }")
    );
}

#[test]
fn attribute_without_the_initial_key_gives_no_initial_expression() {
    let syntax = syntax_of("", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert!(syntax.arguments.initial.is_none());
}

#[test]
fn repeated_initial_key_keeps_the_first_expression() {
    let syntax = syntax_of("initial = State::Off, initial = State::On", "impl Lamp {}");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `initial`. Give each key one value only.".to_owned(),
            Some("initial".to_owned())
        )]
    );
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

#[test]
fn key_of_the_machine_attribute_is_reported_at_the_key() {
    let syntax = syntax_of("speed = 3, other = 4", "impl Lamp {}");

    assert_eq!(
        syntax.errors.iter().map(problem).collect::<Vec<_>>(),
        [
            ("Unknown key `speed`.".to_owned(), Some("speed".to_owned())),
            ("Unknown key `other`.".to_owned(), Some("other".to_owned())),
        ]
    );
}

/// Returns the name and the type of a declared key.
fn declared(declared: Option<super::Declared>) -> (Option<String>, String) {
    let declared = declared.expect("the attribute has the key");

    (
        declared.identifier.map(|identifier| identifier.to_string()),
        normalized(declared.ty),
    )
}

#[test]
fn keys_event_and_context_accept_a_type_alone() {
    let syntax = syntax_of(
        "event = Command<'static>, context = Sink<'ctx, 'data>",
        "impl Lamp {}",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        declared(syntax.arguments.event),
        (None, "Command < 'static >".to_owned())
    );
    assert_eq!(
        declared(syntax.arguments.context),
        (None, "Sink < 'ctx , 'data >".to_owned())
    );
}

#[test]
fn keys_event_and_context_accept_an_identifier_and_a_type() {
    let syntax = syntax_of(
        "event = command: Command, context = sink: Sink<'ctx, 'data>",
        "impl Lamp {}",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        declared(syntax.arguments.event),
        (Some("command".to_owned()), "Command".to_owned())
    );
    assert_eq!(
        declared(syntax.arguments.context),
        (Some("sink".to_owned()), "Sink < 'ctx , 'data >".to_owned())
    );
}

#[test]
fn type_with_a_path_is_not_taken_for_an_identifier_and_a_type() {
    let syntax = syntax_of(
        "event = input::Command, context = ::log::Sink",
        "impl Lamp {}",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        declared(syntax.arguments.event),
        (None, "input :: Command".to_owned())
    );
    assert_eq!(
        declared(syntax.arguments.context),
        (None, ":: log :: Sink".to_owned())
    );
}

#[test]
fn key_error_gives_its_type_to_the_syntax() {
    let syntax = syntax_of("error = door::DoorError<'static>", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax.arguments.error.map(normalized).as_deref(),
        Some("door :: DoorError < 'static >")
    );
}

#[test]
fn key_effect_gives_its_type_and_keeps_the_place_of_the_key() {
    let syntax = syntax_of("effect = Heating<'static>", "impl Lamp {}");
    let effect = syntax.arguments.effect.expect("the attribute has the key");

    assert!(syntax.errors.is_empty());
    assert_eq!(normalized(effect.value), "Heating < 'static >");
    assert_eq!(effect.key.span().source_text().as_deref(), Some("effect"));
}

#[test]
fn effect_attribute_is_removed_and_recorded_for_its_function() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[effect]
            #[inline]
            fn apply() {}

            fn helper() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax
            .functions
            .iter()
            .map(|function| (function.signature.ident.to_string(), function.effect.len()))
            .collect::<Vec<_>>(),
        [("apply".to_owned(), 1), ("helper".to_owned(), 0)]
    );
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens(
            "impl Lamp { #[inline] fn apply() {} fn helper() {} }"
        ))
    );
}

#[test]
fn effect_attribute_with_a_key_or_a_value_is_reported() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[effect(speed = 3)] fn first() {}
            #[effect = 3] fn second() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `speed`. This attribute has no keys.".to_owned(),
                Some("speed".to_owned())
            ),
            (
                "This attribute takes no value with `=`. Write `#[effect]`.".to_owned(),
                Some("#[effect = 3]".to_owned())
            ),
        ]
    );
}

#[test]
fn each_effect_attribute_of_a_function_is_recorded() {
    let syntax = syntax_of("", "impl Lamp { #[effect] #[effect] fn apply() {} }");

    assert!(syntax.errors.is_empty());
    assert_eq!(syntax.functions[0].effect.len(), 2);
}

#[test]
fn key_recovery_names_a_function_and_keeps_the_place_of_the_key() {
    let syntax = syntax_of("error = Fault, recovery = recover", "impl Lamp {}");
    let recovery = syntax
        .arguments
        .recovery
        .expect("the attribute has the key");

    assert!(syntax.errors.is_empty());
    assert_eq!(recovery.value.to_string(), "recover");
    assert_eq!(
        recovery.key.span().source_text().as_deref(),
        Some("recovery")
    );
}

#[test]
fn key_entry_point_gives_its_type_and_keeps_the_place_of_the_key() {
    let syntax = syntax_of("entry_point = Entry<'a, u8>", "impl Lamp {}");
    let entry_point = syntax
        .arguments
        .entry_point
        .expect("the attribute has the key");

    assert!(syntax.errors.is_empty());
    assert_eq!(normalized(entry_point.value), "Entry < 'a , u8 >");
    assert_eq!(
        entry_point.key.span().source_text().as_deref(),
        Some("entry_point")
    );
}

#[test]
fn key_entry_point_with_a_value_that_is_no_type_is_reported_once_and_keeps_the_block() {
    let syntax = syntax_of("entry_point = 3", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert!(syntax.arguments.entry_point.is_none());
    assert_eq!(normalized(syntax.item), "impl Lamp { }");
}

#[test]
fn entry_point_attribute_is_removed_and_recorded_for_its_function() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[entry_point]
            #[inline]
            fn enter() {}

            #[effect]
            fn apply() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax
            .functions
            .iter()
            .map(|function| (
                function.signature.ident.to_string(),
                function.entry_point.len(),
                function.effect.len()
            ))
            .collect::<Vec<_>>(),
        [("enter".to_owned(), 1, 0), ("apply".to_owned(), 0, 1)]
    );
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens(
            "impl Lamp { #[inline] fn enter() {} fn apply() {} }"
        ))
    );
}

#[test]
fn entry_point_attribute_with_a_key_or_a_value_is_reported() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[entry_point(speed = 3)] fn first() {}
            #[entry_point = 3] fn second() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `speed`. This attribute has no keys.".to_owned(),
                Some("speed".to_owned())
            ),
            (
                "This attribute takes no value with `=`. Write `#[entry_point]`.".to_owned(),
                Some("#[entry_point = 3]".to_owned())
            ),
        ]
    );
}

#[test]
fn key_exit_point_takes_a_type() {
    let syntax = syntax_of("exit_point = Exit<'a, u8>", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax.arguments.exit_point.map(normalized).as_deref(),
        Some("Exit < 'a , u8 >")
    );
}

#[test]
fn key_exit_point_with_a_value_that_is_no_type_is_reported_once_and_keeps_the_block() {
    let syntax = syntax_of("exit_point = 3", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert!(syntax.arguments.exit_point.is_none());
    assert_eq!(normalized(syntax.item), "impl Lamp { }");
}

#[test]
fn key_visibility_accepts_each_form_of_a_visibility() {
    for visibility in ["pub", "pub(crate)", "pub(super)", "pub(in crate::door)"] {
        let syntax = syntax_of(&format!("visibility = {visibility}"), "impl Lamp {}");

        assert!(syntax.errors.is_empty(), "{visibility}");
        assert_eq!(
            syntax.arguments.visibility.map(normalized),
            Some(normalized(tokens(visibility))),
            "{visibility}"
        );
    }
}

#[test]
fn key_visibility_without_a_visibility_gives_the_private_visibility() {
    let syntax = syntax_of("visibility =", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax.arguments.visibility.map(normalized).as_deref(),
        Some("")
    );
}

#[test]
fn key_derive_takes_a_list_of_paths_in_parentheses() {
    let syntax = syntax_of("derive(Clone, Debug, serde::Serialize)", "impl Lamp {}");

    assert!(syntax.errors.is_empty());
    assert_eq!(
        syntax
            .arguments
            .derive
            .expect("the attribute has the key")
            .into_iter()
            .map(normalized)
            .collect::<Vec<_>>(),
        ["Clone", "Debug", "serde :: Serialize"]
    );
}

#[test]
fn key_derive_accepts_an_empty_list_and_a_trailing_comma() {
    let empty = syntax_of("derive()", "impl Lamp {}");
    let trailing = syntax_of("derive(Debug,)", "impl Lamp {}");

    assert!(empty.errors.is_empty());
    assert_eq!(empty.arguments.derive.map(|paths| paths.len()), Some(0));
    assert!(trailing.errors.is_empty());
    assert_eq!(trailing.arguments.derive.map(|paths| paths.len()), Some(1));
}

#[test]
fn key_derive_with_an_equals_sign_is_reported_and_keeps_the_block() {
    let syntax = syntax_of("derive = Debug", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert!(syntax.arguments.derive.is_none());
    assert_eq!(normalized(syntax.item), "impl Lamp { }");
}

#[test]
fn repeated_key_derive_is_reported_and_keeps_the_first_list() {
    let syntax = syntax_of("derive(Clone), derive(Debug)", "impl Lamp {}");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `derive`. Give each key one value only.".to_owned(),
            Some("derive".to_owned())
        )]
    );
    assert_eq!(
        syntax
            .arguments
            .derive
            .map(|paths| paths.into_iter().map(normalized).collect::<Vec<_>>()),
        Some(vec!["Clone".to_owned()])
    );
}

#[test]
fn key_event_with_a_value_that_is_no_type_is_reported_once_and_keeps_the_block() {
    let syntax = syntax_of("event = 3", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert!(syntax.arguments.event.is_none());
    assert_eq!(normalized(syntax.item), "impl Lamp { }");
}

#[test]
fn value_of_an_unknown_key_does_not_hide_the_keys_after_it() {
    let syntax = syntax_of(
        "speed = (1, 2), other, initial = State::Off",
        "impl Lamp {}",
    );

    assert_eq!(
        syntax.errors.iter().map(problem).collect::<Vec<_>>(),
        [
            ("Unknown key `speed`.".to_owned(), Some("speed".to_owned())),
            ("Unknown key `other`.".to_owned(), Some("other".to_owned())),
        ]
    );
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

#[test]
fn malformed_attribute_of_the_machine_keeps_the_block() {
    let syntax = syntax_of("speed", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert_eq!(normalized(syntax.item), "impl Lamp { }");
}

#[test]
fn unknown_key_lists_the_accepted_keys() {
    let mut errors = Vec::new();

    parse_entries(tokens("speed = 3"), MACHINE_KEYS, &mut errors);

    assert_eq!(
        errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unknown key `speed`. The accepted keys are `initial`, `event`, `context`, \
             `effect`, `error`, `recovery`, `entry_point`, `exit_point`, `visibility`, \
             `derive`."
                .to_owned(),
            Some("speed".to_owned())
        )]
    );
}

#[test]
fn repeated_key_is_reported_at_its_second_occurrence_and_dropped() {
    let mut errors = Vec::new();

    let entries = parse_entries(
        tokens("initial = State::Off, initial = State::On"),
        MACHINE_KEYS,
        &mut errors,
    );

    assert_eq!(
        errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `initial`. Give each key one value only.".to_owned(),
            Some("initial".to_owned())
        )]
    );
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.key.to_string())
            .collect::<Vec<_>>(),
        ["initial"]
    );
    assert_eq!(errors[0].span().start().column, 22);
}

#[test]
fn commas_inside_the_angle_brackets_of_an_unknown_value_do_not_end_the_entry() {
    let syntax = syntax_of(
        "speed = Foo<A, B>, other = Bar<fn() -> u8, C>, initial = State::Off",
        "impl Lamp {}",
    );

    assert_eq!(
        syntax.errors.iter().map(problem).collect::<Vec<_>>(),
        [
            ("Unknown key `speed`.".to_owned(), Some("speed".to_owned())),
            ("Unknown key `other`.".to_owned(), Some("other".to_owned())),
        ]
    );
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

#[test]
fn value_that_is_not_valid_does_not_hide_the_keys_after_it() {
    let syntax = syntax_of("event = 3, initial = State::Off", "impl Lamp {}");

    assert_eq!(syntax.errors.len(), 1);
    assert_eq!(syntax.errors[0].span().source_text().as_deref(), Some("3"));
    assert_eq!(
        syntax
            .arguments
            .malformed
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["event"]
    );
    assert!(syntax.arguments.event.is_none());
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

#[test]
fn value_without_a_comma_before_the_next_key_is_reported_at_that_key() {
    let syntax = syntax_of("initial = State::Off error = Fault", "impl Lamp {}");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [("expected `,`".to_owned(), Some("error".to_owned()))]
    );
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
    assert!(syntax.arguments.error.is_none());
}

#[test]
fn tokens_that_are_no_key_are_reported_and_the_keys_after_them_are_read() {
    let syntax = syntax_of("= 3, initial = State::Off", "impl Lamp {}");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [("expected identifier".to_owned(), Some("=".to_owned()))]
    );
    assert_eq!(
        syntax.arguments.initial.map(normalized).as_deref(),
        Some("State :: Off")
    );
}

// MARK: Composite states

/// Returns the vertex that the function `name` declares, or `None` if the
/// function declares none.
fn vertex_of<'a>(syntax: &'a Syntax, name: &str) -> Option<&'a Vertex> {
    syntax
        .functions
        .iter()
        .find(|function| function.signature.ident == name)
        .and_then(|function| function.vertex.as_ref())
}

#[test]
fn composite_attribute_reads_its_five_keys_and_is_removed_from_the_block() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(
                parent = outer,
                initial = Target::from(State::Off).with(Effect::Start),
                entry = warm_up,
                exit = cool_down,
                completion = settle,
            )]
            #[inline]
            fn inner() {}
        }",
    );

    assert!(syntax.errors.is_empty());

    let Some(Vertex::Composite(composite)) = vertex_of(&syntax, "inner") else {
        panic!("the function declares a composite state");
    };
    let name = |name: &Option<syn::Ident>| name.as_ref().map(ToString::to_string);

    assert_eq!(
        [
            name(&composite.keys.parent),
            name(&composite.keys.entry),
            name(&composite.keys.exit),
            name(&composite.keys.completion),
        ],
        [
            Some("outer".to_owned()),
            Some("warm_up".to_owned()),
            Some("cool_down".to_owned()),
            Some("settle".to_owned()),
        ]
    );
    assert_eq!(
        composite.initial.clone().map(normalized).as_deref(),
        Some("Target :: from (State :: Off) . with (Effect :: Start)")
    );
    assert!(!composite.initial_malformed);
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { #[inline] fn inner() {} }"))
    );
}

#[test]
fn state_attribute_reads_the_key_parent() {
    let syntax = syntax_of("", "impl Lamp { #[state(parent = outer)] fn on() {} }");

    assert!(syntax.errors.is_empty());

    let Some(Vertex::State(state)) = vertex_of(&syntax, "on") else {
        panic!("the function declares a state");
    };

    assert_eq!(
        state.parent.as_ref().map(ToString::to_string).as_deref(),
        Some("outer")
    );
}

#[test]
fn state_attribute_does_not_accept_the_key_initial() {
    let syntax = syntax_of(
        "",
        "impl Lamp { #[state(initial = State::Off)] fn on() {} }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unknown key `initial`. \
             The accepted keys are `parent`, `entry`, `exit`, `completion`."
                .to_owned(),
            Some("initial".to_owned())
        )]
    );
}

#[test]
fn unknown_key_of_a_composite_attribute_lists_the_accepted_keys_with_initial_and_history() {
    let syntax = syntax_of("", "impl Lamp { #[composite_state(speed = 3)] fn on() {} }");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unknown key `speed`. The accepted keys are \
             `parent`, `entry`, `exit`, `completion`, `initial`, `history`."
                .to_owned(),
            Some("speed".to_owned())
        )]
    );
}

// uml[verify sm.pseudo.one-initial-per-region]
// uml[verify sm.pseudo.initial-transition-limits]
#[test]
fn second_initial_key_of_a_composite_state_is_reported_at_the_second_key_and_ignored() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(initial = State::First, initial = State::Second)]
            fn on() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `initial`. Give each key one value only.".to_owned(),
            Some("initial".to_owned())
        )]
    );
    assert_eq!(
        syntax.errors[0].span().start().column,
        "            #[composite_state(initial = State::First, ".len()
    );

    let Some(Vertex::Composite(composite)) = vertex_of(&syntax, "on") else {
        panic!("the function declares a composite state");
    };

    assert_eq!(
        composite.initial.clone().map(normalized).as_deref(),
        Some("State :: First")
    );
}

#[test]
fn initial_value_that_is_not_valid_is_reported_and_marked_for_the_analysis() {
    let syntax = syntax_of(
        "",
        "impl Lamp { #[composite_state(initial = +)] fn on() {} }",
    );

    assert_eq!(syntax.errors.len(), 1);

    let Some(Vertex::Composite(composite)) = vertex_of(&syntax, "on") else {
        panic!("the function declares a composite state");
    };

    assert!(composite.initial.is_none());
    assert!(composite.initial_malformed);
}

// MARK: History

/// Returns the history of the composite state that the function `name`
/// declares, as the kind and the text of the default history target.
fn history_of(syntax: &Syntax, name: &str) -> Option<(HistoryKind, Option<String>)> {
    let Some(Vertex::Composite(composite)) = vertex_of(syntax, name) else {
        panic!("the function declares a composite state");
    };
    let history = composite.history.as_ref()?;

    Some((history.kind, history.default.clone().map(normalized)))
}

// uml[verify sm.pseudo.history-kinds]
// uml[verify sm.pseudo.default-history-transition]
#[test]
fn history_key_reads_each_kind_with_and_without_a_default_history_target() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(initial = State::A)] fn none() {}
            #[composite_state(history = shallow)] fn plain_shallow() {}
            #[composite_state(history = deep)] fn plain_deep() {}
            #[composite_state(history = shallow(State::B))] fn target_shallow() {}
            #[composite_state(history = deep(Target::from(State::C).with(Effect::D)))]
            fn target_deep() {}
        }",
    );

    assert_eq!(syntax.errors.len(), 0, "{:?}", syntax.errors);
    assert_eq!(history_of(&syntax, "none"), None);
    assert_eq!(
        history_of(&syntax, "plain_shallow"),
        Some((HistoryKind::Shallow, None))
    );
    assert_eq!(
        history_of(&syntax, "plain_deep"),
        Some((HistoryKind::Deep, None))
    );
    assert_eq!(
        history_of(&syntax, "target_shallow"),
        Some((HistoryKind::Shallow, Some("State :: B".to_owned())))
    );
    assert_eq!(
        history_of(&syntax, "target_deep"),
        Some((
            HistoryKind::Deep,
            Some("Target :: from (State :: C) . with (Effect :: D)".to_owned())
        ))
    );
}

// uml[verify sm.meta.region-single-deep-history]
// uml[verify sm.meta.region-single-shallow-history]
// uml[verify sm.pseudo.deep-history-placement]
// uml[verify sm.pseudo.shallow-history-placement]
// sotu[verify history.kind]
#[test]
fn second_history_key_is_reported_at_the_second_key_whatever_its_kind() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(history = deep, history = deep)] fn two_deep() {}
            #[composite_state(history = shallow, history = shallow)] fn two_shallow() {}
            #[composite_state(history = shallow, history = deep)] fn both() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        vec![
            (
                "Duplicate key `history`. Give each key one value only.".to_owned(),
                Some("history".to_owned())
            );
            3
        ]
    );
    assert_eq!(
        syntax
            .errors
            .iter()
            .map(|error| error.span().start().line)
            .collect::<Vec<_>>(),
        [2, 3, 4]
    );
    assert_eq!(
        history_of(&syntax, "two_deep"),
        Some((HistoryKind::Deep, None))
    );
    assert_eq!(
        history_of(&syntax, "two_shallow"),
        Some((HistoryKind::Shallow, None))
    );
    assert_eq!(
        history_of(&syntax, "both"),
        Some((HistoryKind::Shallow, None))
    );
}

// uml[verify sm.pseudo.deep-history-placement]
// uml[verify sm.pseudo.shallow-history-placement]
#[test]
fn only_a_composite_state_accepts_the_key_history() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state(history = deep)] fn simple() {}
            #[choice(history = shallow)] fn pick() {}
            #[final_state(history = deep)] fn done() {}
            #[composite_state(history = deep)] fn outer() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `history`. \
                 The accepted keys are `parent`, `entry`, `exit`, `completion`."
                    .to_owned(),
                Some("history".to_owned())
            ),
            (
                "Unknown key `history`. The accepted keys are `parent`.".to_owned(),
                Some("history".to_owned())
            ),
            (
                "A final state has no `history`. Remove the key `history`.".to_owned(),
                Some("history".to_owned())
            ),
        ]
    );
    assert_eq!(
        history_of(&syntax, "outer"),
        Some((HistoryKind::Deep, None))
    );
}

// uml[verify sm.meta.history-single-outgoing]
#[test]
fn history_with_two_default_targets_is_reported_at_the_second_one_and_has_no_history() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(history = shallow(State::A, State::B), entry = enter)]
            fn outer() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A history has one default target. \
             Remove the tokens after the expression."
                .to_owned(),
            Some(",".to_owned())
        )]
    );
    assert_eq!(history_of(&syntax, "outer"), None);
}

// MARK: History values that are not valid

#[test]
fn value_of_history_that_is_not_a_kind_is_reported_at_the_value() {
    for (value, source) in [
        ("recent", "recent"),
        ("Deep", "Deep"),
        ("shallows(State::A)", "shallows"),
        ("5", "5"),
        ("\"deep\"", "\"deep\""),
    ] {
        let syntax = syntax_of(
            "",
            &format!("impl Lamp {{ #[composite_state(history = {value})] fn outer() {{}} }}"),
        );

        assert_eq!(
            syntax.errors.iter().map(located).collect::<Vec<_>>(),
            [(
                "Expected `shallow` or `deep`. \
                 Write the value as `shallow`, `deep`, `shallow(target)` or `deep(target)`."
                    .to_owned(),
                Some(source.to_owned())
            )],
            "{value}"
        );
        assert_eq!(history_of(&syntax, "outer"), None, "{value}");
    }
}

#[test]
fn value_of_history_that_is_not_valid_does_not_hide_the_keys_after_it() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[composite_state(history = recent, entry = enter)]
            fn outer() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Expected `shallow` or `deep`. \
             Write the value as `shallow`, `deep`, `shallow(target)` or `deep(target)`."
                .to_owned(),
            Some("recent".to_owned())
        )]
    );

    let Some(Vertex::Composite(composite)) = vertex_of(&syntax, "outer") else {
        panic!("the function declares a composite state");
    };

    assert_eq!(
        composite.keys.entry.as_ref().map(ToString::to_string),
        Some("enter".to_owned())
    );
    assert_eq!(history_of(&syntax, "outer"), None);
}

#[test]
fn default_target_of_history_that_is_not_an_expression_is_reported_inside_the_parentheses() {
    let syntax = syntax_of(
        "",
        "impl Lamp { #[composite_state(history = deep(+))] fn outer() {} }",
    );

    assert_eq!(syntax.errors.len(), 1);
    assert_eq!(history_of(&syntax, "outer"), None);
}

#[test]
fn second_vertex_attribute_of_another_kind_is_reported_at_the_second_attribute() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state(entry = first)]
            #[composite_state(initial = State::Off)]
            fn on() {}

            #[composite_state(initial = State::Off)]
            #[state]
            fn off() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        ["#[composite_state(initial = State::Off)]", "#[state]"].map(|attribute| (
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some(attribute.to_owned())
        ))
    );
    assert!(matches!(vertex_of(&syntax, "on"), Some(Vertex::State(_))));
    assert!(matches!(
        vertex_of(&syntax, "off"),
        Some(Vertex::Composite(_))
    ));
}

// MARK: Final states

#[test]
fn final_attribute_reads_the_key_parent_and_is_removed_from_the_block() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[final_state(parent = outer)]
            #[inline]
            fn done() {}

            #[final_state]
            fn stop() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert!(matches!(
        vertex_of(&syntax, "done"),
        Some(Vertex::Final { parent: Some(parent) }) if parent == "outer"
    ));
    assert!(matches!(
        vertex_of(&syntax, "stop"),
        Some(Vertex::Final { parent: None })
    ));
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { #[inline] fn done() {} fn stop() {} }"))
    );
}

#[test]
fn final_attribute_reports_each_unknown_key_with_the_key_parent_and_keeps_the_function() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[final_state(speed = 3, leave = quit, parent = outer)]
            fn done() {}
        }",
    );
    let message = "The accepted keys are `parent`.";

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            ("speed", "Unknown key `speed`."),
            ("leave", "Unknown key `leave`.")
        ]
        .map(|(key, text)| (format!("{text} {message}"), Some(key.to_owned())))
    );
    assert!(matches!(
        vertex_of(&syntax, "done"),
        Some(Vertex::Final { parent: Some(parent) }) if parent == "outer"
    ));
    assert_eq!(normalized(syntax.item), "impl Lamp { fn done () { } }");
}

#[test]
fn final_attribute_with_a_value_is_reported_and_the_function_keeps_its_vertex() {
    let syntax = syntax_of("", "impl Lamp { #[final_state = 3] fn done() {} }");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This attribute takes no value with `=`. Write `#[final_state]`.".to_owned(),
            Some("#[final_state = 3]".to_owned())
        )]
    );
    assert!(matches!(
        vertex_of(&syntax, "done"),
        Some(Vertex::Final { parent: None })
    ));
}

#[test]
fn final_attribute_after_another_vertex_attribute_is_reported_at_the_second_attribute() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[state]
            #[final_state]
            fn done() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some("#[final_state]".to_owned())
        )]
    );
    assert!(matches!(vertex_of(&syntax, "done"), Some(Vertex::State(_))));
}

// MARK: Choices

#[test]
fn choice_attribute_reads_the_key_parent_and_is_removed_from_the_block() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[choice(parent = outer)]
            #[inline]
            fn pick() {}

            #[choice]
            fn other() {}
        }",
    );

    assert!(syntax.errors.is_empty());
    assert!(matches!(
        vertex_of(&syntax, "pick"),
        Some(Vertex::Choice { parent: Some(parent) }) if parent == "outer"
    ));
    assert!(matches!(
        vertex_of(&syntax, "other"),
        Some(Vertex::Choice { parent: None })
    ));
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Lamp { #[inline] fn pick() {} fn other() {} }"))
    );
}

#[test]
fn choice_attribute_reports_each_other_key_as_unknown_and_lists_only_the_key_parent() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[choice(entry = enter, initial = State::Off, parent = outer)]
            fn pick() {}
        }",
    );
    let message = "The accepted keys are `parent`.";

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            ("entry", "Unknown key `entry`."),
            ("initial", "Unknown key `initial`.")
        ]
        .map(|(key, text)| (format!("{text} {message}"), Some(key.to_owned())))
    );
    assert!(matches!(
        vertex_of(&syntax, "pick"),
        Some(Vertex::Choice { parent: Some(parent) }) if parent == "outer"
    ));
}

#[test]
fn choice_attribute_with_a_value_is_reported_and_the_function_keeps_its_vertex() {
    let syntax = syntax_of("", "impl Lamp { #[choice = 3] fn pick() {} }");

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "This attribute takes no value with `=`. Write `#[choice]`.".to_owned(),
            Some("#[choice = 3]".to_owned())
        )]
    );
    assert!(matches!(
        vertex_of(&syntax, "pick"),
        Some(Vertex::Choice { parent: None })
    ));
}

#[test]
fn choice_attribute_after_another_vertex_attribute_is_reported_at_the_second_attribute() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[final_state]
            #[choice]
            fn pick() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some("#[choice]".to_owned())
        )]
    );
    assert!(matches!(
        vertex_of(&syntax, "pick"),
        Some(Vertex::Final { parent: None })
    ));
}

#[test]
fn state_attribute_after_a_choice_attribute_is_reported_at_the_state_attribute() {
    let syntax = syntax_of(
        "",
        "impl Lamp {
            #[choice]
            #[state]
            fn pick() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some("#[state]".to_owned())
        )]
    );
    assert!(matches!(
        vertex_of(&syntax, "pick"),
        Some(Vertex::Choice { parent: None })
    ));
}

// MARK: Submachine states

#[test]
fn submachine_attribute_reads_its_six_keys_and_is_removed_from_the_block() {
    let syntax = syntax_of(
        "",
        "impl Washer {
            #[submachine_state(
                parent = cycle,
                entry = lock,
                exit = unlock,
                completion = done,
                machine = door::Door<Plain>,
                field = door,
            )]
            #[inline]
            fn loading() {}
        }",
    );

    assert!(syntax.errors.is_empty());

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };
    let name = |name: &Option<syn::Ident>| name.as_ref().map(ToString::to_string);

    assert_eq!(
        [
            name(&submachine.keys.parent),
            name(&submachine.keys.entry),
            name(&submachine.keys.exit),
            name(&submachine.keys.completion),
            name(&submachine.field),
        ],
        [
            Some("cycle".to_owned()),
            Some("lock".to_owned()),
            Some("unlock".to_owned()),
            Some("done".to_owned()),
            Some("door".to_owned()),
        ]
    );
    assert_eq!(
        submachine.machine.clone().map(normalized).as_deref(),
        Some("door :: Door < Plain >")
    );
    assert!(!submachine.machine_malformed);
    assert!(!submachine.field_malformed);
    assert_eq!(
        normalized(syntax.item),
        normalized(tokens("impl Washer { #[inline] fn loading() {} }"))
    );
}

#[test]
fn submachine_attribute_without_keys_reads_none_and_marks_none_malformed() {
    let syntax = syntax_of("", "impl Washer { #[submachine_state] fn loading() {} }");

    assert!(syntax.errors.is_empty());

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert!(submachine.machine.is_none() && submachine.field.is_none());
    assert!(!submachine.machine_malformed && !submachine.field_malformed);
}

#[test]
fn unknown_key_of_a_submachine_attribute_lists_the_accepted_keys_with_the_keys_of_the_child() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(initial = State::Off)] fn loading() {} }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Unknown key `initial`. The accepted keys are \
             `parent`, `entry`, `exit`, `completion`, `machine`, `field`, `exit_point`."
                .to_owned(),
            Some("initial".to_owned())
        )]
    );
}

#[test]
fn key_exit_point_of_a_submachine_attribute_gives_the_name_of_the_continuation() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(machine = Door, field = door, exit_point = land)] fn loading() {} }",
    );

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert!(syntax.errors.is_empty());
    assert_eq!(
        submachine.exit_point.as_ref().map(ToString::to_string),
        Some("land".to_owned())
    );
}

#[test]
fn submachine_attribute_without_the_key_exit_point_has_no_continuation() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(machine = Door, field = door)] fn loading() {} }",
    );

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert!(submachine.exit_point.is_none());
}

#[test]
fn only_a_submachine_attribute_accepts_the_key_exit_point() {
    let syntax = syntax_of(
        "",
        "impl Washer {
            #[state(exit_point = land)]
            fn idle() {}

            #[composite_state(exit_point = land)]
            fn cycle() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [
            (
                "Unknown key `exit_point`. \
                 The accepted keys are `parent`, `entry`, `exit`, `completion`."
                    .to_owned(),
                Some("exit_point".to_owned())
            ),
            (
                "Unknown key `exit_point`. \
                 The accepted keys are `parent`, `entry`, `exit`, `completion`, `initial`, `history`."
                    .to_owned(),
                Some("exit_point".to_owned())
            ),
        ]
    );
}

#[test]
fn value_of_the_key_exit_point_that_is_not_a_name_is_reported_once() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(machine = Door, field = door, exit_point = 3)] fn loading() {} }",
    );

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [("expected identifier".to_owned(), Some("3".to_owned()))]
    );
    assert!(submachine.exit_point.is_none());
}

#[test]
fn only_a_submachine_attribute_accepts_the_keys_machine_and_field() {
    let syntax = syntax_of(
        "",
        "impl Washer {
            #[state(machine = Door)]
            fn idle() {}

            #[composite_state(field = door)]
            fn cycle() {}
        }",
    );

    assert_eq!(
        syntax
            .errors
            .iter()
            .map(|error| error.span().source_text())
            .collect::<Vec<_>>(),
        [Some("machine".to_owned()), Some("field".to_owned())]
    );
}

#[test]
fn value_of_a_submachine_key_that_is_not_valid_is_reported_once_and_marked() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(machine = 3, field = 4)] fn loading() {} }",
    );

    assert_eq!(syntax.errors.len(), 2);

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert!(submachine.machine.is_none() && submachine.field.is_none());
    assert!(submachine.machine_malformed && submachine.field_malformed);
}

#[test]
fn repeated_key_machine_is_reported_at_the_second_key_and_the_first_value_stays() {
    let syntax = syntax_of(
        "",
        "impl Washer { #[submachine_state(machine = First, machine = Second)] fn loading() {} }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "Duplicate key `machine`. Give each key one value only.".to_owned(),
            Some("machine".to_owned())
        )]
    );

    let Some(Vertex::Submachine(submachine)) = vertex_of(&syntax, "loading") else {
        panic!("the function declares a submachine state");
    };

    assert_eq!(
        submachine.machine.clone().map(normalized).as_deref(),
        Some("First")
    );
}

#[test]
fn second_vertex_attribute_after_a_submachine_attribute_is_reported_at_the_second_attribute() {
    let syntax = syntax_of(
        "",
        "impl Washer {
            #[submachine_state(machine = Door, field = door)]
            #[state]
            fn loading() {}
        }",
    );

    assert_eq!(
        syntax.errors.iter().map(located).collect::<Vec<_>>(),
        [(
            "A function declares one vertex. \
             Remove this attribute, or move it to another function."
                .to_owned(),
            Some("#[state]".to_owned())
        )]
    );
    assert!(matches!(
        vertex_of(&syntax, "loading"),
        Some(Vertex::Submachine(_))
    ));
}
