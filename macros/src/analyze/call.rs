//! The analysis of the signature of a function of the `impl` block into a
//! `Call`.
//!
//! Each function that a machine uses has a role, and the role says which
//! parameters the function can take. The analysis checks the receiver and each
//! parameter against the role, and it reports each mistake that it finds. It
//! gives no `Call` for a function that breaks a rule, so that the generator does
//! not write a call that the compiler would reject.

use proc_macro2::Span;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{Error, FnArg, Ident, Pat, PatType, Receiver, ReceiverKind, ReturnType, Signature, Type};

use super::{Argument, Call, EventParameters, Field, Names};

/// The part that a function plays for a state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Role {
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

    /// The function is the entry point function of the machine. It takes the
    /// entry point by value. It has no receiver and no context, because a
    /// parent enters the machine before the machine has started. It cannot
    /// fail.
    EntryPoint,
}

impl Role {
    /// Returns the argument for the one further parameter that the function
    /// takes besides the receiver and the context, or `None` if it takes no
    /// such parameter. The parameter can have any name.
    fn further(self) -> Option<Argument> {
        match self {
            Self::Recovery => Some(Argument::Error),
            Self::Effect => Some(Argument::Effect),
            Self::EntryPoint => Some(Argument::EntryPoint),
            Self::Handler | Self::Behavior | Self::Choice => None,
        }
    }

    /// Returns the name of the value that the further parameter carries, for
    /// the messages.
    fn further_name(self) -> &'static str {
        match self {
            Self::Recovery => "error",
            Self::Effect => "effect",
            Self::EntryPoint => "entry point",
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
pub(super) fn analyze_call(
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
            FnArg::Receiver(receiver) if role == Role::EntryPoint => {
                errors.push(Error::new_spanned(
                    receiver,
                    "An entry point function has no receiver. Remove the receiver.",
                ));
            }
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

    // The recovery function and the entry point function cannot fail, so that
    // their results are never converted.
    let fallible = match role {
        Role::Recovery | Role::EntryPoint => None,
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
    returns_named(output, &["Result"])
}

/// Returns the place of the return type if it is a path whose last segment has
/// one of the names `names`, as [`fallible_output`] does for `Result`.
fn returns_named(output: &ReturnType, names: &[&str]) -> Option<Span> {
    let ReturnType::Type(_, ty) = output else {
        return None;
    };
    let Type::Path(path) = &**ty else {
        return None;
    };
    let last = path.path.segments.last()?;

    (path.qself.is_none() && names.iter().any(|name| last.ident == name)).then(|| ty.span())
}

// sotu[impl submachine.continuation]
/// Checks the signature of the function that the key `exit_point` of a submachine
/// state names, and returns its call, or `None` if the signature breaks the
/// rule.
///
/// The continuation maps an exit point to a target. It is a function of one
/// parameter, the exit point of the child, and it returns the target, as the
/// entry point function of a machine does for an entry point. It has no
/// receiver, no context and no event, it does not return a `Result` or an
/// `Outcome`, and it is not `async`. Each other shape gets one error at the
/// signature, because each of them asks the continuation to read a state, to
/// fail or to wait, and a continuation does none of these. The exit point type
/// and the return type are for the compiler to check.
pub(super) fn analyze_continuation(
    signature: &Signature,
    names: &Names,
    errors: &mut Vec<Error>,
) -> Option<Call> {
    let mut parameters = signature.inputs.iter();
    let takes_exit_point = match (parameters.next(), parameters.next()) {
        (Some(FnArg::Typed(parameter)), None) => !matches!(
            &*parameter.pat,
            Pat::Ident(pattern) if pattern.ident == names.event || pattern.ident == names.context
        ),
        _ => false,
    };
    let answers_target = returns_named(&signature.output, &["Result", "Outcome"]).is_none();

    if !takes_exit_point || !answers_target || signature.asyncness.is_some() {
        errors.push(Error::new_spanned(
            signature,
            format!(
                "The continuation `{}` must be `fn(ExitPoint) -> Target<Self>`. \
                 Remove the receiver, the context, the `Result` and `async`. \
                 To decide at run time, return a target that is a choice.",
                signature.ident,
            ),
        ));

        return None;
    }

    Some(Call {
        function: signature.ident.clone(),
        arguments: vec![Argument::ExitPoint],
        asynchronous: false,
        fallible: None,
    })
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

    if *name == names.context && role == Role::EntryPoint {
        errors.push(Error::new_spanned(
            parameter,
            "An entry point function has no context. Remove the parameter.",
        ));

        return None;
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
