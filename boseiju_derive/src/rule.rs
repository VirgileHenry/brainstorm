//! `rule!`, which states a parser rule's shape once instead of twice.
//!
//! A `ParserRule` says the same thing in two places: `expanded` is a list of
//! node ids, built by constructing a dummy of each node and asking for its id,
//! and `reduction` matches the very same sequence again as a pattern. Nothing
//! checks that the two agree, and when they disagree the rule silently matches
//! something its reduction then rejects -- and a reduction that returns `Err`
//! fails the whole card rather than dropping that one derivation.
//!
//! There are 705 of these written out by hand. The duplication is also most of
//! why a rule is thirty lines: the construction and the pattern differ only in
//! that one writes `Default::default()` where the other binds a name.
//!
//! So write the pattern, and let the id expression be derived from it:
//!
//! ```ignore
//! rule! {
//!     [
//!         ParserNode::LexerToken(Token::KeywordAction(Tensed {
//!             keyword_action: mtg_data::KeywordAction::Search,
//!             tense,
//!             #[cfg(feature = "spanned_tree")]
//!             span,
//!         })),
//!         ParserNode::ZoneReference { zone },
//!     ] => ParserNode::DeedSearchActive { deed } => {
//!         Ok(ParserNode::DeedSearchActive { deed: /* built from `zone` */ })
//!     }
//! }
//! ```
//!
//! Every binding becomes `Default::default()` on the construction side and
//! stays a binding on the pattern side, so the id and the match cannot drift.
//! Concrete values are kept: `keyword_action: KeywordAction::Search` decides
//! which id this is, and replacing it with a default would silently key the rule
//! on whichever keyword action happens to be `Default`.
//!
//! `#[cfg(feature = "spanned_tree")]` on a field carries to both sides, so both
//! feature configurations compile from one spelling.
//!
//! A `..` rest pattern is rejected: the construction side would have to name
//! every remaining field and the macro cannot know them. Spell the fields out.
//!
//! ## When the id needs a runtime value
//!
//! A rule generated over a list of kinds -- one per counter, one per zone, one
//! per mana symbol -- has an id that depends on *which* kind, and the pattern
//! side only binds it. Write `<pattern> = <expression>` for that element:
//!
//! ```ignore
//! [
//!     ParserNode::LexerToken(Token::AmbiguousToken(AmbiguousToken::Your { span })),
//!     ParserNode::LexerToken(Token::OwnableZone(zone)) = ParserNode::LexerToken(Token::OwnableZone(zone)),
//! ]
//! ```
//!
//! The left side matches, the right side builds the id. This is the one place
//! the shape is still stated twice, and it is one line next to the thing it
//! describes rather than thirty lines away.

use quote::quote;

pub struct Rule {
    expanded: Vec<Consumed>,
    merged: syn::Pat,
    body: syn::Block,
}

/// One node a rule consumes: the pattern it matches, and optionally the
/// expression to take its id from when the pattern alone cannot say.
struct Consumed {
    pattern: syn::Pat,
    id_from: Option<syn::Expr>,
}

impl syn::parse::Parse for Consumed {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let pattern = syn::Pat::parse_single(input)?;
        /* `=>` cannot appear inside the bracketed list, so a lone `=` here is
         * unambiguous. */
        let id_from = if input.peek(syn::Token![=]) {
            input.parse::<syn::Token![=]>()?;
            Some(input.parse::<syn::Expr>()?)
        } else {
            None
        };
        Ok(Consumed { pattern, id_from })
    }
}

impl syn::parse::Parse for Rule {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let content;
        syn::bracketed!(content in input);
        let expanded = content
            .parse_terminated(Consumed::parse, syn::Token![,])?
            .into_iter()
            .collect::<Vec<_>>();
        if expanded.is_empty() {
            return Err(syn::Error::new(
                content.span(),
                "a rule has to consume at least one node",
            ));
        }

