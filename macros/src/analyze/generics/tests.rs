//! Unit tests of the generics of the `State` type.

use quote::ToTokens;
use syn::{Generics, ItemImpl, Type, parse_quote};

use super::state_generics;

/// Returns the generics of an `impl` block, with its `where` clause.
fn impl_generics(item: ItemImpl) -> Generics {
    item.generics
}

/// Returns the generics of the state for an `impl` block with `generics` and
/// fields of the types `fields`, as text.
fn generics_of(generics: Generics, fields: &[Type]) -> (String, String) {
    let types: Vec<&Type> = fields.iter().collect();
    let result = state_generics(&generics, &types);

    (
        result.to_token_stream().to_string(),
        result.where_clause.to_token_stream().to_string(),
    )
}

#[test]
fn state_without_fields_has_no_generics() {
    let generics: Generics = parse_quote!(<'a, T: Copy>);

    assert_eq!(generics_of(generics, &[]), (String::new(), String::new()));
}

#[test]
fn fields_that_mention_no_parameter_give_no_generics() {
    let generics: Generics = parse_quote!(<'a, T: Copy>);
    let fields = [parse_quote!(u32), parse_quote!(Vec<String>)];

    assert_eq!(
        generics_of(generics, &fields),
        (String::new(), String::new())
    );
}

#[test]
fn only_the_parameters_that_a_field_mentions_stay_with_their_bounds_and_in_order() {
    let generics: Generics = parse_quote!(<'a, 'b, T: Copy, U, V: Clone>);
    let fields = [parse_quote!(Vec<V>), parse_quote!(Cow<'b, str>)];

    assert_eq!(
        generics_of(generics, &fields),
        ("< 'b , V : Clone >".to_owned(), String::new())
    );
}

#[test]
fn parameter_in_a_nested_type_or_a_path_is_mentioned() {
    let generics: Generics = parse_quote!(<T, U: Iterator, V>);
    let fields = [
        parse_quote!(Option<Box<[T; 4]>>),
        parse_quote!(<U as Iterator>::Item),
    ];

    assert_eq!(
        generics_of(generics, &fields),
        ("< T , U : Iterator >".to_owned(), String::new())
    );
}

#[test]
fn constant_parameter_in_an_array_length_is_mentioned() {
    let generics: Generics = parse_quote!(<const N: usize, const M: usize>);
    let fields = [parse_quote!([u8; N])];

    assert_eq!(
        generics_of(generics, &fields),
        ("< const N : usize >".to_owned(), String::new())
    );
}

#[test]
fn bound_that_names_a_parameter_that_no_field_mentions_is_dropped_with_that_parameter() {
    let generics: Generics = parse_quote!(<T: Into<U> + Copy, U, V>);
    let fields = [parse_quote!(T)];

    // The enum would not use `U`, so `U` is left out, and the bound that names
    // it with it. The bound `Copy` names no parameter and stays.
    assert_eq!(
        generics_of(generics, &fields),
        ("< T : Copy >".to_owned(), String::new())
    );
}

#[test]
fn bound_that_names_only_kept_parameters_stays() {
    let generics: Generics = parse_quote!(<T: Into<U>, U>);
    let fields = [parse_quote!(T), parse_quote!(Vec<U>)];

    assert_eq!(
        generics_of(generics, &fields),
        ("< T : Into < U > , U >".to_owned(), String::new())
    );
}

#[test]
fn lifetime_bound_that_names_a_lifetime_that_no_field_mentions_is_dropped() {
    let dropped: Generics = parse_quote!(<'a: 'b, 'b, 'c>);
    let kept: Generics = parse_quote!(<'a: 'b, 'b, 'c>);

    assert_eq!(
        generics_of(dropped, &[parse_quote!(&'a str)]),
        ("< 'a >".to_owned(), String::new())
    );
    assert_eq!(
        generics_of(kept, &[parse_quote!(&'a &'b str)]),
        ("< 'a : 'b , 'b >".to_owned(), String::new())
    );
}

#[test]
fn where_predicate_that_names_a_dropped_parameter_is_dropped() {
    let generics = impl_generics(parse_quote!(
        impl<T, U, V> Lamp
        where
            T: Into<U>,
            V: Copy,
        {
        }
    ));
    let fields = [parse_quote!(T)];

    assert_eq!(
        generics_of(generics, &fields),
        ("< T >".to_owned(), String::new())
    );
}

#[test]
fn where_predicate_that_names_only_kept_parameters_stays() {
    let generics = impl_generics(parse_quote!(
        impl<I: Iterator, U> Lamp
        where
            I::Item: Copy,
            I: Clone,
            U: Default,
        {
        }
    ));
    let fields = [parse_quote!(Vec<I>)];

    assert_eq!(
        generics_of(generics, &fields),
        (
            "< I : Iterator >".to_owned(),
            "where I :: Item : Copy , I : Clone".to_owned()
        )
    );
}

#[test]
fn where_predicate_that_mentions_no_kept_parameter_is_dropped() {
    let generics = impl_generics(parse_quote!(
        impl<T, V> Lamp
        where
            V: Copy,
            u8: Copy,
        {
        }
    ));
    let fields = [parse_quote!(T)];

    assert_eq!(
        generics_of(generics, &fields),
        ("< T >".to_owned(), String::new())
    );
}

#[test]
fn where_predicate_on_lifetimes_stays_only_if_both_lifetimes_are_kept() {
    let generics = impl_generics(parse_quote!(
        impl<'a, 'b> Lamp where 'a: 'b {}
    ));

    assert_eq!(
        generics_of(generics.clone(), &[parse_quote!(&'a u8)]),
        ("< 'a >".to_owned(), String::new())
    );
    assert_eq!(
        generics_of(generics, &[parse_quote!(&'a &'b u8)]),
        ("< 'a , 'b >".to_owned(), "where 'a : 'b".to_owned())
    );
}

#[test]
fn chain_of_bounds_keeps_only_the_parameters_that_a_field_mentions() {
    let generics: Generics = parse_quote!(<A: Into<B>, B: Into<C>, C, D>);
    let fields = [parse_quote!(A), parse_quote!(B)];

    assert_eq!(
        generics_of(generics, &fields),
        ("< A : Into < B > , B >".to_owned(), String::new())
    );
}
