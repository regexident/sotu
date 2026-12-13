//! Turn the lowered machine into tokens.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{
    Attribute, Expr, GenericParam, Generics, Path, PathArguments, Token, Type, parse_quote,
    parse_quote_spanned,
};

use crate::analyze::{HooksModel, InitialSource, Mode};
use crate::lower::{
    ActionArmIr, ActionDispatchIr, ArmIr, CallIr, DispatchIr, FieldIr, Ir, MachineIr,
    MountActionIr, MountIr, NodeTypeIr, ParentArmIr, ParentDispatchIr, ParentFieldIr, ParentIr,
    PatternIr, StateEnumIr, SuperstateIr, SuperstateVariantIr, generated_ident,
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

    let machine = machine_impl(&ir.machine, mounts);
    let into_state_machine = into_state_machine_impl(ir);
    let dispatch = dispatch_impl(&ir.dispatch, mounts, mode);

    let superstate_dispatch = ir
        .superstate
        .as_ref()
        .map(|superstate| superstate_dispatch_impl(superstate, mounts, mode));

    let submachine = submachine_impls(&ir.machine, mode);

    let boundaries = mounts.iter().map(|mount| mount_boundary_items(ir, mount));

    quote! {
        #item

        #state_enum

        #superstate_enum

        #machine

        #into_state_machine

        #dispatch

        #superstate_dispatch

        #submachine

        #(#boundaries)*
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

        let separator = (!docs.is_empty()).then(|| quote!(#[doc = ""]));

        quote! {
            #(#docs)*
            #separator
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

    // A mount names itself and enters the initial state of the child.
    let mount_states = mounts.iter().map(|mount| {
        let MountIr {
            constructor,
            boundary,
            ..
        } = mount;

        let body = quote! {
            use ::sotu::private::mount::MountOps as _;

            #boundary::initial_target()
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
/// mounted machine, which is the mount node. The boundary type of the mount
/// builds the target.
fn entry_point_constructor(superstate: &SuperstateIr, mount: &MountIr) -> TokenStream {
    let MountIr {
        constructor,
        machine,
        boundary,
        ..
    } = mount;

    let shared_storage = &superstate.shared_storage;
    let constructor_generics = &superstate.constructor_generics;
    let constructor_where_clause = &constructor_generics.where_clause;
    let visibility = &superstate.visibility;
    let name = format_ident!("{}_via", constructor);
    let entry_point = generated_ident("entry_point");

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
            use ::sotu::private::mount::MountOps as _;

            #boundary::entry_point_target(#entry_point)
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
fn machine_impl(machine: &MachineIr, mounts: &[MountIr]) -> TokenStream {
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

    // The mount list nests to the right, so each boundary type sits at the
    // position of its mount in declaration order.
    let mounts = mounts.iter().rev().fold(quote!(()), |tail, mount| {
        let boundary = &mount.boundary;

        quote!((#boundary, #tail))
    });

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

    let has_mounts = !ir.mounts.is_empty();
    let exit_runner = has_mounts.then(|| exit_runner_method(machine, mode));
    let entry_runner = has_mounts.then(|| entry_runner_method(machine, mode));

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

// MARK: Effect Runners

/// Generate the `__run_entry_effect` override of a machine with mounts, which
/// runs the entry effect that the record carries for a mount node, or hands a
/// level inside a mounted machine to that machine.
///
/// The library function walks the mount list, so the method names no mount.
fn entry_runner_method(machine: &MachineIr, mode: Mode) -> TokenStream {
    let context_type = &machine.context_type;
    let entries = generated_ident("entries");
    let depth = generated_ident("depth");
    let context = generated_ident("context");
    let output = method_output(mode, None);

    let body = match mode {
        Mode::Blocking => quote! {
            ::sotu::private::run_entry_effect::<Self>(self, #entries, #depth, #context)
        },
        Mode::Awaitable => quote! {
            ::sotu::private::await_entry_effect::<Self>(self, #entries, #depth, #context)
        },
    };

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
/// while that holds terminates. The library function walks the mount list, so
/// the method names no mount.
fn exit_runner_method(machine: &MachineIr, mode: Mode) -> TokenStream {
    let context_type = &machine.context_type;
    let exits = generated_ident("exits");
    let progress = generated_ident("progress");
    let context = generated_ident("context");
    let output = method_output(mode, None);

    let body = match mode {
        Mode::Blocking => quote! {
            ::sotu::private::run_next_due_exit::<Self>(self, #exits, #progress, #context)
        },
        Mode::Awaitable => quote! {
            ::sotu::private::await_next_due_exit::<Self>(self, #exits, #progress, #context)
        },
    };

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
            .map(|mount| lifted_state_parent_arm(name, mount));

        parent_method(name, parents, lifted.collect(), mode)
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

/// Generate the arm of `State::superstate` for `mount`, which asks the
/// boundary for the superstate that encloses the child's state.
fn lifted_state_parent_arm(enum_name: &Ident, mount: &MountIr) -> TokenStream {
    let MountIr {
        variant, boundary, ..
    } = mount;

    quote! {
        #enum_name::#variant(state) => #boundary::state_superstate(state),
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
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            (#enum_name::#variant(first), #enum_name::#variant(second)) => {
                #boundary::same_state(first, second)
            }
        }
    });

    // With a single variant the pairs above are exhaustive, and a wildcard arm
    // would be reported as unreachable in the user's crate.
    let different_variants = (leaves.len() + mounts.len() > 1).then(|| quote!(_ => false,));
    let operations = mount_operations_import(mode);

    quote! {
        fn same_state(&self, other: &Self) -> bool {
            #operations

            match (self, other) {
                #(#leaf_arms)*
                #(#mount_arms)*
                #different_variants
            }
        }
    }
}

// MARK: Mount Operations

/// Return the `.await` that follows a call into a child in an awaitable
/// parent, or nothing in a blocking one.
fn awaited(mode: Mode) -> Option<TokenStream> {
    (mode == Mode::Awaitable).then(|| quote!(.await))
}

/// Generate the `use` that brings the operations across a mount boundary of
/// `mode` into scope for the arms of a generated method.
///
/// The trait is anonymous, so the method body can call its functions on the
/// boundary types without a name that could clash with the user's.
fn mount_operations_import(mode: Mode) -> TokenStream {
    match mode {
        Mode::Blocking => quote!(
            use ::sotu::private::mount::BlockingMountOps as _;
        ),
        Mode::Awaitable => quote!(
            use ::sotu::private::mount::AwaitableMountOps as _;
        ),
    }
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
        consuming_parents,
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
            let lifted = mounts
                .iter()
                .map(|mount| lifted_superstate_parent_arms(name, mount, "superstate_parent"));

            parent_method(name, parents, lifted.collect(), mode)
        }
        Mode::Awaitable => consuming_parent_method(name, parents, mounts),
    };

    let provides_boundary = mode == Mode::Awaitable || cfg!(feature = "async");

    let depth = provides_boundary.then(|| superstate_depth_method(name, variants, mounts, mode));

    let into_parent = (mode == Mode::Blocking && cfg!(feature = "async"))
        .then(|| superstate_into_parent_method(name, consuming_parents, mounts));

    let same_variant_arms = variants.iter().map(|variant| {
        let variant_name = &variant.name;

        quote! {
            (#name::#variant_name { .. }, #name::#variant_name { .. }) => true,
        }
    });

    let same_mount_arms = mounts
        .iter()
        .map(|mount| superstate_same_mount_arms(name, mount));

    // With a single variant the pairs above are exhaustive, and a wildcard arm
    // would be reported as unreachable in the user's crate.
    let different_variants = (variants.len() + mounts.len() > 1).then(|| quote!(_ => false,));
    let same_state_operations = (!mounts.is_empty()).then(|| mount_operations_import(mode));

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

            #depth

            #into_parent

            fn same_state(&self, other: &#elided) -> bool {
                #same_state_operations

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

/// Generate `Superstate::__depth` of the superstate enum, which returns the
/// depth of a variant without walking the chain above it.
///
/// A borrowed superstate can not be walked in awaitable mode, so the depth is
/// a property of the variant: the length of its declared chain of enclosing
/// nodes. A superstate of a mounted child is as deep as the mount node plus
/// the child's own depth of it.
fn superstate_depth_method(
    name: &Ident,
    variants: &[SuperstateVariantIr],
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let variant_arms = variants.iter().map(|variant| {
        let variant_name = &variant.name;
        let depth = variant.depth;

        quote! {
            #name::#variant_name { .. } => #depth,
        }
    });

    let mount_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            #name::#variant(node) => #boundary::superstate_depth(node),
        }
    });

    let operations = (!mounts.is_empty()).then(|| mount_operations_import(mode));

    quote! {
        fn __depth(&self) -> usize {
            #operations

            match self {
                #(#variant_arms)*
                #(#mount_arms)*
            }
        }
    }
}

/// Generate `Superstate::__into_parent` of a blocking superstate enum, which
/// moves the fields that the parent borrows from `self` into the parent.
///
/// A mount variant asks the child for the parent of the child's superstate, so
/// that the borrows of the child's superstate move into the lifted parent too.
fn superstate_into_parent_method(
    name: &Ident,
    parents: &ParentDispatchIr,
    mounts: &[MountIr],
) -> TokenStream {
    let arms = parents
        .arms
        .iter()
        .map(|arm| parent_arm(name, &parents.superstate.name, arm));

    let lifted = mounts
        .iter()
        .map(|mount| lifted_superstate_parent_arms(name, mount, "superstate_into_parent"));

    let operations = (!mounts.is_empty()).then(|| mount_operations_import(Mode::Blocking));

    quote! {
        fn __into_parent(self) -> ::core::option::Option<Self> {
            #operations

            match self {
                #(#arms)*
                #(#lifted)*
            }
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
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            #name::#variant(node) => #boundary::run_initial_effect(
                node,
                #shared_storage_parameter,
                #context_parameter,
            )#awaited,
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
    let operations = mount_operations_import(mode);

    let body = method_body(
        mode,
        quote! {
            #operations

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
    let target = generated_ident("target");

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
            variant, boundary, ..
        } = mount;

        quote! {
            #name::#variant(node) => #boundary::initial_entries(node),
        }
    });

    quote! {
        fn __initial_entries(
            &self,
        ) -> <<#shared_storage as ::sotu::Machine>::Mounts
            as ::sotu::private::Mounts<#shared_storage>>::Entries
        {
            use ::sotu::private::mount::MountOps as _;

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

    let arms = mounts.iter().map(|mount| {
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            #name::#variant(node) => #boundary::leave_silently(node, #shared_storage_parameter),
        }
    });

    let other_variants = (!superstate.variants.is_empty()).then(|| quote!(_ => {}));
    let operations = mount_operations_import(mode);

    quote! {
        fn __leave_silently(&mut self, #shared_storage_parameter: &mut #shared_storage) {
            #operations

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
/// the superstate that the boundary `operation` computes from it.
fn lifted_superstate_parent_arms(
    enum_name: &Ident,
    mount: &MountIr,
    operation: &str,
) -> TokenStream {
    let MountIr {
        variant, boundary, ..
    } = mount;

    let operation = format_ident!("{operation}");
    let parent = parent_value(enum_name, mount.parent.as_ref());

    quote! {
        #enum_name::#variant(::sotu::SubmachineNode::Mount) => #parent,
        #enum_name::#variant(::sotu::SubmachineNode::Inner(superstate)) => {
            #boundary::#operation(superstate)
        }
    }
}

/// Generate the arm of `Superstate::same_state` for `mount`, which asks the
/// boundary whether two nodes of the mount are the same node.
fn superstate_same_mount_arms(enum_name: &Ident, mount: &MountIr) -> TokenStream {
    let MountIr {
        variant, boundary, ..
    } = mount;

    quote! {
        (#enum_name::#variant(first), #enum_name::#variant(second)) => {
            #boundary::same_superstate(first, second)
        }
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
    mode: Mode,
) -> TokenStream {
    let elided = superstate_type(&parents.superstate, &quote!('_));
    let operations = (!mount_arms.is_empty()).then(|| mount_operations_import(mode));

    let arms = parents
        .arms
        .iter()
        .map(|arm| parent_arm(enum_name, &parents.superstate.name, arm))
        .chain(mount_arms);

    quote! {
        fn superstate(&mut self) -> ::core::option::Option<#elided> {
            #operations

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

    let lifted = mounts
        .iter()
        .map(|mount| lifted_superstate_parent_arms(enum_name, mount, "superstate_parent"));

    let operations = (!mounts.is_empty()).then(|| mount_operations_import(Mode::Awaitable));

    quote! {
        fn superstate(self) -> ::core::option::Option<Self> {
            #operations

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
    let operations = mount_operations_import(mode);

    let body = method_body(
        mode,
        quote! {
            #operations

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
    let MountIr {
        variant, boundary, ..
    } = mount;

    let operation = if method == "call_entry_action" {
        format_ident!("enter_state")
    } else {
        format_ident!("exit_state")
    };

    let shared_storage = generated_ident("shared_storage");
    let context = generated_ident("context");
    let awaited = awaited(mode);

    quote! {
        #enum_name::#variant(state) => #boundary::#operation(state, #shared_storage, #context)#awaited,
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
    let MountIr {
        variant, boundary, ..
    } = mount;

    let is_entry = method == "call_entry_action";
    let shared_storage_parameter = generated_ident("shared_storage");
    let context = generated_ident("context");
    let awaited = awaited(mode);

    let (operation, action) = if is_entry {
        (format_ident!("enter_superstate"), &mount.entry_action)
    } else {
        (format_ident!("exit_superstate"), &mount.exit_action)
    };

    // Without an action the mount node falls through to the operation, which
    // installs or releases the instance itself. The two calls around an action
    // are qualified, since their traits are not those of the operations.
    let mount_node = action.as_ref().map(|action| {
        let action = mount_action(shared_storage, mount, action);

        if is_entry {
            let mount_trait = match mode {
                Mode::Blocking => quote!(::sotu::private::BlockingMount),
                Mode::Awaitable => quote!(::sotu::private::AwaitableMount),
            };

            quote! {
                #enum_name::#variant(::sotu::SubmachineNode::Mount) => {
                    <#boundary as #mount_trait<#shared_storage>>::install(
                        #shared_storage_parameter,
                        #context,
                    )#awaited;
                    #action;
                }
            }
        } else {
            quote! {
                #enum_name::#variant(::sotu::SubmachineNode::Mount) => {
                    #action;
                    <#boundary as ::sotu::private::Mount<#shared_storage>>::release(
                        #shared_storage_parameter,
                    );
                }
            }
        }
    });

    quote! {
        #mount_node
        #enum_name::#variant(node) => #boundary::#operation(node, #shared_storage_parameter, #context)#awaited,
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

// MARK: Mount Boundary Types

/// Generate the hidden type of `mount` and its impls of the mount traits of the
/// parent's mode.
///
/// The type is a marker that carries no data. Its `Mount` impl names the child,
/// the position in the mount list and the accessors of the instance field.
/// The impl of `BlockingMount` or `AwaitableMount` follows the parent's mode, so
/// a parent never implements the traits of the other mode. A mount with an exit
/// point handler also gets the impl that calls the handler.
///
/// Every impl takes the parent's generics and the bounds that only this mount
/// needs. Each obligation that a user's type can fail is spanned at the same
/// key value as in the arms that call the child: the child's event type, mode
/// and exit points at `machine`, the field at `field` and the factory at
/// `factory`.
fn mount_boundary_items(ir: &Ir, mount: &MountIr) -> TokenStream {
    let mode = ir.mode;
    let shared_storage = &ir.machine.shared_storage;
    let state_name = &ir.machine.state.name;

    let Some(superstate) = &ir.machine.superstate else {
        return TokenStream::new();
    };

    let superstate_name = &superstate.name;

    let MountIr {
        variant,
        machine,
        boundary,
        position,
        visibility,
        depth,
        state_type,
        superstate_type,
        ..
    } = mount;

    let generics = with_mount_bounds(&ir.machine.generics, std::slice::from_ref(mount), mode);
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let storage = generated_ident("shared_storage");

    let list_position = (0..*position).fold(
        quote!(::sotu::private::First),
        |inner, _| quote!(::sotu::private::Next<#inner>),
    );

    let child_type = quote_spanned!(machine.span()=> type Child = #machine;);
    let instance = field_call(mount, "MountField", "get_mut");
    let release = field_call(mount, "MountField", "release");

    let mount_impl = quote! {
        impl #impl_generics ::sotu::private::Mount<#shared_storage> for #boundary #where_clause {
            #child_type

            const DEPTH: usize = #depth;

            type Position = #list_position;

            fn instance(#storage: &mut #shared_storage) -> ::core::option::Option<&mut #machine> {
                #instance
            }

            fn release(#storage: &mut #shared_storage) {
                #release;
            }

            fn wrap_state(state: #state_type) -> <#shared_storage as ::sotu::Machine>::State {
                #state_name::#variant(state)
            }

            fn wrap_superstate<'sub>(
                node: #superstate_type,
            ) -> ::sotu::private::SubmachineSuperstate<'sub, #shared_storage>
            where
                #shared_storage: 'sub,
                #machine: 'sub,
            {
                #superstate_name::#variant(node)
            }
        }
    };

    let exit_points = if mount.exit_point_handler.is_some() {
        quote_spanned!(machine.span()=> type ExitPoints = ::sotu::private::ExitPointHandled;)
    } else {
        quote_spanned!(machine.span()=> type ExitPoints = ::sotu::private::ExitPointless;)
    };

    let context = generated_ident("context");
    let operation = generated_ident("operation");

    // The parameter is underscored when no factory reads the context.
    let (install_context, install_body) = match &mount.factory {
        Some(factory) => (
            context.clone(),
            factory_call(shared_storage, mount, factory),
        ),
        None => {
            let fill = field_call(mount, "DefaultInstance", "fill_default");

            (generated_ident("_context"), quote!(#fill;))
        }
    };

    let mode_impl = match mode {
        Mode::Blocking => {
            let run = child_context_call(
                mount,
                |child_context| quote!(#operation.run(#child_context)),
            );

            quote! {
                impl #impl_generics ::sotu::private::BlockingMount<#shared_storage> for #boundary
                #where_clause
                {
                    #exit_points

                    fn install<'ctx, 'data: 'ctx>(
                        #storage: &mut #shared_storage,
                        #install_context: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                    ) {
                        #install_body
                    }

                    fn with_context<'ctx, 'data: 'ctx, O: ::sotu::private::ContextOperation<Self::Child>>(
                        #context: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                        #operation: O,
                    ) -> O::Output {
                        #run
                    }
                }
            }
        }
        Mode::Awaitable => {
            let run = child_context_call(
                mount,
                |child_context| quote!(#operation.run(#child_context).await),
            );

            quote! {
                impl #impl_generics ::sotu::private::AwaitableMount<#shared_storage> for #boundary
                #where_clause
                {
                    #exit_points

                    async fn install<'ctx, 'data: 'ctx>(
                        #storage: &mut #shared_storage,
                        #install_context: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                    ) {
                        #install_body
                    }

                    fn with_context<
                        'ctx,
                        'data: 'ctx,
                        O: ::sotu::private::AsyncContextOperation<Self::Child>,
                    >(
                        #context: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                        #operation: O,
                    ) -> impl ::core::future::Future<Output = O::Output> {
                        async move { #run }
                    }
                }
            }
        }
    };

    let handler_impl = mount.exit_point_handler.as_ref().map(|handler| {
        let reads = |name: &str| {
            handler
                .call
                .arguments
                .iter()
                .any(|argument| argument == name)
        };

        // A parameter that the handler does not take is underscored, so it is
        // not reported as unused in the user's crate. The `submachine` input
        // borrows the instance out of the shared storage.
        let storage_parameter = if reads("shared_storage") || handler.takes_submachine {
            storage.clone()
        } else {
            generated_ident("_shared_storage")
        };

        let exit_point_parameter = if reads("exit_point") {
            generated_ident("exit_point")
        } else {
            generated_ident("_exit_point")
        };

        let context_parameter = if reads("context") {
            context.clone()
        } else {
            generated_ident("_context")
        };

        let handler_call = call(shared_storage, &handler.call);

        let body = if handler.takes_submachine {
            instance_call(
                mount,
                &storage,
                &handler_call,
                &quote!(::sotu::Outcome::Super),
            )
        } else {
            handler_call
        };

        let exit_point_type = quote!(<Self::Child as ::sotu::Machine>::ExitPoint);

        match mode {
            Mode::Blocking => quote! {
                impl #impl_generics ::sotu::private::ExitPointHandler<#shared_storage> for #boundary
                #where_clause
                {
                    fn call_exit_point_handler<'ctx, 'data: 'ctx>(
                        #storage_parameter: &mut #shared_storage,
                        #exit_point_parameter: #exit_point_type,
                        #context_parameter: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                    ) -> ::sotu::Outcome<#shared_storage> {
                        #body
                    }
                }
            },
            Mode::Awaitable => quote! {
                impl #impl_generics ::sotu::private::AwaitableExitPointHandler<#shared_storage>
                    for #boundary
                #where_clause
                {
                    async fn call_exit_point_handler<'ctx, 'data: 'ctx>(
                        #storage_parameter: &mut #shared_storage,
                        #exit_point_parameter: #exit_point_type,
                        #context_parameter: &mut ::sotu::private::SubmachineContext<
                            'ctx,
                            'data,
                            #shared_storage,
                        >,
                    ) -> ::sotu::Outcome<#shared_storage> {
                        #body
                    }
                }
            },
        }
    });

    quote! {
        #[doc(hidden)]
        #visibility struct #boundary;

        #mount_impl

        #mode_impl

        #handler_impl
    }
}

// MARK: Mount Dispatch

/// Generate the arm of `__is_addressed` for a child node bound as `node`,
/// which asks the boundary type of `mount` to run its `operation`.
fn addressed_arm(mount: &MountIr, pattern: &TokenStream, operation: &str) -> TokenStream {
    let boundary = &mount.boundary;
    let operation = format_ident!("{operation}");
    let event = generated_ident("event");

    quote! {
        #pattern => #boundary::#operation(node, #event),
    }
}

/// Generate the arm of `__dispatch` for a child node bound as `node`, which
/// hands the event to the `operation` of the boundary type of `mount`.
fn child_dispatch_arm(
    mount: &MountIr,
    pattern: &TokenStream,
    operation: &str,
    mode: Mode,
) -> TokenStream {
    let boundary = &mount.boundary;
    let operation = format_ident!("{operation}");
    let shared_storage = generated_ident("shared_storage");
    let event = generated_ident("event");
    let context = generated_ident("context");
    let awaited = awaited(mode);

    quote! {
        #pattern => #boundary::#operation(node, #shared_storage, #event, #context)#awaited,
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
    shared_storage: &Type,
    event_type: &Type,
    context_type: &Type,
    node_trait: &TokenStream,
    mode: Mode,
    child_arms: Vec<(TokenStream, TokenStream)>,
    has_other_variants: bool,
) -> TokenStream {
    let shared_storage_parameter = generated_ident("shared_storage");
    let event = generated_ident("event");
    let ctx = generated_ident("context");
    let (addressed_arms, dispatch_arms): (Vec<_>, Vec<_>) = child_arms.into_iter().unzip();
    let awaited = awaited(mode);
    let operations = mount_operations_import(mode);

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
    let output = method_output(mode, Some(&dispatched));

    let body = method_body(
        mode,
        quote! {
            #operations

            match self {
                #(#dispatch_arms)*
                #other_dispatched
            }
        },
    );

    quote! {
        fn __is_addressed(&self, #event: #event_type) -> (bool, #event_type) {
            #operations

            match self {
                #(#addressed_arms)*
                #other_addressed
            }
        }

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

/// Generate `__is_addressed` and `__dispatch` of the state enum, which hand the
/// child's leaf state inside each mount variant to the boundary type.
fn state_boundary_methods(dispatch: &DispatchIr, mounts: &[MountIr], mode: Mode) -> TokenStream {
    let name = &dispatch.state.name;
    let shared_storage = &dispatch.shared_storage;
    let module = mode_module(mode);

    let child_arms = mounts
        .iter()
        .map(|mount| {
            let variant = &mount.variant;
            let pattern = quote!(#name::#variant(node));

            (
                addressed_arm(mount, &pattern, "state_is_addressed"),
                child_dispatch_arm(mount, &pattern, "dispatch_state", mode),
            )
        })
        .collect();

    boundary_methods(
        shared_storage,
        &dispatch.event_type,
        &dispatch.context_type,
        &quote!(#module::State::<#shared_storage>),
        mode,
        child_arms,
        !leaf_variants(dispatch).is_empty(),
    )
}

/// Generate `__is_addressed` and `__dispatch` of the superstate enum, which
/// hand the child's superstate inside each mount variant to the boundary type.
/// The mount node itself is handled by the mount handler like any other
/// superstate.
fn superstate_boundary_methods(
    superstate: &SuperstateIr,
    mounts: &[MountIr],
    mode: Mode,
) -> TokenStream {
    let name = &superstate.ty.name;
    let shared_storage = &superstate.shared_storage;
    let module = mode_module(mode);

    let child_arms = mounts
        .iter()
        .map(|mount| {
            let variant = &mount.variant;
            let pattern = quote!(#name::#variant(::sotu::SubmachineNode::Inner(node)));

            (
                addressed_arm(mount, &pattern, "superstate_is_addressed"),
                child_dispatch_arm(mount, &pattern, "dispatch_superstate", mode),
            )
        })
        .collect();

    // The mount node of every mount is a variant without a child node.
    boundary_methods(
        shared_storage,
        &superstate.event_type,
        &superstate.context_type,
        &quote!(#module::Superstate::<#shared_storage>),
        mode,
        child_arms,
        true,
    )
}

/// Generate `__internal_transition_nesting` and `__internal_transition_hook`
/// of the state enum, which hand the states of every mount variant to the
/// boundary type of the mount. The boundary type runs the transition hooks of
/// each child instance that a transition stays inside.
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
    let phase = generated_ident("phase");
    let awaited = awaited(mode);
    let operations = mount_operations_import(mode);

    // With a single variant the pairs of equal variants are exhaustive, and a
    // wildcard arm would be reported as unreachable in the user's crate.
    let has_other_pairs = leaf_variants(dispatch).len() + mounts.len() > 1;

    let nesting_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            (#name::#variant(source), #name::#variant(#target)) => {
                #boundary::internal_transition_nesting(source, #target, #exit_levels)
            }
        }
    });

    let hook_arms = mounts.iter().map(|mount| {
        let MountIr {
            variant, boundary, ..
        } = mount;

        quote! {
            (#name::#variant(source), #name::#variant(#target)) => {
                #boundary::internal_transition_hook(
                    source,
                    #target,
                    #exit_levels,
                    #nesting,
                    #phase,
                    #shared_storage,
                    #context,
                )#awaited
            }
        }
    });

    let other_nesting = has_other_pairs.then(|| quote!(_ => 0,));
    let other_hook = has_other_pairs.then(|| quote!(_ => {}));
    let output = method_output(mode, None);

    let body = method_body(
        mode,
        quote! {
            #operations

            match (self, #target) {
                #(#hook_arms)*
                #other_hook
            }
        },
    );

    quote! {
        fn __internal_transition_nesting(&mut self, #target: &mut Self, #exit_levels: usize) -> usize {
            #operations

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
