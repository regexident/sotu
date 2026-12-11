//! Turn the lowered machine into tokens.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{
    Attribute, Expr, GenericParam, Generics, Path, PathArguments, Token, Type, parse_quote,
    parse_quote_spanned,
};

use crate::analyze::{HooksModel, InitialSource, Mode};
use crate::lower::{
    ActionArmIr, ActionDispatchIr, ArmIr, CallIr, DispatchIr, ExitRecordIr, ExitRecordNames,
    FieldIr, Ir, MachineIr, MountActionIr, MountIr, NodeTypeIr, ParentArmIr, ParentDispatchIr,
    ParentFieldIr, ParentIr, PatternIr, StateEnumIr, SuperstateIr, SuperstateVariantIr,
    generated_ident,
};

// MARK: Generation

/// Generate the impl block, the node enums and the trait implementations of a machine.
///
/// The traits are those of `sotu::blocking` or of `sotu::awaitable`, as
/// [`Ir::mode`] selects. A blocking machine calls its mounted children through
/// the blocking traits and so can mount blocking children only. An awaitable
/// machine calls them through `AwaitableSubmachine` and awaits every call, so
/// it can mount children of either mode.
pub(crate) fn generate(ir: &Ir) -> TokenStream {
    let mode = ir.mode;
    let item = &ir.item;
    let mounts = &ir.mounts;

    let state_enum = ir
        .state_enum
        .as_ref()
        .map(|state_enum_ir| state_enum(state_enum_ir, mounts));

    let superstate_enum = ir
        .superstate
        .as_ref()
        .map(|superstate| superstate_enum(superstate, mounts));

    let exit_records = ir
        .exit_records
        .as_ref()
        .map(|records| exit_record_items(&ir.machine, mounts, records));

    let machine = machine_impl(&ir.machine, ir.exit_records.as_ref());
    let into_state_machine = into_state_machine_impl(ir);
    let dispatch = dispatch_impl(&ir.dispatch, mounts, mode);

    let superstate_dispatch = ir
        .superstate
        .as_ref()
        .map(|superstate| superstate_dispatch_impl(superstate, mounts, mode));

    let submachine = submachine_impls(&ir.machine, mode);
    let boundary = awaitable_boundary_impl(ir);
    let projection = projection_impl(&ir.machine, mounts, mode);

    quote! {
        #item

        #state_enum

        #superstate_enum

        #exit_records

        #machine

        #into_state_machine

        #dispatch

        #superstate_dispatch

        #submachine

        #boundary

        #projection
    }
}

// MARK: Modes

/// Return the module of `sotu` whose traits a machine of `mode` implements.
fn mode_module(mode: Mode) -> TokenStream {
    match mode {
        Mode::Blocking => quote!(::sotu::blocking),
        Mode::Awaitable => quote!(::sotu::awaitable),
    }
}

