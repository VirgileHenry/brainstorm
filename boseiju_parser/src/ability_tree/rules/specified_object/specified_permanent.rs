use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds "<specifiers> <supertype> <specifiers>", the shape where a supertype word stands in for
/// the noun it would normally modify.
///
/// Oracle text writes a supertype as a bare noun — "tokens you control", "attacking tokens you
/// control" — and means a permanent of that supertype [CR 205.4a], so the tree is the one the
/// spelled-out "token permanents you control" would build: the elided noun is
/// `PermanentKind::Permanent`, and the supertype joins the specifiers around it. Both specifier
/// lists are optional because English places some specifiers before the noun and some after it,
/// exactly as in the three rules above.
fn permanent_from_bare_supertype(
    leading: Option<&object::specified_object::Specifiers<object::specified_object::PermanentSpecifier>>,
    _supertype: &object::specified_object::SupertypeSpecifier,
    trailing: Option<&object::specified_object::Specifiers<object::specified_object::PermanentSpecifier>>,
) -> ParserNode {
    let mut specifiers = object::specified_object::Specifiers::Single(
        object::specified_object::PermanentSpecifier::Supertype(_supertype.clone()),
    );
    if let Some(leading) = leading {
        specifiers = leading.merge_specifiers(specifiers);
    }
    if let Some(trailing) = trailing {
        specifiers = specifiers.merge_specifiers(trailing.clone());
    }

    #[cfg(feature = "spanned_tree")]
    let span = {
        let mut span = _supertype.span();
        if let Some(leading) = leading {
            span = span.merge(&leading.span());
        }
        if let Some(trailing) = trailing {
            span = span.merge(&trailing.span());
        }
        span
    };

    ParserNode::SpecifiedPermanent {
        permanent: object::specified_object::SpecifiedPermanent {
            /* The elided noun sits right after the supertype word that stands in for it. */
            kind: object::kind::PermanentKind::Permanent {
                #[cfg(feature = "spanned_tree")]
                span: _supertype.span().empty_at_end(),
            },
            specifiers: Some(specifiers),
            #[cfg(feature = "spanned_tree")]
            span,
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<permanent kind>" is the default specified permanent */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentKind { permanent }] => Ok(ParserNode::SpecifiedPermanent {
                    permanent: object::specified_object::SpecifiedPermanent {
                        kind: permanent.clone(),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span(),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent kind> <permanent specifiers>" is a specified permanent, as in "permanents
         * you control" or "each permanent on the battlefield".
         *
         * Without this rule nothing in the grammar consumed `PermanentSpecifiers` at all, so
         * every lift into `PermanentSpecifier` was dead and the bare "permanent" noun could take
         * no specifier of any kind — `specified_card.rs` has carried the same rule for cards all
         * along. The kinds that have a noun of their own (creature, land, artifact,
         * enchantment) specify themselves and only then lift to a permanent kind, so for those
         * this rule is a second derivation of the same reference rather than the only one. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentKind {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::PermanentSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentKind { permanent },
                    ParserNode::PermanentSpecifiers { specifiers },
                ] => Ok(ParserNode::SpecifiedPermanent {
                    permanent: object::specified_object::SpecifiedPermanent {
                        kind: permanent.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&specifiers.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent specifiers> <permanent kind>" is a specified permanent, as in "other
         * permanents" or "red permanents".
         *
         * English puts some specifiers before the noun and some after it, so a specified object
         * needs all three shapes; `specified_creature/` already carries them for creatures as
         * three separate modules. Without this one "other permanents you control have hexproof."
         * had nowhere to put the leading "other". */
        rule! {
            [
                ParserNode::PermanentSpecifiers { specifiers },
                ParserNode::PermanentKind { permanent },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(ParserNode::SpecifiedPermanent {
                    permanent: object::specified_object::SpecifiedPermanent {
                        kind: permanent.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: specifiers.span().merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<permanent specifiers> <permanent kind> <permanent specifiers>" is a specified
         * permanent, as in "other permanents you control". The two lists are merged into one,
         * the way `specifiers_creature_specifiers` merges them. */
        rule! {
            [
                ParserNode::PermanentSpecifiers { specifiers: leading },
                ParserNode::PermanentKind { permanent },
                ParserNode::PermanentSpecifiers { specifiers: trailing },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(ParserNode::SpecifiedPermanent {
                    permanent: object::specified_object::SpecifiedPermanent {
                        kind: permanent.clone(),
                        specifiers: Some(leading.merge_specifiers(trailing.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: leading.span().merge(&trailing.span()),
                    },
                })
            }
        },
        /* "<supertype>" on its own is a permanent of that supertype, as in "tokens have haste."
         *
         * A supertype is written before the card types on a type line and the grammar only read
         * it that way, through `SupertypeSpecifier`: the word needed a noun after it. Oracle text
         * also writes it as the noun itself — "tokens you control have flying." (Starry-Eyed
         * Skyrider), "whenever a token you control enters" — where the type it restricts is left
         * out and the object is a permanent of any type. These four rules give the word that
         * reading, in the same four specifier placements the rules above give a spelled-out noun,
         * so every position a permanent can appear in reaches it at once rather than one verb at
         * a time. */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(permanent_from_bare_supertype(None, specifier, None))
            }
        },
        /* "<supertype> <permanent specifiers>", as in "tokens you control". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
                ParserNode::PermanentSpecifiers { specifiers },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(permanent_from_bare_supertype(None, specifier, Some(specifiers)))
            }
        },
        /* "<permanent specifiers> <supertype>", as in "attacking tokens". */
        rule! {
            [
                ParserNode::PermanentSpecifiers { specifiers },
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(permanent_from_bare_supertype(Some(specifiers), specifier, None))
            }
        },
        /* "<permanent specifiers> <supertype> <permanent specifiers>", as in "attacking tokens
         * you control". */
        rule! {
            [
                ParserNode::PermanentSpecifiers { specifiers: leading },
                ParserNode::SupertypeSpecifier { specifier },
                ParserNode::PermanentSpecifiers { specifiers: trailing },
            ] => ParserNode::SpecifiedPermanent { permanent } => {
                Ok(permanent_from_bare_supertype(Some(leading), specifier, Some(trailing)))
            }
        },
    ]
    .into_iter()
}
