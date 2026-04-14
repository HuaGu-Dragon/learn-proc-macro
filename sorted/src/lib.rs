use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input,
    visit_mut::{self, VisitMut},
};

#[proc_macro_attribute]
pub fn sorted(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::Item);

    let err = if let syn::Item::Enum(ref e) = input {
        check_sorted(e.variants.iter().map(|v| &v.ident))
    } else {
        let err = syn::Error::new(
            proc_macro2::Span::call_site(),
            "expected enum or match expression",
        )
        .to_compile_error();

        quote! { #err }
    };

    quote! {
        #input
        #err
    }
    .into()
}

#[proc_macro_attribute]
pub fn check(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let mut input = parse_macro_input!(input as syn::ItemFn);

    let mut visitor = Visitor { error: vec![] };
    visitor.visit_item_fn_mut(&mut input);
    let errors = visitor.error.iter();

    quote! {
        #input
        #(#errors)*
    }
    .into()
}

struct Visitor {
    error: Vec<proc_macro2::TokenStream>,
}

impl VisitMut for Visitor {
    fn visit_expr_match_mut(&mut self, i: &mut syn::ExprMatch) {
        i.attrs.retain(|attr| !attr.path().is_ident("sorted"));

        let err = check_sorted(i.arms.iter().filter_map(|arm| get_ident(&arm.pat)));
        self.error.push(err);

        visit_mut::visit_expr_match_mut(self, i);
    }
}

fn get_ident(pat: &syn::Pat) -> Option<&syn::Ident> {
    match pat {
        // syn::Pat::Const(expr_const) => todo!(),
        // syn::Pat::Ident(pat_ident) => todo!(),
        // syn::Pat::Lit(expr_lit) => todo!(),
        // syn::Pat::Macro(expr_macro) => todo!(),
        // syn::Pat::Or(pat_or) => todo!(),
        // syn::Pat::Paren(pat_paren) => todo!(),
        // syn::Pat::Path(expr_path) => todo!(),
        // syn::Pat::Range(expr_range) => todo!(),
        // syn::Pat::Reference(pat_reference) => todo!(),
        // syn::Pat::Rest(pat_rest) => todo!(),
        // syn::Pat::Slice(pat_slice) => todo!(),
        syn::Pat::Struct(pat_struct) => pat_struct.path.get_ident(),
        // syn::Pat::Tuple(pat_tuple) => todo!(),
        syn::Pat::TupleStruct(pat_tuple_struct) => pat_tuple_struct.path.get_ident(),
        // syn::Pat::Type(pat_type) => todo!(),
        // syn::Pat::Verbatim(token_stream) => todo!(),
        // syn::Pat::Wild(pat_wild) => todo!(),
        _ => None,
    }
}

fn check_sorted<'a>(idents: impl Iterator<Item = &'a syn::Ident>) -> proc_macro2::TokenStream {
    let mut array = Vec::with_capacity(idents.size_hint().0);
    let mut current = "";

    for token in idents {
        let ident = token.to_string();
        if &ident[..] < current {
            let idx = array.binary_search(&ident).unwrap_err();

            let err = syn::Error::new_spanned(
                token,
                format!("{ident} should sort before {}", array[idx]),
            )
            .into_compile_error();

            return quote! { #err };
        }

        array.push(ident);
        current = array.last().unwrap();
    }

    quote! {}
}