/// Generate the return type of a trait method whose blocking form returns
/// `output`, or nothing for `None`.
///
/// An awaitable method returns a future of the same output instead.
fn method_output(mode: Mode, output: Option<&TokenStream>) -> Option<TokenStream> {
    match (mode, output) {
        (Mode::Blocking, Some(output)) => Some(quote!(-> #output)),
        (Mode::Blocking, None) => None,
        (Mode::Awaitable, Some(output)) => {
            Some(quote!(-> impl ::core::future::Future<Output = #output>))
        }
        (Mode::Awaitable, None) => Some(quote!(-> impl ::core::future::Future<Output = ()>)),
    }
}

/// Generate the body of a handler or action method from the blocking `body`.
///
/// An awaitable method wraps `body` in an `async move` block, which takes the
/// method's references along, so the returned future borrows the node, the
/// shared storage, the event and the context for as long as it runs.
fn method_body(mode: Mode, body: TokenStream) -> TokenStream {
    match mode {
        Mode::Blocking => body,
        Mode::Awaitable => quote!(async move { #body }),
    }
}

// MARK: State Enum

fn state_enum(state_enum: &StateEnumIr, mounts: &[MountIr]) -> TokenStream {
    let name = &state_enum.ty.name;
    let generics = &state_enum.ty.generics;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let visibility = &state_enum.visibility;
    let derives = derive_attribute(&state_enum.derives);

    let variants = state_enum
        .variants
        .iter()
        .map(|variant| enum_variant(&variant.docs, &variant.name, &variant.fields))
        .chain(
            mounts
                .iter()
                .map(|mount| mount_variant(mount, &mount.state_type)),
        );

    let mount_constructors = mounts.iter().map(|mount| {
        let MountIr {
            docs,
            variant,
            constructor,
            state_type,
            ..
        } = mount;

        quote! {
            #(#docs)*
            #[doc = ""]
            #[doc = " Return the state that enters the mounted machine at the arbitrary leaf"]
            #[doc = " `state`, bypassing its initial transition and its entry points."]
            #[doc = ""]
            #[doc = " This extends UML and weakens the encapsulation of the mounted machine,"]
            #[doc = " whose parent names one of its leaves. It exists so that history kept by"]
            #[doc = " the parent can restore the configuration of the mounted machine."]
            #visibility fn #constructor(state: #state_type) -> Self {
                Self::#variant(state)
            }
        }
    });

    let constructors = state_enum.variants.iter().map(|variant| {
        let constructor = &variant.constructor;
        let variant_name = &variant.name;

        let parameters = variant
            .fields
            .iter()
            .filter(|field| field.default.is_none())
            .map(|FieldIr { name, ty, .. }| quote!(#name: #ty));

        let initializers = variant
            .fields
            .iter()
            .map(|field| field_initializer(&field.name, field.default.as_ref()));

        quote! {
            #visibility fn #constructor(#(#parameters),*) -> Self {
                Self::#variant_name {
                    #(#initializers),*
                }
            }
        }
    });

    quote! {
        #derives
        #visibility enum #name #generics #where_clause {
            #(#variants,)*
        }

        impl #impl_generics #name #type_generics #where_clause {
            #(#constructors)*

            #(#mount_constructors)*
        }
    }
}

/// Generate the tuple variant of `mount` that holds a value of type `ty`.
fn mount_variant(mount: &MountIr, ty: &Type) -> TokenStream {
    let MountIr { docs, variant, .. } = mount;

    quote! {
        #(#docs)*
        #variant(#ty)
    }
}

/// Return the tokens that name the state enum with its parameters, as in `State<T>`.
fn state_type(ty: &NodeTypeIr) -> TokenStream {
    let name = &ty.name;
    let (_, type_generics, _) = ty.generics.split_for_impl();

    quote!(#name #type_generics)
}

/// Generate the `#[derive(...)]` attribute of a node enum, or nothing without `derives`.
fn derive_attribute(derives: &[Path]) -> Option<TokenStream> {
    (!derives.is_empty()).then(|| quote!(#[derive(#(#derives),*)]))
}

fn enum_variant(docs: &[Attribute], name: &Ident, fields: &[FieldIr]) -> TokenStream {
    let field_names = fields.iter().map(|field| &field.name);
    let field_types = fields.iter().map(|field| &field.ty);

    quote! {
        #(#docs)*
        #name {
            #(#field_names: #field_types),*
        }
    }
}

/// Generate `name` in shorthand, or `name: value` when the field has its own value.
fn field_initializer(name: &Ident, value: Option<&Expr>) -> TokenStream {
    match value {
        Some(value) => quote!(#name: #value),
        None => quote!(#name),
    }
}

// MARK: Superstate Enum

/// Return whether the superstate enum declares `'sub`, which is then its first parameter.
fn has_lifetime(ty: &NodeTypeIr) -> bool {
    matches!(
        ty.generics.params.first(),
        Some(GenericParam::Lifetime(parameter)) if parameter.lifetime.ident == "sub"
    )
}

/// Return the tokens that name the superstate enum with its parameters, using
/// `lifetime` in place of `'sub`, as in `Superstate<'_, T>`.
fn superstate_type(ty: &NodeTypeIr, lifetime: &TokenStream) -> TokenStream {
    let name = &ty.name;

    if ty.generics.params.is_empty() {
        return quote!(#name);
    }

    let arguments = ty.generics.params.iter().map(|parameter| match parameter {
        GenericParam::Lifetime(parameter) if parameter.lifetime.ident == "sub" => lifetime.clone(),
        GenericParam::Lifetime(parameter) => parameter.lifetime.to_token_stream(),
        GenericParam::Type(parameter) => parameter.ident.to_token_stream(),
        GenericParam::Const(parameter) => parameter.ident.to_token_stream(),
    });

    quote!(#name<#(#arguments),*>)
}

fn superstate_enum(superstate: &SuperstateIr, mounts: &[MountIr]) -> TokenStream {
    let name = &superstate.ty.name;
    let generics = &superstate.ty.generics;
    let where_clause = &generics.where_clause;
    let elided = superstate_type(&superstate.ty, &quote!('_));
    let shared_storage = &superstate.shared_storage;
    let constructor_generics = &superstate.constructor_generics;
    let constructor_where_clause = &constructor_generics.where_clause;
    let visibility = &superstate.visibility;
    let derives = derive_attribute(&superstate.derives);

    let variants = superstate
        .variants
        .iter()
        .map(|variant| enum_variant(&variant.docs, &variant.name, &variant.fields))
        .chain(
            mounts
                .iter()
                .map(|mount| mount_variant(mount, &mount.superstate_type)),
        );

    // A mount names itself and enters the initial state of the child.
    let state_name = &superstate.state.name;

    // A superstate constructor names the superstate itself and enters it at the
    // leaf of its initial transition.
    let initial_states = superstate.variants.iter().filter_map(|variant| {
        let constructor = &variant.constructor;
        let depth = variant.depth;

        let body = match variant.initial.as_ref()? {
            InitialSource::Function(function) => {
                initial_function_target(shared_storage, state_name, variant, function)
            }
            InitialSource::Expression(expression) => quote! {
                ::sotu::private::composite_target::<#shared_storage>(
                    ::sotu::StateTarget::into_leaf(
                        ::core::convert::Into::<::sotu::StateTarget<#shared_storage>>::into(
                            #expression
                        )
                    ),
                    #depth,
                )
            },
        };

        Some((constructor, body))
    });

    let mount_states = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            constructor,
            machine,
            depth,
            ..
        } = mount;

        let body = quote! {
            ::sotu::private::composite_target::<#shared_storage>(
                #state_name::#variant(
                    ::sotu::StateTarget::into_leaf(<#machine as ::sotu::Machine>::initial())
                ),
                #depth,
            )
        };

        (constructor, body)
    });

    let entry_constructors = mounts
        .iter()
        .map(|mount| entry_point_constructor(superstate, mount));

    let constructors: Vec<TokenStream> = initial_states
        .chain(mount_states)
        .map(|(constructor, body)| {
            quote! {
                #visibility fn #constructor #constructor_generics()
                    -> ::sotu::StateTarget<#shared_storage>
                #constructor_where_clause
                {
                    #body
                }
            }
        })
        .chain(entry_constructors)
        .collect();

    let constructor_impl = (!constructors.is_empty()).then(|| {
        // The impl names the enum with `'_`, so it declares every parameter but `'sub`.
        let mut impl_generics = generics.clone();

        if has_lifetime(&superstate.ty) {
            impl_generics.params = impl_generics.params.into_iter().skip(1).collect();
        }

        let (impl_generics, _, _) = impl_generics.split_for_impl();

        quote! {
            impl #impl_generics #elided #where_clause {
                #(#constructors)*
            }
        }
    });

    quote! {
        #derives
        #visibility enum #name #generics #where_clause {
            #(#variants,)*
        }

        #constructor_impl
    }
}

/// Generate the constructor of the target that enters `mount` through an entry
/// point of the mounted machine.
///
/// The target names the mount node and has the leaf that the entry point handler
/// of the mounted machine chose. Its record holds the effect of the handler and
/// the depth of the node that the handler's target names, so that only the
/// composite nodes at or below that node are entered through their initial
/// transitions. A target that names its leaf records a depth beyond every node,
/// because without a depth the vertex of the whole target would apply inside the
/// mounted machine, which is the mount node.
fn entry_point_constructor(superstate: &SuperstateIr, mount: &MountIr) -> TokenStream {
    let MountIr {
        variant,
        constructor,
        machine,
        depth,
        ..
    } = mount;

    let shared_storage = &superstate.shared_storage;
    let state_name = &superstate.state.name;
    let constructor_generics = &superstate.constructor_generics;
    let constructor_where_clause = &constructor_generics.where_clause;
    let visibility = &superstate.visibility;
    let entries_type = ExitRecordNames::of(shared_storage).entries;
    let name = format_ident!("{}_via", constructor);
    let entry_point = generated_ident("entry_point");
    let target = generated_ident("target");
    let effect = generated_ident("effect");
    let leaf = generated_ident("leaf");
    let vertex = generated_ident("vertex");
    let inner = generated_ident("inner");

    quote! {
        #[doc = " Return a target that enters the mounted machine through `entry_point`."]
        #[doc = ""]
        #[doc = " The target names the mount node, so a transition to it exits and re-enters"]
        #[doc = " that node. After the entry action of the mount, the entry effect of the entry"]
        #[doc = " point runs through the effect handler of the mounted machine, which is then"]
        #[doc = " entered down to the target of its entry point handler instead of through its"]
        #[doc = " initial transition. A mounted machine without entry points has the"]
        #[doc = " uninhabited entry point type `Infallible`, so the function can not be called."]
        #visibility fn #name #constructor_generics(
            #entry_point: <#machine as ::sotu::private::Submachine>::EntryPoint,
        ) -> ::sotu::StateTarget<#shared_storage>
        #constructor_where_clause
        {
            let (#target, #effect) =
                <#machine as ::sotu::private::Submachine>::__enter(#entry_point);
            let (#leaf, #vertex, #inner) = ::sotu::private::target_parts::<#machine>(#target);

            ::sotu::private::entry_target::<#shared_storage>(
                #state_name::#variant(#leaf),
                #depth,
                #entries_type::#variant {
                    effect: ::core::option::Option::Some(#effect),
                    vertex: ::core::option::Option::Some(::core::option::Option::unwrap_or(
                        #vertex,
                        ::core::primitive::usize::MAX,
                    )),
                    inner: #inner,
                },
            )
        }
    }
}

/// Generate the condition that the target `target`, which the `#[initial]`
/// function of `variant` returned, lies inside the composite.
///
/// A superstate without any state below it has no target inside it, and
/// `matches!` takes at least one pattern.
fn initial_target_is_inside(
    state_name: &Ident,
    variant: &SuperstateVariantIr,
    target: &Ident,
) -> TokenStream {
    let depth = variant.depth;

    let leaf_is_inside = if variant.state_variants.is_empty() {
        quote!(false)
    } else {
        let variants = &variant.state_variants;

        quote! {
            ::core::matches!(
                ::sotu::StateTarget::leaf(&#target),
                #(#state_name::#variants { .. })|*
            )
        }
    };

    quote!(::sotu::private::names_node_below(&#target, #depth) && #leaf_is_inside)
}

/// Generate the body of the constructor of `variant`, whose initial transition
/// the `#[initial]` function `function` describes.
///
/// The target of an initial transition must lie inside its composite, which
/// only the returned value can tell: its leaf has to be one of the states below
/// the superstate, and the node it names has to be deeper than the superstate.
/// A target that fails this panics in debug builds. In release builds it is
/// entered directly, as a target that names its leaf.
fn initial_function_target(
    shared_storage: &Type,
    state_name: &Ident,
    variant: &SuperstateVariantIr,
    function: &Ident,
) -> TokenStream {
    let path = expression_path(shared_storage);
    let depth = variant.depth;
    let target = generated_ident("target");
    let is_inside = generated_ident("is_inside");

    let inside = initial_target_is_inside(state_name, variant, &target);

    quote! {
        let #target = #path::#function().0;
        let #is_inside = #inside;

        ::core::debug_assert!(
            #is_inside,
            "initial transition to a target outside its composite"
        );

        if #is_inside {
            ::sotu::private::composite_target::<#shared_storage>(
                ::sotu::StateTarget::into_leaf(#target),
                #depth,
            )
        } else {
            ::sotu::StateTarget::new(::sotu::StateTarget::into_leaf(#target))
        }
    }
}

// MARK: Machine Traits

/// Generate the `Machine` impl, which machines of both modes share, and the
/// conversions of a leaf state into the targets of the machine.
///
/// The conversions are generated per machine because a blanket impl over
/// `Machine::State` would overlap with the reflexive `From` impl. They sit next
/// to the `Machine` impl so that a `custom` state enum receives them too.
fn machine_impl(machine: &MachineIr, exit_records: Option<&ExitRecordIr>) -> TokenStream {
    let MachineIr {
        shared_storage,
        generics,
        exit_point_type,
        effect_type,
        state,
        initial,
        ..
    } = machine;

    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let state = state_type(state);
    let mounts = match exit_records {
        Some(records) => records.names.mounts.to_token_stream(),
        None => quote!(()),
    };

    // Without a function there is no effect, which keeps the `None` default of
    // the trait.
    let (initial, initial_effect) = match initial {
        InitialSource::Function(function) => (
            quote!(Self::#function().0),
            Some(quote! {
                fn initial_effect() -> ::core::option::Option<Self::Effect> {
                    ::core::option::Option::Some(Self::#function().1)
                }
            }),
        ),
        InitialSource::Expression(expression) => {
            (quote!(::core::convert::Into::into(#expression)), None)
        }
    };

    quote! {
        impl #impl_generics ::sotu::Machine for #shared_storage #where_clause {
            type State = #state;
            type ExitPoint = #exit_point_type;
            type Effect = #effect_type;
            type Mounts = #mounts;

            fn initial() -> ::sotu::StateTarget<Self> {
                #initial
            }

            #initial_effect
        }

        impl #impl_generics ::core::convert::From<#state>
            for ::sotu::StateTarget<#shared_storage> #where_clause
        {
            fn from(leaf: #state) -> Self {
                ::sotu::StateTarget::new(leaf)
            }
        }

        impl #impl_generics ::core::convert::From<#state>
            for ::sotu::Target<#shared_storage> #where_clause
        {
            fn from(leaf: #state) -> Self {
                ::sotu::Target::State(::sotu::StateTarget::new(leaf))
            }
        }
    }
}

fn into_state_machine_impl(ir: &Ir) -> TokenStream {
    let mode = ir.mode;
    let machine = &ir.machine;
    let shared_storage = &machine.shared_storage;
    // The effect runners call into the mounted machines, which takes the same
    // bounds as the dispatch into them.
    let generics = with_mount_bounds(&machine.generics, &ir.mounts, mode);
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let items = machine_items(machine);
    let hooks = hook_methods(machine, mode);
    let effect = effect_method(machine, mode);
    let module = mode_module(mode);

    let exit_runner = ir
        .exit_records
        .as_ref()
        .map(|records| exit_runner_method(machine, &ir.mounts, records, mode));

    let entry_runner = ir
        .exit_records
        .as_ref()
        .map(|records| entry_runner_method(machine, &ir.mounts, records, mode));

    quote! {
        impl #impl_generics #module::IntoStateMachine for #shared_storage #where_clause {
            #items

            #hooks

            #effect

            #exit_runner

            #entry_runner
        }
    }
}

/// Generate `call_effect`, which calls the effect handler of the machine.
///
/// A machine without an effect handler generates no method, which keeps the
/// no-op default of the trait. A parameter that the handler does not declare is
/// underscored, so it is not reported as unused in the user's crate. An
/// awaitable method returns a future that awaits an `async` handler, while a
/// plain handler runs to completion before the method returns a ready future.
fn effect_method(machine: &MachineIr, mode: Mode) -> Option<TokenStream> {
    let MachineIr {
        shared_storage,
        context_type,
        effect_type,
        effect_handler,
        ..
    } = machine;

    let handler = effect_handler.as_ref()?;

    let parameter = |name: &str| {
        if handler.arguments.iter().any(|argument| argument == name) {
            generated_ident(name)
        } else {
            generated_ident(&format!("_{name}"))
        }
    };

    let effect = parameter("effect");
    let context = parameter("context");
    let call = call(shared_storage, handler);

    let body = match mode {
        Mode::Blocking => call,
        Mode::Awaitable if handler.is_async => method_body(mode, call),
        Mode::Awaitable => quote!(::core::future::ready(#call)),
    };

    let output = method_output(mode, None);

    Some(quote! {
        fn call_effect<'ctx, 'data: 'ctx>(
            &mut self,
            #effect: &#effect_type,
            #context: &mut #context_type,
        ) #output {
            #body
        }
    })
}

/// Generate the hook methods whose key is present, each delegating to the arity
/// adapter that accepts the hook with or without a context parameter.
///
/// An absent key generates no method, which keeps the no-op default of the trait.
/// An awaitable hook method returns the adapter's future, which is the hook's
/// own for an `async` function and a ready one for a plain function.
fn hook_methods(machine: &MachineIr, mode: Mode) -> TokenStream {
    let HooksModel {
        before_dispatch,
        after_dispatch,
        before_transition,
        after_transition,
        before_completion,
        after_completion,
    } = &machine.hooks;

    let before_dispatch = before_dispatch
        .as_ref()
        .map(|path| dispatch_hook(machine, &format_ident!("before_dispatch"), path, mode));

    let after_dispatch = after_dispatch
        .as_ref()
        .map(|path| dispatch_hook(machine, &format_ident!("after_dispatch"), path, mode));

    let before_transition = before_transition
        .as_ref()
        .map(|path| transition_hook(machine, &format_ident!("before_transition"), path, mode));

    let after_transition = after_transition
        .as_ref()
        .map(|path| transition_hook(machine, &format_ident!("after_transition"), path, mode));

    let before_completion = before_completion
        .as_ref()
        .map(|path| completion_hook(machine, &format_ident!("before_completion"), path, mode));

    let after_completion = after_completion
        .as_ref()
        .map(|path| completion_hook(machine, &format_ident!("after_completion"), path, mode));

    quote! {
        #before_dispatch

        #after_dispatch

        #before_transition

        #after_transition

        #before_completion

        #after_completion
    }
}

fn dispatch_hook(machine: &MachineIr, method: &Ident, path: &Path, mode: Mode) -> TokenStream {
    let MachineIr {
        event_type,
        context_type,
        state,
        superstate,
        ..
    } = machine;

    let state = state_type(state);
    let module = mode_module(mode);
    let superstate = hook_superstate_type(superstate.as_ref(), mode);
    let output = method_output(mode, None);

    quote! {
        fn #method<'ctx, 'data: 'ctx>(
            &mut self,
            node: ::sotu::StateOrSuperstate<'_, #state, #superstate>,
            event: &#event_type,
            context: &mut #context_type,
        ) #output {
            #module::DispatchHook::call_dispatch_hook(&(#path), self, node, event, context)
        }
    }
}

fn completion_hook(machine: &MachineIr, method: &Ident, path: &Path, mode: Mode) -> TokenStream {
    let MachineIr {
        context_type,
        state,
        superstate,
        ..
    } = machine;

    let state = state_type(state);
    let module = mode_module(mode);
    let superstate = hook_superstate_type(superstate.as_ref(), mode);
    let output = method_output(mode, None);

    quote! {
        fn #method<'ctx, 'data: 'ctx>(
            &mut self,
            node: ::sotu::StateOrSuperstate<'_, #state, #superstate>,
            context: &mut #context_type,
        ) #output {
            #module::CompletionHook::call_completion_hook(&(#path), self, node, context)
        }
    }
}

/// Returns the superstate type that the node parameter of a hook method names
/// in `mode`.
fn hook_superstate_type(superstate: Option<&NodeTypeIr>, mode: Mode) -> TokenStream {
    let module = mode_module(mode);

    // The future that the awaitable trait method returns captures the lifetime
    // in `Self::Superstate<'_>`, and a lifetime that appears only in a
    // projection is early-bound. The impl names the superstate through the
    // same projection, so that it declares the same lifetime parameters.
    match (mode, superstate) {
        (Mode::Awaitable, _) => quote!(<Self as #module::IntoStateMachine>::Superstate<'_>),
        (Mode::Blocking, Some(ty)) => superstate_type(ty, &quote!('_)),
        (Mode::Blocking, None) => quote!(()),
    }
}

fn transition_hook(machine: &MachineIr, method: &Ident, path: &Path, mode: Mode) -> TokenStream {
    let MachineIr {
        context_type,
        state,
        ..
    } = machine;

    let state = state_type(state);
    let module = mode_module(mode);
    let output = method_output(mode, None);

    quote! {
        fn #method<'ctx, 'data: 'ctx>(
            &mut self,
            source: &#state,
            target: &#state,
            context: &mut #context_type,
        ) #output {
            #module::TransitionHook::call_transition_hook(
                &(#path),
                self,
                source,
                target,
                context,
            )
        }
    }
}

fn submachine_impls(machine: &MachineIr, mode: Mode) -> TokenStream {
    let shared_storage = &machine.shared_storage;
    let (impl_generics, _, where_clause) = machine.generics.split_for_impl();
    let event_type = &machine.event_type;
    let entry_point_items = entry_point_items(machine);
    let module = mode_module(mode);
    let mode_marker = match mode {
        Mode::Blocking => quote!(::sotu::private::Blocking),
        Mode::Awaitable => quote!(::sotu::private::Awaitable),
    };

    // A blocking parent requires this marker of every child, so only blocking
    // machines can be mounted in blocking ones.
    let blocking = (mode == Mode::Blocking).then(|| {
        quote! {
            impl #impl_generics ::sotu::private::BlockingSubmachine for #shared_storage
            #where_clause
            {}
        }
    });

    // Without `exit_point = Type` the exit type is `Infallible`, so the machine can be
    // mounted without an exit point handler.
    let exitless = (!machine.declares_exit_point).then(|| {
        quote! {
            impl #impl_generics ::sotu::private::ExitPointlessSubmachine for #shared_storage
            #where_clause
            {}
        }
    });

    quote! {
        impl #impl_generics ::sotu::private::Submachine for #shared_storage #where_clause {
            type Event = #event_type;

            type Mode = #mode_marker;

            #entry_point_items

            fn __superstate_initial_entries<'sub>(
                superstate: &::sotu::private::SubmachineSuperstate<'sub, Self>,
            ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
            where
                Self: 'sub,
            {
                <<Self as #module::IntoStateMachine>::Superstate<'sub> as #module::Superstate<Self>>::__initial_entries(
                    superstate,
                )
            }
        }

        #blocking

        #exitless
    }
}

/// Generate the entry point type of the machine and `__enter`, which calls its
/// entry point handler.
///
/// A machine without entry points has an uninhabited entry point type, so
/// `__enter` has no way to be called. A handler that ignores the entry point
/// gets an underscored parameter, which is not reported as unused in the user's
/// crate.
fn entry_point_items(machine: &MachineIr) -> TokenStream {
    let MachineIr {
        shared_storage,
        entry_point_type,
        entry_point_handler,
        ..
    } = machine;

    let (parameter, body) = match entry_point_handler {
        Some(handler) if handler.arguments.is_empty() => (
            generated_ident("_entry_point"),
            call(shared_storage, handler),
        ),
        Some(handler) => (
            generated_ident("entry_point"),
            call(shared_storage, handler),
        ),
        None => {
            let entry_point = generated_ident("entry_point");
            let body = quote!(match #entry_point {});

            (entry_point, body)
        }
    };

    quote! {
        type EntryPoint = #entry_point_type;

        fn __enter(
            #parameter: Self::EntryPoint,
        ) -> (::sotu::StateTarget<Self>, Self::Effect) {
            #body
        }
    }
}

/// Generate the associated types that `IntoStateMachine` and `Submachine` declare.
fn machine_items(machine: &MachineIr) -> TokenStream {
    let MachineIr {
        shared_storage: _,
        generics: _,
        event_type,
        context_type,
        exit_point_type: _,
        declares_exit_point: _,
        effect_type: _,
        effect_handler: _,
        entry_point_type: _,
        entry_point_handler: _,
        state: _,
        superstate,
        initial: _,
        hooks: _,
    } = machine;

    let superstate = match superstate {
        Some(ty) => superstate_type(ty, &quote!('sub)),
        None => quote!(()),
    };

    quote! {
        type Event = #event_type;
        type Context<'ctx, 'data: 'ctx> = #context_type;
        type Superstate<'sub> = #superstate where Self: 'sub;
    }
}

// MARK: Exit Records

/// Return the type of the mount set of the mounted `machine`, through which
/// every operation on its exit records goes.
fn child_mount_set(machine: &Type) -> TokenStream {
    quote! {
        <<#machine as ::sotu::Machine>::Mounts as ::sotu::private::Mounts<#machine>>
    }
}

/// Generate `progress` of the parent as the machine mounted at `mount_depth`
/// counts it, next to the parent's record `exits`.
///
/// The result has a meaning only while the active depth of the parent has not
/// passed the mount node. The child's own effect is the outermost exactly when
/// no enclosing record holds an own effect.
fn child_progress(progress: &Ident, exits: &Ident, mount_depth: usize) -> TokenStream {
    quote! {
        ::sotu::private::ExitProgress {
            active_depth: #progress.active_depth.saturating_sub(#mount_depth),
            boundary_depth: #progress.boundary_depth.saturating_sub(#mount_depth),
            outermost: #progress.outermost && #exits.own.is_none(),
        }
    }
}

/// Generate the mount set of a machine with mounts, its record types and its
/// `Mounts` impl.
///
/// The record types take the records of the mounted machines as type
/// parameters, so each derived trait applies exactly when those records
/// implement it.
fn exit_record_items(
    machine: &MachineIr,
    mounts: &[MountIr],
    records: &ExitRecordIr,
) -> TokenStream {
    let shared_storage = &machine.shared_storage;
    let (impl_generics, _, where_clause) = machine.generics.split_for_impl();
    let ExitRecordIr { visibility, names } = records;
    let (entry_record, entry_items) = entry_record_items(machine, mounts, &names.entries);
    let mount_set = &names.mounts;
    let exits_type = &names.exits;
    let inner_type = &names.inner_exits;
    let exits = generated_ident("exits");
    let progress = generated_ident("progress");
    let effect = generated_ident("effect");
    let child_exits = generated_ident("child_exits");
    let effect_type = quote!(<#shared_storage as ::sotu::Machine>::Effect);
    let variants: Vec<&Ident> = mounts.iter().map(|mount| &mount.variant).collect();

    let child_types = mounts.iter().map(|mount| {
        let mount_set = child_mount_set(&mount.machine);

        quote!(#mount_set::Exits)
    });

    let due_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            machine,
            depth,
            ..
        } = mount;

        let mount_set = child_mount_set(machine);
        let translated = child_progress(&progress, &exits, *depth);

        quote! {
            ::core::option::Option::Some(#inner_type::#variant(#child_exits)) => {
                #progress.active_depth >= #depth
                    && #mount_set::has_due_exit(#child_exits, #translated)
            }
        }
    });

    quote! {
        #[doc(hidden)]
        #visibility struct #mount_set;

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
        #visibility struct #exits_type<Own, Inner> {
            pub own: ::core::option::Option<Own>,
            pub inner: ::core::option::Option<Inner>,
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
        #visibility enum #inner_type<#(#variants),*> {
            #(#variants(#variants),)*
        }

        #entry_record

        impl #impl_generics ::sotu::private::Mounts<#shared_storage> for #mount_set
        #where_clause
        {
            type Exits = #exits_type<#effect_type, #inner_type<#(#child_types),*>>;

            fn exits(#effect: #effect_type) -> Self::Exits {
                #exits_type {
                    own: ::core::option::Option::Some(#effect),
                    inner: ::core::option::Option::None,
                }
            }

            fn empty_exits() -> Self::Exits {
                #exits_type {
                    own: ::core::option::Option::None,
                    inner: ::core::option::Option::None,
                }
            }

            fn own_effect(#exits: &Self::Exits) -> ::core::option::Option<&#effect_type> {
                #exits.own.as_ref()
            }

            fn clear_own_effect(#exits: &mut Self::Exits) {
                #exits.own = ::core::option::Option::None;
            }

            fn has_due_exit(
                #exits: &Self::Exits,
                #progress: ::sotu::private::ExitProgress,
            ) -> bool {
                let inner_is_due = match &#exits.inner {
                    #(#due_arms)*
                    ::core::option::Option::None => false,
                };

                inner_is_due || (#exits.own.is_some() && #progress.own_effect_is_due())
            }

            #entry_items
        }
    }
}

/// Generate the entry record of a machine with mounts, and the items of its
/// `Mounts` impl that concern the record.
///
/// The record takes the effects and the records of the mounted machines as type
/// parameters, so each derived trait applies exactly when those implement it.
///
/// A mount variant holds the entry effect of its mounted machine, an optional
/// depth counted in that machine, and the record of that machine. The mounted
/// machine's composite nodes at or below the depth are entered through their
/// initial transitions. Without a depth, the vertex of the whole target applies
/// inside the mounted machine as well.
///
/// The name of the empty variant starts with two underscores, so that no mount
/// variant can collide with it.
fn entry_record_items(
    machine: &MachineIr,
    mounts: &[MountIr],
    entries_type: &Ident,
) -> (TokenStream, TokenStream) {
    let shared_storage = &machine.shared_storage;
    let entries = generated_ident("entries");
    let depth = generated_ident("depth");
    let vertex_depth = generated_ident("vertex_depth");
    let leaf_depth = generated_ident("leaf_depth");
    let child_vertex = generated_ident("child_vertex");
    let inner = generated_ident("inner");
    let added = generated_ident("added");
    let current = generated_ident("current");
    let added_inner = generated_ident("added_inner");

    let parameters = mounts.iter().map(|mount| {
        let effect = format_ident!("{}Effect", mount.variant);
        let inner = format_ident!("{}Entries", mount.variant);

        quote!(#effect, #inner)
    });

    let variants = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let effect = format_ident!("{}Effect", variant);
        let inner = format_ident!("{}Entries", variant);

        quote! {
            #variant {
                effect: ::core::option::Option<#effect>,
                vertex: ::core::option::Option<::core::primitive::usize>,
                inner: #inner,
            }
        }
    });

    let child_types = mounts.iter().map(|mount| {
        let machine = &mount.machine;
        let mount_set = child_mount_set(machine);

        quote!(<#machine as ::sotu::Machine>::Effect, #mount_set::Entries)
    });

    let step_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            machine,
            depth: mount_depth,
            ..
        } = mount;

        let mount_set = child_mount_set(machine);

        quote! {
            #entries_type::#variant { effect: ::core::option::Option::Some(_), .. }
                if #depth == #mount_depth =>
            {
                ::sotu::private::EntryStep::EntryEffect
            }
            #entries_type::#variant { vertex: #child_vertex, inner: #inner, .. }
                if #depth > #mount_depth =>
            {
                #mount_set::entry_step(
                    #inner,
                    #depth - #mount_depth,
                    #child_vertex.unwrap_or(#vertex_depth.saturating_sub(#mount_depth)),
                    #leaf_depth - #mount_depth,
                )
            }
        }
    });

    let merge_arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let mount_set = child_mount_set(&mount.machine);

        quote! {
            (
                #entries_type::#variant { inner: #current, .. },
                #entries_type::#variant { inner: #added_inner, .. },
            ) => #mount_set::merge_entries(#current, #added_inner),
        }
    });

    let record = quote! {
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
        pub enum #entries_type<#(#parameters),*> {
            __Empty,
            #(#variants,)*
        }
    };

    // The levels that the record says nothing about are entered as those of a
    // machine without mounts.
    let items = quote! {
        type Entries = #entries_type<#(#child_types),*>;

        fn no_entries() -> Self::Entries {
            #entries_type::__Empty
        }

        fn has_no_entries(#entries: &Self::Entries) -> bool {
            ::core::matches!(#entries, #entries_type::__Empty)
        }

        fn merge_entries(#entries: &mut Self::Entries, #added: Self::Entries) {
            if ::core::matches!(#entries, #entries_type::__Empty) {
                *#entries = #added;
            } else {
                match (#entries, #added) {
                    #(#merge_arms)*
                    _ => {}
                }
            }
        }

        fn entry_step(
            #entries: &Self::Entries,
            #depth: usize,
            #vertex_depth: usize,
            #leaf_depth: usize,
        ) -> ::sotu::private::EntryStep {
            match #entries {
                #(#step_arms)*
                _ => <() as ::sotu::private::Mounts<#shared_storage>>::entry_step(
                    &(),
                    #depth,
                    #vertex_depth,
                    #leaf_depth,
                ),
            }
        }
    };

    (record, items)
}

