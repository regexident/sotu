//! The mode of a machine.
//!
//! A machine is awaitable if a function that it uses is an `async fn`. The
//! machine uses a function if the engine can call it:
//!
//! - the function of a state, of a composite state or of a submachine state,
//!   which is a handler
//! - a function that the key `entry`, `exit` or `completion` of a state names
//! - a function with the attribute `#[choice]`
//! - the function with the attribute `#[effect]`
//! - the function that the key `recovery` names
//!
//! An `async fn` that no key names and that has no attribute is an ordinary
//! method, and the engine never calls it. It does not change the mode.
//!
//! The decision reads the signatures and does not depend on the rules for the
//! parameters. A function that breaks such a rule still counts, so that a
//! machine keeps its mode when the analysis reports an error. The expansion
//! then has no error that follows from a wrong mode.

use syn::Ident;

use super::Mode;
use crate::parse::{Function, Vertex};

/// Returns the mode that the functions of the machine decide. `recovery` is the
/// function that the key `recovery` names, if the machine has the key.
pub(super) fn of(functions: &[Function], recovery: Option<&Ident>) -> Mode {
    let find = |name: &Ident| {
        functions
            .iter()
            .find(|function| function.signature.ident == *name)
    };
    let mut used: Vec<&Function> = Vec::new();

    for function in functions {
        if !function.effect.is_empty() {
            used.push(function);
        }

        let keys = match &function.vertex {
            Some(Vertex::State(keys)) => keys,
            Some(Vertex::Composite(composite)) => &composite.keys,
            Some(Vertex::Submachine(submachine)) => &submachine.keys,
            // A choice function has no keys that name further functions.
            Some(Vertex::Choice { .. }) => {
                used.push(function);

                continue;
            }
            Some(Vertex::Final { .. }) | None => continue,
        };

        used.push(function);
        used.extend(
            [&keys.entry, &keys.exit, &keys.completion]
                .into_iter()
                .flatten()
                .filter_map(find),
        );
    }

    used.extend(recovery.and_then(find));

    if used
        .iter()
        .any(|function| function.signature.asyncness.is_some())
    {
        Mode::Awaitable
    } else {
        Mode::Blocking
    }
}
