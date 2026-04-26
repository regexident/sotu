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
    machine::expand_state(item.into()).into()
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
