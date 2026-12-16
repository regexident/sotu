//! Validate and classify a `#[state_machine]` impl block.

use proc_macro2::Span;
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::{
    Attribute, Expr, FnArg, Generics, Ident, ImplItem, ImplItemFn, ItemImpl, Meta, Pat, PatType,
    Path, ReturnType, Type, Visibility, parse_quote,
};

use crate::event_derive::type_display;
use crate::parse::{
    FinalStateArgs, ItemAttribute, MachineArgs, StateArgs, StateTypeArgs, SubmachineArgs,
    SuperstateArgs, parse_item_attribute, push_error,
};

// MARK: Model

/// A validated `#[state_machine]` impl block.
pub(crate) struct Model {
    /// The type the impl block belongs to.
    pub(crate) shared_storage: Type,
    /// The initial transition of the machine.
    pub(crate) initial: InitialSource,
    /// The event type of the machine.
    pub(crate) event_type: Type,
    /// The context type of the machine, which may use the lifetimes `'ctx` and `'data`.
    pub(crate) context_type: Type,
    /// The name of the event input.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "generated parameters have fixed names")
    )]
    pub(crate) event_identifier: Ident,
    /// The name of the context input.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "generated parameters have fixed names")
    )]
    pub(crate) context_identifier: Ident,
    /// The name of the input that borrows a mounted machine.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "generated parameters have fixed names")
    )]
    pub(crate) submachine_identifier: Ident,
    /// The name of the exit point handler input that receives a mounted machine's
    /// exit value.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "generated parameters have fixed names")
    )]
    pub(crate) exit_point_identifier: Ident,
    /// The type of the exit points through which the machine can be left.
    pub(crate) exit_point_type: Type,
    /// Whether `#[state_machine]` declares the exit type with `exit_point = Type`.
    pub(crate) declares_exit_point: bool,
    /// The effect type declared with `effect = Type`, or `None` if the machine
    /// declares no effects.
    pub(crate) effect_type: Option<Type>,
    /// The functions that observe dispatch and transitions.
    pub(crate) hooks: HooksModel,
    /// The states in declaration order.
    pub(crate) states: Vec<StateModel>,
    /// The superstates in declaration order.
    pub(crate) superstates: Vec<SuperstateModel>,
    /// The mounted submachines in declaration order.
    pub(crate) mounts: Vec<MountModel>,
    /// The entry and exit actions in declaration order.
    pub(crate) actions: Vec<ActionModel>,
    /// The completion functions in declaration order.
    pub(crate) completion_functions: Vec<CompletionFunctionModel>,
    /// The exit point handlers in declaration order.
    pub(crate) exit_point_handlers: Vec<ExitPointHandlerModel>,
    /// The effect handler, which is present exactly when `effect_type` is.
    pub(crate) effect_handler: Option<EffectHandlerModel>,
    /// The entry point type declared with `entry_point = Type`, or `None` if the
    /// machine has no entry points.
    pub(crate) entry_point_type: Option<Type>,
    /// The entry point handler, which is present exactly when
    /// `entry_point_type` is.
    pub(crate) entry_point_handler: Option<EntryPointHandlerModel>,
    /// The impl block with the attributes of `sotu` removed.
    pub(crate) item: ItemImpl,
    /// The generics and where-clause of the impl block, which every generated
    /// trait impl declares.
    pub(crate) generics: Generics,
    /// The visibility of the generated types and constructors.
    pub(crate) visibility: Visibility,
    /// The options of the state enum.
    pub(crate) state_type: TypeOptions,
    /// The options of the superstate enum.
    pub(crate) superstate_type: TypeOptions,
    /// Whether the generated code implements the blocking or the awaitable traits.
    pub(crate) mode: Mode,
}

/// The kind of machine that `#[state_machine]` generates.
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub(crate) enum Mode {
    /// The machine implements the traits of `sotu::blocking`.
    Blocking,
    /// The machine implements the traits of `sotu::awaitable`, awaiting its
    /// `async` handlers, actions and hooks.
    Awaitable,
}

/// The name and derives of a node enum, and whether the user defines it.
pub(crate) struct TypeOptions {
    /// The name of the enum.
    pub(crate) name: Ident,
    /// Whether the user defines the enum, which the macro then does not generate.
    ///
    /// Always `false` for the superstate enum.
    pub(crate) custom: bool,
    /// The traits to derive on the generated enum.
    pub(crate) derives: Vec<Path>,
}

/// The hook functions of the machine, each `None` when its key is absent.
#[derive(Clone)]
pub(crate) struct HooksModel {
    /// The function called just before a node handles an event.
    pub(crate) before_dispatch: Option<Path>,
    /// The function called just after a node handled an event.
    pub(crate) after_dispatch: Option<Path>,
    /// The function called just before a transition runs its exit actions.
    pub(crate) before_transition: Option<Path>,
    /// The function called just after a transition ran its entry actions.
    pub(crate) after_transition: Option<Path>,
    /// The function called just before a completing node's completion function.
    pub(crate) before_completion: Option<Path>,
    /// The function called just after a completing node's completion function.
    pub(crate) after_completion: Option<Path>,
}

/// A state handler of the machine.
pub(crate) struct StateModel {
    /// The name of the handler function.
    pub(crate) handler: Ident,
    /// The name of the generated enum variant.
    pub(crate) variant: Ident,
    /// The name of the generated constructor.
    pub(crate) constructor: Ident,
    /// The handler name of the enclosing superstate.
    pub(crate) superstate: Option<Ident>,
    /// The classified inputs of the handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// The local storage fields: the handler's inputs, then the `local_storage` key.
    pub(crate) fields: Vec<FieldModel>,
    /// The action to run when the state is entered.
    pub(crate) entry_action: Option<Ident>,
    /// The action to run when the state is exited.
    pub(crate) exit_action: Option<Ident>,
    /// The completion function to run when the state completes.
    pub(crate) completion: Option<Ident>,
    /// The doc comments of the handler.
    pub(crate) docs: Vec<Attribute>,
    /// Whether the state is a final state, declared by `#[final_state]`, whose
    /// function is never called.
    pub(crate) is_final: bool,
    /// Whether the handler is an `async fn`.
    pub(crate) is_async: bool,
}

/// A superstate handler of the machine.
pub(crate) struct SuperstateModel {
    /// The name of the handler function.
    pub(crate) handler: Ident,
    /// The name of the generated enum variant.
    pub(crate) variant: Ident,
    /// The name of the generated `initial` constructor.
    pub(crate) constructor: Ident,
    /// The handler name of the enclosing superstate.
    pub(crate) superstate: Option<Ident>,
    /// The classified inputs of the handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// The borrowed fields, such as `&'sub mut u32`: the handler's inputs, then
    /// the `local_storage` key.
    pub(crate) fields: Vec<FieldModel>,
    /// The action to run when the superstate is entered.
    pub(crate) entry_action: Option<Ident>,
    /// The action to run when the superstate is exited.
    pub(crate) exit_action: Option<Ident>,
    /// The completion function to run when the superstate completes.
    pub(crate) completion: Option<Ident>,
    /// The initial transition of the superstate, for which the generated
    /// `initial` constructor exists.
    pub(crate) initial: Option<InitialSource>,
    /// The doc comments of the handler.
    pub(crate) docs: Vec<Attribute>,
    /// Whether the handler is an `async fn`.
    pub(crate) is_async: bool,
}

/// A submachine mounted as a composite node of the machine.
///
/// The mount is a variant of both node enums: the state variant holds the
/// child's active state, and the superstate variant represents the mount node
/// and the child's superstates below it.
pub(crate) struct MountModel {
    /// The name of the mount handler, which handles the events that reach the
    /// mount node.
    pub(crate) handler: Ident,
    /// The name of the generated variants.
    pub(crate) variant: Ident,
    /// The name of the generated constructors.
    pub(crate) constructor: Ident,
    /// The type of the mounted machine.
    pub(crate) machine: Type,
    /// The field of the shared storage that holds the mounted machine.
    pub(crate) field: Ident,
    /// The function that creates the mounted machine, or `None` to create it
    /// with `Default`.
    pub(crate) factory: Option<Path>,
    /// The function that builds the mounted machine's context from the parent's
    /// for each call into the mounted machine, or `None` to pass the parent's
    /// context through.
    pub(crate) context: Option<Path>,
    /// The handler name of the enclosing superstate or mount.
    pub(crate) superstate: Option<Ident>,
    /// The action to run after the mounted machine is created.
    pub(crate) entry_action: Option<Ident>,
    /// The action to run before the mounted machine is released.
    pub(crate) exit_action: Option<Ident>,
    /// The exit point handler that receives the mounted machine's exit values, or
    /// `None` if the mounted machine can not exit.
    pub(crate) exit_point_handler: Option<Ident>,
    /// The classified inputs of the mount handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// The doc comments of the mount handler.
    pub(crate) docs: Vec<Attribute>,
    /// Whether the mount handler is an `async fn`.
    pub(crate) is_async: bool,
}

/// A local storage field of a state.
pub(crate) struct FieldModel {
    /// The name of the field.
    pub(crate) name: Ident,
    /// The type of the field.
    pub(crate) ty: Type,
    /// The value the constructor gives the field instead of taking a parameter.
    pub(crate) default: Option<DefaultValue>,
}

/// An entry or exit action of the machine.
pub(crate) struct ActionModel {
    /// The name of the action function.
    pub(crate) name: Ident,
    /// The classified inputs of the action, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// Whether the action is an `async fn`.
    pub(crate) is_async: bool,
}

/// A completion function of the machine, which answers the completion of a
/// state or superstate with an outcome of the machine.
pub(crate) struct CompletionFunctionModel {
    /// The name of the completion function.
    pub(crate) name: Ident,
    /// The classified inputs of the completion function, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// Whether the completion function is an `async fn`.
    pub(crate) is_async: bool,
}

