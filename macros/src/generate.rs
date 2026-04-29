//! The third stage of `#[state_machine]`: the machine model into tokens.
//!
//! The stage reads only the model that the analysis returns. It never reads an
//! attribute or the syntax tree of a function. The output has one function for
//! each generated item. It consists of types and trait impls with `match`
//! expressions, and it contains no closure and no generic helper function.
//!
//! The generated code reaches the library only through the hidden module
//! `::sotu::__private`.
//!
//! A machine that has an error in its attribute or in its handlers gets the
//! `State` type, but no trait impl. The impls need the initial target and the
//! event type, and an impl that is built on a wrong value would only add
//! errors that follow from the first one.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Type};

use crate::analyze::Model;

/// Generates the `impl` block of the user and the items of the machine.
pub(crate) fn generate(model: &Model) -> TokenStream {
    let item = &model.item;
    let state_type = state_type(model);
    let mut tokens = quote! {
        #item
        #state_type
    };

    if let (Some(initial), Some(event)) = (&model.initial, &model.event) {
        tokens.extend(state_conversion(model));
        tokens.extend(state_node(model));
        tokens.extend(machine(model, initial, event));
    }

    tokens
}

/// Generates the `State` type with one variant for each state.
///
/// The type allows missing documentation, because the user cannot write a
/// documentation comment for a type that the macro generates, and a crate with
/// `#![deny(missing_docs)]` must still compile.
fn state_type(model: &Model) -> TokenStream {
    let variants = model.states.iter().map(|state| &state.variant);

    quote! {
        #[allow(missing_docs)]
        pub enum State {
            #(#variants,)*
        }
    }
}

/// Generates the conversion from `State` into a target of the machine.
fn state_conversion(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    quote! {
        #[automatically_derived]
        impl #impl_generics ::core::convert::From<State>
            for ::sotu::__private::Target<#self_type> #where_clause
        {
            fn from(state: State) -> Self {
                ::sotu::__private::Target::state(state)
            }
        }
    }
}

// uml[impl sm.core.simple-state]
/// Generates the structure of the states.
///
/// Each state is a leaf in the top region. It has no region of its own and
/// therefore no internal vertex and no internal transition, which is what makes
/// it a simple state.
fn state_node(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::StateNode<#self_type>
            for State #where_clause
        {
            fn parent(&self) -> ::core::option::Option<::sotu::__private::Never> {
                ::core::option::Option::None
            }

            fn kind(&self) -> ::sotu::__private::StateKind {
                ::sotu::__private::StateKind::Simple
            }
        }
    }
}

/// Generates the `Machine` impl.
///
/// A machine that has no composite state, choice, submachine state, history,
/// effect, entry point or exit point uses `Never` or `()` for the types of
/// these features, so that the functions of these features are a `match` on a
/// value of an empty type.
fn machine(model: &Model, initial: &Expr, event: &Type) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::Machine for #self_type #where_clause {
            type State = State;
            type CompositeState = ::sotu::__private::Never;
            type Choice = ::sotu::__private::Never;
            type SubmachineEntry = ::sotu::__private::Never;
            type History = ();
            type Event = #event;
            type Context<'ctx, 'data: 'ctx> = ();
            type Effect = ();
            type Error = ::sotu::__private::Never;
            type EntryPoint = ::sotu::__private::Never;
            type ExitPoint = ::sotu::__private::Never;

            fn initial() -> ::sotu::__private::Target<Self> {
                ::core::convert::Into::into(#initial)
            }

            fn entry_point(
                entry_point: Self::EntryPoint,
            ) -> ::sotu::__private::Target<Self> {
                match entry_point {}
            }

            fn choice_parent(
                choice: &Self::Choice,
            ) -> ::core::option::Option<Self::CompositeState> {
                match *choice {}
            }
        }
    }
}

#[cfg(test)]
mod tests;
