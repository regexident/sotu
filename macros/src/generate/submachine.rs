//! The items of the submachine states.
//!
//! A submachine state runs a child machine. The state has a unit variant of
//! `State`, and the field of the parent holds the child with its configuration.
//! For each submachine state that has a child, the generator writes these
//! items:
//!
//! - a variant of the hidden enum `SubmachineEntry`, which names the state as
//!   the target of `Target::submachine`
//! - the two functions that return such a target, as associated functions of
//!   `State`: one for the default entry of the child, and one with the suffix
//!   `_via` for an entry point of the child
//! - a hidden unit type that implements the `Binding` of the library for the
//!   state
//! - one arm in each function of `Behavior` that runs an operation on the
//!   child, and three arms in the function that enters it
//! - one arm for the state in the function `discard_submachine` of `Machine`,
//!   which calls `Submachine::discard` for the field of the state
//! - one call of `Submachine::reset` for the field of the state in the function
//!   `reset_submachines` of `Machine`
//!
//! A submachine state without a child has no `machine` or no `field`. The
//! analysis reports it, and the generator writes only its variant of `State`.
//! The code of a machine that has no submachine state does not change.
//!
//! The tokens that name the child have the place of the value of the key
//! `machine`, so that the compiler reports a child that does not fit the parent
//! at this value. A child that has the wrong mode, a child whose events the
//! parent does not carry, in a state without the key `events`, and a child
//! whose error the parent cannot convert are these cases.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::Ident;
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use super::{
    Argument, answer_with, call_in, context_type, error_type, event_type, mode, parameter,
    parameter_at, parent_body, state_path,
};
use crate::analyze::{Mode, Model, Projection, State, Submachine};

/// A submachine state that has a child.
pub(super) struct Bound<'model> {
    pub(super) state: &'model State,
    pub(super) child: &'model Submachine,
}

