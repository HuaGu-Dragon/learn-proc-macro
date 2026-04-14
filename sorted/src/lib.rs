use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

#[proc_macro_attribute]
pub fn sorted(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::Item);

    if let syn::Item::Enum(e) = input {
        quote! {
            #e
        }
        .into()
    } else {
        let err = syn::Error::new(
            proc_macro2::Span::call_site(),
            "expected enum or match expression",
        )
        .to_compile_error();
        quote! {
            #input
            #err
        }
        .into()
    }
}
