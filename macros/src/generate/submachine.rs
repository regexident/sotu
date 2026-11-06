//! The items of the submachine states.
//!
//! A submachine state runs a child machine. The state has a variant of `State`
//! that holds the configuration of the child.
//!
//! A submachine state without a child has no `machine` or no `field`. The
//! analysis reports it, and the generator writes only its variant of `State`.
//! The code of a machine that has no submachine state does not change.
//!
//! The tokens that name the child have the place of the value of the key
//! `machine`, so that the compiler reports a child that does not fit the parent
//! at this value.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::Ident;
use syn::spanned::Spanned;

use crate::analyze::{State, Submachine};

/// Returns the place of the value of the key `machine`.
fn place(child: &Submachine) -> Span {
    child.machine.span()
}

/// Returns the associated type `name` of the trait `Machine` for the child, as
/// `<Child as Machine>::name`.
fn child_type(child: &Submachine, name: &str) -> TokenStream {
    let machine = &child.machine;
    let name = Ident::new(name, place(child));

    quote_spanned!(place(child)=> <#machine as ::sotu::__private::Machine>::#name)
}

// MARK: State

/// Returns the fields of the variant of the submachine state `state` in the
/// type `State`: the configuration of the child, or `()` for a state without a
/// child.
///
/// The variant of a state without a child holds a placeholder, so that the
/// variant exists and the compiler reports no error that follows from the one
/// of the analysis.
pub(super) fn variant_fields(state: &State) -> TokenStream {
    match &state.submachine {
        Some(child) => {
            let configuration = child_type(child, "State");

            quote!((#configuration))
        }
        None => quote!((())),
    }
}

/// Returns the pattern of the variant of a submachine state in the type
/// `State`.
pub(super) fn variant_pattern(state: &State) -> TokenStream {
    let variant = &state.variant;

    quote!(State::#variant(_))
}
