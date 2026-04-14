use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

#[proc_macro_attribute]
pub fn sorted(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::Item);

    let err = if let syn::Item::Enum(ref e) = input {
        check_sorted(e)
    } else {
        let err = syn::Error::new(
            proc_macro2::Span::call_site(),
            "expected enum or match expression",
        )
        .to_compile_error();

        quote! {
            #err
        }
    };

    quote! {
        #input
        #err
    }
    .into()
}

fn check_sorted(e: &syn::ItemEnum) -> proc_macro2::TokenStream {
    let mut array = Vec::with_capacity(e.variants.iter().size_hint().0);
    let mut current = "";

    for v in e.variants.iter() {
        let ident = v.ident.to_string();
        if &ident[..] < current {
            let idx = array.binary_search(&ident).unwrap_err();

            let err = syn::Error::new_spanned(
                &v.ident,
                format!("{ident} should sort before {}", array[idx]),
            )
            .into_compile_error();

            return quote! {#err};
        }

        array.push(ident);
        current = array.last().unwrap();
    }

    quote! {}
}
