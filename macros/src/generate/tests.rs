//! Unit tests of the generation.
//!
//! The tests build a model from source text with the earlier stages and parse
//! the generated tokens as a source file, so that they assert on the items
//! and not on the spelling of the tokens.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Expr, File, FnArg, ImplItem, ImplItemFn, Item, ItemImpl, Pat, ReceiverKind, Stmt};

use super::generate;
use crate::analyze::analyze;
use crate::parse::{Parsed, parse};

fn generate_source(item: &str) -> File {
    generate_with("", item)
}

fn generate_with(attribute: &str, item: &str) -> File {
    let attribute: TokenStream = attribute
        .parse()
        .expect("the test attribute is valid tokens");
    let item: TokenStream = item.parse().expect("the test item is valid tokens");
    let Parsed::Impl(syntax) = parse(attribute, item) else {
        panic!("the test item is an `impl` block");
    };
    let analysis = analyze(*syntax);

    syn::parse2(generate(&analysis.model)).expect("the generated tokens are items")
}

#[test]
fn state_type_has_one_variant_for_each_state_in_source_order() {
    let file = generate_source(
        "impl Lamp {
            #[state] fn off() {}
            #[state] fn warming_up() {}
        }",
    );

    let Some(Item::Enum(state)) = file.items.get(1) else {
        panic!("the second item is the `State` type");
    };

    assert_eq!(state.ident.to_string(), "State");
    assert_eq!(
        state
            .variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<Vec<_>>(),
        ["Off", "WarmingUp"]
    );
    assert!(
        state
            .variants
            .iter()
            .all(|variant| variant.fields.is_empty())
    );
}

/// Returns the attributes of the `State` type as text, without the lint
/// attribute for the documentation.
fn state_attributes(file: &File) -> (Vec<String>, String) {
    let Some(Item::Enum(state)) = file.items.get(1) else {
        panic!("the second item is the `State` type");
    };

    (
        state
            .attrs
            .iter()
            .filter(|attribute| !attribute.path().is_ident("allow"))
            .map(|attribute| attribute.to_token_stream().to_string())
            .collect(),
        state.vis.to_token_stream().to_string(),
    )
}

#[test]
fn state_type_is_public_without_derives_by_default_or_with_an_empty_derive_list() {
    for attribute in ["", "derive()"] {
        let file = generate_with(attribute, "impl Lamp { #[state] fn off() {} }");

        assert_eq!(
            state_attributes(&file),
            (vec![], "pub".to_owned()),
            "{attribute}"
        );
    }
}

#[test]
fn state_type_has_the_visibility_and_the_derives_of_the_keys_in_their_order() {
    let file = generate_with(
        "visibility = pub(crate), derive(Debug, PartialEq)",
        "impl Lamp { #[state] fn off() {} }",
    );

    assert_eq!(
        state_attributes(&file),
        (
            vec!["# [derive (Debug , PartialEq)]".to_owned()],
            "pub (crate)".to_owned()
        )
    );
}

#[test]
fn block_of_the_user_comes_first_and_keeps_every_function() {
    let file = generate_source(
        "impl Lamp {
            #[state] fn off() {}
            fn helper() {}
        }",
    );

    let Some(Item::Impl(block)) = file.items.first() else {
        panic!("the first item is the `impl` block of the user");
    };

    assert_eq!(
        block.to_token_stream().to_string(),
        "impl Lamp { fn off () { } fn helper () { } }"
    );
}

// MARK: Impls of the machine

const FLAT: &str = "impl Lamp {
    #[state] fn off(&mut self, event: &Input) -> Outcome<Self> { Handled }
    #[state] fn on(event: &Input) -> Outcome<Self> { Handled }
}";

/// Returns the `impl` items of `file` that implement a trait, with the path
/// of the trait.
fn trait_impls(file: &File) -> Vec<(String, &ItemImpl)> {
    file.items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item) => item
                .trait_
                .as_ref()
                .map(|(path, _)| (path.to_token_stream().to_string(), item)),
            _ => None,
        })
        .collect()
}

fn impl_of<'a>(file: &'a File, trait_path: &str) -> &'a ItemImpl {
    trait_impls(file)
        .into_iter()
        .find(|(path, _)| path == trait_path)
        .map(|(_, item)| item)
        .unwrap_or_else(|| panic!("the output has no impl of `{trait_path}`"))
}

#[test]
fn flat_machine_gets_the_conversion_the_structure_and_the_machine_impl() {
    let file = generate_with("initial = State::Off", FLAT);

    assert_eq!(
        trait_impls(&file)
            .into_iter()
            .map(|(path, item)| (path, item.self_ty.to_token_stream().to_string()))
            .collect::<Vec<_>>(),
        [
            (
                ":: core :: convert :: From < State >".to_owned(),
                ":: sotu :: __private :: Target < Lamp >".to_owned()
            ),
            (
                ":: sotu :: __private :: StateNode < Lamp >".to_owned(),
                "State".to_owned()
            ),
            (
                ":: sotu :: __private :: Machine".to_owned(),
                "Lamp".to_owned()
            ),
            (
                ":: sotu :: __private :: blocking :: Behavior".to_owned(),
                "Lamp".to_owned()
            ),
        ]
    );
}

#[test]
fn machine_impl_uses_never_and_unit_for_the_features_a_flat_machine_lacks() {
    let file = generate_with("initial = State::Off", FLAT);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let types: Vec<(String, String)> = machine
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Type(item) => Some((
                item.ident.to_string(),
                item.ty.to_token_stream().to_string(),
            )),
            _ => None,
        })
        .collect();
    let never = ":: sotu :: __private :: Never";

    assert_eq!(
        types,
        [
            ("State", "State"),
            ("CompositeState", never),
            ("Choice", never),
            ("SubmachineEntry", never),
            ("History", "()"),
            ("Event", "Input"),
            ("Context", "()"),
            ("Effect", "()"),
            ("Error", never),
            ("EntryPoint", never),
            ("ExitPoint", never),
        ]
        .map(|(name, ty)| (name.to_owned(), ty.to_owned()))
    );
}

#[test]
fn machine_impl_has_the_exit_point_type_of_the_key() {
    let file = generate_with("initial = State::Off, exit_point = Exit<'a>", FLAT);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let exit_point = machine.items.iter().find_map(|item| match item {
        ImplItem::Type(item) if item.ident == "ExitPoint" => Some(item.ty.to_token_stream()),
        _ => None,
    });

    assert_eq!(
        exit_point.map(|ty| ty.to_string()).as_deref(),
        Some("Exit < 'a >")
    );
}

/// Returns the associated type `EntryPoint` and the signature and the body of
/// the function `entry_point` of the impl of `Machine`.
fn entry_point_items(file: &File) -> (String, String, String) {
    let machine = impl_of(file, ":: sotu :: __private :: Machine");
    let ty = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "EntryPoint" => {
                Some(item.ty.to_token_stream().to_string())
            }
            _ => None,
        })
        .expect("the machine impl has the type `EntryPoint`");
    let function = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "entry_point" => Some(item),
            _ => None,
        })
        .expect("the machine impl has the function `entry_point`");

    (
        ty,
        function.sig.to_token_stream().to_string(),
        function.block.to_token_stream().to_string(),
    )
}

#[test]
fn machine_without_entry_points_matches_on_the_empty_type() {
    let file = generate_with("initial = State::Off", FLAT);

    assert_eq!(
        entry_point_items(&file),
        (
            ":: sotu :: __private :: Never".to_owned(),
            "fn entry_point (entry_point : Self :: EntryPoint ,) -> :: sotu :: __private :: Target < Self >"
                .to_owned(),
            "{ match entry_point { } }".to_owned()
        )
    );
}

#[test]
fn entry_point_function_is_one_call_with_the_entry_point() {
    let file = generate_with(
        "initial = State::Off, entry_point = Entry<'a>",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[entry_point] fn enter(which: Entry<'a>) -> Target<Self> { loop {} }
        }",
    );

    assert_eq!(
        entry_point_items(&file),
        (
            "Entry < 'a >".to_owned(),
            "fn entry_point (entry_point : Self :: EntryPoint ,) -> :: sotu :: __private :: Target < Self >"
                .to_owned(),
            "{ Self :: enter (entry_point) }".to_owned()
        )
    );
}

#[test]
fn entry_point_function_without_a_parameter_leaves_the_entry_point_unread() {
    let file = generate_with(
        "initial = State::Off, entry_point = Entry",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[entry_point] fn enter() -> Target<Self> { loop {} }
        }",
    );

    assert_eq!(
        entry_point_items(&file),
        (
            "Entry".to_owned(),
            "fn entry_point (_entry_point : Self :: EntryPoint ,) -> :: sotu :: __private :: Target < Self >"
                .to_owned(),
            "{ Self :: enter () }".to_owned()
        )
    );
}

#[test]
fn entry_point_key_without_a_valid_function_keeps_its_type_and_never_returns() {
    let file = generate_with(
        "initial = State::Off, entry_point = Entry",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[entry_point] fn enter(&self, which: Entry) -> Target<Self> { loop {} }
        }",
    );
    let missing = generate_with(
        "initial = State::Off, entry_point = Entry",
        "impl Lamp { #[state] fn off(event: &Input) -> Outcome<Self> { Handled } }",
    );

    for file in [file, missing] {
        let (ty, _, body) = entry_point_items(&file);

        assert_eq!((ty.as_str(), body.as_str()), ("Entry", "{ loop { } }"));
    }
}

#[test]
fn initial_function_converts_the_initial_expression_into_a_target() {
    let file = generate_with("initial = State::Warm { degrees: 20 }", FLAT);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let initial = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "initial" => Some(item),
            _ => None,
        })
        .expect("the machine impl has the function `initial`");

    assert_eq!(
        initial.block.to_token_stream().to_string(),
        "{ :: core :: convert :: Into :: into (State :: Warm { degrees : 20 }) }"
    );
}

#[test]
fn state_structure_has_no_parent_and_the_kind_simple() {
    let file = generate_with("initial = State::Off", FLAT);
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Lamp >");
    let bodies: Vec<(String, String)> = structure
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) => Some((
                item.sig.ident.to_string(),
                item.block.to_token_stream().to_string(),
            )),
            _ => None,
        })
        .collect();

    assert_eq!(
        bodies,
        [
            (
                "parent".to_owned(),
                "{ :: core :: option :: Option :: None }".to_owned()
            ),
            (
                "kind".to_owned(),
                "{ :: sotu :: __private :: StateKind :: Simple }".to_owned()
            ),
        ]
    );
}

#[test]
fn impls_carry_the_generics_of_the_block_and_the_state_type_has_none() {
    let file = generate_with(
        "initial = State::Off",
        "impl<'a, T: Clone> Lamp<'a, T> where T: Copy {
            #[state] fn off(event: &Input<'a>) {}
        }",
    );
    let Some(Item::Enum(state)) = file.items.get(1) else {
        panic!("the second item is the `State` type");
    };

    assert!(state.generics.params.is_empty());

    for (path, item) in trait_impls(&file) {
        assert_eq!(
            item.generics.to_token_stream().to_string(),
            "< 'a , T : Clone >",
            "{path}"
        );
        assert_eq!(
            item.generics.where_clause.to_token_stream().to_string(),
            "where T : Copy",
            "{path}"
        );
    }

    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        machine.self_ty.to_token_stream().to_string(),
        "Lamp < 'a , T >"
    );
}

/// Returns the paths of the traits that `file` implements.
fn implemented_traits(file: &File) -> Vec<String> {
    trait_impls(file)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

#[test]
fn machine_without_initial_gets_every_impl_and_an_initial_function_that_never_returns() {
    let complete = generate_with("initial = State::Off", FLAT);
    let file = generate_with("", FLAT);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let initial = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "initial" => Some(item),
            _ => None,
        })
        .expect("the machine impl has the function `initial`");

    assert_eq!(implemented_traits(&file), implemented_traits(&complete));
    assert!(file.items.iter().any(|item| matches!(item, Item::Enum(_))));
    assert_eq!(initial.block.to_token_stream().to_string(), "{ loop { } }");
}

#[test]
fn machine_without_event_type_gets_every_impl_and_the_event_type_unit() {
    let complete = generate_with("initial = State::Off", FLAT);
    let file = generate_with("initial = State::Off", "impl Lamp { #[state] fn off() {} }");
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let event = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "Event" => Some(item),
            _ => None,
        })
        .expect("the machine impl has the type `Event`");
    let state_event = behavior_function(&file, "state_event");

    assert_eq!(implemented_traits(&file), implemented_traits(&complete));
    assert_eq!(event.ty.to_token_stream().to_string(), "()");
    assert_eq!(
        state_event.sig.inputs.to_token_stream().to_string(),
        "& mut self , state : & mut State , _event : & () , _context : & mut () ,"
    );
}

#[test]
fn state_whose_handler_breaks_a_rule_answers_unhandled_and_keeps_its_arm() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(self, event: &Input) -> Outcome<Self> { Handled }
            #[state] fn on(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let expected = quote::quote! {
        {
            match state {
                State::Off => ::core::result::Result::Ok(::sotu::__private::Outcome::Unhandled),
                State::On => ::core::result::Result::Ok(Self::on(event)),
            }
        }
    };

    assert_eq!(body(&file, "state_event"), expected.to_string());
}

