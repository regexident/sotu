//! Resolve every name, type and call the generated code needs.

use std::collections::HashSet;

use proc_macro2::Span;
use quote::format_ident;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, GenericParam, Generics, Ident, ItemImpl, Lifetime, Path, Token, Type,
    Visibility, WhereClause, WherePredicate, parse_quote,
};

use crate::analyze::{
    ActionModel, CompletionFunctionModel, DefaultValue, EffectHandlerModel, FieldModel, HooksModel,
    InitialSource, InputKind, Mode, Model, MountModel, StateModel, SuperstateModel,
};

// MARK: Intermediate Representation

/// Everything [`generate`](crate::codegen::generate) emits.
pub(crate) struct Ir {
    /// Whether the machine implements the blocking or the awaitable traits.
    pub(crate) mode: Mode,
    /// The impl block with the attributes of `sotu` removed.
    pub(crate) item: ItemImpl,
    /// The generated state enum, or `None` if the user defines it.
    pub(crate) state_enum: Option<StateEnumIr>,
    /// The associated types and `initial` of the machine traits.
    pub(crate) machine: MachineIr,
    /// The implementation of the `State` trait of the machine's mode.
    pub(crate) dispatch: DispatchIr,
    /// The generated superstate enum, if the machine has superstates or mounts.
    pub(crate) superstate: Option<SuperstateIr>,
    /// The mounted submachines in declaration order.
    pub(crate) mounts: Vec<MountIr>,
    /// The hidden types that carry the effects of the transitions of the
    /// machine, or `None` if it has no mounts and `()` serves as its mount
    /// set.
    pub(crate) exit_records: Option<ExitRecordIr>,
}

/// The hidden types that carry the effects of the transitions of a machine with
/// mounts.
pub(crate) struct ExitRecordIr {
    /// The visibility of the types, which is that of the state enum.
    pub(crate) visibility: Visibility,
    /// The names of the types.
    pub(crate) names: ExitRecordNames,
}

/// The names of the types that carry the effects of the transitions of a
/// machine.
pub(crate) struct ExitRecordNames {
    /// The mount set, which implements `sotu::private::Mounts`.
    pub(crate) mounts: Ident,
    /// The record of one transition.
    pub(crate) exits: Ident,
    /// The enum of the records of the mounted machines.
    pub(crate) inner_exits: Ident,
    /// The record of the entry effects that a target carries.
    pub(crate) entries: Ident,
}

/// A submachine mounted as a composite node.
///
/// The mount adds a variant holding the child's state to the state enum, and a
/// variant holding a `sotu::SubmachineNode` to the superstate enum, which stands for the mount node itself or for a superstate of the
/// child below it.
pub(crate) struct MountIr {
    /// The doc comments copied from the mount handler.
    pub(crate) docs: Vec<Attribute>,
    /// The name of the variants.
    pub(crate) variant: Ident,
    /// The name of the constructors.
    pub(crate) constructor: Ident,
    /// The type of the mounted machine.
    pub(crate) machine: Type,
    /// The field of the shared storage that holds the mounted machine.
    pub(crate) field: Ident,
    /// The function that creates the mounted machine, or `None` to create it
    /// with `Default`.
    pub(crate) factory: Option<Path>,
    /// The function that builds the child's context from the parent's for each
    /// call into the child, or `None` to pass the parent's context through.
    pub(crate) context: Option<Path>,
    /// The type of the state variant's value, the child's state type.
    pub(crate) state_type: Type,
    /// The type of the superstate variant's value, a `SubmachineNode` over the
    /// child's superstate type.
    pub(crate) superstate_type: Type,
    /// The call to the mount handler.
    pub(crate) handler: CallIr,
    /// Whether the mount handler takes the `submachine` input.
    pub(crate) takes_submachine: bool,
    /// The action to run after the instance is created, before the child's
    /// entry actions.
    pub(crate) entry_action: Option<MountActionIr>,
    /// The action to run after the child's exit actions, before the instance
    /// is released.
    pub(crate) exit_action: Option<MountActionIr>,
    /// The exit point handler that answers an exit of the child with an outcome of
    /// the parent, or `None` if the child can not exit.
    pub(crate) exit_point_handler: Option<MountActionIr>,
    /// The hidden associated function of the shared storage that projects a
    /// parent event into the child's event type for the duration of a visit.
    pub(crate) projection: Ident,
    /// The hidden associated function of the shared storage that projects a
    /// parent event for a visit that awaits the child, which only an
    /// awaitable parent generates.
    pub(crate) awaited_projection: Ident,
    /// The node enclosing the mount node, or `None` for a top-level mount.
    pub(crate) parent: Option<ParentIr>,
    /// The depth of the mount node, counting itself, where a top-level mount
    /// has depth `1`.
    pub(crate) depth: usize,
    /// The hidden type that implements `sotu::private::Mount` for the mount.
    pub(crate) boundary: Ident,
    /// The index of the mount in declaration order, which is its position in the
    /// mount list.
    pub(crate) position: usize,
    /// The visibility of the boundary type, which is that of the state enum.
    pub(crate) visibility: Visibility,
}

/// A call of an action or exit point handler attached to a mount.
pub(crate) struct MountActionIr {
    /// The call to the action or exit point handler.
    pub(crate) call: CallIr,
    /// Whether the action or exit point handler takes the `submachine` input.
    pub(crate) takes_submachine: bool,
}

/// The generated state enum and its constructors.
pub(crate) struct StateEnumIr {
    /// The type of the enum.
    pub(crate) ty: NodeTypeIr,
    /// The visibility of the enum and its constructors.
    pub(crate) visibility: Visibility,
    /// The traits to derive on the enum.
    pub(crate) derives: Vec<Path>,
    /// The variants in declaration order.
    pub(crate) variants: Vec<VariantIr>,
}

/// A variant of the state enum.
pub(crate) struct VariantIr {
    /// The doc comments copied from the handler.
    pub(crate) docs: Vec<Attribute>,
    /// The name of the variant.
    pub(crate) name: Ident,
    /// The name of the constructor.
    pub(crate) constructor: Ident,
    /// The local storage fields in declaration order.
    pub(crate) fields: Vec<FieldIr>,
}

/// A local storage field of a variant.
pub(crate) struct FieldIr {
    /// The name of the field.
    pub(crate) name: Ident,
    /// The type of the field.
    pub(crate) ty: Type,
    /// The value the constructor assigns, or `None` if the field is a constructor parameter.
    pub(crate) default: Option<Expr>,
}

