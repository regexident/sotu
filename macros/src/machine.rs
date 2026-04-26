//! The implementation of `#[state_machine]` and `#[state]`.
//!
//! `#[state_machine]` runs the stages in order, and the result of each stage
//! is the only input of the next stage. The expansion is always the `impl`
//! block, with its attributes of this crate removed, followed by one
//! `compile_error!` for each error. Because the block stays, an error in the
//! attributes does not hide the user's own functions from the compiler.

use proc_macro2::{Span, TokenStream};
use quote::ToTokens;
use syn::Error;

use crate::parse::{Parsed, parse};

/// Expands `#[state_machine(attribute)]` on `item`.
pub(crate) fn expand(attribute: TokenStream, item: TokenStream) -> TokenStream {
    match parse(attribute, item) {
        Parsed::Impl(syntax) => {
            let mut tokens = syntax.item.into_token_stream();

            tokens.extend(syntax.errors.into_iter().map(Error::into_compile_error));

            tokens
        }
        Parsed::Rejected { item, errors } => {
            let mut tokens = item;

            tokens.extend(errors.into_iter().map(Error::into_compile_error));

            tokens
        }
    }
}

/// Expands `#[state]` on `item` outside of a `#[state_machine]` block.
///
/// The attribute has no effect of its own. The `#[state_machine]` on the
/// enclosing `impl` block reads it and removes it, so the compiler reaches
/// this function only if the block has no `#[state_machine]`. The expansion
/// keeps the item, so that the one error is the only one that the compiler
/// reports.
pub(crate) fn expand_state(item: TokenStream) -> TokenStream {
    let mut tokens = item;

    tokens.extend(
        Error::new(
            Span::call_site(),
            "The attribute `state` marks a function of an `impl` block that has \
             `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
             or remove this attribute.",
        )
        .into_compile_error(),
    );

    tokens
}

#[cfg(test)]
mod tests;
