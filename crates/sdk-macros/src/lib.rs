//! The attributes `#[table]` and `#[game]`. They are documented in the `sdk` crate, which
//! re-exports them.
use proc_macro::TokenStream;

mod game;
mod table;

#[proc_macro_attribute]
pub fn table(options: TokenStream, item: TokenStream) -> TokenStream {
    finish(table::expand(options.into(), item.into()))
}

#[proc_macro_attribute]
pub fn game(options: TokenStream, item: TokenStream) -> TokenStream {
    finish(game::expand(options.into(), item.into()))
}

fn finish(result: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    result.unwrap_or_else(|e| e.to_compile_error()).into()
}

/// The named fields of a struct without generic parameters, or an error that says what is expected.
fn named_fields<'a>(input: &'a mut syn::DeriveInput, attribute: &str) -> syn::Result<&'a mut syn::FieldsNamed> {
    let wrong = |span, what| Err(syn::Error::new_spanned(span, format!("{attribute} needs {what}")));
    if !input.generics.params.is_empty() {
        return wrong(quote::ToTokens::to_token_stream(&input.generics), "a struct without type parameters");
    }
    let name = quote::ToTokens::to_token_stream(&input.ident);
    match &mut input.data {
        syn::Data::Struct(syn::DataStruct { fields: syn::Fields::Named(f), .. }) if !f.named.is_empty() => Ok(f),
        _ => wrong(name, "a struct with named fields"),
    }
}
