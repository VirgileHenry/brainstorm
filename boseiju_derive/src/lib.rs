//! `#[derive(Node)]` for the ability tree.
//!
//! Every node in `boseiju_tree` implements `Node`, and most of that impl is
//! dictated by the node's own declaration: `node_id` is the type name,
//! `children` is the fields or the variant payloads, `node_tag` is a constant,
//! and `Spanned` is either the span field or the child's span. Only `display`
//! makes choices, and only sometimes.
//!
//! Written out by hand, that cost six edits per added variant -- the `mod`, the
//! `pub use`, the variant, the `children` arm, the `display` arm and the
//! `Spanned` arm -- times every enum in the chain from the new node up to
//! `Number` or `Ability`. Iteration 63 of the agent loop spent 38 of its 80
//! turns on exactly that fan-out and was killed at the turn ceiling before it
//! reached the rules; iteration 64 spent 31 and ended the same way. The derive
//! takes it to one.
//!
//! ```ignore
//! #[derive(boseiju_derive::Node)]
//! #[node(tag = "number", label = "game state number")]
//! pub enum GameStateNumber {
//!     NumberOfPermanents(NumberOfPermanents),
//!     NumberOfCounters(NumberOfCounters),
//! }
//!
//! #[derive(boseiju_derive::Node)]
//! #[node(tag = "number")]
//! pub struct NumberOfCounters {
//!     pub counter: boseiju_lexer::terminal::Counter,
//!     #[node(label = "on")]
//!     pub object: Box<ActivePermanent>,
//!     #[cfg(feature = "spanned_tree")]
//!     pub span: boseiju_span::Span,
//! }
//! ```
//!
//! ## Container attributes
//!
//! - `tag = "..."` — **required**, what `node_tag` returns. Not derivable: it is
//!   the family the node belongs to ("number", "object", "deed"), which the type
//!   name does not say.
//! - `label = "..."` — the first thing `display` writes. Defaults to the type
//!   name as words: `NumberOfCounters` becomes "number of counters".
//! - `kind = Ident` — the `NodeKind` variant. Defaults to the type name.
//! - `custom_display` — the node writes its own `display`. A trait impl cannot be
//!   split across two blocks, so the derive still provides `display` and
//!   delegates it to an inherent `fn display_node(&self, out: &mut
//!   crate::TreeFormatter<'_>) -> std::io::Result<()>` that the node must
//!   define. Half the enums in the tree want this, because they label their
//!   variants rather than their type, or pass straight through to the child.
//! - `no_span` — do not emit `Spanned`. Required on an enum with a unit variant,
//!   which has no child to take a span from.
//!
//! ## Field attributes (structs)
//!
//! - `label = "..."` — the branch label in `display`. Defaults to the field name
//!   as words.
//! - `data` — this field is the node's `data()`, not a child.
//! - `skip` — neither. A field named `span` is skipped without asking.

mod rule;

use quote::quote;

