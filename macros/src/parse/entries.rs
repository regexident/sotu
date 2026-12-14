//! The reading of the keys of an attribute.
//!
//! The functions of this module turn the tokens of an attribute into entries,
//! one for each key, and report every mistake in the list. An entry that the
//! parser cannot use does not stop the list, so that one mistake does not hide
//! the keys after it.

use proc_macro2::{Spacing, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};
use syn::{Error, Ident, Token};

use super::{Key, Refusal};

/// One key of an attribute with the setting that its value gives.
pub(super) struct Entry<Setting> {
    pub(super) key: Ident,

    /// The setting, or `None` if the value is not valid. The stage has then
    /// reported the value already.
    pub(super) setting: Option<Setting>,
}

/// Parses a list of keys with their values and reports each key that is not in
/// `keys`, each key that is repeated, and each value that is not valid.
///
/// The entries that remain are returned in source order. The errors are in
/// source order too. The parser reads the tokens of an entry that it cannot use
/// as far as the next comma, so that the keys after it are still checked.
pub(super) fn parse_entries<Setting>(
    tokens: TokenStream,
    keys: &[Key<Setting>],
    errors: &mut Vec<Error>,
) -> Vec<Entry<Setting>> {
    parse_refusing(tokens, keys, None, errors)
}

/// Parses a list of keys as `parse_entries` does, and reports each key that
/// `refusal` names with the message of the refusal instead of the message for
/// an unknown key.
pub(super) fn parse_refusing<Setting>(
    tokens: TokenStream,
    keys: &[Key<Setting>],
    refusal: Option<&Refusal>,
    errors: &mut Vec<Error>,
) -> Vec<Entry<Setting>> {
    let found = match (|input: ParseStream| Ok(read_entries(input, keys))).parse2(tokens) {
        Ok(found) => found,
        Err(error) => {
            errors.push(error);

            return Vec::new();
        }
    };
    let mut kept: Vec<Entry<Setting>> = Vec::new();

    for read in found {
        let (key, setting) = match read {
            Read::Known(key, setting) => (key, Some(setting)),
            Read::Malformed(key, error) => {
                errors.push(error);

                (key, None)
            }
            Read::Unknown(key) => {
                errors.push(
                    refusal
                        .and_then(|refusal| refusal.error(&key))
                        .unwrap_or_else(|| unknown_key(&key, keys)),
                );

                continue;
            }
            Read::Stray(error) => {
                errors.push(error);

                continue;
            }
        };

        if kept.iter().any(|earlier| earlier.key == key) {
            errors.push(Error::new(
                key.span(),
                format!("Duplicate key `{key}`. Give each key one value only."),
            ));

            continue;
        }

        kept.push(Entry { key, setting });
    }

    kept
}

/// An item of a list of keys, as the parser reads it.
enum Read<Setting> {
    /// A key of the table with the setting that its value gives.
    Known(Ident, Setting),

    /// A key of the table whose value is not valid, with the error.
    Malformed(Ident, Error),

    /// A key that the table does not have.
    Unknown(Ident),

    /// Tokens that are no key, or that follow a value without a comma.
    Stray(Error),
}

/// Reads the keys with their values.
///
/// An entry that the parser cannot use does not stop the list. The parser skips
/// to the next comma and reads on, so that one mistake does not hide the keys
/// after it or give the analysis a missing key that the user wrote.
fn read_entries<Setting>(input: ParseStream, keys: &[Key<Setting>]) -> Vec<Read<Setting>> {
    let mut found = Vec::new();

    while !input.is_empty() {
        match input.parse::<Ident>() {
            Err(error) => found.push(Read::Stray(error)),
            Ok(key) => match keys.iter().find(|candidate| key == candidate.name) {
                Some(known) => match (known.parse)(input) {
                    Ok(setting) => {
                        found.push(Read::Known(key, setting));

                        if !input.is_empty() && !input.peek(Token![,]) {
                            found.push(Read::Stray(input.error("expected `,`")));
                        }
                    }
                    Err(error) => found.push(Read::Malformed(key, error)),
                },
                None => found.push(Read::Unknown(key)),
            },
        }

        // The cursor can rest inside the entry, after an error or after the
        // value of an unknown key.
        skip_entry(input);
    }

    found
}

/// Reads the tokens up to the end of the entry: the next comma that is not
/// inside a pair of angle brackets, or the end of the input. The comma is read
/// too.
///
/// A value such as `Type<A, B>` has a comma that does not end the entry.
/// The angle brackets are no delimiters of a group, so that the function
/// counts them. A `>` that belongs to `->` or `=>` does not count.
fn skip_entry(input: ParseStream) {
    let mut depth = 0_usize;
    let mut joined = false;

    while let Ok(tree) = input.parse::<TokenTree>() {
        let mut arrow = false;

        if let TokenTree::Punct(punct) = &tree {
            match punct.as_char() {
                ',' if depth == 0 => break,
                '<' => depth += 1,
                '>' if !joined => depth = depth.saturating_sub(1),
                '-' | '=' => arrow = punct.spacing() == Spacing::Joint,
                _ => {}
            }
        }

        joined = arrow;
    }
}

/// Returns the error for a key that an attribute does not accept.
///
/// The message lists the accepted keys. The same table that the parser matches
/// against gives the list.
fn unknown_key<Setting>(key: &Ident, keys: &[Key<Setting>]) -> Error {
    let list = keys
        .iter()
        .map(|key| format!("`{}`", key.name))
        .collect::<Vec<_>>()
        .join(", ");
    let advice = if keys.is_empty() {
        "This attribute has no keys.".to_owned()
    } else {
        format!("The accepted keys are {list}.")
    };

    Error::new(key.span(), format!("Unknown key `{key}`. {advice}"))
}
