//! The second stage of `#[state_machine]`: the syntax model into a machine
//! model.
//!
//! The stage decides what the syntax means. It gives each state its name,
//! and it reports each rule that the user's code breaks. The model it returns
//! is plain data, so that the generator and the tests need no compiler run to
//! use it.
//!
//! The stage reports every error that it finds, and the model keeps each part
//! that is valid. In this way, a mistake in one state does not hide the rest of
//! the machine from the generator.

use proc_macro2::Span;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{
    Error, Expr, FnArg, Generics, Ident, ItemImpl, Pat, PatType, Path, Receiver, ReceiverKind,
    ReturnType, Signature, Token, Type, Visibility,
};

use crate::parse::{CompositeAttribute, Declared, Function, Keyed, Syntax, Vertex};

mod final_state;
mod generics;
mod hierarchy;
mod mode;

// MARK: Model

/// The result of the stage: the machine as far as it is valid, and the errors
/// for the rest.
pub(crate) struct Analysis {
    pub(crate) model: Model,
    pub(crate) errors: Vec<Error>,
}

/// A machine as the generator needs it.
pub(crate) struct Model {
    /// The `impl` block of the user, which the generator writes out again.
    pub(crate) item: ItemImpl,

    /// The engine that runs the machine.
    pub(crate) mode: Mode,

    /// The generic parameters of the `State` type: the parameters of the block
    /// that the types of the fields mention.
    pub(crate) generics: Generics,

    /// The target of the initial transition, if the attribute names one.
    pub(crate) initial: Option<Expr>,

    /// The type of the events, from the key `event` or from a handler.
    pub(crate) event: Option<Type>,

    /// The type of the context, or `None` for the context `()`.
    pub(crate) context: Option<Type>,

    /// The effect of the machine, or `None` for the effect `()`.
    pub(crate) effect: Option<Effect>,

    /// The error type of the machine, or `None` for `Never`.
    pub(crate) error: Option<Type>,

    /// The call of the recovery function, if the attribute names a valid one
    /// and the machine has an error type.
    pub(crate) recovery: Option<Call>,

    /// The type of the exit points of the machine, or `None` for `Never`.
    pub(crate) exit_point: Option<Type>,

    /// The visibility of the generated types.
    pub(crate) visibility: Visibility,

    /// The traits that the generated `State` type derives.
    pub(crate) derives: Vec<Path>,

    /// The states of the machine that are not composite, in source order. The
    /// final states are among them.
    pub(crate) states: Vec<State>,

    /// The composite states of the machine in source order.
    pub(crate) composites: Vec<Composite>,

    /// The choices of the machine in source order.
    pub(crate) choices: Vec<Choice>,
}

/// The engine that runs a machine.
///
/// The functions that the machine uses decide the mode. The machine is
/// awaitable if at least one of them is an `async fn`.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub(crate) enum Mode {
    /// Every function that the machine uses is a plain `fn`.
    Blocking,

    /// At least one function that the machine uses is an `async fn`.
    Awaitable,
}

/// The effect type of a machine and the function that interprets it.
pub(crate) struct Effect {
    /// The type that the key `effect` declares.
    pub(crate) ty: Type,

    /// The call of the effect function, or `None` if the machine has no valid
    /// one.
    pub(crate) call: Option<Call>,
}

/// The kind of a state of the generated `State` type.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub(crate) enum StateKind {
    /// A state with a handler, from `#[state]`.
    Simple,

    /// A state without behavior and without a handler, from `#[final_state]`.
    Final,
}

/// A state that a function of the `impl` block defines.
pub(crate) struct State {
    /// The name of the variant of the state in the generated `State` type.
    pub(crate) variant: Ident,

    /// The name of the function that defines the state.
    pub(crate) function: Ident,

    /// The kind of the state.
    pub(crate) kind: StateKind,

