use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input, parse_quote};

#[proc_macro_derive(CustomDebug, attributes(debug))]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = input.ident;
    let syn::Data::Struct(syn::DataStruct { fields, .. }) = input.data else {
        panic!("Unsupported type")
    };
    let generics = add_trait_bounds(input.generics, &fields);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let fields = fields.into_iter().map(|f| {
        let ident = &f.ident;
        let format = get_each_method_ident(&f);

        if let Some(format) = format {
            quote! {
                field(stringify!(#ident), &format_args!(#format, &self.#ident))
            }
        } else {
            quote! {
                field(stringify!(#ident), &self.#ident)
            }
        }
    });

    quote! {
        impl #impl_generics ::std::fmt::Debug for #ident #ty_generics #where_clause {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!(#ident))
                    #(.#fields)*
                    .finish()
            }
        }
    }
    .into()
}

fn add_trait_bounds(mut generics: syn::Generics, fields: &syn::Fields) -> syn::Generics {
    for param in &mut generics.params {
        if let syn::GenericParam::Type(ref mut type_param) = *param
            && !fields
                .iter()
                .filter_map(|f| get_inner_ty(&f.ty, |ident| ident == "PhantomData"))
                .any(|t| t == &type_param.ident)
        {
            type_param.bounds.push(parse_quote!(::std::fmt::Debug));
        }
    }
    generics
}

fn get_inner_ty<F>(input: &syn::Type, wrap: F) -> Option<&syn::Ident>
where
    F: FnOnce(&syn::Ident) -> bool,
{
    let syn::Type::Path(syn::TypePath { path, .. }) = input else {
        return None;
    };

    let syn::PathSegment {
        ident, arguments, ..
    } = path.segments.last()?;

    if !wrap(ident) {
        return None;
    }

    if let syn::PathArguments::AngleBracketed(syn::AngleBracketedGenericArguments { args, .. }) =
        arguments
        && let syn::GenericArgument::Type(syn::Type::Path(syn::TypePath { path, .. })) =
            args.first()?
    {
        path.get_ident()
    } else {
        None
    }
}

fn get_each_method_ident(f: &syn::Field) -> Option<String> {
    for attr in f.attrs.iter() {
        if let syn::Meta::NameValue(syn::MetaNameValue { path, value, .. }) = &attr.meta
            && path.is_ident("debug")
        {
            let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(lit),
                ..
            }) = value
            else {
                panic!("Unexpected value type for debug attribute")
            };

            return Some(lit.value());
        }
    }

    None
}
