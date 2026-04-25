//! Unit tests of the analysis and the generation of `#[derive(Event)]`.
//!
//! The tests parse source text with `syn` outside a compiler run.

use quote::quote;

use super::{Analysis, analyze, expand};

fn analyze_source(source: &str) -> Analysis {
    analyze(&syn::parse_str(source).expect("the test source parses"))
}

fn carried_names(analysis: &Analysis) -> Vec<(String, String)> {
    analysis
        .model
        .carried
        .iter()
        .map(|carried| {
            let payload = &carried.payload;

            (carried.variant.to_string(), quote!(#payload).to_string())
        })
        .collect()
}

// MARK: Accepted input

#[test]
fn enum_with_distinct_single_field_variants_carries_each_field() {
    let analysis = analyze_source("enum Command { Start(Start), Stop(Stop), Count(u32) }");

    assert!(analysis.errors.is_empty());
    assert_eq!(
        carried_names(&analysis),
        [
            ("Start".to_owned(), "Start".to_owned()),
            ("Stop".to_owned(), "Stop".to_owned()),
            ("Count".to_owned(), "u32".to_owned()),
        ]
    );
}

#[test]
fn enum_without_variants_is_accepted_and_generates_nothing() {
    let analysis = analyze_source("enum Silent {}");
    let input = quote! { enum Silent {} };

    assert!(analysis.errors.is_empty());
    assert!(analysis.model.carried.is_empty());
    assert!(expand(input).is_empty());
}

#[test]
fn generic_enum_repeats_its_generics_on_each_impl() {
    let output = expand(quote! {
        enum Batch<'a, T: Clone> where T: Copy {
            Many(Vec<T>),
            Name(&'a str),
        }
    });

    let expected = quote! {
        #[automatically_derived]
        impl<'a, T: Clone> ::core::convert::From<Vec<T> > for Batch<'a, T> where T: Copy {
            fn from(payload: Vec<T>) -> Self {
                Self::Many(payload)
            }
        }

        #[automatically_derived]
        impl<'a, T: Clone> ::sotu::__private::Carries<Vec<T> > for Batch<'a, T> where T: Copy {
            fn extract(self) -> ::core::result::Result<Vec<T>, Self> {
                match self {
                    Self::Many(payload) => ::core::result::Result::Ok(payload),
                    #[allow(unreachable_patterns)]
                    other => ::core::result::Result::Err(other),
                }
            }
        }

        #[automatically_derived]
        impl<'a, T: Clone> ::core::convert::From<&'a str> for Batch<'a, T> where T: Copy {
            fn from(payload: &'a str) -> Self {
                Self::Name(payload)
            }
        }

        #[automatically_derived]
        impl<'a, T: Clone> ::sotu::__private::Carries<&'a str> for Batch<'a, T> where T: Copy {
            fn extract(self) -> ::core::result::Result<&'a str, Self> {
                match self {
                    Self::Name(payload) => ::core::result::Result::Ok(payload),
                    #[allow(unreachable_patterns)]
                    other => ::core::result::Result::Err(other),
                }
            }
        }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn types_with_different_arguments_are_different_types() {
    let analysis = analyze_source("enum Command { Start(Vec<u8>), Stop(Vec<u16>) }");

    assert!(analysis.errors.is_empty());
    assert_eq!(
        carried_names(&analysis),
        [
            ("Start".to_owned(), "Vec < u8 >".to_owned()),
            ("Stop".to_owned(), "Vec < u16 >".to_owned()),
        ]
    );
}
