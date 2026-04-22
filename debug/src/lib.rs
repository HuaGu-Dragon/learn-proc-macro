use std::collections::HashSet;

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input, parse_quote, visit::Visit};

#[proc_macro_derive(CustomDebug, attributes(debug))]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = input.ident;
    let syn::Data::Struct(syn::DataStruct { fields, .. }) = input.data else {
        panic!("Unsupported type")
    };

    let mut bounds: Vec<syn::LitStr> = vec![];
    for attr in input.attrs {
        if attr.path().is_ident("debug") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("bound") {
                    let bound = meta.value()?;
                    bounds.push(bound.parse()?);
                    return Ok(());
                }

                Err(meta.error("unrecognized debug"))
            })
            .unwrap();
        }
    }

    let generics = if bounds.is_empty() {
        add_trait_bounds(input.generics, &fields)
    } else {
        let mut generics = input.generics;
        for bound in bounds {
            let predicate: syn::WherePredicate = syn::parse_str(&bound.value()).unwrap();

            generics
                .make_where_clause()
                .predicates
                .push(parse_quote!(#predicate));
        }

        generics
    };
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

struct TypeVisitor {
    ty: HashSet<syn::Ident>,
    path: Vec<syn::TypePath>,
}

impl<'ast> Visit<'ast> for TypeVisitor {
    fn visit_type_path(&mut self, i: &'ast syn::TypePath) {
        if !i.path.segments.is_empty() {
            if let Some(ph) = i.path.segments.last()
                && ph.ident == "PhantomData"
            {
                return;
            }

            let first = &i.path.segments[0].ident;
            if self.ty.contains(first) {
                self.path.push(i.clone());
            }
        }

        syn::visit::visit_type_path(self, i);
    }
}

fn add_trait_bounds(mut generics: syn::Generics, fields: &syn::Fields) -> syn::Generics {
    let mut visitor = TypeVisitor {
        ty: generics.type_params().map(|t| &t.ident).cloned().collect(),
        path: vec![],
    };

    for field in fields {
        visitor.visit_field(field);
    }

    for path in visitor.path {
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#path: ::std::fmt::Debug));
    }

    generics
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
