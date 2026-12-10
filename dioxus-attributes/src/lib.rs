//! Proc macro for creating dynamic attribute lists in Dioxus
//!
//! This crate provides the `attributes!` macro which allows creating
//! `Vec<Attribute>` for use with element spread patterns.
//!
//! # Example
//!
//! ```rust,ignore
//! use dioxus::prelude::*;
//! use dioxus_attributes::attributes;
//!
//! fn MyComponent() -> Element {
//!     let attrs = attributes!(div {
//!         class: "my-class",
//!         "data-custom": "value",
//!         onclick: |_| println!("clicked"),
//!     });
//!
//!     rsx! {
//!         div { ..attrs }
//!     }
//! }
//! ```

use proc_macro::TokenStream;
use quote::ToTokens;

mod attribute_list;

use attribute_list::AttributeList;

/// Create a `Vec<Attribute>` from RSX attribute syntax.
///
/// The macro requires an element name followed by braced attributes.
/// This allows proper namespace and volatility lookup for attributes.
///
/// Accepts the same syntax as attributes inside rsx! elements:
/// - Built-in attributes: `class: "value"`
/// - Custom attributes: `"data-custom": value`
/// - Event handlers: `onclick: |_| {}`
/// - Shorthand attributes: `class,` (uses variable named `class`)
/// - Spreads: `..existing_attrs`
///
/// # Example
///
/// ```rust,ignore
/// let attrs = attributes!(button {
///     class: "btn btn-primary",
///     onclick: move |_| println!("clicked"),
///     "data-testid": "my-button",
/// });
///
/// rsx! {
///     button { ..attrs, "Click me" }
/// }
/// ```
#[proc_macro]
pub fn attributes(tokens: TokenStream) -> TokenStream {
    match syn::parse::<AttributeList>(tokens) {
        Ok(list) => list.into_token_stream().into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn is_valid_shorthand_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Registers a Dioxus component with the shorthand runtime bus on mount.
///
/// Place `#[shorthand("MyComponent")]` above `#[component]`:
///
/// ```rust,ignore
/// #[shorthand("SaveButton")]
/// #[component]
/// pub fn SaveButton(disabled: bool, children: Element) -> Element {
///     rsx! { button { disabled, {children} } }
/// }
/// ```
#[proc_macro_attribute]
pub fn shorthand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let id_lit = match syn::parse::<syn::LitStr>(attr) {
        Ok(lit) => lit,
        Err(err) => return err.to_compile_error().into(),
    };

    let id_value = id_lit.value();
    if !is_valid_shorthand_id(&id_value) {
        return syn::Error::new_spanned(
            &id_lit,
            "shorthand component ID must be non-empty and contain only ASCII letters, digits, `_`, or `-`",
        )
        .to_compile_error()
        .into();
    }

    let mut func = match syn::parse::<syn::ItemFn>(item) {
        Ok(func) => func,
        Err(err) => return err.to_compile_error().into(),
    };

    let is_primitives_crate =
        std::env::var("CARGO_PKG_NAME").as_deref() == Ok("dioxus-primitives");

    let use_stmt: syn::Stmt = if is_primitives_crate {
        syn::parse_quote! {
            let __dx_shorthand = crate::shorthand::use_shorthand(#id_lit);
        }
    } else {
        syn::parse_quote! {
            let __dx_shorthand = ::dioxus_primitives::shorthand::use_shorthand(#id_lit);
        }
    };

    func.block.stmts.insert(0, use_stmt);
    quote::quote!(#func).into()
}
