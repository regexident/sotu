//! The first stage of `#[state_machine]`: tokens into a syntax model.
//!
//! The stage reads the attribute of the machine, the `impl` block and the
//! attributes of its functions. It decides only what the shape of the tokens
//! decides: the item is an inherent `impl` block, and the keys of an
//! attribute are known and not repeated. The meaning of the keys and the rules
//! for the functions belong to the next stage.
//!
//! The stage removes the attributes that this crate defines from the `impl`
//! block, so that the block can be written out again as the user wrote it.
//! An item that the stage cannot use is returned unchanged with its errors, so
//! that the errors are the only ones that the compiler reports.

use proc_macro2::{Span, TokenStream};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Attribute, Error, Expr, Ident, ImplItem, Item, ItemImpl, Meta, Signature, Token};

// MARK: Keys

/// The keys that `#[state_machine(...)]` accepts.
const MACHINE_KEYS: &[&str] = &["initial"];

/// The keys that `#[state(...)]` accepts.
const STATE_KEYS: &[&str] = &[];

// MARK: Model

/// The result of the stage.
pub(crate) enum Parsed {
    /// An inherent `impl` block that the next stage can analyze.
    ///
    /// The syntax is boxed because it is much larger than a rejected item.
    Impl(Box<Syntax>),

    /// An item that the next stage cannot use, with the reason.
    Rejected {
        item: TokenStream,
        errors: Vec<Error>,
    },
}

/// The `impl` block of a machine and the errors that the stage found in it.
pub(crate) struct Syntax {
    /// The keys of the attribute of the machine.
    pub(crate) arguments: Arguments,

    /// The block without the attributes that this crate defines.
    pub(crate) item: ItemImpl,

    /// The functions of the block that carry `#[state]`, in source order.
    pub(crate) functions: Vec<Function>,

    /// The errors in the attribute of the machine and in the attributes of
    /// its functions.
    pub(crate) errors: Vec<Error>,
}

/// The keys of `#[state_machine(...)]`.
pub(crate) struct Arguments {
    /// The place of the attribute, for the errors that belong to the attribute
    /// as a whole.
    pub(crate) span: Span,

    /// The value of the key `initial`, if the attribute has it.
    pub(crate) initial: Option<Expr>,
}

/// A function that carries `#[state]`.
pub(crate) struct Function {
    pub(crate) signature: Signature,
}

// MARK: Parse

/// Parses the attribute of the machine and the item that carries it.
pub(crate) fn parse(attribute: TokenStream, item: TokenStream) -> Parsed {
    let parsed = match syn::parse2::<Item>(item.clone()) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Parsed::Rejected {
                item,
                errors: vec![error],
            };
        }
    };
    let mut item_impl = match parsed {
        Item::Impl(item_impl) if item_impl.trait_.is_none() => item_impl,
        other => {
            return Parsed::Rejected {
                item,
                errors: vec![Error::new_spanned(
                    other,
                    "Expected an inherent `impl` block. \
                     Apply `#[state_machine]` to an `impl` block without a trait.",
                )],
            };
        }
    };
    let mut errors = Vec::new();

    let arguments = Arguments {
        span: Span::call_site(),
        initial: parse_entries(attribute, MACHINE_KEYS, &mut errors)
            .into_iter()
            .find(|entry| entry.key == "initial")
            .map(|entry| entry.value),
    };
    let mut functions = Vec::new();

    for member in &mut item_impl.items {
        let ImplItem::Fn(function) = member else {
            continue;
        };
        let mut is_state = false;

        function.attrs.retain(|attribute| {
            if !attribute.path().is_ident("state") {
                return true;
            }

            check_state_attribute(attribute, &mut errors);
            is_state = true;

            false
        });

        if is_state {
            functions.push(Function {
                signature: function.sig.clone(),
            });
        }
    }

    Parsed::Impl(Box::new(Syntax {
        arguments,
        item: item_impl,
        functions,
        errors,
    }))
}

/// Reports the keys of a `#[state]` attribute, which has none yet.
fn check_state_attribute(attribute: &Attribute, errors: &mut Vec<Error>) {
    match &attribute.meta {
        Meta::Path(_) => {}
        Meta::List(list) => {
            parse_entries(list.tokens.clone(), STATE_KEYS, errors);
        }
        Meta::NameValue(_) => errors.push(Error::new_spanned(
            attribute,
            "This attribute takes no value with `=`. Write `#[state]`.",
        )),
    }
}

// MARK: Entries

/// One `key = value` pair of an attribute.
struct Entry {
    key: Ident,
    value: Expr,
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let key = input.parse()?;

        input.parse::<Token![=]>()?;

        let value = input.parse()?;

        Ok(Self { key, value })
    }
}

/// Parses a list of `key = value` pairs and reports each key that is not in
/// `accepted` and each key that is repeated.
///
/// The entries that remain are returned in source order.
fn parse_entries(tokens: TokenStream, accepted: &[&str], errors: &mut Vec<Error>) -> Vec<Entry> {
    let entries = match Punctuated::<Entry, Token![,]>::parse_terminated.parse2(tokens) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(error);

            return Vec::new();
        }
    };
    let mut kept: Vec<Entry> = Vec::new();

    for entry in entries {
        let name = entry.key.to_string();

        if !accepted.contains(&name.as_str()) {
            errors.push(unknown_key(&entry.key, accepted));

            continue;
        }

        if kept.iter().any(|earlier| earlier.key == entry.key) {
            errors.push(Error::new(
                entry.key.span(),
                format!("Duplicate key `{name}`. Give each key one value only."),
            ));

            continue;
        }

        kept.push(entry);
    }

    kept
}

/// Returns the error for a key that an attribute does not accept.
///
/// The message lists the accepted keys. The same table that the parser matches
/// against gives the list.
fn unknown_key(key: &Ident, accepted: &[&str]) -> Error {
    let list = accepted
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let advice = if accepted.is_empty() {
        "This attribute has no keys.".to_owned()
    } else {
        format!("The accepted keys are {list}.")
    };

    Error::new(key.span(), format!("Unknown key `{key}`. {advice}"))
}

#[cfg(test)]
mod tests;