    /// The variant name of the composite state that contains this state, or
    /// `None` for a state in the top region.
    pub(crate) parent: Option<Ident>,

    /// The data of the state: one field for each distinct name of a data
    /// parameter in the functions of the state, in the order of the first use.
    pub(crate) fields: Vec<Field>,

    /// The call of the function of the state, or `None` if the signature of
    /// the function breaks a rule. A final state has no handler.
    pub(crate) handler: Option<Call>,

    /// The call of the entry behavior, if the state names a valid function.
    pub(crate) entry: Option<Call>,

    /// The call of the exit behavior, if the state names a valid function.
    pub(crate) exit: Option<Call>,

    /// The call of the completion function, if the state names a valid
    /// function.
    pub(crate) completion: Option<Call>,
}

/// A composite state that a function of the `impl` block defines.
///
/// A composite state carries no data, so that its functions take no field.
pub(crate) struct Composite {
    /// The name of the variant of the state in the generated `CompositeState`
    /// type.
    pub(crate) variant: Ident,

    /// The variant name of the composite state that contains this state, or
    /// `None` for a state in the top region.
    pub(crate) parent: Option<Ident>,

    /// The target of the initial transition of the state, or `None` if the
    /// attribute has no valid `initial`.
    pub(crate) initial: Option<Expr>,

    /// The call of the function of the state, or `None` if the signature of
    /// the function breaks a rule.
    pub(crate) handler: Option<Call>,

    /// The call of the entry behavior, if the state names a valid function.
    pub(crate) entry: Option<Call>,

    /// The call of the exit behavior, if the state names a valid function.
    pub(crate) exit: Option<Call>,

    /// The call of the completion function, if the state names a valid
    /// function.
    pub(crate) completion: Option<Call>,
}

/// A choice that a function of the `impl` block defines.
///
/// A choice carries no data and has no behavior of its own. Its function
/// selects the next target.
pub(crate) struct Choice {
    /// The name of the variant of the choice in the generated `Choice` type.
    pub(crate) variant: Ident,

    /// The variant name of the composite state that contains this choice, or
    /// `None` for a choice in the top region.
    pub(crate) parent: Option<Ident>,

    /// The call of the function of the choice, or `None` if the signature of
    /// the function breaks a rule.
    pub(crate) call: Option<Call>,
}

/// A call of a function of the `impl` block.
pub(crate) struct Call {
    /// The name of the function in the `impl` block.
    pub(crate) function: Ident,

    /// What the function takes, in the order of its parameters.
    pub(crate) arguments: Vec<Argument>,

    /// Whether the function is an `async fn`. The call awaits such a function.
    pub(crate) asynchronous: bool,

    /// The place of the return type, if its last path segment is `Result`.
    ///
    /// The call of such a function converts its error with `?`. The generator
    /// puts the conversion at this place, so that the compiler reports an error
    /// that cannot convert at the return type of the function.
    pub(crate) fallible: Option<Span>,
}

/// A value of the data of a state, as a function takes it by reference.
///
/// The field has the type behind the reference, so that the function can take
/// it as `&Type` or as `&mut Type`.
pub(crate) struct Field {
    /// The name of the parameter, which is also the name of the field.
    pub(crate) name: Ident,

    /// The type of the field.
    pub(crate) ty: Type,
}

/// A value that a call passes to a function.
#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Argument {
    /// The machine, for a function that takes `&self` or `&mut self`.
    Receiver,

    /// The event, for the parameter that has the name of the event.
    Event,

    /// The context, for the parameter that has the name of the context.
    Context,

    /// The error that the machine recovers from, for the one further parameter
    /// of the recovery function.
    Error,

    /// The effect of the transition, for the one further parameter of the
    /// effect function.
    Effect,

    /// A field of the data of the state, for a parameter with the name of the
    /// field.
    Field(Ident),
}

/// The names that identify the parameters of a function.
struct Names {
    event: Ident,
    context: Ident,
}

// MARK: Analyze

