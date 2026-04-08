use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    AngleBracketedGenericArguments, Data, DataStruct, DeriveInput, GenericArgument, Ident, LitStr,
    PathArguments, TypePath, parse_macro_input,
};

fn is_option(input: &syn::Type) -> bool {
    get_inner_ty(input, |ident| ident == "Option").is_some()
}

fn is_wrap_ty<F>(input: &syn::Type, wrap: F) -> bool
where
    F: Fn(&Ident) -> bool,
{
    get_inner_ty(input, wrap).is_some()
}

fn get_inner_ty<F>(input: &syn::Type, wrap: F) -> Option<&syn::Type>
where
    F: FnOnce(&Ident) -> bool,
{
    let syn::Type::Path(TypePath { path, .. }) = input else {
        return None;
    };

    let syn::PathSegment {
        ident, arguments, ..
    } = path.segments.last()?;

    if !wrap(ident) {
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

fn get_each_method_ident(f: &syn::Field) -> syn::Result<Option<Ident>> {
    let mut each = None;
    for attr in f.attrs.iter() {
        if attr.path().is_ident("builder") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("each") {
                    let value = meta.value()?;

                    let s: LitStr = value.parse()?;
                    each = Some(s);

                    Ok(())
                } else {
                    Err(syn::Error::new_spanned(
                        attr.meta.clone(),
                        "expected `builder(each = \"...\")`",
                    ))
                }
            })?;
        }
    }

    Ok(each.map(|e| format_ident!("{}", e.value())))
}

#[proc_macro_derive(Builder, attributes(builder))]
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
                #ident: ::std::option::Option<#ty>
            }
        }
    });

    let option_fields_none = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;

        quote! {
            #ident: ::std::option::Option::None
        }
    });

    let call_setters = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = f.ident.as_ref().expect("unsupported");
        let ty = get_inner_ty(&f.ty, |ident| ident == "Option").unwrap_or(&f.ty);

        let setters = quote! {
            pub fn #ident(&mut self, #ident: #ty) -> &mut Self {
                self.#ident = ::std::option::Option::Some(#ident);
                self
            }
        };

        match get_each_method_ident(f) {
            Ok(Some(method_ident)) => {
                let vec_ty = get_inner_ty(ty, |ident| ident == "Vec").unwrap_or(&f.ty);

                if ident != &method_ident {
                    quote! {
                        pub fn #method_ident(&mut self, #method_ident: #vec_ty) -> &mut Self {
                            if let ::std::option::Option::Some(ref mut value) = self.#ident {
                                value.push(#method_ident);
                            } else {
                                self.#ident = ::std::option::Option::Some(vec![#method_ident]);
                            }
                            self
                        }

                        #setters
                    }
                } else {
                    quote! {
                        #setters
                    }
                }
            }

            Ok(None) => quote! { #setters },
            Err(e) => e.into_compile_error(),
        }
    });

    let call_build = fields.iter().map(|f| {
        // TODO: Field of tuple struct have no name
        let ident = &f.ident;

        if is_option(&f.ty) {
            quote! {
                #ident: self.#ident.clone()
            }
        } else if is_wrap_ty(&f.ty, |ident| ident == "Vec") {
            quote! {
                #ident: self.#ident.clone().unwrap_or_default()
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

            pub fn build(&mut self) -> ::std::result::Result<#ident, ::std::boxed::Box<dyn std::error::Error>> {
                ::std::result::Result::Ok(#ident {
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
