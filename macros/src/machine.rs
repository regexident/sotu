//! The implementation of `#[state_machine]` and of the attributes of its
//! functions.
//!
//! `#[state_machine]` runs the stages in order, and the result of each stage
//! is the only input of the next stage. The expansion is always the `impl`
//! block, with its attributes of this crate removed, followed by the items that
//! the generator can make and by one `compile_error!` for each error. Because
//! the block stays, an error in the attributes does not hide the user's own
//! functions from the compiler.

use proc_macro2::{Span, TokenStream};
use syn::Error;

use crate::analyze::analyze;
use crate::generate::generate;
use crate::parse::{Parsed, parse};

/// Expands `#[state_machine(attribute)]` on `item`.
pub(crate) fn expand(attribute: TokenStream, item: TokenStream) -> TokenStream {
    match parse(attribute, item) {
        Parsed::Impl(syntax) => {
            let analysis = analyze(*syntax);
            let mut tokens = generate(&analysis.model);

            tokens.extend(analysis.errors.into_iter().map(Error::into_compile_error));

            tokens
        }
        Parsed::Rejected { item, errors } => {
            let mut tokens = item;

            tokens.extend(errors.into_iter().map(Error::into_compile_error));

            tokens
        }
    }
}

/// Expands the attribute `name`, which is `state`, `composite_state`,
/// `submachine_state`, `final_state`, `choice`, `effect` or `entry_point`, on
/// `item` outside of a `#[state_machine]` block.
///
/// These attributes have no effect of their own. The `#[state_machine]` on the
/// enclosing `impl` block reads them and removes them, so the compiler reaches
/// this function only if the block has no `#[state_machine]`. The expansion
/// keeps the item, so that the one error is the only one that the compiler
/// reports.
pub(crate) fn expand_marker(name: &str, item: TokenStream) -> TokenStream {
    let mut tokens = item;

    tokens.extend(
        Error::new(
            Span::call_site(),
            format!(
                "The attribute `{name}` marks a function of an `impl` block that has \
                 `#[state_machine]`. Add `#[state_machine]` to the `impl` block, \
                 or remove this attribute."
            ),
        )
        .into_compile_error(),
    );

    tokens
}

#[cfg(test)]
mod tests;
