use std::collections::HashSet;

use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{
    Data, DeriveInput, Fields, FnArg, ItemImpl, PatType, parse_macro_input, spanned::Spanned,
};

mod enums;

#[cfg(debug_assertions)]
mod randomize;

#[proc_macro_derive(IsShiny4096)]
pub fn derive_is_shiny_4096(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident;

    // Ensure it's a struct with named fields, otherwise return a compile error
    let fields = match input.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(f) => f.named,
            _ => {
                return syn::Error::new_spanned(
                    struct_name,
                    "IsShiny can only be derived for structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(struct_name, "IsShiny can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };

    // Check for required fields
    let required = HashSet::from([
        "personality_value".to_owned(),
        "trainer_id".to_owned(),
        "secret_id".to_owned(),
    ]);

    let present_fields: HashSet<_> = fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap().to_string())
        .collect();

    let missing: Vec<_> = required.difference(&present_fields).collect();

    if !missing.is_empty() {
        return syn::Error::new_spanned(
            struct_name,
            format!("Missing required fields: {:?}", missing),
        )
        .to_compile_error()
        .into();
    }

    let expanded = quote! {
        impl crate::traits::IsShiny for #struct_name {
            fn is_shiny(&self) -> bool {
                pkm_rs_types::shiny_xor_value(self.personality_value, self.trainer_id, self.secret_id) < 16
            }

            fn is_square_shiny(&self) -> bool {
                pkm_rs_types::shiny_xor_value(self.personality_value, self.trainer_id, self.secret_id) == 0
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(IsShiny8192)]
pub fn derive_is_shiny_8192(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident;

    // Ensure it's a struct with named fields, otherwise return a compile error
    let fields = match input.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(f) => f.named,
            _ => {
                return syn::Error::new_spanned(
                    struct_name,
                    "IsShiny can only be derived for structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(struct_name, "IsShiny can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };

    // Check for required fields
    let required = HashSet::from([
        "personality_value".to_owned(),
        "trainer_id".to_owned(),
        "secret_id".to_owned(),
    ]);

    let present_fields: HashSet<_> = fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap().to_string())
        .collect();

    let missing: Vec<_> = required.difference(&present_fields).collect();

    if !missing.is_empty() {
        return syn::Error::new_spanned(
            struct_name,
            format!("Missing required fields: {:?}", missing),
        )
        .to_compile_error()
        .into();
    }

    let expanded = quote! {
        impl crate::traits::IsShiny for #struct_name {
            fn is_shiny(&self) -> bool {
                pkm_rs_types::shiny_xor_value(self.personality_value, self.trainer_id, self.secret_id) < 8
            }

            fn is_square_shiny(&self) -> bool {
                pkm_rs_types::shiny_xor_value(self.personality_value, self.trainer_id, self.secret_id) == 0
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(IsShinyPolishedCrystal)]
pub fn derive_is_shiny_polished_crystal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident;

    // Ensure it's a struct with named fields, otherwise return a compile error
    let fields = match input.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(f) => f.named,
            _ => {
                return syn::Error::new_spanned(
                    struct_name,
                    "IsShiny can only be derived for structs with named fields",
                )
                  .to_compile_error()
                  .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(struct_name, "IsShiny can only be derived for structs")
              .to_compile_error()
              .into();
        }
    };

    // Check for required fields
    let required = HashSet::from([
        "shininess_ability_nature_byte".to_owned(),
    ]);

    let present_fields: HashSet<_> = fields
      .iter()
      .map(|f| f.ident.as_ref().unwrap().to_string())
      .collect();

    let missing: Vec<_> = required.difference(&present_fields).collect();

    if !missing.is_empty() {
        return syn::Error::new_spanned(
            struct_name,
            format!("Missing required fields: {:?}", missing),
        )
          .to_compile_error()
          .into();
    }

    let expanded = quote! {
        impl crate::traits::IsShiny for #struct_name {
            fn is_shiny(&self) -> bool {
                self.shininess_ability_nature_byte >> 7 == 1
            }

            fn is_square_shiny(&self) -> bool {

                // Always false for Polished Crystal shinies
                false
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(Stats)]
pub fn derive_stats(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident;


    // Ensure it's a struct with named fields, otherwise return a compile error
    let fields = match input.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(f) => f.named,
            _ => {
                return syn::Error::new_spanned(
                    struct_name,
                    "Stats can only be derived for structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(struct_name, "Stats can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };

    // Check for required fields
    let required = HashSet::from([
        "hp".to_owned(),
        "atk".to_owned(),
        "def".to_owned(),
        "spa".to_owned(),
        "spd".to_owned(),
        "spe".to_owned(),
    ]);

    let present_fields: HashSet<_> = fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap().to_string())
        .collect();

    let missing: Vec<_> = required.difference(&present_fields).collect();

    if !missing.is_empty() {
        return syn::Error::new_spanned(
            struct_name,
            format!("Missing required fields: {:?}", missing),
        )
        .to_compile_error()
        .into();
    }

    let expanded = quote! {
        impl ::pkm_rs_types::Stats for #struct_name {
            fn get_hp(&self) -> u16 {
                self.hp as u16
            }

            fn get_atk(&self) -> u16 {
                self.atk as u16
            }

            fn get_def(&self) -> u16 {
                self.def as u16
            }

            fn get_spa(&self) -> u16 {
                self.spa as u16
            }

            fn get_spd(&self) -> u16 {
                self.spd as u16
            }

            fn get_spe(&self) -> u16 {
                self.spe as u16
            }
        }
    };

    TokenStream::from(expanded)
}

fn is_by_value_non_primitive(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Reference(_) => false, // references are always safe
        syn::Type::Path(p) => {
            // single identifier path
            if let Some(ident) = p.path.get_ident() {
                !matches!(
                    ident.to_string().as_ref(),
                    "u8" | "u16"
                        | "u32"
                        | "u64"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "f32"
                        | "f64"
                        | "bool"
                        | "char"
                        | "Language"
                        | "Ball"
                        | "OriginGame"
                        | "String"
                        | "Vec"
                )
            } else {
                true // complex path (e.g., generic struct) → error
            }
        }
        _ => false, // ignore other types (arrays, tuples) for now
    }
}

/// Macro: #[safe_wasm_impl]
/// - Automatically injects #[wasm_bindgen]
/// - Enforces safe-by-default: any argument taken by value requires #[unsafe_own]
#[proc_macro_attribute]
pub fn safe_wasm_impl(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let impl_block = parse_macro_input!(item as ItemImpl);

    let mut errors = Vec::new();
    // Only enforce if unsafe_own is NOT present
    // Iterate over all methods
    for method in impl_block.items.iter() {
        if let syn::ImplItem::Fn(method_fn) = method {
            // Check for #[unsafe_own]
            if method_fn
                .attrs
                .iter()
                .any(|a| a.path().is_ident("unsafe_own"))
            {
                continue;
            }

            for arg in &method_fn.sig.inputs {
                if let FnArg::Typed(PatType { ty, .. }) = arg
                    && !ty.span().source_text().is_none_or(|s| {
                        s.starts_with("#") || s.starts_with("Vec") || s.starts_with("Option")
                    })
                    && is_by_value_non_primitive(ty)
                {
                    errors.push(syn::Error::new_spanned(
                        ty,
                        format!(
                            "Function argument is a by-value non-primitive. \
                 Add #[unsafe_own] to opt into zero-copy ownership transfer 2, [{:?}]",
                            ty.span().source_text()
                        ),
                    ));
                }
            }
        }
    }

    // Combine all errors into one token stream
    let compile_errors = errors
        .into_iter()
        .map(|e| e.to_compile_error())
        .collect::<proc_macro2::TokenStream>();

    // Return original impl block + all compile errors
    let output = quote! {
        #compile_errors
        #impl_block
    };

    output.into()
}

#[cfg(debug_assertions)]
#[proc_macro_derive(Randomize, attributes(randomize))]
pub fn derive_randomize(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let randomized_body = match &input.data {
        Data::Struct(data) => randomize::gen_struct_sample(name, &data.fields),
        Data::Enum(data) => {
            randomize::gen_enum_sample(name, &data.variants.iter().collect::<Vec<_>>())
        }
        Data::Union(_) => panic!("Randomize cannot be derived for unions"),
    };

    quote! {
        impl #impl_generics Randomize for #name #ty_generics #where_clause
        {
            fn randomized<R: rand::Rng>(rng: &mut R) -> #name #ty_generics {
                #randomized_body
            }
        }
    }
    .into()
}

#[proc_macro_derive(EnumMax, attributes(max))]
pub fn derive_enum_max(input: TokenStream) -> TokenStream {
    enums::enum_max(input)
}

use syn::{Ident, LitInt, Token, Type, parse::Parse};

struct AssertOffsetArgs {
    ty: Type,
    field: Ident,
    expected: LitInt,
}
impl Parse for AssertOffsetArgs {
    fn parse(i: syn::parse::ParseStream) -> syn::Result<Self> {
        let ty = i.parse()?;
        i.parse::<Token![,]>()?;
        let field = i.parse()?;
        i.parse::<Token![,]>()?;
        let expected = i.parse()?;
        Ok(AssertOffsetArgs {
            ty,
            field,
            expected,
        })
    }
}

#[proc_macro]
pub fn assert_offset(input: TokenStream) -> TokenStream {
    let AssertOffsetArgs {
        ty,
        field,
        expected,
    } = parse_macro_input!(input as AssertOffsetArgs);

    // Highlight the expected number in the error.
    let span = expected.span();

    // Label baked in at expansion time, e.g. "MyStatus::festa_id".
    let label = format!("{}::{}", quote!(#ty).to_string().replace(' ', ""), field);

    quote_spanned!(span=>
        const _: () = {
            const EXPECTED: usize = ::core::mem::offset_of!(#ty, #field);
            const ACTUAL: usize = #expected;

            const BUF_LEN: usize = 256;

            const fn push_str(
                mut buf: [u8; BUF_LEN],
                mut len: usize,
                s: &str,
            ) -> ([u8; BUF_LEN], usize) {
                let bytes = s.as_bytes();
                let mut i = 0;
                while i < bytes.len() {
                    buf[len] = bytes[i];
                    len += 1;
                    i += 1;
                }
                (buf, len)
            }

            const fn push_num(
                mut buf: [u8; BUF_LEN],
                mut len: usize,
                mut n: usize,
                radix: usize,
            ) -> ([u8; BUF_LEN], usize) {
                const DIGITS: &[u8; 16] = b"0123456789abcdef";
                let mut tmp = [0u8; 64];
                let mut count = 0;
                loop {
                    tmp[count] = DIGITS[n % radix];
                    count += 1;
                    n /= radix;
                    if n == 0 {
                        break;
                    }
                }
                while count > 0 {
                    count -= 1;
                    buf[len] = tmp[count];
                    len += 1;
                }
                (buf, len)
            }

            if ACTUAL != EXPECTED {
                let (buf, len) = push_str(
                    [0u8; BUF_LEN],
                    0,
                    concat!("offset mismatch for ", #label, ": expected 0x"),
                );
                let (buf, len) = push_num(buf, len, EXPECTED, 16);
                let (buf, len) = push_str(buf, len, " (");
                let (buf, len) = push_num(buf, len, EXPECTED, 10);
                let (buf, len) = push_str(buf, len, "), found 0x");
                let (buf, len) = push_num(buf, len, ACTUAL, 16);
                let (buf, len) = push_str(buf, len, " (");
                let (buf, len) = push_num(buf, len, ACTUAL, 10);
                let (buf, len) = push_str(buf, len, ")");

                let (head, _) = buf.split_at(len);
                match ::core::str::from_utf8(head) {
                    Ok(msg) => ::core::panic!("{}", msg),
                    Err(_) => ::core::panic!("offset mismatch"),
                }
            }
        };
    )
    .into()
}