/// The items of the `Machine`, `IntoStateMachine` and `Submachine` impls.
pub(crate) struct MachineIr {
    /// The type implementing the traits.
    pub(crate) shared_storage: Type,
    /// The generics of the impl block, which the context type may use.
    pub(crate) generics: Generics,
    /// The event type of the machine.
    pub(crate) event_type: Type,
    /// The context type of the machine, which may use the lifetimes `'ctx` and `'data`.
    pub(crate) context_type: Type,
    /// The type of the exit points of the machine.
    pub(crate) exit_point_type: Type,
    /// Whether the machine declares its exit type, which otherwise is
    /// `Infallible` and lets the machine be mounted without an exit point handler.
    pub(crate) declares_exit_point: bool,
    /// The effect type of the machine, which is `()` without `effect = Type`.
    pub(crate) effect_type: Type,
    /// The call to the effect handler inside `call_effect`, or `None` if the
    /// machine declares no effects.
    pub(crate) effect_handler: Option<CallIr>,
    /// The entry point type of the machine, which is `Infallible` without
    /// `entry_point = Type`.
    pub(crate) entry_point_type: Type,
    /// The call to the entry point handler inside `__enter`, or `None` if the
    /// machine declares no entry points.
    pub(crate) entry_point_handler: Option<CallIr>,
    /// The type of the state enum.
    pub(crate) state: NodeTypeIr,
    /// The superstate enum, or `None` if the associated type is `()`.
    pub(crate) superstate: Option<NodeTypeIr>,
    /// The initial transition of the machine.
    pub(crate) initial: InitialSource,
    /// The hook functions, which only `IntoStateMachine` declares.
    pub(crate) hooks: HooksModel,
}

/// The implementation of the `State` trait of the machine's mode.
pub(crate) struct DispatchIr {
    /// The type the handlers belong to.
    pub(crate) shared_storage: Type,
    /// The generics of the impl block.
    pub(crate) generics: Generics,
    /// The event type of the machine.
    pub(crate) event_type: Type,
    /// The context type of the machine.
    pub(crate) context_type: Type,
    /// The type of the state enum.
    pub(crate) state: NodeTypeIr,
    /// The name of the shared storage parameter, underscored when unused.
    pub(crate) shared_storage_parameter: Ident,
    /// The name of the event parameter, underscored when unused.
    pub(crate) event_parameter: Ident,
    /// The name of the context parameter, underscored when unused.
    pub(crate) context_parameter: Ident,
    /// One match arm per variant of a state with a handler, in declaration order.
    pub(crate) arms: Vec<ArmIr>,
    /// The variants of the final states, in declaration order, which have no
    /// handler and defer every event to their parent.
    pub(crate) final_variants: Vec<Ident>,
    /// The body of `call_entry_action`, if any state has an entry action.
    pub(crate) entry_actions: Option<ActionDispatchIr>,
    /// The body of `call_exit_action`, if any state has an exit action.
    pub(crate) exit_actions: Option<ActionDispatchIr>,
    /// The body of `call_completion`, if any state names a completion function.
    pub(crate) completions: Option<ActionDispatchIr>,
    /// The body of `superstate`, if the machine has superstates.
    pub(crate) parents: Option<ParentDispatchIr>,
}

/// The name of a node enum and the parameters it declares.
///
/// An enum declares only the parameters of the impl block that its fields
/// mention, because an unused parameter is a compile error. The superstate enum
/// declares `'sub` first when any of its variants borrows a field.
#[derive(Clone)]
pub(crate) struct NodeTypeIr {
    /// The name of the enum.
    pub(crate) name: Ident,
    /// The parameters of the enum with their bounds, and the where-predicates
    /// that mention only those parameters.
    pub(crate) generics: Generics,
}

/// The generated superstate enum and the implementation of the `Superstate`
/// trait of the machine's mode.
pub(crate) struct SuperstateIr {
    /// The type of the enum.
    pub(crate) ty: NodeTypeIr,
    /// The visibility of the enum and its `initial` constructors.
    pub(crate) visibility: Visibility,
    /// The traits to derive on the enum.
    pub(crate) derives: Vec<Path>,
    /// The variants in declaration order.
    pub(crate) variants: Vec<SuperstateVariantIr>,
    /// The type the handlers belong to.
    pub(crate) shared_storage: Type,
    /// The generics of the impl block.
    pub(crate) generics: Generics,
    /// The event type of the machine.
    pub(crate) event_type: Type,
    /// The context type of the machine.
    pub(crate) context_type: Type,
    /// The type of the state enum.
    pub(crate) state: NodeTypeIr,
    /// The parameters and bounds of the impl block that the superstate enum does
    /// not declare, which the `initial` constructors declare themselves.
    pub(crate) constructor_generics: Generics,
    /// The name of the shared storage parameter, underscored when unused.
    pub(crate) shared_storage_parameter: Ident,
    /// The name of the event parameter, underscored when unused.
    pub(crate) event_parameter: Ident,
    /// The name of the context parameter, underscored when unused.
    pub(crate) context_parameter: Ident,
    /// One match arm per variant, in declaration order.
    pub(crate) arms: Vec<ArmIr>,
    /// The body of `call_entry_action`, if any superstate has an entry action.
    pub(crate) entry_actions: Option<ActionDispatchIr>,
    /// The body of `call_exit_action`, if any superstate has an exit action.
    pub(crate) exit_actions: Option<ActionDispatchIr>,
    /// The body of `call_completion`, if any superstate names a completion
    /// function.
    pub(crate) completions: Option<ActionDispatchIr>,
    /// The body of `superstate`.
    pub(crate) parents: ParentDispatchIr,
    /// The body of a function that consumes a superstate and returns its
    /// parent, which takes the fields that the parent borrows over from the
    /// consumed superstate instead of reborrowing them.
    pub(crate) consuming_parents: ParentDispatchIr,
}

/// A variant of the superstate enum.
pub(crate) struct SuperstateVariantIr {
    /// The doc comments copied from the handler.
    pub(crate) docs: Vec<Attribute>,
    /// The name of the variant.
    pub(crate) name: Ident,
    /// The name of the `initial` constructor.
    pub(crate) constructor: Ident,
    /// The initial transition of the superstate, if it has one.
    pub(crate) initial: Option<InitialSource>,
    /// The borrowed fields in declaration order.
    pub(crate) fields: Vec<FieldIr>,
    /// The variants of the state enum whose states lie inside the superstate:
    /// those of its states, then those of the mounts inside it.
    pub(crate) state_variants: Vec<Ident>,
    /// The depth of the superstate, counting itself, where a top-level
    /// superstate has depth `1`.
    pub(crate) depth: usize,
}

