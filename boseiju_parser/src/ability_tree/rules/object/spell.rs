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

/// "<spell> from among <cards>" names a spell picked out of a pile of cards another clause
/// introduced: "exile the top four cards of your library. until end of turn, you may cast
/// **noncreature spells from among those cards** without paying their mana costs." (Narset
/// Enlightened Master), "you may cast **an instant or sorcery spell from among them** without
/// paying its mana cost." (Mindclaw Shaman, Etali Primal Storm, Apex of Power, Bequeathal), "you
/// may cast **spells from among cards exiled with ~**." (Rona Disciple of Gix, Shell of the Last
/// Kappa, Hedonist's Trove, Party Thrasher).
///
/// The sibling of [`super::card::rules`]'s own "from among" rules and the same phrase, with one
/// difference that is the whole reason this is written separately: the two halves belong to
/// different families. What is picked is a *spell* -- the clause around it casts it -- while the
/// set it comes out of is a pile of *cards*, which is what the text says and what the game rules
/// mean. [`object::FromAmong`] takes the two as separate parameters so that neither half has to be
/// forced into the other's family.
///
/// Both halves are whole references, which is what makes two rules enough: the quantifier on the
/// selection ("a spell", "an instant or sorcery spell", "noncreature spells", "a spell with mana
/// value x") rides along inside the spell reference, and the set is an anaphor in most cards
/// ("them", "those cards") but written out in several ("cards exiled with ~", "cards you own
/// exiled with this creature"), so nothing here assumes which.
fn from_among_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::SpellActive { spell: selected },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Among {
                    #[cfg(feature = "spanned_tree")]
                    span: _among_span,
                })),
                ParserNode::CardActive { card: among },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive {
                    spell: object::Spell::FromAmong(object::FromAmong {
                        selected: Box::new(selected.clone()),
                        among: Box::new(among.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: selected.span().merge(&among.span()),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::SpellPassive { spell: selected },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Among {
                    #[cfg(feature = "spanned_tree")]
                    span: _among_span,
                })),
                ParserNode::CardPassive { card: among },
            ] => ParserNode::SpellPassive { spell } => {
                Ok(ParserNode::SpellPassive {
                    spell: object::Spell::FromAmong(object::FromAmong {
                        selected: Box::new(selected.clone()),
                        among: Box::new(among.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: selected.span().merge(&among.span()),
                    }),
                })
            }
        },
    ]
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
        /* "<quantifier active with an other> <specified spell>" is the counted "other" reading:
         * "counter another target spell."
         *
         * The quantifier rules read the count and the `Another` specifier off whichever of the
         * two wordings the text used and hand both over together; all that is left here is to
         * put each where it goes -- the count on the reference, the specifier on the noun. The
         * sibling rule underneath is the uncounted reading, where "another" is the whole
         * quantifier. */
        rule! {
            [
                ParserNode::QuantifierActiveOther { count },
                ParserNode::SpecifiedSpell { spell },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive {
                    spell: object::Spell::Reference(object::reference::SpellReference {
                        quantifier: count.count.clone(),
                        spell: spell.add_factor_specifier(object::specified_object::SpellSpecifier::Another(
                            count.another.clone(),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span.merge(&spell.span()),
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
    .chain(from_among_rules())
}