/// A parser rule, with its shape stated once instead of twice. See [`mod@rule`].
#[proc_macro]
pub fn rule(stream: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let parsed = syn::parse_macro_input!(stream as rule::Rule);
    match rule::expand(parsed) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

#[proc_macro_derive(Node, attributes(node))]
pub fn node_derive(stream: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(stream as syn::DeriveInput);
    match expand(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// What `#[node(...)]` said, on a container, a field or a variant.
#[derive(Default)]
struct NodeAttrs {
    tag: Option<String>,
    label: Option<String>,
    kind: Option<syn::Ident>,
    custom_display: bool,
    no_span: bool,
    data: bool,
    skip: bool,
}

impl NodeAttrs {
    fn parse(attrs: &[syn::Attribute]) -> syn::Result<Self> {
        let mut parsed = NodeAttrs::default();
        for attr in attrs {
            if !attr.path().is_ident("node") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("tag") {
                    parsed.tag = Some(meta.value()?.parse::<syn::LitStr>()?.value());
                } else if meta.path.is_ident("label") {
                    parsed.label = Some(meta.value()?.parse::<syn::LitStr>()?.value());
                } else if meta.path.is_ident("kind") {
                    parsed.kind = Some(meta.value()?.parse::<syn::Ident>()?);
                } else if meta.path.is_ident("custom_display") {
                    parsed.custom_display = true;
                } else if meta.path.is_ident("no_span") {
                    parsed.no_span = true;
                } else if meta.path.is_ident("data") {
                    parsed.data = true;
                } else if meta.path.is_ident("skip") {
                    parsed.skip = true;
                } else {
                    return Err(meta.error(
                        "unknown #[node(...)] option: expected tag, label, kind, custom_display, no_span, data or skip",
                    ));
                }
                Ok(())
            })?;
        }
        Ok(parsed)
    }
}

fn expand(input: syn::DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let attrs = NodeAttrs::parse(&input.attrs)?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();

    let tag = attrs.tag.clone().ok_or_else(|| {
        syn::Error::new_spanned(
            &input.ident,
            "#[derive(Node)] needs #[node(tag = \"...\")]: the tag is the family the node belongs \
             to (\"number\", \"object\", \"deed\"), which the type name does not say",
        )
    })?;
    let label = attrs.label.clone().unwrap_or_else(|| words(&name.to_string()));
    let kind = attrs.kind.clone().unwrap_or_else(|| name.clone());

    let Parts {
        children,
        display,
        data,
        span,
    } = match &input.data {
        syn::Data::Enum(data) => enum_parts(name, data, &attrs, &label)?,
        syn::Data::Struct(data) => struct_parts(data, &attrs, &label)?,
        syn::Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "#[derive(Node)] is for the two node shapes: a struct of children and/or data, or \
                 an enum whose variants each hold one child",
            ));
        }
    };

    /* `display` is required by the trait and a trait impl cannot be split in
     * two, so a node that writes its own does not get to omit it here -- it
     * gets a one-line forward to an inherent method instead. */
    let display = match (attrs.custom_display, display) {
        (true, _) | (_, None) => quote! {
            fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
                self.display_node(out)
            }
        },
        (false, Some(body)) => quote! {
            fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
                #[allow(unused_imports)]
                use std::io::Write;
                #body
            }
        },
    };

    let data = data.map(|body| {
        quote! {
            fn data(&self) -> Option<crate::AbTreeNodeData> {
                #body
            }
        }
    });

    /* Behind the same feature as the span fields themselves, so both
     * configurations compile -- the discipline AGENT.md states for hand-written
     * nodes, applied here once instead of per node. */
    let span = match (attrs.no_span, span) {
        (true, _) | (_, None) => None,
        (false, Some(body)) => Some(quote! {
            #[cfg(feature = "spanned_tree")]
            impl #impl_generics boseiju_span::Spanned for #name #type_generics #where_clause {
                fn span(&self) -> boseiju_span::Span {
                    #body
                }
            }
        }),
    };

    Ok(quote! {
        impl #impl_generics crate::Node for #name #type_generics #where_clause {
            fn node_id(&self) -> crate::NodeKind {
                crate::NodeKind::#kind
            }

            fn children(&self) -> arrayvec::ArrayVec<&dyn crate::Node, { crate::MAX_CHILDREN_PER_NODE }> {
                #children
            }

            #data

            #display

            fn node_tag(&self) -> &'static str {
                #tag
            }
        }

        #span
    })
}

/// The bodies the derive can build from a declaration.
struct Parts {
    children: proc_macro2::TokenStream,
    display: Option<proc_macro2::TokenStream>,
    data: Option<proc_macro2::TokenStream>,
    span: Option<proc_macro2::TokenStream>,
}

