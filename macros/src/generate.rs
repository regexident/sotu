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

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Expr, Ident, Type};

use crate::analyze::{Argument, Call, Model};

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
        tokens.extend(behavior(model, event));
        tokens.extend(constructor(model));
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

// uml[impl sm.trans.transition-triggers]
/// Generates the `Behavior` impl of the blocking engine.
///
/// The machine has no composite state, entry or exit behavior, completion
/// function or effect, so that the impl needs only the handlers. Its error
/// type is `Never`, so that each call of a handler is wrapped in `Ok` and the
/// engine has no failure path.
///
/// The function `state_event` has one arm for each state, and the arm is one
/// call of the function of the state. A state whose function breaks a rule
/// answers `Unhandled`, so that the compiler reports no error that follows
/// from the one that the analysis reports.
///
/// The signatures name the types of the machine and not the associated types
/// of its traits. The type `Self::Context<'_, '_>` does not hold for the
/// anonymous lifetimes of an impl, because the associated type requires
/// `'data: 'ctx`.
fn behavior(model: &Model, event: &Type) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let handlers: Vec<_> = model
        .states
        .iter()
        .map(|state| (&state.variant, state.handler.as_ref()))
        .collect();
    let event_name = parameter("event", takes(&handlers, Argument::Event));
    let context_name = parameter("context", takes(&handlers, Argument::Context));
    let arms = handlers.iter().map(|(variant, handler)| {
        let answer = match handler {
            Some(call) => call_of(call),
            None => quote!(::sotu::__private::Outcome::Unhandled),
        };

        quote!(State::#variant => ::core::result::Result::Ok(#answer))
    });
    let unused_context = parameter("context", false);

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::blocking::Behavior for #self_type #where_clause {
            fn state_event(
                &mut self,
                state: &mut State,
                #event_name: &#event,
                #context_name: &mut (),
            ) -> ::core::result::Result<
                ::sotu::__private::Outcome<Self>,
                ::sotu::__private::Never,
            > {
                match *state {
                    #(#arms,)*
                }
            }

            fn composite_event(
                &mut self,
                composite: ::sotu::__private::Never,
                _event: &#event,
                #unused_context: &mut (),
            ) -> ::core::result::Result<
                ::sotu::__private::Outcome<Self>,
                ::sotu::__private::Never,
            > {
                match composite {}
            }

            fn effect(
                &mut self,
                _effect: (),
                #unused_context: &mut (),
            ) -> ::core::result::Result<(), ::sotu::__private::Never> {
                ::core::result::Result::Ok(())
            }
        }
    }
}

// MARK: Calls

/// Returns the name of a parameter that the generated code declares.
///
/// The name has the hygiene of the generated code, so that a name that the
/// user chose for a function of the block, such as the name of the event or of
/// the context, cannot hide it. A parameter that no arm reads has a name that
/// starts with an underscore.
fn parameter(name: &str, used: bool) -> Ident {
    let name = if used {
        name.to_owned()
    } else {
        format!("_{name}")
    };

    Ident::new(&name, Span::mixed_site())
}

/// Returns whether the call of any handler takes `argument`.
fn takes(handlers: &[(&Ident, Option<&Call>)], argument: Argument) -> bool {
    handlers
        .iter()
        .any(|(_, call)| call.is_some_and(|call| call.arguments.contains(&argument)))
}

/// Generates the call of the function that `call` names, with the arguments
/// in the order of the parameters of the function.
fn call_of(call: &Call) -> TokenStream {
    let function = &call.function;
    let arguments = call.arguments.iter().map(|argument| match argument {
        Argument::Receiver => quote!(self),
        Argument::Event => {
            let name = parameter("event", true);

            quote!(#name)
        }
        Argument::Context => {
            let name = parameter("context", true);

            quote!(#name)
        }
    });

    quote!(Self::#function(#(#arguments),*))
}

/// Generates the function that starts the machine in a `const` context.
fn constructor(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();

    quote! {
        impl #impl_generics #self_type #where_clause {
            /// Returns the machine without a configuration.
            ///
            /// Call `init` on the result to run the initial transition.
            pub const fn state_machine(
                self,
            ) -> ::sotu::__private::blocking::Uninitialized<Self> {
                ::sotu::__private::blocking::Uninitialized::new(self)
            }
        }
    }
}

#[cfg(test)]
mod tests;
