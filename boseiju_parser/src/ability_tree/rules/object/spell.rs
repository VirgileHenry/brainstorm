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

/// The demonstrative "that", which introduces an anaphoric reference.
fn that_token_id() -> usize {
    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

/// "those spells" is the same anaphor "that spell" is, read both ways the "that" rules below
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
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive {
                    spell: object::Spell::PreviouslyMentionned(object::PreviouslyMentionned {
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
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::SpellPassive { spell } => {
                Ok(ParserNode::SpellPassive {
                    spell: object::Spell::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// The bare noun "spell", which the lexer gives as a game term rather than a card type.
fn spell_token_id() -> usize {
    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<quantifier active> <specified spell>" is an active spell */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellActive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierActive { count }, ParserNode::SpecifiedSpell { spell }] => Ok(ParserNode::SpellActive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: count.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&spell.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified spell>" is an passive spell */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierPassive { count }, ParserNode::SpecifiedSpell { spell }] => {
                    Ok(ParserNode::SpellPassive {
                        spell: object::Spell::Reference(object::reference::SpellReference {
                            quantifier: count.clone(),
                            spell: spell.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: count.span().merge(&spell.span()),
                        }),
                    })
                }
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "another <quantifier active> <specified spell>" is the "other" half of "another" in
         * front of a quantifier the text spells out: "counter another target spell."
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
                ParserNode::SpecifiedSpell { spell },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: count.clone(),
                        spell: spell.add_factor_specifier(object::specified_object::SpellSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified spell>" is a + other spell */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedSpell { spell },
                ] => Ok(ParserNode::SpellPassive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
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
                        spell: spell.add_factor_specifier(object::specified_object::SpellSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified spell>" is a passive spell with an implicit "any": a bare plural noun
         * describes every spell that matches, as in "spells you cast cost {1} less to cast". */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedSpell { spell }] => Ok(ParserNode::SpellPassive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: quantifier::PassiveQuantifier::Any(quantifier::Any {
                            #[cfg(feature = "spanned_tree")]
                            span: spell.span().empty_at_start(),
                        }),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified spell>" is a spell with an implicit "all" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellActive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedSpell { spell }] => Ok(ParserNode::SpellActive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: quantifier::ActiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: spell.span().empty_at_start(),
                        }),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified spell>" is a described spell with an implicit "all", the passive twin of
         * the rule above: an article-less plural reads the same way whether the text acts on
         * the set or only describes it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedSpell { spell }] => Ok(ParserNode::SpellPassive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: quantifier::PassiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: spell.span().empty_at_start(),
                        }),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified spell>" can be used as a spell reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedSpell {
                        #[cfg(feature = "spanned_tree")]
                        spell,
                        ..
                    },
                ] => Ok(ParserNode::SpellPassive {
                    spell: object::Spell::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that spell" is a previously mentionned spell, as in "counter that spell".
         * Written against the raw noun rather than against a whole specified spell,
         * the way the other anaphors are: the counted wordings ("target spell") go
         * through the quantifier rules above, and an anaphor names no count. */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), spell_token_id()]),
            merged: ParserNode::SpellActive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::SpellActive {
                    spell: object::Spell::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that spell" also makes a previously mentionned spell that is only
         * described, as in "if that spell's mana value was 2 or less" */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), spell_token_id()]),
            merged: ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::SpellPassive {
                    spell: object::Spell::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" is a previously mentionned spell that is only described, as in
         * "counter target spell if it was kicked" and "when this creature enters, if it
         * was kicked, draw a card": the pronoun stands for the spell the ability talks
         * about without acting on it. Only the described reading is given, because a
         * spell the text acts upon is always named by a noun ("counter that spell"). */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::SpellPassive { spell } => {
                Ok(ParserNode::SpellPassive {
                    spell: object::Spell::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
    ]
    .into_iter()
    .chain(those_anaphor_rules())
}