#[test]
fn machine_without_a_state_dereferences_the_empty_state_type_in_its_selection() {
    let file = generate_with(
        "initial = State::Off, event = Input",
        "impl Lamp { fn helper() {} }",
    );

    assert_eq!(body(&file, "state_event"), "{ match * state { } }");
}

#[test]
fn generated_items_hold_no_closure_and_no_generic_function() {
    let file = generate_with("initial = State::Off", FLAT);

    for (path, item) in trait_impls(&file) {
        for member in &item.items {
            let ImplItem::Fn(function) = member else {
                continue;
            };

            assert!(
                function.sig.generics.params.is_empty(),
                "{path}: {}",
                function.sig.ident
            );
            assert!(
                !function.block.to_token_stream().to_string().contains('|'),
                "{path}: {}",
                function.sig.ident
            );
        }
    }

    assert!(file.items.iter().all(|item| !matches!(item, Item::Fn(_))));
}

// MARK: Calls of handlers

/// Returns the function `name` of the impl of `Behavior`.
fn behavior_function<'a>(file: &'a File, name: &str) -> &'a ImplItemFn {
    impl_of(file, ":: sotu :: __private :: blocking :: Behavior")
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == name => Some(item),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the impl of `Behavior` has no function `{name}`"))
}

/// Returns the names of the parameters of `function` after the receiver.
fn parameter_names(function: &ImplItemFn) -> Vec<String> {
    function
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Typed(parameter) => Some(parameter.pat.to_token_stream().to_string()),
            FnArg::Receiver(_) => None,
        })
        .collect()
}

#[test]
fn state_event_arm_calls_the_function_with_its_arguments_in_the_order_of_its_parameters() {
    let file = generate_with(
        "initial = State::First",
        "impl Lamp {
            #[state] fn first(&self, event: &Input, context: &mut ()) -> Outcome<Self> { Handled }
            #[state] fn second(&mut self, context: &mut (), event: &Input) -> Outcome<Self> { Handled }
            #[state] fn third(context: &mut (), event: &Input) -> Outcome<Self> { Handled }
            #[state] fn fourth() -> Outcome<Self> { Handled }
        }",
    );
    let function = behavior_function(&file, "state_event");
    let expected = quote::quote! {
        {
            match state {
                State::First => ::core::result::Result::Ok(Self::first(self, event, context)),
                State::Second => ::core::result::Result::Ok(Self::second(self, context, event)),
                State::Third => ::core::result::Result::Ok(Self::third(context, event)),
                State::Fourth => ::core::result::Result::Ok(Self::fourth()),
            }
        }
    };

    assert_eq!(
        function.block.to_token_stream().to_string(),
        expected.to_string()
    );
    assert_eq!(parameter_names(function), ["state", "event", "context"]);
}

/// Returns the types of the parameters of `function`, after the receiver.
fn parameter_types(function: &ImplItemFn) -> Vec<String> {
    function
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Typed(parameter) => Some(parameter.ty.to_token_stream().to_string()),
            FnArg::Receiver(_) => None,
        })
        .collect()
}

#[test]
fn context_type_of_the_machine_is_the_type_of_the_key_and_the_functions_take_it_anonymously() {
    let file = generate_with(
        "initial = State::Idle, event = Input, context = sink: Sink<'ctx, 'data>",
        "impl Lamp { #[state] fn idle(sink: &mut Sink<'_, '_>) -> Outcome<Self> { Handled } }",
    );
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let context = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "Context" => Some(item),
            _ => None,
        })
        .expect("the machine impl has the type `Context`");

    assert_eq!(
        context.generics.to_token_stream().to_string(),
        "< 'ctx , 'data : 'ctx >"
    );
    assert_eq!(
        context.ty.to_token_stream().to_string(),
        "Sink < 'ctx , 'data >"
    );

    for name in ["state_event", "composite_event", "effect"] {
        let types = parameter_types(behavior_function(&file, name));

        assert_eq!(
            types.last().map(String::as_str),
            Some("& mut Sink < '_ , '_ >"),
            "{name}"
        );
    }
}

#[test]
fn lifetimes_of_other_names_and_the_path_of_the_context_type_stay() {
    let file = generate_with(
        "initial = State::Idle, event = Input, context = log::Sink<'a, 'ctx, &'data str>",
        "impl<'a> Lamp<'a> { #[state] fn idle() -> Outcome<Self> { Handled } }",
    );

    assert_eq!(
        parameter_types(behavior_function(&file, "state_event"))
            .last()
            .map(String::as_str),
        Some("& mut log :: Sink < 'a , '_ , & '_ str >")
    );
}

#[test]
fn event_key_makes_an_unused_event_parameter_without_a_handler_that_reads_it() {
    let file = generate_with(
        "initial = State::Idle, event = Input",
        "impl Lamp { #[state] fn idle() -> Outcome<Self> { Handled } }",
    );

    assert_eq!(
        parameter_names(behavior_function(&file, "state_event")),
        ["state", "_event", "_context"]
    );
}

// MARK: Entry, exit and completion

/// Returns the text of the body of the method `name` of `Behavior`.
fn body(file: &File, name: &str) -> String {
    behavior_function(file, name)
        .block
        .to_token_stream()
        .to_string()
}

/// Returns whether the impl of `Behavior` has the method `name`.
fn has_function(file: &File, name: &str) -> bool {
    impl_of(file, ":: sotu :: __private :: blocking :: Behavior")
        .items
        .iter()
        .any(|item| matches!(item, ImplItem::Fn(item) if item.sig.ident == name))
}

#[test]
fn methods_for_entry_exit_and_completion_exist_only_if_a_state_declares_the_function() {
    let file = generate_with("initial = State::Off", FLAT);

    for name in ["state_entry", "state_exit", "state_completion"] {
        assert!(!has_function(&file, name), "{name}");
    }

    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state(exit = leave)]
            fn off(event: &Input) -> Outcome<Self> { Handled }
            fn leave() {}
        }",
    );

    assert!(has_function(&file, "state_exit"));
    assert!(!has_function(&file, "state_entry"));
    assert!(!has_function(&file, "state_completion"));
}

#[test]
fn entry_method_calls_the_function_of_each_state_that_declares_one_and_ignores_the_rest() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state(entry = warm_up)]
            fn off(event: &Input) -> Outcome<Self> { Handled }
            #[state(entry = warm_up)]
            fn on(event: &Input) -> Outcome<Self> { Handled }
            #[state]
            fn dim(event: &Input) -> Outcome<Self> { Handled }
            fn warm_up(&mut self, context: &mut ()) {}
        }",
    );
    let expected = quote::quote! {
        {
            match state {
                State::Off => ::core::result::Result::Ok(Self::warm_up(self, context)),
                State::On => ::core::result::Result::Ok(Self::warm_up(self, context)),
                _ => ::core::result::Result::Ok(()),
            }
        }
    };

    assert_eq!(body(&file, "state_entry"), expected.to_string());
    assert_eq!(
        parameter_names(behavior_function(&file, "state_entry")),
        ["state", "context"]
    );
}

#[test]
fn method_without_a_state_that_lacks_the_function_has_no_fallback_arm() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state(completion = settle)]
            fn off(event: &Input) -> Outcome<Self> { Handled }
            #[state(completion = settle)]
            fn on(event: &Input) -> Outcome<Self> { Handled }
            fn settle() -> Outcome<Self> { Unhandled }
        }",
    );
    let expected = quote::quote! {
        {
            match state {
                State::Off => ::core::result::Result::Ok(Self::settle()),
                State::On => ::core::result::Result::Ok(Self::settle()),
            }
        }
    };

    assert_eq!(body(&file, "state_completion"), expected.to_string());
    assert_eq!(
        parameter_names(behavior_function(&file, "state_completion")),
        ["state", "_context"]
    );
}

#[test]
fn completion_method_answers_unhandled_for_a_state_without_the_function() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state(completion = settle)]
            fn off(event: &Input) -> Outcome<Self> { Handled }
            #[state]
            fn on(event: &Input) -> Outcome<Self> { Handled }
            fn settle() -> Outcome<Self> { Unhandled }
        }",
    );
    let function = behavior_function(&file, "state_completion");

    assert!(
        body(&file, "state_completion")
            .ends_with("_ => :: core :: result :: Result :: Ok (:: sotu :: __private :: Outcome :: Unhandled) , } }")
    );
    assert_eq!(
        function.sig.output.to_token_stream().to_string(),
        "-> :: core :: result :: Result < :: sotu :: __private :: Outcome < Self > , \
         :: sotu :: __private :: Never >"
    );
}

#[test]
fn state_with_a_broken_entry_function_gets_no_arm_and_the_other_states_keep_theirs() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state(entry = bad)]
            fn off(event: &Input) -> Outcome<Self> { Handled }
            #[state(entry = good)]
            fn on(event: &Input) -> Outcome<Self> { Handled }
            fn bad(self) {}
            fn good() {}
        }",
    );
    let expected = quote::quote! {
        {
            match state {
                State::On => ::core::result::Result::Ok(Self::good()),
                _ => ::core::result::Result::Ok(()),
            }
        }
    };

    assert_eq!(body(&file, "state_entry"), expected.to_string());
}

// MARK: State data

const DATA: &str = "impl Lamp {
    #[state(entry = begin, exit = finish)]
    fn counting(event: &Input, count: &mut u32, label: &String) -> Outcome<Self> { Handled }
    #[state]
    fn waiting(event: &Input, total: &u8) -> Outcome<Self> { Handled }
    #[state]
    fn plain(event: &Input) -> Outcome<Self> { Handled }
    fn begin(count: &mut u32) {}
    fn finish(label: &String, count: &u32) {}
}";

#[test]
fn state_with_data_is_a_struct_variant_with_one_field_for_each_data_parameter() {
    let file = generate_with("initial = State::Plain", DATA);
    let Some(Item::Enum(state)) = file.items.get(1) else {
        panic!("the second item is the `State` type");
    };
    let variants: Vec<(String, String)> = state
        .variants
        .iter()
        .map(|variant| {
            (
                variant.ident.to_string(),
                variant.fields.to_token_stream().to_string(),
            )
        })
        .collect();

    assert_eq!(
        variants,
        [
            (
                "Counting".to_owned(),
                "{ count : u32 , label : String }".to_owned()
            ),
            ("Waiting".to_owned(), "{ total : u8 }".to_owned()),
            ("Plain".to_owned(), String::new()),
        ]
    );
}

#[test]
fn arms_bind_the_fields_that_the_call_takes_and_leave_the_rest_to_the_rest_pattern() {
    let file = generate_with("initial = State::Plain", DATA);
    let expected = quote::quote! {
        {
            match state {
                State::Counting { count, label, .. } =>
                    ::core::result::Result::Ok(Self::counting(event, count, label)),
                State::Waiting { total, .. } =>
                    ::core::result::Result::Ok(Self::waiting(event, total)),
                State::Plain => ::core::result::Result::Ok(Self::plain(event)),
            }
        }
    };

    assert_eq!(body(&file, "state_event"), expected.to_string());
}

#[test]
fn arms_of_the_other_functions_bind_the_fields_of_their_own_call() {
    let file = generate_with("initial = State::Plain", DATA);
    let entry = quote::quote! {
        {
            match state {
                State::Counting { count, .. } => ::core::result::Result::Ok(Self::begin(count)),
                _ => ::core::result::Result::Ok(()),
            }
        }
    };
    let exit = quote::quote! {
        {
            match state {
                State::Counting { label, count, .. } =>
                    ::core::result::Result::Ok(Self::finish(label, count)),
                _ => ::core::result::Result::Ok(()),
            }
        }
    };

    assert_eq!(body(&file, "state_entry"), entry.to_string());
    assert_eq!(body(&file, "state_exit"), exit.to_string());
}

#[test]
fn state_with_data_and_a_function_that_takes_no_field_matches_all_fields() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state(exit = leave)]
            fn idle(event: &Input, count: &u32) -> Outcome<Self> { Handled }
            fn leave() {}
        }",
    );
    let exit = quote::quote! {
        { match state { State::Idle { .. } => ::core::result::Result::Ok(Self::leave()), } }
    };

    assert_eq!(body(&file, "state_exit"), exit.to_string());
}

#[test]
fn state_type_declares_only_the_generics_that_its_fields_mention_and_the_impls_use_them() {
    let file = generate_with(
        "initial = State::Idle",
        "impl<'a, T: Clone, U> Lamp<'a, T, U> where T: Copy, U: Default {
            #[state]
            fn idle(event: &Input, items: &mut Vec<T>) -> Outcome<Self> { Handled }
        }",
    );
    let Some(Item::Enum(state)) = file.items.get(1) else {
        panic!("the second item is the `State` type");
    };

    assert_eq!(
        state.generics.to_token_stream().to_string(),
        "< T : Clone >"
    );
    assert_eq!(
        state.generics.where_clause.to_token_stream().to_string(),
        "where T : Copy"
    );

    let states: Vec<(String, String)> = trait_impls(&file)
        .into_iter()
        .map(|(path, item)| (path, item.self_ty.to_token_stream().to_string()))
        .collect();

    assert_eq!(
        states,
        [
            (
                ":: core :: convert :: From < State < T > >".to_owned(),
                ":: sotu :: __private :: Target < Lamp < 'a , T , U > >".to_owned()
            ),
            (
                ":: sotu :: __private :: StateNode < Lamp < 'a , T , U > >".to_owned(),
                "State < T >".to_owned()
            ),
            (
                ":: sotu :: __private :: Machine".to_owned(),
                "Lamp < 'a , T , U >".to_owned()
            ),
            (
                ":: sotu :: __private :: blocking :: Behavior".to_owned(),
                "Lamp < 'a , T , U >".to_owned()
            ),
        ]
    );

    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let declared = machine.items.iter().find_map(|item| match item {
        ImplItem::Type(item) if item.ident == "State" => {
            Some(item.ty.to_token_stream().to_string())
        }
        _ => None,
    });

    assert_eq!(declared.as_deref(), Some("State < T >"));
    assert_eq!(
        parameter_types(behavior_function(&file, "state_event"))[0],
        "& mut State < T >"
    );
}