/// An enum: one child per variant, or none for a unit variant.
fn enum_parts(
    name: &syn::Ident,
    data: &syn::DataEnum,
    attrs: &NodeAttrs,
    label: &str,
) -> syn::Result<Parts> {
    let mut child_arms = Vec::new();
    let mut display_arms = Vec::new();
    let mut span_arms = Vec::new();
    let mut has_unit = false;

    for variant in &data.variants {
        let ident = &variant.ident;
        match &variant.fields {
            syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                child_arms.push(quote! {
                    Self::#ident(child) => children.push(child as &dyn crate::Node)
                });
                display_arms.push(quote! {
                    Self::#ident(child) => child.display(out)?
                });
                span_arms.push(quote! {
                    Self::#ident(child) => child.span()
                });
            }
            syn::Fields::Unit => {
                /* The trait allows these as a shorthand for a variant whose
                 * child would be an empty struct. They have no child and no
                 * span, so they can be counted and printed but not located. */
                has_unit = true;
                let variant_label = NodeAttrs::parse(&variant.attrs)?
                    .label
                    .unwrap_or_else(|| words(&ident.to_string()));
                child_arms.push(quote! { Self::#ident => {} });
                display_arms.push(quote! { Self::#ident => write!(out, #variant_label)? });
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    variant,
                    "#[derive(Node)] needs every variant to hold exactly one unnamed child, or \
                     none at all. A variant with named fields or several children is a struct \
                     node wearing an enum's clothes: give it its own type and hold that.",
                ));
            }
        }
    }

    if has_unit && !attrs.no_span {
        return Err(syn::Error::new_spanned(
            name,
            "this enum has a variant with no child, so there is nothing to take a span from. \
             Add #[node(no_span)] and write the Spanned impl by hand, deciding what a spanless \
             variant should report.",
        ));
    }

    let children = quote! {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            #( #child_arms, )*
        }
        children
    };

    /* One branch holding the variant's child: an enum node is a choice, not a
     * composition, so it always has exactly one thing under it. */
    let display = quote! {
        write!(out, #label)?;
        out.push_final_branch()?;
        match self {
            #( #display_arms, )*
        }
        out.pop_branch();
        Ok(())
    };

    let span = (!span_arms.is_empty() && !has_unit).then(|| {
        quote! {
            match self {
                #( #span_arms, )*
            }
        }
    });

    Ok(Parts {
        children,
        display: Some(display),
        data: None,
        span,
    })
}

/// A struct: every field is a child, unless it says otherwise.
fn struct_parts(data: &syn::DataStruct, _attrs: &NodeAttrs, label: &str) -> syn::Result<Parts> {
    let mut pushes = Vec::new();
    let mut display_children: Vec<(String, proc_macro2::TokenStream)> = Vec::new();
    let mut data_field = None;
    let mut span_field = None;

    for field in &data.fields {
        let Some(ident) = field.ident.as_ref() else {
            return Err(syn::Error::new_spanned(
                field,
                "#[derive(Node)] needs named fields on a struct node",
            ));
        };
        let field_attrs = NodeAttrs::parse(&field.attrs)?;

        /* The span is not a child and never was; skipping it by name saves an
         * attribute on every node in the tree. */
        if ident == "span" {
            span_field = Some(quote! { self.#ident });
            continue;
        }
        if field_attrs.skip {
            continue;
        }
        if field_attrs.data {
            data_field = Some(quote! { Some(crate::AbTreeNodeData::from(self.#ident)) });
            continue;
        }

        /* A child that can reach back to its own enum has to be boxed, and a
         * Box is not a Node -- the reference has to go through the pointee.
         * Spotted from the declaration, because that is the only place it is
         * written down. */
        let access = if is_boxed(&field.ty) {
            quote! { self.#ident.as_ref() as &dyn crate::Node }
        } else {
            quote! { &self.#ident as &dyn crate::Node }
        };
        pushes.push(quote! { children.push(#access); });

        let child_label = field_attrs.label.unwrap_or_else(|| words(&ident.to_string()));
        display_children.push((child_label, quote! { self.#ident.display(out)?; }));
    }

    let children = quote! {
        let mut children = arrayvec::ArrayVec::new_const();
        #( #pushes )*
        children
    };

    /* `<label>:` and then one labelled branch per child, which is the shape the
     * hand-written impls use. A node with no children is just its label. */
    let display = if display_children.is_empty() {
        quote! {
            write!(out, #label)?;
            Ok(())
        }
    } else {
        let last = display_children.len() - 1;
        let branches = display_children.iter().enumerate().map(|(i, (child_label, render))| {
            /* push_* opens the first branch; next_* is pop + push, so siblings
             * after the first move rather than nest. The last one is the final
             * branch, and one pop closes the lot. */
            let open = match (i, i == last) {
                (0, true) => quote! { out.push_final_branch()?; },
                (0, false) => quote! { out.push_inter_branch()?; },
                (_, true) => quote! { out.next_final_branch()?; },
                (_, false) => quote! { out.next_inter_branch()?; },
            };
            let child_label = format!("{child_label}:");
            quote! {
                #open
                write!(out, #child_label)?;
                out.push_final_branch()?;
                #render
                out.pop_branch();
            }
        });
        let label = format!("{label}:");
        quote! {
            write!(out, #label)?;
            #( #branches )*
            out.pop_branch();
            Ok(())
        }
    };

    Ok(Parts {
        children,
        display: Some(display),
        data: data_field,
        span: span_field,
    })
}

/// `NumberOfCounters` -> "number of counters", `oracle_text` -> "oracle text".
///
/// The node's own name is almost always the label a hand-written `display`
/// would have written, spelled differently.
fn words(ident: &str) -> String {
    let mut out = String::with_capacity(ident.len() + 4);
    for (i, c) in ident.char_indices() {
        if c == '_' {
            out.push(' ');
        } else if c.is_uppercase() {
            if i != 0 {
                out.push(' ');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Is this type written as a `Box<...>`?
fn is_boxed(ty: &syn::Type) -> bool {
    let syn::Type::Path(path) = ty else { return false };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Box")
}
