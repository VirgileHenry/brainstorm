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
        /* "<active creature> attacks" is an active attack deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedAttackActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::CreatureAttack(
                        boseiju_tree::ability_tree::deed::attack::CreatureAttack {
                            creature: creature.clone(),
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(attack_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive creature> attacks" is a passive attack deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedAttackPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::CreatureAttack(
                        boseiju_tree::ability_tree::deed::attack::CreatureAttack {
                            creature: creature.clone(),
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(attack_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player> attacks" is an active player attack deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedAttackActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: None,
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(attack_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player> attacks" is an active player attack deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedAttackPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: None,
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(attack_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active creature> attacks <passive player>" names the player the creature was declared
         * as attacking [CR 506.2], which is what `CreatureAttack::attacked` is for. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::DeedAttackActive { deed } => {
                Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::CreatureAttack(
                        boseiju_tree::ability_tree::deed::attack::CreatureAttack {
                            creature: creature.clone(),
                            attacked: Some(player.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(&player.span()),
                        },
                    ),
                })
            }
        },
        /* "<passive creature> attacks <passive player>" is the same deed in passive form, which
         * is the shape "whenever this creature attacks a player" and "whenever one or more
         * Merfolk you control attack a player" both read. */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::DeedAttackPassive { deed } => {
                Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::CreatureAttack(
                        boseiju_tree::ability_tree::deed::attack::CreatureAttack {
                            creature: creature.clone(),
                            attacked: Some(player.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(&player.span()),
                        },
                    ),
                })
            }
        },
        /* "<active player> attacks <passive player>" names the attacked player on a player
         * attack deed, as in "until your next turn, up to one target creature attacks a player
         * each combat if able"'s sibling reading "whenever you attack a player". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::PlayerPassive { player: attacked },
            ] => ParserNode::DeedAttackActive { deed } => {
                Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: None,
                            attacked: Some(attacked.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&attacked.span()),
                        },
                    ),
                })
            }
        },
        /* "<passive player> attacks <passive player>" is the same deed in passive form, which is
         * the shape every "whenever you attack a player" trigger condition reads. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::PlayerPassive { player: attacked },
            ] => ParserNode::DeedAttackPassive { deed } => {
                Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: None,
                            attacked: Some(attacked.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&attacked.span()),
                        },
                    ),
                })
            }
        },
        /* "<passive player> attacks <passive player> with <passive creature>" fills both slots at
         * once: "whenever you attack a player with one or more equipped creatures". */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::PlayerPassive { player: attacked },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    },
                )),
                ParserNode::CreaturePassive { creature },
            ] => ParserNode::DeedAttackPassive { deed } => {
                Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: Some(creature.clone()),
                            attacked: Some(attacked.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&creature.span()),
                        },
                    ),
                })
            }
        },
        /* "<active player> attacks with <passive creature>" names the creatures the player
         * declared as attackers, which is what `PlayerAttack::attack_with` is for. The attacking
         * player is still the subject -- it is their attack [CR 506.3a] -- so this is the same
         * player attack deed the two rules above build, only with the slot filled.
         *
         * `CreaturePassive` carries every reference the corpus writes here: "one or more
         * creatures", "two or more creatures", "one or more Elves", "one or more legendary
         * creatures". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    },
                )),
                ParserNode::CreaturePassive { creature },
            ] => ParserNode::DeedAttackActive { deed } => {
                Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: Some(creature.clone()),
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&creature.span()),
                        },
                    ),
                })
            }
        },
        /* "<passive player> attacks with <passive creature>" is the same deed in passive form,
         * which is the shape every "whenever you attack with one or more creatures" trigger
         * condition reads. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: _attack_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    },
                )),
                ParserNode::CreaturePassive { creature },
            ] => ParserNode::DeedAttackPassive { deed } => {
                Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PlayerAttack(
                        boseiju_tree::ability_tree::deed::attack::PlayerAttack {
                            player: player.clone(),
                            attack_with: Some(creature.clone()),
                            attacked: None,
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&creature.span()),
                        },
                    ),
                })
            }
        },
        /* "<active permanent> attacks" is an active permanent attack deed.
         *
         * Only creatures attack, but the text does not always name the attacker as one: a
         * crewed Vehicle, an animated land and a token are each referred to by the type they
         * are printed with ("whenever this Vehicle attacks", "whenever this land attacks"),
         * and none of those references is a creature reference. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
            ] => ParserNode::DeedAttackActive { deed } => {
                Ok(ParserNode::DeedAttackActive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PermanentAttack(
                        boseiju_tree::ability_tree::deed::attack::PermanentAttack {
                            permanent: permanent.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(attack_span),
                        },
                    ),
                })
            }
        },
        /* "<passive permanent> attacks" is a passive permanent attack deed, which is the form
         * every "whenever this Vehicle attacks" trigger condition reads. */
        rule! {
            [
                ParserNode::PermanentPassive { permanent },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
            ] => ParserNode::DeedAttackPassive { deed } => {
                Ok(ParserNode::DeedAttackPassive {
                    deed: boseiju_tree::ability_tree::deed::attack::Attack::PermanentAttack(
                        boseiju_tree::ability_tree::deed::attack::PermanentAttack {
                            permanent: permanent.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(attack_span),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
