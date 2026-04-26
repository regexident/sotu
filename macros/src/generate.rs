//! The third stage of `#[state_machine]`: the machine model into tokens.
//!
//! The stage reads only the model that the analysis returns. It never reads an
//! attribute or the syntax tree of a function. The output has one function for
//! each generated item. It consists of types and trait impls with `match`
//! expressions, and it contains no closure and no generic helper function.

use proc_macro2::TokenStream;
use quote::quote;

use crate::analyze::Model;

/// Generates the `impl` block of the user and the items of the machine.
pub(crate) fn generate(model: &Model) -> TokenStream {
    let item = &model.item;
    let state_type = state_type(model);

    quote! {
        #item
        #state_type
    }
}

/// Generates the `State` type with one variant for each state.
fn state_type(model: &Model) -> TokenStream {
    let variants = model.states.iter().map(|state| &state.variant);

    quote! {
        pub enum State {
            #(#variants,)*
        }
    }
}

#[cfg(test)]
mod tests;