/// An exit point handler of the machine, which answers a mounted machine's exit
/// value with an outcome of the machine.
pub(crate) struct ExitPointHandlerModel {
    /// The name of the exit point handler function.
    pub(crate) name: Ident,
    /// The classified inputs of the exit point handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// Whether the exit point handler is an `async fn`.
    pub(crate) is_async: bool,
}

/// What the `initial` key of a composite names as its initial transition.
#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum InitialSource {
    /// An `#[initial]` function of the impl block, which yields the target and
    /// the effect of the transition.
    Function(Ident),
    /// An expression for the target of an initial transition without effect.
    Expression(Expr),
}

/// An `#[initial]` function, which yields the target and the effect of an
/// initial transition.
pub(crate) struct InitialFunctionModel {
    /// The name of the function.
    pub(crate) name: Ident,
    /// Whether the function takes any input, including a receiver.
    pub(crate) has_inputs: bool,
    /// Whether the function is an `async fn`.
    pub(crate) is_async: bool,
}

/// The effect handler of the machine, which runs the effects of its transitions.
pub(crate) struct EffectHandlerModel {
    /// The name of the effect handler function.
    pub(crate) name: Ident,
    /// The classified inputs of the effect handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
    /// Whether the effect handler is an `async fn`.
    pub(crate) is_async: bool,
}

/// The entry point handler of the machine, which turns an entry point into the
/// target of the transition from it and the effect of that transition.
pub(crate) struct EntryPointHandlerModel {
    /// The name of the entry point handler function.
    pub(crate) name: Ident,
    /// The classified inputs of the entry point handler, in declaration order.
    pub(crate) inputs: Vec<InputKind>,
}

/// What an input of a handler or action receives.
// Inputs live in short vectors for the duration of one macro expansion, so the
// size of the largest variant does not justify boxing the syntax trees.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum InputKind {
    /// The receiver, which is the shared storage.
    Receiver,
    /// The event input, named `event` unless `event_identifier` renames it.
    Event,
    /// The context input, named `context` unless `context_identifier` renames it.
    Context,
    /// The `submachine` input of a mount handler or mount action, which borrows
    /// the storage of the mounted machine. It is named `submachine` unless
    /// `submachine_identifier` renames it.
    Submachine,
    /// The exit value of a mounted machine, which an exit point handler takes by
    /// value. It is named `exit_point` unless `exit_point_identifier` renames it.
    ExitPoint,
    /// The effect that an effect handler runs, taken by reference. It is named
    /// `effect` unless `effect_identifier` renames it.
    Effect,
    /// The entry point that an entry point handler takes by value. It is named
    /// `entry_point` unless `entry_point_identifier` renames it.
    EntryPoint,
    /// A reference to the local storage field called `name`.
    LocalStorage {
        /// The name of the field.
        name: Ident,
        /// The type behind the reference.
        ty: Type,
        /// Whether the reference is mutable.
        mutable: bool,
        /// The value of a `#[default]` attribute on the input.
        default: Option<DefaultValue>,
    },
}

/// The value given by a `#[default]` attribute.
#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum DefaultValue {
    /// `#[default]`, which is the `Default` value of the field's type.
    Default,
    /// `#[default = expression]`.
    Expr(Expr),
}

/// The names that classify the event, context, `submachine`, exit, effect and
/// entry point inputs.
///
/// Classification is by name only, so a renamed input replaces the default
/// name, which then classifies as local storage.
struct InputNames {
    /// The name of the event input.
    event: Ident,
    /// The name of the context input.
    context: Ident,
    /// The name of the input that borrows a mounted machine.
    submachine: Ident,
    /// The name of the exit point handler input that receives a mounted machine's
    /// exit value.
    exit: Ident,
    /// The name of the effect handler input that receives an effect.
    effect: Ident,
    /// The name of the entry point handler input that receives an entry point.
    entry: Ident,
}

/// A function that a mount calls with access to its instance: the mount
/// handler, one of the mount's actions or its exit point handler.
struct Attachment {
    /// The name of the function.
    function: Ident,
    /// The field holding the mounted machine, or `None` if the mount lacks
    /// `field`, which is reported on its own.
    field: Option<Ident>,
}

/// The handlers and actions of an impl block, in declaration order.
struct Nodes {
    /// The state handlers.
    states: Vec<StateModel>,
    /// The superstate handlers.
    superstates: Vec<SuperstateModel>,
    /// The mount handlers.
    mounts: Vec<MountModel>,
    /// The entry and exit actions.
    actions: Vec<ActionModel>,
    /// The completion functions.
    completion_functions: Vec<CompletionFunctionModel>,
    /// The exit point handlers.
    exit_point_handlers: Vec<ExitPointHandlerModel>,
    /// The effect handlers, of which a valid machine has at most one.
    effect_handlers: Vec<EffectHandlerModel>,
    /// The entry point handlers, of which a valid machine has at most one.
    entry_point_handlers: Vec<EntryPointHandlerModel>,
    /// The initial functions.
    initial_functions: Vec<InitialFunctionModel>,
    /// The type behind the first event input.
    event_type: Option<Type>,
    /// The context inputs of the handlers and actions.
    context_inputs: Vec<PatType>,
}

/// The kind of function whose signature a check examines.
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Role {
    /// A `#[state]` handler.
    State,
    /// A `#[superstate]` handler.
    Superstate,
    /// A `#[submachine]` handler.
    Submachine,
    /// An `#[action]`.
    Action,
    /// A `#[completion]` function.
    Completion,
    /// An `#[exit_point_handler]`.
    ExitPointHandler,
    /// An `#[effect_handler]`.
    EffectHandler,
    /// An `#[entry_point_handler]`.
    EntryPointHandler,
    /// An `#[initial]` function.
    Initial,
}

// MARK: Analysis

/// Validate `item` and classify its handlers into a [`Model`].
///
/// A missing `initial` and the errors found in `item` are combined into one
/// result. The inputs of a handler are not checked when its `#[state(...)]`
/// attribute is invalid, because the item is then not classified as a state.
pub(crate) fn analyze(arguments: MachineArgs, mut item: ItemImpl) -> syn::Result<Model> {
    let names = InputNames {
        event: arguments
            .event_identifier
            .unwrap_or_else(|| Ident::new("event", Span::call_site())),
        context: arguments
            .context_identifier
            .unwrap_or_else(|| Ident::new("context", Span::call_site())),
        submachine: arguments
            .submachine_identifier
            .unwrap_or_else(|| Ident::new("submachine", Span::call_site())),
        exit: arguments
            .exit_point_identifier
            .unwrap_or_else(|| Ident::new("exit_point", Span::call_site())),
        effect: arguments
            .effect_identifier
            .unwrap_or_else(|| Ident::new("effect", Span::call_site())),
        entry: arguments
            .entry_point_identifier
            .unwrap_or_else(|| Ident::new("entry_point", Span::call_site())),
    };

    let (
        Nodes {
            states,
            superstates,
            mounts,
            actions,
            completion_functions,
            exit_point_handlers,
            effect_handlers,
            entry_point_handlers,
            initial_functions,
            event_type,
            context_inputs,
        },
        mut errors,
    ) = collect_nodes(&mut item, &names);

    let hooks = HooksModel {
        before_dispatch: arguments.before_dispatch,
        after_dispatch: arguments.after_dispatch,
        before_transition: arguments.before_transition,
        after_transition: arguments.after_transition,
        before_completion: arguments.before_completion,
        after_completion: arguments.after_completion,
    };

    let nodes = AsyncItems {
        states: &states,
        superstates: &superstates,
        mounts: &mounts,
        actions: &actions,
        completion_functions: &completion_functions,
        exit_point_handlers: &exit_point_handlers,
        effect_handlers: &effect_handlers,
    };

    let mode = machine_mode(arguments.awaitable, &nodes, &hooks, &item);

    check_duplicate_variants(&states, &superstates, &mounts, &mut errors);
    check_links(&states, &superstates, &mounts, &actions, &mut errors);
    check_completion_references(&states, &superstates, &completion_functions, &mut errors);
    check_unused_completion_functions(&states, &superstates, &completion_functions, &mut errors);
    check_exit_point_handler_references(&mounts, &exit_point_handlers, &mut errors);
    check_unused_exit_point_handlers(&mounts, &exit_point_handlers, &mut errors);
    check_effect_handler(arguments.effect.as_ref(), &effect_handlers, &mut errors);
    check_entry_point_handler(
        arguments.entry_point.as_ref(),
        &entry_point_handlers,
        &mut errors,
    );
    check_initial_functions(&initial_functions, &mut errors);
    check_context_declared(&context_inputs, arguments.context.is_some(), &mut errors);
    check_custom_with_derives(&arguments.state, &mut errors);

    let initial = arguments
        .initial
        .map(|expression| initial_source(expression, &initial_functions));

    check_initial_function_uses(
        &initial_functions,
        initial.as_ref(),
        &superstates,
        &mut errors,
    );

    let Some(initial) = initial else {
        let mut error = syn::Error::new(
            Span::call_site(),
            "no initial state defined; add `initial = State::name()` to `#[state_machine]`",
        );

        if let Some(other_errors) = errors {
            error.combine(other_errors);
        }

        return Err(error);
    };

    if let Some(error) = errors {
        return Err(error);
    }

    Ok(Model {
        shared_storage: (*item.self_ty).clone(),
        initial,
        event_type: event_type.unwrap_or_else(|| parse_quote!(())),
        context_type: arguments.context.unwrap_or_else(|| parse_quote!(())),
        event_identifier: names.event,
        context_identifier: names.context,
        submachine_identifier: names.submachine,
        exit_point_identifier: names.exit,
        declares_exit_point: arguments.exit_point.is_some(),
        exit_point_type: arguments
            .exit_point
            .unwrap_or_else(|| parse_quote!(::core::convert::Infallible)),
        effect_type: arguments.effect,
        hooks,
        states,
        superstates,
        mounts,
        actions,
        completion_functions,
        exit_point_handlers,
        effect_handler: effect_handlers.into_iter().next(),
        entry_point_type: arguments.entry_point,
        entry_point_handler: entry_point_handlers.into_iter().next(),
        generics: item.generics.clone(),
        item,
        visibility: arguments.visibility.unwrap_or_else(|| parse_quote!(pub)),
        state_type: TypeOptions {
            name: arguments
                .state
                .name
                .unwrap_or_else(|| Ident::new("State", Span::call_site())),
            custom: arguments.state.custom.is_some(),
            derives: arguments.state.derives,
        },
        superstate_type: TypeOptions {
            name: arguments
                .superstate
                .name
                .unwrap_or_else(|| Ident::new("Superstate", Span::call_site())),
            custom: false,
            derives: arguments.superstate.derives,
        },
        mode,
    })
}

