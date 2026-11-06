//! The storage of the history of the composite states.
//!
//! A machine in which at least one composite state declares history gets the
//! type `History`. It has one slot for each such composite state. A slot holds
//! the leaf that the last step recorded for its composite state, with the data
//! of the leaf. A slot has the type `Option<State>`. The engine records a leaf
//! as a copy of the state, so the type `State` implements `Clone` in such a
//! machine.
//!
//! A machine without history gets none of these items and uses `()` as its
//! storage. The type `()` has no slot. The machine therefore needs no code and
//! no memory for history, and its data need not implement `Clone`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Ident, Path};

use super::{composite_path, state_path, submachine};
use crate::analyze::Model;

/// Returns whether a composite state of the machine declares history.
pub(super) fn declares_history(model: &Model) -> bool {
    model
        .composites
        .iter()
        .any(|composite| composite.history.is_some())
}

/// Returns the attribute that derives `Clone` for `State`, or `None` if the
/// machine declares no history or the key `derive` lists `Clone` already.
///
/// A second derive of `Clone` is a compiler error. The compiler reports a
/// field whose type is not `Clone` at the type of the field, because
/// `state_type` gives each field name the span of its type.
pub(super) fn clone_derive(model: &Model) -> Option<TokenStream> {
    let listed = model.derives.iter().any(is_clone);

    (declares_history(model) && !listed).then(|| quote!(#[derive(::core::clone::Clone)]))
}

/// Returns whether `path` names the trait `Clone`, with or without the path of
/// the module of the standard library that holds it.
fn is_clone(path: &Path) -> bool {
    let names: Vec<String> = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();

    matches!(
        names.as_slice(),
        ["Clone"] | ["clone", "Clone"] | ["core" | "std", "clone", "Clone"]
    ) && path
        .segments
        .iter()
        .all(|segment| segment.arguments.is_none())
}

/// Returns whether the machine has the type `History`. A machine has it if a
/// composite state declares history, or if it has a submachine state that holds
/// the history of its child there.
fn has_storage(model: &Model) -> bool {
    declares_history(model) || submachine::any(model)
}

/// Returns the type of the history storage: the generated `History`, or `()`
/// for a machine without history.
pub(super) fn history_path(model: &Model) -> TokenStream {
    if !has_storage(model) {
        return quote!(());
    }

    let (_, arguments, _) = model.generics.split_for_impl();

    quote!(History #arguments)
}

/// Returns the variant of each composite state that declares history, with the
/// name of its slot.
///
/// The slot of a composite state has the number of the state among the
/// composite states with history, so that the name needs no conversion of the
/// name of the variant.
fn slots(model: &Model) -> Vec<(&Ident, Ident)> {
    model
        .composites
        .iter()
        .filter(|composite| composite.history.is_some())
        .enumerate()
        .map(|(number, composite)| {
            (
                &composite.variant,
                Ident::new(&format!("slot_{number}"), Span::call_site()),
            )
        })
        .collect()
}

/// Generates the type `History` with its `Default` impl, or `None` if no
/// composite state declares history.
///
/// The type has the visibility of the key `visibility`, the generic parameters
/// of `State`, and one private field for each slot. It is hidden from the
/// documentation, because the user never names it. The `Default` impl is
/// written out, because a derived impl would require `Default` of each generic
/// parameter. A new storage has an empty slot for each composite state.
///
/// A submachine state with a child adds a field that holds the history of its
/// child, and a new storage has the default history of the child there. A
/// machine that has such a field but no slot has no use of the generic
/// parameters in a field. A marker field uses them, so that the type is valid.
pub(super) fn history_type(model: &Model) -> Option<TokenStream> {
    if !has_storage(model) {
        return None;
    }

    let slots = slots(model);
    let state = state_path(model);
    let visibility = &model.visibility;
    let generics = &model.generics;
    let (impl_generics, arguments, where_clause) = generics.split_for_impl();
    let needs_marker = !declares_history(model) && !generics.params.is_empty();
    let marker = needs_marker.then(|| quote!(marker: ::core::marker::PhantomData<fn() -> #state>));
    let marker_value = needs_marker.then(|| quote!(marker: ::core::marker::PhantomData));
    let fields = slots
        .iter()
        .map(|(_, field)| quote!(#field: ::core::option::Option<#state>))
        .chain(submachine::history_fields(model))
        .chain(marker);
    let empty = slots
        .iter()
        .map(|(_, field)| quote!(#field: ::core::option::Option::None))
        .chain(submachine::history_defaults(model))
        .chain(marker_value);

    Some(quote! {
        #[doc(hidden)]
        #visibility struct History #generics #where_clause {
            #(#fields,)*
        }

        #[automatically_derived]
        impl #impl_generics ::core::default::Default for History #arguments #where_clause {
            fn default() -> Self {
                Self {
                    #(#empty,)*
                }
            }
        }
    })
}

// sotu[related state.data]
/// Generates the impl of `HistoryStore` for `History`, or `None` if no
/// composite state declares history.
///
/// The method `record` stores a copy of the state in the slot of the composite
/// state, together with the data of the state. The method `take` removes the
/// copy from the slot and returns it. A composite state without history has no
/// slot, so that `record` ignores it and `take` answers `None`. The arm `_` for
/// these states is left out if every composite state has a slot, because the
/// compiler warns about an arm that no value reaches.
pub(super) fn history_store(model: &Model) -> Option<TokenStream> {
    if !declares_history(model) {
        return submachine_store(model);
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let slots = slots(model);
    let state = state_path(model);
    let history = history_path(model);
    let complete = slots.len() == model.composites.len();
    let records = slots.iter().map(|(variant, field)| {
        quote! {
            CompositeState::#variant => {
                self.#field = ::core::option::Option::Some(::core::clone::Clone::clone(state));
            }
        }
    });
    let takes = slots.iter().map(|(variant, field)| {
        quote!(CompositeState::#variant => ::core::option::Option::take(&mut self.#field))
    });
    let ignore = (!complete).then(|| quote!(_ => {}));
    let absent = (!complete).then(|| quote!(_ => ::core::option::Option::None,));

    Some(quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::HistoryStore<#self_type> for #history
            #where_clause
        {
            fn record(&mut self, composite: CompositeState, state: &#state) {
                match composite {
                    #(#records)*
                    #ignore
                }
            }

            fn take(&mut self, composite: CompositeState) -> ::core::option::Option<#state> {
                match composite {
                    #(#takes,)*
                    #absent
                }
            }
        }
    })
}

/// Generates the impl of `HistoryStore` for the `History` of a machine in which
/// no composite state declares history but a submachine state has a child, or
/// `None` for any other machine.
///
/// The type `History` of such a machine exists to hold the history of the
/// children. It has no slot for a composite state, so that `record` ignores
/// each composite state and `take` answers `None`.
fn submachine_store(model: &Model) -> Option<TokenStream> {
    if !submachine::any(model) {
        return None;
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let state = state_path(model);
    let history = history_path(model);
    let composite = composite_path(model);

    Some(quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::HistoryStore<#self_type> for #history
            #where_clause
        {
            fn record(&mut self, _composite: #composite, _state: &#state) {}

            fn take(&mut self, _composite: #composite) -> ::core::option::Option<#state> {
                ::core::option::Option::None
            }
        }
    })
}
