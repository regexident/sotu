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

use crate::analyze::{Argument, Call, Model, State};

/// Generates the `impl` block of the user and the items of the machine.
pub(crate) fn generate(model: &Model) -> TokenStream {
    let item = &model.item;
    let state_type = state_type(model);
    let event = event_type(model);
    let mut tokens = quote! {
        #item
        #state_type
    };

    tokens.extend(state_conversion(model));
    tokens.extend(state_node(model));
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
fn state_type(model: &Model) -> TokenStream {
    let variants = model.states.iter().map(|state| {
        let variant = &state.variant;

        if state.fields.is_empty() {
            quote!(#variant)
        } else {
            let fields = state.fields.iter().map(|field| {
                let (name, ty) = (&field.name, &field.ty);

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
    let generics = &model.generics;
    let where_clause = &generics.where_clause;

    quote! {
        #[allow(missing_docs)]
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

// uml[impl sm.core.simple-state]
/// Generates the structure of the states.
///
/// Each state is a leaf in the top region. It has no region of its own and
/// therefore no internal vertex and no internal transition, which is what makes
/// it a simple state.
fn state_node(model: &Model) -> TokenStream {
    let self_type = &model.item.self_ty;
    let (impl_generics, _, where_clause) = model.item.generics.split_for_impl();
    let state = state_path(model);

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::StateNode<#self_type>
            for #state #where_clause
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
    let effect = model
        .effect
        .as_ref()
        .map_or_else(|| quote!(()), |effect| effect.ty.to_token_stream());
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
            type CompositeState = ::sotu::__private::Never;
            type Choice = ::sotu::__private::Never;
            type SubmachineEntry = ::sotu::__private::Never;
            type History = ();
            type Event = #event;
            type Context<'ctx, 'data: 'ctx> = #context;
            type Effect = #effect;
            type Error = #error;
            type EntryPoint = ::sotu::__private::Never;
            type ExitPoint = ::sotu::__private::Never;

            fn initial() -> ::sotu::__private::Target<Self> {
                #initial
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
/// The machine has no composite state. Each call of a function is wrapped in
/// `Ok`. A machine whose error type is `Never` has no failure path.
///
/// The function `state_event` has one arm for each state, and the arm is one
/// call of the function of the state. A state whose function breaks a rule
/// answers `Unhandled`, so that the compiler reports no error that follows
/// from the one that the analysis reports. [`state_functions`] adds the
/// functions for the entry and exit behaviors and the completion functions.
///
/// The signatures name the types of the machine and not the associated types
/// of its traits. [`context_type`] gives the reason for the type of the
/// context.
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
        let answer = match handler {
            Some(call) => answer_of(call),
            None => quote!(::core::result::Result::Ok(
                ::sotu::__private::Outcome::Unhandled
            )),
        };

        quote!(#pattern => #answer)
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
    let unused_context = parameter("context", false);
    let state_functions = state_functions(model);
    let recovery = recovery_function(model);
    let effect = effect_function(model);

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::blocking::Behavior for #self_type #where_clause {
            fn state_event(
                &mut self,
                state: &mut #state,
                #event_name: &#event,
                #context_name: &mut #context,
            ) -> ::core::result::Result<::sotu::__private::Outcome<Self>, #error> {
                #selection
            }

            #(#state_functions)*

            fn composite_event(
                &mut self,
                composite: ::sotu::__private::Never,
                _event: &#event,
                #unused_context: &mut #context,
            ) -> ::core::result::Result<::sotu::__private::Outcome<Self>, #error> {
                match composite {}
            }

            #effect

            #recovery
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

    quote! {
        fn effect(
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

    Some(quote! {
        fn recovery(
            &mut self,
            #error_name: &#error,
            #context_name: &mut #context,
        ) -> ::core::option::Option<::sotu::__private::Target<Self>> {
            ::core::option::Option::Some(#value)
        }
    })
}

// MARK: State functions

/// The method of `Behavior` for one kind of function of a state.
struct StateFunction {
    /// The name of the method.
    name: &'static str,

    /// The type that the method returns in `Ok`.
    output: TokenStream,

    /// The answer for a state that declares no such function.
    default: TokenStream,

    /// Returns the call of the function that the state declares.
    call: fn(&State) -> Option<&Call>,
}

// uml[impl sm.entry.state-entry-behavior]
// uml[impl sm.entry.state-exit-behavior]
// uml[impl sm.trans.completion-simple-state]
/// Generates the methods for the entry behaviors, the exit behaviors and the
/// completion functions of the states.
///
/// A method exists only if a state declares a function of its kind, and it has
/// an arm for each state that does. The other states get the answer of the
/// default method, which is the arm `_`. The arm is left out if all states have
/// the function, because the compiler warns about an arm that no value reaches.
fn state_functions(model: &Model) -> Vec<TokenStream> {
    let functions = [
        StateFunction {
            name: "state_entry",
            output: quote!(()),
            default: quote!(()),
            call: |state| state.entry.as_ref(),
        },
        StateFunction {
            name: "state_exit",
            output: quote!(()),
            default: quote!(()),
            call: |state| state.exit.as_ref(),
        },
        StateFunction {
            name: "state_completion",
            output: quote!(::sotu::__private::Outcome<Self>),
            default: quote!(::sotu::__private::Outcome::Unhandled),
            call: |state| state.completion.as_ref(),
        },
    ];

    functions
        .iter()
        .filter_map(|function| state_function(model, function))
        .collect()
}

/// Generates one method of [`state_functions`], or `None` if no state declares
/// a function of its kind.
fn state_function(model: &Model, function: &StateFunction) -> Option<TokenStream> {
    let declared: Vec<_> = model
        .states
        .iter()
        .filter_map(|state| (function.call)(state).map(|call| (state, call)))
        .collect();

    if declared.is_empty() {
        return None;
    }

    let name = Ident::new(function.name, Span::call_site());
    let output = &function.output;
    let state = state_path(model);
    let context = context_type(model);
    let takes_context = declared
        .iter()
        .any(|(_, call)| call.arguments.contains(&Argument::Context));
    let context_name = parameter("context", takes_context);
    let arms = declared.iter().map(|(state, call)| {
        let pattern = state_pattern(state, Some(call));
        let answer = answer_of(call);

        quote!(#pattern => #answer)
    });
    let default = &function.default;
    let fallback = (declared.len() < model.states.len())
        .then(|| quote!(_ => ::core::result::Result::Ok(#default),));
    let error = error_type(model);

    Some(quote! {
        fn #name(
            &mut self,
            state: &mut #state,
            #context_name: &mut #context,
        ) -> ::core::result::Result<#output, #error> {
            match state {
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
/// The type is the context type of the machine with the lifetimes `'ctx` and
/// `'data` replaced by `'_`. The trait takes the context with these two
/// lifetimes as anonymous lifetimes, and a method of an impl that has named
/// lifetime parameters with the bound `'data: 'ctx` does not match it. The
/// associated type `<Self as Machine>::Context<'_, '_>` is not an option
/// either. The compiler does not know the bound for a context type that has no
/// lifetime, such as `()`, because it replaces the associated type by the
/// context type before it checks the bound.
fn context_type(model: &Model) -> TokenStream {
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
    let value = call_of(call);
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
    let span = call.fallible.unwrap_or_else(Span::call_site);
    let mut function = call.function.clone();

    if call.fallible.is_some() {
        function.set_span(span);
    }

    let arguments = call.arguments.iter().map(|argument| match argument {
        Argument::Receiver => quote::quote_spanned!(span=> self),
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

    quote::quote_spanned!(span=> Self::#function(#(#arguments),*))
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