/// A match arm that calls one handler.
pub(crate) struct ArmIr {
    /// The pattern the arm matches.
    pub(crate) pattern: PatternIr,
    /// The call to the handler.
    pub(crate) call: CallIr,
}

/// The method that runs the entry or exit action or the completion function
/// of the active node.
pub(crate) struct ActionDispatchIr {
    /// The name of the shared storage parameter, underscored when unused.
    pub(crate) shared_storage_parameter: Ident,
    /// The name of the context parameter, underscored when unused.
    pub(crate) context_parameter: Ident,
    /// One match arm per variant, in declaration order.
    pub(crate) arms: Vec<ActionArmIr>,
}

/// A match arm that runs the action or completion function of one node, if it
/// has one.
pub(crate) struct ActionArmIr {
    /// The pattern the arm matches.
    pub(crate) pattern: PatternIr,
    /// The call to the action or completion function.
    pub(crate) call: Option<CallIr>,
}

/// The method that builds the superstate enclosing a node.
pub(crate) struct ParentDispatchIr {
    /// The type of the superstate enum.
    pub(crate) superstate: NodeTypeIr,
    /// One match arm per variant, in declaration order.
    pub(crate) arms: Vec<ParentArmIr>,
}

/// A match arm that builds the parent of one node.
pub(crate) struct ParentArmIr {
    /// The pattern the arm matches, binding the fields the parent borrows.
    pub(crate) pattern: PatternIr,
    /// The parent, or `None` for a top-level node.
    pub(crate) parent: Option<ParentIr>,
}

/// A superstate built from the fields of its child.
pub(crate) struct ParentIr {
    /// The variant of the superstate enum.
    pub(crate) variant: Ident,
    /// The fields of the variant.
    pub(crate) fields: Vec<ParentFieldIr>,
    /// Whether the parent is a mount node, whose variant holds
    /// `SubmachineNode::Mount` instead of fields.
    pub(crate) is_mount: bool,
}

/// A borrowed field of a parent.
pub(crate) struct ParentFieldIr {
    /// The name of the field.
    pub(crate) name: Ident,
    /// The value of the field, or `None` if the binding of the same name is the value.
    pub(crate) value: Option<Expr>,
}

/// The pattern of one variant, binding only the fields a call takes.
///
/// Binding the others would leave them unused in the generated code.
pub(crate) struct PatternIr {
    /// The variant the pattern matches.
    pub(crate) variant: Ident,
    /// The fields the pattern binds, in the order the callee declares them.
    pub(crate) bindings: Vec<Ident>,
    /// Whether the pattern skips any field of the variant.
    pub(crate) has_rest: bool,
}

/// A call to a function of the impl block.
pub(crate) struct CallIr {
    /// The function to call.
    pub(crate) function: Ident,
    /// The arguments of the call, in the order the function declares its inputs.
    pub(crate) arguments: Vec<Ident>,
    /// Whether the function is an `async fn`, whose future the call awaits.
    pub(crate) is_async: bool,
}

/// A node that other nodes link to with `superstate = handler`.
#[derive(Clone, Copy)]
enum ParentNode<'model> {
    /// A `#[superstate]` handler.
    Superstate(&'model SuperstateModel),
    /// A `#[submachine]` handler, whose mount node has no fields.
    Mount(&'model MountModel),
}

/// The parts of a state or superstate that action dispatch reads, where
/// `action` names the action or completion function of the node.
struct ActionNode<'model> {
    variant: &'model Ident,
    fields: &'model [FieldModel],
    action: Option<&'model Ident>,
}

// MARK: Lowering

const SHARED_STORAGE: &str = "shared_storage";
const EVENT: &str = "event";
const CONTEXT: &str = "context";
const SUBMACHINE: &str = "submachine";
const EXIT_POINT: &str = "exit_point";
const EFFECT: &str = "effect";
const ENTRY_POINT: &str = "entry_point";

/// Resolve `model` into the [`Ir`] that code generation reads.
pub(crate) fn lower(model: &Model) -> Ir {
    let state = NodeTypeIr {
        name: model.state_type.name.clone(),
        generics: state_generics(model),
    };

    let superstate_type = lower_superstate_type(model);

    Ir {
        mode: model.mode,
        item: model.item.clone(),
        state_enum: (!model.state_type.custom).then(|| StateEnumIr {
            ty: state.clone(),
            visibility: model.visibility.clone(),
            derives: model.state_type.derives.clone(),
            variants: model.states.iter().map(lower_variant).collect(),
        }),
        machine: MachineIr {
            shared_storage: model.shared_storage.clone(),
            generics: model.generics.clone(),
            event_type: model.event_type.clone(),
            context_type: model.context_type.clone(),
            exit_point_type: model.exit_point_type.clone(),
            declares_exit_point: model.declares_exit_point,
            effect_type: model
                .effect_type
                .clone()
                .unwrap_or_else(|| parse_quote!(())),
            effect_handler: model.effect_handler.as_ref().map(lower_effect_handler),
            entry_point_type: model
                .entry_point_type
                .clone()
                .unwrap_or_else(|| parse_quote!(::core::convert::Infallible)),
            entry_point_handler: model
                .entry_point_handler
                .as_ref()
                .map(|handler| lower_call(&handler.name, &handler.inputs, false)),
            state: state.clone(),
            superstate: superstate_type.clone(),
            initial: model.initial.clone(),
            hooks: model.hooks.clone(),
        },
        dispatch: DispatchIr {
            shared_storage: model.shared_storage.clone(),
            generics: model.generics.clone(),
            event_type: model.event_type.clone(),
            context_type: model.context_type.clone(),
            state: state.clone(),
            shared_storage_parameter: handler_parameter(
                model,
                &InputKind::Receiver,
                SHARED_STORAGE,
            ),
            event_parameter: handler_parameter(model, &InputKind::Event, EVENT),
            context_parameter: handler_parameter(model, &InputKind::Context, CONTEXT),
            arms: model
                .states
                .iter()
                .filter(|state| !state.is_final)
                .map(|state| {
                    lower_arm(
                        &state.variant,
                        &state.fields,
                        &state.handler,
                        &state.inputs,
                        state.is_async,
                    )
                })
                .collect(),
            final_variants: model
                .states
                .iter()
                .filter(|state| state.is_final)
                .map(|state| state.variant.clone())
                .collect(),
            entry_actions: lower_state_actions(model, |state| state.entry_action.as_ref()),
            exit_actions: lower_state_actions(model, |state| state.exit_action.as_ref()),
            completions: lower_state_completions(model),
            parents: superstate_type
                .clone()
                .map(|superstate| lower_state_parents(model, superstate)),
        },
        superstate: superstate_type.map(|ty| lower_superstate(model, ty, state)),
        mounts: model
            .mounts
            .iter()
            .enumerate()
            .map(|(position, mount)| lower_mount(model, mount, position))
            .collect(),
        exit_records: (!model.mounts.is_empty()).then(|| ExitRecordIr {
            visibility: model.visibility.clone(),
            names: ExitRecordNames::of(&model.shared_storage),
        }),
    }
}

