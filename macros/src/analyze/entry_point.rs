//! The entry points of the machine.
//!
//! The key `entry_point` of the machine declares the type of the entry points,
//! and exactly one function of the block with the attribute `#[entry_point]`
//! maps each entry point to the target that the entry continues with.

use syn::{Error, Type};

use super::call::{Role, analyze_call};
use super::{Call, EventParameters, Names};
use crate::parse::{Function, Keyed};

/// The entry point type of a machine and the function that maps it.
pub(crate) struct EntryPoint {
    /// The type that the key `entry_point` declares.
    pub(crate) ty: Type,

    /// The call of the entry point function, or `None` if the machine has no
    /// valid one.
    pub(crate) call: Option<Call>,
}

/// Checks that the key `entry_point` and the attribute `#[entry_point]` go
/// together, and analyzes the entry point function.
///
/// The key declares the type of the entry points, and exactly one function of
/// the block maps them. The check reports a key without a function, a function
/// without the key, and each attribute after the first. A machine that has the
/// key keeps its entry point type, also if the function is missing, so that the
/// parents that name an entry point still compile.
pub(super) fn analyze_entry_point(
    key: Option<Keyed<Type>>,
    functions: &[Function],
    names: &Names,
    event: &mut EventParameters,
    errors: &mut Vec<Error>,
) -> Option<EntryPoint> {
    let attributes: Vec<_> = functions
        .iter()
        .flat_map(|function| {
            function
                .entry_point
                .iter()
                .map(move |attribute| (function, attribute))
        })
        .collect();

    for (_, attribute) in attributes.iter().skip(1) {
        errors.push(Error::new_spanned(
            attribute,
            "A machine has one entry point function. \
             Remove this attribute, or the attribute `#[entry_point]` of the other function.",
        ));
    }

    match (key, attributes.first()) {
        (Some(key), Some((function, _))) => Some(EntryPoint {
            call: analyze_call(
                &function.signature,
                Role::EntryPoint,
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
                "The key `entry_point` needs a function with the attribute `#[entry_point]`. \
                 Add the attribute to a function of the block, or remove the key.",
            ));

            Some(EntryPoint {
                ty: key.value,
                call: None,
            })
        }
        (None, Some((_, attribute))) => {
            errors.push(Error::new_spanned(
                attribute,
                "The attribute `entry_point` needs the key `entry_point`. \
                 Add `entry_point = Type` to `#[state_machine]`, or remove this attribute.",
            ));

            None
        }
        (None, None) => None,
    }
}