#[test]
fn state_with_a_broken_handler_still_has_its_fields_and_answers_unhandled() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state]
            fn idle(self, event: &Input, count: &u32) -> Outcome<Self> { Handled }
        }",
    );
    let expected = quote::quote! {
        {
            match state {
                State::Idle { .. } =>
                    ::core::result::Result::Ok(::sotu::__private::Outcome::Unhandled),
            }
        }
    };

    assert_eq!(body(&file, "state_event"), expected.to_string());
}

// MARK: Errors

const FALLIBLE: &str = "impl Lamp {
    #[state(entry = warm_up, exit = cool_down, completion = settle)]
    fn off(event: &Input) -> Result<Outcome<Self>, Local> { Ok(Handled) }
    #[state(entry = warm_up)]
    fn on(event: &Input) -> Outcome<Self> { Handled }
    fn warm_up() -> Result<(), Local> { Ok(()) }
    fn cool_down() {}
    fn settle() -> Result<Outcome<Self>, Local> { Ok(Unhandled) }
}";

#[test]
fn call_of_a_function_that_returns_a_result_applies_the_question_mark_in_ok() {
    let file = generate_with("initial = State::Off, error = Fault", FALLIBLE);
    let wrapped = |call: &str| format!(":: core :: result :: Result :: Ok ({call})");

    assert_eq!(
        body(&file, "state_event"),
        format!(
            "{{ match state {{ State :: Off => {} , State :: On => {} , }} }}",
            wrapped("Self :: off (event) ?"),
            wrapped("Self :: on (event)")
        )
    );
    assert_eq!(
        body(&file, "state_entry"),
        format!(
            "{{ match state {{ State :: Off => {} , State :: On => {} , }} }}",
            wrapped("Self :: warm_up () ?"),
            wrapped("Self :: warm_up () ?")
        )
    );
    assert_eq!(
        body(&file, "state_exit"),
        format!(
            "{{ match state {{ State :: Off => {} , _ => {} , }} }}",
            wrapped("Self :: cool_down ()"),
            wrapped("()")
        )
    );
    assert_eq!(
        body(&file, "state_completion"),
        format!(
            "{{ match state {{ State :: Off => {} , _ => {} , }} }}",
            wrapped("Self :: settle () ?"),
            wrapped(":: sotu :: __private :: Outcome :: Unhandled")
        )
    );
}

#[test]
fn error_type_of_the_machine_is_the_key_or_never_and_each_method_returns_it() {
    let with = generate_with(
        "initial = State::Off, error = door::Fault<'static>",
        FALLIBLE,
    );
    let without = generate_with("initial = State::Off", FLAT);

    for (file, error) in [
        (&with, "door :: Fault < 'static >"),
        (&without, ":: sotu :: __private :: Never"),
    ] {
        let machine = impl_of(file, ":: sotu :: __private :: Machine");
        let declared = machine.items.iter().find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "Error" => {
                Some(item.ty.to_token_stream().to_string())
            }
            _ => None,
        });

        assert_eq!(declared.as_deref(), Some(error));

        for name in ["state_event", "composite_event", "effect"] {
            let output = behavior_function(file, name)
                .sig
                .output
                .to_token_stream()
                .to_string();

            assert!(
                output.ends_with(&format!(", {error} >")),
                "{name}: {output}"
            );
        }
    }
}

// MARK: Effect

/// Returns the type that the machine impl gives to `Effect`.
fn effect_type(file: &File) -> String {
    impl_of(file, ":: sotu :: __private :: Machine")
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "Effect" => {
                Some(item.ty.to_token_stream().to_string())
            }
            _ => None,
        })
        .expect("the machine impl has the type `Effect`")
}

#[test]
fn effect_method_calls_the_effect_function_with_the_effect_of_the_transition() {
    let file = generate_with(
        "initial = State::Off, effect = Heating, context = log: Log<'ctx, 'data>",
        "impl Lamp {
            #[state] fn off(event: &Input, log: &mut Log<'_, '_>) -> Outcome<Self> { Handled }
            #[effect] fn apply(&mut self, log: &mut Log<'_, '_>, heating: Heating) {}
        }",
    );
    let function = behavior_function(&file, "effect");

    assert_eq!(effect_type(&file), "Heating");
    assert_eq!(
        body(&file, "effect"),
        "{ :: core :: result :: Result :: Ok (Self :: apply (self , context , effect)) }"
    );
    assert_eq!(parameter_names(function), ["effect", "context"]);
    assert_eq!(
        parameter_types(function),
        ["Heating", "& mut Log < '_ , '_ >"]
    );
}

#[test]
fn effect_method_applies_the_question_mark_for_an_effect_function_that_returns_a_result() {
    let file = generate_with(
        "initial = State::Off, effect = Heating, error = Fault",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[effect] fn apply(heating: Heating) -> Result<(), Local> {}
        }",
    );

    assert_eq!(
        body(&file, "effect"),
        "{ :: core :: result :: Result :: Ok (Self :: apply (effect) ?) }"
    );
}

#[test]
fn machine_without_an_effect_has_the_unit_effect_and_an_empty_effect_method() {
    let file = generate_with("initial = State::Off", FLAT);

    assert_eq!(effect_type(&file), "()");
    assert_eq!(
        body(&file, "effect"),
        "{ :: core :: result :: Result :: Ok (()) }"
    );
    assert_eq!(
        parameter_names(behavior_function(&file, "effect")),
        ["_effect", "_context"]
    );
}

#[test]
fn machine_with_an_effect_type_but_no_valid_function_keeps_the_type_and_does_nothing() {
    let file = generate_with(
        "initial = State::Off, effect = Heating",
        "impl Lamp { #[state] fn off(event: &Input) -> Outcome<Self> { Handled } }",
    );

    assert_eq!(effect_type(&file), "Heating");
    assert_eq!(
        body(&file, "effect"),
        "{ :: core :: result :: Result :: Ok (()) }"
    );
}

#[test]
fn machine_without_choices_has_a_choice_method_that_matches_the_empty_choice_type() {
    let file = generate_with("initial = State::Off", FLAT);
    let function = behavior_function(&file, "choice");

    assert_eq!(body(&file, "choice"), "{ match choice { } }");
    assert_eq!(parameter_names(function), ["choice", "_context"]);
    assert_eq!(
        parameter_types(function),
        [":: sotu :: __private :: Never", "& mut ()"]
    );
}

#[test]
fn recovery_method_answers_the_target_that_the_function_returns() {
    let file = generate_with(
        "initial = State::Off, error = Fault, recovery = recover",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            fn recover(&mut self, error: &Fault, context: &mut ()) -> Target<Self> {}
        }",
    );
    let function = behavior_function(&file, "recovery");

    assert_eq!(
        body(&file, "recovery"),
        "{ :: core :: option :: Option :: Some (Self :: recover (self , error , context)) }"
    );
    assert_eq!(parameter_names(function), ["error", "context"]);
    assert_eq!(parameter_types(function), ["& Fault", "& mut ()"]);
}

#[test]
fn recovery_method_names_a_parameter_that_the_function_does_not_take_with_an_underscore() {
    let file = generate_with(
        "initial = State::Off, error = Fault, recovery = recover",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            fn recover() -> Target<Self> {}
        }",
    );

    assert_eq!(
        parameter_names(behavior_function(&file, "recovery")),
        ["_error", "_context"]
    );
}

#[test]
fn machine_without_a_recovery_function_keeps_the_default_method() {
    let file = generate_with("initial = State::Off, error = Fault", FALLIBLE);

    assert!(!has_function(&file, "recovery"));

    let rejected = generate_with(
        "initial = State::Off, recovery = recover",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            fn recover() -> Target<Self> {}
        }",
    );

    assert!(!has_function(&rejected, "recovery"));
}

#[test]
fn parameter_that_no_handler_reads_has_a_name_with_an_underscore() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp { #[state] fn idle(event: &Input) -> Outcome<Self> { Handled } }",
    );

    assert_eq!(
        parameter_names(behavior_function(&file, "state_event")),
        ["state", "event", "_context"]
    );
}

// MARK: Composite states

const HIERARCHY: &str = "impl Lamp {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(
        initial = Target::from(CompositeState::Inner).with(Effect::Start),
        entry = enter_outer,
        completion = settle,
    )]
    fn outer(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(parent = outer, initial = State::Deep, exit = leave_inner)]
    fn inner(&mut self, context: &mut Log) -> Outcome<Self> { Handled }

    #[state(parent = inner)]
    fn deep(event: &Input) -> Outcome<Self> { Handled }

    #[state(parent = outer)]
    fn shallow(event: &Input) -> Outcome<Self> { Handled }

    fn enter_outer() {}
    fn settle() -> Outcome<Self> { Unhandled }
    fn leave_inner(context: &mut Log) {}
}";

/// Returns the item `enum` that has the name `name`, if the output has one.
fn enum_named<'a>(file: &'a File, name: &str) -> Option<&'a syn::ItemEnum> {
    file.items.iter().find_map(|item| match item {
        Item::Enum(item) if item.ident == name => Some(item),
        _ => None,
    })
}

/// Returns the name and the text of the body of each function of `block`.
fn function_bodies(block: &ItemImpl) -> Vec<(String, String)> {
    block
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) => Some((
                item.sig.ident.to_string(),
                item.block.to_token_stream().to_string(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn composite_type_has_one_unit_variant_for_each_composite_state_in_source_order() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let composite = enum_named(&file, "CompositeState").expect("the output has the type");

    assert_eq!(
        composite
            .variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<Vec<_>>(),
        ["Outer", "Inner"]
    );
    assert!(
        composite
            .variants
            .iter()
            .all(|variant| variant.fields.is_empty())
    );
    assert_eq!(composite.vis.to_token_stream().to_string(), "pub");
}

#[test]
fn composite_type_derives_its_traits_by_absolute_path_in_the_canonical_order() {
    let file = generate_with("initial = State::Idle, visibility = pub(crate)", HIERARCHY);
    let composite = enum_named(&file, "CompositeState").expect("the output has the type");
    let derives: Vec<String> = composite
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("derive"))
        .map(|attribute| attribute.to_token_stream().to_string())
        .collect();

    assert_eq!(
        derives,
        [
            "# [derive (:: core :: marker :: Copy , :: core :: clone :: Clone , \
             :: core :: cmp :: Eq , :: core :: cmp :: PartialEq , \
             :: core :: hash :: Hash , :: core :: fmt :: Debug ,)]"
        ]
    );
    assert_eq!(composite.vis.to_token_stream().to_string(), "pub (crate)");
}

#[test]
fn machine_names_the_composite_type_and_converts_it_into_a_target() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let conversion = impl_of(&file, ":: core :: convert :: From < CompositeState >");

    assert!(machine.items.iter().any(|item| matches!(
        item,
        ImplItem::Type(item)
            if item.ident == "CompositeState"
                && item.ty.to_token_stream().to_string() == "CompositeState"
    )));
    assert_eq!(
        conversion.self_ty.to_token_stream().to_string(),
        ":: sotu :: __private :: Target < Lamp >"
    );
    assert_eq!(
        function_bodies(conversion),
        [(
            "from".to_owned(),
            "{ :: sotu :: __private :: Target :: composite (composite) }".to_owned()
        )]
    );
}

#[test]
fn state_structure_answers_the_parent_of_each_state_and_none_for_the_rest() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Lamp >");
    let bodies = function_bodies(structure);

    assert_eq!(
        bodies[0],
        (
            "parent".to_owned(),
            "{ match self { \
             State :: Deep => :: core :: option :: Option :: Some (CompositeState :: Inner) , \
             State :: Shallow => :: core :: option :: Option :: Some (CompositeState :: Outer) , \
             _ => :: core :: option :: Option :: None , } }"
                .to_owned()
        )
    );
}