/// Classify the handlers and actions of `item`, removing the attributes of `sotu`.
///
/// Returns the classified items together with the errors found while
/// classifying them.
fn collect_nodes(item: &mut ItemImpl, names: &InputNames) -> (Nodes, Option<syn::Error>) {
    let mut errors = None;
    let mut states = Vec::new();
    let mut superstates = Vec::new();
    let mut mounts = Vec::new();
    let mut actions = Vec::new();
    let mut completion_functions = Vec::new();
    let mut exit_point_handlers = Vec::new();
    let mut effect_handlers = Vec::new();
    let mut entry_point_handlers = Vec::new();
    let mut event_type = None;
    let mut context_inputs = Vec::new();

    // Whether an action or exit point handler may take `submachine` depends on the
    // mount that names it, which may come after the function, so every
    // attribute is taken first.
    let taken: Vec<Option<(ItemAttribute, Attribute)>> = item
        .items
        .iter_mut()
        .map(|impl_item| take_item_attribute(impl_item, &mut errors))
        .collect();

    let attachments = mount_attachments(&taken);
    let initial_functions = initial_functions(&item.items, &taken);

    for (impl_item, taken) in item.items.iter_mut().zip(taken) {
        let Some((attribute, source)) = taken else {
            continue;
        };

        // Initial functions, entry point handlers and final states take no
        // context, so a context input of theirs requires no context type.
        if let ImplItem::Fn(function) = &*impl_item
            && !matches!(
                attribute,
                ItemAttribute::Initial
                    | ItemAttribute::EntryPointHandler
                    | ItemAttribute::FinalState(_)
            )
        {
            context_inputs.extend(context_input(function, names).cloned());
        }

        match (attribute, &mut *impl_item) {
            (ItemAttribute::State(state_arguments), ImplItem::Fn(function)) => {
                check_signature(function, Role::State, names, None, &mut errors);
                states.push(analyze_state(
                    function,
                    state_arguments,
                    names,
                    &mut event_type,
                    &mut errors,
                ));
            }
            (ItemAttribute::FinalState(final_state_arguments), ImplItem::Fn(function)) => {
                check_final_state_signature(function, &mut errors);
                states.push(analyze_final_state(function, final_state_arguments));
            }
            (ItemAttribute::Superstate(superstate_arguments), ImplItem::Fn(function)) => {
                check_signature(function, Role::Superstate, names, None, &mut errors);
                superstates.push(analyze_superstate(
                    function,
                    superstate_arguments,
                    &initial_functions,
                    names,
                    &mut event_type,
                    &mut errors,
                ));
            }
            (ItemAttribute::Submachine(submachine_arguments), ImplItem::Fn(function)) => {
                let attachment = Attachment {
                    function: function.sig.ident.clone(),
                    field: submachine_arguments.field.clone(),
                };

                check_signature(
                    function,
                    Role::Submachine,
                    names,
                    Some(&attachment),
                    &mut errors,
                );
                mounts.push(analyze_mount(
                    function,
                    submachine_arguments,
                    &source,
                    names,
                    &mut event_type,
                    &mut errors,
                ));
            }
            (ItemAttribute::Action, ImplItem::Fn(function)) => {
                let attachment = attachments
                    .iter()
                    .find(|attachment| attachment.function == function.sig.ident);

                check_signature(function, Role::Action, names, attachment, &mut errors);
                actions.push(analyze_action(function, names, attachment.is_some()));
            }
            (ItemAttribute::Completion, ImplItem::Fn(function)) => {
                check_signature(function, Role::Completion, names, None, &mut errors);
                completion_functions.push(analyze_completion_function(function, names));
            }
            (ItemAttribute::ExitPointHandler, ImplItem::Fn(function)) => {
                check_generics(function, Role::ExitPointHandler, &mut errors);

                let attachment = attachments
                    .iter()
                    .find(|attachment| attachment.function == function.sig.ident);

                if let Some(Attachment {
                    field: Some(field), ..
                }) = attachment
                {
                    check_receiver_and_submachine(function, field, names, &mut errors);
                }

                exit_point_handlers.push(analyze_exit_point_handler(function, names));
            }
            (ItemAttribute::EffectHandler, ImplItem::Fn(function)) => {
                check_generics(function, Role::EffectHandler, &mut errors);
                check_default_attributes(function, Role::EffectHandler, names, &mut errors);
                check_input_patterns(function, &mut errors);
                check_effect_handler_inputs(function, names, &mut errors);
                effect_handlers.push(analyze_effect_handler(function, names));
            }
            (ItemAttribute::EntryPointHandler, ImplItem::Fn(function)) => {
                check_generics(function, Role::EntryPointHandler, &mut errors);
                check_default_attributes(function, Role::EntryPointHandler, names, &mut errors);
                check_input_patterns(function, &mut errors);
                check_entry_point_handler_inputs(function, names, &mut errors);
                check_entry_point_handler_is_synchronous(function, &mut errors);
                entry_point_handlers.push(analyze_entry_point_handler(function, names));
            }
            (ItemAttribute::Initial, ImplItem::Fn(function)) => {
                check_generics(function, Role::Initial, &mut errors);
            }
            (ItemAttribute::State(_), _) => push_error(
                &mut errors,
                syn::Error::new_spanned(&*impl_item, "`#[state]` can only be applied to functions"),
            ),
            (ItemAttribute::FinalState(_), _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[final_state]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::Superstate(_), _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[superstate]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::Submachine(_), _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[submachine]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::Action, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[action]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::Completion, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[completion]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::ExitPointHandler, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[exit_point_handler]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::EffectHandler, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[effect_handler]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::EntryPointHandler, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[entry_point_handler]` can only be applied to functions",
                ),
            ),
            (ItemAttribute::Initial, _) => push_error(
                &mut errors,
                syn::Error::new_spanned(
                    &*impl_item,
                    "`#[initial]` can only be applied to functions",
                ),
            ),
        }
    }

    let nodes = Nodes {
        states,
        superstates,
        mounts,
        actions,
        completion_functions,
        exit_point_handlers,
        effect_handlers,
        entry_point_handlers,
        initial_functions,
        event_type,
        context_inputs,
    };

    (nodes, errors)
}

/// Return the actions and exit point handlers that the mounts among `taken` attach,
/// each with the field of its mount.
fn mount_attachments(taken: &[Option<(ItemAttribute, Attribute)>]) -> Vec<Attachment> {
    let mut attachments = Vec::new();

    for (attribute, _) in taken.iter().flatten() {
        let ItemAttribute::Submachine(arguments) = attribute else {
            continue;
        };

        let functions = [
            &arguments.entry_action,
            &arguments.exit_action,
            &arguments.exit_point_handler,
        ];

        for function in functions.into_iter().flatten() {
            attachments.push(Attachment {
                function: function.clone(),
                field: arguments.field.clone(),
            });
        }
    }

    attachments
}

/// Return the functions among `items` that `taken` marks as initial functions.
fn initial_functions(
    items: &[ImplItem],
    taken: &[Option<(ItemAttribute, Attribute)>],
) -> Vec<InitialFunctionModel> {
    items
        .iter()
        .zip(taken)
        .filter_map(|(impl_item, taken)| match (impl_item, taken) {
            (ImplItem::Fn(function), Some((ItemAttribute::Initial, _))) => {
                Some(InitialFunctionModel {
                    name: function.sig.ident.clone(),
                    has_inputs: !function.sig.inputs.is_empty(),
                    is_async: function.sig.asyncness.is_some(),
                })
            }
            _ => None,
        })
        .collect()
}

/// Return what the value `expression` of an `initial` key names.
///
/// A single identifier naming one of `functions` names that initial function.
/// Every other expression, also a path such as `State::idle`, is evaluated as
/// the target itself.
fn initial_source(expression: Expr, functions: &[InitialFunctionModel]) -> InitialSource {
    let name = match &expression {
        Expr::Path(path) if path.qself.is_none() => path.path.get_ident(),
        _ => None,
    };

    let function = name.filter(|name| functions.iter().any(|function| function.name == **name));

    match function {
        Some(name) => InitialSource::Function(name.clone()),
        None => InitialSource::Expression(expression),
    }
}