/// Generate the `__run_entry_effect` override of a machine with mounts, which
/// runs the entry effect that the record carries for a mount node, or hands a
/// level inside a mounted machine to that machine.
///
/// An effect runs through the effect handler of the mounted machine with its
/// storage and context. The effect of an absent instance, which only user code
/// can cause, is dropped.
fn entry_runner_method(
    machine: &MachineIr,
    mounts: &[MountIr],
    records: &ExitRecordIr,
    mode: Mode,
) -> TokenStream {
    let context_type = &machine.context_type;
    let entries_type = &records.names.entries;
    let awaited = awaited(mode);
    let receiver = Ident::new("self", Span::call_site());
    let entries = generated_ident("entries");
    let depth = generated_ident("depth");
    let context = generated_ident("context");
    let effect = generated_ident("effect");
    let effect_slot = generated_ident("effect_slot");
    let submachine = generated_ident("submachine");
    let inner = generated_ident("inner");

    let arms = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            machine,
            depth: mount_depth,
            ..
        } = mount;

        let call_effect = child_call(machine, mode, ChildCall::Effect);
        let run_deeper = child_call(machine, mode, ChildCall::EntryEffect);

        let run = child_context_call(
            mount,
            |context| quote!(#call_effect(#submachine, #effect, #context)#awaited),
        );

        let delegate = child_context_call(mount, |context| {
            quote!(#run_deeper(#submachine, #inner, #depth - #mount_depth, #context)#awaited)
        });

        let run = instance_call(mount, &receiver, &run, &quote!(()));
        let delegate = instance_call(mount, &receiver, &delegate, &quote!(()));

        // The effect leaves the record only after its call completed.
        quote! {
            #entries_type::#variant { effect: #effect_slot, inner: #inner, .. } => {
                if #depth == #mount_depth {
                    if let ::core::option::Option::Some(#effect) = #effect_slot {
                        #run;
                        *#effect_slot = ::core::option::Option::None;
                    }
                } else if #depth > #mount_depth {
                    #delegate;
                }
            }
        }
    });

    let body = method_body(
        mode,
        quote! {
            match #entries {
                #(#arms)*
                #entries_type::__Empty => {}
            }
        },
    );

    let output = method_output(mode, None);

    quote! {
        #[doc(hidden)]
        fn __run_entry_effect<'ctx, 'data: 'ctx>(
            &mut self,
            #entries: &mut <<Self as ::sotu::Machine>::Mounts
                as ::sotu::private::Mounts<Self>>::Entries,
            #depth: usize,
            #context: &mut #context_type,
        ) #output {
            #body
        }
    }
}

/// Generate the `__run_next_due_exit` override of a machine with mounts, which
/// runs the innermost due effect of the record of the active mount before the
/// machine's own.
///
/// The condition under which a mounted machine is called matches the one under
/// which `has_due_exit` reports its record, so an engine that calls the method
/// while that holds terminates.
fn exit_runner_method(
    machine: &MachineIr,
    mounts: &[MountIr],
    records: &ExitRecordIr,
    mode: Mode,
) -> TokenStream {
    let context_type = &machine.context_type;
    let inner_type = &records.names.inner_exits;
    let module = mode_module(mode);
    let awaited = awaited(mode);
    let receiver = Ident::new("self", Span::call_site());
    let exits = generated_ident("exits");
    let progress = generated_ident("progress");
    let context = generated_ident("context");
    let effect = generated_ident("effect");
    let submachine = generated_ident("submachine");
    let child_exits = generated_ident("child_exits");
    let translated = generated_ident("child_progress");

    // Every effect that is left in a record is due for a transition that keeps
    // every level of the deepest possible leaf active, so this asks whether
    // the record is spent without looking into it.
    let any_effect = quote! {
        ::sotu::private::ExitProgress {
            active_depth: ::core::primitive::usize::MAX,
            boundary_depth: ::core::primitive::usize::MAX,
            outermost: true,
        }
    };

    let child_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            machine,
            depth,
            ..
        } = mount;

        let mount_set = child_mount_set(machine);
        let progress_of_child = child_progress(&progress, &exits, *depth);
        let call = child_call(machine, mode, ChildCall::NextDueExit);

        let run = child_context_call(
            mount,
            |context| quote!(#call(#submachine, #child_exits, #translated, #context)#awaited),
        );

        let clear_inner = quote!(#exits.inner = ::core::option::Option::None);

        // Only user code can empty an active instance field, and the effects
        // of the absent instance are then dropped.
        let step = instance_call(
            mount,
            &receiver,
            &quote! {{
                #run;

                if !#mount_set::has_due_exit(#child_exits, #any_effect) {
                    #clear_inner;
                }
            }},
            &clear_inner,
        );

        quote! {
            ::core::option::Option::Some(#inner_type::#variant(#child_exits)) => {
                let #translated = #progress_of_child;

                if #progress.active_depth >= #depth
                    && #mount_set::has_due_exit(#child_exits, #translated)
                {
                    #step

                    return;
                }
            }
        }
    });

    let body = method_body(
        mode,
        quote! {
            match &mut #exits.inner {
                #(#child_arms)*
                ::core::option::Option::None => {}
            }

            // The effect leaves the record only after its call completed.
            if #progress.own_effect_is_due() {
                if let ::core::option::Option::Some(#effect) = &#exits.own {
                    #module::IntoStateMachine::call_effect(self, #effect, #context)#awaited;
                    #exits.own = ::core::option::Option::None;
                }
            }
        },
    );

    let output = method_output(mode, None);

    quote! {
        #[doc(hidden)]
        fn __run_next_due_exit<'ctx, 'data: 'ctx>(
            &mut self,
            #exits: &mut <<Self as ::sotu::Machine>::Mounts
                as ::sotu::private::Mounts<Self>>::Exits,
            #progress: ::sotu::private::ExitProgress,
            #context: &mut #context_type,
        ) #output {
            #body
        }
    }
}

// MARK: Awaitable Boundary

/// Generate the `AwaitableSubmachine` impl of the machine.
///
/// An awaitable machine always implements it. A blocking machine implements
/// it only when the macros' `async` feature is enabled, which is the case
/// exactly when `sotu` provides the awaitable boundary.
fn awaitable_boundary_impl(ir: &Ir) -> Option<TokenStream> {
    if ir.mode == Mode::Blocking && !cfg!(feature = "async") {
        return None;
    }

    let shared_storage = &ir.machine.shared_storage;
    let generics = boundary_generics(ir);
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let methods = awaitable_boundary_methods(ir);

    // The impl reads the static depth that the superstate enum provides.
    let depth = ir
        .superstate
        .as_ref()
        .map(|superstate| superstate_depth_impl(superstate, &ir.mounts));

    Some(quote! {
        impl #impl_generics ::sotu::private::AwaitableSubmachine for #shared_storage
        #where_clause
        {
            #methods
        }

        #depth
    })
}

/// Return the generics of the `AwaitableSubmachine` impl.
///
/// The impl calls the machine's own trait impls, so it needs the bounds of
/// those.
fn boundary_generics(ir: &Ir) -> Generics {
    let generics = with_mount_bounds(&ir.machine.generics, &ir.mounts, ir.mode);

    match ir.mode {
        Mode::Blocking => with_boundary_bounds(&generics, &ir.mounts),
        Mode::Awaitable => generics,
    }
}

/// Return `generics` with the bound that a parent needs to call each mounted
/// machine through the awaitable boundary.
///
/// Each bound is spanned at the value of the `machine` key, like the bounds of
/// [`with_mount_bounds`].
fn with_boundary_bounds(generics: &Generics, mounts: &[MountIr]) -> Generics {
    let mut generics = generics.clone();

    for mount in mounts {
        let machine = &mount.machine;

        generics
            .make_where_clause()
            .predicates
            .push(parse_quote_spanned! {machine.span()=>
                #machine: ::sotu::private::AwaitableSubmachine
            });
    }

    generics
}

/// Generate the private `__depth` function of the superstate enum, which
/// returns the depth of a variant without walking the chain above it.
///
/// A borrowed superstate can not be walked in awaitable mode, so the depth is
/// a property of the variant: the length of its declared chain of enclosing
/// nodes. A superstate of a mounted child is as deep as the mount node plus
/// the child's own depth of it.
fn superstate_depth_impl(superstate: &SuperstateIr, mounts: &[MountIr]) -> TokenStream {
    let name = &superstate.ty.name;
    let generics = with_boundary_bounds(&superstate.ty.generics, mounts);
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();

    let variant_arms = superstate.variants.iter().map(|variant| {
        let variant_name = &variant.name;
        let depth = variant.depth;

        quote! {
            #name::#variant_name { .. } => #depth,
        }
    });

    let mount_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant,
            machine,
            depth,
            ..
        } = mount;

        quote! {
            #name::#variant(::sotu::SubmachineNode::Mount) => #depth,
            #name::#variant(::sotu::SubmachineNode::Inner(superstate)) => {
                #depth + <#machine as ::sotu::private::AwaitableSubmachine>::superstate_depth(
                    superstate,
                )
            }
        }
    });

    quote! {
        impl #impl_generics #name #type_generics #where_clause {
            fn __depth(&self) -> usize {
                match self {
                    #(#variant_arms)*
                    #(#mount_arms)*
                }
            }
        }
    }
}

/// Return the qualified path to the `State` trait of `mode` for the state
/// type of `machine`, through which every call into a state goes.
fn state_trait(machine: &Type, mode: Mode) -> TokenStream {
    let module = mode_module(mode);

    quote! {
        <<#machine as ::sotu::Machine>::State as #module::State<#machine>>
    }
}

/// Return the qualified path to the `Superstate` trait of `mode` for the
/// superstate type of `machine`, through which every call into a superstate
/// goes.
fn superstate_trait(machine: &Type, mode: Mode) -> TokenStream {
    let module = mode_module(mode);

    quote! {
        <<#machine as #module::IntoStateMachine>::Superstate<'_>
            as #module::Superstate<#machine>>
    }
}

