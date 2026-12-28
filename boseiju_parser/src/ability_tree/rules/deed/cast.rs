use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active player> casts <passive spell>" and "<passive player> casts <passive spell>":
         * the finite third person singular, which is the agreement every trigger uses for a
         * subject other than "you" -- "whenever a player casts a spell", "whenever an opponent
         * casts a creature spell". Each deed carries both agreements the same way
         * `deed/draw.rs` does, because only the verb ending tells the finite clause apart from
         * the bare infinitive of a causative. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::DeedCastActive { deed } => {
                Ok(ParserNode::DeedCastActive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                })
            }
        },
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::DeedCastPassive { deed } => {
                Ok(ParserNode::DeedCastPassive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                })
            }
        },
        /* "<active player> cast <passive spell>" is an active cast spell deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::SpellPassive {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCastActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                ..
                            },
                    })),
                    ParserNode::SpellPassive { spell },
                ] => Ok(ParserNode::DeedCastActive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player> cast <passive spell>" is an passive cast spell deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::SpellPassive {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCastPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                ..
                            },
                    })),
                    ParserNode::SpellPassive { spell },
                ] => Ok(ParserNode::DeedCastPassive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<cast deed> without paying its mana cost" is the same cast, with the mana cost
         * waived: "you may cast it without paying its mana cost.", "you may cast that card
         * from exile without paying its mana cost."
         *
         * The tail attaches to the finished deed rather than being read inside each of the
         * four clause rules above, so every subject and every agreement takes it once the
         * waiver node `deed/mana_cost_waiver.rs` builds exists. */
        rule! {
            [
                ParserNode::DeedCastActive { deed },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::DeedCastActive { deed } => {
                Ok(ParserNode::DeedCastActive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: deed.caster.clone(),
                        spell: deed.spell.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&waiver.span()),
                    },
                })
            }
        },
        rule! {
            [
                ParserNode::DeedCastPassive { deed },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::DeedCastPassive { deed } => {
                Ok(ParserNode::DeedCastPassive {
                    deed: boseiju_tree::ability_tree::deed::cast::Cast {
                        caster: deed.caster.clone(),
                        spell: deed.spell.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&waiver.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
