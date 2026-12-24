use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{DeriveInput, LitInt, spanned::Spanned};

pub fn expand(options: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut ticks = 30u32;
    let read = syn::meta::parser(|meta| {
        if !meta.path.is_ident("ticks") {
            return Err(meta.error("expected `ticks = 30`"));
        }
        let value: LitInt = meta.value()?.parse()?;
        ticks = value.base10_parse()?;
        if [60, 30, 20].contains(&ticks) {
            return Ok(());
        }
        Err(syn::Error::new_spanned(value, "a game has 60, 30 or 20 ticks per second"))
    });
    syn::parse::Parser::parse2(read, options)?;
    let mut input: DeriveInput = syn::parse2(item)?;
    let game = input.ident.clone();
    let (mut all, mut tables, mut checks) = (Vec::new(), Vec::new(), Vec::new());
    for field in &mut crate::named_fields(&mut input, "#[game]")?.named {
        let name = field.ident.clone().expect("the fields have names");
        let kind = field.ty.clone();
        all.push(name.clone());
        if field.attrs.iter().any(|a| a.path().is_ident("scratch")) {
            field.attrs.retain(|a| !a.path().is_ident("scratch"));
            continue;
        }
        // The error for something that is no table should point at the field.
        checks.push(quote_spanned!(kind.span()=> const _: () = ::sdk::glue::must_be_a_table::<#kind>();));
        tables.push((name, kind));
    }
    let name: Vec<_> = tables.iter().map(|t| &t.0).collect();
    let kind: Vec<_> = tables.iter().map(|t| &t.1).collect();
    let index: Vec<_> = (0..tables.len()).collect();
    let count = tables.len();

    Ok(quote! {
        #input

        impl ::core::default::Default for #game {
            fn default() -> Self {
                #game { #(#all: ::core::default::Default::default()),* }
            }
        }

        #(#checks)*

        impl ::sdk::glue::Tables for #game {
            const TICKS: u32 = #ticks;
            const SPECS: &'static [::sdk::glue::TableSpec] = &[#(<#kind as ::sdk::glue::AnyTable>::SPEC),*];
            fn table(&self, index: usize) -> &dyn ::sdk::glue::DynTable {
                match index { #(#index => &self.#name,)* _ => ::core::panic!("this game has {} tables", #count) }
            }
            fn table_mut(&mut self, index: usize) -> &mut dyn ::sdk::glue::DynTable {
                match index { #(#index => &mut self.#name,)* _ => ::core::panic!("this game has {} tables", #count) }
            }
        }

        // What the engine calls and reads. Only a module has it: a normal program that contains
        // several games would otherwise have several functions with the same name.
        #[cfg(target_arch = "wasm32")]
        #[allow(unsafe_code)]
        const _: () = {
            static GAME: ::sdk::glue::Slot<#game> = ::sdk::glue::Slot::new();

            #[unsafe(export_name = "reserve")]
            extern "C" fn reserve(bytes: u32) -> u32 {
                GAME.reserve(bytes)
            }
            #[unsafe(export_name = "start")]
            extern "C" fn start(bytes: u32) -> u32 {
                GAME.call(::sdk::glue::Call::Start, bytes)
            }
            #[unsafe(export_name = "tick")]
            extern "C" fn tick(bytes: u32) -> u32 {
                GAME.call(::sdk::glue::Call::Tick, bytes)
            }
            #[unsafe(export_name = "migrate")]
            extern "C" fn migrate(bytes: u32) -> u32 {
                GAME.call(::sdk::glue::Call::Migrate, bytes)
            }

            const TABLES: &[::sdk::glue::TableSpec] = <#game as ::sdk::glue::Tables>::SPECS;
            #[used]
            #[unsafe(link_section = "game-interface")]
            static DESCRIPTION: [u8; ::sdk::glue::encoded_len(TABLES)] =
                ::sdk::glue::encode(<#game as ::sdk::glue::Tables>::TICKS, TABLES);
        };
    })
}