/// Generate the methods of the `AwaitableSubmachine` impl of the machine.
///
/// An awaitable machine delegates every method to its own traits. A blocking
/// machine calls its blocking traits and wraps the result of each call that
/// the boundary awaits in a future that is ready on its first poll, so a
/// blocking call runs to completion when the future is created.
fn awaitable_boundary_methods(ir: &Ir) -> TokenStream {
    let mode = ir.mode;
    let machine = &ir.machine.shared_storage;
    let module = mode_module(mode);
    let state_trait = state_trait(machine, mode);
    let superstate_trait = superstate_trait(machine, mode);

    let state_extension = quote! {
        <<#machine as ::sotu::Machine>::State as #module::StateExt<#machine>>
    };

    let submachine = quote!(::sotu::private::Submachine);
    let state = quote!(<Self as ::sotu::Machine>::State);
    let superstate_sub = quote!(::sotu::private::SubmachineSuperstate<'sub, Self>);
    let event = quote!(<Self as #submachine>::Event);

    let superstate_depth = boundary_superstate_depth(ir);

    let superstate_parent = boundary_superstate_parent(ir, &superstate_trait);

    let ready = |call: TokenStream| match mode {
        Mode::Blocking => quote!(::core::future::ready(#call)),
        Mode::Awaitable => call,
    };

    let context = quote!(::sotu::private::SubmachineContext<'ctx, 'data, Self>);
    let dispatched = quote!(::sotu::private::Dispatched<Self, #event>);
    let future = |output: TokenStream| quote!(impl ::core::future::Future<Output = #output>);
    let dispatched_future = future(dispatched);
    let unit_future = future(quote!(()));

    let dispatch_state = ready(quote! {
        #state_trait::__dispatch(state, shared_storage, event, context)
    });

    let dispatch_superstate = ready(quote! {
        #superstate_trait::__dispatch(superstate, shared_storage, event, context)
    });

    let enter_state = ready(quote! {
        #state_trait::call_entry_action(state, shared_storage, context)
    });

    let exit_state = ready(quote! {
        #state_trait::call_exit_action(state, shared_storage, context)
    });

    let enter_superstate = ready(quote! {
        #superstate_trait::call_entry_action(superstate, shared_storage, context)
    });

    let exit_superstate = ready(quote! {
        #superstate_trait::call_exit_action(superstate, shared_storage, context)
    });

    let machine_trait = quote!(<#machine as #module::IntoStateMachine>);

    let before_dispatch = ready(quote! {
        #machine_trait::before_dispatch(shared_storage, node, event, context)
    });

    let after_dispatch = ready(quote! {
        #machine_trait::after_dispatch(shared_storage, node, event, context)
    });

    let before_transition = ready(quote! {
        #machine_trait::before_transition(shared_storage, source, target, context)
    });

    let after_transition = ready(quote! {
        #machine_trait::after_transition(shared_storage, source, target, context)
    });

    let run_machine_initial_effect =
        machine_initial_effect_run(machine, mode, &quote!(shared_storage), &quote!(context));

    // The blocking statement runs while the method is called, so only the
    // result is left to await.
    let run_initial_effect = match mode {
        Mode::Blocking => quote! {
            #run_machine_initial_effect

            ::core::future::ready(())
        },
        Mode::Awaitable => method_body(mode, run_machine_initial_effect),
    };

    let run_superstate_initial_effect = ready(quote! {
        #superstate_trait::__run_initial_effect(superstate, shared_storage, context)
    });

    let call_effect = ready(quote! {
        #machine_trait::call_effect(shared_storage, effect, context)
    });

    let run_entry_effect = ready(quote! {
        #machine_trait::__run_entry_effect(shared_storage, entries, depth, context)
    });

    let run_next_due_exit = ready(quote! {
        #machine_trait::__run_next_due_exit(shared_storage, exits, progress, context)
    });

    let before_internal_transition = ready(quote! {
        #state_trait::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            ::sotu::private::TransitionPhase::Before,
            shared_storage,
            context,
        )
    });

    let after_internal_transition = ready(quote! {
        #state_trait::__internal_transition_hook(
            source,
            target,
            exit_levels,
            nesting,
            ::sotu::private::TransitionPhase::After,
            shared_storage,
            context,
        )
    });

    quote! {
        fn state_superstate<'sub>(
            state: &'sub mut #state,
        ) -> ::core::option::Option<#superstate_sub>
        where
            Self: 'sub,
        {
            #state_trait::superstate(state)
        }

        fn state_same(first: &#state, second: &#state) -> bool {
            #state_trait::same_state(first, second)
        }

        fn superstate_same<'first, 'second>(
            first: &::sotu::private::SubmachineSuperstate<'first, Self>,
            second: &::sotu::private::SubmachineSuperstate<'second, Self>,
        ) -> bool
        where
            Self: 'first + 'second,
        {
            #superstate_trait::same_state(first, second)
        }

        fn state_depth(state: &mut #state) -> usize {
            #state_extension::depth(state)
        }

        fn state_is_addressed(state: &#state, event: #event) -> (bool, #event) {
            #state_trait::__is_addressed(state, event)
        }

        fn superstate_is_addressed<'sub>(
            superstate: &#superstate_sub,
            event: #event,
        ) -> (bool, #event)
        where
            Self: 'sub,
        {
            #superstate_trait::__is_addressed(superstate, event)
        }

        #superstate_depth

        #superstate_parent

        fn dispatch_state<'ctx, 'data: 'ctx>(
            state: &mut #state,
            shared_storage: &mut Self,
            event: #event,
            context: &mut #context,
        ) -> #dispatched_future {
            #dispatch_state
        }

        fn dispatch_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut #superstate_sub,
            shared_storage: &mut Self,
            event: #event,
            context: &mut #context,
        ) -> #dispatched_future
        where
            Self: 'sub,
        {
            #dispatch_superstate
        }

        fn enter_state<'ctx, 'data: 'ctx>(
            state: &mut #state,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future {
            #enter_state
        }

        fn exit_state<'ctx, 'data: 'ctx>(
            state: &mut #state,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future {
            #exit_state
        }

        fn enter_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut #superstate_sub,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future
        where
            Self: 'sub,
        {
            #enter_superstate
        }

        fn exit_superstate<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut #superstate_sub,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future
        where
            Self: 'sub,
        {
            #exit_superstate
        }

        fn run_initial_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future {
            #run_initial_effect
        }

        fn run_superstate_initial_effect<'ctx, 'data: 'ctx, 'sub>(
            superstate: &mut #superstate_sub,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future
        where
            Self: 'sub,
        {
            #run_superstate_initial_effect
        }

        fn call_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            effect: &<Self as ::sotu::Machine>::Effect,
            context: &mut #context,
        ) -> #unit_future {
            #call_effect
        }

        fn run_entry_effect<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            entries: &mut <<Self as ::sotu::Machine>::Mounts
                as ::sotu::private::Mounts<Self>>::Entries,
            depth: usize,
            context: &mut #context,
        ) -> #unit_future {
            #run_entry_effect
        }

        fn run_next_due_exit<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            exits: &mut <<Self as ::sotu::Machine>::Mounts
                as ::sotu::private::Mounts<Self>>::Exits,
            progress: ::sotu::private::ExitProgress,
            context: &mut #context,
        ) -> #unit_future {
            #run_next_due_exit
        }

        fn leave_superstate_silently<'sub>(
            superstate: &mut #superstate_sub,
            shared_storage: &mut Self,
        )
        where
            Self: 'sub,
        {
            #superstate_trait::__leave_silently(superstate, shared_storage)
        }

        fn before_dispatch<'ctx, 'data: 'ctx, 'sub>(
            shared_storage: &mut Self,
            node: ::sotu::StateOrSuperstate<'_, #state, #superstate_sub>,
            event: &#event,
            context: &mut #context,
        ) -> #unit_future
        where
            Self: 'sub,
        {
            #before_dispatch
        }

        fn after_dispatch<'ctx, 'data: 'ctx, 'sub>(
            shared_storage: &mut Self,
            node: ::sotu::StateOrSuperstate<'_, #state, #superstate_sub>,
            event: &#event,
            context: &mut #context,
        ) -> #unit_future
        where
            Self: 'sub,
        {
            #after_dispatch
        }

        fn before_transition<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            source: &#state,
            target: &#state,
            context: &mut #context,
        ) -> #unit_future {
            #before_transition
        }

        fn after_transition<'ctx, 'data: 'ctx>(
            shared_storage: &mut Self,
            source: &#state,
            target: &#state,
            context: &mut #context,
        ) -> #unit_future {
            #after_transition
        }

        fn internal_transition_nesting(
            source: &mut #state,
            target: &mut #state,
            exit_levels: usize,
        ) -> usize {
            #state_trait::__internal_transition_nesting(source, target, exit_levels)
        }

        fn before_internal_transition<'ctx, 'data: 'ctx>(
            source: &mut #state,
            target: &mut #state,
            exit_levels: usize,
            nesting: usize,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future {
            #before_internal_transition
        }

        fn after_internal_transition<'ctx, 'data: 'ctx>(
            source: &mut #state,
            target: &mut #state,
            exit_levels: usize,
            nesting: usize,
            shared_storage: &mut Self,
            context: &mut #context,
        ) -> #unit_future {
            #after_internal_transition
        }
    }
}

/// Generate the statement that evaluates the initial effect of `machine` and,
/// if there is one, runs it through the effect handler of `machine`, which
/// runs in `mode`, with the `storage` and `context` expressions.
fn machine_initial_effect_run(
    machine: &Type,
    mode: Mode,
    storage: &TokenStream,
    context: &TokenStream,
) -> TokenStream {
    let module = mode_module(mode);
    let effect = generated_ident("effect");
    let awaited = awaited(mode);

    quote! {
        if let ::core::option::Option::Some(#effect) =
            <#machine as ::sotu::Machine>::initial_effect()
        {
            <#machine as #module::IntoStateMachine>::call_effect(
                #storage,
                &#effect,
                #context,
            )#awaited;
        }
    }
}

/// Generate `superstate_depth`, which reads the superstate enum.
///
/// A machine without one has the placeholder superstate `()`, which no state
/// returns, so its depth is `0`.
fn boundary_superstate_depth(ir: &Ir) -> TokenStream {
    let superstate = quote!(::sotu::private::SubmachineSuperstate<'sub, Self>);

    match &ir.superstate {
        Some(_) => quote! {
            fn superstate_depth<'sub>(superstate: &#superstate) -> usize
            where
                Self: 'sub,
            {
                superstate.__depth()
            }
        },
        None => quote! {
            fn superstate_depth<'sub>(_superstate: &#superstate) -> usize
            where
                Self: 'sub,
            {
                0
            }
        },
    }
}

/// Generate `superstate_parent`.
///
/// An awaitable machine delegates to its consuming `Superstate::superstate`.
/// A blocking machine builds the parent from the fields of the consumed
/// superstate, or has none without a superstate enum.
fn boundary_superstate_parent(ir: &Ir, superstate_trait: &TokenStream) -> TokenStream {
    let superstate = quote!(::sotu::private::SubmachineSuperstate<'sub, Self>);

    let (parameter, body) = match (&ir.superstate, ir.mode) {
        (Some(superstate_ir), Mode::Blocking) => (
            quote!(superstate),
            consuming_parent_body(superstate_ir, &ir.mounts),
        ),
        (None, Mode::Blocking) => (quote!(_superstate), quote!(::core::option::Option::None)),
        (_, Mode::Awaitable) => (
            quote!(superstate),
            quote!(#superstate_trait::superstate(superstate)),
        ),
    };

    quote! {
        fn superstate_parent<'sub>(
            #parameter: #superstate,
        ) -> ::core::option::Option<#superstate>
        where
            Self: 'sub,
        {
            #body
        }
    }
}

/// Generate the body that consumes a blocking superstate and returns its
/// parent, moving the borrowed fields into the parent.
///
/// A superstate of a mounted child asks the child through the boundary for
/// the parent of the child's superstate and lifts it into the mount's variant.
fn consuming_parent_body(superstate: &SuperstateIr, mounts: &[MountIr]) -> TokenStream {
    let name = &superstate.ty.name;
    let parents = &superstate.consuming_parents;

    let arms = parents
        .arms
        .iter()
        .map(|arm| parent_arm(name, &parents.superstate.name, arm));

    let lifted = lifted_consuming_parent_arms(name, mounts);

    quote! {
        match superstate {
            #(#arms)*
            #(#lifted)*
        }
    }
}

/// Generate the arms of a consuming `superstate` for `mounts`, each of which
/// asks the child through the awaitable boundary for the parent of the child's
/// superstate.
fn lifted_consuming_parent_arms(enum_name: &Ident, mounts: &[MountIr]) -> Vec<TokenStream> {
    mounts
        .iter()
        .map(|mount| {
            lifted_superstate_parent_arms(
                enum_name,
                mount,
                &child_call(&mount.machine, Mode::Awaitable, ChildCall::SuperstateParent),
            )
        })
        .collect()
}

// MARK: State Dispatch

fn dispatch_impl(dispatch: &DispatchIr, mounts: &[MountIr], mode: Mode) -> TokenStream {
    let DispatchIr {
        shared_storage,
        generics,
        event_type,
        context_type,
        state,
        shared_storage_parameter,
        event_parameter,
        context_parameter,
        arms,
        final_variants,
        entry_actions,
        exit_actions,
        completions,
        parents,
    } = dispatch;

    let name = &state.name;
    let state = state_type(state);

    // A final state has no handler, so dispatch continues at its parent.
    let final_arms = final_variants.iter().map(|variant| {
        quote! {
            #name::#variant {} => ::sotu::Outcome::Super,
        }
    });

    // Dispatch reaches the child's states through `__dispatch`, which projects
    // the event into the child, so `call_handler` of a mount variant only defers.
    let mount_arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;

        quote! {
            #name::#variant(_) => ::sotu::Outcome::Super,
        }
    });

    let arms = arms
        .iter()
        .map(|arm| dispatch_arm(name, shared_storage, arm))
        .chain(final_arms)
        .chain(mount_arms);

    let leaves = leaf_variants(dispatch);

    let [entry_action, exit_action] = [
        (format_ident!("call_entry_action"), entry_actions),
        (format_ident!("call_exit_action"), exit_actions),
    ]
    .map(|(method, actions)| {
        let mount_arms = mounts
            .iter()
            .map(|mount| state_lifecycle_arm(name, mount, &method, mode));

        lifecycle_method(
            name,
            shared_storage,
            context_type,
            &method,
            actions.as_ref(),
            &leaves,
            mount_arms.collect(),
            mode,
        )
    });

    let completion = completions.as_ref().map(|completions| {
        completion_method(
            name,
            shared_storage,
            context_type,
            completions,
            mounts,
            mode,
        )
    });

    let parents = parents.as_ref().map(|parents| {
        let lifted = mounts
            .iter()
            .map(|mount| lifted_state_parent_arm(name, &parents.superstate.name, mount, mode));

        parent_method(name, parents, lifted.collect())
    });

    let same_state =
        (!mounts.is_empty()).then(|| state_same_state_method(name, dispatch, mounts, mode));

    // Machines without final states keep the default, which reports no state final.
    let is_final = (!final_variants.is_empty()).then(|| {
        quote! {
            fn is_final(&self) -> bool {
                ::core::matches!(self, #(#name::#final_variants {})|*)
            }
        }
    });

    let boundary = (!mounts.is_empty()).then(|| state_boundary_methods(dispatch, mounts, mode));

    let internal_transition =
        (!mounts.is_empty()).then(|| internal_transition_methods(dispatch, mounts, mode));

    let generics = with_mount_bounds(generics, mounts, mode);
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let module = mode_module(mode);
    let output = method_output(mode, Some(&quote!(::sotu::Outcome<#shared_storage>)));

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
            }
        },
    );

    quote! {
        impl #impl_generics #module::State<#shared_storage> for #state #where_clause {
            fn call_handler<'ctx, 'data: 'ctx>(
                &mut self,
                #shared_storage_parameter: &mut #shared_storage,
                #event_parameter: &#event_type,
                #context_parameter: &mut #context_type,
            ) #output {
                #body
            }

            #entry_action

            #exit_action

            #completion

            #parents

            #same_state

            #is_final

            #boundary

            #internal_transition
        }
    }
}

/// Return the variants of the leaf states that are not mounts: those of the
/// states with a handler, then those of the final states.
fn leaf_variants(dispatch: &DispatchIr) -> Vec<&Ident> {
    dispatch
        .arms
        .iter()
        .map(|arm| &arm.pattern.variant)
        .chain(&dispatch.final_variants)
        .collect()
}

/// Generate the arm of `State::superstate` for `mount`, which lifts the
/// superstate of the child's state into the mount's superstate variant, or
/// returns the mount node if the child's state is at the child's top level.
fn lifted_state_parent_arm(
    enum_name: &Ident,
    superstate: &Ident,
    mount: &MountIr,
    mode: Mode,
) -> TokenStream {
    let variant = &mount.variant;
    let child_parent = child_call(&mount.machine, mode, ChildCall::StateSuperstate);

    quote! {
        #enum_name::#variant(state) => ::core::option::Option::Some(#superstate::#variant(
            match #child_parent(state) {
                ::core::option::Option::Some(superstate) => {
                    ::sotu::SubmachineNode::Inner(superstate)
                }
                ::core::option::Option::None => ::sotu::SubmachineNode::Mount,
            },
        )),
    }
}