        input.parse::<syn::Token![=>]>()?;
        let merged = syn::Pat::parse_single(input)?;
        input.parse::<syn::Token![=>]>()?;
        let body = input.parse::<syn::Block>()?;

        Ok(Rule { expanded, merged, body })
    }
}

pub fn expand(rule: Rule) -> syn::Result<proc_macro2::TokenStream> {
    let ids = rule
        .expanded
        .iter()
        .map(|consumed| match &consumed.id_from {
            Some(expr) => Ok(quote! { #expr }),
            None => construction(&consumed.pattern),
        })
        .collect::<syn::Result<Vec<_>>>()?;
    let merged = construction(&rule.merged)?;
    let patterns = rule.expanded.iter().map(|consumed| &consumed.pattern);
    let body = &rule.body;

    Ok(quote! {
        crate::ability_tree::rules::ParserRule {
            expanded: crate::ability_tree::rules::RuleLhs::new(&[
                #( ::idris::Idris::id(&#ids) ),*
            ]),
            merged: ::idris::Idris::id(&#merged),
            reduction: |nodes: &[crate::ability_tree::ParserNode]| match nodes {
                [ #( #patterns ),* ] => #body,
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: crate::ability_tree::rules::ParserRuleDeclarationLocation::here(),
        }
    })
}

/// The pattern, read as a constructor.
///
/// Bindings and wildcards become `Default::default()`; everything else is kept
/// exactly as written, because a concrete value in a pattern is what decides
/// which node id the rule is keyed on.
fn construction(pat: &syn::Pat) -> syn::Result<proc_macro2::TokenStream> {
    match pat {
        syn::Pat::Ident(ident) if ident.subpat.is_none() => Ok(quote! { Default::default() }),
        syn::Pat::Ident(ident) => {
            let (_, subpat) = ident.subpat.as_ref().expect("checked above");
            construction(subpat)
        }
        syn::Pat::Wild(_) => Ok(quote! { Default::default() }),
        syn::Pat::Rest(rest) => Err(syn::Error::new_spanned(
            rest,
            "`..` cannot be turned into a constructor: the macro would have to name the fields it \
             stands for and it cannot know them. Spell them out -- a field you do not care about \
             is `field_name` on its own, which becomes Default::default() here.",
        )),
        syn::Pat::Path(path) => Ok(quote! { #path }),
        syn::Pat::Lit(lit) => Ok(quote! { #lit }),
        syn::Pat::Paren(paren) => construction(&paren.pat),
        syn::Pat::Tuple(tuple) => {
            let elems = tuple
                .elems
                .iter()
                .map(construction)
                .collect::<syn::Result<Vec<_>>>()?;
            Ok(quote! { ( #( #elems ),* ) })
        }
        syn::Pat::TupleStruct(tuple) => {
            let path = &tuple.path;
            let elems = tuple
                .elems
                .iter()
                .map(construction)
                .collect::<syn::Result<Vec<_>>>()?;
            Ok(quote! { #path ( #( #elems ),* ) })
        }
        syn::Pat::Struct(structure) => {
            if let Some(rest) = &structure.rest {
                return Err(syn::Error::new_spanned(
                    rest,
                    "`..` cannot be turned into a constructor: the macro would have to name the \
                     fields it stands for and it cannot know them. Spell them out -- a field you \
                     do not care about is `field_name` on its own, which becomes Default::default() \
                     here.",
                ));
            }
            let path = &structure.path;
            let fields = structure
                .fields
                .iter()
                .map(|field| {
                    let attrs = &field.attrs;
                    let member = &field.member;
                    let value = construction(&field.pat)?;
                    Ok(quote! { #( #attrs )* #member: #value })
                })
                .collect::<syn::Result<Vec<_>>>()?;
            Ok(quote! { #path { #( #fields ),* } })
        }
        other => Err(syn::Error::new_spanned(
            other,
            "rule! accepts the patterns a node is written with: a path, a tuple struct, a struct \
             with named fields, a literal, or a binding. This one has no constructor to derive.",
        )),
    }
}
