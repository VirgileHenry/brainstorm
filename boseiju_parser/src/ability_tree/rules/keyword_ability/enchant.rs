use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability;
use boseiju_tree::ability_tree::number;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::player;
use boseiju_tree::ability_tree::quantifier;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "enchant <specified permanent>" is the enchant keyword ability.
         *
         * The object an aura enchants is written as a bare noun with no quantifier of its own —
         * "enchant creature", "enchant land", "enchant creature you control", "enchant nonland
         * permanent" — and CR 702.5b says it is a target, exactly one of it. So the quantifier
         * is the implicit "target" the wording leaves out, built empty at the end of the keyword
         * the way `deed/draw.rs` builds the elided "you".
         *
         * This rule used to be keyed on the literal `CardType::Creature` token and built the
         * whole permanent reference out of nothing, so "enchant creature" was the only aura
         * subject in the grammar: "enchant land" (85 printings), "enchant creature you control"
         * (47), "enchant permanent" (23), "enchant artifact" (20) and "enchant nonland
         * permanent" all died on the noun. `SpecifiedPermanent` covers every one of them,
         * "creature" included, so the literal rule it replaces is a strict special case. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                    keyword_ability: mtg_data::KeywordAbility::Enchant,
                    #[cfg(feature = "spanned_tree")]
                    span: enchant_span,
                })),
                ParserNode::SpecifiedPermanent { permanent },
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                #[cfg(feature = "spanned_tree")]
                use boseiju_span::Spanned;
                #[cfg(feature = "spanned_tree")]
                let permanent_span = permanent.span();
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: ability::KeywordAbility {
                        keyword: ability::keyword_ability::ExpandedKeywordAbility::Enchant(
                            ability::keyword_ability::EnchantKeywordAbility {
                                enchantable_object: object::Permanent::Reference(object::reference::PermanentReference {
                                    quantifier: quantifier::ActiveQuantifier::Target(quantifier::TargetQuantifier {
                                        number: number::Number::Flat(number::FlatNumber {
                                            number: 1,
                                            #[cfg(feature = "spanned_tree")]
                                            span: enchant_span.empty_at_end(),
                                        }),
                                        #[cfg(feature = "spanned_tree")]
                                        span: enchant_span.empty_at_end(),
                                    }),
                                    permanent: permanent.clone(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent_span,
                                }),
                                #[cfg(feature = "spanned_tree")]
                                span: enchant_span.merge(&permanent_span),
                            },
                        ),
                        /* Fixme */
                        ability: ability::WrittenAbility::Spell(ability::spell::SpellAbility {
                            effects: boseiju_tree::HeapArrayVec::new(),
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: enchant_span.merge(&permanent_span),
                    },
                })
            }
        },
        /* "enchant player" is the enchant keyword ability over a player.
         *
         * The other half of the aura subject, and the half `SpecifiedPermanent` cannot reach: a
         * player is not a permanent. Same implicit "target" as above (CR 702.5b), built empty at
         * the end of the keyword, and the same bare noun with no quantifier of its own.
         *
         * Keyed on the bare player noun rather than on a whole player reference, because
         * `PlayerActive` always carries a count -- `SpecifiedPlayer` holds its quantifier -- so
         * there is no countless player node for the noun to reduce to, the way
         * `SpecifiedPermanent` is the countless form on the permanent side. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                    keyword_ability: mtg_data::KeywordAbility::Enchant,
                    #[cfg(feature = "spanned_tree")]
                    span: enchant_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: enchanted_player(
                        None,
                        #[cfg(feature = "spanned_tree")]
                        enchant_span,
                        #[cfg(feature = "spanned_tree")]
                        player_span,
                    ),
                })
            }
        },
        /* "enchant opponent" is the enchant keyword ability over a player, restricted to the
         * opponents -- the same noun with the "opponent" specifier the player rules attach, which
         * is where that specifier lives for "target opponent" too. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                    keyword_ability: mtg_data::KeywordAbility::Enchant,
                    #[cfg(feature = "spanned_tree")]
                    span: enchant_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: enchanted_player(
                        Some(object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Opponent(
                                player::player_specifier::OpponentSpecifier {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *player_span,
                                },
                            ),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        enchant_span,
                        #[cfg(feature = "spanned_tree")]
                        player_span,
                    ),
                })
            }
        },
    ]
    .into_iter()
}

/// The shared body of the two "enchant <player noun>" rules: the noun, whatever specifier it came
/// with, and the implicit "target" CR 702.5b gives every aura subject.
fn enchanted_player(
    specifiers: Option<
        object::specified_object::Specifiers<player::player_specifier::PlayerSpecifier<quantifier::ActiveQuantifier>>,
    >,
    #[cfg(feature = "spanned_tree")] enchant_span: &boseiju_span::Span,
    #[cfg(feature = "spanned_tree")] player_span: &boseiju_span::Span,
) -> ability::KeywordAbility {
    ability::KeywordAbility {
        keyword: ability::keyword_ability::ExpandedKeywordAbility::EnchantPlayer(
            ability::keyword_ability::EnchantPlayerKeywordAbility {
                enchantable_player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                    count: quantifier::ActiveQuantifier::Target(quantifier::TargetQuantifier {
                        number: number::Number::Flat(number::FlatNumber {
                            number: 1,
                            #[cfg(feature = "spanned_tree")]
                            span: enchant_span.empty_at_end(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: enchant_span.empty_at_end(),
                    }),
                    specifiers,
                    #[cfg(feature = "spanned_tree")]
                    span: *player_span,
                }),
                #[cfg(feature = "spanned_tree")]
                span: enchant_span.merge(player_span),
            },
        ),
        /* Fixme: same placeholder the permanent rule above leaves, for the same reason. */
        ability: ability::WrittenAbility::Spell(ability::spell::SpellAbility {
            effects: boseiju_tree::HeapArrayVec::new(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        #[cfg(feature = "spanned_tree")]
        span: enchant_span.merge(player_span),
    }
}