/// Generate `State::same_state` for a machine with mounts.
///
/// Leaf states compare by variant, and two states of the same mount are the
/// same state exactly when the child's states are.
fn state_same_state_method(
    enum_name: &Ident,
    dispatch: &DispatchIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let leaves = leaf_variants(dispatch);

    let leaf_arms = leaves.iter().map(|variant| {
        quote! {
            (#enum_name::#variant { .. }, #enum_name::#variant { .. }) => true,
        }
    });

    let mount_arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let child_same = child_call(&mount.machine, mode, ChildCall::StateSame);

        quote! {
            (#enum_name::#variant(first), #enum_name::#variant(second)) => {
                #child_same(first, second)
            }
        }
    });

    // With a single variant the pairs above are exhaustive, and a wildcard arm
    // would be reported as unreachable in the user's crate.
    let different_variants = (leaves.len() + mounts.len() > 1).then(|| quote!(_ => false,));

    quote! {
        fn same_state(&self, other: &Self) -> bool {
            match (self, other) {
                #(#leaf_arms)*
                #(#mount_arms)*
                #different_variants
            }
        }
    }
}

// MARK: Child Calls

/// A function through which a parent calls into one of its mounted children.
///
/// A blocking parent calls the blocking traits of the child, and an awaitable
/// parent calls `AwaitableSubmachine`. A call takes the same arguments in both
/// modes, so a call site differs between them only by the `.await` that
/// [`awaited`] returns.
#[derive(Clone, Copy)]
enum ChildCall {
    /// The superstate enclosing a child state, borrowing from the state.
    StateSuperstate,
    /// The superstate enclosing a child superstate, which a blocking parent
    /// borrows and an awaitable one consumes.
    SuperstateParent,
    StateSame,
    SuperstateSame,
    StateDepth,
    SuperstateDepth,
    StateIsAddressed,
    SuperstateIsAddressed,
    StateDispatch,
    SuperstateDispatch,
    StateEntry,
    StateExit,
    SuperstateEntry,
    SuperstateExit,
    /// Running the initial effect of a child superstate.
    SuperstateInitialEffect,
    /// Leaving a child superstate without its exit action, which releases
    /// the instance of a mount node.
    SuperstateLeaveSilently,
    BeforeDispatch,
    AfterDispatch,
    BeforeTransition,
    AfterTransition,
    InternalTransitionNesting,
    /// The hook of a child state that runs at one nesting level of a
    /// transition that stays inside a mount. Only blocking parents call it
    /// through this variant, while an awaitable parent calls the two
    /// transition hook functions of `AwaitableSubmachine`.
    InternalTransitionHook,
    /// Running an effect through the effect handler of the child.
    Effect,
    /// Running the entry effect that a record of the child carries.
    EntryEffect,
    /// Running the next due exit effect of a record of the child.
    NextDueExit,
}