#[test]
fn parent_function_has_no_fallback_arm_when_every_state_has_a_parent() {
    let file = generate_with(
        "initial = State::Deep",
        "impl Lamp {
            #[composite_state(initial = State::Deep)]
            fn outer() {}
            #[state(parent = outer)]
            fn deep(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Lamp >");

    assert_eq!(
        function_bodies(structure)[0],
        (
            "parent".to_owned(),
            "{ match self { \
             State :: Deep => :: core :: option :: Option :: Some (CompositeState :: Outer) , } }"
                .to_owned()
        )
    );
}

#[test]
fn composite_structure_answers_parent_initial_and_no_history() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let structure = impl_of(&file, ":: sotu :: __private :: CompositeNode < Lamp >");

    assert_eq!(
        structure.self_ty.to_token_stream().to_string(),
        "CompositeState"
    );
    assert_eq!(
        function_bodies(structure),
        [
            (
                "parent".to_owned(),
                "{ match self { \
                 Self :: Inner => :: core :: option :: Option :: Some (Self :: Outer) , \
                 _ => :: core :: option :: Option :: None , } }"
                    .to_owned()
            ),
            (
                "initial".to_owned(),
                "{ match self { \
                 Self :: Outer => :: core :: convert :: Into :: into \
                 (Target :: from (CompositeState :: Inner) . with (Effect :: Start)) , \
                 Self :: Inner => :: core :: convert :: Into :: into (State :: Deep) , } }"
                    .to_owned()
            ),
            (
                "history".to_owned(),
                "{ :: core :: option :: Option :: None }".to_owned()
            ),
            (
                "history_default".to_owned(),
                "{ :: core :: option :: Option :: None }".to_owned()
            ),
        ]
    );
}

// uml[verify sm.pseudo.initial-transition-limits]
#[test]
fn initial_transition_of_a_composite_state_is_one_target_without_trigger_or_guard() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let structure = impl_of(&file, ":: sotu :: __private :: CompositeNode < Lamp >");
    let initial = structure
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "initial" => Some(item),
            _ => None,
        })
        .expect("the structure has the function `initial`");
    let [Stmt::Expr(Expr::Match(selection), None)] = initial.block.stmts.as_slice() else {
        panic!("the body is one `match`");
    };

    // The only parameter is the composite state itself, so that no event and
    // no condition on one reaches the transition.
    assert_eq!(initial.sig.inputs.len(), 1);
    assert!(matches!(
        initial.sig.inputs.first(),
        Some(FnArg::Receiver(receiver)) if !matches!(receiver.kind, ReceiverKind::Reference(..))
    ));
    // One arm for each composite state, each arm one target and no guard.
    assert_eq!(selection.arms.len(), 2);
    assert!(
        selection
            .arms
            .iter()
            .all(|arm| !matches!(arm.pat, Pat::Guard(_)))
    );
}

#[test]
fn composite_without_a_valid_initial_gets_an_arm_that_never_returns() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[composite_state]
            fn outer() {}
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let structure = impl_of(&file, ":: sotu :: __private :: CompositeNode < Lamp >");

    assert_eq!(
        function_bodies(structure)[1],
        (
            "initial".to_owned(),
            "{ match self { Self :: Outer => loop { } , } }".to_owned()
        )
    );
}

#[test]
fn composite_event_has_one_arm_for_each_composite_state_and_reads_only_what_its_calls_take() {
    let file = generate_with("initial = State::Idle", HIERARCHY);
    let function = behavior_function(&file, "composite_event");

    assert_eq!(parameter_names(function), ["composite", "event", "context"]);
    assert_eq!(
        function.block.to_token_stream().to_string(),
        "{ match composite { \
         CompositeState :: Outer => :: core :: result :: Result :: Ok (Self :: outer (event)) , \
         CompositeState :: Inner => :: core :: result :: Result :: Ok (Self :: inner (self , context)) , } }"
    );
}

#[test]
fn composite_event_of_a_machine_without_composite_states_matches_on_never() {
    let file = generate_with("initial = State::Off", FLAT);

    assert_eq!(body(&file, "composite_event"), "{ match composite { } }");
}

#[test]
fn composite_entry_exit_and_completion_methods_have_arms_for_the_states_that_declare_them() {
    let file = generate_with("initial = State::Idle", HIERARCHY);

    assert_eq!(
        body(&file, "composite_entry"),
        "{ match composite { \
         CompositeState :: Outer => :: core :: result :: Result :: Ok (Self :: enter_outer ()) , \
         _ => :: core :: result :: Result :: Ok (()) , } }"
    );
    assert_eq!(
        body(&file, "composite_exit"),
        "{ match composite { \
         CompositeState :: Inner => :: core :: result :: Result :: Ok (Self :: leave_inner (context)) , \
         _ => :: core :: result :: Result :: Ok (()) , } }"
    );
    assert_eq!(
        body(&file, "composite_completion"),
        "{ match composite { \
         CompositeState :: Outer => :: core :: result :: Result :: Ok (Self :: settle ()) , \
         _ => :: core :: result :: Result :: Ok (:: sotu :: __private :: Outcome :: Unhandled) , } }"
    );
    for name in ["state_entry", "state_exit", "state_completion"] {
        assert!(!has_function(&file, name), "{name}");
    }
}

#[test]
fn composite_state_with_a_broken_handler_answers_unhandled_and_keeps_its_arm() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[composite_state(initial = State::Idle)]
            fn outer(self) -> Outcome<Self> { Handled }
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }
        }",
    );

    assert_eq!(
        body(&file, "composite_event"),
        "{ match composite { CompositeState :: Outer => \
         :: core :: result :: Result :: Ok (:: sotu :: __private :: Outcome :: Unhandled) , } }"
    );
}

// MARK: Final states

const FINAL: &str = "impl Lamp {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(initial = State::Idle)]
    fn outer() {}

    #[final_state(parent = outer)]
    fn done() {}
}";

// sotu[verify am.final-state]
#[test]
fn final_state_is_a_unit_variant_of_the_state_type_in_source_order() {
    let file = generate_with("initial = State::Idle", FINAL);
    let state = enum_named(&file, "State").expect("the output has the `State` type");

    assert_eq!(
        state
            .variants
            .iter()
            .map(|variant| (variant.ident.to_string(), variant.fields.is_empty()))
            .collect::<Vec<_>>(),
        [("Idle".to_owned(), true), ("Done".to_owned(), true)]
    );
}

#[test]
fn state_structure_answers_the_kind_final_for_each_final_state_and_simple_for_the_rest() {
    let file = generate_with("initial = State::Idle", FINAL);
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Lamp >");

    assert_eq!(
        function_bodies(structure),
        [
            (
                "parent".to_owned(),
                "{ match self { State :: Done => \
                 :: core :: option :: Option :: Some (CompositeState :: Outer) , \
                 _ => :: core :: option :: Option :: None , } }"
                    .to_owned()
            ),
            (
                "kind".to_owned(),
                "{ match self { State :: Done => :: sotu :: __private :: StateKind :: Final , \
                 _ => :: sotu :: __private :: StateKind :: Simple , } }"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn kind_function_has_no_fallback_arm_when_every_state_is_final() {
    let file = generate_with(
        "initial = State::Done",
        "impl Lamp {
            #[final_state]
            fn done() {}
            #[final_state]
            fn stop() {}
        }",
    );
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Lamp >");

    assert_eq!(
        function_bodies(structure)[1],
        (
            "kind".to_owned(),
            "{ match self { State :: Done => :: sotu :: __private :: StateKind :: Final , \
             State :: Stop => :: sotu :: __private :: StateKind :: Final , } }"
                .to_owned()
        )
    );
}

#[test]
fn state_event_leaves_the_event_of_a_final_state_unhandled_names_its_function_and_asserts() {
    let file = generate_with("initial = State::Idle", FINAL);

    assert_eq!(
        body(&file, "state_event"),
        "{ match state { \
         State :: Idle => :: core :: result :: Result :: Ok (Self :: idle (event)) , \
         State :: Done => { let _ = Self :: done ; \
         :: core :: debug_assert ! (false , \
         \"The engine does not offer an event to a final state.\") ; \
         :: core :: result :: Result :: Ok (:: sotu :: __private :: Outcome :: Unhandled) } , } }"
    );
}

#[test]
fn final_state_has_no_entry_exit_or_completion_arm_even_if_its_function_takes_parameters() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[final_state]
            fn done(context: &mut Log, count: &mut u32) -> u8 { 1 }
        }",
    );

    for name in [
        "state_entry",
        "state_exit",
        "state_completion",
        "composite_entry",
    ] {
        assert!(!has_function(&file, name), "{name}");
    }

    assert_eq!(
        enum_named(&file, "State")
            .expect("the output has the `State` type")
            .variants
            .iter()
            .map(|variant| (variant.ident.to_string(), variant.fields.is_empty()))
            .collect::<Vec<_>>(),
        [("Idle".to_owned(), true), ("Done".to_owned(), true)]
    );
}

// uml[verify sm.meta.final-state-no-regions]
#[test]
fn final_state_adds_no_composite_state_and_no_structure_of_a_region() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[final_state]
            fn done() {}
        }",
    );
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let composite = machine.items.iter().find_map(|item| match item {
        ImplItem::Type(item) if item.ident == "CompositeState" => Some(item.ty.to_token_stream()),
        _ => None,
    });

    assert!(enum_named(&file, "CompositeState").is_none());
    assert_eq!(
        composite.map(|ty| ty.to_string()).as_deref(),
        Some(":: sotu :: __private :: Never")
    );
    assert_eq!(
        trait_impls(&file)
            .iter()
            .filter(|(path, _)| path.contains("CompositeNode") || path.contains("CompositeState"))
            .count(),
        0
    );
}

// MARK: Awaitable machines

const AWAITABLE_PATH: &str = ":: sotu :: __private :: awaitable :: Behavior";
const BLOCKING_PATH: &str = ":: sotu :: __private :: blocking :: Behavior";

/// A machine in which `async fn` and plain functions mix: an `async fn` handler,
/// entry behavior, effect function and recovery function, and plain functions
/// of the other kinds.
const AWAITABLE_ATTRIBUTE: &str =
    "initial = State::Off, error = Fault, effect = Heating, recovery = recover";
const AWAITABLE: &str = "impl Lamp {
    #[state(entry = warm_up, exit = cool_down, completion = settle)]
    async fn off(event: &Input) -> Result<Outcome<Self>, Local> { Ok(Handled) }
    #[state(entry = warm_up)]
    fn on(event: &Input) -> Outcome<Self> { Handled }
    #[composite_state(initial = State::Off, completion = settle_composite)]
    fn zone(event: &Input) -> Outcome<Self> { Handled }
    async fn warm_up() -> Result<(), Local> { Ok(()) }
    fn cool_down() {}
    fn settle() -> Result<Outcome<Self>, Local> { Ok(Unhandled) }
    async fn settle_composite() -> Outcome<Self> { Unhandled }
    #[effect]
    async fn apply(&mut self, heating: Heating) {}
    async fn recover(&mut self, error: &Fault) -> Target<Self> {}
}";

/// Returns the method `name` of the impl of the trait at `trait_path`.
fn method_of<'a>(file: &'a File, trait_path: &str, name: &str) -> &'a ImplItemFn {
    impl_of(file, trait_path)
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == name => Some(item),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the impl has no method `{name}`"))
}

/// Returns the methods of the impl of the trait at `trait_path`.
fn methods_of<'a>(file: &'a File, trait_path: &str) -> Vec<&'a ImplItemFn> {
    impl_of(file, trait_path)
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) => Some(item),
            _ => None,
        })
        .collect()
}

#[test]
fn awaitable_methods_are_async_and_name_the_lifetimes_of_the_context() {
    let file = generate_with(AWAITABLE_ATTRIBUTE, AWAITABLE);
    let methods = methods_of(&file, AWAITABLE_PATH);
    let names: Vec<_> = methods
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect();

    // Each method that the blocking impl has is also in this impl.
    assert_eq!(
        names,
        [
            "state_event",
            "state_entry",
            "state_exit",
            "state_completion",
            "composite_completion",
            "composite_event",
            "effect",
            "choice",
            "recovery",
        ]
    );

    for method in methods {
        let name = &method.sig.ident;

        assert!(method.sig.asyncness.is_some(), "{name}");
        assert_eq!(
            method.sig.generics.to_token_stream().to_string(),
            "< 'ctx , 'data : 'ctx >",
            "{name}"
        );
        assert_eq!(
            parameter_types(method).last().map(String::as_str),
            Some("& mut Self :: Context < 'ctx , 'data >"),
            "{name}"
        );
    }
}

#[test]
fn awaitable_methods_allow_unused_async_and_blocking_methods_have_no_attribute() {
    let awaitable = generate_with(AWAITABLE_ATTRIBUTE, AWAITABLE);
    let blocking = generate_with("initial = State::Off", FLAT);
    let attributes = |method: &ImplItemFn| -> Vec<String> {
        method
            .attrs
            .iter()
            .map(|attribute| attribute.to_token_stream().to_string())
            .collect()
    };

    // The methods without an `.await` and the methods with one carry the same
    // attribute, so that the output does not depend on which functions are
    // `async fn`.
    let methods = methods_of(&awaitable, AWAITABLE_PATH);

    assert!(!methods.is_empty());

    for method in methods {
        assert_eq!(
            attributes(method),
            ["# [allow (clippy :: unused_async)]"],
            "{}",
            method.sig.ident
        );
    }

    let methods = methods_of(&blocking, BLOCKING_PATH);

    assert!(!methods.is_empty());

    for method in methods {
        assert!(method.attrs.is_empty(), "{}", method.sig.ident);
    }
}

