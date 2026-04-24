use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, spanned::Spanned};

#[proc_macro_attribute]
pub fn bitfield(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as syn::ItemStruct);

    let vis = input.vis;
    let ident = input.ident;

    let size = input
        .fields
        .iter()
        .map(|f| {
            let ty = &f.ty;
            quote! {
                <#ty as Specifier>::BITS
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
            pub fn #name(&self) -> <#ty as Specifier>::Type {
                let low = 0 #(+ #low)*;
                let upper = 0 #(+ #upper)*;

                let byte_start = low / 8;
                let byte_end = upper.div_ceil(8);

                let bit_offset = low % 8;
                let bit_width = upper - low;

                let bytes = unsafe { self.data.get_unchecked(byte_start..byte_end) };
                let mut value = 0 as <#ty as Specifier>::Type;
                for (i, &byte) in bytes.iter().enumerate() {
                    value |= (byte as <#ty as Specifier>::Type) << (i * 8);
                }

                // Extract bits: shift right and mask
                let mask = (1 << bit_width) - 1;
                (value >> bit_offset) & mask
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
            pub fn #name(&mut self, value: <#ty as Specifier>::Type) {
                let low = 0 #(+ #low)*;
                let upper = 0 #(+ #upper)*;

                let byte_start = low / 8;
                let byte_end = upper.div_ceil(8);

                let bit_offset = low % 8;
                let bit_width = upper - low;

                // Read current bytes
                let bytes = unsafe { self.data.get_unchecked_mut(byte_start..byte_end) };
                let mut current = 0 as <#ty as Specifier>::Type;
                for (i, &byte) in bytes.iter().enumerate() {
                    current |= (byte as <#ty as Specifier>::Type) << (i * 8);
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


        const _: () = {
            let _ = <<[(); (0 #(+ #size)*) % 8] as bitfield::checks::Mod8>::Output as bitfield::checks::TotalSizeIsMultipleOfEightBits>::check;
        };
    }
    .into()
}
