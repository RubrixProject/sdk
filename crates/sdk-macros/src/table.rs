use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::{DeriveInput, Expr, Ident, LitStr, Type, spanned::Spanned};

/// What the engine can use a field for: the word in `#[field(...)]`, and the trait of the types
/// that fit, in `sdk::glue::roles`.
const ROLES: [(&str, &str); 23] = [
    ("position", "Position"),
    ("rotation", "Rotation"),
    ("scale", "Scale"),
    ("look", "Look"),
    ("colour", "Colour"),
    ("jump", "Jump"),
    ("body", "Body"),
    ("solid", "Solid"),
    ("velocity", "Velocity"),
    ("spin", "Spin"),
    ("mass", "Mass"),
    ("friction", "Friction"),
    ("bounce", "Bounce"),
    ("walk", "Walk"),
    ("ground", "Ground"),
    ("touch", "Touch"),
    ("follow", "Follow"),
    ("eye", "Eye"),
    ("distance", "Distance"),
    ("player", "Player"),
    ("words", "Words"),
    ("screen", "Screen"),
    ("size", "Size"),
];

/// Roles that make no sense without another one, and what to tell the author.
const NEEDS: [(&str, &str, &str); 3] = [
    ("Look", "Position", "a row with a look also needs a place. Write #[field(position)] above a Vec3"),
    ("Body", "Position", "a row with a body also needs a place. Write #[field(position)] above a Vec3"),
    ("Words", "Screen", "words also need a place on the screen. Write #[field(screen)] above a Vec2"),
];

struct Column {
    name: Ident,
    kind: Type,
    /// The name its permanent number is made from.
    number_from: String,
    default: Option<Expr>,
    role: Option<&'static str>,
}