/// Analyzes the syntax of a machine.
///
/// The errors of the parse stage come first in the result.
pub(crate) fn analyze(syntax: Syntax) -> Analysis {
    let Syntax {
        arguments,
        item,
        functions,
        mut errors,
    } = syntax;
    let names = Names {
        event: declared_name(arguments.event.as_ref(), "event"),
        context: declared_name(arguments.context.as_ref(), "context"),
    };
    // A key with a value that is not valid is a mistake that the parse stage
    // reported. The analysis does not report the key again as missing.
    let malformed = |name: &str| arguments.malformed.iter().any(|key| key == name);
    let mode = mode::of(
        &functions,
        arguments.recovery.as_ref().map(|recovery| &recovery.value),
    );
    let mut states: Vec<State> = Vec::new();
    let mut composites: Vec<Composite> = Vec::new();
    let mut choices: Vec<Choice> = Vec::new();
    let mut event = EventParameters {
        ty: arguments.event.map(|declared| declared.ty),
        declared: malformed("event"),
    };

    for function in &functions {
        let Some(vertex) = &function.vertex else {
            continue;
        };
        let keys = match vertex {
            Vertex::State(keys) => keys,
            Vertex::Composite(composite) => &composite.keys,
            Vertex::Final { parent } => {
                let parent = resolve_parent(parent.as_ref(), &functions, &mut errors);

                final_state::check(function, &mut errors);

                let state = node_variant(function, "state").map(|variant| State {
                    variant,
                    function: function.signature.ident.clone(),
                    kind: StateKind::Final,
                    parent,
                    fields: Vec::new(),
                    handler: None,
                    entry: None,
                    exit: None,
                    completion: None,
                });

                push_unique(
                    &mut states,
                    state,
                    |state| &state.variant,
                    "state",
                    &mut errors,
                );

                continue;
            }
            Vertex::Choice { parent } => {
                let parent = resolve_parent(parent.as_ref(), &functions, &mut errors);
                // A choice carries no data, so that its function takes none.
                let call = analyze_call(
                    &function.signature,
                    Role::Choice,
                    &names,
                    &mut event,
                    None,
                    &mut errors,
                );
                let choice = node_variant(function, "choice").map(|variant| Choice {
                    variant,
                    parent,
                    call,
                });

                push_unique(
                    &mut choices,
                    choice,
                    |choice| &choice.variant,
                    "choice",
                    &mut errors,
                );

                continue;
            }
        };
        let mut fields = Vec::new();
        // Only a simple state carries data.
        let carries_data = !matches!(vertex, Vertex::Composite(_));
        let handler = analyze_call(
            &function.signature,
            Role::Handler,
            &names,
            &mut event,
            carries_data.then_some(&mut fields),
            &mut errors,
        );
        let calls = [&keys.entry, &keys.exit, &keys.completion].map(|key| {
            let named = find_function(&functions, key.as_ref(), &mut errors)?;

            analyze_call(
                &named.signature,
                Role::Behavior,
                &names,
                &mut event,
                if carries_data {
                    Some(&mut fields)
                } else {
                    None
                },
                &mut errors,
            )
        });
        let parent = resolve_parent(keys.parent.as_ref(), &functions, &mut errors);
        let [entry, exit, completion] = calls;

        match vertex {
            Vertex::State(_) => {
                let state = node_variant(function, "state").map(|variant| State {
                    variant,
                    function: function.signature.ident.clone(),
                    kind: StateKind::Simple,
                    parent,
                    fields,
                    handler,
                    entry,
                    exit,
                    completion,
                });

                let known = states.len();

                push_unique(
                    &mut states,
                    state,
                    |state| &state.variant,
                    "state",
                    &mut errors,
                );

                if let Some(state) = states.get(known) {
                    report_region_clash(
                        &state.variant,
                        state.parent.as_ref(),
                        composites
                            .iter()
                            .map(|other| (&other.variant, other.parent.as_ref())),
                        &mut errors,
                    );
                }
            }
            // The functions of a composite state take no data parameter.
            Vertex::Composite(attribute) => {
                let composite = node_variant(function, "state").map(|variant| Composite {
                    variant,
                    parent,
                    initial: initial_of(attribute, &mut errors),
                    handler,
                    entry,
                    exit,
                    completion,
                });

                let known = composites.len();

                push_unique(
                    &mut composites,
                    composite,
                    |composite| &composite.variant,
                    "state",
                    &mut errors,
                );

                if let Some(composite) = composites.get(known) {
                    report_region_clash(
                        &composite.variant,
                        composite.parent.as_ref(),
                        states
                            .iter()
                            .map(|other| (&other.variant, other.parent.as_ref())),
                        &mut errors,
                    );
                }
            }
            // The final state and the choice were complete above, because they
            // have no keys that name further functions.
            Vertex::Final { .. } | Vertex::Choice { .. } => {}
        }
    }

    hierarchy::report_cycles(&mut composites, &mut errors);

    let effect = analyze_effect(
        arguments.effect,
        &functions,
        &names,
        &mut event,
        &mut errors,
    );
    let recovery = arguments.recovery.and_then(|recovery| {
        let named = find_function(&functions, Some(&recovery.value), &mut errors);

        // The recovery function receives the error of the machine, so that a
        // machine without an error type has nothing to recover from.
        if arguments.error.is_none() {
            if !malformed("error") {
                errors.push(Error::new(
                    recovery.key.span(),
                    "`recovery` needs `error`. \
                     Add the key `error = Type`, or remove the key `recovery`.",
                ));
            }

            return None;
        }

        analyze_call(
            &named?.signature,
            Role::Recovery,
            &names,
            &mut event,
            None,
            &mut errors,
        )
    });

    // sotu[impl vp.initial-required]
    if arguments.initial.is_none() && !malformed("initial") {
        errors.push(Error::new(
            arguments.span,
            "Missing `initial`. Add the key, as in `#[state_machine(initial = State::Name)]`.",
        ));
    }

    // A handler that names the event parameter in a wrong way has its own
    // error, and a second error about the missing type would only repeat it.
    if event.ty.is_none() && !event.declared {
        errors.push(Error::new(
            arguments.span,
            "The event type is not known. Give a handler the parameter `event: &Type`.",
        ));
    }

    let field_types: Vec<&Type> = states
        .iter()
        .flat_map(|state| state.fields.iter().map(|field| &field.ty))
        .collect();
    let generics = generics::state_generics(&item.generics, &field_types);

    Analysis {
        model: Model {
            item,
            mode,
            generics,
            initial: arguments.initial,
            event: event.ty,
            context: arguments.context.map(|declared| declared.ty),
            effect,
            error: arguments.error,
            recovery,
            exit_point: arguments.exit_point,
            visibility: arguments
                .visibility
                .unwrap_or_else(|| Visibility::Public(Token![pub](Span::call_site()))),
            derives: arguments.derive.unwrap_or_default(),
            states,
            composites,
            choices,
        },
        errors,
    }
}