/// Remove the attributes of `sotu` from `item`, returning the one it carried
/// together with its source, at which diagnostics about missing keys point.
fn take_item_attribute(
    item: &mut ImplItem,
    errors: &mut Option<syn::Error>,
) -> Option<(ItemAttribute, Attribute)> {
    let attributes = match item {
        ImplItem::Const(item) => &mut item.attrs,
        ImplItem::Fn(item) => &mut item.attrs,
        ImplItem::Type(item) => &mut item.attrs,
        ImplItem::Macro(item) => &mut item.attrs,
        _ => return None,
    };

    let mut taken = None;

    attributes.retain(|attribute| match parse_item_attribute(attribute) {
        Ok(None) => true,
        Ok(Some(item_attribute)) => {
            taken = Some((item_attribute, attribute.clone()));

            false
        }
        Err(error) => {
            push_error(errors, error);

            false
        }
    });

    taken
}

/// Report every `entry_action` and `exit_action` that names no `#[action]`.
fn check_action_references(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    actions: &[ActionModel],
    errors: &mut Option<syn::Error>,
) {
    let mut check = |reference: &Option<Ident>, message: &str| {
        if let Some(name) = reference
            && !actions.iter().any(|action| action.name == *name)
        {
            push_error(errors, syn::Error::new_spanned(name, message));
        }
    };

    for state in states {
        check(&state.entry_action, "entry action not found");
        check(&state.exit_action, "exit action not found");
    }

    for superstate in superstates {
        check(&superstate.entry_action, "entry action not found");
        check(&superstate.exit_action, "exit action not found");
    }

    for mount in mounts {
        check(&mount.entry_action, "entry action not found");
        check(&mount.exit_action, "exit action not found");
    }
}

/// Report every `completion` key that names no `#[completion]` function.
fn check_completion_references(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    completion_functions: &[CompletionFunctionModel],
    errors: &mut Option<syn::Error>,
) {
    let references = states
        .iter()
        .map(|state| &state.completion)
        .chain(superstates.iter().map(|superstate| &superstate.completion));

    for name in references.flatten() {
        if !completion_functions
            .iter()
            .any(|completion_function| completion_function.name == *name)
        {
            push_error(
                errors,
                syn::Error::new_spanned(name, "completion function not found"),
            );
        }
    }
}

/// Report every `#[completion]` function that no node names.
///
/// Several nodes may share one completion function, so a function is used as
/// soon as any node names it.
fn check_unused_completion_functions(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    completion_functions: &[CompletionFunctionModel],
    errors: &mut Option<syn::Error>,
) {
    for completion_function in completion_functions {
        let name = Some(&completion_function.name);

        let referenced = states.iter().any(|state| state.completion.as_ref() == name)
            || superstates
                .iter()
                .any(|superstate| superstate.completion.as_ref() == name);

        if !referenced {
            push_error(
                errors,
                syn::Error::new_spanned(&completion_function.name, "unused completion function"),
            );
        }
    }
}

/// Report every `superstate` link that names neither a `#[superstate]` nor a
/// `#[submachine]` handler.
fn check_superstate_references(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    errors: &mut Option<syn::Error>,
) {
    let links = states
        .iter()
        .map(|state| &state.superstate)
        .chain(superstates.iter().map(|superstate| &superstate.superstate))
        .chain(mounts.iter().map(|mount| &mount.superstate));

    let composites = composite_nodes(superstates, mounts);

    for name in links.flatten() {
        if !composites.iter().any(|(handler, _)| *handler == name) {
            push_error(
                errors,
                syn::Error::new_spanned(name, "superstate not found"),
            );
        }
    }
}

/// Report every final state whose `superstate` link names a `#[submachine]`
/// handler.
///
/// The leaves directly inside a mount node belong to the mounted machine, so a
/// final state of this machine cannot complete it. A link that names no node
/// at all is left to [`check_superstate_references`].
fn check_final_state_parents(
    states: &[StateModel],
    mounts: &[MountModel],
    errors: &mut Option<syn::Error>,
) {
    let links = states
        .iter()
        .filter(|state| state.is_final)
        .filter_map(|state| state.superstate.as_ref());

    for name in links {
        if mounts.iter().any(|mount| mount.handler == *name) {
            push_error(
                errors,
                syn::Error::new_spanned(
                    name,
                    "final states belong to a superstate of the same machine",
                ),
            );
        }
    }
}

/// Report every `exit_point_handler` of a mount that names no `#[exit_point_handler]`.
fn check_exit_point_handler_references(
    mounts: &[MountModel],
    exit_point_handlers: &[ExitPointHandlerModel],
    errors: &mut Option<syn::Error>,
) {
    for name in mounts
        .iter()
        .filter_map(|mount| mount.exit_point_handler.as_ref())
    {
        if !exit_point_handlers
            .iter()
            .any(|exit_point_handler| exit_point_handler.name == *name)
        {
            push_error(
                errors,
                syn::Error::new_spanned(name, "exit point handler not found"),
            );
        }
    }
}

/// Report every `#[exit_point_handler]` that no mount names.
///
/// Several mounts may share one exit point handler, so a handler is used as soon as
/// any mount names it.
fn check_unused_exit_point_handlers(
    mounts: &[MountModel],
    exit_point_handlers: &[ExitPointHandlerModel],
    errors: &mut Option<syn::Error>,
) {
    for exit_point_handler in exit_point_handlers {
        let referenced = mounts
            .iter()
            .any(|mount| mount.exit_point_handler.as_ref() == Some(&exit_point_handler.name));

        if !referenced {
            push_error(
                errors,
                syn::Error::new_spanned(&exit_point_handler.name, "unused exit point handler"),
            );
        }
    }
}

/// Report an effect type without an effect handler, an effect handler without an
/// effect type, and every effect handler after the first.
///
/// The generated machine runs all effects of its one effect type through one
/// function, so the type and the handler only make sense together.
fn check_effect_handler(
    effect_type: Option<&Type>,
    effect_handlers: &[EffectHandlerModel],
    errors: &mut Option<syn::Error>,
) {
    match (effect_type, effect_handlers.first()) {
        (Some(effect_type), None) => push_error(
            errors,
            syn::Error::new_spanned(
                effect_type,
                format!(
                    "missing effect handler; add an `#[effect_handler]` for effect type `{}`",
                    type_display(effect_type)
                ),
            ),
        ),
        (None, Some(effect_handler)) => push_error(
            errors,
            syn::Error::new_spanned(
                &effect_handler.name,
                "effect handler without an effect type; declare `effect = ...` on \
                 `#[state_machine]`",
            ),
        ),
        (Some(_), Some(_)) | (None, None) => {}
    }

    for effect_handler in effect_handlers.iter().skip(1) {
        push_error(
            errors,
            syn::Error::new_spanned(&effect_handler.name, "duplicate effect handler"),
        );
    }
}

/// Report an entry point type without an entry point handler, an entry point
/// handler without an entry point type, and every entry point handler after the
/// first.
///
/// The generated machine turns every entry point of its one entry point type
/// into a target through one function, so the type and the handler only make
/// sense together.
fn check_entry_point_handler(
    entry_point_type: Option<&Type>,
    entry_point_handlers: &[EntryPointHandlerModel],
    errors: &mut Option<syn::Error>,
) {
    match (entry_point_type, entry_point_handlers.first()) {
        (Some(entry_point_type), None) => push_error(
            errors,
            syn::Error::new_spanned(
                entry_point_type,
                format!(
                    "missing entry point handler; add an `#[entry_point_handler]` for entry \
                     point type `{}`",
                    type_display(entry_point_type)
                ),
            ),
        ),
        (None, Some(entry_point_handler)) => push_error(
            errors,
            syn::Error::new_spanned(
                &entry_point_handler.name,
                "entry point handler without an entry point type; declare `entry_point = ...` \
                 on `#[state_machine]`",
            ),
        ),
        (Some(_), Some(_)) | (None, None) => {}
    }

    for entry_point_handler in entry_point_handlers.iter().skip(1) {
        push_error(
            errors,
            syn::Error::new_spanned(&entry_point_handler.name, "duplicate entry point handler"),
        );
    }
}

/// Report every `#[initial]` function that takes inputs or is `async`.
///
/// An initial transition has no trigger and no guard, and its target and effect
/// are needed where there is nothing to pass and nothing can be awaited.
fn check_initial_functions(functions: &[InitialFunctionModel], errors: &mut Option<syn::Error>) {
    for function in functions {
        if function.has_inputs {
            push_error(
                errors,
                syn::Error::new_spanned(
                    &function.name,
                    "initial functions take no inputs; an initial transition has no trigger \
                     and no guard",
                ),
            );
        }

        if function.is_async {
            push_error(
                errors,
                syn::Error::new_spanned(&function.name, "initial functions can not be `async`"),
            );
        }
    }
}

/// Report every `#[initial]` function that no `initial` key names, and every one
/// that the keys of several composites name.
///
/// An initial transition leaves the initial pseudostate of one composite, so a
/// function describes the transition of exactly one. `machine` is what the key
/// of `#[state_machine]` names, which counts before the keys of `superstates`.
fn check_initial_function_uses(
    functions: &[InitialFunctionModel],
    machine: Option<&InitialSource>,
    superstates: &[SuperstateModel],
    errors: &mut Option<syn::Error>,
) {
    let sources: Vec<&InitialSource> = machine
        .into_iter()
        .chain(
            superstates
                .iter()
                .filter_map(|superstate| superstate.initial.as_ref()),
        )
        .collect();

    for function in functions {
        let mut uses = sources.iter().filter_map(|source| match source {
            InitialSource::Function(name) if *name == function.name => Some(name),
            InitialSource::Function(_) | InitialSource::Expression(_) => None,
        });

        match (uses.next(), uses.next()) {
            (None, _) => push_error(
                errors,
                syn::Error::new_spanned(
                    &function.name,
                    "unused initial function; name it with `initial = ...` on its composite",
                ),
            ),
            (Some(_), Some(second)) => push_error(
                errors,
                syn::Error::new_spanned(
                    second,
                    format!(
                        "initial function `{}` is used by more than one composite",
                        function.name
                    ),
                ),
            ),
            (Some(_), None) => {}
        }
    }
}

