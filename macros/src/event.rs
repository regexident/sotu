//! The implementation of `#[derive(Event)]`.
//!
//! The derive has the two stages that the other macros of this crate have.
//! [`analyze`] turns the syntax tree of the item into an [`EventModel`] and a
//! list of errors, and [`generate`] turns the model into the impls. The
//! generator never reads the syntax tree. Both stages work on `proc_macro2`
//! types, so unit tests run them without a compiler.
//!
//! Each variant of the enum gives one `From` impl and one `Carries` impl.
//! Both are generated for every variant that passes the analysis, also when
//! the analysis finds an error in another variant. In this way, one mistake
//! does not cause follow-up errors about missing impls. The enum as a whole
//! gives one `SubEvent` impl, which uses the same variants.

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{Data, DeriveInput, Error, Fields, Generics, Ident, Type, Variant, parse_quote};

// MARK: Model

/// The event enum as the generator needs it.
struct EventModel {
    ident: Ident,
    generics: Generics,
    carried: Vec<Carried>,
}

/// A variant that holds one payload.
struct Carried {
    variant: Ident,
    payload: Type,
}

/// The result of the analysis: the part of the enum that is valid and the
/// errors for the rest.
struct Analysis {
    model: EventModel,
    errors: Vec<Error>,
}

// MARK: Entry

/// Expands the derive for the item in `input`.
///
/// The result holds the impls for the variants that are valid, the `SubEvent`
/// impl if the enum has no error, and one `compile_error!` for each error.
pub(crate) fn expand(input: TokenStream) -> TokenStream {
    let input = match syn::parse2::<DeriveInput>(input) {
        Ok(input) => input,
        Err(error) => return error.into_compile_error(),
    };
    let analysis = analyze(&input);
    let mut tokens = generate(&analysis.model);

    if analysis.errors.is_empty() {
        tokens.extend(generate_sub_event(&analysis.model));
    }

    for error in analysis.errors {
        tokens.extend(error.into_compile_error());
    }

    tokens
}

// MARK: Analyze