/// Returns the name that the key gives to a parameter, or `default` if the key
/// is absent or has the form `Type`.
fn declared_name(declared: Option<&Declared>, default: &str) -> Ident {
    declared
        .and_then(|declared| declared.identifier.clone())
        .unwrap_or_else(|| Ident::new(default, Span::call_site()))
}

/// Checks that the key `effect` and the attribute `#[effect]` go together, and
/// analyzes the effect function.
///
/// The key declares the type of the effects, and exactly one function of the
/// block interprets them. The check reports a key without a function, a
/// function without the key, and each attribute after the first. A machine that
/// has the key keeps its effect type, also if the function is missing, so that
/// the transitions that carry an effect still compile.
fn analyze_effect(
    key: Option<Keyed<Type>>,
    functions: &[Function],
    names: &Names,
    event: &mut EventParameters,
    errors: &mut Vec<Error>,
) -> Option<Effect> {
    let attributes: Vec<_> = functions
        .iter()
        .flat_map(|function| {
            function
                .effect
                .iter()
                .map(move |attribute| (function, attribute))
        })
        .collect();

    for (_, attribute) in attributes.iter().skip(1) {
        errors.push(Error::new_spanned(
            attribute,
            "A machine has one effect function. \
             Remove this attribute, or the attribute `#[effect]` of the other function.",
        ));
    }

    match (key, attributes.first()) {
        (Some(key), Some((function, _))) => Some(Effect {
            call: analyze_call(
                &function.signature,
                Role::Effect,
                names,
                event,
                None,
                errors,
            ),
            ty: key.value,
        }),
        (Some(key), None) => {
            errors.push(Error::new(
                key.key.span(),
                "The key `effect` needs a function with the attribute `#[effect]`. \
                 Add the attribute to a function of the block, or remove the key.",
            ));

            Some(Effect {
                ty: key.value,
                call: None,
            })
        }
        (None, Some((_, attribute))) => {
            errors.push(Error::new_spanned(
                attribute,
                "The attribute `effect` needs the key `effect`. \
                 Add `effect = Type` to `#[state_machine]`, or remove this attribute.",
            ));

            None
        }
        (None, None) => None,
    }
}

