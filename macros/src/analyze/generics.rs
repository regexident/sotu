//! The generic parameters of the `State` type.
//!
//! The `State` type declares exactly the parameters of the `impl` block that its
//! fields mention. A parameter that no field mentions would be an unused
//! parameter, which the compiler rejects, and a bound or a `where` clause does
//! not count as a use. A parameter that a field mentions has to be there. The
//! scan is syntactic: it reads the names in the tokens of the types, and it does
//! not resolve them.

use std::collections::HashSet;

use proc_macro2::{Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::{GenericParam, Generics, Token, Type, WhereClause, WherePredicate};

/// The names that some tokens mention.
#[derive(Default)]
struct Mentions {
    /// The identifiers, which can name a type parameter or a constant parameter.
    identifiers: HashSet<String>,

    /// The lifetimes, without the leading quote.
    lifetimes: HashSet<String>,
}

impl Mentions {
    fn of(tokens: TokenStream) -> Self {
        let mut mentions = Self::default();

        mentions.collect(tokens);

        mentions
    }

    fn collect(&mut self, tokens: TokenStream) {
        let mut trees = tokens.into_iter().peekable();

        while let Some(tree) = trees.next() {
            match tree {
                TokenTree::Punct(punct)
                    if punct.as_char() == '\'' && punct.spacing() == Spacing::Joint =>
                {
                    if let Some(TokenTree::Ident(name)) = trees.next() {
                        self.lifetimes.insert(name.to_string());
                    }
                }
                TokenTree::Ident(name) => {
                    self.identifiers.insert(name.to_string());
                }
                TokenTree::Group(group) => self.collect(group.stream()),
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }

    /// Returns whether the tokens mention the parameter.
    fn mention(&self, parameter: &GenericParam) -> bool {
        match parameter {
            GenericParam::Lifetime(lifetime) => self
                .lifetimes
                .contains(&lifetime.lifetime.ident.to_string()),
            GenericParam::Type(ty) => self.identifiers.contains(&ty.ident.to_string()),
            GenericParam::Const(constant) => self.identifiers.contains(&constant.ident.to_string()),
        }
    }
}

/// Returns whether each parameter that `mentions` names is kept, which is the
/// case if the tokens name no parameter at all.
fn names_only_kept(mentions: &Mentions, parameters: &[&GenericParam], kept: &[bool]) -> bool {
    parameters
        .iter()
        .zip(kept)
        .all(|(parameter, kept)| *kept || !mentions.mention(parameter))
}

/// Returns `parameter` without the bounds that name a parameter that is not
/// kept, and without a default.
fn trimmed(parameter: &GenericParam, parameters: &[&GenericParam], kept: &[bool]) -> GenericParam {
    let keeps = |tokens: TokenStream| names_only_kept(&Mentions::of(tokens), parameters, kept);

    match parameter {
        GenericParam::Lifetime(lifetime) => {
            let mut lifetime = lifetime.clone();

            lifetime.bounds = lifetime
                .bounds
                .into_iter()
                .filter(|bound| keeps(bound.to_token_stream()))
                .collect();

            GenericParam::Lifetime(lifetime)
        }
        GenericParam::Type(ty) => {
            let mut ty = ty.clone();

            ty.bounds = ty
                .bounds
                .into_iter()
                .filter(|bound| keeps(bound.to_token_stream()))
                .collect();
            ty.default = None;

            GenericParam::Type(ty)
        }
        GenericParam::Const(constant) => {
            let mut constant = constant.clone();

            constant.default = None;

            GenericParam::Const(constant)
        }
    }
}

/// Returns the generics of a `State` type whose fields have the types `fields`
/// in an `impl` block with the generics `generics`.
///
/// The result has each parameter that a field type mentions, and no other
/// parameter. The compiler rejects an enum with a parameter that no variant
/// uses, and a bound or a `where` clause does not count as a use. The result
/// keeps a bound of a kept parameter and a `where` predicate only if each
/// parameter that it names is kept, because a bound that names a missing
/// parameter would not compile. The impls of the traits have the full generics
/// of the block, so that they still have the dropped bounds. The result has no
/// generics if no field mentions a parameter.
pub(super) fn state_generics(generics: &Generics, fields: &[&Type]) -> Generics {
    let mut mentions = Mentions::default();

    for ty in fields {
        mentions.collect(ty.to_token_stream());
    }

    let parameters: Vec<&GenericParam> = generics.params.iter().collect();
    let kept: Vec<bool> = parameters
        .iter()
        .map(|parameter| mentions.mention(parameter))
        .collect();
    let params: Punctuated<GenericParam, Token![,]> = parameters
        .iter()
        .zip(&kept)
        .filter(|(_, kept)| **kept)
        .map(|(parameter, _)| trimmed(parameter, &parameters, &kept))
        .collect();

    if params.is_empty() {
        return Generics::default();
    }

    let kept_predicates: Punctuated<WherePredicate, Token![,]> = generics
        .where_clause
        .iter()
        .flat_map(|clause| clause.predicates.iter())
        .filter(|predicate| {
            let mentions = Mentions::of(predicate.to_token_stream());

            let names_a_kept = parameters
                .iter()
                .zip(&kept)
                .any(|(parameter, kept)| *kept && mentions.mention(parameter));

            names_a_kept && names_only_kept(&mentions, &parameters, &kept)
        })
        .cloned()
        .collect();

    Generics {
        lt_token: Some(<Token![<]>::default()),
        params,
        gt_token: Some(<Token![>]>::default()),
        where_clause: (!kept_predicates.is_empty()).then(|| WhereClause {
            where_token: <Token![where]>::default(),
            predicates: kept_predicates,
        }),
    }
}

#[cfg(test)]
mod tests;
