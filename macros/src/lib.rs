//! Procedural macros for `sotu`.
//!
//! This crate generates state machines from annotated `impl` blocks. Depend on
//! the `sotu` crate and keep its `macros` feature enabled. Do not depend on this
//! crate directly, because its version must match the version of `sotu`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;

mod event;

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