/// Report every variant that repeats the name of an earlier variant of the same enum.
///
/// States and superstates become variants of separate enums, so a state and a
/// superstate may share a variant name. A mount becomes a variant of both
/// enums, so its name must differ from every state and every superstate.
fn check_duplicate_variants(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    errors: &mut Option<syn::Error>,
) {
    let mount_variants = mounts.iter().map(|mount| &mount.variant);

    let state_variants: Vec<&Ident> = states
        .iter()
        .map(|state| &state.variant)
        .chain(mount_variants.clone())
        .collect();

    let superstate_variants: Vec<&Ident> = superstates
        .iter()
        .map(|superstate| &superstate.variant)
        .chain(mount_variants)
        .collect();

    for variants in [state_variants, superstate_variants] {
        for (index, variant) in variants.iter().enumerate() {
            if variants[..index].contains(variant) {
                push_error(
                    errors,
                    syn::Error::new_spanned(variant, format!("duplicate variant `{variant}`")),
                );
            }
        }
    }
}

/// Report the signature errors of the handler or action `function`.
///
/// `attachment` is the mount access of a mount handler or mount action, and
/// `None` for every other function.
fn check_signature(
    function: &ImplItemFn,
    role: Role,
    names: &InputNames,
    attachment: Option<&Attachment>,
    errors: &mut Option<syn::Error>,
) {
    check_generics(function, role, errors);
    check_default_attributes(function, role, names, errors);
    check_input_patterns(function, errors);
    check_inputs_by_reference(function, role, names, errors);

    if role == Role::Completion {
        check_completion_inputs(function, names, errors);
    } else {
        check_exit_input(function, names, errors);
    }

    match attachment {
        Some(Attachment {
            field: Some(field), ..
        }) => check_receiver_and_submachine(function, field, names, errors),
        Some(Attachment { field: None, .. }) => {}
        None => check_submachine_input(function, role, names, errors),
    }

    if role == Role::Submachine {
        check_mount_inputs(function, names, errors);
    }
}

/// Report the inputs, the return type and the body of the final state
/// `function`, which has no behavior of its own and is written `fn name() {}`.
fn check_final_state_signature(function: &ImplItemFn, errors: &mut Option<syn::Error>) {
    const NO_BEHAVIOR: &str = "final states have no behavior; write `fn name() {}`";

    if !function.sig.inputs.is_empty() {
        push_error(
            errors,
            syn::Error::new_spanned(&function.sig.inputs, "final states take no inputs"),
        );
    }

    // A return type comes with a body that produces it, so a function reports
    // its behavior once, at the return type when it has one.
    if let ReturnType::Type(..) = function.sig.output {
        push_error(
            errors,
            syn::Error::new_spanned(&function.sig.output, NO_BEHAVIOR),
        );
    } else if !function.block.stmts.is_empty() {
        push_error(
            errors,
            syn::Error::new_spanned(&function.block, NO_BEHAVIOR),
        );
    }
}

/// Report generic parameters declared by `function`.
///
/// The generated code calls handlers and actions without naming generic
/// arguments, so only the generics of the impl block are available to them. A
/// `where` clause declares no parameters and is accepted.
fn check_generics(function: &ImplItemFn, role: Role, errors: &mut Option<syn::Error>) {
    let generics = &function.sig.generics;

    if generics.params.is_empty() {
        return;
    }

    let kind = match role {
        Role::State => "state handlers",
        Role::Superstate => "superstate handlers",
        Role::Submachine => "submachine handlers",
        Role::Action => "actions",
        Role::Completion => "completion functions",
        Role::ExitPointHandler => "exit point handlers",
        Role::EffectHandler => "effect handlers",
        Role::EntryPointHandler => "entry point handlers",
        Role::Initial => "initial functions",
    };

    push_error(
        errors,
        syn::Error::new_spanned(
            generics,
            format!("{kind} can not define their generics themselves"),
        ),
    );
}

/// Report every `#[default]` attribute of `function` that is not on a state input.
///
/// Only the local storage inputs of a state handler declare fields that a
/// constructor initializes, so a default anywhere else has no effect.
fn check_default_attributes(
    function: &ImplItemFn,
    role: Role,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    for input in &function.sig.inputs {
        let attributes = match input {
            FnArg::Receiver(receiver) => &receiver.attrs,
            FnArg::Typed(typed)
                if role != Role::State
                    || is_named(typed, &names.event)
                    || is_named(typed, &names.context) =>
            {
                &typed.attrs
            }
            FnArg::Typed(_) => continue,
        };

        for attribute in attributes {
            if attribute.path().is_ident("default") {
                push_error(
                    errors,
                    syn::Error::new_spanned(
                        attribute,
                        "`#[default]` is only supported on state inputs",
                    ),
                );
            }
        }
    }
}

/// Report every input of `function` whose pattern is not a plain identifier.
///
/// An input names the local storage field it refers to, which requires an
/// identifier.
fn check_input_patterns(function: &ImplItemFn, errors: &mut Option<syn::Error>) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        let kind = match &*typed.pat {
            Pat::Ident(_) => continue,
            Pat::Tuple(_) => "tuple",
            Pat::TupleStruct(_) => "tuple struct",
            Pat::Struct(_) => "struct",
            Pat::Slice(_) => "slice",
            Pat::Reference(_) => "reference",
            Pat::Wild(_) => "wildcard",
            Pat::Lit(_) => "literal",
            Pat::Range(_) => "range",
            Pat::Or(_) => "or",
            Pat::Paren(_) => "parenthesized",
            Pat::Path(_) => "path",
            Pat::Rest(_) => "rest",
            Pat::Macro(_) => "macro",
            _ => "this",
        };

        push_error(
            errors,
            syn::Error::new_spanned(&typed.pat, format!("{kind} pattern is not supported")),
        );
    }
}

/// Report every local storage input of `function` that is not a reference.
///
/// Local storage lives in the state, and handlers and actions borrow it, so an
/// input taking a field by value would have to move it out of the state.
/// Inputs whose pattern is not an identifier are left to
/// [`check_input_patterns`], and inputs named after the exit identifier to
/// [`check_exit_input`].
fn check_inputs_by_reference(
    function: &ImplItemFn,
    role: Role,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        let is_local_storage = matches!(&*typed.pat, Pat::Ident(_))
            && !is_named(typed, &names.context)
            && !is_named(typed, &names.exit)
            && (role == Role::Action || !is_named(typed, &names.event));

        if is_local_storage && !matches!(&*typed.ty, Type::Reference(_)) {
            push_error(
                errors,
                syn::Error::new_spanned(&typed.ty, "input must be passed as a reference"),
            );
        }
    }
}

/// Report every local storage input of the mount handler `function`.
///
/// A mount's leaves are states of the mounted machine, which have no fields of
/// the parent to lend, so a mount handler can only take the receiver, the
/// event, the context and the `submachine` input. Inputs that are not
/// references are left to [`check_inputs_by_reference`], and inputs named
/// after the exit identifier to [`check_exit_input`], so that each input is
/// reported once.
fn check_mount_inputs(function: &ImplItemFn, names: &InputNames, errors: &mut Option<syn::Error>) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        let is_local_storage = local_storage_input(typed).is_some()
            && !is_named(typed, &names.event)
            && !is_named(typed, &names.context)
            && !is_named(typed, &names.submachine)
            && !is_named(typed, &names.exit);

        if is_local_storage {
            push_error(
                errors,
                syn::Error::new_spanned(
                    typed,
                    "submachine handlers can not take state-local storage",
                ),
            );
        }
    }
}

/// Report the `submachine` input of `function`, a handler or action of the kind `role`.
///
/// Only a mount has a submachine whose storage the input could borrow, so the
/// input is rejected on every handler but a mount handler, and on every action
/// that no mount attaches. An input that is not a reference is left to
/// [`check_inputs_by_reference`], so that it is reported once.
fn check_submachine_input(
    function: &ImplItemFn,
    role: Role,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    if role == Role::Submachine {
        return;
    }

    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        if is_named(typed, &names.submachine) && local_storage_input(typed).is_some() {
            push_error(
                errors,
                syn::Error::new_spanned(
                    typed,
                    "`submachine` is only available on submachine handlers, their actions and \
                     exit point handlers",
                ),
            );
        }
    }
}

/// Report every input of `function` named after the exit identifier.
///
/// Only an exit point handler receives a mounted machine's exit value, so an input
/// of that name is rejected on every other handler and action, whatever its
/// type, and is not classified as local storage.
fn check_exit_input(function: &ImplItemFn, names: &InputNames, errors: &mut Option<syn::Error>) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        if is_named(typed, &names.exit) {
            let exit = &names.exit;

            push_error(
                errors,
                syn::Error::new_spanned(
                    typed,
                    format!("`{exit}` is only available on exit point handlers"),
                ),
            );
        }
    }
}

/// Report every input of the completion function `function` named after the
/// event or the exit identifier.
///
/// A completion is triggered by entering a node, so neither an event nor a
/// mounted machine's exit value accompanies it. Both inputs are reported with
/// the same message, whatever their type, and are not classified as local
/// storage.
fn check_completion_inputs(
    function: &ImplItemFn,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        if is_named(typed, &names.event) || is_named(typed, &names.exit) {
            push_error(
                errors,
                syn::Error::new_spanned(typed, "completion functions take no event"),
            );
        }
    }
}