impl Column {
    /// Something that belongs to its role. A type that does not fit is an error at the field.
    fn of_role(&self, item: &str) -> Option<TokenStream> {
        let (kind, role, item) = (&self.kind, format_ident!("{}", self.role?), format_ident!("{item}"));
        Some(quote_spanned!(kind.span()=> <#kind as ::sdk::glue::roles::#role>::#item))
    }
}

pub fn expand(options: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut input: DeriveInput = syn::parse2(item)?;
    let row = input.ident.clone();
    let vis = input.vis.clone();

    let mut marks = quote!(0);
    let mut number_from = row.to_string();
    syn::parse::Parser::parse2(
        syn::meta::parser(|meta| {
            if meta.path.is_ident("replicated") {
                marks.extend(quote!(| ::sdk::glue::marks::REPLICATED));
            } else if meta.path.is_ident("owner") {
                marks.extend(quote!(| ::sdk::glue::marks::OWNER));
            } else if meta.path.is_ident("important") {
                marks.extend(quote!(| ::sdk::glue::marks::IMPORTANT));
            } else if meta.path.is_ident("near") {
                marks.extend(quote!(| ::sdk::glue::marks::NEAR));
            } else if meta.path.is_ident("saved") {
                marks.extend(quote!(| ::sdk::glue::marks::SAVED));
            } else if meta.path.is_ident("was") {
                number_from = meta.value()?.parse::<LitStr>()?.value();
            } else {
                return Err(
                    meta.error("expected `replicated`, `owner`, `near`, `important`, `saved` or `was = \"OldName\"`")
                );
            }
            Ok(())
        }),
        options,
    )?;

    let mut columns = Vec::<Column>::new();
    for field in &mut crate::named_fields(&mut input, "#[table]")?.named {
        let name = field.ident.clone().expect("the fields have names");
        let mut column =
            Column { number_from: name.to_string(), name, kind: field.ty.clone(), default: None, role: None };
        for attribute in field.attrs.iter().filter(|a| a.path().is_ident("field")) {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("default") {
                    column.default = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("was") {
                    column.number_from = meta.value()?.parse::<LitStr>()?.value();
                } else if let Some((word, role)) = ROLES.iter().find(|(word, _)| meta.path.is_ident(word)) {
                    if column.role.replace(role).is_some() {
                        return Err(meta.error("a field can only be one of these"));
                    }
                    if let Some(other) = columns.iter().find(|c| c.role == Some(role)) {
                        return Err(meta.error(format!("`{}` is already the {word} of this row", other.name)));
                    }
                } else {
                    let words: Vec<_> = ROLES.iter().map(|(word, _)| format!("`{word}`")).collect();
                    let all = words.join(", ");
                    return Err(meta.error(format!("expected `default = value`, `was = \"old_name\"`, {all}")));
                }
                Ok(())
            })?;
        }
        field.attrs.retain(|a| !a.path().is_ident("field"));
        columns.push(column);
    }

    let with = |role| columns.iter().find(|c| c.role == Some(role));
    for (role, needed, text) in NEEDS {
        if let (Some(column), None) = (with(role), with(needed)) {
            return Err(syn::Error::new_spanned(&column.name, text));
        }
    }

    let name: Vec<_> = columns.iter().map(|c| &c.name).collect();
    let kind: Vec<_> = columns.iter().map(|c| &c.kind).collect();
    let number_from_column: Vec<_> = columns.iter().map(|c| &c.number_from).collect();
    let default = columns.iter().map(|c| match (&c.default, c.of_role("START")) {
        (Some(value), _) => quote!(#value),
        (None, Some(start)) => start,
        (None, None) => quote!(::core::default::Default::default()),
    });
    let role = columns.iter().map(|c| match c.of_role("ROLE") {
        Some(role) => quote!(::core::option::Option::Some(#role)),
        None => quote!(::core::option::Option::None),
    });
    let index: Vec<_> = (0..columns.len()).collect();
    let (store, all, all_mut, one_mut) = (
        format_ident!("{row}Store"),
        format_ident!("{row}Columns"),
        format_ident!("{row}ColumnsMut"),
        format_ident!("{row}Mut"),
    );
    let row_name = row.to_string();
    let doc_all = format!("All columns of a table of [`{row}`]. Every slice has one value for each row.");
    let doc_all_mut =
        format!("All columns of a table of [`{row}`], to change. Every slice has one value for each row.");
    let doc_one = format!("One [`{row}`] inside its table, to change.");

    Ok(quote! {
        #[derive(Clone, Copy, Debug, PartialEq)]
        #input

        impl ::core::default::Default for #row {
            fn default() -> Self {
                #row { #(#name: #default),* }
            }
        }

        #[doc(hidden)]
        #[derive(Default)]
        #vis struct #store { #(#name: ::std::vec::Vec<#kind>),* }

        #[doc = #doc_all]
        #[derive(Clone, Copy)]
        #vis struct #all<'a> { #(pub #name: &'a [#kind]),* }

        #[doc = #doc_all_mut]
        #vis struct #all_mut<'a> { #(pub #name: &'a mut [#kind]),* }

        #[doc = #doc_one]
        #vis struct #one_mut<'a> { #(pub #name: &'a mut #kind),* }

        impl ::sdk::Row for #row {
            type Columns<'a> = #all<'a>;
            type ColumnsMut<'a> = #all_mut<'a>;
            type Mut<'a> = #one_mut<'a>;
            const NUMBER: u32 = ::sdk::glue::number_of(#number_from);
            const SPEC: ::sdk::glue::TableSpec = ::sdk::glue::TableSpec {
                name: #row_name,
                number: Self::NUMBER,
                marks: #marks,
                columns: &[#(::sdk::glue::ColumnSpec {
                    name: ::core::stringify!(#name),
                    number: ::sdk::glue::number_of(#number_from_column),
                    kind: <#kind as ::sdk::Value>::KIND,
                    size: ::core::mem::size_of::<#kind>() as u16,
                    role: #role,
                    of: <#kind as ::sdk::Value>::OF,
                }),*],
            };
            type Data = #store;

            #[inline]
            fn push(data: &mut #store, row: Self) {
                #(data.#name.push(row.#name);)*
            }
            #[inline]
            fn swap_remove(data: &mut #store, row: usize) -> Self {
                #row { #(#name: data.#name.swap_remove(row)),* }
            }
            #[inline]
            fn get(data: &#store, row: usize) -> Self {
                #row { #(#name: data.#name[row]),* }
            }
            #[inline]
            fn get_mut(data: &mut #store, row: usize) -> #one_mut<'_> {
                #one_mut { #(#name: &mut data.#name[row]),* }
            }
            #[inline]
            fn columns(data: &#store) -> #all<'_> {
                #all { #(#name: &data.#name),* }
            }
            #[inline]
            fn columns_mut(data: &mut #store) -> #all_mut<'_> {
                #all_mut { #(#name: &mut data.#name),* }
            }
            fn column(data: &#store, column: usize) -> &dyn ::sdk::glue::Column {
                match column { #(#index => &data.#name,)* _ => ::core::unreachable!() }
            }
            fn column_mut(data: &mut #store, column: usize) -> &mut dyn ::sdk::glue::Column {
                match column { #(#index => &mut data.#name,)* _ => ::core::unreachable!() }
            }
            fn fill(data: &mut #store, column: usize, rows: usize) {
                let new = <Self as ::core::default::Default>::default();
                match column { #(#index => data.#name.resize(rows, new.#name),)* _ => ::core::unreachable!() }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What an author reads after a mistake in the marks of a field.
    #[test]
    fn mistakes_have_words() {
        let error = |fields: TokenStream| {
            expand(quote!(), quote!(struct Coin { #fields })).err().map(|e| e.to_string()).unwrap_or_default()
        };
        assert_eq!(error(quote!(#[field(position)] pos: Vec3, #[field(look)] look: Asset)), "");
        let twice = error(quote!(#[field(position)] pos: Vec3, #[field(position)] home: Vec3));
        assert_eq!(twice, "`pos` is already the position of this row");
        let both = error(quote!(#[field(position, scale)] pos: Vec3));
        assert_eq!(both, "a field can only be one of these");
        let nowhere = error(quote!(value: u32, #[field(look)] look: Asset));
        assert_eq!(nowhere, "a row with a look also needs a place. Write #[field(position)] above a Vec3");
        let floating = error(quote!(#[field(words)] text: Text<8>));
        assert_eq!(floating, "words also need a place on the screen. Write #[field(screen)] above a Vec2");
        let unknown = error(quote!(#[field(color)] tint: Colour));
        assert!(unknown.contains("`colour`") && unknown.contains("`default = value`"), "{unknown}");
    }
}
