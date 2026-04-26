//! The implementation of `#[state_machine]` and `#[state]`.
//!
//! `#[state_machine]` runs the stages in order, and the result of each stage
//! is the only input of the next stage. The expansion is always the `impl`
//! block, with its attributes of this crate removed, followed by one
//! `compile_error!` for each error. Because the block stays, an error in the
//! attributes does not hide the user's own functions from the compiler.

use proc_macro2::TokenStream;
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
