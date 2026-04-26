//! Unit tests of the generation.
//!
//! The tests build a model from source text with the earlier stages and parse
//! the generated tokens as a source file, so that they assert on the items
//! and not on the spelling of the tokens.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{File, Item};

use super::generate;
use crate::analyze::analyze;
use crate::parse::{Parsed, parse};

fn generate_source(item: &str) -> File {
    let attribute = TokenStream::new();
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
