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

/// The demonstrative "that", which introduces an anaphoric reference.
fn that_token_id() -> usize {
    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

/// "those lands" is the same anaphor "that land" is, read both ways the "that" rules below
/// are read. A demonstrative names no count, so the plural says no more about how many than
/// the singular does: the count belongs to the antecedent.
fn those_anaphor_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Land,
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::LandActive { land } => {
                Ok(ParserNode::LandActive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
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
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Land,
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::LandPassive { land } => {
                Ok(ParserNode::LandPassive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// The bare noun "land".
fn land_token_id() -> usize {
    ParserNode::LexerToken(Token::CardType(terminal::CardType {
        card_type: mtg_data::CardType::Land,
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<quantifier active> <specified land>" is an active land */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedLand {
                    land: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::LandActive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierActive { count }, ParserNode::SpecifiedLand { land }] => Ok(ParserNode::LandActive {
                    land: object::Land::Reference(object::reference::LandReference {
                        quantifier: count.clone(),
                        land: land.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&land.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified land>" is a passive land */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedLand {
                    land: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierPassive { count }, ParserNode::SpecifiedLand { land }] => Ok(ParserNode::LandPassive {
                    land: object::Land::Reference(object::reference::LandReference {
                        quantifier: count.clone(),
                        land: land.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&land.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified land>" is a land with an implicit "all" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedLand {
                land: Default::default(),
            }
            .id()]),
            merged: ParserNode::LandActive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedLand { land }] => Ok(ParserNode::LandActive {
                    land: object::Land::Reference(object::reference::LandReference {
                        quantifier: quantifier::ActiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: land.span().empty_at_start(),
                        }),
                        land: land.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: land.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified land>" is a described land with an implicit "all", the passive twin of
         * the rule above: an article-less plural reads the same way whether the text acts on
         * the set or only describes it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedLand {
                land: Default::default(),
            }
            .id()]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedLand { land }] => Ok(ParserNode::LandPassive {
                    land: object::Land::Reference(object::reference::LandReference {
                        quantifier: quantifier::PassiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: land.span().empty_at_start(),
                        }),
                        land: land.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: land.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "another <quantifier active> <specified land>" is the "other" half of "another" in front
         * of a quantifier the text spells out: "destroy another target land."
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
                ParserNode::SpecifiedLand { land },
            ] => ParserNode::LandActive { land } => {
                Ok(ParserNode::LandActive {
                    land: object::Land::Reference(object::reference::LandReference {
                        quantifier: count.clone(),
                        land: land.add_factor_specifier(object::specified_object::LandSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: land.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified land>" is a + other land */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedLand {
                    land: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedLand { land },
                ] => Ok(ParserNode::LandPassive {
                    land: object::Land::Reference(object::reference::LandReference {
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
                        land: land.add_factor_specifier(object::specified_object::LandSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: land.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified land>" is a self referencing land */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedLand {
                    land: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedLand {
                        #[cfg(feature = "spanned_tree")]
                        land,
                        ..
                    },
                ] => Ok(ParserNode::LandPassive {
                    land: object::Land::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: land.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified land>" is the active twin of the rule above: a land that names itself
         * as the subject of a clause, as in "{t}: this land deals 1 damage to you".
         *
         * Every permanent kind needs both voices of its self reference -- the creature and the
         * enchantment have had both all along -- because the active form is what lifts to an
         * active permanent and from there to an active card, which is the subject the deed rules
         * are written against. Without it "this land" could only ever be described, never act. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::SpecifiedLand { land },
            ] => ParserNode::LandActive { land } => {
                #[cfg(not(feature = "spanned_tree"))]
                let _ = land;
                Ok(ParserNode::LandActive {
                    land: object::Land::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: land.span().merge(start_span),
                    }),
                })
            }
        },
        /* "fortified land" is an attached object land reference */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::AttachedObject(
                intermediate::AttachedObject::FortifiedLand {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::LandActive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::FortifiedLand {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::LandActive {
                    land: object::Land::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "fortified land" is an attached object land reference */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::AttachedObject(
                intermediate::AttachedObject::FortifiedLand {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::FortifiedLand {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::LandPassive {
                    land: object::Land::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" makes a previously mentionned land */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::LandActive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::LandActive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned land */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::LandActive { land } => {
                Ok(ParserNode::LandActive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "that land" is a previously mentionned land, as in "destroy that land".
         * Written against the raw noun rather than against a whole specified land,
         * the way the other anaphors are: the counted wordings ("target land") go
         * through the quantifier rules above, and an anaphor names no count. */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), land_token_id()]),
            merged: ParserNode::LandActive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Land,
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::LandActive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that land" also makes a previously mentionned land that is only described,
         * as in "if that land is a Forest" */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), land_token_id()]),
            merged: ParserNode::LandPassive {
                land: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Land,
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::LandPassive {
                    land: object::Land::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(those_anaphor_rules())
}