/// Returns the name of the variant that the function of a vertex gives, or the
/// error for a function name that gives none.
///
/// The `noun` is the word for the kind of vertex in the text of the error:
/// `"state"` or `"choice"`.
fn node_variant(function: &Function, noun: &str) -> Result<Ident, Error> {
    let function_name = &function.signature.ident;

    variant_name(function_name).ok_or_else(|| {
        Error::new(
            function_name.span(),
            format!(
                "This function name does not give a valid {noun} name. \
                 Start the name with a letter, after any underscores."
            ),
        )
    })
}

/// Adds `node` to `nodes`, or reports the error that `node` is.
///
/// Two functions that give one name would give the enum two variants of one
/// name. The later function is reported and left out, so that the compiler
/// reports nothing that follows from it. The `noun` is the word for the kind of
/// vertex in the text of the error.
fn push_unique<Node>(
    nodes: &mut Vec<Node>,
    node: Result<Node, Error>,
    variant: fn(&Node) -> &Ident,
    noun: &str,
    errors: &mut Vec<Error>,
) {
    match node {
        Ok(node)
            if nodes
                .iter()
                .any(|earlier| variant(earlier) == variant(&node)) =>
        {
            errors.push(duplicate_name(variant(&node), noun));
        }
        Ok(node) => nodes.push(node),
        Err(error) => errors.push(error),
    }
}

// sotu[impl state.distinct-names]
/// Reports `variant` if a node of the other enum has the same name and the
/// same parent.
///
/// A state and a composite state of one region are distinct nodes of the
/// machine, but their variants live in two enums, so that the compiler accepts
/// the clash. The node that comes later in the source is reported, and it stays
/// in the model, because the compiler reports nothing that follows from it.
fn report_region_clash<'node>(
    variant: &Ident,
    parent: Option<&Ident>,
    others: impl IntoIterator<Item = (&'node Ident, Option<&'node Ident>)>,
    errors: &mut Vec<Error>,
) {
    let clashes = others
        .into_iter()
        .any(|(other, other_parent)| other == variant && other_parent == parent);

    if clashes {
        errors.push(duplicate_name(variant, "state"));
    }
}

/// Returns the error for a second node that gives a variant name twice.
///
/// The `noun` is the word for the kind of vertex in the text of the error.
fn duplicate_name(name: &Ident, noun: &str) -> Error {
    Error::new(
        name.span(),
        format!(
            "Duplicate {noun} `{name}`. \
             Give each function a name that gives a different {noun} name."
        ),
    )
}

