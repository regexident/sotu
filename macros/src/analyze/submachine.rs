//! The keys of a submachine state that no other state has.
//!
//! A submachine state runs a child machine. The key `machine` names the type of
//! the child, and the key `field` names the field of the parent that holds the
//! child. The parent owns one child for each submachine state, so that two
//! submachine states of one child type use two fields.

use syn::{Error, Ident, Type};

use crate::parse::SubmachineAttribute;

/// The child machine that a submachine state runs.
pub(crate) struct Submachine {
    /// The type of the child machine.
    pub(crate) machine: Type,

    /// The field of the machine that holds the child.
    pub(crate) field: Ident,
}

/// Returns the child machine of a submachine state, and reports each of the
/// keys `machine` and `field` that the attribute lacks.
///
/// A value that is not valid is a mistake that the parse stage reported, and
/// the check does not report the key again as missing. The result is `None` if
/// one of the keys is absent or not valid.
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
    })
}