/// Report the `submachine` input of the mount handler or mount action
/// `function` if it also takes a receiver.
///
/// The input borrows `field` of the shared storage, which the receiver borrows
/// as a whole, so no call could pass both. An input that is not a reference is
/// left to [`check_inputs_by_reference`], so that it is reported once.
fn check_receiver_and_submachine(
    function: &ImplItemFn,
    field: &Ident,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    let takes_receiver = function
        .sig
        .inputs
        .iter()
        .any(|input| matches!(input, FnArg::Receiver(_)));

    if !takes_receiver {
        return;
    }

    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        if is_named(typed, &names.submachine) && local_storage_input(typed).is_some() {
            let submachine = &names.submachine;

            push_error(
                errors,
                syn::Error::new_spanned(
                    typed,
                    format!(
                        "`{submachine}` borrows field `{field}` of `self`; take either a \
                         receiver or `{submachine}`, not both"
                    ),
                ),
            );
        }
    }
}

/// Report every input of the effect handler `function` other than the receiver,
/// the effect and the context, and an effect passed by value.
///
/// An effect runs after the handler that produced it returned, so no event,
/// mounted machine, exit value or state is there to lend. Inputs whose pattern
/// is not an identifier are left to [`check_input_patterns`].
fn check_effect_handler_inputs(
    function: &ImplItemFn,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };

        if !matches!(&*typed.pat, Pat::Ident(_)) || is_named(typed, &names.context) {
            continue;
        }

        if !is_named(typed, &names.effect) {
            push_error(
                errors,
                syn::Error::new_spanned(
                    typed,
                    "effect handlers take only a receiver, `effect` and `context`",
                ),
            );
        } else if !matches!(&*typed.ty, Type::Reference(_)) {
            push_error(
                errors,
                syn::Error::new_spanned(&typed.ty, "input must be passed as a reference"),
            );
        }
    }
}

/// Report every input of the entry point handler `function` other than the
/// entry point.
///
/// The handler runs when a parent builds a target, possibly before the instance
/// of the machine exists, so no storage, event or context is there to lend.
/// Inputs whose pattern is not an identifier are left to
/// [`check_input_patterns`].
fn check_entry_point_handler_inputs(
    function: &ImplItemFn,
    names: &InputNames,
    errors: &mut Option<syn::Error>,
) {
    for input in &function.sig.inputs {
        let is_rejected = match input {
            FnArg::Receiver(_) => true,
            FnArg::Typed(typed) => {
                matches!(&*typed.pat, Pat::Ident(_)) && !is_named(typed, &names.entry)
            }
        };

        if is_rejected {
            push_error(
                errors,
                syn::Error::new_spanned(
                    input,
                    "entry point handlers take only `entry_point`; they run before the instance \
                     exists",
                ),
            );
        }
    }
}

/// Report an `async` entry point handler.
///
/// A parent calls the handler while it builds a target, where nothing can be
/// awaited.
fn check_entry_point_handler_is_synchronous(
    function: &ImplItemFn,
    errors: &mut Option<syn::Error>,
) {
    if function.sig.asyncness.is_some() {
        push_error(
            errors,
            syn::Error::new_spanned(
                &function.sig.ident,
                "entry point handlers can not be `async`",
            ),
        );
    }
}

/// Classify the inputs of the handler `function` of the kind `role`.
///
/// Only state handlers have `#[default]` attributes taken from their inputs, so
/// on any other handler the attribute stays in place, where
/// [`check_default_attributes`] reports it. Only a mount handler has a
/// `submachine` input, so on any other handler an input of that name is local
/// storage, which [`check_submachine_input`] reports. Inputs that are not local
/// storage are skipped, since [`check_input_patterns`] and
/// [`check_inputs_by_reference`] report them, and so are inputs named after
/// the exit identifier, which [`check_exit_input`] reports.
fn handler_inputs(
    function: &mut ImplItemFn,
    role: Role,
    names: &InputNames,
    event_type: &mut Option<Type>,
    errors: &mut Option<syn::Error>,
) -> Vec<InputKind> {
    let mut inputs = Vec::new();

    for input in &mut function.sig.inputs {
        match input {
            FnArg::Receiver(_) => inputs.push(InputKind::Receiver),
            FnArg::Typed(typed) if is_named(typed, &names.context) => {
                inputs.push(InputKind::Context);
            }
            FnArg::Typed(typed)
                if role == Role::Submachine && is_named(typed, &names.submachine) =>
            {
                inputs.push(InputKind::Submachine);
            }
            FnArg::Typed(typed) if is_named(typed, &names.exit) => {}
            FnArg::Typed(typed) if is_named(typed, &names.event) => match event_referent(typed) {
                Ok(referent) => {
                    inputs.push(InputKind::Event);
                    check_event_type(event_type, referent, errors);
                }
                Err(error) => push_error(errors, error),
            },
            FnArg::Typed(typed) => {
                let Some((name, ty, mutable)) = local_storage_input(typed) else {
                    continue;
                };

                let default = if role == Role::State {
                    take_default(&mut typed.attrs, errors)
                } else {
                    None
                };

                inputs.push(InputKind::LocalStorage {
                    name,
                    ty,
                    mutable,
                    default,
                });
            }
        }
    }

    inputs
}