/// Returns the variant name of the composite state that the key `parent`
/// names, or `None` if the key is absent or names no composite state.
///
/// The value of the key has to be a function of the block that carries
/// `#[composite_state]`. The check reads the attributes of the functions and
/// does not follow the `parent` keys of the composite states, so that a cycle
/// of parents does not stop it.
fn resolve_parent(
    key: Option<&Ident>,
    functions: &[Function],
    errors: &mut Vec<Error>,
) -> Option<Ident> {
    let name = key?;
    let named = functions
        .iter()
        .find(|function| function.signature.ident == *name);

    match named.and_then(|function| function.vertex.as_ref()) {
        Some(Vertex::Composite(_)) => variant_name(name),
        Some(Vertex::State(_) | Vertex::Final { .. } | Vertex::Choice { .. }) => {
            errors.push(Error::new(
                name.span(),
                format!(
                    "`{name}` is not a composite state. \
                     Name a function with the attribute `#[composite_state]`, \
                     or remove the key `parent`."
                ),
            ));

            None
        }
        None => {
            errors.push(Error::new(
                name.span(),
                format!(
                    "No composite state named `{name}`. \
                     Name a function with the attribute `#[composite_state]`, \
                     or remove the key `parent`."
                ),
            ));

            None
        }
    }
}

// sotu[impl vp.initial-required]
/// Returns the target of the initial transition of a composite state, and
/// reports a composite state without one.
///
/// A value that is not valid is a mistake that the parse stage reported, and
/// the check does not report the key again as missing.
fn initial_of(attribute: &CompositeAttribute, errors: &mut Vec<Error>) -> Option<Expr> {
    if attribute.initial.is_none() && !attribute.initial_malformed {
        errors.push(Error::new_spanned(
            &attribute.attribute,
            "A composite state needs `initial`. \
             Add the key, as in `#[composite_state(initial = State::Name)]`.",
        ));
    }

    attribute.initial.clone()
}

/// Returns the function that a key names, or `None` if the key is absent or
/// the block has no function with this name.
fn find_function<'a>(
    functions: &'a [Function],
    name: Option<&Ident>,
    errors: &mut Vec<Error>,
) -> Option<&'a Function> {
    let name = name?;
    let found = functions
        .iter()
        .find(|function| function.signature.ident == *name);

    if found.is_none() {
        errors.push(Error::new(
            name.span(),
            format!(
                "No function named `{name}` in this `impl` block. \
                 Name a function of the block, or remove the key."
            ),
        ));
    }

    found
}

// MARK: Parameters

/// What the handlers say about the type of the events.
#[derive(Default)]
struct EventParameters {
    /// The type behind the first parameter `event: &Type` of a handler.
    ty: Option<Type>,

    /// Whether a handler has a parameter with the name `event`, also in a form
    /// that is not valid, or the key `event` has a value that is not valid.
    declared: bool,
}

/// The part that a function plays for a state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Role {
    /// The function answers the events of the state.
    Handler,

    /// The function is an entry behavior, an exit behavior or a completion
    /// function. These functions do not receive the event.
    Behavior,

    /// The function is a choice function. It does not receive the event,
    /// because the transition can also be an initial or a completion
    /// transition, and a choice carries no data.
    Choice,

    /// The function is the recovery function of the machine. It takes the error
    /// and cannot fail.
    Recovery,

    /// The function is the effect function of the machine. It takes the effect
    /// of a transition.
    Effect,
}

impl Role {
    /// Returns the argument for the one further parameter that the function
    /// takes besides the receiver and the context, or `None` if it takes no
    /// such parameter. The parameter can have any name.
    fn further(self) -> Option<Argument> {
        match self {
            Self::Recovery => Some(Argument::Error),
            Self::Effect => Some(Argument::Effect),
            Self::Handler | Self::Behavior | Self::Choice => None,
        }
    }