#[test]
fn awaitable_methods_name_the_context_lifetimes_also_without_a_context_key_and_without_states() {
    let unit = generate_with(
        "initial = State::Off",
        "impl Lamp { #[state] async fn off(event: &Input) -> Outcome<Self> { Handled } }",
    );
    let composite_only = generate_with(
        "initial = CompositeState::Zone",
        "impl Lamp { #[composite_state(initial = CompositeState::Zone)] async fn zone(event: &Input) -> Outcome<Self> { Handled } }",
    );

    for file in [&unit, &composite_only] {
        for method in methods_of(file, AWAITABLE_PATH) {
            assert_eq!(
                parameter_types(method).last().map(String::as_str),
                Some("& mut Self :: Context < 'ctx , 'data >"),
                "{}",
                method.sig.ident
            );
        }
    }
}

#[test]
fn blocking_methods_are_plain_and_have_no_lifetime_parameters() {
    let file = generate_with("initial = State::Off", FLAT);
    let methods = methods_of(&file, BLOCKING_PATH);

    assert!(!methods.is_empty());

    for method in methods {
        assert!(method.sig.asyncness.is_none(), "{}", method.sig.ident);
        assert!(
            method.sig.generics.params.is_empty(),
            "{}",
            method.sig.ident
        );
    }
}

#[test]
fn awaitable_impl_awaits_the_calls_of_async_functions_and_no_other_call() {
    let file = generate_with(AWAITABLE_ATTRIBUTE, AWAITABLE);
    let body = |name: &str| {
        method_of(&file, AWAITABLE_PATH, name)
            .block
            .to_token_stream()
            .to_string()
    };
    let wrapped = |call: &str| format!(":: core :: result :: Result :: Ok ({call})");

    // The handler of `off` is async and fallible, so the `?` follows the await.
    assert_eq!(
        body("state_event"),
        format!(
            "{{ match state {{ State :: Off => {} , State :: On => {} , }} }}",
            wrapped("Self :: off (event) . await ?"),
            wrapped("Self :: on (event)")
        )
    );
    assert_eq!(
        body("state_entry"),
        format!(
            "{{ match state {{ State :: Off => {} , State :: On => {} , }} }}",
            wrapped("Self :: warm_up () . await ?"),
            wrapped("Self :: warm_up () . await ?")
        )
    );
    assert_eq!(
        body("state_exit"),
        format!(
            "{{ match state {{ State :: Off => {} , _ => {} , }} }}",
            wrapped("Self :: cool_down ()"),
            wrapped("()")
        )
    );
    assert_eq!(
        body("state_completion"),
        format!(
            "{{ match state {{ State :: Off => {} , _ => {} , }} }}",
            wrapped("Self :: settle () ?"),
            wrapped(":: sotu :: __private :: Outcome :: Unhandled")
        )
    );
    assert_eq!(
        body("composite_completion"),
        format!(
            "{{ match composite {{ CompositeState :: Zone => {} , }} }}",
            wrapped("Self :: settle_composite () . await")
        )
    );
    assert_eq!(
        body("effect"),
        format!("{{ {} }}", wrapped("Self :: apply (self , effect) . await"))
    );
    assert_eq!(
        body("recovery"),
        "{ :: core :: option :: Option :: Some (Self :: recover (self , error) . await) }"
    );
}

/// An awaitable machine with a final state and with an `async fn` handler for
/// a state and for a composite state.
const AWAITABLE_FINAL: &str = "impl Lamp {
    #[state]
    async fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(initial = State::Idle)]
    async fn outer(&mut self, context: &mut Log) -> Outcome<Self> { Handled }

    #[final_state(parent = outer)]
    fn done() {}
}";

#[test]
fn awaitable_composite_event_awaits_the_handler_of_each_composite_state() {
    let file = generate_with("initial = State::Idle", AWAITABLE_FINAL);

    assert_eq!(
        method_of(&file, AWAITABLE_PATH, "composite_event")
            .block
            .to_token_stream()
            .to_string(),
        "{ match composite { \
         CompositeState :: Outer => :: core :: result :: Result :: Ok (Self :: outer (self , context) . await) , } }"
    );
}

#[test]
fn constructor_of_an_awaitable_machine_returns_the_awaitable_uninitialized_machine() {
    let blocking = generate_with("initial = State::Off", FLAT);
    let awaitable = generate_with(AWAITABLE_ATTRIBUTE, AWAITABLE);
    let constructor = |file: &File| {
        file.items
            .iter()
            .find_map(|item| match item {
                Item::Impl(item) if item.trait_.is_none() && item.items.len() == 1 => {
                    match item.items.first() {
                        Some(ImplItem::Fn(function)) if function.sig.ident == "state_machine" => {
                            Some(function.to_token_stream().to_string())
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
            .expect("the output has the function `state_machine`")
    };

    assert!(constructor(&awaitable).contains(
        "pub const fn state_machine (self) -> :: sotu :: __private :: awaitable :: Uninitialized < Self > \
         { :: sotu :: __private :: awaitable :: Uninitialized :: new (self) }"
    ));
    assert!(constructor(&blocking).contains(
        "pub const fn state_machine (self) -> :: sotu :: __private :: blocking :: Uninitialized < Self > \
         { :: sotu :: __private :: blocking :: Uninitialized :: new (self) }"
    ));
}

#[test]
fn awaitable_machine_with_errors_keeps_its_mode_and_every_impl() {
    // The machine has no `initial` and no event type, and its handler breaks a
    // rule. The mode comes from the signatures, so that the impls that the
    // user's functions need are the awaitable ones.
    let file = generate_source("impl Lamp { #[state] async fn off(event: Input) {} }");
    let traits = implemented_traits(&file);

    assert!(traits.iter().any(|path| path == AWAITABLE_PATH));
    assert!(!traits.iter().any(|path| path == BLOCKING_PATH));
    assert_eq!(
        method_of(&file, AWAITABLE_PATH, "state_event")
            .block
            .to_token_stream()
            .to_string(),
        "{ match state { State :: Off => :: core :: result :: Result :: Ok (:: sotu :: __private :: Outcome :: Unhandled) , } }"
    );
}

// MARK: Choices

const CHOICES: &str = "impl Lamp {
    #[state]
    fn off(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(initial = State::Off)]
    fn outer() {}

    #[choice(parent = outer)]
    fn pick(&self, context: &mut Log) -> Target<Self> {}

    #[choice]
    fn route() -> Target<Self> {}
}";

#[test]
fn machine_without_choices_gets_no_choice_type_and_no_conversion() {
    let file = generate_with("initial = State::Off", FLAT);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert!(enum_named(&file, "Choice").is_none());
    assert!(
        !trait_impls(&file)
            .iter()
            .any(|(path, _)| path.contains("From < Choice >"))
    );
    assert!(machine.items.iter().any(|item| matches!(
        item,
        ImplItem::Type(item)
            if item.ident == "Choice"
                && item.ty.to_token_stream().to_string() == ":: sotu :: __private :: Never"
    )));
}

#[test]
fn choice_type_has_one_unit_variant_for_each_choice_with_the_derives_of_the_composite_type() {
    let file = generate_with("initial = State::Off, visibility = pub(crate)", CHOICES);
    let choice = enum_named(&file, "Choice").expect("the output has the type");
    let derives: Vec<String> = choice
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("derive"))
        .map(|attribute| attribute.to_token_stream().to_string())
        .collect();

    assert_eq!(
        choice
            .variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<Vec<_>>(),
        ["Pick", "Route"]
    );
    assert!(
        choice
            .variants
            .iter()
            .all(|variant| variant.fields.is_empty())
    );
    assert_eq!(choice.vis.to_token_stream().to_string(), "pub (crate)");
    assert!(choice.generics.params.is_empty());
    assert_eq!(
        derives,
        [
            "# [derive (:: core :: marker :: Copy , :: core :: clone :: Clone , \
             :: core :: cmp :: Eq , :: core :: cmp :: PartialEq , \
             :: core :: hash :: Hash , :: core :: fmt :: Debug ,)]"
        ]
    );
}

#[test]
fn machine_names_the_choice_type_and_converts_it_into_a_target() {
    let file = generate_with("initial = State::Off", CHOICES);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let conversion = impl_of(&file, ":: core :: convert :: From < Choice >");

    assert!(machine.items.iter().any(|item| matches!(
        item,
        ImplItem::Type(item)
            if item.ident == "Choice" && item.ty.to_token_stream().to_string() == "Choice"
    )));
    assert_eq!(
        conversion.self_ty.to_token_stream().to_string(),
        ":: sotu :: __private :: Target < Lamp >"
    );
    assert_eq!(
        function_bodies(conversion),
        [(
            "from".to_owned(),
            "{ :: sotu :: __private :: Target :: choice (choice) }".to_owned()
        )]
    );
}

#[test]
fn choice_parent_answers_the_composite_state_of_each_choice_and_none_for_the_rest() {
    let file = generate_with("initial = State::Off", CHOICES);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        function_bodies(machine)
            .into_iter()
            .find(|(name, _)| name == "choice_parent"),
        Some((
            "choice_parent".to_owned(),
            "{ match * choice { \
             Choice :: Pick => :: core :: option :: Option :: Some (CompositeState :: Outer) , \
             _ => :: core :: option :: Option :: None , } }"
                .to_owned()
        ))
    );
}

#[test]
fn choice_parent_has_no_fallback_arm_when_every_choice_has_a_parent() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Off)] fn outer() {}
            #[choice(parent = outer)] fn pick() -> Target<Self> {}
        }",
    );
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        function_bodies(machine)
            .into_iter()
            .find(|(name, _)| name == "choice_parent"),
        Some((
            "choice_parent".to_owned(),
            "{ match * choice { \
             Choice :: Pick => :: core :: option :: Option :: Some (CompositeState :: Outer) , } }"
                .to_owned()
        ))
    );
}

#[test]
fn choice_parent_of_choices_in_the_top_region_answers_none_without_reading_its_parameter() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[choice] fn pick() -> Target<Self> {}
        }",
    );
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let function = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "choice_parent" => Some(item),
            _ => None,
        })
        .expect("the impl has the function");

    assert_eq!(parameter_names(function), ["_choice"]);
    assert_eq!(
        function.block.to_token_stream().to_string(),
        "{ :: core :: option :: Option :: None }"
    );
}

#[test]
fn choice_method_has_one_arm_for_each_choice_that_calls_its_function() {
    let file = generate_with("initial = State::Off", CHOICES);
    let function = behavior_function(&file, "choice");

    assert_eq!(
        body(&file, "choice"),
        "{ match choice { \
         Choice :: Pick => :: core :: result :: Result :: Ok (Self :: pick (self , context)) , \
         Choice :: Route => :: core :: result :: Result :: Ok (Self :: route ()) , } }"
    );
    assert_eq!(parameter_names(function), ["choice", "context"]);
    assert_eq!(parameter_types(function), ["Choice", "& mut ()"]);
}

#[test]
fn choice_method_passes_no_event_and_names_an_unread_context_with_an_underscore() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[choice] fn route(&self) -> Target<Self> {}
        }",
    );

    assert_eq!(
        parameter_names(behavior_function(&file, "choice")),
        ["choice", "_context"]
    );
    assert_eq!(
        body(&file, "choice"),
        "{ match choice { \
         Choice :: Route => :: core :: result :: Result :: Ok (Self :: route (self)) , } }"
    );
}

#[test]
fn choice_function_that_returns_a_result_applies_the_question_mark_in_ok() {
    let file = generate_with(
        "initial = State::Off, error = Fault",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[choice] fn route() -> Result<Target<Self>, Local> {}
            #[choice] fn direct() -> Target<Self> {}
        }",
    );

    assert_eq!(
        body(&file, "choice"),
        "{ match choice { \
         Choice :: Route => :: core :: result :: Result :: Ok (Self :: route () ?) , \
         Choice :: Direct => :: core :: result :: Result :: Ok (Self :: direct ()) , } }"
    );
}

#[test]
fn choice_whose_function_breaks_a_rule_gets_an_arm_that_never_returns_and_keeps_its_variant() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[choice] fn broken(event: &Input) -> Target<Self> {}
            #[choice] fn route() -> Target<Self> {}
        }",
    );
    let choice = enum_named(&file, "Choice").expect("the output has the type");

    assert_eq!(choice.variants.len(), 2);
    assert_eq!(
        body(&file, "choice"),
        "{ match choice { \
         Choice :: Broken => loop { } , \
         Choice :: Route => :: core :: result :: Result :: Ok (Self :: route ()) , } }"
    );
}

#[test]
fn awaitable_choice_method_awaits_the_call_of_an_async_function_only() {
    let file = generate_with(
        "initial = State::Off",
        "impl Lamp {
            #[state] fn off(event: &Input) -> Outcome<Self> { Handled }
            #[choice] async fn slow() -> Target<Self> {}
            #[choice] fn quick() -> Target<Self> {}
        }",
    );
    let method = method_of(&file, AWAITABLE_PATH, "choice");

    assert!(method.sig.asyncness.is_some());
    assert_eq!(
        method.block.to_token_stream().to_string(),
        "{ match choice { \
         Choice :: Slow => :: core :: result :: Result :: Ok (Self :: slow () . await) , \
         Choice :: Quick => :: core :: result :: Result :: Ok (Self :: quick ()) , } }"
    );
}

// MARK: History

const HISTORY_COMPOSITES: &str = "impl Lamp {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(initial = State::Deep, history = shallow(State::Shallow))]
    fn outer(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(parent = outer, initial = State::Deep, history = deep)]
    fn inner(event: &Input) -> Outcome<Self> { Handled }

    #[composite_state(parent = outer, initial = State::Deep)]
    fn plain(event: &Input) -> Outcome<Self> { Handled }

    #[state(parent = inner)]
    fn deep(event: &Input) -> Outcome<Self> { Handled }

    #[state(parent = outer)]
    fn shallow(event: &Input) -> Outcome<Self> { Handled }
}";

