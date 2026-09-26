//! The items of the composite states.
//!
//! A machine with composite states gets the enum `CompositeState`, with one
//! unit variant for each composite state. A composite state carries no data, so
//! that the enum has no generic parameter. A machine without a composite state
//! gets none of these items and uses `Never` in their place.

use proc_macro2::TokenStream;
use quote::quote;

use super::{Argument, Call, answer_of, context_type, error_type, mode, parameter, parent_body};
use crate::analyze::{HistoryKind, Model};

/// Generates the type `CompositeState`, or `None` if the machine has no
/// composite state.
///
/// The type has the visibility of the key `visibility` and the derives that
/// the trait `CompositeNode` needs. The derives
/// name their traits by absolute path, so that a type of the user with the
/// name of a trait cannot take their place. Like `State`, the type allows
/// missing documentation, because the user cannot write a documentation comment
/// for a type that the macro generates.
pub(super) fn composite_type(model: &Model) -> Option<TokenStream> {
    if model.composites.is_empty() {
        return None;
    }

    let variants = model.composites.iter().map(|composite| &composite.variant);
    let visibility = &model.visibility;

    Some(quote! {
        #[allow(missing_docs)]
        #[derive(
            ::core::marker::Copy,
            ::core::clone::Clone,
            ::core::cmp::Eq,
            ::core::cmp::PartialEq,
            ::core::hash::Hash,
            ::core::fmt::Debug,
        )]
        #visibility enum CompositeState {
            #(#variants,)*
        }
    })
}

/// Generates the conversion from `CompositeState` into a target of the
/// machine, or `None` if the machine has no composite state.
pub(super) fn composite_conversion(model: &Model) -> Option<TokenStream> {
    if model.composites.is_empty() {
        return None;
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    Some(quote! {
        #[automatically_derived]
        impl #impl_generics ::core::convert::From<CompositeState>
            for ::sotu::__private::Target<#self_type> #where_clause
        {
            fn from(composite: CompositeState) -> Self {
                ::sotu::__private::Target::composite(composite)
            }
        }
    })
}

// uml[impl sm.core.composite-state]
// uml[impl sm.pseudo.initial-transition-limits]
// uml[impl sm.pseudo.one-initial-per-region]
// uml[impl sm.pseudo.history-kinds]
// uml[impl sm.pseudo.default-history-transition]
// uml[impl sm.pseudo.default-shallow-history]
/// Generates the structure of the composite states, or `None` if the machine
/// has no composite state.
///
/// A composite state owns one region. Its substates are the states and the
/// composite states that name it with the key `parent`. The region has one
/// initial transition, which is the value of the key `initial`: one target with
/// an optional effect, and no trigger and no guard, because the value is an
/// expression and not a function that receives the event. The expression
/// stands in an impl of `CompositeState`, so that `Self` does not name the
/// machine in it.
///
/// A composite state without a valid `initial` has a body that never returns,
/// which the analysis reports as an error. The method `history` has one arm for
/// each composite state that declares a history kind, and the other composite
/// states answer `None`. The method `history_default` has one arm for each
/// composite state that declares a default history target. This target is an
/// expression like the one of `initial`, and it stands in the same impl.
pub(super) fn composite_node(model: &Model) -> Option<TokenStream> {
    if model.composites.is_empty() {
        return None;
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let parents: Vec<_> = model
        .composites
        .iter()
        .filter_map(|composite| {
            let (variant, parent) = (&composite.variant, composite.parent.as_ref()?);

            Some(quote!(Self::#variant => ::core::option::Option::Some(Self::#parent)))
        })
        .collect();
    let parent = parent_body(quote!(self), &parents, model.composites.len());
    let kinds: Vec<_> = model
        .composites
        .iter()
        .filter_map(|composite| {
            let (variant, history) = (&composite.variant, composite.history.as_ref()?);
            let kind = match history.kind {
                HistoryKind::Shallow => quote!(Shallow),
                HistoryKind::Deep => quote!(Deep),
            };

            Some(quote!(
                Self::#variant => ::core::option::Option::Some(
                    ::sotu::__private::HistoryKind::#kind
                )
            ))
        })
        .collect();
    let history = parent_body(quote!(self), &kinds, model.composites.len());
    let defaults: Vec<_> = model
        .composites
        .iter()
        .filter_map(|composite| {
            let variant = &composite.variant;
            let target = composite.history.as_ref()?.default.as_ref()?;

            Some(quote!(
                Self::#variant => ::core::option::Option::Some(
                    ::core::convert::Into::into(#target)
                )
            ))
        })
        .collect();
    let history_default = parent_body(quote!(self), &defaults, model.composites.len());
    let initials = model.composites.iter().map(|composite| {
        let variant = &composite.variant;
        // `loop {}` has every type and calls no macro, so that the body adds no
        // diagnostic and no panic to a machine that has an error.
        let initial = composite.initial.as_ref().map_or_else(
            || quote!(loop {}),
            |initial| quote!(::core::convert::Into::into(#initial)),
        );

        quote!(Self::#variant => #initial)
    });

    Some(quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::CompositeNode<#self_type>
            for CompositeState #where_clause
        {
            fn parent(self) -> ::core::option::Option<Self> {
                #parent
            }

            fn initial(self) -> ::sotu::__private::Target<#self_type> {
                match self {
                    #(#initials,)*
                }
            }

            fn history(self) -> ::core::option::Option<::sotu::__private::HistoryKind> {
                #history
            }

            fn history_default(
                self,
            ) -> ::core::option::Option<::sotu::__private::Target<#self_type>> {
                #history_default
            }
        }
    })
}

/// Generates the method `composite_event`.
///
/// The method has one arm for each composite state, and the arm is one call of
/// the function of the state. A state whose function breaks a rule answers
/// `Unhandled`, so that the compiler reports no error that follows from the one
/// that the analysis reports. A machine without a composite state has the type
/// `Never` for them, and the method is a `match` on a value of this type.
pub(super) fn composite_event(model: &Model, event: &TokenStream) -> TokenStream {
    let context = context_type(model);
    let error = error_type(model);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);

    if model.composites.is_empty() {
        let unused_context = parameter("context", false);

        return quote! {
            #asyncness fn composite_event #generics (
                &mut self,
                composite: ::sotu::__private::Never,
                _event: &#event,
                #unused_context: &mut #context,
            ) -> ::core::result::Result<::sotu::__private::Outcome<Self>, #error> {
                match composite {}
            }
        };
    }

    let calls: Vec<(&_, Option<&Call>)> = model
        .composites
        .iter()
        .map(|composite| (&composite.variant, composite.handler.as_ref()))
        .collect();
    let takes = |argument: &Argument| {
        calls
            .iter()
            .any(|(_, call)| call.is_some_and(|call| call.arguments.contains(argument)))
    };
    let event_name = parameter("event", takes(&Argument::Event));
    let context_name = parameter("context", takes(&Argument::Context));
    let arms = calls.iter().map(|(variant, call)| {
        let answer = match call {
            Some(call) => answer_of(call),
            None => quote!(::core::result::Result::Ok(
                ::sotu::__private::Outcome::Unhandled
            )),
        };

        quote!(CompositeState::#variant => #answer)
    });

    quote! {
        #asyncness fn composite_event #generics (
            &mut self,
            composite: CompositeState,
            #event_name: &#event,
            #context_name: &mut #context,
        ) -> ::core::result::Result<::sotu::__private::Outcome<Self>, #error> {
            match composite {
                #(#arms,)*
            }
        }
    }
}