// MARK: Exit Records

impl ExitRecordNames {
    /// Derive the names from the last path segment of `shared_storage`, so
    /// machines whose storage types differ in that segment can share a module.
    pub(crate) fn of(shared_storage: &Type) -> Self {
        let name = machine_name(shared_storage);

        Self {
            mounts: format_ident!("__{name}Mounts"),
            exits: format_ident!("__{name}Exits"),
            inner_exits: format_ident!("__{name}InnerExits"),
            entries: format_ident!("__{name}Entries"),
        }
    }
}

/// Return the last path segment of `shared_storage`, which the names of the
/// hidden types of a machine derive from.
pub(crate) fn machine_name(shared_storage: &Type) -> Ident {
    let mut ty = shared_storage;

    // A type that `macro_rules!` passes through arrives wrapped in an
    // invisible group.
    loop {
        match ty {
            Type::Group(group) => ty = &group.elem,
            Type::Paren(parenthesized) => ty = &parenthesized.elem,
            _ => break,
        }
    }

    let segment = match ty {
        Type::Path(path) => path.path.segments.last(),
        _ => None,
    };

    // A shared storage without a path still gets names, so that rustc
    // reports whatever it rejects about the type itself.
    segment.map_or_else(
        || Ident::new("Machine", Span::call_site()),
        |segment| segment.ident.clone(),
    )
}

// MARK: Mounts

fn lower_mount(model: &Model, mount: &MountModel, position: usize) -> MountIr {
    let parent = find_parent(model, mount.superstate.as_ref());
    let machine_name = machine_name(&model.shared_storage);
    let variant = &mount.variant;

    MountIr {
        docs: mount.docs.clone(),
        variant: mount.variant.clone(),
        constructor: mount.constructor.clone(),
        machine: mount.machine.clone(),
        field: mount.field.clone(),
        factory: mount.factory.clone(),
        context: mount.context.clone(),
        state_type: mount_state_type(mount),
        superstate_type: mount_superstate_type(mount),
        handler: lower_call(&mount.handler, &mount.inputs, mount.is_async),
        takes_submachine: mount.inputs.contains(&InputKind::Submachine),
        entry_action: lower_mount_action(&model.actions, mount.entry_action.as_ref()),
        exit_action: lower_mount_action(&model.actions, mount.exit_action.as_ref()),
        exit_point_handler: lower_exit_point_handler(model, mount.exit_point_handler.as_ref()),
        projection: format_ident!("__project_into_{}", mount.constructor),
        awaited_projection: format_ident!("__project_awaited_into_{}", mount.constructor),
        parent: parent.map(|parent| lower_parent(parent, |_| None)),
        depth: node_depth(model, mount.superstate.as_ref()),
        boundary: format_ident!("__{machine_name}Mount{variant}"),
        position,
        visibility: model.visibility.clone(),
    }
}

/// Lower the call of the action that `name` names among `actions`, or `None`
/// without a name.
fn lower_mount_action(actions: &[ActionModel], name: Option<&Ident>) -> Option<MountActionIr> {
    let name = name?;
    let action = actions.iter().find(|action| action.name == *name)?;

    Some(MountActionIr {
        call: lower_call(&action.name, &action.inputs, action.is_async),
        takes_submachine: action.inputs.contains(&InputKind::Submachine),
    })
}

/// Lower the call of the exit point handler that `name` names, or `None` without a
/// name.
fn lower_exit_point_handler(model: &Model, name: Option<&Ident>) -> Option<MountActionIr> {
    let name = name?;

    let exit_point_handler = model
        .exit_point_handlers
        .iter()
        .find(|exit_point_handler| exit_point_handler.name == *name)?;

    Some(MountActionIr {
        call: lower_call(
            &exit_point_handler.name,
            &exit_point_handler.inputs,
            exit_point_handler.is_async,
        ),
        takes_submachine: exit_point_handler.inputs.contains(&InputKind::Submachine),
    })
}

