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

use super::state_path;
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

/// Returns whether `path` names the trait `Debug`, with or without the path of
/// the module of the standard library that holds it.
fn is_debug(path: &Path) -> bool {
    let names: Vec<String> = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();

    matches!(
        names.as_slice(),
        ["Debug"] | ["fmt", "Debug"] | ["core" | "std", "fmt", "Debug"]
    ) && path
        .segments
        .iter()
        .all(|segment| segment.arguments.is_none())
}

/// Returns the type of the history storage: the generated `History`, or `()`
/// for a machine without history.
pub(super) fn history_path(model: &Model) -> TokenStream {
    if !declares_history(model) {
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
/// parameter. A new storage has an empty slot for each composite state. The
/// storage holds no history of a child. The field of a submachine state holds
/// it.
///
/// The `Debug` impl formats each slot. It exists if the key `derive` lists
/// `Debug`, so that a parent that derives `Debug` can format the history of its
/// child. A machine without this derive gets no impl, because the compiler
/// rejects an impl whose bound on a type without parameters is not true. The
/// impl is written out for the same reason as the `Default` impl.
pub(super) fn history_type(model: &Model) -> Option<TokenStream> {
    if !declares_history(model) {
        return None;
    }

    let slots = slots(model);
    let state = state_path(model);
    let visibility = &model.visibility;
    let generics = &model.generics;
    let (impl_generics, arguments, where_clause) = generics.split_for_impl();
    let fields = slots
        .iter()
        .map(|(_, field)| quote!(#field: ::core::option::Option<#state>));
    let empty = slots
        .iter()
        .map(|(_, field)| quote!(#field: ::core::option::Option::None));
    let names = slots.iter().map(|(_, field)| field.to_string());
    let formatted = slots.iter().map(|(_, field)| field);
    let mut debug_generics = generics.clone();

    debug_generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#state: ::core::fmt::Debug));

    let (debug_impl_generics, _, debug_where_clause) = debug_generics.split_for_impl();
    let debug = model.derives.iter().any(is_debug).then(|| {
        quote! {
            #[automatically_derived]
            impl #debug_impl_generics ::core::fmt::Debug for History #arguments #debug_where_clause {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter
                        .debug_struct("History")
                        #(.field(#names, &self.#formatted))*
                        .finish()
                }
            }
        }
    });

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

        #debug
    })
}

// sotu[related state.data+1]
/// Generates the impl of `HistoryStore` for `History`, or `None` if no
/// composite state declares history.
///
/// The method `record` stores a copy of the state in the slot of the composite
/// state, together with the data of the state. The method `get` returns a
/// reference to this copy, and the method `copy` returns a second copy of it.
/// The method `take` removes the copy from the slot and returns it. A composite
/// state without history has no slot, so that `record` ignores it and the other
/// methods answer `None`. The arm `_` for these states is left out if every composite state has a slot, because the
/// compiler warns about an arm that no value reaches.
pub(super) fn history_store(model: &Model) -> Option<TokenStream> {
    if !declares_history(model) {
        return None;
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
    let gets = slots.iter().map(|(variant, field)| {
        quote!(CompositeState::#variant => ::core::option::Option::as_ref(&self.#field))
    });
    let copies = slots.iter().map(|(variant, field)| {
        quote!(CompositeState::#variant => ::core::clone::Clone::clone(&self.#field))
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

            fn get(&self, composite: CompositeState) -> ::core::option::Option<&#state> {
                match composite {
                    #(#gets,)*
                    #absent
                }
            }

            fn copy(&self, composite: CompositeState) -> ::core::option::Option<#state> {
                match composite {
                    #(#copies,)*
                    #absent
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