    /// Returns the name of the value that the further parameter carries, for
    /// the messages.
    fn further_name(self) -> &'static str {
        match self {
            Self::Recovery => "error",
            Self::Effect => "effect",
            Self::Handler | Self::Behavior | Self::Choice => "value",
        }
    }
}

/// Checks the receiver and the parameters of a function of a state.
///
/// The function takes a receiver by reference, the event as `event: &Type` and
/// the context as `context: &mut Type`, in any order, and it can omit each of
/// them. Only a handler takes the event. The names `event` and `context` are the
/// defaults, and the keys of the same names replace them. The call lists the
/// arguments in the order of the parameters. The result is `None` if the
/// signature breaks a rule, so that the generator does not write a call that
/// the compiler would reject.
///
/// `fields` collects the data of the state that the function belongs to. It is
/// `None` for a function that takes no data, which is a function of a composite
/// state, a choice function and the effect and recovery functions of the
/// machine.
fn analyze_call(
    signature: &Signature,
    role: Role,
    names: &Names,
    event: &mut EventParameters,
    mut fields: Option<&mut Vec<Field>>,
    errors: &mut Vec<Error>,
) -> Option<Call> {
    let errors_before = errors.len();
    let mut arguments = Vec::new();

    for input in &signature.inputs {
        match input {
            FnArg::Receiver(receiver) => {
                arguments.push(Argument::Receiver);

                if !takes_reference(receiver) {
                    errors.push(Error::new_spanned(
                        receiver,
                        "Expected `&self` or `&mut self`. Take the receiver by reference.",
                    ));
                }
            }
            FnArg::Typed(parameter) => {
                let argument =
                    check_parameter(parameter, role, names, event, fields.as_deref_mut(), errors);

                // The further parameter exists once. A second one has no
                // value that the call could give it.
                let repeated = argument.as_ref().is_some_and(|argument| {
                    role.further().as_ref() == Some(argument) && arguments.contains(argument)
                });

                if repeated {
                    errors.push(Error::new_spanned(
                        parameter,
                        format!(
                            "Unexpected parameter `{}`. \
                             This function takes the {} as its only further parameter.",
                            parameter.pat.to_token_stream(),
                            role.further_name(),
                        ),
                    ));
                } else {
                    arguments.extend(argument);
                }
            }
        }
    }

    // The recovery function cannot fail, so that its result is never converted.
    let fallible = match role {
        Role::Recovery => None,
        Role::Handler | Role::Behavior | Role::Choice | Role::Effect => {
            fallible_output(&signature.output)
        }
    };

    (errors.len() == errors_before).then(|| Call {
        function: signature.ident.clone(),
        arguments,
        asynchronous: signature.asyncness.is_some(),
        fallible,
    })
}

/// Returns the place of the return type if it is a path whose last segment is
/// `Result`.
///
/// The check is by the written name. A type alias with another name is not
/// recognized, and neither is a `Result` in another position of the type.
fn fallible_output(output: &ReturnType) -> Option<Span> {
    let ReturnType::Type(_, ty) = output else {
        return None;
    };
    let Type::Path(path) = &**ty else {
        return None;
    };
    let last = path.path.segments.last()?;

    (path.qself.is_none() && last.ident == "Result").then(|| ty.span())
}

/// Returns whether the receiver is `&self`, `&mut self`, `self: &Self` or
/// `self: &mut Self`.
fn takes_reference(receiver: &Receiver) -> bool {
    match &receiver.kind {
        ReceiverKind::Reference(..) => true,
        ReceiverKind::Typed(_, ty) => matches!(**ty, Type::Reference(_)),
        _ => false,
    }
}

