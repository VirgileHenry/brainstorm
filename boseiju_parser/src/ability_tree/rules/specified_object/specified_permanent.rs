use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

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
    ]
    .into_iter()
}
