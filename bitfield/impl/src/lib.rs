use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{parse_macro_input, spanned::Spanned};

#[proc_macro_attribute]
pub fn bitfield(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::ItemStruct);

    let vis = input.vis;
    let ident = input.ident;

    let mut checks = Vec::new();
    let size = input
        .fields
        .iter()
        .map(|f| {
            let ty = &f.ty;

            for attr in &f.attrs {
                if let syn::Meta::NameValue(syn::MetaNameValue { path, value, .. }) = &attr.meta
                    && path.is_ident("bits")
                {
                    let span = value.span();

                    checks.push(quote_spanned! {
                        span => const _: [(); #value] = [(); <#ty as ::bitfield::Specifier>::BITS];
                    });
                }
            }

            quote! {
                <#ty as ::bitfield::Specifier>::BITS
            }
        })
        .collect::<Vec<_>>();

    let getter = input.fields.iter().enumerate().map(|(i, f)| {
        let ty = &f.ty;
        let ident = f.ident.as_ref();
        let name = syn::Ident::new(&format!("get_{}", ident.unwrap()), f.span());
        let low = &size[..i];
        let upper = &size[..=i];

        quote! {
            pub fn #name(&self) -> <#ty as ::bitfield::Specifier>::Type {
                let low = 0 #(+ #low)*;
                let upper = 0 #(+ #upper)*;

                let byte_start = low / 8;
                let byte_end = upper.div_ceil(8);

                let bit_offset = low % 8;
                let bit_width = upper - low;

                let bytes = unsafe { self.data.get_unchecked(byte_start..byte_end) };
                let mut value = 0u64;
                for (i, &byte) in bytes.iter().enumerate() {
                    value |= (byte as u64) << (i * 8);
                }

                // Extract bits: shift right and mask
                let mask = (1 << bit_width) - 1;
                <#ty as ::bitfield::Specifier>::from_u64((value >> bit_offset) & mask)
            }
        }
    });

    let setter = input.fields.iter().enumerate().map(|(i, f)| {
        let ty = &f.ty;
        let ident = f.ident.as_ref();
        let name = syn::Ident::new(&format!("set_{}", ident.unwrap()), f.span());
        let low = &size[..i];
        let upper = &size[..=i];

        quote! {
            pub fn #name(&mut self, value: <#ty as ::bitfield::Specifier>::Type) {
                let value = <#ty as ::bitfield::Specifier>::into_u64(value);
                let low = 0 #(+ #low)*;
                let upper = 0 #(+ #upper)*;

                let byte_start = low / 8;
                let byte_end = upper.div_ceil(8);

                let bit_offset = low % 8;
                let bit_width = upper - low;

                // Read current bytes
                let bytes = unsafe { self.data.get_unchecked_mut(byte_start..byte_end) };
                let mut current = 0u64;
                for (i, &byte) in bytes.iter().enumerate() {
                    current |= (byte as u64) << (i * 8);
                }

                // Create mask and clear old bits
                let mask = (1 << bit_width) - 1;
                current &= !(mask << bit_offset);

                // Set new value
                current |= (value & mask) << bit_offset;

                // Write bytes back
                for (i, byte) in bytes.iter_mut().enumerate() {
                    *byte = ((current >> (i * 8)) & 0xFF) as u8;
                }
            }
        }
    });

    quote! {
        #[repr(C)]
        #vis struct #ident {
            data: [u8; (0 #(+ #size)*) / 8],
        }

        impl #ident {
            pub fn new() -> Self {
                Self {
                    data: [0u8; (0 #(+ #size)*) / 8],
                }
            }

            #(#getter)*
            #(#setter)*
        }

        #(#checks)*
        const _: () = {
            <<[(); (0 #(+ #size)*) % 8] as ::bitfield::checks::Mod8>::Output as ::bitfield::checks::TotalSizeIsMultipleOfEightBits>::check;
        };
    }
    .into()
}

#[proc_macro_derive(BitfieldSpecifier)]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::ItemEnum);

    let enum_ident = &input.ident;

    let size = input.variants.iter().count();

    let size = if size.is_power_of_two() {
        let size = size.trailing_zeros() as usize;
        quote! { #size }
    } else {
        syn::Error::new(
            proc_macro2::Span::call_site(),
            "BitfieldSpecifier expected a number of variants which is a power of 2",
        )
        .into_compile_error()
    };

    let match_pat = input.variants.iter().map(|v| {
        let ident = &v.ident;

        quote! {
            x if x == (Self::#ident as u64) => Self::#ident
        }
    });

    let match_pat_rev = input.variants.iter().map(|v| {
        let ident = &v.ident;

        quote! {
            Self::#ident => Self::#ident as u64
        }
    });

    let checks = input.variants.iter().map(|v| {
        let ident = &v.ident;
        let span = ident.span();

        quote_spanned! {
            span => const _: () = {
                let _ = <<[(); ((#enum_ident::#ident as usize) < (1usize << #size)) as usize]
                    as ::bitfield::checks::CheckDiscriminantInRange>::Output
                    as ::bitfield::checks::DiscriminantInRange>::check;
            };
        }
    });

    quote! {
        impl ::bitfield::Specifier for #enum_ident {
            const BITS: usize = #size;
            type Type = #enum_ident;

            fn from_u64(val: u64) -> Self::Type {
                match val {
                    #(#match_pat,)*
                    _ => unsafe { ::std::hint::unreachable_unchecked() }
                }
            }
            fn into_u64(val: Self::Type) -> u64 {
                match val {
                    #(#match_pat_rev,)*
                }
            }
        }

        #(#checks)*
    }
    .into()
}
