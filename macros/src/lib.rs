//! Procedural macros for `sotu`.
//!
//! This crate generates state machines from annotated `impl` blocks. Depend on
//! the `sotu` crate and keep its `macros` feature enabled. Do not depend on this
//! crate directly, because its version must match the version of `sotu`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;

mod analyze;
mod event;
mod generate;
mod machine;
mod parse;

/// Generates a state machine from an inherent `impl` block.
///
/// The attribute applies to an `impl` block without a trait. The functions of
/// the block that carry [`state`] are the states of the machine. The attribute
/// keeps the block as it is, with the attributes of this crate removed.
///
/// The key `initial` is required. Its value is an expression that converts
/// into a `Target` of the machine, such as `State::Idle`.
///
/// The attribute generates these items next to the block:
///
/// - the enum `State`, with one variant for each state
/// - `From<State>` for `Target`, so that `State::Idle.into()` is a target
/// - the impls of `Machine`, `StateNode` and `blocking::Behavior`
/// - the function `state_machine`, which makes an `Uninitialized` machine in a
///   `const` context
///
/// The name of a variant is the name of its function in `PascalCase`.
///
/// A state function is a handler. It takes an optional receiver, `&self` or
/// `&mut self`, and an optional parameter `event: &Type`. The type of the
/// events of the machine is the type in the first such parameter. The handler
/// returns an `Outcome<Self>`.
///
/// The attribute reports each problem that it finds in the block or in the
/// attributes, and keeps the block, so that the compiler also reports the
/// errors in the code of the user.
///
/// The generated code names the library through the crate `sotu`, so the crate
/// that uses the attribute must depend on `sotu` under that name.
#[proc_macro_attribute]
pub fn state_machine(attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand(attribute.into(), item.into()).into()
}

/// Marks a function of an `impl` block as a state of the machine.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn state(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("state", item.into()).into()
}

/// Marks a function of an `impl` block as the effect function of the machine.
///
/// The machine declares the effect type with the key `effect` of
/// [`state_machine`], and exactly one function of the block carries this
/// attribute. The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn effect(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("effect", item.into()).into()
}

/// Derives `From` and `Carries` for each type that an event enum holds.
///
/// The derive applies to an enum in which each variant has exactly one unnamed
/// field, and no two variants have the same field type. For each field type
/// `T`, the derive writes `From<T>` for the enum and `Carries<T>` for the
/// enum. The enum can have generic parameters, and it can have no variant.
///
/// The derive reports each of these problems at the item that causes it:
///
/// - The item is not an enum.
/// - A variant does not have exactly one unnamed field.
/// - A variant has the same field type as an earlier variant.
///
/// The generated code names the trait `Carries` through the crate `sotu`, so
/// the crate that uses the derive must depend on `sotu` under that name.
#[proc_macro_derive(Event)]
pub fn derive_event(input: TokenStream) -> TokenStream {
    event::expand(input.into()).into()
}
