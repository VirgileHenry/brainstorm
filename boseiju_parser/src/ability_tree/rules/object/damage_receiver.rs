use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a countless receiver kind in the "all" an article-less plural leaves implicit.
fn all_of_kind(kind: object::kind::DamageReceiverKind) -> object::DamageReceiver {
    object::DamageReceiver::Reference(object::reference::DamageReceiverReference {
        quantifier: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
            boseiju_tree::ability_tree::quantifier::All {
                #[cfg(feature = "spanned_tree")]
                span: kind.span().empty_at_start(),
            },
        ),
        #[cfg(feature = "spanned_tree")]
        span: kind.span(),
        kind,
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<quantifier active> <damage receiver kind>" is a damage receiver */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::DamageReceiverKind {
                    receiver: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::DamageReceiverKind { receiver },
                ] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::Reference(object::reference::DamageReceiverReference {
                        quantifier: count.clone(),
                        kind: receiver.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&receiver.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified creature>" is a damage receiver with an implicit "all", as in "prevent all
         * damage that would be dealt to creatures you control." An article-less plural names a
         * set and no count, exactly as it does for every other reference family -- this is the
         * implicit "all" rule of `object/permanent.rs`, written for the receiver.
         *
         * Written against the two specified objects that carry no count rather than against the
         * whole `DamageReceiverKind`, which would also match the player kinds: a player
         * reference brings its own count, so wrapping one in an "all" would be a second, wrong
         * reading of a span that already reduces correctly through the `PlayerActive` rule
         * below. */
        rule! {
            [ParserNode::SpecifiedCreature { creature }] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver {
                    receiver: all_of_kind(object::kind::DamageReceiverKind::Creature(creature.clone())),
                })
            }
        },
        /* "<specified planeswalker>" is a damage receiver with an implicit "all" too, as in
         * "prevent all damage that would be dealt to planeswalkers you control." */
        rule! {
            [ParserNode::SpecifiedPlaneswalker { planeswalker }] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver {
                    receiver: all_of_kind(object::kind::DamageReceiverKind::Planeswalker(planeswalker.clone())),
                })
            }
        },
        /* "<player active>" is a damage receiver: a player reference carries its own count */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id()]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PlayerActive { player }] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::Player(player.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player passive>" is a damage receiver too: a described receiver is not targeted */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id()]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PlayerPassive { player }] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::PlayerPassive(player.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "any target" can be used as a damage receiver reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::AnyTarget(object::AnyTarget {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that creature" is a damage receiver with no count of its own.
         * Written against the two raw tokens rather than against a whole
         * `CreatureActive`, because the counted wordings ("target creature")
         * already reach a receiver through the quantifier plus kind rule above,
         * so a rule over the node would give them a second derivation of the
         * same receiver over the same span. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Creature,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Creature,
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::Creature(object::Creature::PreviouslyMentionned(
                        object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(end_span),
                        },
                    )),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" makes a previously mentionned damage receiver */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DamageReceiver {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(countless_rules())
}

/// The receivers that carry no count of their own, beyond the "that creature" and "it" of
/// [`rules`].
///
/// [`object::DamageReceiver::SelfReferencing`] had no rule building it at all, so "prevent all
/// damage that would be dealt to ~." and "...to this creature." died on the noun while
/// "...to you." and "...to target creature." parsed. Like the "that creature" rule above these
/// are written against the raw tokens rather than against a whole `CreatureActive`: a rule over
/// the node would also match "target creature", which already reaches a receiver through the
/// quantifier plus kind rule, and the payload a rule is keyed on is the token's, not the node's
/// -- so a node-level rule could only reject the counted forms by returning `Err`, which fails
/// the whole card.
fn countless_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let fixed_rules = vec![
        /* "~" is a damage receiver: the card naming itself names no count. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "enchanted creature" and "equipped creature" are damage receivers, as in "prevent all
         * damage that would be dealt to enchanted creature." The aura or Equipment names the
         * object it is attached to, which is one object and so carries no count either. */
        rule! {
            [
                ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::AttachedCreature {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::Creature(object::Creature::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    })),
                })
            }
        },
    ];

    /* "this <card type>" is a damage receiver, as in "prevent all damage that would be dealt to
     * this creature." Generated over every card type because which noun a card writes follows
     * from what the card is -- "this creature", "this permanent", "this land" -- rather than
     * from grammar, exactly as `object/creature/self_referencing.rs` spells it for creatures. */
    let self_referencing_rules = terminal::CardType::all().map(|card_type| {
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: this_span,
                })),
                /* The id depends on which card type this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::CardType(_card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver {
                    receiver: object::DamageReceiver::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: this_span.merge(&_card_type.span),
                    }),
                })
            }
        }
    });

    fixed_rules.into_iter().chain(self_referencing_rules)
}
