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
//! The mode of the machine decides which engine the code is for. The module
//! `mode` holds the tokens in which the two engines differ, and every other
//! function is the same for both.
//!
//! A machine that has an error in its attribute or in its functions gets all
//! of its items. The functions of the user return `Outcome<Self>` and use
//! `Target<Self>`, so that a missing impl of `Machine` would make the compiler
//! report an error at each of them, and these errors would hide the first one.
//! The model has no initial target or no event type if the analysis reports
//! their absence. The generated items then use the type `()` for the events
//! and a body that never returns for the initial target. This is sound,
//! because the expansion has an error, so that the code never runs.

use proc_macro2::{Group, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::Ident;
use syn::spanned::Spanned;

use crate::analyze::{Argument, Call, Composite, Mode, Model, State, StateKind};

mod choice;
mod composite;
mod history;
mod mode;
mod submachine;

/// Generates the `impl` block of the user and the items of the machine.
pub(crate) fn generate(model: &Model) -> TokenStream {
    let item = &model.item;
    let state_type = state_type(model);
    let event = event_type(model);
    let mut tokens = quote! {
        #item
        #state_type
    };

    tokens.extend(composite::composite_type(model));
    tokens.extend(choice::choice_type(model));
    tokens.extend(history::history_type(model));
    tokens.extend(submachine::entry_type(model));
    tokens.extend(submachine::entry_functions(model));
    tokens.extend(state_conversion(model));
    tokens.extend(composite::composite_conversion(model));
    tokens.extend(choice::choice_conversion(model));
    tokens.extend(state_node(model));
    tokens.extend(composite::composite_node(model));
    tokens.extend(history::history_store(model));
    tokens.extend(submachine::bindings(model));
    tokens.extend(machine(model, &event));
    tokens.extend(behavior(model, &event));
    tokens.extend(constructor(model));

    tokens
}

/// Returns the event type of the machine, or `()` if the analysis found none.
///
/// The analysis reports a machine without an event type. No call passes an
/// event then, because a call passes the event only when a handler declares its
/// type.
fn event_type(model: &Model) -> TokenStream {
    model
        .event
        .as_ref()
        .map_or_else(|| quote!(()), |ty| quote!(#ty))
}

// sotu[related state.data]
/// Generates the `State` type with one variant for each state.
///
/// The type allows missing documentation, because the user cannot write a
/// documentation comment for a type that the macro generates, and a crate with
/// `#![deny(missing_docs)]` must still compile.
///
/// The type has the visibility of the key `visibility` and derives the traits
/// of the key `derive`. A state without data is a unit variant. A state with
/// data is a struct variant with one field for each data parameter, and the
/// type declares the generic parameters that these fields mention.
///
/// A machine with history also derives `Clone`, because the history copies the
/// state. The derive does not repeat a `Clone` that the key `derive` lists.
fn state_type(model: &Model) -> TokenStream {
    let variants = model.states.iter().map(|state| {
        let variant = &state.variant;

        if state.kind == StateKind::Submachine {
            let fields = submachine::variant_fields(state);

            quote!(#variant #fields)
        } else if state.fields.is_empty() {
            quote!(#variant)
        } else {
            let fields = state.fields.iter().map(|field| {
                let ty = &field.ty;
                // The compiler reports a field at the span that runs from its
                // name to its type. The name gets the span of the type, so
                // that an error about the field, such as a derive of a trait
                // that the type lacks, is reported at the type that the user
                // wrote.
                let mut name = field.name.clone();

                name.set_span(ty.span());

                quote!(#name: #ty)
            });

            quote!(#variant { #(#fields),* })
        }
    });
    let visibility = &model.visibility;
    let derives = (!model.derives.is_empty()).then(|| {
        let traits = &model.derives;

        quote!(#[derive(#(#traits),*)])
    });
    let clone = history::clone_derive(model);
    let generics = &model.generics;
    let where_clause = &generics.where_clause;

    quote! {
        #[allow(missing_docs)]
        #clone
        #derives
        #visibility enum State #generics #where_clause {
            #(#variants,)*
        }
    }
}

/// Returns the type `State` with the generic arguments that its declaration
/// has.
fn state_path(model: &Model) -> TokenStream {
    let (_, arguments, _) = model.generics.split_for_impl();

    quote!(State #arguments)
}

/// Returns the pattern of the variant of `state` that binds the fields that
/// `call` takes, each as a reference into the state.
///
/// A state that has fields is a struct variant, so that its pattern ends in `..`
/// and covers the fields that the call does not take.
fn state_pattern(state: &State, call: Option<&Call>) -> TokenStream {
    let variant = &state.variant;

    if state.kind == StateKind::Submachine {
        return submachine::variant_pattern(state);
    }

    if state.fields.is_empty() {
        return quote!(State::#variant);
    }

    let mut names: Vec<&Ident> = Vec::new();

    for argument in call.into_iter().flat_map(|call| &call.arguments) {
        if let Argument::Field(name) = argument
            && !names.contains(&name)
        {
            names.push(name);
        }
    }

    quote!(State::#variant { #(#names,)* .. })
}

/// Generates the conversion from `State` into a target of the machine.
fn state_conversion(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let state = state_path(model);

    quote! {
        #[automatically_derived]
        impl #impl_generics ::core::convert::From<#state>
            for ::sotu::__private::Target<#self_type> #where_clause
        {
            fn from(state: #state) -> Self {
                ::sotu::__private::Target::state(state)
            }
        }
    }
}

/// Returns the type of the composite states of the machine: the generated
/// `CompositeState`, or `Never` for a machine that has no composite state.
fn composite_path(model: &Model) -> TokenStream {
    if model.composites.is_empty() {
        quote!(::sotu::__private::Never)
    } else {
        quote!(CompositeState)
    }
}

/// Returns the body of a function that answers an `Option` for each node of a
/// kind. The function `parent` answers the composite state that contains the
/// node, or `None` for a node in the top region. The function `history` answers
/// the kind of history of a composite state, or `None` for one without, and the
/// function `history_default` answers its default history target.
///
/// `arms` has one arm for each node that has an answer, and `total` is the
/// number of nodes of the kind. Every other node gets the arm `_`, which the
/// function leaves out if there is no other node, because the compiler warns
/// about an arm that no value reaches. A kind without any arm needs no `match`.
fn parent_body(scrutinee: TokenStream, arms: &[TokenStream], total: usize) -> TokenStream {
    if arms.is_empty() {
        return quote!(::core::option::Option::None);
    }

    let fallback = (arms.len() < total).then(|| quote!(_ => ::core::option::Option::None,));

    quote!(match #scrutinee { #(#arms,)* #fallback })
}

// uml[impl sm.core.simple-state]
/// Generates the structure of the states.
///
/// Each state is a leaf in the region of its parent, or in the top region if it
/// has none. It has no region of its own and therefore no internal vertex and
/// no internal transition, which is what makes it a simple state.
///
/// The kind of a state is `Simple`, except for the states that `#[final_state]`
/// declares. The method `kind` has an arm for each of these final states, and
/// the arm `_` answers `Simple` for the others.
fn state_node(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let state = state_path(model);
    let composite = composite_path(model);
    let arms: Vec<_> = model
        .states
        .iter()
        .filter_map(|state| {
            let parent = state.parent.as_ref()?;
            let pattern = state_pattern(state, None);

            Some(quote!(#pattern => ::core::option::Option::Some(CompositeState::#parent)))
        })
        .collect();
    let parent = parent_body(quote!(self), &arms, model.states.len());
    let kind = kind_body(model);

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::StateNode<#self_type>
            for #state #where_clause
        {
            fn parent(&self) -> ::core::option::Option<#composite> {
                #parent
            }

            fn kind(&self) -> ::sotu::__private::StateKind {
                #kind
            }
        }
    }
}

// sotu[impl am.final-state]
// uml[impl sm.meta.final-state-no-regions]
/// Returns the body of the method `kind`.
///
/// A final state is a variant of `State` like any other state. It owns no
/// region, because only a composite state has a variant in `CompositeState`
/// and a final state has none. A machine without a final state needs no
/// `match`. If every state is final, the arm `_` would be unreachable, and the
/// body leaves it out.
fn kind_body(model: &Model) -> TokenStream {
    let special: Vec<_> = model
        .states
        .iter()
        .filter_map(|state| {
            let kind = match state.kind {
                StateKind::Simple => return None,
                StateKind::Final => quote!(Final),
                StateKind::Submachine => quote!(Submachine),
            };
            let pattern = state_pattern(state, None);

            Some(quote!(#pattern => ::sotu::__private::StateKind::#kind))
        })
        .collect();

    if special.is_empty() {
        return quote!(::sotu::__private::StateKind::Simple);
    }

    let fallback = (special.len() < model.states.len())
        .then(|| quote!(_ => ::sotu::__private::StateKind::Simple,));

    quote! {
        match self {
            #(#special,)*
            #fallback
        }
    }
}

/// Generates the `Machine` impl.
///
/// A machine that has no composite state, choice, submachine state, history,
/// effect, entry point or exit point uses `Never` or `()` for the types of
/// these features, so that the functions of these features are a `match` on a
/// value of an empty type.
///
/// The initial target is the key `initial`. A machine without the key gets a
/// body that never returns, which the analysis reports as an error.
fn machine(model: &Model, event: &TokenStream) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let context = model
        .context
        .as_ref()
        .map_or_else(|| quote!(()), |ty| quote!(#ty));
    let error = error_type(model);
    let state = state_path(model);
    let composite = composite_path(model);
    let choice = choice::choice_path(model);
    let history = history::history_path(model);
    let choice_parent = choice::choice_parent(model);
    let submachine_entry = submachine::entry_path(model);
    let submachine_parent = submachine::entry_parent(model);
    let effect = model
        .effect
        .as_ref()
        .map_or_else(|| quote!(()), |effect| effect.ty.to_token_stream());
    let exit_point = model
        .exit_point
        .as_ref()
        .map_or_else(|| quote!(::sotu::__private::Never), |ty| quote!(#ty));
    // `loop {}` has every type and calls no macro, so that the body adds no
    // diagnostic and no panic to a machine that has an error.
    let initial = model.initial.as_ref().map_or_else(
        || quote!(loop {}),
        |initial| quote!(::core::convert::Into::into(#initial)),
    );

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::Machine for #self_type #where_clause {
            type State = #state;
            type CompositeState = #composite;
            type Choice = #choice;
            type SubmachineEntry = #submachine_entry;
            type History = #history;
            type Event = #event;
            type Context<'ctx, 'data: 'ctx> = #context;
            type Effect = #effect;
            type Error = #error;
            type EntryPoint = ::sotu::__private::Never;
            type ExitPoint = #exit_point;

            fn initial() -> ::sotu::__private::Target<Self> {
                #initial
            }

            fn entry_point(
                entry_point: Self::EntryPoint,
            ) -> ::sotu::__private::Target<Self> {
                match entry_point {}
            }

            #choice_parent

            #submachine_parent
        }
    }
}

// uml[impl sm.trans.transition-triggers]
/// Generates the `Behavior` impl of the engine of the mode of the machine.
///
/// Each call of a function is wrapped in `Ok`. A machine whose error type is
/// `Never` has no failure path. In an awaitable machine, each method is an
/// `async fn`, and each call of an `async fn` of the user is awaited. A call of
/// a plain function stays a plain call, so that both kinds of function mix in
/// one machine.
///
/// The function `state_event` has one arm for each state that is not
/// composite. The arm of a simple state is one call of the function of the
/// state, and the arm of a final state answers `Unhandled`. The function
/// `composite_event` has one call for each composite state. A state whose
/// function breaks a rule answers `Unhandled`, so that the compiler reports
/// no error that follows from the one that the analysis reports.
/// [`state_functions`] adds the functions for the entry and exit behaviors and
/// the completion functions.
///
/// The signatures name the types of the machine and not the associated types
/// of its traits, except for the context in an awaitable machine.
/// [`context_type`] gives the reason for the type of the context.
fn behavior(model: &Model, event: &TokenStream) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let handlers: Vec<_> = model
        .states
        .iter()
        .map(|state| (state, state.handler.as_ref()))
        .collect();
    let event_name = parameter("event", takes(&handlers, &Argument::Event));
    let context_name = parameter("context", takes(&handlers, &Argument::Context));
    let arms = handlers.iter().map(|(state, handler)| {
        let pattern = state_pattern(state, *handler);
        let unhandled = quote!(::core::result::Result::Ok(
            ::sotu::__private::Outcome::Unhandled
        ));

        match (handler, state.kind) {
            (Some(call), _) => {
                let answer = answer_of(call);

                quote!(#pattern => #answer)
            }
            // A final state has no handler, and the engine does not offer an
            // event to it: the offer starts at the state that contains the
            // final state. The `match` on `State` needs an arm for the variant
            // all the same. The arm names the function of the final state,
            // which nothing else calls, so that the compiler does not report
            // the function as unused in the crate of the user. A debug build
            // reports a driver that reaches the arm by mistake. A release
            // build leaves the event to the containing state.
            (None, StateKind::Final) => {
                let function = &state.function;

                quote!(#pattern => {
                    let _ = Self::#function;

                    ::core::debug_assert!(
                        false,
                        "The engine does not offer an event to a final state."
                    );

                    #unhandled
                })
            }
            (None, StateKind::Simple | StateKind::Submachine) => quote!(#pattern => #unhandled),
        }
    });
    // A `match` on a reference to an enum without variants is not exhaustive.
    // The block has no state only in a machine that the user has to correct,
    // and its error is the one that the compiler reports for the initial
    // target.
    let selection = if handlers.is_empty() {
        quote!(match *state {})
    } else {
        quote!(match state { #(#arms,)* })
    };
    let state = state_path(model);
    let context = context_type(model);
    let error = error_type(model);
    let composite_event = composite::composite_event(model, event);
    let state_functions = state_functions(model);
    let recovery = recovery_function(model);
    let effect = effect_function(model);
    let choice = choice::choice_function(model);
    let submachine = submachine::operations(model);
    let behavior = mode::behavior_path(model);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);

    quote! {
        #[automatically_derived]
        impl #impl_generics #behavior for #self_type #where_clause {
            #asyncness fn state_event #generics (
                &mut self,
                state: &mut #state,
                #event_name: &#event,
                #context_name: &mut #context,
            ) -> ::core::result::Result<::sotu::__private::Outcome<Self>, #error> {
                #selection
            }

            #(#state_functions)*

            #composite_event

            #effect

            #choice

            #recovery

            #submachine
        }
    }
}

/// Generates the method `effect`.
///
/// The method is one call of the effect function, which receives the effect
/// that the transition carries. A machine without an effect function has the
/// effect type `()`, and the method does nothing. The same holds if the effect
/// function breaks a rule, so that the compiler reports no error that follows
/// from the one that the analysis reports.
fn effect_function(model: &Model) -> TokenStream {
    let error = error_type(model);
    let context = context_type(model);
    let effect = model
        .effect
        .as_ref()
        .map_or_else(|| quote!(()), |effect| effect.ty.to_token_stream());
    let call = model
        .effect
        .as_ref()
        .and_then(|effect| effect.call.as_ref());
    let effect_name = parameter(
        "effect",
        call.is_some_and(|call| call.arguments.contains(&Argument::Effect)),
    );
    let context_name = parameter(
        "context",
        call.is_some_and(|call| call.arguments.contains(&Argument::Context)),
    );
    let answer = call.map_or_else(|| quote!(::core::result::Result::Ok(())), answer_of);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);

    quote! {
        #asyncness fn effect #generics (
            &mut self,
            #effect_name: #effect,
            #context_name: &mut #context,
        ) -> ::core::result::Result<(), #error> {
            #answer
        }
    }
}

// sotu[impl error.recovery]
/// Generates the method `recovery`, or `None` if the machine names no recovery
/// function.
///
/// The method answers with the target that the function returns. A machine
/// without the function keeps the default method, which answers `None` and so
/// poisons the machine after a failed execution.
fn recovery_function(model: &Model) -> Option<TokenStream> {
    let call = model.recovery.as_ref()?;
    let error = error_type(model);
    let context = context_type(model);
    let error_name = parameter("error", call.arguments.contains(&Argument::Error));
    let context_name = parameter("context", call.arguments.contains(&Argument::Context));
    let value = call_of(call);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);

    Some(quote! {
        #asyncness fn recovery #generics (
            &mut self,
            #error_name: &#error,
            #context_name: &mut #context,
        ) -> ::core::option::Option<::sotu::__private::Target<Self>> {
            ::core::option::Option::Some(#value)
        }
    })
}

// MARK: State functions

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
fn state_functions(model: &Model) -> Vec<TokenStream> {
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

// MARK: Calls

/// Returns the name of a parameter that the generated code declares.
///
/// The name has the hygiene of the generated code, so that a name that the
/// user chose for a function of the block, such as the name of the event or of
/// the context, cannot hide it. A parameter that no arm reads has a name that
/// starts with an underscore.
fn parameter(name: &str, used: bool) -> Ident {
    parameter_at(name, used, Span::mixed_site())
}

/// Returns the name of a parameter with the hygiene of the generated code and
/// the place of `span`.
fn parameter_at(name: &str, used: bool, span: Span) -> Ident {
    let name = if used {
        name.to_owned()
    } else {
        format!("_{name}")
    };

    Ident::new(&name, Span::mixed_site().located_at(span))
}

/// Returns whether the call of any handler takes `argument`.
fn takes(handlers: &[(&State, Option<&Call>)], argument: &Argument) -> bool {
    handlers
        .iter()
        .any(|(_, call)| call.is_some_and(|call| call.arguments.contains(argument)))
}

/// Returns the type of the context parameter of a function of `Behavior`.
///
/// In a blocking machine, the type is the context type of the machine with the
/// lifetimes `'ctx` and `'data` replaced by `'_`. The trait takes the context
/// with these two lifetimes as anonymous lifetimes, and a method of an impl that
/// has named lifetime parameters with the bound `'data: 'ctx` does not match
/// it. The associated type `<Self as Machine>::Context<'_, '_>` is not an
/// option either. The compiler does not know the bound for a context type that
/// has no lifetime, such as `()`, because it replaces the associated type by
/// the context type before it checks the bound.
///
/// The `async fn` of an awaitable machine needs the opposite. The compiler
/// rejects the anonymous form and the concrete type of the context in its
/// signature, and it accepts `Self::Context<'ctx, 'data>` with the named
/// lifetime parameters of the method, which [`mode::prefix`] declares. A
/// function of the user takes the context under any lifetimes, so that the call
/// of the function accepts the type.
fn context_type(model: &Model) -> TokenStream {
    if model.mode == Mode::Awaitable {
        return quote!(Self::Context<'ctx, 'data>);
    }

    model
        .context
        .as_ref()
        .map_or_else(|| quote!(()), |ty| anonymous_lifetimes(quote!(#ty)))
}

/// Replaces each lifetime `'ctx` and `'data` in `tokens` by `'_`.
fn anonymous_lifetimes(tokens: TokenStream) -> TokenStream {
    let mut result = TokenStream::new();
    let mut trees = tokens.into_iter().peekable();

    while let Some(tree) = trees.next() {
        match tree {
            TokenTree::Punct(quote) if quote.as_char() == '\'' => {
                let named = matches!(
                    trees.peek(),
                    Some(TokenTree::Ident(name)) if name == "ctx" || name == "data"
                );

                if named {
                    let name = trees.next();
                    let span = name.map_or_else(|| quote.span(), |name| name.span());

                    result.extend([
                        TokenTree::Punct(quote),
                        TokenTree::Ident(Ident::new("_", span)),
                    ]);
                } else {
                    result.extend([TokenTree::Punct(quote)]);
                }
            }
            TokenTree::Group(group) => {
                let mut inner = Group::new(group.delimiter(), anonymous_lifetimes(group.stream()));

                inner.set_span(group.span());
                result.extend([TokenTree::Group(inner)]);
            }
            other => result.extend([other]),
        }
    }

    result
}

/// Returns the error type of the machine: the type of the key `error`, or
/// `Never` for a machine that cannot fail.
fn error_type(model: &Model) -> TokenStream {
    model
        .error
        .as_ref()
        .map_or_else(|| quote!(::sotu::__private::Never), |ty| quote!(#ty))
}

// sotu[impl error.type]
/// Generates the answer of a method of `Behavior` that calls the function of
/// `call`.
///
/// The answer is the value of the call in `Ok`. If the function returns a
/// `Result`, the answer applies `?` to the value instead, which converts the
/// error of the function into the error type of the machine with `From`. The
/// `?` has the place of the return type of the function, because it is the
/// token that the compiler reports if the conversion does not exist.
fn answer_of(call: &Call) -> TokenStream {
    answer_with(call, call_of(call))
}

/// Generates the answer that applies `?` to `value`, the call of the function
/// of `call`, as [`answer_of`] does.
fn answer_with(call: &Call, value: TokenStream) -> TokenStream {
    let question = call.fallible.map(|span| quote::quote_spanned!(span=> ?));

    quote!(::core::result::Result::Ok(#value #question))
}

/// Generates the call of the function that `call` names, with the arguments
/// in the order of the parameters of the function.
///
/// If the function returns a `Result`, every token of the call has the place of
/// the return type. The compiler joins the places of the first and the last
/// token of an expression to the place that it reports. With one place for all
/// tokens, the joined place is the return type and not the attribute of the
/// machine. The names of the parameters keep the hygiene of the generated
/// code and take only the place.
fn call_of(call: &Call) -> TokenStream {
    call_in(call, None, "self")
}

/// Generates the call of the function that `call` names as `call_of` does, for
/// code that is not in an impl of the machine.
///
/// `owner` is the type that has the function, or `None` for `Self`. The
/// receiver is the name of the parameter that holds the machine, and the code
/// that calls the function declares this parameter with [`parameter`].
fn call_in(call: &Call, owner: Option<&syn::Type>, receiver: &str) -> TokenStream {
    let span = call.fallible.unwrap_or_else(Span::call_site);
    let owner = owner.map_or_else(
        || quote::quote_spanned!(span=> Self),
        |owner| quote::quote_spanned!(span=> <#owner>),
    );
    let mut function = call.function.clone();

    if call.fallible.is_some() {
        function.set_span(span);
    }

    let arguments = call.arguments.iter().map(|argument| match argument {
        Argument::Receiver if receiver == "self" => quote::quote_spanned!(span=> self),
        Argument::Receiver => {
            let name = parameter_at(receiver, true, span);

            quote::quote_spanned!(span=> #name)
        }
        Argument::Event => {
            let name = parameter_at("event", true, span);

            quote::quote_spanned!(span=> #name)
        }
        Argument::Context => {
            let name = parameter_at("context", true, span);

            quote::quote_spanned!(span=> #name)
        }
        Argument::Error => {
            let name = parameter_at("error", true, span);

            quote::quote_spanned!(span=> #name)
        }
        Argument::Effect => {
            let name = parameter_at("effect", true, span);

            quote::quote_spanned!(span=> #name)
        }
        Argument::Field(name) => {
            let mut name = name.clone();

            if call.fallible.is_some() {
                name.set_span(span);
            }

            quote::quote_spanned!(span=> #name)
        }
    });

    let awaiting = mode::awaiting(call, span);

    quote::quote_spanned!(span=> #owner::#function(#(#arguments),*) #awaiting)
}

/// Generates the function that starts the machine in a `const` context.
fn constructor(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let uninitialized = mode::uninitialized_path(model);

    quote! {
        impl #impl_generics #self_type #where_clause {
            /// Returns the machine without a configuration.
            ///
            /// Call `init` on the result to run the initial transition.
            pub const fn state_machine(self) -> #uninitialized<Self> {
                #uninitialized::new(self)
            }
        }
    }
}

#[cfg(test)]
mod tests;