/// Returns the submachine states that have a child, in source order.
pub(super) fn bound(model: &Model) -> Vec<Bound<'_>> {
    model
        .states
        .iter()
        .filter_map(|state| {
            state
                .submachine
                .as_ref()
                .map(|child| Bound { state, child })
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

/// Returns the name of the unit type that implements `Binding` for `state`.
fn binding_name(state: &State, span: Span) -> Ident {
    Ident::new(&format!("{}Binding", state.variant), span)
}

/// Returns the associated type `name` of the trait `Machine` for the child, as
/// `<Child as Machine>::name`.
fn child_type(child: &Submachine, name: &str) -> TokenStream {
    let machine = &child.machine;
    let name = Ident::new(name, place(child));

    quote_spanned!(place(child)=> <#machine as ::sotu::__private::Machine>::#name)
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

/// Generates the items of the impl of `Machine` that belong to submachine
/// states: the methods `submachine_parent`, `discard_submachine` and
/// `reset_submachines`.
pub(super) fn machine_items(model: &Model) -> TokenStream {
    let parent = entry_parent(model);
    let discard = discard_submachine(model);
    let reset = reset_submachines(model);

    quote! {
        #parent

        #discard

        #reset
    }
}

// sotu[impl submachine.encapsulation]
/// Generates the method `discard_submachine` of `Machine`, or `None` if the
/// machine has no submachine state with a child. The default method asserts.
///
/// The method has one arm for each submachine state, which calls
/// `Submachine::discard` on the field of the state. The engine calls it with the
/// active leaf at each place where the machine drops the leaf without the exit
/// behaviors, because the leaf is a unit variant and its drop does not reach the
/// child. A state that is no submachine state is a logic error of the caller. A
/// debug build asserts this, and a release build does nothing. The call has the
/// span of the field, so that the compiler reports a field that has another
/// type than `Submachine` of the child there.
pub(super) fn discard_submachine(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);

    if bound.is_empty() {
        return None;
    }

    let all = bound.len() == model.states.len();
    let state = state_path(model);
    let name = parameter("state", true);
    let arms = bound.iter().map(|bound| {
        let (variant, field) = (&bound.state.variant, &bound.child.field);

        quote_spanned!(field.span()=> State::#variant => ::sotu::__private::Submachine::discard(&mut self.#field))
    });
    let other = (!all).then(|| {
        quote! {
            _ => ::core::debug_assert!(
                false,
                "only a submachine state has a submachine to discard"
            ),
        }
    });

    Some(quote! {
        fn discard_submachine(&mut self, #name: &#state) {
            match #name {
                #(#arms,)*
                #other
            }
        }
    })
}

/// Generates the method `reset_submachines` of `Machine`, or `None` if the
/// machine has no submachine state with a child. The default method does
/// nothing.
///
/// The method calls `Submachine::reset` on the field of each submachine state.
/// The engine calls it before the initial transition of a root machine and at
/// each end of a run. It cannot find the fields from the configuration, because
/// a reset has to clear also the field of a submachine state that is not
/// active. The call has the span of the field, so that the compiler reports a
/// field that has another type than `Submachine` of the child there.
pub(super) fn reset_submachines(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);

    if bound.is_empty() {
        return None;
    }

    let resets = bound.iter().map(|bound| {
        let field = &bound.child.field;

        quote_spanned!(field.span()=> ::sotu::__private::Submachine::reset(&mut self.#field);)
    });

    Some(quote! {
        fn reset_submachines(&mut self) {
            #(#resets)*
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

// uml[impl sm.sub.entry-via-entry-point]
// uml[impl sm.sub.entry-reference-target]
// uml[impl sm.sub.connection-point-reference]
// uml[impl sm.sub.connection-point-matching]
/// Generates the associated functions of `State` that return the targets of
/// the submachine states, or `None` if the machine has no submachine state
/// with a child.
///
/// The function of a state has the name of the function of the user. Its target
/// enters the submachine state through the default entry of the child, as a
/// target that names the variant does. The function with the suffix `_via`
/// takes an entry point of the child by value, and its target enters the child
/// through this entry point. The type of the parameter is the entry point type
/// of the child, so that the compiler rejects an entry point of another
/// machine. The impl names the generic parameters of `State`, so that the
/// machine type of a generic block has to use only parameters that the fields
/// of its states mention.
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
        // A raw identifier such as `r#type` has no suffix, so that the name of
        // the new function starts from the name without the prefix.
        let via = Ident::new(&format!("{}_via", function.unraw()), function.span());
        let entry_point = child_type(bound.child, "EntryPoint");
        let by_default = format!(
            "Returns the target that enters the submachine state `{variant}` \
             through the default entry of its child."
        );
        let through = format!(
            "Returns the target that enters the submachine state `{variant}` \
             through the entry point `entry_point` of its child."
        );

        quote! {
            #[doc = #by_default]
            #visibility fn #function() -> ::sotu::__private::Target<#self_type> {
                ::sotu::__private::Target::submachine(
                    SubmachineEntry::#variant(::core::option::Option::None),
                )
            }

            // A child without entry points has the entry point type `Never`,
            // so that no caller can use the function. The user did not write
            // the function, so the lint `dead_code` must not report it.
            #[doc = #through]
            #[allow(dead_code, reason = "the child may have no entry point")]
            #visibility fn #via(
                entry_point: #entry_point,
            ) -> ::sotu::__private::Target<#self_type> {
                ::sotu::__private::Target::submachine(
                    SubmachineEntry::#variant(::core::option::Option::Some(entry_point)),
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

// MARK: Binding

/// The tokens in which the blocking and the awaitable `Binding` differ.
struct Flavor {
    /// The path of the module of the operations of the library.
    operations: TokenStream,

    /// The path of the trait `Binding`.
    binding: TokenStream,
}

/// Returns the tokens of the engine of the mode of the machine.
fn flavor(model: &Model) -> Flavor {
    match model.mode {
        Mode::Blocking => Flavor {
            operations: quote!(::sotu::__private::submachine::blocking),
            binding: quote!(::sotu::__private::submachine::blocking::Binding),
        },
        Mode::Awaitable => Flavor {
            operations: quote!(::sotu::__private::submachine::awaitable),
            binding: quote!(::sotu::__private::submachine::awaitable::Binding),
        },
    }
}

/// Generates the unit type of each submachine state with a child, and its impl
/// of `Binding`. The result is empty for a machine without such a state.
///
/// The type is private and hidden. Only the impl of `Behavior` names it. The
/// impl gives the library the child of the state and the field that holds it.
pub(super) fn bindings(model: &Model) -> TokenStream {
    let mut tokens = TokenStream::new();

    for bound in bound(model) {
        tokens.extend(binding(model, &bound));
    }

    tokens
}

// sotu[impl submachine.field+2]
// uml[impl sm.sub.distinct-instantiation]
// sotu[impl submachine.events]
// sotu[impl submachine.modes]
/// Generates the unit type of one submachine state and its impl of `Binding`.
///
/// The functions `submachine` and `submachine_mut` return the field that the key
/// `field` names, so that each submachine state owns its child for the whole
/// life of the parent, also if two states have the same child type. The field
/// holds the data, the configuration and the history of the child. The type
/// `Events` is the map that reads the events of the parent: the type of the key
/// `events`, or `Probe`, which needs a parent that carries the events of the
/// child. The child has to be a machine of the mode of the parent or, in an
/// awaitable parent, a blocking machine. The `Binding` of the mode requires it.
///
/// The functions `entry` and `exit` call the functions that the keys `entry`
/// and `exit` name. A state without these keys keeps the default functions.
fn binding(model: &Model, bound: &Bound<'_>) -> TokenStream {
    let Flavor { binding: path, .. } = flavor(model);
    let span = place(bound.child);
    let machine = &bound.child.machine;
    let field = &bound.child.field;
    let name = binding_name(bound.state, bound.state.variant.span());
    let self_type = &model.item.self_ty;
    let (impl_generics, _, _) = model.item.generics.split_for_impl();
    let where_clause = binding_where(model, bound);
    let submachine = quote_spanned!(span=> ::sotu::__private::Submachine<#machine>);
    let events = bound.child.events.as_ref().map_or_else(
        || quote_spanned!(span=> ::sotu::__private::Probe),
        |events| quote!(#events),
    );
    let context = context_function(model, bound);
    let behaviors = behavior_functions(model, bound);
    let continuation = continuation_functions(model, bound);

    quote! {
        #[doc(hidden)]
        struct #name;

        #[automatically_derived]
        impl #impl_generics #path<#self_type> for #name #where_clause {
            type Child = #machine;
            type Events = #events;

            fn submachine(parent: &#self_type) -> &#submachine {
                &parent.#field
            }

            fn submachine_mut(parent: &mut #self_type) -> &mut #submachine {
                &mut parent.#field
            }

            #context

            #continuation

            #behaviors
        }
    }
}

// uml[impl sm.sub.exit-point-inverse]
/// Returns the where clause of the impl of `Binding` for `bound`.
///
/// The clause has the predicates of the block of the user. A submachine state
/// without the key `exit_point` adds the predicate that the exit point type of
/// the child is `WithoutExitPoints`, so that the compiler rejects a child that
/// has exit points. The predicate has the place of the value of the key
/// `machine`, so that the compiler reports the child there.
fn binding_where(model: &Model, bound: &Bound<'_>) -> TokenStream {
    let existing: Vec<_> = model
        .item
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| clause.predicates.iter())
        .collect();
    let without = bound.child.continuation.is_none().then(|| {
        let exit_point = child_type(bound.child, "ExitPoint");

        quote_spanned!(place(bound.child)=> #exit_point: ::sotu::__private::submachine::WithoutExitPoints)
    });

    if existing.is_empty() && without.is_none() {
        return TokenStream::new();
    }

    quote!(where #(#existing,)* #without)
}

// sotu[impl submachine.context]
/// Generates the function `context` of `Binding` for a submachine state.
///
/// Without the key `context`, the child receives the context of the parent, so
/// that the two context types are the same. With the key, the function is one
/// call of the function of the user, which borrows the context of the child from
/// the context of the parent. The call has the place of the value of the key, so
/// that the compiler reports a function of another shape there. A function that
/// the analysis did not find has a body that never returns, which the analysis
/// reports as an error.
fn context_function(model: &Model, bound: &Bound<'_>) -> TokenStream {
    let self_type = &model.item.self_ty;
    let child_context = child_type_with(bound.child, "Context", quote!(<'ctx, 'data>));
    let (name, body) = match &bound.child.context {
        None => {
            let name = parameter("context", true);
            let body = quote!(#name);

            (name, body)
        }
        Some(Projection {
            function: Some(function),
        }) => {
            let span = function.span();
            let argument = parameter_at("context", true, span);

            (
                parameter("context", true),
                quote_spanned!(span=> <#self_type>::#function(#argument)),
            )
        }
        Some(Projection { function: None }) => (parameter("context", false), quote!(loop {})),
    };

    quote! {
        fn context<'a, 'ctx, 'data: 'ctx>(
            #name: &'a mut <#self_type as ::sotu::__private::Machine>::Context<'ctx, 'data>,
        ) -> &'a mut #child_context {
            #body
        }
    }
}

/// Returns the type of the context in the signature of a function of a binding.
fn parent_context(model: &Model) -> TokenStream {
    match model.mode {
        Mode::Blocking => context_type(model),
        Mode::Awaitable => {
            let self_type = &model.item.self_ty;

            quote!(<#self_type as ::sotu::__private::Machine>::Context<'ctx, 'data>)
        }
    }
}

// uml[impl sm.sub.exit-point-inverse]
// uml[impl sm.sub.exit-reference-source]
// uml[impl sm.meta.submachine-connection-matching]
// sotu[impl submachine.continuation]
/// Generates the function `exit_point` of `Binding` for a submachine state, or
/// nothing if the state has no key `exit_point`.
///
/// The function is one call of the continuation, which takes the exit point of
/// the child by value and returns the target of the parent, as `entry_point`
/// does for an entry point. It is a plain function in both modes, because the
/// continuation reads no state and does not wait. A continuation that the
/// analysis rejected has a body that never returns, which the analysis reports as
/// an error.
fn continuation_functions(model: &Model, bound: &Bound<'_>) -> TokenStream {
    let Some(continuation) = &bound.child.continuation else {
        return TokenStream::new();
    };
    let self_type = &model.item.self_ty;
    let exit_point = child_type(bound.child, "ExitPoint");
    let (point_name, body) = match &continuation.call {
        Some(call) => (
            parameter("exit_point", call.arguments.contains(&Argument::ExitPoint)),
            call_in(call, Some(self_type), "parent"),
        ),
        None => (parameter("exit_point", false), quote!(loop {})),
    };

    quote! {
        fn exit_point(#point_name: #exit_point) -> ::sotu::__private::Target<#self_type> {
            #body
        }
    }
}

/// Returns the associated type `name` of the trait `Machine` for the child, with
/// the generic arguments `arguments`.
fn child_type_with(child: &Submachine, name: &str, arguments: TokenStream) -> TokenStream {
    let machine = &child.machine;
    let name = Ident::new(name, place(child));

    quote_spanned!(place(child)=> <#machine as ::sotu::__private::Machine>::#name #arguments)
}

/// Generates the functions `entry` and `exit` of `Binding` for a submachine
/// state. A function exists only if the state names a function of its kind.
fn behavior_functions(model: &Model, bound: &Bound<'_>) -> TokenStream {
    let self_type = &model.item.self_ty;
    let error = error_type(model);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);
    let context = parent_context(model);
    let functions = [("entry", &bound.state.entry), ("exit", &bound.state.exit)];
    let mut tokens = TokenStream::new();

    for (name, call) in functions {
        let Some(call) = call else {
            continue;
        };
        let name = Ident::new(name, Span::call_site());
        let parent_name = parameter("parent", call.arguments.contains(&Argument::Receiver));
        let context_name = parameter("context", call.arguments.contains(&Argument::Context));
        let answer = answer_with(call, call_in(call, Some(self_type), "parent"));

        tokens.extend(quote! {
            #asyncness fn #name #generics (
                #parent_name: &mut #self_type,
                #context_name: &mut #context,
            ) -> ::core::result::Result<(), #error> {
                #answer
            }
        });
    }

    tokens
}

// MARK: Operations

/// Generates the functions of `Behavior` that run the operations of the library
/// on the child of the active submachine state, or `None` for a machine that
/// has no submachine state with a child.
///
/// Each function has one arm for each submachine state, which is one call of an
/// operation with the binding of the state. The function `submachine_enter` has
/// one arm for each case of `Entrance`, so that an entry point reaches the
/// operation `enter` and a deep history restore reaches the operation
/// `restore`. The other states get the answer of the default function: the event
/// stays unhandled, the state enters as it is, nothing exits and the state is
/// not complete. The arm `_` is left out if every state of the machine is a
/// submachine state, because the compiler warns about an arm that no value
/// reaches. The path of each call has the place of the key `machine`.
pub(super) fn operations(model: &Model) -> Option<TokenStream> {
    let bound = bound(model);

    if bound.is_empty() {
        return None;
    }

    let event = event_type(model);
    let state = state_path(model);
    let context = context_type(model);
    let error = error_type(model);
    let results = quote!(::sotu::__private::submachine);
    let mode::Prefix {
        asyncness,
        generics,
    } = mode::prefix(model);
    let all = bound.len() == model.states.len();
    let context_name = parameter("context", true);
    let event_name = parameter("event", true);
    let state_name = parameter("state", true);
    let entrance_name = parameter("entrance", true);
    let entry_point_name = parameter("entry_point", true);

    let dispatch_arms = bound.iter().map(|bound| {
        let variant = &bound.state.variant;
        let call = operation(model, bound, "dispatch", quote!(#event_name, #context_name));

        quote!(State::#variant => #call)
    });
    let enter_arms = bound.iter().map(|bound| {
        let variant = &bound.state.variant;
        let by_default = operation(
            model,
            bound,
            "enter",
            quote!(State::#variant, ::core::option::Option::None, #context_name),
        );
        let through = operation(
            model,
            bound,
            "enter",
            quote!(State::#variant, #entry_point_name, #context_name),
        );

        let restored = operation(
            model,
            bound,
            "restore",
            quote!(State::#variant, #context_name),
        );

        quote! {
            #results::Entrance::State(State::#variant) => #by_default,
            #results::Entrance::Entry(SubmachineEntry::#variant(#entry_point_name)) => #through,
            #results::Entrance::Restored(State::#variant) => #restored
        }
    });
    let exit_arms = bound.iter().map(|bound| {
        let variant = &bound.state.variant;
        let call = operation(model, bound, "exit", quote!(#context_name));

        quote!(State::#variant => #call)
    });
    let other = (!all).then(|| quote!(_ => ::core::result::Result::Ok(()),));
    let completed_arms = bound.iter().map(|bound| {
        let variant = &bound.state.variant;
        let operations = flavor(model).operations;
        let binding = binding_name(bound.state, place(bound.child));
        let completed = Ident::new("completed", place(bound.child));
        let path = quote_spanned!(place(bound.child)=> #operations::#completed::<#binding, Self>);

        quote!(State::#variant => #path(self))
    });
    let keep = (!all).then(|| {
        quote! {
            #results::Entrance::State(#state_name)
            | #results::Entrance::Restored(#state_name) => ::core::result::Result::Ok(
                #results::Entered::State(#state_name)
            ),
        }
    });
    let not_complete = (!all).then(|| quote!(_ => false,));
    let unhandled = (!all).then(|| {
        quote! {
            _ => ::core::result::Result::Ok(#results::Dispatched::Unhandled(#event_name)),
        }
    });

    Some(quote! {
        #asyncness fn submachine_dispatch #generics (
            &mut self,
            #state_name: &#state,
            #event_name: #event,
            #context_name: &mut #context,
        ) -> ::core::result::Result<
            #results::Dispatched<Self>,
            #results::DispatchFailure<Self>,
        > {
            match #state_name {
                #(#dispatch_arms,)*
                #unhandled
            }
        }

        #asyncness fn submachine_enter #generics (
            &mut self,
            #entrance_name: #results::Entrance<Self>,
            #context_name: &mut #context,
        ) -> ::core::result::Result<
            #results::Entered<Self>,
            #results::EnterFailure<Self>,
        > {
            match #entrance_name {
                #(#enter_arms,)*
                #keep
            }
        }

        #asyncness fn submachine_exit #generics (
            &mut self,
            #state_name: &#state,
            #context_name: &mut #context,
        ) -> ::core::result::Result<(), #error> {
            match #state_name {
                #(#exit_arms,)*
                #other
            }
        }

        fn submachine_completed(&self, #state_name: &#state) -> bool {
            match #state_name {
                #(#completed_arms,)*
                #not_complete
            }
        }
    })
}

/// Generates the call of the operation `name` of the library with the binding of
/// `bound`. The first argument is the receiver of the parent, and `arguments`
/// are the others.
///
/// The path of the call and the receiver have the place of the key `machine`,
/// so that a bound that the operation needs and the child or the parent does
/// not meet is reported there. The compiler blames the argument whose type has
/// the missing bound. The call of an operation of an awaitable machine is
/// awaited.
fn operation(model: &Model, bound: &Bound<'_>, name: &str, arguments: TokenStream) -> TokenStream {
    let span = place(bound.child);
    let Flavor { operations, .. } = flavor(model);
    let name = Ident::new(name, span);
    let binding = binding_name(bound.state, span);

    match model.mode {
        Mode::Blocking => {
            let path = quote_spanned!(span=> #operations::#name::<#binding, _>);

            quote_spanned!(span=> #path(self, #arguments))
        }
        // The third parameter is the mode of the child, which the compiler
        // infers from the child.
        Mode::Awaitable => {
            let path = quote_spanned!(span=> #operations::#name::<#binding, _, _>);

            quote_spanned!(span=> #path(self, #arguments).await)
        }
    }
}
