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

use syn::{Error, Ident, ItemImpl};

use crate::parse::{Function, Syntax};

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

    /// The states of the machine in source order.
    pub(crate) states: Vec<State>,
}

/// A state that a function of the `impl` block defines.
pub(crate) struct State {
    /// The name of the variant of the state in the generated `State` type.
    pub(crate) variant: Ident,
}

// MARK: Analyze

/// Analyzes the syntax of a machine.
///
/// The errors of the parse stage come first in the result.
pub(crate) fn analyze(syntax: Syntax) -> Analysis {
    let Syntax {
        item,
        functions,
        mut errors,
    } = syntax;
    let mut states = Vec::new();

    for function in &functions {
        match analyze_state(function) {
            Ok(state) => states.push(state),
            Err(error) => errors.push(error),
        }
    }

    Analysis {
        model: Model { item, states },
        errors,
    }
}

fn analyze_state(function: &Function) -> Result<State, Error> {
    let function_name = &function.signature.ident;
    let Some(variant) = variant_name(function_name) else {
        return Err(Error::new(
            function_name.span(),
            "This function name does not give a valid state name. \
             Start the name with a letter, after any underscores.",
        ));
    };

    Ok(State { variant })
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