/// Checks one parameter that is not the receiver and returns the argument that
/// it takes, or `None` if the parameter breaks a rule.
fn check_parameter(
    parameter: &PatType,
    role: Role,
    names: &Names,
    event: &mut EventParameters,
    fields: Option<&mut Vec<Field>>,
    errors: &mut Vec<Error>,
) -> Option<Argument> {
    let name = match &*parameter.pat {
        Pat::Ident(pattern) if pattern.by_ref.is_none() && pattern.subpat.is_none() => {
            &pattern.ident
        }
        other => {
            errors.push(Error::new_spanned(
                other,
                "Expected a plain name for this parameter, as in `event: &Type`.",
            ));

            return None;
        }
    };

    if *name == names.event && role != Role::Handler {
        errors.push(Error::new_spanned(
            parameter,
            "This function does not receive the event. Remove the parameter.",
        ));

        return None;
    }

    if *name == names.event {
        event.declared = true;

        return match &*parameter.ty {
            Type::Reference(reference) if reference.mutability.is_none() => {
                event.ty.get_or_insert_with(|| (*reference.elem).clone());

                Some(Argument::Event)
            }
            other => {
                errors.push(Error::new_spanned(
                    other,
                    format!("Expected a shared reference, as in `{name}: &Type`."),
                ));

                None
            }
        };
    }

    if *name == names.context {
        return match &*parameter.ty {
            Type::Reference(reference) if reference.mutability.is_some() => Some(Argument::Context),
            other => {
                errors.push(Error::new_spanned(
                    other,
                    format!("Expected a mutable reference, as in `{name}: &mut Type`."),
                ));

                None
            }
        };
    }

    if let Some(further) = role.further() {
        return Some(further);
    }

    let Some(fields) = fields else {
        errors.push(Error::new_spanned(
            parameter,
            "Only simple states carry data. Remove this parameter.",
        ));

        return None;
    };

    check_field(parameter, name, fields, errors)
}

/// Checks a parameter of a state function that is neither the event nor the
/// context. The parameter takes a field of the data of the state.
///
/// The parameter has the form `name: &Type` or `name: &mut Type`, and the field
/// has the type behind the reference. Each function of a state names the fields
/// that it needs. A name that two functions of the state use has one type in
/// both, otherwise the state would need two fields of the same name.
fn check_field(
    parameter: &PatType,
    name: &Ident,
    fields: &mut Vec<Field>,
    errors: &mut Vec<Error>,
) -> Option<Argument> {
    let Type::Reference(reference) = &*parameter.ty else {
        errors.push(Error::new_spanned(
            &parameter.ty,
            format!("Expected a reference, as in `{name}: &Type` or `{name}: &mut Type`."),
        ));

        return None;
    };
    let ty = &*reference.elem;

    match fields.iter().find(|field| field.name == *name) {
        Some(field)
            if field.ty.to_token_stream().to_string() != ty.to_token_stream().to_string() =>
        {
            errors.push(Error::new_spanned(
                parameter,
                format!(
                    "Conflicting types for `{name}`. \
                     Use the same type for `{name}` in each function of the state."
                ),
            ));

            return None;
        }
        Some(_) => {}
        None => fields.push(Field {
            name: name.clone(),
            ty: ty.clone(),
        }),
    }

    Some(Argument::Field(name.clone()))
}

/// Returns the `PascalCase` name of the state that a function with the name
/// `function` defines, or `None` if the result is not a valid name.
///
/// Each part of the name between underscores starts with an upper case letter.
/// The result is not valid if it is empty, as for `__`, or if it starts with a
/// digit, as for `_1b`, or if it is a keyword.
/// The variant has the span of the function name, so that the compiler reports
/// two functions that give the same name at the functions.
fn variant_name(function: &Ident) -> Option<Ident> {
    let name = function.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name);
    let variant: String = name
        .split('_')
        .flat_map(|part| {
            let mut letters = part.chars();

            letters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(letters)
        })
        .collect();

    let mut variant = syn::parse_str::<Ident>(&variant).ok()?;

    variant.set_span(function.span());

    Some(variant)
}

#[cfg(test)]
mod tests;
