use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, LitInt, LitStr, parse_macro_input};

/// Derives the [`ProviderInfo`] trait for a struct, generating a `get_info()` implementation
/// from the `#[provider(...)]` attribute.
///
/// # Attributes
/// - `name` *(required)*: A unique string identifying the provider. This is used to name the
///   provider's database table, so it must be unique across all providers.
/// - `source` *(required)*: The domain or URL this provider pulls data from.
/// - `kinds` *(required)*: A list of [`NGLDataKind`] variants this provider can supply.
/// - `sync_interval_hours` *(optional)*: How often the provider should sync, in hours.
///
/// # Example
/// ```ignore
/// #[derive(ProviderInfo)]
/// #[provider(
///     name = "my_provider",
///     source = "https://example.com",
///     kinds = [Function, Example],
///     sync_interval_hours = 12,
/// )]
/// struct MyProvider;
/// ```
#[proc_macro_derive(ProviderInfo, attributes(provider))]
pub fn derive_provider_info(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let attr = input
        .attrs
        .iter()
        .find(|a| a.path().is_ident("provider"))
        .expect("Missing #[provider(...)] attribute");

    let mut p_name: Option<String> = None;
    let mut p_source: Option<String> = None;
    let mut p_kinds: Vec<proc_macro2::TokenStream> = vec![];
    let mut p_interval: Option<u32> = None;

    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            let val: LitStr = meta.value()?.parse()?;
            p_name = Some(val.value());
        } else if meta.path.is_ident("source") {
            let val: LitStr = meta.value()?.parse()?;
            p_source = Some(val.value());
        } else if meta.path.is_ident("sync_interval_hours") {
            let val: LitInt = meta.value()?.parse()?;
            p_interval = Some(val.base10_parse()?);
        } else if meta.path.is_ident("kinds") {
            // parses [Function, Example]
            let content;
            let value = meta.value()?;
            syn::bracketed!(content in value);
            let kinds = content.parse_terminated(syn::Path::parse_mod_style, syn::Token![,])?;
            for kind in kinds {
                p_kinds.push(quote! { crate::schema::NGLDataKind::#kind });
            }
        }
        Ok(())
    })
    .expect("Failed to parse #[provider(...)]");

    let p_name = p_name.expect("Missing name in #[provider(...)]");
    let p_source = p_source.expect("Missing source in #[provider(...)]");

    let interval_tokens = match p_interval {
        Some(h) => quote! { Some(#h) },
        None => quote! { None },
    };
    quote! {
        impl crate::providers::provider::ProviderInfo for #name {
            fn get_info(&self) -> crate::providers::ProviderInformation {
                crate::providers::ProviderInformation {
                    name: #p_name.to_string(),
                    source: #p_source.to_string(),
                    kinds: vec![#(#p_kinds),*],
                    sync_interval_hours: #interval_tokens,
                }
            }
        }
    }
    .into()
}
