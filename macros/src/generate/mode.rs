//! The tokens in which the blocking and the awaitable impl of `Behavior`
//! differ.
//!
//! The two impls have the same methods in the same order, and each arm is one
//! call of a function of the user. They differ in the path of the trait, in the
//! keyword `async` and the lifetimes of each method, and in the `.await` after
//! each call of an `async fn`. The generator writes both impls with these
//! tokens, so that there is one generator and not two.

use proc_macro2::{Span, TokenStream};
use quote::quote;

use crate::analyze::{Call, Mode, Model};

/// Returns the path of the trait `Behavior` of the mode of the machine.
pub(super) fn behavior_path(model: &Model) -> TokenStream {
    match model.mode {
        Mode::Blocking => quote!(::sotu::__private::blocking::Behavior),
        Mode::Awaitable => quote!(::sotu::__private::awaitable::Behavior),
    }
}

/// Returns the path of the type `Uninitialized` of the mode of the machine.
pub(super) fn uninitialized_path(model: &Model) -> TokenStream {
    match model.mode {
        Mode::Blocking => quote!(::sotu::__private::blocking::Uninitialized),
        Mode::Awaitable => quote!(::sotu::__private::awaitable::Uninitialized),
    }
}

/// What a method of `Behavior` has in front of its parameters.
pub(super) struct Prefix {
    /// The keyword `async` with the attribute that allows `unused_async`, in
    /// an awaitable machine.
    ///
    /// A machine in which only some of the functions are `async fn` has
    /// methods without an `.await`. The trait requires each method to be an
    /// `async fn`, and the user cannot change that. The lint `unused_async`
    /// of Clippy is in the group `pedantic`. Clippy skips most code from a
    /// macro, but the attribute does not depend on that. It makes sure that a
    /// user crate which enables the lint gets no warning for code that it did
    /// not write.
    pub(super) asyncness: Option<TokenStream>,

    /// The lifetime parameters of the method, in an awaitable machine.
    ///
    /// The context type of an `async fn` of the impl names these lifetimes. The
    /// compiler rejects the anonymous form that the trait uses, see
    /// [`context_type`](super::context_type).
    pub(super) generics: Option<TokenStream>,
}

/// Returns the keyword and the lifetime parameters that each method of the
/// impl has in the mode of the machine.
pub(super) fn prefix(model: &Model) -> Prefix {
    match model.mode {
        Mode::Blocking => Prefix {
            asyncness: None,
            generics: None,
        },
        Mode::Awaitable => Prefix {
            asyncness: Some(quote!(#[allow(clippy::unused_async)] async)),
            generics: Some(quote!(<'ctx, 'data: 'ctx>)),
        },
    }
}

/// Returns the tokens that follow the call of the function of `call`: the
/// `.await` for an `async fn`, and nothing for a plain function.
///
/// The tokens have the place `span`, which is the place of the whole call.
pub(super) fn awaiting(call: &Call, span: Span) -> Option<TokenStream> {
    call.asynchronous
        .then(|| quote::quote_spanned!(span=> .await))
}
