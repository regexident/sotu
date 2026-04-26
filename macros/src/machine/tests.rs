//! Unit tests of the expansion of `#[state_machine]` and `#[state]`.

use quote::quote;

use super::{expand, expand_state};

#[test]
fn expansion_of_a_valid_block_is_the_block_without_the_state_attribute_and_the_state_type() {
    let output = expand(
        quote!(),
        quote! {
            impl Lamp {
                #[state]
                fn off() {}
            }
        },
    );

    let expected = quote! {
        impl Lamp { fn off() {} }
        pub enum State { Off, }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn expansion_keeps_the_block_and_adds_one_compile_error_for_each_error() {
    let output = expand(
        quote!(speed = 3),
        quote! {
            impl Lamp {
                #[state(depth = 1)]
                fn off() {}
            }
        },
    );

    let expected = quote! {
        impl Lamp { fn off() {} }
        pub enum State { Off, }
        ::core::compile_error! { "Unknown key `speed`. This attribute has no keys." }
        ::core::compile_error! { "Unknown key `depth`. This attribute has no keys." }
    };

    assert_eq!(output.to_string(), expected.to_string());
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
    let output = expand_state(quote!(
        fn off() {}
    ));

    let message = "The attribute `state` marks a function of an `impl` block that has \
                   `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                   or remove this attribute.";
    let expected = quote! {
        fn off() {}
        ::core::compile_error! { #message }
    };

    assert_eq!(output.to_string(), expected.to_string());
}
