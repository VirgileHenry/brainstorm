use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// "<past participle> this way" restricts a noun to the objects an earlier clause of the same
/// ability did that deed to: "destroy all creatures. creatures destroyed this way can't be
/// regenerated.", "you gain 1 life for each card exiled this way", "put all land cards revealed
/// this way into your hand".
///
/// The words come *after* the noun and leave the rest of the noun phrase alone -- "each nonland
/// card revealed this way" still has its count and its `Non` specifier -- so this is a specifier
/// and not a reference. That is the whole difference from `object/affected_by_deed.rs`, which
/// reads the same participles *before* the noun ("the exiled card") and there replaces the noun
/// phrase outright. Both build the same [`object::AffectedByDeed`] node, which is why the
/// participle list and its deed lookup are shared with that module rather than written twice
/// (D-180).
///
/// Two layers, the wiring `state_specifiers.rs` uses: the two tokens make an
/// `AffectedThisWaySpecifier`, and that lifts into each object family's specifier enum. The
/// families' existing "<kind> <specifiers>" rules then place it, which is where English puts it,
/// so no placement rule is needed.
///
/// The spell family is left out: "a spell countered this way" is written as the subject of a
/// condition ("if a spell is countered this way"), never as a noun phrase a deed is done to, and
/// a specifier that no rule can reach is a rule that only costs table space.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "<past participle> this way" makes the anaphoric specifier.
     *
     * One rule per participle, because the id a rule is keyed on is the id of the *value* in the
     * token and not of the token family. The reduction is shared and reads the deed back out of
     * whichever token matched, the way `object/affected_by_deed.rs` does. */
    let participles_to_specifiers = crate::ability_tree::rules::object::affected_by_deed::deed_tokens()
        .map(|deed| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(deed).id(),
                ParserNode::LexerToken(Token::AdverbialManner(intermediate::AdverbialManner::ThisWay {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::AffectedThisWaySpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(deed_token),
                    ParserNode::LexerToken(Token::AdverbialManner(intermediate::AdverbialManner::ThisWay {
                        #[cfg(feature = "spanned_tree")]
                            span: this_way_span,
                    })),
                ] => Ok(ParserNode::AffectedThisWaySpecifier {
                    specifier: object::AffectedByDeed {
                        deed: crate::ability_tree::rules::object::affected_by_deed::named_deed(deed_token)?,
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(deed_token).merge(this_way_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let lifts = vec![
        /* "<anaphoric specifier>" is an artifact specifier, as in "artifacts destroyed this
         * way". */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
        /* "<anaphoric specifier>" is a card specifier, as in "cards exiled this way" -- by far
         * the commonest noun of the family, because the deeds that move cards about are the ones
         * a later clause needs to point back at. */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::CardSpecifier { specifier } => {
                Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
        /* "<anaphoric specifier>" is a creature specifier, as in "a creature destroyed this
         * way". */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
        /* "<anaphoric specifier>" is an enchantment specifier, as in "enchantments destroyed this
         * way". */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
        /* "<anaphoric specifier>" is a land specifier, as in "lands sacrificed this way". */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
        /* "<anaphoric specifier>" is a permanent specifier, as in "each permanent sacrificed this
         * way". */
        rule! {
            [
                ParserNode::AffectedThisWaySpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::AffectedThisWay(*specifier),
                })
            }
        },
    ];

    participles_to_specifiers.into_iter().chain(lifts)
}