/// Checks the item and collects the variants that the generator can use.
///
/// Every error that is found is reported, and each one is attached to the
/// item that causes it: the keyword and the name of an item that is not an
/// enum, a variant that has not exactly one unnamed field, or the second
/// occurrence of a type.
fn analyze(input: &DeriveInput) -> Analysis {
    let mut errors = Vec::new();
    let mut carried: Vec<Carried> = Vec::new();

    match &input.data {
        Data::Enum(data) => {
            for variant in &data.variants {
                let Some(payload) = single_unnamed_field(variant) else {
                    errors.push(Error::new_spanned(
                        variant,
                        "A variant of an event enum has exactly one unnamed field. \
                         Write this variant as `Name(Type)`.",
                    ));

                    continue;
                };

                if carried
                    .iter()
                    .any(|earlier| same_type(&earlier.payload, payload))
                {
                    errors.push(Error::new_spanned(
                        payload,
                        "An earlier variant already carries this type. \
                         Give each variant a different type.",
                    ));

                    continue;
                }

                carried.push(Carried {
                    variant: variant.ident.clone(),
                    payload: payload.clone(),
                });
            }
        }
        Data::Struct(data) => {
            let keyword = &data.struct_token;
            let ident = &input.ident;

            errors.push(not_an_enum(quote!(#keyword #ident)));
        }
        Data::Union(data) => {
            let keyword = &data.union_token;
            let ident = &input.ident;

            errors.push(not_an_enum(quote!(#keyword #ident)));
        }
    }

    let model = EventModel {
        ident: input.ident.clone(),
        generics: input.generics.clone(),
        carried,
    };

    Analysis { model, errors }
}

fn not_an_enum(item: TokenStream) -> Error {
    Error::new_spanned(
        item,
        "Only an enum can derive `Event`. Change this item to an enum.",
    )
}

/// Returns the type of the field of `variant` if the variant has exactly one
/// field and the field has no name.
fn single_unnamed_field(variant: &Variant) -> Option<&Type> {
    let Fields::Unnamed(fields) = &variant.fields else {
        return None;
    };
    let mut types = fields.unnamed.iter().map(|field| &field.ty);
    let payload = types.next()?;

    if types.next().is_some() {
        return None;
    }

    Some(payload)
}

/// Compares two types by their tokens.
///
/// Two paths that name the same type in different ways, such as `u32` and
/// `core::primitive::u32`, are different here. The compiler rejects the
/// resulting overlap of the impls.
fn same_type(left: &Type, right: &Type) -> bool {
    left.to_token_stream().to_string() == right.to_token_stream().to_string()
}

// MARK: Generate

// sotu[related submachine.events]
/// Generates the `From` and the `Carries` impl of each carried type.
///
/// The impls carry the generics of the enum, so that a generic event enum
/// works as well.
fn generate(model: &EventModel) -> TokenStream {
    let ident = &model.ident;
    let (impl_generics, type_generics, where_clause) = model.generics.split_for_impl();
    let impls = model.carried.iter().map(|carried| {
        let variant = &carried.variant;
        let payload = &carried.payload;

        quote! {
            #[automatically_derived]
            impl #impl_generics ::core::convert::From<#payload>
                for #ident #type_generics #where_clause
            {
                fn from(payload: #payload) -> Self {
                    Self::#variant(payload)
                }
            }

            #[automatically_derived]
            impl #impl_generics ::sotu::__private::Carries<#payload>
                for #ident #type_generics #where_clause
            {
                fn extract(self) -> ::core::result::Result<#payload, Self> {
                    match self {
                        Self::#variant(payload) => ::core::result::Result::Ok(payload),
                        // An enum with one variant has no other value, so the
                        // compiler finds this arm unreachable. The arm is
                        // needed in every other enum.
                        #[allow(unreachable_patterns)]
                        other => ::core::result::Result::Err(other),
                    }
                }
            }
        }
    });

    quote!(#(#impls)*)
}

// sotu[related submachine.events]
/// Generates the `SubEvent` impl for every parent that carries all field types.
///
/// The impl has one more type parameter than the enum, for the parent, and one
/// bound `Carries<T>` on it for each field type `T`. `project` hands the
/// parent value to each `extract` in turn and takes the first payload that
/// comes out. A miss gives the value back, so the probe moves the value and
/// needs neither `Clone` nor `Copy`. An enum without variants has no payload
/// to find, so its `project` returns every parent value, and its `embed` has
/// no value to convert.
///
/// The impl needs every variant of the enum. `expand` writes it only for an
/// enum without errors, because a partial impl would add errors about the
/// variants that the analysis left out.
fn generate_sub_event(model: &EventModel) -> TokenStream {
    let ident = &model.ident;
    let parent = Ident::new("__SotuParent", Span::call_site());
    let mut generics = model.generics.clone();

    generics.params.push(parse_quote!(#parent));

    let where_clause = generics.make_where_clause();

    for carried in &model.carried {
        let payload = &carried.payload;

        where_clause
            .predicates
            .push(parse_quote!(#parent: ::sotu::__private::Carries<#payload>));
    }

    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let (_, type_generics, _) = model.generics.split_for_impl();
    let probes = model.carried.iter().map(|carried| {
        let variant = &carried.variant;
        let payload = &carried.payload;

        quote! {
            let event = match <#parent as ::sotu::__private::Carries<#payload>>::extract(event) {
                ::core::result::Result::Ok(payload) => {
                    return ::core::result::Result::Ok(Self::#variant(payload));
                }
                ::core::result::Result::Err(event) => event,
            };
        }
    });
    let conversions = model.carried.iter().map(|carried| {
        let variant = &carried.variant;
        let payload = &carried.payload;

        quote! {
            Self::#variant(payload) => {
                <#parent as ::core::convert::From<#payload>>::from(payload)
            }
        }
    });

    quote! {
        #[automatically_derived]
        impl #impl_generics ::sotu::__private::SubEvent<#parent>
            for #ident #type_generics #where_clause
        {
            fn project(event: #parent) -> ::core::result::Result<Self, #parent> {
                #(#probes)*

                ::core::result::Result::Err(event)
            }

            fn embed(self) -> #parent {
                match self {
                    #(#conversions)*
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
