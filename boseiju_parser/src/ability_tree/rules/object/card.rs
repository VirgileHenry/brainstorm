mod top_cards_of_library;

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "that card" and "those cards" are anaphoric card references, as in "exile that card" or
/// "put those cards into your graveyard". The card family had no demonstrative anaphor at all
/// -- only "this card", which is the self reference -- although every permanent kind has had
/// one for a while, so these are the four rules that bring it in line.
///
/// Like the other families' anaphors they are written against the bare "card" noun rather than
/// against a whole specified card: the counted wordings ("target card", "two cards") go through
/// the quantifier rules above, and an anaphor names no count. For the same reason the plural
/// says no more about how many than the singular does -- the count belongs to the antecedent,
/// which the sentence that introduced it already carries -- so both demonstratives reduce to
/// the same node, read both ways (active, for a clause acting on the cards, and passive, for
/// one only describing them).
fn demonstrative_anaphor_rules() -> [ParserRule; 4] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let default_card_rules = vec![
        /* "<quantifier active> <specified card>" is an active card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierActive { count }, ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&card.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified card>" is a passive card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierPassive { count }, ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&card.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified card>" is a card with an implicit "all", in both voices.
         *
         * Cards were the one object family with no reading at all for the article-less
         * plural -- "cards in graveyards lose all abilities." (Yixlid Jailer) died at the
         * first word -- so both twins are new here where the other six only lacked the
         * passive one. The count spans nothing at the start of the noun, because no word in
         * the text carries it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().empty_at_start(),
                            },
                        ),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().empty_at_start(),
                            },
                        ),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "another <quantifier active> <specified card>" is the "other" half of "another" in front
         * of a quantifier the text spells out: "return another target elf card from your
         * graveyard to your hand.", "return another target creature card from your graveyard to
         * your hand."
         *
         * "another" is "an" plus "other". The rule below is the reading where the count is
         * written as well -- "target" carries it -- so only the "other" half is left for the
         * determiner and the quantifier the text wrote is kept as it stands; the sibling rule
         * underneath is the reading where the determiner carries both. The specifier is the same
         * `Another` specifier the bare word "other" already builds in front of a noun; what needs
         * a rule of its own is only that the corpus writes the determiner *before* the
         * quantifier, where a specifier list cannot reach. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: another_span,
                })),
                ParserNode::QuantifierActive { count },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.clone(),
                        card: card.add_factor_specifier(object::specified_object::CardSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified card>" is a + other card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedCard { card },
                ] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: quantifier::PassiveQuantifier::Count(quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *another_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *another_span,
                        }),
                        card: card.add_factor_specifier(object::specified_object::CardSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified card>" can be used as a card reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedCard {
                        #[cfg(feature = "spanned_tree")]
                        card,
                        ..
                    },
                ] => Ok(ParserNode::CardPassive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this card" is the active twin of the rule above: a card that names itself as the object
         * an imperative acts upon, as in "return this card from your graveyard to your hand".
         *
         * It is written against the bare "card" noun rather than against a whole specified card,
         * which the passive rule accepts, because the kinds that carry a noun of their own already
         * reach an active card through the permanent path: "this creature" is a creature, which
         * lifts to a permanent, which lifts to a card, and that derivation keeps the creature-ness
         * that a self referencing card throws away. Only the bare noun has no other derivation. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<own card name>" is always a self referencing card */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: *start_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" makes a previously mentionned card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned card, as in
         * "search your library for up to two enchantment cards, reveal them". The anaphor
         * names no antecedent, so it states no count of its own either: the count belongs to
         * the antecedent, which the preceding deed already carries. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "<permanent active>" is a card active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentActive { permanent }] => Ok(ParserNode::CardActive {
                    card: permanent.to_card(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent passive>" is a card passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentPassive { permanent }] => Ok(ParserNode::CardPassive {
                    card: permanent.to_card(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    [
        default_card_rules,
        demonstrative_anaphor_rules().into_iter().collect::<Vec<_>>(),
        top_cards_of_library::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
