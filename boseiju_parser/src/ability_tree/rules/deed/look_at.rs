use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active card>" is a looked at object, as in "look at the top four cards of your library" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardActive {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::LookedAtObject {
                looked_at: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardActive { card }] => Ok(ParserNode::LookedAtObject {
                    looked_at: boseiju_tree::ability_tree::deed::look_at::LookedAtObject::ActiveCard(card.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive card>" is a looked at object, as in the card a trigger condition names */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardPassive {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::LookedAtObject {
                looked_at: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardPassive { card }] => Ok(ParserNode::LookedAtObject {
                    looked_at: boseiju_tree::ability_tree::deed::look_at::LookedAtObject::PassiveCard(card.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<zone>" is a looked at object, as in "look at target opponent's hand" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ZoneReference {
                zone: Default::default(),
            }
            .id()]),
            merged: ParserNode::LookedAtObject {
                looked_at: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ZoneReference { zone }] => Ok(ParserNode::LookedAtObject {
                    looked_at: boseiju_tree::ability_tree::deed::look_at::LookedAtObject::Zone(zone.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "look at <looked at object>" is an active look at deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::LookAt {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::LookedAtObject {
                    looked_at: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedLookAtActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::LookAt {
                                #[cfg(feature = "spanned_tree")]
                                    span: look_at_span,
                            },
                    })),
                    ParserNode::LookedAtObject { looked_at },
                ] => Ok(ParserNode::DeedLookAtActive {
                    deed: boseiju_tree::ability_tree::deed::look_at::LookAtActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: look_at_span.empty_at_start(),
                            },
                        ),
                        looked_at: looked_at.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: look_at_span.merge(&looked_at.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> looks at <looked at object>" is an active look at deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::LookAt {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::LookedAtObject {
                    looked_at: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedLookAtActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::PlayerAction::LookAt { .. },
                    })),
                    ParserNode::LookedAtObject { looked_at },
                ] => Ok(ParserNode::DeedLookAtActive {
                    deed: boseiju_tree::ability_tree::deed::look_at::LookAtActive {
                        player: player.clone(),
                        looked_at: looked_at.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&looked_at.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> looks at <looked at object>" is a passive look at deed,
         * as in "whenever a player looks at the top card of their library" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::LookAt {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::LookedAtObject {
                    looked_at: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedLookAtPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::PlayerAction::LookAt { .. },
                    })),
                    ParserNode::LookedAtObject { looked_at },
                ] => Ok(ParserNode::DeedLookAtPassive {
                    deed: boseiju_tree::ability_tree::deed::look_at::LookAtPassive {
                        player: player.clone(),
                        looked_at: looked_at.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&looked_at.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