/// Return the path of the function that `call` names for the child `machine`
/// in a parent of `mode`.
fn child_call(machine: &Type, mode: Mode, call: ChildCall) -> TokenStream {
    let state_trait = state_trait(machine, Mode::Blocking);
    let superstate_trait = superstate_trait(machine, Mode::Blocking);
    let machine_trait = quote!(<#machine as ::sotu::blocking::IntoStateMachine>);

    let state_extension = quote! {
        <<#machine as ::sotu::Machine>::State
            as ::sotu::blocking::StateExt<#machine>>
    };

    let superstate_extension = quote! {
        <<#machine as ::sotu::blocking::IntoStateMachine>::Superstate<'_>
            as ::sotu::blocking::SuperstateExt<#machine>>
    };

    let (blocking, awaitable) = match call {
        ChildCall::StateSuperstate => (quote!(#state_trait::superstate), "state_superstate"),
        ChildCall::SuperstateParent => (quote!(#superstate_trait::superstate), "superstate_parent"),
        ChildCall::StateSame => (quote!(#state_trait::same_state), "state_same"),
        ChildCall::SuperstateSame => (quote!(#superstate_trait::same_state), "superstate_same"),
        ChildCall::StateDepth => (quote!(#state_extension::depth), "state_depth"),
        ChildCall::SuperstateDepth => (quote!(#superstate_extension::depth), "superstate_depth"),
        ChildCall::StateIsAddressed => (quote!(#state_trait::__is_addressed), "state_is_addressed"),
        ChildCall::SuperstateIsAddressed => (
            quote!(#superstate_trait::__is_addressed),
            "superstate_is_addressed",
        ),
        ChildCall::StateDispatch => (quote!(#state_trait::__dispatch), "dispatch_state"),
        ChildCall::SuperstateDispatch => {
            (quote!(#superstate_trait::__dispatch), "dispatch_superstate")
        }
        ChildCall::StateEntry => (quote!(#state_trait::call_entry_action), "enter_state"),
        ChildCall::StateExit => (quote!(#state_trait::call_exit_action), "exit_state"),
        ChildCall::SuperstateEntry => (
            quote!(#superstate_trait::call_entry_action),
            "enter_superstate",
        ),
        ChildCall::SuperstateExit => (
            quote!(#superstate_trait::call_exit_action),
            "exit_superstate",
        ),
        ChildCall::SuperstateInitialEffect => (
            quote!(#superstate_trait::__run_initial_effect),
            "run_superstate_initial_effect",
        ),
        ChildCall::SuperstateLeaveSilently => (
            quote!(#superstate_trait::__leave_silently),
            "leave_superstate_silently",
        ),
        ChildCall::BeforeDispatch => (quote!(#machine_trait::before_dispatch), "before_dispatch"),
        ChildCall::AfterDispatch => (quote!(#machine_trait::after_dispatch), "after_dispatch"),
        ChildCall::BeforeTransition => (
            quote!(#machine_trait::before_transition),
            "before_transition",
        ),
        ChildCall::AfterTransition => {
            (quote!(#machine_trait::after_transition), "after_transition")
        }
        ChildCall::InternalTransitionNesting => (
            quote!(#state_trait::__internal_transition_nesting),
            "internal_transition_nesting",
        ),
        ChildCall::InternalTransitionHook => {
            if mode == Mode::Awaitable {
                unreachable!("awaitable parents select the hook function by phase");
            }

            (
                quote!(#state_trait::__internal_transition_hook),
                "internal_transition_hook",
            )
        }
        ChildCall::Effect => (quote!(#machine_trait::call_effect), "call_effect"),
        ChildCall::EntryEffect => (
            quote!(#machine_trait::__run_entry_effect),
            "run_entry_effect",
        ),
        ChildCall::NextDueExit => (
            quote!(#machine_trait::__run_next_due_exit),
            "run_next_due_exit",
        ),
    };

    match mode {
        Mode::Blocking => blocking,
        Mode::Awaitable => awaitable_call(machine, awaitable),
    }
}

/// Return the path of the function `name` of `AwaitableSubmachine` for the
/// child `machine`.
fn awaitable_call(machine: &Type, name: &str) -> TokenStream {
    let name = format_ident!("{name}");

    quote!(<#machine as ::sotu::private::AwaitableSubmachine>::#name)
}

/// Return the `.await` that follows a call into a child in an awaitable
/// parent, or nothing in a blocking one.
fn awaited(mode: Mode) -> Option<TokenStream> {
    (mode == Mode::Awaitable).then(|| quote!(.await))
}

/// Return `generics` with the bounds that every mounted machine must satisfy.
///
/// Each bound is spanned at the value of the `machine` key, so a child that
/// does not satisfy it is reported there.
fn with_mount_bounds(generics: &Generics, mounts: &[MountIr], mode: Mode) -> Generics {
    let mut generics = generics.clone();

    for mount in mounts {
        let machine = &mount.machine;
        let predicates = &mut generics.make_where_clause().predicates;

        predicates.push(match mode {
            Mode::Blocking => parse_quote_spanned! {machine.span()=>
                #machine: ::sotu::private::BlockingSubmachine
            },
            Mode::Awaitable => parse_quote_spanned! {machine.span()=>
                #machine: ::sotu::private::AwaitableSubmachine
            },
        });

        // Without an exit point handler, the parent has nowhere to route an exit of
        // the child, so the child must not be able to exit.
        if mount.exit_point_handler.is_none() {
            predicates.push(parse_quote_spanned! {machine.span()=>
                #machine: ::sotu::private::ExitPointlessSubmachine
            });
        }
    }

    generics
}

// MARK: Superstate Dispatch

fn superstate_dispatch_impl(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let SuperstateIr {
        ty,
        visibility: _,
        derives: _,
        variants,
        shared_storage,
        generics,
        event_type,
        context_type,
        state: _,
        constructor_generics: _,
        shared_storage_parameter,
        event_parameter,
        context_parameter,
        arms,
        entry_actions,
        exit_actions,
        completions,
        parents,
        consuming_parents: _,
    } = superstate;

    let name = &ty.name;
    let declared = superstate_type(ty, &quote!('sub));
    let elided = superstate_type(ty, &quote!('_));
    let mut generics = generics.clone();

    if has_lifetime(ty) {
        generics.params.insert(0, parse_quote!('sub));
    }

    let generics = with_mount_bounds(&generics, mounts, mode);
    let (impl_generics, _, where_clause) = generics.split_for_impl();

    let mount_arms = mounts
        .iter()
        .map(|mount| mount_handler_arms(name, shared_storage, shared_storage_parameter, mount));

    let arms = arms
        .iter()
        .map(|arm| dispatch_arm(name, shared_storage, arm))
        .chain(mount_arms);

    let composites: Vec<&Ident> = variants.iter().map(|variant| &variant.name).collect();

    let [entry_action, exit_action] = [
        (format_ident!("call_entry_action"), entry_actions),
        (format_ident!("call_exit_action"), exit_actions),
    ]
    .map(|(method, actions)| {
        let mount_arms = mounts
            .iter()
            .map(|mount| superstate_lifecycle_arms(name, shared_storage, mount, &method, mode));

        lifecycle_method(
            name,
            shared_storage,
            context_type,
            &method,
            actions.as_ref(),
            &composites,
            mount_arms.collect(),
            mode,
        )
    });

    let parents = match mode {
        Mode::Blocking => {
            let lifted = mounts.iter().map(|mount| {
                let child_parent =
                    child_call(&mount.machine, Mode::Blocking, ChildCall::SuperstateParent);

                lifted_superstate_parent_arms(name, mount, &child_parent)
            });

            parent_method(name, parents, lifted.collect())
        }
        Mode::Awaitable => consuming_parent_method(name, parents, mounts),
    };

    let same_variant_arms = variants.iter().map(|variant| {
        let variant_name = &variant.name;

        quote! {
            (#name::#variant_name { .. }, #name::#variant_name { .. }) => true,
        }
    });

    let same_mount_arms = mounts
        .iter()
        .map(|mount| superstate_same_mount_arms(name, mount, mode));

    // With a single variant the pairs above are exhaustive, and a wildcard arm
    // would be reported as unreachable in the user's crate. A mount variant
    // pairs its mount node with the child's superstates, which the pairs above
    // leave out.
    let different_variants =
        (variants.len() > 1 || !mounts.is_empty()).then(|| quote!(_ => false,));

    let leave_silently =
        (!mounts.is_empty()).then(|| superstate_leave_silently_method(superstate, mounts, mode));

    let boundary =
        (!mounts.is_empty()).then(|| superstate_boundary_methods(superstate, mounts, mode));

    let completion = completions.as_ref().map(|completions| {
        completion_method(
            name,
            shared_storage,
            context_type,
            completions,
            mounts,
            mode,
        )
    });

    let initial_effect = superstate_initial_effect_method(superstate, mounts);

    let run_initial_effect = (!mounts.is_empty())
        .then(|| superstate_run_initial_effect_method(superstate, mounts, mode));

    let initial_entries =
        (!mounts.is_empty()).then(|| superstate_initial_entries_method(superstate, mounts));

    let module = mode_module(mode);
    let output = method_output(mode, Some(&quote!(::sotu::Outcome<#shared_storage>)));

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
            }
        },
    );

    quote! {
        impl #impl_generics #module::Superstate<#shared_storage> for #declared
        #where_clause
        {
            fn call_handler<'ctx, 'data: 'ctx>(
                &mut self,
                #shared_storage_parameter: &mut #shared_storage,
                #event_parameter: &#event_type,
                #context_parameter: &mut #context_type,
            ) #output {
                #body
            }

            #entry_action

            #exit_action

            #completion

            #initial_effect

            #run_initial_effect

            #initial_entries

            #parents

            fn same_state(&self, other: &#elided) -> bool {
                match (self, other) {
                    #(#same_variant_arms)*
                    #(#same_mount_arms)*
                    #different_variants
                }
            }

            #leave_silently

            #boundary
        }
    }
}

/// Generate `Superstate::initial_effect` of the superstate enum.
///
/// A machine whose superstates name no initial function generates no method,
/// which keeps the `None` default of the trait. The wildcard arm covers the
/// other variants and is emitted only if they exist.
fn superstate_initial_effect_method(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
) -> Option<TokenStream> {
    let name = &superstate.ty.name;
    let shared_storage = &superstate.shared_storage;
    let path = expression_path(shared_storage);

    let arms: Vec<TokenStream> = superstate
        .variants
        .iter()
        .filter_map(|variant| {
            let Some(InitialSource::Function(function)) = &variant.initial else {
                return None;
            };
            let variant_name = &variant.name;

            Some(quote! {
                #name::#variant_name { .. } => ::core::option::Option::Some(#path::#function().1),
            })
        })
        .collect();

    if arms.is_empty() {
        return None;
    }

    let has_other_variants = arms.len() < superstate.variants.len() + mounts.len();
    let other_variants = has_other_variants.then(|| quote!(_ => ::core::option::Option::None,));

    Some(quote! {
        fn initial_effect(
            &self,
        ) -> ::core::option::Option<<#shared_storage as ::sotu::Machine>::Effect> {
            match self {
                #(#arms)*
                #other_variants
            }
        }
    })
}

/// Generate `Superstate::__run_initial_effect` of a superstate enum with
/// mounts.
///
/// Entering a mount node through its initial transition takes the initial
/// transition of the child machine, and a superstate of the child takes its
/// own. Both run through the child's effect handler with the child's storage,
/// and are skipped if user code emptied the instance field. A superstate of
/// this machine runs its effect through this machine's effect handler, and the
/// wildcard arm that covers them is emitted only if there are any.
fn superstate_run_initial_effect_method(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let name = &superstate.ty.name;
    let shared_storage = &superstate.shared_storage;
    let context_type = &superstate.context_type;
    let shared_storage_parameter = generated_ident("shared_storage");
    let context_parameter = generated_ident("context");
    let module = mode_module(mode);
    let awaited = awaited(mode);

    let arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let machine_effect = child_machine_initial_effect(mount, mode);
        let superstate_effect = child_action(mount, ChildCall::SuperstateInitialEffect, mode);

        quote! {
            #name::#variant(::sotu::SubmachineNode::Mount) => #machine_effect,
            #name::#variant(::sotu::SubmachineNode::Inner(state)) => #superstate_effect,
        }
    });

    let own_superstates = (!superstate.variants.is_empty()).then(|| {
        let effect = generated_ident("effect");

        quote! {
            _ => {
                if let ::core::option::Option::Some(#effect) =
                    <Self as #module::Superstate<#shared_storage>>::initial_effect(self)
                {
                    <#shared_storage as #module::IntoStateMachine>::call_effect(
                        #shared_storage_parameter,
                        &#effect,
                        #context_parameter,
                    )#awaited;
                }
            }
        }
    });

    let output = method_output(mode, None);

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
                #own_superstates
            }
        },
    );

    quote! {
        fn __run_initial_effect<'ctx, 'data: 'ctx>(
            &mut self,
            #shared_storage_parameter: &mut #shared_storage,
            #context_parameter: &mut #context_type,
        ) #output {
            #body
        }
    }
}

/// Generate `Superstate::__initial_entries` of a superstate enum with mounts.
///
/// The initial target of a superstate of this machine carries the entry
/// effects that its expression or function builds. Entering a mount node
/// through its initial transition takes the initial target of the child machine,
/// and a superstate of the child takes its own. The record of a child is
/// wrapped into one of this machine unless it is empty. The target of a
/// function that lies outside its composite is entered directly, so it carries
/// nothing. The wildcard arm that covers the superstates without an initial
/// transition is emitted only if there are any.
fn superstate_initial_entries_method(superstate: &SuperstateIr, mounts: &[MountIr]) -> TokenStream {
    let name = &superstate.ty.name;
    let shared_storage = &superstate.shared_storage;
    let state_name = &superstate.state.name;
    let path = expression_path(shared_storage);
    let entries_type = ExitRecordNames::of(shared_storage).entries;
    let target = generated_ident("target");
    let child_entries = generated_ident("child_entries");
    let inner = generated_ident("inner");

    let own_arms = superstate.variants.iter().filter_map(|variant| {
        let variant_name = &variant.name;

        let body = match variant.initial.as_ref()? {
            InitialSource::Function(function) => {
                let inside = initial_target_is_inside(state_name, variant, &target);

                quote! {
                    let #target = #path::#function().0;

                    if #inside {
                        ::sotu::private::target_parts::<#shared_storage>(#target).2
                    } else {
                        <<#shared_storage as ::sotu::Machine>::Mounts
                            as ::sotu::private::Mounts<#shared_storage>>::no_entries()
                    }
                }
            }
            InitialSource::Expression(expression) => quote! {
                ::sotu::private::target_parts::<#shared_storage>(
                    ::core::convert::Into::<::sotu::StateTarget<#shared_storage>>::into(
                        #expression
                    )
                ).2
            },
        };

        Some(quote!(#name::#variant_name { .. } => { #body }))
    });

    let own_arms: Vec<TokenStream> = own_arms.collect();

    let has_other_variants = own_arms.len() < superstate.variants.len();
    let other_variants = has_other_variants.then(|| {
        quote! {
            _ => <<#shared_storage as ::sotu::Machine>::Mounts
                as ::sotu::private::Mounts<#shared_storage>>::no_entries(),
        }
    });

    let mount_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant, machine, ..
        } = mount;

        let lift = quote! {
            ::sotu::private::lift_entries::<#machine, #shared_storage>(
                #child_entries,
                |#inner| #entries_type::#variant {
                    effect: ::core::option::Option::None,
                    vertex: ::core::option::Option::None,
                    inner: #inner,
                },
            )
        };

        quote! {
            #name::#variant(::sotu::SubmachineNode::Mount) => {
                let (_, _, #child_entries) = ::sotu::private::target_parts::<#machine>(
                    <#machine as ::sotu::Machine>::initial()
                );

                #lift
            }
            #name::#variant(::sotu::SubmachineNode::Inner(state)) => {
                let #child_entries =
                    <#machine as ::sotu::private::Submachine>::__superstate_initial_entries(state);

                #lift
            }
        }
    });

    quote! {
        fn __initial_entries(
            &self,
        ) -> <<#shared_storage as ::sotu::Machine>::Mounts
            as ::sotu::private::Mounts<#shared_storage>>::Entries
        {
            match self {
                #(#own_arms)*
                #(#mount_arms)*
                #other_variants
            }
        }
    }
}

/// Generate `Superstate::__leave_silently` of the superstate enum.
///
/// The mount node releases the instance of its field without running the
/// exit action, since the instance is discarded together with the whole
/// machine. A superstate of the child forwards to the child's storage, so the
/// instances of nested mounts are released as well. Neither mode passes a
/// context or awaits anything, which lets a terminating machine finish
/// without suspending. Every other superstate variant is left as it is, and
/// the wildcard arm that covers them is emitted only if they exist, since an
/// unreachable arm would be reported in the user's crate.
fn superstate_leave_silently_method(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let name = &superstate.ty.name;
    let shared_storage = &superstate.shared_storage;
    let shared_storage_parameter = generated_ident("shared_storage");
    let submachine = generated_ident("submachine");

    let arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let release = field_call(mount, "MountField", "release");
        let storage = field_call(mount, "MountField", "get_mut");
        let child_leave = child_call(&mount.machine, mode, ChildCall::SuperstateLeaveSilently);

        quote! {
            #name::#variant(::sotu::SubmachineNode::Mount) => #release,
            #name::#variant(::sotu::SubmachineNode::Inner(state)) => {
                if let ::core::option::Option::Some(#submachine) = #storage {
                    #child_leave(state, #submachine);
                }
            }
        }
    });

    let other_variants = (!superstate.variants.is_empty()).then(|| quote!(_ => {}));

    quote! {
        fn __leave_silently(&mut self, #shared_storage_parameter: &mut #shared_storage) {
            match self {
                #(#arms)*
                #other_variants
            }
        }
    }
}

/// Generate the arms of `Superstate::call_handler` for `mount`.
///
/// The child's superstates defer every event, since dispatch reaches them
/// through `__dispatch`, which projects the event into the child, and the
/// mount node calls the mount handler.
fn mount_handler_arms(
    enum_name: &Ident,
    shared_storage: &Type,
    shared_storage_parameter: &Ident,
    mount: &MountIr,
) -> TokenStream {
    let variant = &mount.variant;
    let handler = call(shared_storage, &mount.handler);

    // Without the instance, the event passes on to the mount's superstates.
    let mount_call = if mount.takes_submachine {
        instance_call(
            mount,
            shared_storage_parameter,
            &handler,
            &quote!(::sotu::Outcome::Super),
        )
    } else {
        handler
    };

    quote! {
        #enum_name::#variant(::sotu::SubmachineNode::Inner(_)) => ::sotu::Outcome::Super,
        #enum_name::#variant(::sotu::SubmachineNode::Mount) => #mount_call,
    }
}

/// Generate `call` with the `submachine` input bound to the mount's instance,
/// borrowed from the shared storage named `shared_storage_parameter`.
///
/// The instance is absent only when user code emptied an active instance
/// field, and the expression is then `vacant` instead. The access to the
/// instance is spanned at the value of the `field` key, so a field of the
/// wrong type is reported there.
fn instance_call(
    mount: &MountIr,
    shared_storage_parameter: &Ident,
    call: &TokenStream,
    vacant: &TokenStream,
) -> TokenStream {
    let MountIr { machine, field, .. } = mount;
    let submachine = generated_ident("submachine");
    let storage_access = quote_spanned! {field.span()=>
        ::sotu::private::MountField::<#machine>::get_mut(&mut #shared_storage_parameter.#field)
    };

    quote! {
        match #storage_access {
            ::core::option::Option::Some(#submachine) => #call,
            ::core::option::Option::None => #vacant,
        }
    }
}

/// Generate the arms of `Superstate::superstate` for `mount`.
///
/// The mount node returns its own parent. A superstate of the child returns
/// the parent that `child_parent` computes from it, lifted into the mount's
/// variant, or the mount node if it is at the child's top level.
fn lifted_superstate_parent_arms(
    enum_name: &Ident,
    mount: &MountIr,
    child_parent: &TokenStream,
) -> TokenStream {
    let variant = &mount.variant;
    let parent = parent_value(enum_name, mount.parent.as_ref());

    quote! {
        #enum_name::#variant(::sotu::SubmachineNode::Mount) => #parent,
        #enum_name::#variant(::sotu::SubmachineNode::Inner(superstate)) => {
            ::core::option::Option::Some(#enum_name::#variant(
                match #child_parent(superstate) {
                    ::core::option::Option::Some(parent) => {
                        ::sotu::SubmachineNode::Inner(parent)
                    }
                    ::core::option::Option::None => ::sotu::SubmachineNode::Mount,
                },
            ))
        }
    }
}

/// Generate the arms of `Superstate::same_state` for `mount`.
///
/// The mount node is the same node as itself, and two superstates of the child
/// are the same node exactly when the child says so.
fn superstate_same_mount_arms(enum_name: &Ident, mount: &MountIr, mode: Mode) -> TokenStream {
    let variant = &mount.variant;
    let child_same = child_call(&mount.machine, mode, ChildCall::SuperstateSame);

    quote! {
        (
            #enum_name::#variant(::sotu::SubmachineNode::Mount),
            #enum_name::#variant(::sotu::SubmachineNode::Mount),
        ) => true,
        (
            #enum_name::#variant(::sotu::SubmachineNode::Inner(first)),
            #enum_name::#variant(::sotu::SubmachineNode::Inner(second)),
        ) => #child_same(first, second),
    }
}

// MARK: Shared Dispatch

fn action_method(
    enum_name: &Ident,
    shared_storage: &Type,
    context_type: &Type,
    method: &Ident,
    actions: &ActionDispatchIr,
    mode: Mode,
) -> TokenStream {
    let shared_storage_parameter = &actions.shared_storage_parameter;
    let context_parameter = &actions.context_parameter;

    let arms = actions
        .arms
        .iter()
        .map(|arm| action_arm(enum_name, shared_storage, arm));

    let output = method_output(mode, None);

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
            }
        },
    );

    quote! {
        fn #method<'ctx, 'data: 'ctx>(
            &mut self,
            #shared_storage_parameter: &mut #shared_storage,
            #context_parameter: &mut #context_type,
        ) #output {
            #body
        }
    }
}

/// Generate `call_completion` of a node enum from `completions`.
///
/// A node that names a completion function answers with the outcome that
/// function returns, and every other node, including the variants of
/// `mounts`, answers `Outcome::Handled`, as the default of the trait does.
fn completion_method(
    enum_name: &Ident,
    shared_storage: &Type,
    context_type: &Type,
    completions: &ActionDispatchIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let shared_storage_parameter = &completions.shared_storage_parameter;
    let context_parameter = &completions.context_parameter;

    let arms = completions
        .arms
        .iter()
        .map(|arm| completion_arm(enum_name, shared_storage, arm));

    let mount_arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;

        quote! {
            #enum_name::#variant(_) => ::sotu::Outcome::Handled,
        }
    });

    let output = method_output(mode, Some(&quote!(::sotu::Outcome<#shared_storage>)));

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
                #(#mount_arms)*
            }
        },
    );

    quote! {
        fn call_completion<'ctx, 'data: 'ctx>(
            &mut self,
            #shared_storage_parameter: &mut #shared_storage,
            #context_parameter: &mut #context_type,
        ) #output {
            #body
        }
    }
}

/// Generate `superstate`, matching the variants of `parents` and then the
/// arms in `mount_arms`.
fn parent_method(
    enum_name: &Ident,
    parents: &ParentDispatchIr,
    mount_arms: Vec<TokenStream>,
) -> TokenStream {
    let elided = superstate_type(&parents.superstate, &quote!('_));

    let arms = parents
        .arms
        .iter()
        .map(|arm| parent_arm(enum_name, &parents.superstate.name, arm))
        .chain(mount_arms);

    quote! {
        fn superstate(&mut self) -> ::core::option::Option<#elided> {
            match self {
                #(#arms)*
            }
        }
    }
}

/// Generate the consuming `superstate` of an awaitable superstate enum, which
/// moves the fields that the parent borrows from `self` into the parent.
///
/// A mount variant asks the child for the parent of the child's superstate, so
/// that the borrows of the child's superstate move into the lifted parent too.
fn consuming_parent_method(
    enum_name: &Ident,
    parents: &ParentDispatchIr,
    mounts: &[MountIr],
) -> TokenStream {
    let arms = parents
        .arms
        .iter()
        .map(|arm| parent_arm(enum_name, &parents.superstate.name, arm));

    let lifted = lifted_consuming_parent_arms(enum_name, mounts);

    quote! {
        fn superstate(self) -> ::core::option::Option<Self> {
            match self {
                #(#arms)*
                #(#lifted)*
            }
        }
    }
}

fn parent_arm(enum_name: &Ident, superstate: &Ident, arm: &ParentArmIr) -> TokenStream {
    let pattern = pattern(enum_name, &arm.pattern);

    let parent = parent_value(superstate, arm.parent.as_ref());

    quote! {
        #pattern => #parent,
    }
}

/// Generate the optional superstate value that `parent` describes.
fn parent_value(superstate: &Ident, parent: Option<&ParentIr>) -> TokenStream {
    match parent {
        Some(ParentIr {
            variant,
            is_mount: true,
            ..
        }) => quote! {
            ::core::option::Option::Some(#superstate::#variant(::sotu::SubmachineNode::Mount))
        },
        Some(ParentIr {
            variant,
            fields,
            is_mount: false,
        }) => {
            let fields = fields
                .iter()
                .map(|ParentFieldIr { name, value }| field_initializer(name, value.as_ref()));

            quote! {
                ::core::option::Option::Some(#superstate::#variant {
                    #(#fields),*
                })
            }
        }
        None => quote!(::core::option::Option::None),
    }
}

fn dispatch_arm(enum_name: &Ident, shared_storage: &Type, arm: &ArmIr) -> TokenStream {
    let pattern = pattern(enum_name, &arm.pattern);
    let call = call(shared_storage, &arm.call);

    quote! {
        #pattern => #call,
    }
}

fn action_arm(enum_name: &Ident, shared_storage: &Type, arm: &ActionArmIr) -> TokenStream {
    let pattern = pattern(enum_name, &arm.pattern);

    match &arm.call {
        Some(action) => {
            let call = call(shared_storage, action);

            quote! {
                #pattern => #call,
            }
        }
        None => quote! {
            #pattern => {}
        },
    }
}

fn completion_arm(enum_name: &Ident, shared_storage: &Type, arm: &ActionArmIr) -> TokenStream {
    let pattern = pattern(enum_name, &arm.pattern);

    match &arm.call {
        Some(completion) => {
            let call = call(shared_storage, completion);

            quote! {
                #pattern => #call,
            }
        }
        None => quote! {
            #pattern => ::sotu::Outcome::Handled,
        },
    }
}

fn pattern(enum_name: &Ident, pattern: &PatternIr) -> TokenStream {
    let PatternIr {
        variant,
        bindings,
        has_rest,
    } = pattern;

    let rest = has_rest.then(|| quote!(..));

    quote! {
        #enum_name::#variant { #(#bindings,)* #rest }
    }
}

fn call(shared_storage: &Type, call: &CallIr) -> TokenStream {
    let CallIr {
        function,
        arguments,
        is_async,
    } = call;

    let path = expression_path(shared_storage);

    // Only an awaitable machine has `async` functions, and its calls sit in
    // the `async move` blocks of its methods.
    let awaited = is_async.then(|| quote!(.await));

    quote! {
        #path::#function(#(#arguments),*)#awaited
    }
}

/// Write `ty` as the path that qualifies a call to one of its associated functions.
///
/// Generic arguments in expression position need the turbofish, as in
/// `Tagger::<'a>::tagging`. A type that is not a path is qualified as `<Type>`.
fn expression_path(ty: &Type) -> TokenStream {
    let Type::Path(path) = ty else {
        return quote!(<#ty>);
    };

    let mut path = path.clone();

    for segment in &mut path.path.segments {
        if let PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
            arguments.colon2_token = Some(<Token![::]>::default());
        }
    }

    quote!(#path)
}

// MARK: Mount Lifecycle

/// Generate the entry or exit action `method` of a node enum.
///
/// Without `mount_arms`, the method exists only if a node has an action.
/// Otherwise it always exists, because entering and leaving a mount creates
/// and drops the child's instance and runs the child's actions. Each of the
/// `variants` then gets an arm from `actions`, or an empty arm if no node of
/// the enum has an action. An awaitable method awaits the action of every arm.
// Each argument comes from a different part of the lowered machine, and a
// struct bundling them would be built at the two call sites alone.
#[allow(clippy::too_many_arguments)]
fn lifecycle_method(
    enum_name: &Ident,
    shared_storage: &Type,
    context_type: &Type,
    method: &Ident,
    actions: Option<&ActionDispatchIr>,
    variants: &[&Ident],
    mount_arms: Vec<TokenStream>,
    mode: Mode,
) -> Option<TokenStream> {
    if mount_arms.is_empty() {
        return actions.map(|actions| {
            action_method(
                enum_name,
                shared_storage,
                context_type,
                method,
                actions,
                mode,
            )
        });
    }

    // The mount arms use both parameters, so neither is underscored.
    let shared_storage_parameter = generated_ident("shared_storage");
    let context_parameter = generated_ident("context");

    let arms: Vec<TokenStream> = match actions {
        Some(actions) => actions
            .arms
            .iter()
            .map(|arm| action_arm(enum_name, shared_storage, arm))
            .collect(),
        None => variants
            .iter()
            .map(|variant| quote!(#enum_name::#variant { .. } => {}))
            .collect(),
    };

    let output = method_output(mode, None);

    let body = method_body(
        mode,
        quote! {
            match self {
                #(#arms)*
                #(#mount_arms)*
            }
        },
    );

    Some(quote! {
        fn #method<'ctx, 'data: 'ctx>(
            &mut self,
            #shared_storage_parameter: &mut #shared_storage,
            #context_parameter: &mut #context_type,
        ) #output {
            #body
        }
    })
}

/// Generate the arm of the state action `method` for `mount`, which runs the
/// same action of the child's state on the child's storage.
fn state_lifecycle_arm(
    enum_name: &Ident,
    mount: &MountIr,
    method: &Ident,
    mode: Mode,
) -> TokenStream {
    let variant = &mount.variant;

    let call = if method == "call_entry_action" {
        ChildCall::StateEntry
    } else {
        ChildCall::StateExit
    };

    let child_action = child_action(mount, call, mode);

    quote! {
        #enum_name::#variant(state) => #child_action,
    }
}

/// Generate the arms of the superstate action `method` for `mount`.
///
/// Entering the mount node fills an empty instance field with a new child, and
/// leaving it releases the field, so an `Option` field is `Some` exactly while
/// the mount node is active. Since the mount node is entered before and left
/// after every node of the child, the child's actions always find its storage.
/// The mount's own entry action runs after the instance is filled and its exit
/// action before the instance is released, so both can borrow it. A superstate
/// of the child runs the same action of the child's superstate on the child's
/// storage.
fn superstate_lifecycle_arms(
    enum_name: &Ident,
    shared_storage: &Type,
    mount: &MountIr,
    method: &Ident,
    mode: Mode,
) -> TokenStream {
    let variant = &mount.variant;

    let is_entry = method == "call_entry_action";

    let instance = if is_entry {
        match &mount.factory {
            Some(factory) => factory_call(shared_storage, mount, factory),
            None => field_call(mount, "DefaultInstance", "fill_default"),
        }
    } else {
        field_call(mount, "MountField", "release")
    };

    let action = if is_entry {
        &mount.entry_action
    } else {
        &mount.exit_action
    };

    let mount_node = match action {
        Some(action) => {
            let action = mount_action(shared_storage, mount, action);

            let steps = if is_entry {
                [&instance, &action]
            } else {
                [&action, &instance]
            };

            quote! {
                {
                    #(#steps;)*
                }
            }
        }
        None => instance,
    };

    let call = if is_entry {
        ChildCall::SuperstateEntry
    } else {
        ChildCall::SuperstateExit
    };

    let child_action = child_action(mount, call, mode);

    quote! {
        #enum_name::#variant(::sotu::SubmachineNode::Mount) => #mount_node,
        #enum_name::#variant(::sotu::SubmachineNode::Inner(state)) => #child_action,
    }
}

/// Generate the call of the mount's `action`, which is skipped if it takes the
/// `submachine` input and the instance is absent.
fn mount_action(shared_storage: &Type, mount: &MountIr, action: &MountActionIr) -> TokenStream {
    let call = call(shared_storage, &action.call);

    if action.takes_submachine {
        instance_call(
            mount,
            &generated_ident("shared_storage"),
            &call,
            &quote!({}),
        )
    } else {
        call
    }
}

/// Generate the creation of the child through `factory` when the mount's
/// instance field is vacant.
///
/// The field is checked before the factory borrows the whole shared storage,
/// and a field that already holds an instance keeps it. Every token is
/// spanned at the value of the `factory` key, so a persistent field is
/// reported there.
fn factory_call(shared_storage: &Type, mount: &MountIr, factory: &Path) -> TokenStream {
    let MountIr { machine, field, .. } = mount;
    let shared_storage_parameter = generated_ident("shared_storage");
    let context = generated_ident("context");
    let instance = generated_ident("instance");
    let span = factory.span();
    let factory = factory_path(shared_storage, factory);

    quote_spanned! {span=>
        if ::sotu::private::FactoryInstance::<#machine>::is_vacant(&#shared_storage_parameter.#field) {
            let #instance = (#factory)(#shared_storage_parameter, #context);

            ::sotu::private::FactoryInstance::<#machine>::install(
                &mut #shared_storage_parameter.#field,
                #instance,
            );
        }
    }
}

/// Write `factory` so that it resolves outside the machine's impl block.
///
/// The generated call sits in an impl of a node enum, where `Self` names the
/// enum, so a leading `Self` segment is replaced by the shared storage type.
fn factory_path(shared_storage: &Type, factory: &Path) -> TokenStream {
    let mut segments = factory.segments.iter();

    match segments.next() {
        Some(first) if factory.leading_colon.is_none() && first.ident == "Self" => {
            let qualified = expression_path(shared_storage);
            let rest = segments.map(|segment| quote_spanned!(segment.span()=> ::#segment));

            quote_spanned! {first.span()=>
                #qualified #(#rest)*
            }
        }
        _ => factory.to_token_stream(),
    }
}

/// Generate the call into the child of `mount` that `action` selects, which
/// runs an entry action, an exit action or a superstate's initial effect on the
/// node bound as `state`, with the child's storage and context.
///
/// The storage is absent only when user code emptied an active instance
/// field, and the call is then skipped.
fn child_action(mount: &MountIr, action: ChildCall, mode: Mode) -> TokenStream {
    let submachine = generated_ident("submachine");
    let storage = field_call(mount, "MountField", "get_mut");
    let action = child_call(&mount.machine, mode, action);
    let awaited = awaited(mode);

    let call = child_context_call(
        mount,
        |context| quote!(#action(state, #submachine, #context)#awaited),
    );

    quote! {
        if let ::core::option::Option::Some(#submachine) = #storage {
            #call;
        }
    }
}

/// Generate the run of the machine-level initial effect of the child of
/// `mount`, with the child's storage and context.
///
/// The storage is absent only when user code emptied an active instance
/// field, and the effect is then skipped. A blocking parent evaluates the
/// effect and calls the child's effect handler itself, and an awaitable one
/// awaits `AwaitableSubmachine`, so the child can be of either mode.
fn child_machine_initial_effect(mount: &MountIr, mode: Mode) -> TokenStream {
    let submachine = generated_ident("submachine");
    let storage = field_call(mount, "MountField", "get_mut");

    let call = child_context_call(mount, |context| match mode {
        Mode::Blocking => {
            machine_initial_effect_run(&mount.machine, mode, &quote!(#submachine), context)
        }
        Mode::Awaitable => {
            let run = awaitable_call(&mount.machine, "run_initial_effect");

            quote!(#run(#submachine, #context).await)
        }
    });

    quote! {
        if let ::core::option::Option::Some(#submachine) = #storage {
            #call
        }
    }
}

/// Generate the callback into the child of `mount` that `call` builds from
/// the expression of the child's context.
///
/// Without a `context` mapping the parent's context is passed through. With
/// one, the mapping builds the child's context from the parent's for this
/// callback alone, and the child's context is dropped when the callback
/// returns, so its borrow of the parent's context ends before any parent hook
/// or later callback runs. The mapping is spanned at the value of the
/// `context` key, so a mapping of the wrong type is reported there.
fn child_context_call(
    mount: &MountIr,
    call: impl FnOnce(&TokenStream) -> TokenStream,
) -> TokenStream {
    let context = generated_ident("context");

    match &mount.context {
        Some(mapping) => {
            let child_context = generated_ident("child_context");
            let call = call(&quote!(&mut #child_context));

            quote_spanned! {mapping.span()=>
                {
                    let mut #child_context = (#mapping)(#context);

                    #call
                }
            }
        }
        None => call(&context.to_token_stream()),
    }
}

/// Generate the call of `::sotu::private::<trait_name>::<C>::<method>` on the
/// mount's field of the shared storage.
///
/// Every token of the call is spanned at the value of the `field` key, so a
/// field of the wrong type is reported there.
fn field_call(mount: &MountIr, trait_name: &str, method: &str) -> TokenStream {
    let MountIr { machine, field, .. } = mount;
    let shared_storage = generated_ident("shared_storage");
    let trait_name = Ident::new(trait_name, field.span());
    let method = Ident::new(method, field.span());

    quote_spanned! {field.span()=>
        ::sotu::private::#trait_name::<#machine>::#method(&mut #shared_storage.#field)
    }
}

// MARK: Mount Boundary

/// Generate the hidden associated functions of the shared storage that move a
/// parent event across each mount boundary, or nothing without mounts.
///
/// Each function projects the event into the child's event type, hands it to
/// `visit` and embeds the event that `visit` returns. A parent event whose
/// projection fails is returned unchanged as `Err`. Keeping every use of
/// `SubEvent` for a mount in this one body reports a child event type that the
/// parent does not list exactly once, at the value of the `machine` key.
///
/// An awaitable parent addresses its child nodes synchronously, which a
/// closure that awaits the child can not do, so it generates a second function
/// per mount whose `visit` is an async closure, for the dispatch of the child
/// node.
fn projection_impl(machine: &MachineIr, mounts: &[MountIr], mode: Mode) -> Option<TokenStream> {
    if mounts.is_empty() {
        return None;
    }

    let shared_storage = &machine.shared_storage;
    let event_type = &machine.event_type;
    let (impl_generics, _, where_clause) = machine.generics.split_for_impl();
    let event = generated_ident("event");
    let visit = generated_ident("visit");

    let functions = mounts.iter().flat_map(|mount| {
        let MountIr {
            machine: child,
            projection,
            awaited_projection,
            ..
        } = mount;

        let child_event = quote!(<#child as ::sotu::private::Submachine>::Event);

        let sub_event = quote_spanned! {child.span()=>
            <<#child as ::sotu::private::Submachine>::Event as ::sotu::event::SubEvent<#event_type>>
        };

        // A child whose event enum has no variants has an uninhabited event
        // type, so the code after the visit is unreachable.
        let function = |name: &Ident, visit_mode: Mode| {
            let awaited = awaited(visit_mode);

            let (asyncness, visit_trait) = match visit_mode {
                Mode::Blocking => (None, quote!(::core::ops::FnOnce)),
                Mode::Awaitable => (Some(quote!(async)), quote!(::core::ops::AsyncFnOnce)),
            };

            quote! {
                #[doc(hidden)]
                #[allow(unreachable_code)]
                #asyncness fn #name<Visited>(
                    #event: #event_type,
                    #visit: impl #visit_trait(#child_event) -> (Visited, #child_event),
                ) -> ::core::result::Result<(Visited, #event_type), #event_type> {
                    match #sub_event::project(#event) {
                        ::core::result::Result::Ok(child_event) => {
                            let (visited, child_event) = #visit(child_event)#awaited;

                            ::core::result::Result::Ok((visited, #sub_event::embed(child_event)))
                        }
                        ::core::result::Result::Err(#event) => ::core::result::Result::Err(#event),
                    }
                }
            }
        };

        let awaited_function =
            (mode == Mode::Awaitable).then(|| function(awaited_projection, Mode::Awaitable));

        [Some(function(projection, Mode::Blocking)), awaited_function]
    });

    let functions: Vec<TokenStream> = functions.flatten().collect();

    Some(quote! {
        impl #impl_generics #shared_storage #where_clause {
            #(#functions)*
        }
    })
}

/// Generate the expression that lifts `outcome`, a `NodeOutcome` of the child
/// of `mount`, into the parent's terms.
///
/// The leaf of a target is wrapped in the mount's state variant and a composite
/// vertex moves down by the depth of the mount. Offsets are kept, because they
/// count levels above the visited node, which is the same node in both
/// machines. An exit point of the child goes to the mount's exit point
/// handler, and without one the child is exit pointless, so its exit point type
/// is uninhabited. The terminate pseudostate passes the mount boundary without
/// calling the exit point handler, and keeps its handler offset.
///
/// The child's exit record is wrapped into the parent's, which holds no own
/// effect until an exit point handler answers with one. A non-empty entry record
/// of a child's target is wrapped into the mount's variant of the parent's,
/// which adds no entry effect of its own. An empty one leaves the parent's
/// target with an empty record.
fn lifted_outcome(
    state_name: &Ident,
    shared_storage: &Type,
    mount: &MountIr,
    outcome: &Ident,
) -> TokenStream {
    let variant = &mount.variant;
    let machine = &mount.machine;
    let mount_depth = mount.depth;
    let child_exits = generated_ident("child_exits");
    let child_entries = generated_ident("child_entries");
    let ExitRecordNames {
        exits: exits_type,
        entries: entries_type,
        ..
    } = &ExitRecordNames::of(shared_storage);
    let inner = wrapped_child_exits(shared_storage, mount, &child_exits);
    let exits = quote! {
        #exits_type {
            own: ::core::option::Option::None,
            inner: #inner,
        }
    };

    let exit_point_arm = match &mount.exit_point_handler {
        Some(exit_point_handler) => {
            let exit_point = generated_ident("exit_point");
            let answer =
                exit_point_handler_answer(shared_storage, mount, exit_point_handler, &child_exits);

            quote! {
                ::sotu::private::NodeOutcome::ExitPoint(#exit_point, #child_exits) => #answer,
            }
        }
        None => quote! {
            ::sotu::private::NodeOutcome::ExitPoint(exit_point, _) => match exit_point {},
        },
    };

    quote! {
        match #outcome {
            ::sotu::private::NodeOutcome::Handled => ::sotu::private::NodeOutcome::Handled,
            ::sotu::private::NodeOutcome::Super => ::sotu::private::NodeOutcome::Super,
            ::sotu::private::NodeOutcome::Transition {
                target,
                kind,
                handler_offset,
                exits: #child_exits,
            } => ::sotu::private::NodeOutcome::Transition {
                target: ::sotu::private::lift_target::<#machine, #shared_storage>(
                    target,
                    #state_name::#variant,
                    #mount_depth,
                    |#child_entries| #entries_type::#variant {
                        effect: ::core::option::Option::None,
                        vertex: ::core::option::Option::None,
                        inner: #child_entries,
                    },
                ),
                kind,
                handler_offset,
                exits: #exits,
            },
            #exit_point_arm
            ::sotu::private::NodeOutcome::Terminate {
                exits: #child_exits,
                handler_offset,
            } => ::sotu::private::NodeOutcome::Terminate {
                exits: #exits,
                handler_offset,
            },
            ::sotu::private::NodeOutcome::DeferToMount { mount_offset } => {
                ::sotu::private::NodeOutcome::DeferToMount { mount_offset }
            }
        }
    }
}

/// Generate the value of the inner part of a parent record that holds the
/// record `child_exits` of the machine mounted by `mount`.
fn wrapped_child_exits(shared_storage: &Type, mount: &MountIr, child_exits: &Ident) -> TokenStream {
    let ExitRecordNames {
        inner_exits: inner_type,
        ..
    } = &ExitRecordNames::of(shared_storage);
    let variant = &mount.variant;

    quote!(::core::option::Option::Some(#inner_type::#variant(#child_exits)))
}

/// Generate the call of `mount`'s exit point handler with the child's exit value
/// and the expression that turns its answer into the parent's `NodeOutcome`.
///
/// The visited child node lies `mount_offset` levels below the mount node, so
/// a transition is handled by the mount node, a termination exits the levels
/// below the mount node first, and `Super` continues at the mount node,
/// skipping the child nodes above the visited one. An exit of the parent stays
/// an exit and leaves through the next mount boundary or terminates the root.
/// The `submachine` input borrows the instance again after the child's dispatch
/// returned, and without the instance, which only user code can empty, the exit
/// point handler is skipped as if it returned `Super`.
///
/// The record `child_exits` of the child waits for the answer. An answer with a
/// target holds it next to its own effect, while `Handled` and `Super` decline
/// the crossing and drop it without running its effects.
fn exit_point_handler_answer(
    shared_storage: &Type,
    mount: &MountIr,
    exit_point_handler: &MountActionIr,
    child_exits: &Ident,
) -> TokenStream {
    let handler = call(shared_storage, &exit_point_handler.call);
    let deferred = quote!(::sotu::private::NodeOutcome::DeferToMount { mount_offset });
    let catch_all = generated_ident("answer");
    let outcome = generated_ident("answered");
    let answered_exits = generated_ident("answered_exits");
    let inner = wrapped_child_exits(shared_storage, mount, child_exits);

    let answer = quote! {
        match #handler {
            ::sotu::Outcome::Super => #deferred,
            #catch_all => {
                let mut #outcome = ::sotu::private::NodeOutcome::from(#catch_all)
                    .with_handler_offset(mount_offset);

                if let ::sotu::private::NodeOutcome::Transition { exits: #answered_exits, .. }
                | ::sotu::private::NodeOutcome::ExitPoint(_, #answered_exits)
                | ::sotu::private::NodeOutcome::Terminate { exits: #answered_exits, .. } = &mut #outcome
                {
                    #answered_exits.inner = #inner;
                }

                #outcome
            }
        }
    };

    if exit_point_handler.takes_submachine {
        instance_call(
            mount,
            &generated_ident("shared_storage"),
            &answer,
            &deferred,
        )
    } else {
        answer
    }
}

/// The parts of a node enum's trait impl that the boundary methods read.
struct BoundaryContext<'ir> {
    /// The name of the node enum whose impl receives the methods.
    enum_name: &'ir Ident,
    /// The name of the state enum, whose mount variants wrap lifted targets.
    state_name: &'ir Ident,
    shared_storage: &'ir Type,
    event_type: &'ir Type,
    context_type: &'ir Type,
    /// The trait whose `call_handler` handles the variants without a child.
    node_trait: TokenStream,
    /// The mode of the parent, which decides how it calls its children.
    mode: Mode,
    /// The calls into a child that report whether it is addressed, dispatch
    /// to it and measure its depth, for the kind of node that the methods
    /// visit.
    node_calls: NodeCalls,
}

/// The calls into a child with which a parent visits one kind of its nodes.
#[derive(Clone, Copy)]
struct NodeCalls {
    is_addressed: ChildCall,
    dispatch: ChildCall,
    depth: ChildCall,
}

/// Generate the arm of `__is_addressed` for a child node bound as `node`.
///
/// The child node is addressed exactly when the child accepts the event and
/// the child node itself reports it as addressed.
fn addressed_arm(
    context: &BoundaryContext<'_>,
    mount: &MountIr,
    pattern: &TokenStream,
) -> TokenStream {
    let storage = expression_path(context.shared_storage);
    let projection = &mount.projection;
    let event = generated_ident("event");

    let child_addressed = child_call(
        &mount.machine,
        context.mode,
        context.node_calls.is_addressed,
    );

    quote! {
        #pattern => match #storage::#projection(#event, |#event| {
            #child_addressed(node, #event)
        }) {
            ::core::result::Result::Ok(addressed) => addressed,
            ::core::result::Result::Err(#event) => (false, #event),
        },
    }
}

/// Generate the arm of `__dispatch` for a child node bound as `node`.
///
/// The child node is dispatched on the child's storage with the projected
/// event, and its outcome is lifted. The child's own dispatch hooks surround
/// the child node, seeing it as `child_node` and the event in the child's
/// types, so they nest inside the hooks of every enclosing machine. Without an
/// instance, or when the projection fails, the remaining child nodes are
/// skipped by deferring to the mount node, which sits as many levels above
/// `node` as `node` is deep inside the child.
fn dispatch_arm_into_child(
    context: &BoundaryContext<'_>,
    mount: &MountIr,
    pattern: &TokenStream,
    child_node: &TokenStream,
) -> TokenStream {
    let storage = expression_path(context.shared_storage);
    let machine = &mount.machine;
    let field = &mount.field;
    let mode = context.mode;
    let awaited = awaited(mode);
    let shared_storage = generated_ident("shared_storage");
    let event = generated_ident("event");
    let submachine = generated_ident("submachine");
    let outcome = generated_ident("outcome");
    let lifted = lifted_outcome(context.state_name, context.shared_storage, mount, &outcome);

    // An awaitable parent visits through an async closure, so that the visit
    // can await the child.
    let (projection, closure) = match mode {
        Mode::Blocking => (&mount.projection, quote!(|#event|)),
        Mode::Awaitable => (&mount.awaited_projection, quote!(async |#event|)),
    };

    let before_dispatch = child_call(machine, mode, ChildCall::BeforeDispatch);
    let after_dispatch = child_call(machine, mode, ChildCall::AfterDispatch);
    let child_dispatch = child_call(machine, mode, context.node_calls.dispatch);
    let child_depth = child_call(machine, mode, context.node_calls.depth);

    let before_dispatch = child_context_call(mount, |context| {
        quote! {
            #before_dispatch(
                #submachine,
                #child_node,
                &#event,
                #context,
            )#awaited
        }
    });

    let dispatch = child_context_call(
        mount,
        |context| quote!(#child_dispatch(node, #submachine, #event, #context)#awaited),
    );

    let after_dispatch = child_context_call(mount, |context| {
        quote! {
            #after_dispatch(
                #submachine,
                #child_node,
                &event,
                #context,
            )#awaited
        }
    });

    let storage_access = quote_spanned! {field.span()=>
        ::sotu::private::MountField::<#machine>::get_mut(&mut #shared_storage.#field)
    };

    quote! {
        #pattern => {
            let mount_offset = #child_depth(node);

            let ::core::option::Option::Some(#submachine) = #storage_access else {
                return ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::DeferToMount { mount_offset },
                    event: #event,
                };
            };

            let visited = #storage::#projection(#event, #closure {
                #before_dispatch;

                let ::sotu::private::Dispatched { outcome, event } = #dispatch;

                #after_dispatch;

                (outcome, event)
            })#awaited;

            match visited {
                ::core::result::Result::Ok((#outcome, #event)) => ::sotu::private::Dispatched {
                    outcome: #lifted,
                    event: #event,
                },
                ::core::result::Result::Err(#event) => ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::DeferToMount { mount_offset },
                    event: #event,
                },
            }
        }
    }
}

/// Generate `__is_addressed` and `__dispatch` of a node enum whose child
/// nodes are matched by `child_arms`, pairs of an `__is_addressed` arm and a
/// `__dispatch` arm.
///
/// Every other variant is addressed and dispatched as the trait's defaults
/// do. `has_other_variants` tells whether such a variant exists, since a
/// wildcard arm without one would be reported as unreachable in the user's
/// crate.
fn boundary_methods(
    context: &BoundaryContext<'_>,
    child_arms: Vec<(TokenStream, TokenStream)>,
    has_other_variants: bool,
) -> TokenStream {
    let BoundaryContext {
        shared_storage,
        event_type,
        context_type,
        node_trait,
        mode,
        ..
    } = context;

    let shared_storage_parameter = generated_ident("shared_storage");
    let event = generated_ident("event");
    let ctx = generated_ident("context");
    let (addressed_arms, dispatch_arms): (Vec<_>, Vec<_>) = child_arms.into_iter().unzip();
    let awaited = awaited(*mode);

    let other_addressed = has_other_variants.then(|| quote!(_ => (true, #event),));

    let other_dispatched = has_other_variants.then(|| {
        quote! {
            _ => {
                let outcome = #node_trait::call_handler(
                    self,
                    #shared_storage_parameter,
                    &#event,
                    #ctx,
                )#awaited;

                ::sotu::private::Dispatched {
                    outcome: ::sotu::private::NodeOutcome::from(outcome),
                    event: #event,
                }
            }
        }
    });

    let dispatched = quote!(::sotu::private::Dispatched<#shared_storage, #event_type>);
    let output = method_output(*mode, Some(&dispatched));

    let body = method_body(
        *mode,
        quote! {
            match self {
                #(#dispatch_arms)*
                #other_dispatched
            }
        },
    );

    // A child whose event enum has no variants has an uninhabited event type,
    // so the code after its dispatch is unreachable.
    quote! {
        fn __is_addressed(&self, #event: #event_type) -> (bool, #event_type) {
            match self {
                #(#addressed_arms)*
                #other_addressed
            }
        }

        #[allow(unreachable_code)]
        fn __dispatch<'ctx, 'data: 'ctx>(
            &mut self,
            #shared_storage_parameter: &mut #shared_storage,
            #event: #event_type,
            #ctx: &mut #context_type,
        ) #output {
            #body
        }
    }
}

/// Generate `__is_addressed` and `__dispatch` of the state enum, which visit
/// the child's leaf state inside each mount variant.
fn state_boundary_methods(dispatch: &DispatchIr, mounts: &[MountIr], mode: Mode) -> TokenStream {
    let name = &dispatch.state.name;
    let shared_storage = &dispatch.shared_storage;
    let module = mode_module(mode);

    let context = BoundaryContext {
        enum_name: name,
        state_name: name,
        shared_storage,
        event_type: &dispatch.event_type,
        context_type: &dispatch.context_type,
        node_trait: quote!(#module::State::<#shared_storage>),
        mode,
        node_calls: NodeCalls {
            is_addressed: ChildCall::StateIsAddressed,
            dispatch: ChildCall::StateDispatch,
            depth: ChildCall::StateDepth,
        },
    };

    let child_arms = mounts
        .iter()
        .map(|mount| {
            let enum_name = context.enum_name;
            let variant = &mount.variant;
            let pattern = quote!(#enum_name::#variant(node));

            (
                addressed_arm(&context, mount, &pattern),
                dispatch_arm_into_child(
                    &context,
                    mount,
                    &pattern,
                    &quote!(::sotu::StateOrSuperstate::State(&*node)),
                ),
            )
        })
        .collect();

    boundary_methods(&context, child_arms, !leaf_variants(dispatch).is_empty())
}

/// Generate `__is_addressed` and `__dispatch` of the superstate enum, which
/// visit the child's superstate inside each mount variant. The mount node
/// itself is handled by the mount handler like any other superstate.
fn superstate_boundary_methods(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let shared_storage = &superstate.shared_storage;
    let module = mode_module(mode);

    let context = BoundaryContext {
        enum_name: &superstate.ty.name,
        state_name: &superstate.state.name,
        shared_storage,
        event_type: &superstate.event_type,
        context_type: &superstate.context_type,
        node_trait: quote!(#module::Superstate::<#shared_storage>),
        mode,
        node_calls: NodeCalls {
            is_addressed: ChildCall::SuperstateIsAddressed,
            dispatch: ChildCall::SuperstateDispatch,
            depth: ChildCall::SuperstateDepth,
        },
    };

    let child_arms = mounts
        .iter()
        .map(|mount| {
            let enum_name = context.enum_name;
            let variant = &mount.variant;
            let pattern = quote!(#enum_name::#variant(::sotu::SubmachineNode::Inner(node)));

            (
                addressed_arm(&context, mount, &pattern),
                dispatch_arm_into_child(
                    &context,
                    mount,
                    &pattern,
                    &quote!(::sotu::StateOrSuperstate::Superstate(&*node)),
                ),
            )
        })
        .collect();

    // The mount node of every mount is a variant without a child node.
    boundary_methods(&context, child_arms, true)
}

/// Generate `__internal_transition_nesting` and `__internal_transition_hook`
/// of the state enum, which run the transition hooks of every child instance
/// that a transition stays inside.
///
/// A transition from `Variant(source)` retains the mount node of `Variant`
/// exactly when it exits no more levels than `source` lies deep inside the
/// child, so the mount node is a common ancestor of source and target that is
/// neither exited nor entered, and both states belong to the same child
/// instance. Since every machine counts the exited levels from the same active
/// leaf, the same `exit_levels` decides retention inside the child as well.
///
/// The nesting of a transition is the number of nested instances it stays
/// inside. Level `1` runs the hooks of this machine's own child, and each
/// deeper level is handed to the child with one level less. Without the
/// child's storage, which only user code can empty, the hooks are skipped.
fn internal_transition_methods(
    dispatch: &DispatchIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let name = &dispatch.state.name;
    let shared_storage_type = &dispatch.shared_storage;
    let context_type = &dispatch.context_type;
    let target = generated_ident("target");
    let exit_levels = generated_ident("exit_levels");
    let nesting = generated_ident("nesting");
    let shared_storage = generated_ident("shared_storage");
    let context = generated_ident("context");
    let submachine = generated_ident("submachine");
    let awaited = awaited(mode);

    // With a single variant the pairs of equal variants are exhaustive, and a
    // wildcard arm would be reported as unreachable in the user's crate.
    let has_other_pairs = leaf_variants(dispatch).len() + mounts.len() > 1;

    let nesting_arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let child_depth = child_call(&mount.machine, mode, ChildCall::StateDepth);

        let child_nesting = child_call(&mount.machine, mode, ChildCall::InternalTransitionNesting);

        quote! {
            (#name::#variant(source), #name::#variant(#target)) => {
                if #exit_levels <= #child_depth(source) {
                    1 + #child_nesting(source, #target, #exit_levels)
                } else {
                    0
                }
            }
        }
    });

    let other_nesting = has_other_pairs.then(|| quote!(_ => 0,));

    let phase = generated_ident("phase");

    let arms = mounts.iter().map(|mount| {
        let variant = &mount.variant;
        let machine = &mount.machine;
        let child_depth = child_call(machine, mode, ChildCall::StateDepth);
        let child_before = child_call(machine, mode, ChildCall::BeforeTransition);
        let child_after = child_call(machine, mode, ChildCall::AfterTransition);
        let storage = field_call(mount, "MountField", "get_mut");

        let hook_call = child_context_call(mount, |context| {
            quote! {
                match #phase {
                    ::sotu::private::TransitionPhase::Before => {
                        #child_before(#submachine, source, #target, #context)#awaited
                    }
                    ::sotu::private::TransitionPhase::After => {
                        #child_after(#submachine, source, #target, #context)#awaited
                    }
                }
            }
        });

        let deeper_call = child_context_call(mount, |context| match mode {
            Mode::Blocking => {
                let child_deeper = child_call(machine, mode, ChildCall::InternalTransitionHook);

                quote! {
                    #child_deeper(
                        source,
                        #target,
                        #exit_levels,
                        deeper,
                        #phase,
                        #submachine,
                        #context,
                    )
                }
            }
            Mode::Awaitable => {
                let child_before = awaitable_call(machine, "before_internal_transition");
                let child_after = awaitable_call(machine, "after_internal_transition");

                quote! {
                    match #phase {
                        ::sotu::private::TransitionPhase::Before => {
                            #child_before(
                                source,
                                #target,
                                #exit_levels,
                                deeper,
                                #submachine,
                                #context,
                            )#awaited
                        }
                        ::sotu::private::TransitionPhase::After => {
                            #child_after(
                                source,
                                #target,
                                #exit_levels,
                                deeper,
                                #submachine,
                                #context,
                            )#awaited
                        }
                    }
                }
            }
        });

        quote! {
            (#name::#variant(source), #name::#variant(#target)) => {
                if #exit_levels > #child_depth(source) {
                    return;
                }

                let ::core::option::Option::Some(#submachine) = #storage else {
                    return;
                };

                match #nesting.checked_sub(1) {
                    ::core::option::Option::Some(0) => {
                        #hook_call;
                    }
                    ::core::option::Option::Some(deeper) => {
                        #deeper_call;
                    }
                    ::core::option::Option::None => {}
                }
            }
        }
    });

    let other = has_other_pairs.then(|| quote!(_ => {}));
    let output = method_output(mode, None);

    let body = method_body(
        mode,
        quote! {
            match (self, #target) {
                #(#arms)*
                #other
            }
        },
    );

    quote! {
        fn __internal_transition_nesting(&mut self, #target: &mut Self, #exit_levels: usize) -> usize {
            match (self, #target) {
                #(#nesting_arms)*
                #other_nesting
            }
        }

        fn __internal_transition_hook<'ctx, 'data: 'ctx>(
            &mut self,
            #target: &mut Self,
            #exit_levels: usize,
            #nesting: usize,
            #phase: ::sotu::private::TransitionPhase,
            #shared_storage: &mut #shared_storage_type,
            #context: &mut #context_type,
        ) #output {
            #body
        }
    }
}
