use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "this enchantment" is a self referencing enchantment (active) */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Enchantment,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::EnchantmentActive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: this_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Enchantment,
                        #[cfg(feature = "spanned_tree")]
                            span: enchatment_span,
                    })),
                ] => Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: enchatment_span.merge(this_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this enchantment" is a self referencing enchantment (passive) */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Enchantment,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: this_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Enchantment,
                        #[cfg(feature = "spanned_tree")]
                            span: enchatment_span,
                    })),
                ] => Ok(ParserNode::EnchantmentPassive {
                    enchantment: object::Enchantment::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: enchatment_span.merge(this_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier active> <specified enchantment>" is an active enchantment */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedEnchantment {
                    enchantment: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::EnchantmentActive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::SpecifiedEnchantment { enchantment },
                ] => Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
                        quantifier: count.clone(),
                        enchantment: enchantment.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&enchantment.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified enchantment>" is a passive enchantment */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedEnchantment {
                    enchantment: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierPassive { count },
                    ParserNode::SpecifiedEnchantment { enchantment },
                ] => Ok(ParserNode::EnchantmentPassive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
                        quantifier: count.clone(),
                        enchantment: enchantment.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&enchantment.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "another <quantifier active> <specified enchantment>" is the "other" half of "another"
         * in front of a quantifier the text spells out: "destroy another target enchantment."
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
                ParserNode::SpecifiedEnchantment { enchantment },
            ] => ParserNode::EnchantmentActive { enchantment } => {
                Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
                        quantifier: count.clone(),
                        enchantment: enchantment.add_factor_specifier(
                            object::specified_object::EnchantmentSpecifier::Another(
                                object::specified_object::AnotherObjectSpecifier {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *another_span,
                                },
                            ),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified enchantment>" is a + other enchantment */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedEnchantment {
                    enchantment: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedEnchantment { enchantment },
                ] => Ok(ParserNode::EnchantmentPassive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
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
                        enchantment: enchantment.add_factor_specifier(object::specified_object::EnchantmentSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified enchantment>" is a enchantment with an implicit "all" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedEnchantment {
                enchantment: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentActive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedEnchantment { enchantment }] => Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
                        quantifier: quantifier::ActiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: enchantment.span().empty_at_start(),
                        }),
                        enchantment: enchantment.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified enchantment>" is a described enchantment with an implicit "all", the
         * passive twin of the rule above: an article-less plural reads the same way whether
         * the text acts on the set or only describes it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedEnchantment {
                enchantment: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedEnchantment { enchantment }] => Ok(ParserNode::EnchantmentPassive {
                    enchantment: object::Enchantment::Reference(object::reference::EnchantmentReference {
                        quantifier: quantifier::PassiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: enchantment.span().empty_at_start(),
                        }),
                        enchantment: enchantment.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified enchantment>" can be used as a enchantment reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedEnchantment {
                    enchantment: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedEnchantment {
                        #[cfg(feature = "spanned_tree")]
                        enchantment,
                        ..
                    },
                ] => Ok(ParserNode::EnchantmentPassive {
                    enchantment: object::Enchantment::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified enchantment>" is the active twin of the rule above, and the route by
         * which an enchantment subtype names itself: "this saga deals 4 damage to any target".
         *
         * The bare "this enchantment" has had both voices since it is keyed on the card type
         * token two rules up; a Saga, an Aura or a Case only reaches an enchantment through
         * `SpecifiedEnchantment`, which had the passive voice alone. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::SpecifiedEnchantment { enchantment },
            ] => ParserNode::EnchantmentActive { enchantment } => {
                #[cfg(not(feature = "spanned_tree"))]
                let _ = enchantment;
                Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: enchantment.span().merge(start_span),
                    }),
                })
            }
        },
        /* "it" makes a previously mentionned enchantment */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::EnchantmentActive {
                enchantment: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned enchantment */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::EnchantmentActive { enchantment } => {
                Ok(ParserNode::EnchantmentActive {
                    enchantment: object::Enchantment::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
    ]
    .into_iter()
}