// uml[verify sm.pseudo.history-kinds]
#[test]
fn history_method_answers_the_kind_of_each_composite_state_that_declares_one() {
    let file = generate_with("initial = State::Idle", HISTORY_COMPOSITES);
    let structure = impl_of(&file, ":: sotu :: __private :: CompositeNode < Lamp >");
    let bodies = function_bodies(structure);
    let expected = quote::quote! {
        {
            match self {
                Self::Outer => ::core::option::Option::Some(
                    ::sotu::__private::HistoryKind::Shallow
                ),
                Self::Inner => ::core::option::Option::Some(
                    ::sotu::__private::HistoryKind::Deep
                ),
                _ => ::core::option::Option::None,
            }
        }
    };

    assert_eq!(
        bodies
            .iter()
            .find(|(name, _)| name == "history")
            .map(|(_, body)| body.as_str()),
        Some(expected.to_string().as_str())
    );
}

#[test]
fn history_method_has_no_fallback_arm_if_every_composite_state_declares_history() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state] fn idle(event: &Input) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Idle, history = deep)]
            fn first(event: &Input) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Idle, history = shallow)]
            fn second(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let bodies = function_bodies(impl_of(
        &file,
        ":: sotu :: __private :: CompositeNode < Lamp >",
    ));
    let expected = quote::quote! {
        {
            match self {
                Self::First => ::core::option::Option::Some(
                    ::sotu::__private::HistoryKind::Deep
                ),
                Self::Second => ::core::option::Option::Some(
                    ::sotu::__private::HistoryKind::Shallow
                ),
            }
        }
    };

    assert_eq!(
        bodies
            .iter()
            .find(|(name, _)| name == "history")
            .map(|(_, body)| body.as_str()),
        Some(expected.to_string().as_str())
    );
}

// uml[verify sm.pseudo.default-history-transition]
// uml[verify sm.pseudo.default-shallow-history]
#[test]
fn history_default_method_converts_the_default_target_of_the_states_that_declare_one() {
    let file = generate_with("initial = State::Idle", HISTORY_COMPOSITES);
    let structure = impl_of(&file, ":: sotu :: __private :: CompositeNode < Lamp >");
    let bodies = function_bodies(structure);
    let expected = quote::quote! {
        {
            match self {
                Self::Outer => ::core::option::Option::Some(
                    ::core::convert::Into::into(State::Shallow)
                ),
                _ => ::core::option::Option::None,
            }
        }
    };

    assert_eq!(
        bodies
            .iter()
            .find(|(name, _)| name == "history_default")
            .map(|(_, body)| body.as_str()),
        Some(expected.to_string().as_str())
    );
}

fn struct_named<'a>(file: &'a File, name: &str) -> Option<&'a syn::ItemStruct> {
    file.items.iter().find_map(|item| match item {
        Item::Struct(item) if item.ident == name => Some(item),
        _ => None,
    })
}

/// Returns the type that the impl of `Machine` gives to the associated type
/// `History`.
fn history_type(file: &File) -> String {
    impl_of(file, ":: sotu :: __private :: Machine")
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "History" => {
                Some(item.ty.to_token_stream().to_string())
            }
            _ => None,
        })
        .expect("the impl of `Machine` has the type `History`")
}

#[test]
fn machine_without_history_has_no_history_items_and_no_clone_derive() {
    for source in [FLAT, HIERARCHY, SUBMACHINE] {
        let file = generate_with("initial = State::Idle", source);

        assert!(struct_named(&file, "History").is_none());
        assert_eq!(history_type(&file), "()");
        assert_eq!(state_attributes(&file).0, Vec::<String>::new());
        assert!(
            trait_impls(&file)
                .iter()
                .all(|(path, _)| !path.contains("HistoryStore") && !path.contains("Default"))
        );
    }
}

#[test]
fn history_type_has_one_hidden_slot_for_each_composite_state_with_history() {
    let file = generate_with("initial = State::Idle", HISTORY_COMPOSITES);
    let history = struct_named(&file, "History").expect("the output has the type `History`");

    assert_eq!(
        history
            .attrs
            .iter()
            .map(|attribute| attribute.to_token_stream().to_string())
            .collect::<Vec<_>>(),
        ["# [doc (hidden)]"]
    );
    assert_eq!(history.vis.to_token_stream().to_string(), "pub");
    assert_eq!(
        history
            .fields
            .iter()
            .map(|field| (
                field
                    .ident
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                field.ty.to_token_stream().to_string(),
                field.vis.to_token_stream().to_string(),
            ))
            .collect::<Vec<_>>(),
        ["slot_0", "slot_1"].map(|name| (
            name.to_owned(),
            ":: core :: option :: Option < State >".to_owned(),
            String::new()
        ))
    );
    assert_eq!(history_type(&file), "History");
}

#[test]
fn history_type_has_the_visibility_of_the_key() {
    let file = generate_with(
        "initial = State::Idle, visibility = pub(crate)",
        HISTORY_COMPOSITES,
    );
    let history = struct_named(&file, "History").expect("the output has the type `History`");

    assert_eq!(history.vis.to_token_stream().to_string(), "pub (crate)");
}

#[test]
fn history_type_starts_with_empty_slots_without_a_bound_on_its_parameters() {
    let file = generate_with("initial = State::Idle", HISTORY_COMPOSITES);
    let default = impl_of(&file, ":: core :: default :: Default");
    let expected = quote::quote! {
        {
            Self {
                slot_0: ::core::option::Option::None,
                slot_1: ::core::option::Option::None,
            }
        }
    };

    assert_eq!(default.self_ty.to_token_stream().to_string(), "History");
    assert_eq!(
        function_bodies(default),
        [("default".to_owned(), expected.to_string())]
    );
}

#[test]
fn history_type_formats_each_slot_if_the_key_derive_lists_debug() {
    let file = generate_with("initial = State::Idle, derive(Debug)", HISTORY_COMPOSITES);
    let debug = impl_of(&file, ":: core :: fmt :: Debug");
    let expected = quote::quote! {
        {
            formatter
                .debug_struct("History")
                .field("slot_0", &self.slot_0)
                .field("slot_1", &self.slot_1)
                .finish()
        }
    };

    assert_eq!(debug.self_ty.to_token_stream().to_string(), "History");
    assert_eq!(
        debug.generics.where_clause.to_token_stream().to_string(),
        "where State : :: core :: fmt :: Debug"
    );
    assert_eq!(
        function_bodies(debug),
        [("fmt".to_owned(), expected.to_string())]
    );
}

#[test]
fn history_type_debug_impl_adds_its_bound_to_the_where_clause_of_the_state_type() {
    let file = generate_with(
        "initial = State::Idle, derive(::core::fmt::Debug)",
        "impl<'a, T: Clone, U> Lamp<'a, T, U> where T: Copy, U: Default {
            #[state]
            fn idle(event: &Input, items: &mut Vec<T>) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Idle, history = deep)]
            fn outer(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let debug = impl_of(&file, ":: core :: fmt :: Debug");

    assert_eq!(
        debug.generics.to_token_stream().to_string(),
        "< T : Clone >"
    );
    assert_eq!(
        debug.generics.where_clause.to_token_stream().to_string(),
        "where T : Copy , State < T > : :: core :: fmt :: Debug"
    );
    assert_eq!(debug.self_ty.to_token_stream().to_string(), "History < T >");
}

#[test]
fn history_type_has_no_debug_impl_unless_the_key_derive_lists_debug() {
    for key in [
        "initial = State::Idle",
        "initial = State::Idle, derive(Clone)",
    ] {
        let file = generate_with(key, HISTORY_COMPOSITES);

        assert!(
            trait_impls(&file)
                .iter()
                .all(|(path, _)| !path.contains("Debug")),
            "{key}"
        );
    }
}

#[test]
fn history_store_records_a_copy_of_the_state_and_reads_the_slot_of_the_composite_state() {
    let file = generate_with("initial = State::Idle", HISTORY_COMPOSITES);
    let store = impl_of(&file, ":: sotu :: __private :: HistoryStore < Lamp >");
    let expected_record = quote::quote! {
        {
            match composite {
                CompositeState::Outer => {
                    self.slot_0 = ::core::option::Option::Some(
                        ::core::clone::Clone::clone(state)
                    );
                }
                CompositeState::Inner => {
                    self.slot_1 = ::core::option::Option::Some(
                        ::core::clone::Clone::clone(state)
                    );
                }
                _ => {}
            }
        }
    };
    let expected_get = quote::quote! {
        {
            match composite {
                CompositeState::Outer => ::core::option::Option::as_ref(&self.slot_0),
                CompositeState::Inner => ::core::option::Option::as_ref(&self.slot_1),
                _ => ::core::option::Option::None,
            }
        }
    };
    let expected_copy = quote::quote! {
        {
            match composite {
                CompositeState::Outer => ::core::clone::Clone::clone(&self.slot_0),
                CompositeState::Inner => ::core::clone::Clone::clone(&self.slot_1),
                _ => ::core::option::Option::None,
            }
        }
    };
    let expected_take = quote::quote! {
        {
            match composite {
                CompositeState::Outer => ::core::option::Option::take(&mut self.slot_0),
                CompositeState::Inner => ::core::option::Option::take(&mut self.slot_1),
                _ => ::core::option::Option::None,
            }
        }
    };

    assert_eq!(store.self_ty.to_token_stream().to_string(), "History");
    assert_eq!(
        function_bodies(store),
        [
            ("record".to_owned(), expected_record.to_string()),
            ("get".to_owned(), expected_get.to_string()),
            ("copy".to_owned(), expected_copy.to_string()),
            ("take".to_owned(), expected_take.to_string()),
        ]
    );
}

#[test]
fn history_store_has_no_fallback_arm_if_every_composite_state_has_a_slot() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Lamp {
            #[state] fn idle(event: &Input) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Idle, history = deep)]
            fn only(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let store = impl_of(&file, ":: sotu :: __private :: HistoryStore < Lamp >");
    let expected_bodies = [
        (
            "get",
            quote::quote! {
                { match composite { CompositeState::Only => ::core::option::Option::as_ref(&self.slot_0), } }
            },
        ),
        (
            "copy",
            quote::quote! {
                { match composite { CompositeState::Only => ::core::clone::Clone::clone(&self.slot_0), } }
            },
        ),
        (
            "take",
            quote::quote! {
                { match composite { CompositeState::Only => ::core::option::Option::take(&mut self.slot_0), } }
            },
        ),
    ];

    for (function, expected) in expected_bodies {
        assert_eq!(
            function_bodies(store)
                .iter()
                .find(|(name, _)| name == function)
                .map(|(_, body)| body.as_str()),
            Some(expected.to_string().as_str()),
            "{function}"
        );
    }
    assert!(!body_text(store, "record").contains("_ =>"));
}

/// Returns the text of the body of the method `name` of `block`.
fn body_text(block: &ItemImpl, name: &str) -> String {
    function_bodies(block)
        .into_iter()
        .find(|(function, _)| function == name)
        .map(|(_, body)| body)
        .unwrap_or_else(|| panic!("the impl has no method `{name}`"))
}

#[test]
fn history_items_use_the_generics_that_the_state_type_declares() {
    let file = generate_with(
        "initial = State::Idle",
        "impl<'a, T: Clone, U> Lamp<'a, T, U> where T: Copy, U: Default {
            #[state]
            fn idle(event: &Input, items: &mut Vec<T>) -> Outcome<Self> { Handled }
            #[composite_state(initial = State::Idle, history = deep)]
            fn outer(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let history = struct_named(&file, "History").expect("the output has the type `History`");

    assert_eq!(
        history.generics.to_token_stream().to_string(),
        "< T : Clone >"
    );
    assert_eq!(
        history.generics.where_clause.to_token_stream().to_string(),
        "where T : Copy"
    );
    assert_eq!(
        history
            .fields
            .iter()
            .map(|field| field.ty.to_token_stream().to_string())
            .collect::<Vec<_>>(),
        [":: core :: option :: Option < State < T > >"]
    );
    assert_eq!(history_type(&file), "History < T >");

    let store = impl_of(
        &file,
        ":: sotu :: __private :: HistoryStore < Lamp < 'a , T , U > >",
    );

    assert_eq!(store.self_ty.to_token_stream().to_string(), "History < T >");
    assert_eq!(
        impl_of(&file, ":: core :: default :: Default")
            .self_ty
            .to_token_stream()
            .to_string(),
        "History < T >"
    );
}

// MARK: Clone derive

/// Returns the text of the derive attributes of the type `State`.
fn state_derives(attribute: &str, with_history: bool) -> Vec<String> {
    let history = if with_history { ", history = deep" } else { "" };
    let file = generate_with(
        &format!("initial = State::Idle{attribute}"),
        &format!(
            "impl Lamp {{
                #[state] fn idle(event: &Input) -> Outcome<Self> {{ Handled }}
                #[composite_state(initial = State::Idle{history})]
                fn outer(event: &Input) -> Outcome<Self> {{ Handled }}
            }}"
        ),
    );

    state_attributes(&file).0
}

#[test]
fn state_type_derives_clone_once_in_a_machine_with_history() {
    let clone = "# [derive (:: core :: clone :: Clone)]".to_owned();
    let debug = "# [derive (Debug)]".to_owned();

    assert_eq!(state_derives("", true), std::slice::from_ref(&clone));
    assert_eq!(
        state_derives(", derive(Debug)", true),
        [clone, debug.clone()]
    );
    assert_eq!(state_derives(", derive(Debug)", false), [debug]);
    assert_eq!(state_derives("", false), Vec::<String>::new());
}

#[test]
fn state_type_does_not_derive_clone_again_if_the_key_derive_lists_it() {
    for listed in [
        "Clone",
        "clone::Clone",
        "core::clone::Clone",
        "::core::clone::Clone",
        "std::clone::Clone",
        "::std::clone::Clone",
    ] {
        assert_eq!(
            state_derives(&format!(", derive(Debug, {listed})"), true),
            [format!(
                "# [derive (Debug , {})]",
                listed.replace("::", " :: ").trim()
            )],
            "{listed}"
        );
    }
}

#[test]
fn state_type_derives_clone_if_the_key_derive_lists_another_trait_of_that_name() {
    assert_eq!(
        state_derives(", derive(other::Clone)", true),
        [
            "# [derive (:: core :: clone :: Clone)]".to_owned(),
            "# [derive (other :: Clone)]".to_owned()
        ]
    );
}

// MARK: Submachine states

const SUBMACHINE: &str = "impl Washer {
    #[composite_state(initial = State::Idle)]
    fn cycle(event: &Input) -> Outcome<Self> { Handled }

    #[state(parent = cycle)]
    fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[submachine_state(parent = cycle, machine = door::Door, field = front)]
    fn loading(event: &Input) -> Outcome<Self> { Handled }

    #[submachine_state(machine = door::Door, field = rear)]
    fn unloading(event: &Input) -> Outcome<Self> { Handled }
}";