fn analyze_superstate(
    function: &mut ImplItemFn,
    arguments: SuperstateArgs,
    initial_functions: &[InitialFunctionModel],
    names: &InputNames,
    event_type: &mut Option<Type>,
    errors: &mut Option<syn::Error>,
) -> SuperstateModel {
    let handler = function.sig.ident.clone();
    let variant = arguments.name.unwrap_or_else(|| pascal_case(&handler));
    let constructor = snake_case(&variant);
    let inputs = handler_inputs(function, Role::Superstate, names, event_type, errors);

    let mut fields: Vec<FieldModel> = inputs.iter().filter_map(borrowed_field).collect();

    fields.extend(
        arguments
            .local_storage
            .into_iter()
            .map(|(name, ty)| FieldModel {
                name,
                ty,
                default: None,
            }),
    );

    let docs = handler_docs(function);

    SuperstateModel {
        handler,
        variant,
        constructor,
        superstate: arguments.superstate,
        inputs,
        fields,
        entry_action: arguments.entry_action,
        exit_action: arguments.exit_action,
        completion: arguments.completion,
        initial: arguments
            .initial
            .map(|expression| initial_source(expression, initial_functions)),
        docs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Classify the mount handler `function` into a [`MountModel`].
///
/// A missing `machine` or `field` is reported at `attribute`. The mount is
/// still modeled, with a placeholder in place of the missing value, so that the
/// links naming it resolve and the missing key stays the only diagnostic. The
/// reported error keeps any code from being generated for the placeholder.
fn analyze_mount(
    function: &mut ImplItemFn,
    arguments: SubmachineArgs,
    attribute: &Attribute,
    names: &InputNames,
    event_type: &mut Option<Type>,
    errors: &mut Option<syn::Error>,
) -> MountModel {
    let handler = function.sig.ident.clone();
    let variant = arguments.name.unwrap_or_else(|| pascal_case(&handler));
    let constructor = snake_case(&variant);
    let inputs = handler_inputs(function, Role::Submachine, names, event_type, errors);

    let machine = arguments.machine.unwrap_or_else(|| {
        push_error(
            errors,
            syn::Error::new_spanned(
                attribute,
                "missing `machine = …`; name the submachine's type",
            ),
        );

        parse_quote!(())
    });

    let field = arguments.field.unwrap_or_else(|| {
        push_error(
            errors,
            syn::Error::new_spanned(
                attribute,
                "missing `field = …`; name the field holding the submachine's storage",
            ),
        );

        handler.clone()
    });

    let docs = handler_docs(function);

    MountModel {
        handler,
        variant,
        constructor,
        machine,
        field,
        factory: arguments.factory,
        context: arguments.context,
        superstate: arguments.superstate,
        entry_action: arguments.entry_action,
        exit_action: arguments.exit_action,
        exit_point_handler: arguments.exit_point_handler,
        inputs,
        docs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Return the field through which a superstate borrows the input `input`, if it
/// is local storage.
fn borrowed_field(input: &InputKind) -> Option<FieldModel> {
    let InputKind::LocalStorage {
        name, ty, mutable, ..
    } = input
    else {
        return None;
    };

    let ty: Type = if *mutable {
        parse_quote!(&'sub mut #ty)
    } else {
        parse_quote!(&'sub #ty)
    };

    Some(FieldModel {
        name: name.clone(),
        ty,
        default: None,
    })
}

fn handler_docs(function: &ImplItemFn) -> Vec<Attribute> {
    function
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"))
        .cloned()
        .collect()
}

fn analyze_state(
    function: &mut ImplItemFn,
    arguments: StateArgs,
    names: &InputNames,
    event_type: &mut Option<Type>,
    errors: &mut Option<syn::Error>,
) -> StateModel {
    let handler = function.sig.ident.clone();
    let variant = arguments.name.unwrap_or_else(|| pascal_case(&handler));
    let constructor = snake_case(&variant);
    let inputs = handler_inputs(function, Role::State, names, event_type, errors);

    let mut fields: Vec<FieldModel> = inputs.iter().filter_map(input_field).collect();

    fields.extend(
        arguments
            .local_storage
            .into_iter()
            .map(|(name, ty)| FieldModel {
                name,
                ty,
                default: None,
            }),
    );

    let docs = handler_docs(function);

    StateModel {
        handler,
        variant,
        constructor,
        superstate: arguments.superstate,
        inputs,
        fields,
        entry_action: arguments.entry_action,
        exit_action: arguments.exit_action,
        completion: arguments.completion,
        docs,
        is_final: false,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Model the final state declared by `function`, which nothing calls, so it
/// stays in the impl block with `dead_code` allowed.
fn analyze_final_state(function: &mut ImplItemFn, arguments: FinalStateArgs) -> StateModel {
    let handler = function.sig.ident.clone();
    let variant = arguments.name.unwrap_or_else(|| pascal_case(&handler));
    let constructor = snake_case(&variant);
    let docs = handler_docs(function);

    function.attrs.push(parse_quote!(#[allow(dead_code)]));

    StateModel {
        handler,
        variant,
        constructor,
        superstate: arguments.superstate,
        inputs: Vec::new(),
        fields: Vec::new(),
        entry_action: None,
        exit_action: None,
        completion: None,
        docs,
        is_final: true,
        is_async: false,
    }
}

/// Classify the inputs of the action `function`.
///
/// Only an action that a mount attaches has a `submachine` input, so on any
/// other action an input of that name is local storage, which
/// [`check_submachine_input`] reports. Inputs that are not local storage are
/// skipped, since [`check_input_patterns`] and [`check_inputs_by_reference`]
/// report them, and so are inputs named after the exit identifier, which
/// [`check_exit_input`] reports.
fn analyze_action(function: &ImplItemFn, names: &InputNames, attached: bool) -> ActionModel {
    let mut inputs = Vec::new();

    for input in &function.sig.inputs {
        match input {
            FnArg::Receiver(_) => inputs.push(InputKind::Receiver),
            FnArg::Typed(typed) if is_named(typed, &names.context) => {
                inputs.push(InputKind::Context);
            }
            FnArg::Typed(typed) if attached && is_named(typed, &names.submachine) => {
                inputs.push(InputKind::Submachine);
            }
            FnArg::Typed(typed) if is_named(typed, &names.exit) => {}
            FnArg::Typed(typed) => {
                if let Some((name, ty, mutable)) = local_storage_input(typed) {
                    inputs.push(InputKind::LocalStorage {
                        name,
                        ty,
                        mutable,
                        default: None,
                    });
                }
            }
        }
    }

    ActionModel {
        name: function.sig.ident.clone(),
        inputs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Classify the inputs of the completion function `function`.
///
/// A completion function takes the inputs of an entry action of a node that
/// is not a mount: the receiver, the context and local storage. Inputs named
/// after the event or the exit identifier are skipped, since no event and no
/// exit value accompany a completion, and [`check_completion_inputs`] reports
/// them. So are inputs that are not local
/// storage, which [`check_input_patterns`] and [`check_inputs_by_reference`]
/// report, and the `submachine` input is local storage, which
/// [`check_submachine_input`] reports.
fn analyze_completion_function(
    function: &ImplItemFn,
    names: &InputNames,
) -> CompletionFunctionModel {
    let mut inputs = Vec::new();

    for input in &function.sig.inputs {
        match input {
            FnArg::Receiver(_) => inputs.push(InputKind::Receiver),
            FnArg::Typed(typed) if is_named(typed, &names.context) => {
                inputs.push(InputKind::Context);
            }
            FnArg::Typed(typed)
                if is_named(typed, &names.event) || is_named(typed, &names.exit) => {}
            FnArg::Typed(typed) => {
                if let Some((name, ty, mutable)) = local_storage_input(typed) {
                    inputs.push(InputKind::LocalStorage {
                        name,
                        ty,
                        mutable,
                        default: None,
                    });
                }
            }
        }
    }

    CompletionFunctionModel {
        name: function.sig.ident.clone(),
        inputs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Classify the inputs of the exit point handler `function`.
///
/// An exit point handler takes the mounted machine's exit value by value, so the
/// input of the exit identifier is classified by name alone. The `submachine`
/// input is classified whether or not a mount names the exit point handler, since
/// every exit point handler belongs to a mount. Inputs that are neither of these,
/// the receiver nor the context are classified as local storage when they are
/// references and skipped otherwise.
fn analyze_exit_point_handler(function: &ImplItemFn, names: &InputNames) -> ExitPointHandlerModel {
    let mut inputs = Vec::new();

    for input in &function.sig.inputs {
        match input {
            FnArg::Receiver(_) => inputs.push(InputKind::Receiver),
            FnArg::Typed(typed) if is_named(typed, &names.context) => {
                inputs.push(InputKind::Context);
            }
            FnArg::Typed(typed) if is_named(typed, &names.submachine) => {
                inputs.push(InputKind::Submachine);
            }
            FnArg::Typed(typed) if is_named(typed, &names.exit) => {
                inputs.push(InputKind::ExitPoint);
            }
            FnArg::Typed(typed) => {
                if let Some((name, ty, mutable)) = local_storage_input(typed) {
                    inputs.push(InputKind::LocalStorage {
                        name,
                        ty,
                        mutable,
                        default: None,
                    });
                }
            }
        }
    }

    ExitPointHandlerModel {
        name: function.sig.ident.clone(),
        inputs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Classify the inputs of the effect handler `function`.
///
/// Inputs other than the receiver, the context and the effect are skipped, since
/// [`check_effect_handler_inputs`] and [`check_input_patterns`] report them.
fn analyze_effect_handler(function: &ImplItemFn, names: &InputNames) -> EffectHandlerModel {
    let inputs = function
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Receiver(_) => Some(InputKind::Receiver),
            FnArg::Typed(typed) if is_named(typed, &names.context) => Some(InputKind::Context),
            FnArg::Typed(typed) if is_named(typed, &names.effect) => Some(InputKind::Effect),
            FnArg::Typed(_) => None,
        })
        .collect();

    EffectHandlerModel {
        name: function.sig.ident.clone(),
        inputs,
        is_async: function.sig.asyncness.is_some(),
    }
}

/// Classify the inputs of the entry point handler `function`.
///
/// Inputs other than the entry point are skipped, since
/// [`check_entry_point_handler_inputs`] and [`check_input_patterns`] report
/// them.
fn analyze_entry_point_handler(
    function: &ImplItemFn,
    names: &InputNames,
) -> EntryPointHandlerModel {
    let inputs = function
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Typed(typed) if is_named(typed, &names.entry) => Some(InputKind::EntryPoint),
            FnArg::Receiver(_) | FnArg::Typed(_) => None,
        })
        .collect();

    EntryPointHandlerModel {
        name: function.sig.ident.clone(),
        inputs,
    }
}

/// Return the field name, field type and mutability of the local storage input `typed`.
///
/// Returns `None` unless `typed` is a plain identifier bound to a reference.
fn local_storage_input(typed: &PatType) -> Option<(Ident, Type, bool)> {
    let Pat::Ident(pattern) = &*typed.pat else {
        return None;
    };

    let Type::Reference(reference) = &*typed.ty else {
        return None;
    };

    Some((
        pattern.ident.clone(),
        (*reference.elem).clone(),
        reference.mutability.is_some(),
    ))
}

/// Remove the `#[default]` attributes from `attributes`, returning the value of the last.
fn take_default(
    attributes: &mut Vec<Attribute>,
    errors: &mut Option<syn::Error>,
) -> Option<DefaultValue> {
    let mut default = None;

    attributes.retain(|attribute| {
        if !attribute.path().is_ident("default") {
            return true;
        }

        match &attribute.meta {
            Meta::Path(_) => default = Some(DefaultValue::Default),
            Meta::NameValue(name_value) => {
                default = Some(DefaultValue::Expr(name_value.value.clone()));
            }
            Meta::List(list) => push_error(
                errors,
                syn::Error::new_spanned(list, "expected `#[default]` or `#[default = expression]`"),
            ),
        }

        false
    });

    default
}

/// Return the field that the input `input` declares, if it is local storage.
fn input_field(input: &InputKind) -> Option<FieldModel> {
    match input {
        InputKind::LocalStorage {
            name, ty, default, ..
        } => Some(FieldModel {
            name: name.clone(),
            ty: ty.clone(),
            default: default.clone(),
        }),
        InputKind::Receiver
        | InputKind::Event
        | InputKind::Context
        | InputKind::Submachine
        | InputKind::ExitPoint
        | InputKind::Effect
        | InputKind::EntryPoint => None,
    }
}

/// Return whether `typed` is the input called `name`.
fn is_named(typed: &PatType, name: &Ident) -> bool {
    matches!(&*typed.pat, Pat::Ident(pattern) if pattern.ident == *name)
}

/// Return the type behind the reference of the event input `typed`.
///
/// Fails if the event input is not a shared reference.
fn event_referent(typed: &PatType) -> syn::Result<&Type> {
    match &*typed.ty {
        Type::Reference(reference) if reference.mutability.is_none() => Ok(&reference.elem),
        ty => Err(syn::Error::new_spanned(
            ty,
            "the event input must be a shared reference, as in `event: &Event`",
        )),
    }
}

/// Report every link that does not resolve, superstate cycles, states lacking a
/// field that a superstate above them borrows, and superstates with local
/// storage that contain a mount.
fn check_links(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    actions: &[ActionModel],
    errors: &mut Option<syn::Error>,
) {
    check_action_references(states, superstates, mounts, actions, errors);
    check_superstate_references(states, superstates, mounts, errors);
    check_final_state_parents(states, mounts, errors);
    check_superstate_cycles(superstates, mounts, errors);
    check_superstate_fields(states, superstates, errors);
    check_superstate_storage(superstates, mounts, errors);
}

/// A node that other nodes can sit in: its handler name and its own
/// `superstate` link.
type CompositeNode<'model> = (&'model Ident, Option<&'model Ident>);

/// Return the superstates, then the mounts, as composite nodes.
fn composite_nodes<'model>(
    superstates: &'model [SuperstateModel],
    mounts: &'model [MountModel],
) -> Vec<CompositeNode<'model>> {
    superstates
        .iter()
        .map(|superstate| (&superstate.handler, superstate.superstate.as_ref()))
        .chain(
            mounts
                .iter()
                .map(|mount| (&mount.handler, mount.superstate.as_ref())),
        )
        .collect()
}

/// Return the index of the node that the node at `index` links to, if it exists.
fn parent_index(nodes: &[CompositeNode<'_>], index: usize) -> Option<usize> {
    let link = nodes[index].1?;

    nodes.iter().position(|(handler, _)| *handler == link)
}

/// Report every cycle of `superstate` links between superstates and mounts,
/// once per cycle.
///
/// Each node's chain of links is followed until it returns to the node, ends,
/// or reaches a node visited before. A chain visits each node at most once, so
/// the walk ends after at most as many steps as there are nodes. A cycle is
/// reported only from its earliest member, superstates counting before mounts,
/// at that member's link.
fn check_superstate_cycles(
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    errors: &mut Option<syn::Error>,
) {
    let nodes = composite_nodes(superstates, mounts);

    for (start, (_, start_link)) in nodes.iter().enumerate() {
        let mut chain = vec![start];
        let mut current = start;

        while let Some(next) = parent_index(&nodes, current) {
            if next == start {
                let is_earliest = chain.iter().all(|&member| member >= start);

                if is_earliest && let Some(link) = start_link {
                    let names: Vec<String> = chain
                        .iter()
                        .chain([&start])
                        .map(|&member| nodes[member].0.to_string())
                        .collect();

                    push_error(
                        errors,
                        syn::Error::new_spanned(
                            link,
                            format!("superstate cycle detected: {}", names.join(" -> ")),
                        ),
                    );
                }

                break;
            }

            if chain.contains(&next) {
                break;
            }

            chain.push(next);
            current = next;
        }
    }
}

/// Report every field that a superstate borrows and a state below it lacks.
///
/// A superstate borrows its fields from whichever state is active below it, so
/// every state below a superstate, directly or through nested superstates,
/// must declare them. The walk up from a state is bounded by the number of
/// superstates, so a cycle of links does not prevent it from ending.
fn check_superstate_fields(
    states: &[StateModel],
    superstates: &[SuperstateModel],
    errors: &mut Option<syn::Error>,
) {
    for state in states {
        let mut link = state.superstate.as_ref();
        let mut steps = 0;

        while let Some(name) = link
            && steps < superstates.len()
        {
            let Some(superstate) = superstates
                .iter()
                .find(|superstate| superstate.handler == *name)
            else {
                break;
            };

            for field in &superstate.fields {
                if !state.fields.iter().any(|own| own.name == field.name) {
                    push_error(
                        errors,
                        syn::Error::new_spanned(
                            &state.handler,
                            format!(
                                "state `{}` lacks field `{}` required by superstate `{}`",
                                state.handler, field.name, superstate.handler
                            ),
                        ),
                    );
                }
            }

            link = superstate.superstate.as_ref();
            steps += 1;
        }
    }
}

/// Report every superstate with local storage that contains a mount.
///
/// The local storage of a superstate binds by field name to every leaf below
/// it, and the leaves below a mount are states of the mounted machine, which
/// have no such fields. The walk up from a mount passes through any number of
/// superstates and stops at the next mount, whose own walk reports the
/// superstates above it, so each superstate is reported once per outermost
/// mount it contains. The walk is bounded by the number of composite nodes, so
/// a cycle of links does not prevent it from ending.
fn check_superstate_storage(
    superstates: &[SuperstateModel],
    mounts: &[MountModel],
    errors: &mut Option<syn::Error>,
) {
    let limit = superstates.len() + mounts.len();

    for mount in mounts {
        let mut link = mount.superstate.as_ref();
        let mut steps = 0;

        while let Some(name) = link
            && steps < limit
        {
            let Some(superstate) = superstates
                .iter()
                .find(|superstate| superstate.handler == *name)
            else {
                break;
            };

            if !superstate.fields.is_empty() {
                push_error(
                    errors,
                    syn::Error::new_spanned(
                        &superstate.handler,
                        format!(
                            "superstate `{}` has local storage but contains submachine `{}`",
                            superstate.handler, mount.handler
                        ),
                    ),
                );
            }

            link = superstate.superstate.as_ref();
            steps += 1;
        }
    }
}

/// Report the first of `context_inputs` unless the context type is `declared`.
///
/// Without `context = Type` the context is `()`, which no context input
/// declares. One error suffices, since every context input has the same cause.
fn check_context_declared(
    context_inputs: &[PatType],
    declared: bool,
    errors: &mut Option<syn::Error>,
) {
    if declared {
        return;
    }

    if let Some(input) = context_inputs.first() {
        push_error(
            errors,
            syn::Error::new_spanned(
                input,
                "context type must be declared with `context = Type` on `#[state_machine]`",
            ),
        );
    }
}

/// Report the `custom` key of `options` if it is combined with derives.
///
/// The macro does not generate a custom state enum, so it has nothing to
/// derive the traits on.
fn check_custom_with_derives(options: &StateTypeArgs, errors: &mut Option<syn::Error>) {
    if let Some(custom) = &options.custom
        && !options.derives.is_empty()
    {
        push_error(
            errors,
            syn::Error::new_spanned(custom, "can not use `custom` with derives"),
        );
    }
}

/// Record `referent` as the event type, reporting it if it differs from the
/// event type already recorded in `event_type`.
///
/// Types are compared by their tokens with whitespace removed, so two spellings
/// of the same type through different paths count as different types.
fn check_event_type(
    event_type: &mut Option<Type>,
    referent: &Type,
    errors: &mut Option<syn::Error>,
) {
    let tokens = |ty: &Type| -> String {
        ty.to_token_stream()
            .to_string()
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect()
    };

    match event_type {
        None => *event_type = Some(referent.clone()),
        Some(first) if tokens(first) != tokens(referent) => push_error(
            errors,
            syn::Error::new_spanned(referent, "conflicting event types"),
        ),
        Some(_) => {}
    }
}

/// Return the context input of `function`, if it has one.
fn context_input<'a>(function: &'a ImplItemFn, names: &InputNames) -> Option<&'a PatType> {
    function.sig.inputs.iter().find_map(|input| match input {
        FnArg::Typed(typed) if is_named(typed, &names.context) => Some(typed),
        FnArg::Receiver(_) | FnArg::Typed(_) => None,
    })
}

// MARK: Mode

/// The classified items whose `async` declarations make a machine awaitable.
struct AsyncItems<'model> {
    states: &'model [StateModel],
    superstates: &'model [SuperstateModel],
    mounts: &'model [MountModel],
    actions: &'model [ActionModel],
    completion_functions: &'model [CompletionFunctionModel],
    exit_point_handlers: &'model [ExitPointHandlerModel],
    effect_handlers: &'model [EffectHandlerModel],
}

/// Return the mode of a machine with the items `nodes` and the hooks `hooks`
/// of `item`, which is awaitable when `awaitable` is given or any item or hook
/// is `async`.
fn machine_mode(
    awaitable: bool,
    nodes: &AsyncItems<'_>,
    hooks: &HooksModel,
    item: &ItemImpl,
) -> Mode {
    let has_async_item = nodes.states.iter().any(|state| state.is_async)
        || nodes
            .superstates
            .iter()
            .any(|superstate| superstate.is_async)
        || nodes.mounts.iter().any(|mount| mount.is_async)
        || nodes.actions.iter().any(|action| action.is_async)
        || nodes
            .completion_functions
            .iter()
            .any(|completion_function| completion_function.is_async)
        || nodes
            .exit_point_handlers
            .iter()
            .any(|exit_point_handler| exit_point_handler.is_async)
        || nodes
            .effect_handlers
            .iter()
            .any(|effect_handler| effect_handler.is_async);

    let hook_paths = [
        &hooks.before_dispatch,
        &hooks.after_dispatch,
        &hooks.before_transition,
        &hooks.after_transition,
        &hooks.before_completion,
        &hooks.after_completion,
    ];

    let has_async_hook = hook_paths
        .into_iter()
        .flatten()
        .any(|path| is_async_function(item, path));

    if awaitable || has_async_item || has_async_hook {
        Mode::Awaitable
    } else {
        Mode::Blocking
    }
}

/// Return whether `path` names an `async fn` of `item`.
///
/// Only `name` and `Self::name` resolve to a function of `item`. Any other
/// path names a function defined elsewhere, which is not inspected, so a
/// machine whose only `async` hooks are such functions must declare
/// `awaitable`.
fn is_async_function(item: &ItemImpl, path: &Path) -> bool {
    if path.leading_colon.is_some() {
        return false;
    }

    let segments: Vec<&Ident> = path.segments.iter().map(|segment| &segment.ident).collect();

    let name = match segments.as_slice() {
        [name] => *name,
        [first, name] if *first == "Self" => *name,
        _ => return false,
    };

    item.items.iter().any(|impl_item| {
        matches!(
            impl_item,
            ImplItem::Fn(function)
                if function.sig.ident == *name && function.sig.asyncness.is_some()
        )
    })
}

// MARK: Names

/// Return the PascalCase form of a snake_case `ident`, as in `door_open` to `DoorOpen`.
pub(crate) fn pascal_case(ident: &Ident) -> Ident {
    let mut name = String::new();

    for word in ident.unraw().to_string().split('_') {
        let mut characters = word.chars();

        if let Some(first) = characters.next() {
            name.extend(first.to_uppercase());
            name.push_str(characters.as_str());
        }
    }

    Ident::new(&name, ident.span())
}

/// Return the snake_case form of a PascalCase `ident`, as in `DoorOpen` to `door_open`.
pub(crate) fn snake_case(ident: &Ident) -> Ident {
    let mut name = String::new();

    for character in ident.unraw().to_string().chars() {
        if character.is_uppercase() && !name.is_empty() {
            name.push('_');
        }

        name.extend(character.to_lowercase());
    }

    Ident::new(&name, ident.span())
}

// MARK: Tests

#[cfg(test)]
mod tests;
