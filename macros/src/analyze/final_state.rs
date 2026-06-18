//! The rules for the function of a final state.
//!
//! A final state has no behavior and no outgoing transition. The function that
//! carries `#[final_state]` only gives the state its name, so that its
//! signature and its body have to be empty.

use quote::ToTokens;
use syn::{Error, ReturnType};

use crate::parse::Function;

// uml[impl sm.meta.final-state-no-outgoing]
/// Reports each parameter, the return type and the statements of the body of
/// the function of a final state, each at its own place.
///
/// The receiver is a parameter too. The function of a final state is never
/// called, so that nothing needs one of its parts.
pub(super) fn check(function: &Function, errors: &mut Vec<Error>) {
    for input in &function.signature.inputs {
        errors.push(refusal(input, "Remove this parameter."));
    }

    if let ReturnType::Type(_, ty) = &function.signature.output {
        errors.push(refusal(ty, "Remove the return type."));
    }

    if !function.body.stmts.is_empty() {
        errors.push(refusal(
            &function.body,
            "Remove the statements of the body.",
        ));
    }
}

/// Returns the error at `place` with the problem of a final state and the
/// action that corrects it.
fn refusal(place: impl ToTokens, action: &str) -> Error {
    Error::new_spanned(
        place,
        format!("A final state has no outgoing transitions and no behavior. {action}"),
    )
}
