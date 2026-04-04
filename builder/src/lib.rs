use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Ident};

#[proc_macro_derive(Builder)]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = Ident::new(&format!("{}Builder", input.ident), input.ident.span());

    quote! {
        struct #ident {

        }
    }
    .into()
}