/// Returns the inherent impl blocks of the output, which the block of the user
/// comes first among.
fn inherent_impls(file: &File) -> Vec<&ItemImpl> {
    file.items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item) if item.trait_.is_none() => Some(item),
            _ => None,
        })
        .collect()
}

#[test]
fn submachine_state_is_a_unit_variant() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let state = enum_named(&file, "State").expect("the output has the `State` type");

    assert_eq!(
        state
            .variants
            .iter()
            .map(|variant| (
                variant.ident.to_string(),
                variant.fields.to_token_stream().to_string()
            ))
            .collect::<Vec<_>>(),
        [
            ("Idle".to_owned(), String::new()),
            ("Loading".to_owned(), String::new()),
            ("Unloading".to_owned(), String::new()),
        ]
    );
}

#[test]
fn state_structure_answers_the_kind_submachine_for_each_submachine_state() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let structure = impl_of(&file, ":: sotu :: __private :: StateNode < Washer >");

    assert_eq!(
        function_bodies(structure),
        [
            (
                "parent".to_owned(),
                "{ match self { State :: Idle => \
                 :: core :: option :: Option :: Some (CompositeState :: Cycle) , \
                 State :: Loading => \
                 :: core :: option :: Option :: Some (CompositeState :: Cycle) , \
                 _ => :: core :: option :: Option :: None , } }"
                    .to_owned()
            ),
            (
                "kind".to_owned(),
                "{ match self { \
                 State :: Loading => :: sotu :: __private :: StateKind :: Submachine , \
                 State :: Unloading => :: sotu :: __private :: StateKind :: Submachine , \
                 _ => :: sotu :: __private :: StateKind :: Simple , } }"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn state_event_calls_the_handler_of_a_submachine_state_like_the_one_of_a_simple_state() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let behavior = impl_of(&file, ":: sotu :: __private :: blocking :: Behavior");
    let body = body_text(behavior, "state_event");

    assert!(body.contains("State :: Loading => :: core :: result :: Result :: Ok"));
    assert!(body.contains("State :: Unloading => :: core :: result :: Result :: Ok"));
}

#[test]
fn submachine_entry_type_has_one_hidden_variant_for_each_submachine_state() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let entry = enum_named(&file, "SubmachineEntry").expect("the output has the entry type");
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");
    let associated = machine
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Type(item) if item.ident == "SubmachineEntry" => {
                Some(item.ty.to_token_stream().to_string())
            }
            _ => None,
        })
        .expect("the impl of `Machine` has the type `SubmachineEntry`");

    assert_eq!(
        entry
            .attrs
            .iter()
            .map(|attribute| attribute.to_token_stream().to_string())
            .collect::<Vec<_>>(),
        ["# [doc (hidden)]"]
    );
    assert_eq!(entry.vis.to_token_stream().to_string(), "pub");
    assert_eq!(
        entry
            .variants
            .iter()
            .map(|variant| (
                variant.ident.to_string(),
                variant.fields.to_token_stream().to_string()
            ))
            .collect::<Vec<_>>(),
        ["Loading", "Unloading"].map(|name| (
            name.to_owned(),
            "(:: core :: option :: Option < < door :: Door as \
             :: sotu :: __private :: Machine > :: EntryPoint >)"
                .to_owned()
        ))
    );
    assert_eq!(associated, "SubmachineEntry");
}

#[test]
fn machine_without_submachine_states_has_no_entry_type_and_names_never() {
    for source in [FLAT, HIERARCHY] {
        let file = generate_with("initial = State::Idle", source);
        let machine = impl_of(&file, ":: sotu :: __private :: Machine");

        assert!(enum_named(&file, "SubmachineEntry").is_none());
        assert!(machine.items.iter().any(|item| matches!(
            item,
            ImplItem::Type(item)
                if item.ident == "SubmachineEntry"
                    && item.ty.to_token_stream().to_string() == ":: sotu :: __private :: Never"
        )));
        assert!(
            methods_of(&file, ":: sotu :: __private :: Machine")
                .iter()
                .all(|method| method.sig.ident != "submachine_parent")
        );
    }
}

#[test]
fn submachine_parent_answers_the_composite_state_of_each_state_in_one() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        body_text(machine, "submachine_parent"),
        "{ match * entry { \
         SubmachineEntry :: Loading (_) => \
         :: core :: option :: Option :: Some (CompositeState :: Cycle) , \
         _ => :: core :: option :: Option :: None , } }"
    );
}

#[test]
fn machine_with_submachine_states_only_in_the_top_region_keeps_the_default_parent_method() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );

    assert!(enum_named(&file, "SubmachineEntry").is_some());
    assert!(
        methods_of(&file, ":: sotu :: __private :: Machine")
            .iter()
            .all(|method| method.sig.ident != "submachine_parent")
    );
}

#[test]
fn state_has_two_functions_for_each_submachine_state_that_return_its_entries() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let constructors = inherent_impls(&file)
        .into_iter()
        .find(|block| block.self_ty.to_token_stream().to_string() == "State")
        .expect("the output has an inherent impl of `State`");
    let by_default = |variant: &str| {
        format!(
            "{{ :: sotu :: __private :: Target :: submachine \
             (SubmachineEntry :: {variant} (:: core :: option :: Option :: None) ,) }}"
        )
    };
    let through = |variant: &str| {
        format!(
            "{{ :: sotu :: __private :: Target :: submachine \
             (SubmachineEntry :: {variant} (:: core :: option :: Option :: Some (entry_point)) ,) }}"
        )
    };

    assert_eq!(
        function_bodies(constructors),
        [
            ("loading".to_owned(), by_default("Loading")),
            ("loading_via".to_owned(), through("Loading")),
            ("unloading".to_owned(), by_default("Unloading")),
            ("unloading_via".to_owned(), through("Unloading")),
        ]
    );
    assert!(constructors.items.iter().all(|item| matches!(
        item,
        ImplItem::Fn(item)
            if item.vis.to_token_stream().to_string() == "pub"
                && item.sig.output.to_token_stream().to_string()
                    == "-> :: sotu :: __private :: Target < Washer >"
                && item.attrs.iter().any(|attribute| attribute.path().is_ident("doc"))
    )));
}

#[test]
fn function_with_the_suffix_via_takes_the_entry_point_of_the_child_by_value() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let constructors = inherent_impls(&file)
        .into_iter()
        .find(|block| block.self_ty.to_token_stream().to_string() == "State")
        .expect("the output has an inherent impl of `State`");
    let parameters: Vec<_> = constructors
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident.to_string().ends_with("_via") => Some((
                item.sig.ident.to_string(),
                item.sig
                    .inputs
                    .iter()
                    .map(|input| input.to_token_stream().to_string())
                    .collect::<Vec<_>>(),
            )),
            _ => None,
        })
        .collect();
    let entry_point =
        "entry_point : < door :: Door as :: sotu :: __private :: Machine > :: EntryPoint";

    assert_eq!(
        parameters,
        [
            ("loading_via".to_owned(), vec![entry_point.to_owned()]),
            ("unloading_via".to_owned(), vec![entry_point.to_owned()]),
        ]
    );
    assert!(constructors.items.iter().all(|item| match item {
        ImplItem::Fn(item) if item.sig.ident.to_string().ends_with("_via") => {
            item.attrs.iter().any(|attribute| {
                attribute
                    .to_token_stream()
                    .to_string()
                    .starts_with("# [allow (dead_code")
            })
        }
        _ => true,
    }));
}

#[test]
fn function_with_the_suffix_via_of_a_raw_function_name_has_no_prefix() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = front)]
            fn r#type(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let constructors = inherent_impls(&file)
        .into_iter()
        .find(|block| block.self_ty.to_token_stream().to_string() == "State")
        .expect("the output has an inherent impl of `State`");

    assert_eq!(
        function_bodies(constructors)
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>(),
        ["r#type", "type_via"]
    );
}

#[test]
fn history_type_has_a_slot_for_each_composite_state_and_none_for_the_child_of_a_submachine_state() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[composite_state(initial = State::Idle, history = shallow)]
            fn cycle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(parent = cycle, machine = door::Door, field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let history = struct_named(&file, "History").expect("the output has the type `History`");

    assert_eq!(
        history
            .fields
            .iter()
            .filter_map(|field| field.ident.as_ref().map(ToString::to_string))
            .collect::<Vec<_>>(),
        ["slot_0"]
    );
    assert_eq!(
        state_attributes(&file).0,
        ["# [derive (:: core :: clone :: Clone)]"]
    );
}

#[test]
fn submachine_state_without_a_child_keeps_only_its_variant() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let state = enum_named(&file, "State").expect("the output has the `State` type");
    let loading = state
        .variants
        .iter()
        .find(|variant| variant.ident == "Loading")
        .expect("the type has the variant");

    assert_eq!(loading.fields.to_token_stream().to_string(), "");
    assert!(enum_named(&file, "SubmachineEntry").is_none());
    assert!(struct_named(&file, "History").is_none());
    assert_eq!(history_type(&file), "()");
}

#[test]
fn submachine_enter_has_an_arm_for_each_entrance_of_each_state() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let behavior = impl_of(&file, ":: sotu :: __private :: blocking :: Behavior");
    let entrance = ":: sotu :: __private :: submachine :: Entrance";
    let enter = |variant: &str| {
        let call = |operation: &str| {
            format!(
                ":: sotu :: __private :: submachine :: blocking :: {operation} \
                 :: < {variant}Binding , _ >"
            )
        };
        let (by_default, restored) = (call("enter"), call("restore"));

        format!(
            "{entrance} :: State (State :: {variant}) => \
             {by_default} (self , State :: {variant} , \
             :: core :: option :: Option :: None , context) , \
             {entrance} :: Entry (SubmachineEntry :: {variant} (entry_point)) => \
             {by_default} (self , State :: {variant} , entry_point , context) , \
             {entrance} :: Restored (State :: {variant}) => \
             {restored} (self , State :: {variant} , context) ,"
        )
    };

    assert_eq!(
        body_text(behavior, "submachine_enter"),
        format!(
            "{{ match entrance {{ {} {} {entrance} :: State (state) \
             | {entrance} :: Restored (state) => \
             :: core :: result :: Result :: Ok \
             (:: sotu :: __private :: submachine :: Entered :: State (state)) , }} }}",
            enter("Loading"),
            enter("Unloading"),
        )
    );
}

