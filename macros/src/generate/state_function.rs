//! The entry behaviors, the exit behaviors and the completion functions of the
//! states.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

use super::{answer_of, context_type, error_type, mode, parameter, state_path, state_pattern};
use crate::analyze::{Argument, Call, Composite, Model, State, StateKind};

/// The methods of `Behavior` for one kind of function of a state: one for the
/// simple states and one for the composite states.
struct StateFunction {
    /// The name of the method for the simple states.
    state_name: &'static str,

    /// The name of the method for the composite states.
    composite_name: &'static str,

    /// The type that the methods return in `Ok`.
    output: TokenStream,

    /// The answer for a state that declares no such function.
    default: TokenStream,

    /// Returns the call of the function that a simple state declares.
    state_call: fn(&State) -> Option<&Call>,

    /// Returns the call of the function that a composite state declares.
    composite_call: fn(&Composite) -> Option<&Call>,
}

// uml[impl sm.entry.state-entry-behavior]
// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.trans.completion-simple-state]
/// Generates the methods for the entry behaviors, the exit behaviors and the
/// completion functions of the simple and the composite states.
///
/// A method exists only if a state of its kind declares a function of its
/// kind, and it has an arm for each state that does. The other states get the
/// answer of the default method, which is the arm `_`. The arm is left out if
/// all states have the function, because the compiler warns about an arm that
/// no value reaches.
pub(super) fn state_functions(model: &Model) -> Vec<TokenStream> {
    let functions = [
        StateFunction {
            state_name: "state_entry",
            composite_name: "composite_entry",
            output: quote!(()),
            default: quote!(()),
            state_call: |state| handled_by_state(state, state.entry.as_ref()),
            composite_call: |composite| composite.entry.as_ref(),
        },
        StateFunction {
            state_name: "state_exit",
            composite_name: "composite_exit",
            output: quote!(()),
            default: quote!(()),
            state_call: |state| handled_by_state(state, state.exit.as_ref()),
            composite_call: |composite| composite.exit.as_ref(),
        },
        StateFunction {
            state_name: "state_completion",
            composite_name: "composite_completion",
            output: quote!(::sotu::__private::Outcome<Self>),
            default: quote!(::sotu::__private::Outcome::Unhandled),
            state_call: |state| state.completion.as_ref(),
            composite_call: |composite| composite.completion.as_ref(),
        },
    ];

    functions
        .iter()
        .flat_map(|function| {
            [
                state_function(model, function),
                composite_function(model, function),
            ]
        })
        .flatten()
        .collect()
}

/// Returns the entry or exit call that `state_entry` or `state_exit` makes for
/// `state`.
///
/// A submachine state does not use these methods for its entry and exit
/// behaviors. Its `Binding` calls them, because the entry behavior runs before
/// the child starts and the exit behavior runs after the child ended.
fn handled_by_state<'call>(state: &State, call: Option<&'call Call>) -> Option<&'call Call> {
    call.filter(|_| state.kind != StateKind::Submachine)
}

/// Generates the method of `function` for the simple states, or `None` if no
/// simple state declares a function of its kind.
fn state_function(model: &Model, function: &StateFunction) -> Option<TokenStream> {
    let declared: Vec<_> = model
        .states
        .iter()
        .filter_map(|state| {
            let call = (function.state_call)(state)?;

            Some((state_pattern(state, Some(call)), call))
        })
        .collect();
    let state = state_path(model);

    state_method(
        model,
        function,
        function.state_name,
        quote!(state: &mut #state),
        quote!(state),
        &declared,
        model.states.len(),
    )
}

/// Generates the method of `function` for the composite states, or `None` if
/// no composite state declares a function of its kind.
fn composite_function(model: &Model, function: &StateFunction) -> Option<TokenStream> {
    let declared: Vec<_> = model
        .composites
        .iter()
        .filter_map(|composite| {
            let call = (function.composite_call)(composite)?;
            let variant = &composite.variant;

            Some((quote!(CompositeState::#variant), call))
        })
        .collect();

    state_method(
        model,
        function,
        function.composite_name,
        quote!(composite: CompositeState),
        quote!(composite),
        &declared,
        model.composites.len(),
    )
}

/// Generates one method for the states of one kind.
///
/// `subject` is the parameter that holds the state, `scrutinee` is its name,
/// `declared` holds the pattern and the call of each state of the kind that
/// declares the function, and `total` is the number of states of the kind.
fn state_method(
    model: &Model,
    function: &StateFunction,
    name: &str,
    subject: TokenStream,
    scrutinee: TokenStream,
    declared: &[(TokenStream, &Call)],
    total: usize,
) -> Option<TokenStream> {
    if declared.is_empty() {
        return None;
    }

    let name = Ident::new(name, Span::call_site());
    let output = &function.output;
    let context = context_type(model);
    let takes_context = declared
        .iter()
        .any(|(_, call)| call.arguments.contains(&Argument::Context));
    let context_name = parameter("context", takes_context);
    let arms = declared.iter().map(|(pattern, call)| {
        let answer = answer_of(call);

        quote!(#pattern => #answer)
    });
    let default = &function.default;
    let fallback =
        (declared.len() < total).then(|| quote!(_ => ::core::result::Result::Ok(#default),));
    let error = error_type(model);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);

    Some(quote! {
        #asyncness fn #name #generics (
            &mut self,
            #subject,
            #context_name: &mut #context,
        ) -> ::core::result::Result<#output, #error> {
            match #scrutinee {
                #(#arms,)*
                #fallback
            }
        }
    })
}
