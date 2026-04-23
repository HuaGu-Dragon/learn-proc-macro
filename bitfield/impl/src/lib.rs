use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

#[proc_macro_attribute]
pub fn bitfield(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::ItemStruct);

    let vis = input.vis;
    let ident = input.ident;

    let size = input.fields.iter().map(|f| {
        let ty = &f.ty;
        quote! {
            <#ty as Specifier>::BITS
        }
    });

    quote! {
        #[repr(C)]
        #vis struct #ident {
            data: [u8; (#(#size)+*) / 8],
        }
    }
    .into()
}
