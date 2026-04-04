use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Ident};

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

        quote! {
            #ident: Option<#ty>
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
        let ty = &f.ty;

        quote! {
            pub fn #ident(&mut self, #ident: #ty) -> &mut Self {
                self.#ident = Some(#ident);
                self
            }
        }
    });

    quote! {
        struct #builder_ident {
            #(#option_fields),*
        }

        impl #builder_ident {
            #(#call_setters)*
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
