//! Unit tests of the expansion of `#[state_machine]` and `#[state]`.

use quote::quote;
use syn::{File, Item};

use super::{expand, expand_marker};

#[test]
fn expansion_of_a_valid_block_is_the_block_and_the_items_of_the_machine() {
    let output = expand(
        quote!(initial = State::Off),
        quote! {
            impl Lamp {
                #[state]
                fn off(event: &Input) {}
            }
        },
    );
    let file: File = syn::parse2(output.clone()).expect("the expansion is a list of items");

    assert_eq!(
        file.items
            .iter()
            .map(|item| match item {
                Item::Impl(item) => item
                    .trait_
                    .as_ref()
                    .map_or_else(|| "impl".to_owned(), |(path, _)| quote!(#path).to_string()),
                Item::Enum(item) => item.ident.to_string(),
                _ => "other".to_owned(),
            })
            .collect::<Vec<_>>(),
        [
            "impl",
            "State",
            ":: core :: convert :: From < State >",
            ":: sotu :: __private :: StateNode < Lamp >",
            ":: sotu :: __private :: Machine",
            ":: sotu :: __private :: blocking :: Behavior",
            "impl",
        ]
    );
    assert!(!output.to_string().contains("compile_error"));
}

#[test]
fn expansion_keeps_the_block_and_the_items_and_adds_one_compile_error_for_each_error() {
    let output = expand(
        quote!(),
        quote! {
            impl Lamp {
                #[state = 1]
                fn off(event: &Input) {}
            }
        },
    );

    let start = quote! {
        impl Lamp { fn off(event: &Input) {} }
        #[allow(missing_docs)]
        pub enum State { Off, }
    };
    let end = quote! {
        ::core::compile_error! { "This attribute takes no value with `=`. Write `#[state]`." }
        ::core::compile_error! {
            "Missing `initial`. Add the key, as in `#[state_machine(initial = State::Name)]`."
        }
    };
    let text = output.to_string();

    assert!(text.starts_with(&start.to_string()), "{text}");
    assert!(text.ends_with(&end.to_string()), "{text}");
    assert!(text.contains("blocking :: Behavior for Lamp"), "{text}");
    assert_eq!(text.matches("compile_error").count(), 2);
}

#[test]
fn expansion_of_another_item_is_the_item_and_one_compile_error() {
    let output = expand(
        quote!(),
        quote!(
            struct Lamp;
        ),
    );

    let message = "Expected an inherent `impl` block. \
                   Apply `#[state_machine]` to an `impl` block without a trait.";
    let expected = quote! {
        struct Lamp;
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn state_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "state",
        quote!(
            fn off() {}
        ),
    );

    let message = "The attribute `state` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn off() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn composite_state_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "composite_state",
        quote!(
            fn outer() {}
        ),
    );

    let message = "The attribute `composite_state` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn outer() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn final_state_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "final_state",
        quote!(
            fn done() {}
        ),
    );

    let message = "The attribute `final_state` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn done() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn choice_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "choice",
        quote!(
            fn pick() {}
        ),
    );

    let message = "The attribute `choice` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn pick() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn effect_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "effect",
        quote!(
            fn apply() {}
        ),
    );

    let message = "The attribute `effect` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn apply() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn entry_point_attribute_outside_a_machine_keeps_the_function_and_adds_one_error() {
    let output = expand_marker(
        "entry_point",
        quote!(
            fn enter() {}
        ),
    );

    let message = "The attribute `entry_point` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn enter() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}
