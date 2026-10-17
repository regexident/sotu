//! Unit tests of the analysis and the generation of `#[derive(Event)]`.
//!
//! The tests parse source text with `syn` outside a compiler run. The
//! `span-locations` feature of `proc-macro2` makes the span of an error report
//! the source text that it covers. An assertion on that text shows the item
//! that the error is attached to.

use quote::quote;
use syn::Error;

use super::{Analysis, analyze, expand, generate};

const NOT_AN_ENUM: &str = "Only an enum can derive `Event`. Change this item to an enum.";
const WRONG_FIELDS: &str = "A variant of an event enum has exactly one unnamed field. \
                            Write this variant as `Name(Type)`.";
const DUPLICATE_TYPE: &str = "An earlier variant already carries this type. \
                              Give each variant a different type.";

fn analyze_source(source: &str) -> Analysis {
    analyze(&syn::parse_str(source).expect("the test source parses"))
}

/// Returns the message of `error` and the source text that its span covers.
fn located(error: &Error) -> (String, Option<String>) {
    (error.to_string(), error.span().source_text())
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
fn enum_without_variants_is_accepted_and_generates_only_the_sub_event_impl() {
    let analysis = analyze_source("enum Silent {}");
    let output = expand(quote! { enum Silent {} });
    let expected = quote! {
        #[automatically_derived]
        impl<__SotuParent> ::sotu::__private::SubEvent<__SotuParent> for Silent {
            fn project(event: __SotuParent) -> ::core::result::Result<Self, __SotuParent> {
                ::core::result::Result::Err(event)
            }

            fn embed(self) -> __SotuParent {
                match self {}
            }
        }
    };

    assert!(analysis.errors.is_empty());
    assert!(analysis.model.carried.is_empty());
    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn sub_event_impl_probes_each_type_in_order_and_adds_the_bounds_to_the_generics() {
    let output = expand(quote! {
        enum Batch<'a, T: Clone> where T: Copy {
            Many(Vec<T>),
            Name(&'a str),
        }
    })
    .to_string();
    // The payload types are interpolated, so that the tokens next to a `>` have
    // the same spacing as in the generated code.
    let many = quote!(Vec<T>);
    let name = quote!(&'a str);
    let expected = quote! {
        #[automatically_derived]
        impl<'a, T: Clone, __SotuParent> ::sotu::__private::SubEvent<__SotuParent>
            for Batch<'a, T>
        where
            T: Copy,
            __SotuParent: ::sotu::__private::Carries<#many>,
            __SotuParent: ::sotu::__private::Carries<#name>
        {
            fn project(event: __SotuParent) -> ::core::result::Result<Self, __SotuParent> {
                let event = match <__SotuParent as ::sotu::__private::Carries<#many>>::extract(event) {
                    ::core::result::Result::Ok(payload) => {
                        return ::core::result::Result::Ok(Self::Many(payload));
                    }
                    ::core::result::Result::Err(event) => event,
                };
                let event = match <__SotuParent as ::sotu::__private::Carries<#name>>::extract(event) {
                    ::core::result::Result::Ok(payload) => {
                        return ::core::result::Result::Ok(Self::Name(payload));
                    }
                    ::core::result::Result::Err(event) => event,
                };

                ::core::result::Result::Err(event)
            }

            fn embed(self) -> __SotuParent {
                match self {
                    Self::Many(payload) => {
                        <__SotuParent as ::core::convert::From<#many>>::from(payload)
                    }
                    Self::Name(payload) => {
                        <__SotuParent as ::core::convert::From<#name>>::from(payload)
                    }
                }
            }
        }
    }
    .to_string();

    assert!(output.ends_with(&expected));
}

#[test]
fn generic_enum_repeats_its_generics_on_each_impl() {
    let output = generate(
        &analyze_source("enum Batch<'a, T: Clone> where T: Copy { Many(Vec<T>), Name(&'a str) }")
            .model,
    );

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

// MARK: Item that is not an enum

#[test]
fn struct_is_rejected_at_its_keyword_and_name() {
    let analysis = analyze_source("pub struct Payload { value: u8 }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (NOT_AN_ENUM.to_owned(), Some("struct Payload".to_owned()))
    );
    assert!(analysis.model.carried.is_empty());
}

#[test]
fn union_is_rejected_at_its_keyword_and_name() {
    let analysis = analyze_source("union Bits { whole: u32, half: u16 }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (NOT_AN_ENUM.to_owned(), Some("union Bits".to_owned()))
    );
}

// MARK: Variant with the wrong fields

#[test]
fn variant_without_fields_is_rejected_at_the_variant() {
    let analysis = analyze_source("enum Command { Start(Start), Idle, Stop(Stop) }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (WRONG_FIELDS.to_owned(), Some("Idle".to_owned()))
    );
}

#[test]
fn variant_with_named_fields_is_rejected_at_the_variant() {
    let analysis = analyze_source("enum Command { Move { x: u8 } }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (WRONG_FIELDS.to_owned(), Some("Move { x: u8 }".to_owned()))
    );
}

#[test]
fn variant_with_two_unnamed_fields_is_rejected_at_the_variant() {
    let analysis = analyze_source("enum Command { Pair(u8, u16) }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (WRONG_FIELDS.to_owned(), Some("Pair(u8, u16)".to_owned()))
    );
}

#[test]
fn variant_with_an_empty_field_list_is_rejected_at_the_variant() {
    let analysis = analyze_source("enum Command { Nothing() }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (WRONG_FIELDS.to_owned(), Some("Nothing()".to_owned()))
    );
}

// MARK: Variants with the same type

#[test]
fn second_variant_with_the_same_type_is_rejected_at_its_type() {
    let analysis = analyze_source("enum Command { Start(u32), Stop(u32) }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (DUPLICATE_TYPE.to_owned(), Some("u32".to_owned()))
    );
    assert_eq!(
        carried_names(&analysis),
        [("Start".to_owned(), "u32".to_owned())]
    );
}

#[test]
fn types_that_differ_only_in_spacing_are_the_same_type() {
    let analysis = analyze_source("enum Command { Start(Vec<u8>), Stop(Vec < u8 >) }");

    assert_eq!(analysis.errors.len(), 1);
    assert_eq!(
        located(&analysis.errors[0]),
        (DUPLICATE_TYPE.to_owned(), Some("Vec < u8 >".to_owned()))
    );
}

// MARK: Several errors

#[test]
fn every_error_is_reported_and_valid_variants_still_get_impls() {
    let analysis = analyze_source("enum Command { Idle, Start(u8), Stop(u8), Move { x: u8 } }");

    assert_eq!(
        analysis
            .errors
            .iter()
            .map(located)
            .collect::<Vec<(String, Option<String>)>>(),
        [
            (WRONG_FIELDS.to_owned(), Some("Idle".to_owned())),
            (DUPLICATE_TYPE.to_owned(), Some("u8".to_owned())),
            (WRONG_FIELDS.to_owned(), Some("Move { x: u8 }".to_owned())),
        ]
    );
    assert_eq!(
        carried_names(&analysis),
        [("Start".to_owned(), "u8".to_owned())]
    );
}

#[test]
fn expansion_of_an_enum_with_an_error_holds_the_valid_impls_and_the_error() {
    let output = expand(quote! {
        enum Command {
            Idle,
            Start(u8),
        }
    })
    .to_string();
    let impls = quote! {
        #[automatically_derived]
        impl ::core::convert::From<u8> for Command {
            fn from(payload: u8) -> Self {
                Self::Start(payload)
            }
        }

        #[automatically_derived]
        impl ::sotu::__private::Carries<u8> for Command {
            fn extract(self) -> ::core::result::Result<u8, Self> {
                match self {
                    Self::Start(payload) => ::core::result::Result::Ok(payload),
                    #[allow(unreachable_patterns)]
                    other => ::core::result::Result::Err(other),
                }
            }
        }
    }
    .to_string();

    assert!(output.starts_with(&impls));
    assert!(output.ends_with(&format!("compile_error ! {{ {WRONG_FIELDS:?} }}")));
    assert!(!output.contains("SubEvent"));
}
