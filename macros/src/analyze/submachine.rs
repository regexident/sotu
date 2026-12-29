//! The keys of a submachine state that no other state has.
//!
//! A submachine state runs a child machine. The key `machine` names the type of
//! the child, and the key `field` names the field of the parent that holds the
//! child. The parent owns one child for each submachine state, so that two
//! submachine states of one child type use two fields. The key `events` names
//! the type that converts the events between the parent and the child. The key
//! `context` names the function that gives the child its context. The key
//! `exit_point` names the function that maps an exit point of the child to a
//! target of the parent.

use syn::{Error, Ident, Type};

use super::Call;
use crate::parse::SubmachineAttribute;

/// The child machine that a submachine state runs.
pub(crate) struct Submachine {
    /// The type of the child machine.
    pub(crate) machine: Type,

    /// The field of the machine that holds the child.
    pub(crate) field: Ident,

    /// The type of the event map, or `None` if the state has no key `events`.
    pub(crate) events: Option<Type>,

    /// The projection of the context, or `None` if the state has no key
    /// `context`.
    pub(crate) context: Option<Projection>,

    /// The continuation of the state, or `None` if the state has no key
    /// `exit_point`.
    pub(crate) continuation: Option<Continuation>,
}

/// The function that the key `context` of a submachine state names.
///
/// The analysis does not check the signature. The compiler reports a function
/// of another shape at the call in the generated code.
pub(crate) struct Projection {
    /// The name of the function, with the place of the value of the key, or
    /// `None` if the key names no function of the block. The analysis has
    /// reported the mistake.
    pub(crate) function: Option<Ident>,
}

/// The function that the key `exit_point` of a submachine state names.
pub(crate) struct Continuation {
    /// The call of the function, or `None` if the key names no function of the
    /// block or the signature of the function breaks a rule. The analysis has
    /// reported the mistake.
    pub(crate) call: Option<Call>,
}

/// Returns the child machine of a submachine state, and reports each of the
/// keys `machine` and `field` that the attribute lacks.
///
/// A value that is not valid is a mistake that the parse stage reported, and
/// the check does not report the key again as missing. The result is `None` if
/// one of the keys is absent or not valid. The result has no projection and no
/// continuation. The caller sets them after it finds their functions.
pub(super) fn child_of(
    attribute: &SubmachineAttribute,
    errors: &mut Vec<Error>,
) -> Option<Submachine> {
    let mut missing = |absent: bool, malformed: bool, key: &str, example: &str| {
        if absent && !malformed {
            errors.push(Error::new_spanned(
                &attribute.attribute,
                format!(
                    "Missing `{key}`. Add the key, as in \
                     `#[submachine_state({key} = {example})]`."
                ),
            ));
        }
    };

    missing(
        attribute.machine.is_none(),
        attribute.machine_malformed,
        "machine",
        "Child",
    );
    missing(
        attribute.field.is_none(),
        attribute.field_malformed,
        "field",
        "child",
    );

    Some(Submachine {
        machine: attribute.machine.clone()?,
        field: attribute.field.clone()?,
        events: attribute.events.clone(),
        context: None,
        continuation: None,
    })
}