/// Return the child's state type, which the mount's state variant holds.
fn mount_state_type(mount: &MountModel) -> Type {
    let machine = &mount.machine;

    parse_quote!(<#machine as ::sotu::Machine>::State)
}

/// Return the type the mount's superstate variant holds: the mount node itself
/// or a superstate of the child borrowing from the child's active state for
/// `'sub`.
fn mount_superstate_type(mount: &MountModel) -> Type {
    let machine = &mount.machine;

    parse_quote!(::sotu::SubmachineNode<::sotu::private::SubmachineSuperstate<'sub, #machine>>)
}

fn lower_variant(state: &StateModel) -> VariantIr {
    VariantIr {
        docs: state.docs.clone(),
        name: state.variant.clone(),
        constructor: state.constructor.clone(),
        fields: state.fields.iter().map(lower_field).collect(),
    }
}

fn lower_field(field: &FieldModel) -> FieldIr {
    let default = field.default.as_ref().map(|default| match default {
        DefaultValue::Default => parse_quote!(::core::default::Default::default()),
        DefaultValue::Expr(expression) => expression.clone(),
    });

    FieldIr {
        name: field.name.clone(),
        ty: field.ty.clone(),
        default,
    }
}

fn lower_arm(
    variant: &Ident,
    fields: &[FieldModel],
    handler: &Ident,
    inputs: &[InputKind],
    is_async: bool,
) -> ArmIr {
    ArmIr {
        pattern: lower_pattern(variant, fields, inputs),
        call: lower_call(handler, inputs, is_async),
    }
}

// MARK: Generics

/// The names a syntax tree mentions that may refer to generic parameters.
#[derive(Default)]
struct Mentions {
    /// The identifiers of the lifetimes, such as `a` for `'a`.
    lifetimes: HashSet<Ident>,
    /// The first segments of relative paths, which name type and const
    /// parameters, as in `T`, `T::Item` or `N`.
    paths: HashSet<Ident>,
}

impl Mentions {
    /// Collect the names that `visit` reaches.
    fn collect(visit: impl FnOnce(&mut Self)) -> Self {
        let mut mentions = Self::default();

        visit(&mut mentions);

        mentions
    }

    /// Collect the names that the parameters of `generics` declare.
    fn declared_by(generics: &Generics) -> Self {
        Self::collect(|mentions| {
            for parameter in &generics.params {
                match parameter {
                    GenericParam::Lifetime(lifetime) => {
                        mentions.lifetimes.insert(lifetime.lifetime.ident.clone());
                    }
                    GenericParam::Type(ty) => {
                        mentions.paths.insert(ty.ident.clone());
                    }
                    GenericParam::Const(constant) => {
                        mentions.paths.insert(constant.ident.clone());
                    }
                }
            }
        })
    }

    /// Return whether `parameter` is among the mentioned names.
    fn contains(&self, parameter: &GenericParam) -> bool {
        match parameter {
            GenericParam::Lifetime(lifetime) => self.lifetimes.contains(&lifetime.lifetime.ident),
            GenericParam::Type(ty) => self.paths.contains(&ty.ident),
            GenericParam::Const(constant) => self.paths.contains(&constant.ident),
        }
    }
}

impl<'ast> Visit<'ast> for Mentions {
    fn visit_lifetime(&mut self, lifetime: &'ast Lifetime) {
        self.lifetimes.insert(lifetime.ident.clone());
    }

    fn visit_path(&mut self, path: &'ast Path) {
        if path.leading_colon.is_none()
            && let Some(first) = path.segments.first()
        {
            self.paths.insert(first.ident.clone());
        }

        visit::visit_path(self, path);
    }
}

/// Return the parameters of the impl block that the fields of the states and
/// the child states of the mounts mention.
fn state_generics(model: &Model) -> Generics {
    let fields = model.states.iter().flat_map(|state| &state.fields);
    let mounts: Vec<Type> = model.mounts.iter().map(mount_state_type).collect();

    select_generics(
        &model.generics,
        fields.map(|field| &field.ty).chain(&mounts),
    )
}

/// Return `'sub` and the parameters of the impl block that the fields of the
/// superstates and the child superstates of the mounts mention.
///
/// Every borrowed field and every mount mentions `'sub`, so the enum declares
/// it exactly when a variant borrows a field or holds a mount, and declares it
/// first, ahead of the parameters of the impl block.
fn superstate_generics(model: &Model) -> Generics {
    let mut candidates = model.generics.clone();

    candidates.params.insert(0, parse_quote!('sub));

    let fields = model
        .superstates
        .iter()
        .flat_map(|superstate| &superstate.fields);

    let mounts: Vec<Type> = model.mounts.iter().map(mount_superstate_type).collect();

    select_generics(&candidates, fields.map(|field| &field.ty).chain(&mounts))
}

/// Return the parameters of `candidates` that `types` mention, in declaration
/// order.
///
/// A bound or where-predicate is kept when every candidate it mentions is
/// selected, because it would otherwise name a parameter that the generated
/// type does not declare.
fn select_generics<'ty>(candidates: &Generics, types: impl Iterator<Item = &'ty Type>) -> Generics {
    let used = Mentions::collect(|mentions| {
        for ty in types {
            mentions.visit_type(ty);
        }
    });

    let is_declared = |mentions: &Mentions| {
        candidates
            .params
            .iter()
            .all(|parameter| !mentions.contains(parameter) || used.contains(parameter))
    };

    let params = candidates
        .params
        .iter()
        .filter(|parameter| used.contains(parameter))
        .map(|parameter| retain_bounds(parameter, is_declared))
        .collect();

    let predicates: Punctuated<WherePredicate, Token![,]> = candidates
        .where_clause
        .iter()
        .flat_map(|where_clause| &where_clause.predicates)
        .filter(|predicate| {
            is_declared(&Mentions::collect(|mentions| {
                mentions.visit_where_predicate(predicate);
            }))
        })
        .cloned()
        .collect();

    Generics {
        params,
        where_clause: where_predicates(predicates),
        ..Generics::default()
    }
}

/// Return `parameter` with only the bounds for which `is_declared` holds.
fn retain_bounds(
    parameter: &GenericParam,
    is_declared: impl Fn(&Mentions) -> bool,
) -> GenericParam {
    let mut parameter = parameter.clone();

    match &mut parameter {
        GenericParam::Lifetime(lifetime) => {
            lifetime.bounds = lifetime
                .bounds
                .iter()
                .filter(|bound| {
                    is_declared(&Mentions::collect(|mentions| {
                        mentions.visit_lifetime(bound);
                    }))
                })
                .cloned()
                .collect();
        }
        GenericParam::Type(ty) => {
            ty.bounds = ty
                .bounds
                .iter()
                .filter(|bound| {
                    is_declared(&Mentions::collect(|mentions| {
                        mentions.visit_type_param_bound(bound);
                    }))
                })
                .cloned()
                .collect();
        }
        GenericParam::Const(_) => {}
    }

    parameter
}

/// Return the parameters of the impl block that the superstate enum does not
/// declare, with the where-predicates that mention them and the bounds that the
/// superstate enum drops from its own parameters.
///
/// The `initial` constructors of the superstate enum return a target of the
/// machine, which is well-formed only under every parameter and bound of the
/// impl block. Their impl block can only declare the parameters of the
/// superstate enum, so each constructor declares the rest itself.
fn constructor_generics(machine: &Generics, superstate: &Generics) -> Generics {
    let outer = Mentions::declared_by(superstate);

    let params: Punctuated<GenericParam, Token![,]> = machine
        .params
        .iter()
        .filter(|parameter| !outer.contains(parameter))
        .cloned()
        .collect();

    let mut predicates: Punctuated<WherePredicate, Token![,]> = machine
        .where_clause
        .iter()
        .flat_map(|where_clause| &where_clause.predicates)
        .filter(|predicate| {
            let mentions = Mentions::collect(|mentions| {
                mentions.visit_where_predicate(predicate);
            });

            params.iter().any(|parameter| mentions.contains(parameter))
        })
        .cloned()
        .collect();

    predicates.extend(
        machine
            .params
            .iter()
            .filter_map(|parameter| dropped_bounds(parameter, superstate)),
    );

    Generics {
        params,
        where_clause: where_predicates(predicates),
        ..Generics::default()
    }
}

/// Return the bounds of `parameter` that its declaration in `generics` lacks, as
/// a where-predicate, or `None` if `generics` lacks no bound or does not declare
/// the parameter.
fn dropped_bounds(parameter: &GenericParam, generics: &Generics) -> Option<WherePredicate> {
    generics
        .params
        .iter()
        .find_map(|declared| match (parameter, declared) {
            (GenericParam::Type(all), GenericParam::Type(kept)) if all.ident == kept.ident => {
                let name = &all.ident;
                let dropped: Vec<_> = all
                    .bounds
                    .iter()
                    .filter(|bound| !kept.bounds.iter().any(|other| other == *bound))
                    .collect();

                (!dropped.is_empty()).then(|| parse_quote!(#name: #(#dropped)+*))
            }
            (GenericParam::Lifetime(all), GenericParam::Lifetime(kept))
                if all.lifetime == kept.lifetime =>
            {
                let name = &all.lifetime;
                let dropped: Vec<_> = all
                    .bounds
                    .iter()
                    .filter(|bound| !kept.bounds.iter().any(|other| other == *bound))
                    .collect();

                (!dropped.is_empty()).then(|| parse_quote!(#name: #(#dropped)+*))
            }
            _ => None,
        })
}

/// Return a where-clause of `predicates`, or `None` without predicates.
fn where_predicates(predicates: Punctuated<WherePredicate, Token![,]>) -> Option<WhereClause> {
    (!predicates.is_empty()).then(|| WhereClause {
        where_token: <Token![where]>::default(),
        predicates,
    })
}

// MARK: Superstates

/// Return the type of the superstate enum, or `None` if the machine has neither
/// superstates nor mounts.
fn lower_superstate_type(model: &Model) -> Option<NodeTypeIr> {
    if model.superstates.is_empty() && model.mounts.is_empty() {
        return None;
    }

    Some(NodeTypeIr {
        name: model.superstate_type.name.clone(),
        generics: superstate_generics(model),
    })
}

fn lower_superstate(model: &Model, ty: NodeTypeIr, state: NodeTypeIr) -> SuperstateIr {
    // A mount handler's `submachine` input is borrowed from the shared storage.
    let takes = |input: &InputKind| {
        let mount_takes = |mount: &MountModel| {
            mount.inputs.contains(input)
                || (*input == InputKind::Receiver && mount.inputs.contains(&InputKind::Submachine))
        };

        model
            .superstates
            .iter()
            .any(|superstate| superstate.inputs.contains(input))
            || model.mounts.iter().any(mount_takes)
    };

    SuperstateIr {
        visibility: model.visibility.clone(),
        derives: model.superstate_type.derives.clone(),
        variants: model
            .superstates
            .iter()
            .map(|superstate| lower_superstate_variant(model, superstate))
            .collect(),
        shared_storage: model.shared_storage.clone(),
        generics: model.generics.clone(),
        event_type: model.event_type.clone(),
        context_type: model.context_type.clone(),
        constructor_generics: constructor_generics(&model.generics, &ty.generics),
        state,
        shared_storage_parameter: parameter(SHARED_STORAGE, takes(&InputKind::Receiver)),
        event_parameter: parameter(EVENT, takes(&InputKind::Event)),
        context_parameter: parameter(CONTEXT, takes(&InputKind::Context)),
        arms: model
            .superstates
            .iter()
            .map(|superstate| {
                lower_arm(
                    &superstate.variant,
                    &superstate.fields,
                    &superstate.handler,
                    &superstate.inputs,
                    superstate.is_async,
                )
            })
            .collect(),
        entry_actions: lower_superstate_actions(model, |superstate| {
            superstate.entry_action.as_ref()
        }),
        exit_actions: lower_superstate_actions(model, |superstate| superstate.exit_action.as_ref()),
        completions: lower_superstate_completions(model),
        parents: lower_superstate_parents(model, ty.clone(), |field| {
            (model.mode == Mode::Blocking).then(|| reborrow(field))
        }),
        consuming_parents: lower_superstate_parents(model, ty.clone(), |_| None),
        ty,
    }
}

fn lower_superstate_variant(model: &Model, superstate: &SuperstateModel) -> SuperstateVariantIr {
    SuperstateVariantIr {
        depth: node_depth(model, superstate.superstate.as_ref()),
        docs: superstate.docs.clone(),
        name: superstate.variant.clone(),
        constructor: superstate.constructor.clone(),
        initial: superstate.initial.clone(),
        fields: superstate.fields.iter().map(lower_field).collect(),
        state_variants: state_variants_inside(model, &superstate.handler),
    }
}

/// Return the variants of the state enum whose states lie inside the superstate
/// `handler`, directly or through other composite nodes.
fn state_variants_inside(model: &Model, handler: &Ident) -> Vec<Ident> {
    let nodes = model.superstates.len() + model.mounts.len();

    // Analysis rejects cycles of links. The bound keeps the walk finite
    // regardless.
    let is_inside = |link: Option<&Ident>| {
        std::iter::successors(find_parent(model, link), |parent| {
            find_parent(model, parent.link())
        })
        .take(nodes)
        .any(|parent| {
            matches!(parent, ParentNode::Superstate(superstate) if superstate.handler == *handler)
        })
    };

    let states = model
        .states
        .iter()
        .filter(|state| is_inside(state.superstate.as_ref()))
        .map(|state| state.variant.clone());

    let mounts = model
        .mounts
        .iter()
        .filter(|mount| is_inside(mount.superstate.as_ref()))
        .map(|mount| mount.variant.clone());

    states.chain(mounts).collect()
}

// MARK: Parents

fn lower_state_parents(model: &Model, superstate: NodeTypeIr) -> ParentDispatchIr {
    ParentDispatchIr {
        superstate,
        arms: model
            .states
            .iter()
            .map(|state| {
                let parent = find_parent(model, state.superstate.as_ref());

                lower_parent_arm(&state.variant, &state.fields, parent, |_| None)
            })
            .collect(),
    }
}

/// Lower the arms that build the parent of each superstate, building each
/// field of the parent with `value`.
///
/// The blocking `superstate` borrows its receiver, so the parent reborrows the
/// child's fields. The awaitable one consumes it, so the parent takes the
/// child's fields over, which `value` expresses by returning `None`.
fn lower_superstate_parents(
    model: &Model,
    superstate: NodeTypeIr,
    value: impl Fn(&FieldModel) -> Option<Expr>,
) -> ParentDispatchIr {
    ParentDispatchIr {
        superstate,
        arms: model
            .superstates
            .iter()
            .map(|child| {
                let parent = find_parent(model, child.superstate.as_ref());

                lower_parent_arm(&child.variant, &child.fields, parent, &value)
            })
            .collect(),
    }
}

/// Return the depth of a node whose enclosing node `link` names, counting the
/// node itself, so that a node without a link has depth `1`.
///
/// Analysis rejects cycles of links, so the walk ends within as many steps as
/// the machine has nodes. The bound keeps the walk finite regardless.
fn node_depth(model: &Model, link: Option<&Ident>) -> usize {
    let nodes = model.superstates.len() + model.mounts.len();

    let enclosing = std::iter::successors(find_parent(model, link), |parent| {
        find_parent(model, parent.link())
    });

    1 + enclosing.take(nodes).count()
}

/// Return the superstate or mount that `link` names, if it exists.
fn find_parent<'model>(model: &'model Model, link: Option<&Ident>) -> Option<ParentNode<'model>> {
    let name = link?;

    let superstate = model
        .superstates
        .iter()
        .find(|superstate| superstate.handler == *name)
        .map(ParentNode::Superstate);

    superstate.or_else(|| {
        model
            .mounts
            .iter()
            .find(|mount| mount.handler == *name)
            .map(ParentNode::Mount)
    })
}

impl<'model> ParentNode<'model> {
    /// Return the fields the parent borrows from its child.
    fn fields(&self) -> &[FieldModel] {
        match self {
            Self::Superstate(superstate) => &superstate.fields,
            Self::Mount(_) => &[],
        }
    }

    /// Return the name of the node that encloses this one, if there is one.
    fn link(self) -> Option<&'model Ident> {
        match self {
            Self::Superstate(superstate) => superstate.superstate.as_ref(),
            Self::Mount(mount) => mount.superstate.as_ref(),
        }
    }
}

fn lower_parent_arm(
    variant: &Ident,
    fields: &[FieldModel],
    parent: Option<ParentNode<'_>>,
    value: impl Fn(&FieldModel) -> Option<Expr>,
) -> ParentArmIr {
    let parent_fields = parent.as_ref().map_or(&[][..], ParentNode::fields);
    let bindings: Vec<Ident> = parent_fields
        .iter()
        .map(|field| field.name.clone())
        .collect();

    ParentArmIr {
        pattern: PatternIr {
            variant: variant.clone(),
            has_rest: bindings.len() < fields.len(),
            bindings,
        },
        parent: parent.map(|parent| lower_parent(parent, value)),
    }
}

/// Lower `parent`, building each of its fields with `value`.
fn lower_parent(parent: ParentNode<'_>, value: impl Fn(&FieldModel) -> Option<Expr>) -> ParentIr {
    let variant = match parent {
        ParentNode::Superstate(superstate) => &superstate.variant,
        ParentNode::Mount(mount) => &mount.variant,
    };

    ParentIr {
        variant: variant.clone(),
        fields: parent
            .fields()
            .iter()
            .map(|field| ParentFieldIr {
                name: field.name.clone(),
                value: value(field),
            })
            .collect(),
        is_mount: matches!(parent, ParentNode::Mount(_)),
    }
}

/// Return the expression that reborrows the child's binding of the parent field `field`.
///
/// The binding is a reference to the child's own reference, so the parent's
/// borrow lasts as long as the borrow of the child. The mutability follows the
/// parent, which may borrow a field only for reading while its child borrows it
/// mutably.
fn reborrow(field: &FieldModel) -> Expr {
    let name = &field.name;

    match &field.ty {
        Type::Reference(reference) if reference.mutability.is_none() => {
            parse_quote!(&**#name)
        }
        _ => parse_quote!(&mut **#name),
    }
}

// MARK: Actions

fn lower_state_actions(
    model: &Model,
    attached: fn(&StateModel) -> Option<&Ident>,
) -> Option<ActionDispatchIr> {
    let nodes = model.states.iter().map(|state| ActionNode {
        variant: &state.variant,
        fields: &state.fields,
        action: attached(state),
    });

    lower_action_dispatch(&model.actions, nodes.collect())
}

fn lower_superstate_actions(
    model: &Model,
    attached: fn(&SuperstateModel) -> Option<&Ident>,
) -> Option<ActionDispatchIr> {
    let nodes = model.superstates.iter().map(|superstate| ActionNode {
        variant: &superstate.variant,
        fields: &superstate.fields,
        action: attached(superstate),
    });

    lower_action_dispatch(&model.actions, nodes.collect())
}

fn lower_state_completions(model: &Model) -> Option<ActionDispatchIr> {
    let nodes = model.states.iter().map(|state| ActionNode {
        variant: &state.variant,
        fields: &state.fields,
        action: state.completion.as_ref(),
    });

    lower_action_dispatch(&model.completion_functions, nodes.collect())
}

fn lower_superstate_completions(model: &Model) -> Option<ActionDispatchIr> {
    let nodes = model.superstates.iter().map(|superstate| ActionNode {
        variant: &superstate.variant,
        fields: &superstate.fields,
        action: superstate.completion.as_ref(),
    });

    lower_action_dispatch(&model.completion_functions, nodes.collect())
}

/// A function of the impl block that a node names to run for itself.
trait NodeFunction {
    /// Return the name of the function.
    fn name(&self) -> &Ident;

    /// Return the classified inputs of the function, in declaration order.
    fn inputs(&self) -> &[InputKind];

    /// Return whether the function is an `async fn`.
    fn is_async(&self) -> bool;
}

impl NodeFunction for ActionModel {
    fn name(&self) -> &Ident {
        &self.name
    }

    fn inputs(&self) -> &[InputKind] {
        &self.inputs
    }

    fn is_async(&self) -> bool {
        self.is_async
    }
}

impl NodeFunction for CompletionFunctionModel {
    fn name(&self) -> &Ident {
        &self.name
    }

    fn inputs(&self) -> &[InputKind] {
        &self.inputs
    }

    fn is_async(&self) -> bool {
        self.is_async
    }
}

/// Lower the method that runs the function among `functions` that each of
/// `nodes` names.
///
/// Returns `None` when no node names a function, which keeps the default of
/// the trait.
fn lower_action_dispatch<F: NodeFunction>(
    functions: &[F],
    nodes: Vec<ActionNode<'_>>,
) -> Option<ActionDispatchIr> {
    if nodes.iter().all(|node| node.action.is_none()) {
        return None;
    }

    let resolve = |node: &ActionNode<'_>| {
        let name = node.action?;

        functions.iter().find(|function| function.name() == name)
    };

    let takes = |input: &InputKind| {
        nodes
            .iter()
            .filter_map(&resolve)
            .any(|function| function.inputs().contains(input))
    };

    let arms = nodes
        .iter()
        .map(|node| lower_action_arm(node, resolve(node)))
        .collect();

    Some(ActionDispatchIr {
        shared_storage_parameter: parameter(SHARED_STORAGE, takes(&InputKind::Receiver)),
        context_parameter: parameter(CONTEXT, takes(&InputKind::Context)),
        arms,
    })
}

fn lower_action_arm<F: NodeFunction>(node: &ActionNode<'_>, function: Option<&F>) -> ActionArmIr {
    match function {
        Some(function) => ActionArmIr {
            pattern: lower_pattern(node.variant, node.fields, function.inputs()),
            call: Some(lower_call(
                function.name(),
                function.inputs(),
                function.is_async(),
            )),
        },
        None => ActionArmIr {
            pattern: lower_pattern(node.variant, node.fields, &[]),
            call: None,
        },
    }
}

// MARK: Calls

fn lower_pattern(variant: &Ident, fields: &[FieldModel], inputs: &[InputKind]) -> PatternIr {
    let bindings: Vec<Ident> = inputs
        .iter()
        .filter_map(|input| match input {
            InputKind::LocalStorage { name, .. } => Some(name.clone()),
            InputKind::Receiver
            | InputKind::Event
            | InputKind::Context
            | InputKind::Submachine
            | InputKind::ExitPoint
            | InputKind::Effect
            | InputKind::EntryPoint => None,
        })
        .collect();

    PatternIr {
        variant: variant.clone(),
        has_rest: bindings.len() < fields.len(),
        bindings,
    }
}

fn lower_call(function: &Ident, inputs: &[InputKind], is_async: bool) -> CallIr {
    CallIr {
        function: function.clone(),
        arguments: inputs.iter().map(argument).collect(),
        is_async,
    }
}

/// Lower the effect handler into a call from within `call_effect`.
///
/// `call_effect` receives the shared storage as its receiver and has no
/// `shared_storage` parameter, so the receiver argument is `self`.
fn lower_effect_handler(effect_handler: &EffectHandlerModel) -> CallIr {
    let arguments = effect_handler
        .inputs
        .iter()
        .map(|input| match input {
            InputKind::Receiver => Ident::new("self", Span::call_site()),
            _ => argument(input),
        })
        .collect();

    CallIr {
        function: effect_handler.name.clone(),
        arguments,
        is_async: effect_handler.is_async,
    }
}

fn argument(input: &InputKind) -> Ident {
    match input {
        InputKind::Receiver => generated_ident(SHARED_STORAGE),
        InputKind::Event => generated_ident(EVENT),
        InputKind::Context => generated_ident(CONTEXT),
        InputKind::Submachine => generated_ident(SUBMACHINE),
        InputKind::ExitPoint => generated_ident(EXIT_POINT),
        InputKind::Effect => generated_ident(EFFECT),
        InputKind::EntryPoint => generated_ident(ENTRY_POINT),
        InputKind::LocalStorage { name, .. } => name.clone(),
    }
}

/// Name a parameter of `call_handler`, underscored when no handler takes `input`.
fn handler_parameter(model: &Model, input: &InputKind, name: &str) -> Ident {
    let is_used = model
        .states
        .iter()
        .any(|state| state.inputs.contains(input));

    parameter(name, is_used)
}

fn parameter(name: &str, is_used: bool) -> Ident {
    if is_used {
        generated_ident(name)
    } else {
        generated_ident(&format!("_{name}"))
    }
}

/// Return an identifier for a parameter of a generated method.
///
/// Mixed-site hygiene keeps it apart from a local storage field of the same
/// name, which the match arms bind with the span of the user's code.
pub(crate) fn generated_ident(name: &str) -> Ident {
    Ident::new(name, Span::mixed_site())
}

// MARK: Tests

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;
    use crate::analyze::analyze;
    use crate::parse::MachineArgs;

    fn model(item: ItemImpl) -> Model {
        let arguments: MachineArgs = match syn::parse_str("initial = State::empty()") {
            Ok(arguments) => arguments,
            Err(error) => panic!("parsing failed: {error}"),
        };

        match analyze(arguments, item) {
            Ok(model) => model,
            Err(error) => panic!("analysis failed: {error}"),
        }
    }

    #[test]
    fn generated_types_select_used_parameters() {
        let model = model(parse_quote! {
            impl<T: Copy, U> Machine<T, U> {
                #[state]
                fn empty(count: &mut u8) -> Outcome<State<T>> {
                    Handled
                }

                #[state(superstate = group)]
                fn holding(value: &mut T, count: &mut u8) -> Outcome<State<T>> {
                    Super
                }

                #[superstate]
                fn group(count: &mut u8) -> Outcome<State<T>> {
                    Handled
                }
            }
        });

        let state = state_generics(&model);
        let superstate = superstate_generics(&model);

        assert_eq!(quote!(#state).to_string(), "< T : Copy >");
        assert_eq!(quote!(#superstate).to_string(), "< 'sub >");
    }

    #[test]
    fn where_predicates_follow_selected_parameters() {
        let model = model(parse_quote! {
            impl<T, U> Machine<T, U>
            where
                T: Copy,
                U: Default,
                T: Into<U>,
            {
                #[state]
                fn empty(value: &mut T) -> Outcome<State<T>> {
                    Handled
                }
            }
        });

        let state = state_generics(&model);
        let where_clause = &state.where_clause;

        assert_eq!(quote!(#state).to_string(), "< T >");
        assert_eq!(quote!(#where_clause).to_string(), "where T : Copy");
    }
}
