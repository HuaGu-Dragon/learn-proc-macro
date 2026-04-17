use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(CustomDebug, attributes(debug))]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = input.ident;
    let syn::Data::Struct(syn::DataStruct { fields, .. }) = input.data else {
        panic!("Unsupported type")
    };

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
        impl ::std::fmt::Debug for #ident {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!(#ident))
                    #(.#fields)*
                    .finish()
            }
        }
    }
    .into()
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
