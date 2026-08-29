//! The items of the choices.
//!
//! A machine with choices gets the enum `Choice`, with one unit variant for each
//! choice. A choice carries no data, so that the enum has no generic parameter.
//! A machine without a choice gets none of these items and uses `Never` in
//! their place.

use proc_macro2::TokenStream;
use quote::quote;

use super::{Argument, answer_of, context_type, error_type, mode, parameter, parent_body};
use crate::analyze::Model;

/// Returns the type of the choices of the machine: the generated `Choice`, or
/// `Never` for a machine that has no choice.
pub(super) fn choice_path(model: &Model) -> TokenStream {
    if model.choices.is_empty() {
        quote!(::sotu::__private::Never)
    } else {
        quote!(Choice)
    }
}

/// Generates the type `Choice`, or `None` if the machine has no choice.
///
/// The type has the visibility of the key `visibility`. A target holds a choice
/// by value, and the engine passes it to the function `choice`, so that the type
/// derives the same traits as `CompositeState`. The derives name their traits by
/// absolute path, so that a type of the user with the name of a trait cannot
/// take their place. Like `State`, the type allows missing documentation,
/// because the user cannot write a documentation comment for a type that the
/// macro generates.
pub(super) fn choice_type(model: &Model) -> Option<TokenStream> {
    if model.choices.is_empty() {
        return None;
    }

    let variants = model.choices.iter().map(|choice| &choice.variant);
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
        #visibility enum Choice {
            #(#variants,)*
        }
    })
}

/// Generates the conversion from `Choice` into a target of the machine, or
/// `None` if the machine has no choice.
pub(super) fn choice_conversion(model: &Model) -> Option<TokenStream> {
    if model.choices.is_empty() {
        return None;
    }

    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    Some(quote! {
        #[automatically_derived]
        impl #impl_generics ::core::convert::From<Choice>
            for ::sotu::__private::Target<#self_type> #where_clause
        {
            fn from(choice: Choice) -> Self {
                ::sotu::__private::Target::choice(choice)
            }
        }
    })
}

/// Generates the method `choice_parent` of `Machine`.
///
/// A choice lies in the region of the composite state that its key `parent`
/// names, or in the top region. A machine without a choice has the type `Never`
/// for them, and the method is a `match` on a value of this type.
pub(super) fn choice_parent(model: &Model) -> TokenStream {
    if model.choices.is_empty() {
        return quote! {
            fn choice_parent(
                choice: &Self::Choice,
            ) -> ::core::option::Option<Self::CompositeState> {
                match *choice {}
            }
        };
    }

    let arms: Vec<_> = model
        .choices
        .iter()
        .filter_map(|choice| {
            let (variant, parent) = (&choice.variant, choice.parent.as_ref()?);

            Some(quote!(Choice::#variant => ::core::option::Option::Some(CompositeState::#parent)))
        })
        .collect();
    // The parameter has no reader if every choice is in the top region.
    let name = parameter("choice", !arms.is_empty());
    let body = parent_body(quote!(*#name), &arms, model.choices.len());

    quote! {
        fn choice_parent(
            #name: &Self::Choice,
        ) -> ::core::option::Option<Self::CompositeState> {
            #body
        }
    }
}

/// Generates the method `choice`.
///
/// The method has one arm for each choice, and the arm is one call of the
/// function of the choice, which selects the next target. The call passes no
/// event, so that the transition that leaves the choice has no trigger. A
/// choice whose function breaks a rule has a body that never returns, which the
/// analysis reports as an error. A machine without a choice has the type
/// `Never` for them, and the method is a `match` on a value of this type that
/// calls no function of the user.
pub(super) fn choice_function(model: &Model) -> TokenStream {
    let error = error_type(model);
    let context = context_type(model);
    let takes_context = model.choices.iter().any(|choice| {
        choice
            .call
            .as_ref()
            .is_some_and(|call| call.arguments.contains(&Argument::Context))
    });
    let context_name = parameter("context", takes_context);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);
    let parameter_type = choice_path(model);
    let body = if model.choices.is_empty() {
        quote!(match choice {})
    } else {
        let arms = model.choices.iter().map(|choice| {
            let variant = &choice.variant;
            // `loop {}` has every type and calls no macro, so that the body adds
            // no diagnostic and no panic to a machine that has an error.
            let answer = choice
                .call
                .as_ref()
                .map_or_else(|| quote!(loop {}), answer_of);

            quote!(Choice::#variant => #answer)
        });

        quote!(match choice { #(#arms,)* })
    };

    quote! {
        #asyncness fn choice #generics (
            &mut self,
            choice: #parameter_type,
            #context_name: &mut #context,
        ) -> ::core::result::Result<::sotu::__private::Target<Self>, #error> {
            #body
        }
    }
}