#[test]
fn submachine_enter_has_no_fallback_arm_if_every_state_is_a_submachine_state() {
    let file = generate_with(
        "initial = State::Loading(door::State::Closed)",
        "impl Washer {
            #[submachine_state(machine = door::Door, field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let behavior = impl_of(&file, ":: sotu :: __private :: blocking :: Behavior");

    assert!(!body_text(behavior, "submachine_enter").contains("(state)"));
}

// MARK: Fields

#[test]
fn binding_names_the_field_the_event_map_and_the_context_of_its_state() {
    // Only `unloading` has the keys `events` and `context`.
    let source = SUBMACHINE
        .replace(
            "field = rear)]",
            "field = rear, events = door::Map, context = rear_context)]",
        )
        .replace(
            "fn unloading(event: &Input) -> Outcome<Self> { Handled }",
            "fn unloading(event: &Input) -> Outcome<Self> { Handled }
             fn rear_context(context: &mut Log) -> &mut Log { context }",
        );
    let file = generate_with("initial = State::Idle", &source);
    let binding = binding_of(&file, "Loading");
    let signature = |name: &str| {
        binding
            .items
            .iter()
            .find_map(|item| match item {
                ImplItem::Fn(item) if item.sig.ident == name => {
                    Some(item.sig.to_token_stream().to_string())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("the binding has no function `{name}`"))
    };
    let submachine = ":: sotu :: __private :: Submachine < door :: Door >";

    assert_eq!(
        signature("submachine"),
        format!("fn submachine (parent : & Washer) -> & {submachine}")
    );
    assert_eq!(
        signature("submachine_mut"),
        format!("fn submachine_mut (parent : & mut Washer) -> & mut {submachine}")
    );
    assert_eq!(body_text(binding, "submachine"), "{ & parent . front }");
    assert_eq!(
        body_text(binding, "submachine_mut"),
        "{ & mut parent . front }"
    );
    assert_eq!(
        body_text(binding_of(&file, "Unloading"), "submachine_mut"),
        "{ & mut parent . rear }"
    );

    let events = |variant: &str| {
        binding_of(&file, variant)
            .items
            .iter()
            .find_map(|item| match item {
                ImplItem::Type(item) if item.ident == "Events" => {
                    Some(item.ty.to_token_stream().to_string())
                }
                _ => None,
            })
            .expect("the binding has the type `Events`")
    };

    assert_eq!(events("Loading"), ":: sotu :: __private :: Probe");
    assert_eq!(events("Unloading"), "door :: Map");
    assert_eq!(body_text(binding, "context"), "{ context }");
    assert_eq!(
        body_text(binding_of(&file, "Unloading"), "context"),
        "{ < Washer > :: rear_context (context) }"
    );
}

#[test]
fn binding_has_no_function_that_reaches_the_history_of_the_child() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let names: Vec<String> = binding_of(&file, "Loading")
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) => Some(item.sig.ident.to_string()),
            _ => None,
        })
        .collect();

    assert!(
        !names
            .iter()
            .any(|name| name == "history" || name == "machine")
    );
}

#[test]
fn reset_submachines_resets_the_field_of_each_submachine_state_in_source_order() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        body_text(machine, "reset_submachines"),
        "{ :: sotu :: __private :: Submachine :: reset (& mut self . front) ; \
         :: sotu :: __private :: Submachine :: reset (& mut self . rear) ; }"
    );
}

// sotu[verify submachine.encapsulation]
#[test]
fn discard_submachine_discards_the_field_of_the_given_submachine_state() {
    let file = generate_with("initial = State::Idle", SUBMACHINE);
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        body_text(machine, "discard_submachine"),
        "{ match state { \
         State :: Loading => :: sotu :: __private :: Submachine :: discard (& mut self . front) , \
         State :: Unloading => :: sotu :: __private :: Submachine :: discard (& mut self . rear) , \
         _ => :: core :: debug_assert ! (false , \
         \"only a submachine state has a submachine to discard\") , } }"
    );
}

#[test]
fn discard_submachine_has_no_fallback_arm_if_every_state_is_a_submachine_state() {
    let file = generate_with(
        "initial = State::Loading",
        "impl Washer {
            #[submachine_state(machine = door::Door, field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let machine = impl_of(&file, ":: sotu :: __private :: Machine");

    assert_eq!(
        body_text(machine, "discard_submachine"),
        "{ match state { \
         State :: Loading => :: sotu :: __private :: Submachine :: discard (& mut self . front) , } }"
    );
}

#[test]
fn machine_without_submachine_states_keeps_the_default_discard_of_submachines() {
    for source in [FLAT, HIERARCHY] {
        let file = generate_with("initial = State::Idle", source);

        assert!(
            methods_of(&file, ":: sotu :: __private :: Machine")
                .iter()
                .all(|method| method.sig.ident != "discard_submachine")
        );
    }
}

#[test]
fn machine_without_submachine_states_keeps_the_default_reset_of_submachines() {
    for source in [FLAT, HIERARCHY] {
        let file = generate_with("initial = State::Idle", source);

        assert!(
            methods_of(&file, ":: sotu :: __private :: Machine")
                .iter()
                .all(|method| method.sig.ident != "reset_submachines")
        );
    }
}

// MARK: Continuations

const CONTINUING: &str = "impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> { Handled }

    #[submachine_state(machine = door::Door, field = front, exit_point = land)]
    fn loading(event: &Input) -> Outcome<Self> { Handled }

    #[submachine_state(machine = door::Door, field = rear)]
    fn unloading(event: &Input) -> Outcome<Self> { Handled }

    fn land(point: door::Exit) -> Target<Self> { Target::terminate() }
}";

const BINDING: &str = ":: sotu :: __private :: submachine :: blocking :: Binding < Washer >";

/// Returns the impl of `Binding` for the unit type of the submachine state
/// `variant`.
fn binding_of<'a>(file: &'a File, variant: &str) -> &'a ItemImpl {
    let name = format!("{variant}Binding");

    trait_impls(file)
        .into_iter()
        .find(|(path, item)| path == BINDING && item.self_ty.to_token_stream().to_string() == name)
        .map(|(_, item)| item)
        .unwrap_or_else(|| panic!("the output has no binding for `{variant}`"))
}

#[test]
fn continuation_is_one_plain_call_that_maps_the_exit_point_of_the_child_to_a_target() {
    let file = generate_with("initial = State::Idle", CONTINUING);
    let binding = binding_of(&file, "Loading");
    let exit_point = binding
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "exit_point" => Some(item),
            _ => None,
        })
        .expect("the binding has the function `exit_point`");

    assert_eq!(
        exit_point.sig.to_token_stream().to_string(),
        "fn exit_point (exit_point : \
         < door :: Door as :: sotu :: __private :: Machine > :: ExitPoint) \
         -> :: sotu :: __private :: Target < Washer >"
    );
    assert_eq!(
        exit_point.block.to_token_stream().to_string(),
        "{ < Washer > :: land (exit_point) }"
    );
}

#[test]
fn exit_of_the_submachine_state_calls_the_operation_for_the_state() {
    let file = generate_with("initial = State::Idle", CONTINUING);
    let behavior = impl_of(&file, ":: sotu :: __private :: blocking :: Behavior");
    let exit = ":: sotu :: __private :: submachine :: blocking :: exit :: < ";

    assert_eq!(
        body_text(behavior, "submachine_exit"),
        format!(
            "{{ match state {{ \
             State :: Loading => {exit}LoadingBinding , _ > (self , context) , \
             State :: Unloading => {exit}UnloadingBinding , _ > (self , context) , \
             _ => :: core :: result :: Result :: Ok (()) , }} }}"
        )
    );
}

#[test]
fn state_without_a_continuation_requires_that_its_child_has_no_exit_points() {
    let file = generate_with("initial = State::Idle", CONTINUING);
    let bound = |variant: &str| {
        binding_of(&file, variant)
            .generics
            .where_clause
            .as_ref()
            .map(|clause| clause.to_token_stream().to_string())
    };

    assert_eq!(bound("Loading"), None);
    assert_eq!(
        bound("Unloading").as_deref(),
        Some(
            "where < door :: Door as :: sotu :: __private :: Machine > :: ExitPoint : \
             :: sotu :: __private :: submachine :: WithoutExitPoints"
        )
    );
}

#[test]
fn bound_of_the_exit_points_keeps_the_predicates_of_the_block() {
    let file = generate_with(
        "initial = State::Idle",
        "impl<T> Washer<T> where T: Copy {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = front)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }
        }",
    );
    let binding = trait_impls(&file)
        .into_iter()
        .find(|(path, _)| path.contains("Binding"))
        .map(|(_, item)| item)
        .expect("the output has a binding");

    assert_eq!(
        binding
            .generics
            .where_clause
            .as_ref()
            .map(|clause| clause.to_token_stream().to_string())
            .as_deref(),
        Some(
            "where T : Copy , < door :: Door as :: sotu :: __private :: Machine > :: ExitPoint : \
             :: sotu :: __private :: submachine :: WithoutExitPoints"
        )
    );
}

#[test]
fn functions_of_a_binding_that_the_analysis_rejected_never_return() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(
                machine = door::Door,
                field = front,
                context = absent,
                exit_point = land,
            )]
            fn loading(event: &Input) -> Outcome<Self> { Handled }

            fn land(&self, point: door::Exit) -> Target<Self> { Target::terminate() }
        }",
    );

    for function in ["exit_point", "context"] {
        assert_eq!(
            body_text(binding_of(&file, "Loading"), function),
            "{ loop { } }",
            "{function}"
        );
    }
}

#[test]
fn continuation_of_an_awaitable_parent_is_a_plain_function() {
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            async fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = front, exit_point = land)]
            fn loading(event: &Input) -> Outcome<Self> { Handled }

            fn land(point: door::Exit) -> Target<Self> { Target::terminate() }
        }",
    );
    let binding = trait_impls(&file)
        .into_iter()
        .find(|(path, _)| path.contains("awaitable :: Binding"))
        .map(|(_, item)| item)
        .expect("the output has an awaitable binding");
    let exit_point = binding
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "exit_point" => Some(item),
            _ => None,
        })
        .expect("the binding has the function `exit_point`");

    assert!(exit_point.sig.asyncness.is_none());
    assert_eq!(
        exit_point.block.to_token_stream().to_string(),
        "{ < Washer > :: land (exit_point) }"
    );
}

// MARK: Behaviors

/// Returns the functions `entry` and `exit` of an impl of `Binding` as the
/// attributes and the signature of each, and its body, in the order of the impl.
fn entry_and_exit_functions(binding: &ItemImpl) -> Vec<(String, String)> {
    binding
        .items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Fn(item) if item.sig.ident == "entry" || item.sig.ident == "exit" => {
                let attributes = item
                    .attrs
                    .iter()
                    .map(|attribute| attribute.to_token_stream());
                let signature = item.sig.to_token_stream();

                Some((
                    quote::quote!(#(#attributes)* #signature).to_string(),
                    item.block.to_token_stream().to_string(),
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn binding_has_an_entry_and_an_exit_function_for_each_key_that_the_state_names() {
    let file = generate_with(
        "initial = State::Idle, error = Fault, context = log: Log<'ctx, 'data>",
        "impl Washer {
            #[state]
            fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(
                machine = door::Door, field = front, entry = lock, exit = unlock
            )]
            fn loading(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = rear, exit = release)]
            fn unloading(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(machine = door::Door, field = side)]
            fn draining(event: &Input) -> Outcome<Self> { Handled }

            fn lock(&mut self, log: &mut Log<'ctx, 'data>) {}
            fn unlock() -> Result<(), Fault> { Ok(()) }
            fn release(&mut self) {}
        }",
    );

    let result = ":: core :: result :: Result < () , Fault >";

    assert_eq!(
        entry_and_exit_functions(binding_of(&file, "Loading")),
        [
            (
                format!(
                    "fn entry (parent : & mut Washer , context : & mut Log < '_ , '_ > ,) -> {result}"
                ),
                "{ :: core :: result :: Result :: Ok (< Washer > :: lock (parent , context)) }"
                    .to_owned()
            ),
            (
                format!(
                    "fn exit (_parent : & mut Washer , _context : & mut Log < '_ , '_ > ,) -> {result}"
                ),
                "{ :: core :: result :: Result :: Ok (< Washer > :: unlock () ?) }".to_owned()
            ),
        ]
    );
    assert_eq!(
        entry_and_exit_functions(binding_of(&file, "Unloading")),
        [(
            format!(
                "fn exit (parent : & mut Washer , _context : & mut Log < '_ , '_ > ,) -> {result}"
            ),
            "{ :: core :: result :: Result :: Ok (< Washer > :: release (parent)) }".to_owned()
        )]
    );
    assert_eq!(entry_and_exit_functions(binding_of(&file, "Draining")), []);

    // An awaitable parent has asynchronous functions that take the lifetimes of
    // its context.
    let file = generate_with(
        "initial = State::Idle",
        "impl Washer {
            #[state]
            async fn idle(event: &Input) -> Outcome<Self> { Handled }

            #[submachine_state(
                machine = door::Door, field = front, entry = lock, exit = unlock
            )]
            fn loading(event: &Input) -> Outcome<Self> { Handled }

            async fn lock(&mut self) {}
            fn unlock(context: &mut ()) {}
        }",
    );
    let binding = trait_impls(&file)
        .into_iter()
        .find(|(path, _)| path.contains("awaitable :: Binding"))
        .map(|(_, item)| item)
        .expect("the output has an awaitable binding");
    let context =
        "& mut < Washer as :: sotu :: __private :: Machine > :: Context < 'ctx , 'data > ,";
    let signature = |name: &str, parent: &str, context_name: &str| {
        format!(
            "# [allow (clippy :: unused_async)] async fn {name} < 'ctx , 'data : 'ctx > \
             ({parent} : & mut Washer , {context_name} : {context}) \
             -> :: core :: result :: Result < () , :: sotu :: __private :: Never >"
        )
    };

    assert_eq!(
        entry_and_exit_functions(binding),
        [
            (
                signature("entry", "parent", "_context"),
                "{ :: core :: result :: Result :: Ok (< Washer > :: lock (parent) . await) }"
                    .to_owned()
            ),
            (
                signature("exit", "_parent", "context"),
                "{ :: core :: result :: Result :: Ok (< Washer > :: unlock (context)) }".to_owned()
            ),
        ]
    );
}
