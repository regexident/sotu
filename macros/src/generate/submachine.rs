//! The items of the submachine states.
//!
//! A submachine state runs a child machine. The state has a variant of `State`
//! that holds the configuration of the child. For each submachine state that
//! has a child, the generator writes these items:
//!
//! - a variant of the hidden enum `SubmachineEntry`, which names the state as
//!   the target of `Target::submachine`
//! - the function that returns such a target, as an associated function of
//!   `State`
//! - a field of the hidden type `History` that holds the history of the child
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

use super::{parameter, parent_body, state_path};
use crate::analyze::{Model, State, Submachine};

/// A submachine state that has a child, with its number among them.
pub(super) struct Bound<'model> {
    pub(super) state: &'model State,
    pub(super) child: &'model Submachine,

    /// The position of the state among the submachine states that have a child.
    pub(super) number: usize,
}

/// Returns the submachine states that have a child, in source order.
pub(super) fn bound(model: &Model) -> Vec<Bound<'_>> {
    model
        .states
        .iter()
        .filter_map(|state| state.submachine.as_ref().map(|child| (state, child)))
        .enumerate()
        .map(|(number, (state, child))| Bound {
            state,
            child,
            number,
        })
        .collect()
}

/// Returns whether the machine has a submachine state with a child.
pub(super) fn any(model: &Model) -> bool {
    model.states.iter().any(|state| state.submachine.is_some())
}

/// Returns the place of the value of the key `machine`.
fn place(child: &Submachine) -> Span {
    child.machine.span()
}

/// Returns the name of the field of `History` that holds the history of the
/// child of the submachine state with the number `number`.
fn slot(number: usize) -> Ident {
    Ident::new(&format!("submachine_{number}"), Span::call_site())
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

// MARK: Entry

/// Returns the type of the targets of the submachine states: the generated
/// `SubmachineEntry`, or `Never` for a machine that has no submachine state
/// with a child.
pub(super) fn entry_path(model: &Model) -> TokenStream {
    if any(model) {
        quote!(SubmachineEntry)
    } else {
        quote!(::sotu::__private::Never)
    }
}

/// Generates the type `SubmachineEntry`, or `None` if the machine has no
/// submachine state with a child.
///
/// The type has one variant for each submachine state. The variant holds the
/// entry point of the child that the target names, and `None` stands for the
/// default entry of the child. The type has the visibility of the key
/// `visibility` and is hidden from the documentation, because the user never
/// names it. It derives no trait, because a derive would require the traits of
/// the entry points of the children.
pub(super) fn entry_type(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);

    if bound.is_empty() {
        return None;
    }

    let variants = bound.iter().map(|bound| {
        let variant = &bound.state.variant;
        let entry_point = child_type(bound.child, "EntryPoint");

        quote!(#variant(::core::option::Option<#entry_point>))
    });
    let visibility = &model.visibility;

    Some(quote! {
        #[doc(hidden)]
        #visibility enum SubmachineEntry {
            #(#variants,)*
        }
    })
}

/// Generates the method `submachine_parent` of `Machine`, or `None` if no
/// submachine state with a child is in a composite state. The default method
/// answers `None` for each state.
pub(super) fn entry_parent(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);
    let arms: Vec<_> = bound
        .iter()
        .filter_map(|bound| {
            let (variant, parent) = (&bound.state.variant, bound.state.parent.as_ref()?);

            Some(quote!(
                SubmachineEntry::#variant(_) => ::core::option::Option::Some(CompositeState::#parent)
            ))
        })
        .collect();

    if arms.is_empty() {
        return None;
    }

    let name = parameter("entry", true);
    let body = parent_body(quote!(*#name), &arms, bound.len());

    Some(quote! {
        fn submachine_parent(
            #name: &Self::SubmachineEntry,
        ) -> ::core::option::Option<Self::CompositeState> {
            #body
        }
    })
}

/// Generates the associated functions of `State` that return the targets of
/// the submachine states, or `None` if the machine has no submachine state
/// with a child.
///
/// The function of a state has the name of the function of the user. Its target
/// enters the submachine state through the default entry of the child, as a
/// target that names the variant does. The impl names the generic parameters
/// of `State`, so that the machine type of a generic block has to use only
/// parameters that the fields of its states mention.
pub(super) fn entry_functions(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);

    if bound.is_empty() {
        return None;
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.generics.split_for_impl();
    let state = state_path(model);
    let visibility = &model.visibility;
    let functions = bound.iter().map(|bound| {
        let (variant, function) = (&bound.state.variant, &bound.state.function);
        let documentation = format!(
            "Returns the target that enters the submachine state `{variant}` \
             through the default entry of its child."
        );

        quote! {
            #[doc = #documentation]
            #visibility fn #function() -> ::sotu::__private::Target<#self_type> {
                ::sotu::__private::Target::submachine(
                    SubmachineEntry::#variant(::core::option::Option::None),
                )
            }
        }
    });

    Some(quote! {
        impl #impl_generics #state #where_clause {
            #(#functions)*
        }
    })
}

// MARK: History

/// Returns the declaration of the field of `History` for each submachine state
/// with a child. The field holds the history of the child.
pub(super) fn history_fields(model: &Model) -> Vec<TokenStream> {
    bound(model)
        .iter()
        .map(|bound| {
            let field = slot(bound.number);
            let ty = child_type(bound.child, "History");

            quote!(#field: #ty)
        })
        .collect()
}

/// Returns the initial value of the field of `History` for each submachine
/// state with a child: the default history of the child.
pub(super) fn history_defaults(model: &Model) -> Vec<TokenStream> {
    bound(model)
        .iter()
        .map(|bound| {
            let field = slot(bound.number);
            let ty = child_type(bound.child, "History");

            quote_spanned!(place(bound.child)=> #field: <#ty as ::core::default::Default>::default())
        })
        .collect()
}
