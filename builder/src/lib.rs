use proc_macro::TokenStream;
use quote::quote;
use syn::{
    AngleBracketedGenericArguments, Data, DataStruct, DeriveInput, GenericArgument, Ident,
    PathArguments, TypePath, parse_macro_input,
};

fn is_option(input: &syn::Type) -> bool {
    get_ty(input).is_some()
}

fn get_ty(input: &syn::Type) -> Option<&syn::Type> {
    let syn::Type::Path(TypePath { path, .. }) = input else {
        return None;
    };

    let syn::PathSegment {
        ident, arguments, ..
    } = path.segments.last()?;

    if ident != "Option" {
        return None;
    }

    if let PathArguments::AngleBracketed(AngleBracketedGenericArguments { args, .. }) = arguments
        && let GenericArgument::Type(ty) = args.first()?
    {
        Some(ty)
    } else {
        None
    }
}

#[proc_macro_derive(Builder)]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = input.ident;
    let builder_ident = Ident::new(&format!("{}Builder", ident), ident.span());

    let Data::Struct(DataStruct { fields, .. }) = input.data else {
        panic!("Unsupported data type")
    };

    let option_fields = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;
        let ty = &f.ty;

        if is_option(ty) {
            quote! {
                #ident: #ty
            }
        } else {
            quote! {
                #ident: Option<#ty>
            }
        }
    });

    let option_fields_none = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;

        quote! {
            #ident: None
        }
    });

    let call_setters = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;
        let ty = get_ty(&f.ty).unwrap_or(&f.ty);

        quote! {
            pub fn #ident(&mut self, #ident: #ty) -> &mut Self {
                self.#ident = Some(#ident);
                self
            }
        }
    });

    let call_build = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;

        if is_option(&f.ty) {
            quote! {
                #ident: self.#ident.clone()
            }
        } else {
            quote! {
                #ident: self.#ident.clone().ok_or(concat!(stringify!(#ident), " is not set"))?
            }
        }
    });

    quote! {
        struct #builder_ident {
            #(#option_fields),*
        }

        impl #builder_ident {
            #(#call_setters)*

            pub fn build(&mut self) -> Result<#ident, Box<dyn std::error::Error>> {
                Ok(#ident {
                    #(#call_build),*
                })
            }

        }

        impl #ident {
            pub fn builder() -> #builder_ident {
                #builder_ident {
                    #(#option_fields_none),*
                }
            }
        }
    }
    .into()
}
