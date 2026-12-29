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

/// "those permanents" is the same anaphor "that permanent" is, read both ways the "that"
/// rules below are read. A demonstrative names no count, so the plural says no more about how
/// many than the singular does: the count belongs to the antecedent, which the sentence that
/// introduced it already carries.
fn those_anaphor_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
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
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::PermanentPassive { permanent } => {
                Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// The noun "token", which the lexer gives as the supertype of the same name.
///
/// [`boseiju_lexer::terminal::Supertype`] folds the plural into the singular, so this one token
/// is both "token" and "tokens".
fn token_noun() -> Token {
    Token::Supertype(boseiju_lexer::terminal::Supertype {
        supertype: mtg_data::Supertype::Token,
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    })
}

/// "that token", "those tokens" and "the token" are the anaphor naming the token the sentence
/// just created.
///
/// "create a 1/1 red Goblin creature token. **that token** attacks this combat if able."
/// (Howlsquad Heavy), "create a token that's a copy of that creature. **that token** gains haste."
/// (Flameshadow Conjuring, Molten Echoes, Chrome Dome, Kiki-Jiki), "**those tokens** gain haste."
/// (Kindred Charge), "put two +1/+1 counters on **that token**" (Outlaw Stitcher), "**the token**
/// enters with x +1/+1 counters on it" (Printlifter Ooze), "except **the token** isn't legendary."
/// (Helm of the Host, Miirym).
///
/// It is the same anaphor "that permanent" and "it" already build, written with the noun the
/// sentence before it used, and it is written against the raw noun for the same reason they are:
/// an anaphor names no count, and the counted wordings ("a token you control", "each other token
/// you control") belong to the quantifier rules, which read a token as a kind of permanent rather
/// than as the one the text just made.
///
/// The three determiners are one construction. A demonstrative says no more about how many than
/// the definite article does -- the count belongs to the antecedent -- so "those tokens" and "the
/// token" build what "that token" builds; and the plural noun is the same lexer token as the
/// singular, so the plural wordings need nothing but the determiner.
fn token_anaphor_rules() -> Vec<ParserRule> {
    let determiners = [
        Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishArticle(intermediate::EnglishArticle::The {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ];

    determiners
        .into_iter()
        .flat_map(|determiner| {
            let active = {
                let determiner = determiner.clone();
                rule! {
                    [
                        /* Both ids depend on the value in the token and the patterns only bind
                         * them, hence the explicit id expressions. */
                        ParserNode::LexerToken(_determiner) = ParserNode::LexerToken(determiner.clone()),
                        ParserNode::LexerToken(Token::Supertype(_token_noun)) = ParserNode::LexerToken(token_noun()),
                    ] => ParserNode::PermanentActive { permanent } => {
                        Ok(ParserNode::PermanentActive {
                            permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: _determiner.span().merge(&_token_noun.span()),
                            }),
                        })
                    }
                }
            };

            /* The same anaphor as a described object, as in "if the token isn't a creature"
             * (Ultron, Artificial Malevolence) and "as long as that token is tapped". */
            let passive = rule! {
                [
                    ParserNode::LexerToken(_determiner) = ParserNode::LexerToken(determiner.clone()),
                    ParserNode::LexerToken(Token::Supertype(_token_noun)) = ParserNode::LexerToken(token_noun()),
                ] => ParserNode::PermanentPassive { permanent } => {
                    Ok(ParserNode::PermanentPassive {
                        permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: _determiner.span().merge(&_token_noun.span()),
                        }),
                    })
                }
            };

            [active, passive]
        })
        .collect()
}

/// The bare noun "permanent", which the lexer gives as a game term rather than a card type.
fn permanent_token_id() -> usize {
    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

/// "enchanted land", "enchanted permanent", "enchanted artifact": the attached object named by
/// its type rather than by a token of its own.
///
/// The lexer carries "enchanted creature", "equipped creature", "enchanted artifacts" and
/// "fortified land" as whole `AttachedObject` tokens, and the rules above lift each of them to
/// an attached permanent. Every other type the word "enchanted" can qualify arrives as two
/// tokens -- the card state and the noun -- and had no rule, so "enchanted land is a swamp."
/// and "enchanted permanent has indestructible." died on the first word.
///
/// The type the sentence names is dropped, exactly as "fortified land" already drops "land":
/// `AttachedObject` says "the object this is attached to" and nothing more, and the aura's own
/// `enchant <type>` keyword ability is where the type is recorded.
fn attached_by_type_rules() -> Vec<ParserRule> {
    /* The permanent types, which are the types an aura can be attached to. "Kindred" is left
     * out: it never stands alone as a noun. */
    let permanent_types = [
        mtg_data::CardType::Artifact,
        mtg_data::CardType::Battle,
        mtg_data::CardType::Creature,
        mtg_data::CardType::Enchantment,
        mtg_data::CardType::Land,
        mtg_data::CardType::Planeswalker,
    ]
    .into_iter()
    .flat_map(|card_type| {
        let card_type = boseiju_lexer::terminal::CardType {
            card_type,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        };
        [
            rule! {
                [
                    ParserNode::LexerToken(Token::CardState(intermediate::CardState::Enchanted {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    /* The id depends on which type this rule was generated for, and the
                     * pattern below only binds it. */
                    ParserNode::LexerToken(Token::CardType(_card_type))
                        = ParserNode::LexerToken(Token::CardType(card_type)),
                ] => ParserNode::PermanentActive { permanent } => {
                    Ok(ParserNode::PermanentActive {
                        permanent: object::Permanent::Attached(object::AttachedObject {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&_card_type.span()),
                        }),
                    })
                }
            },
            rule! {
                [
                    ParserNode::LexerToken(Token::CardState(intermediate::CardState::Enchanted {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(_card_type))
                        = ParserNode::LexerToken(Token::CardType(card_type)),
                ] => ParserNode::PermanentPassive { permanent } => {
                    Ok(ParserNode::PermanentPassive {
                        permanent: object::Permanent::Attached(object::AttachedObject {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&_card_type.span()),
                        }),
                    })
                }
            },
        ]
    });

    /* "permanent" is a game term rather than a card type, so it takes its own pair. */
    let bare_permanent = [
        rule! {
            [
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Enchanted {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Enchanted {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::PermanentPassive { permanent } => {
                Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ];

    permanent_types.chain(bare_permanent).collect()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<quantifier active> <specified permanent>" is an active permanent */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedPermanent {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::SpecifiedPermanent { permanent },
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
                        quantifier: count.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&permanent.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified permanent>" is a passive permanent */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedPermanent {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierPassive { count },
                    ParserNode::SpecifiedPermanent { permanent },
                ] => Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
                        quantifier: count.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&permanent.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified permanent>" is a permanent with an implicit "all" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPermanent { permanent }] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
                        quantifier: quantifier::ActiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().empty_at_start(),
                        }),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified permanent>" is a described permanent with an implicit "all", the passive
         * twin of the rule above: an article-less plural reads the same way whether the text
         * acts on the set or only describes it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPermanent { permanent }] => Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
                        quantifier: quantifier::PassiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().empty_at_start(),
                        }),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier active with an other> <specified permanent>" is the counted "other"
         * reading: "{t}: untap another target permanent.", "{t}: untap another target snow
         * permanent.", "untap two other target permanents."
         *
         * The quantifier rules read the count and the `Another` specifier off whichever of the
         * two wordings the text used and hand both over together; all that is left here is to
         * put each where it goes -- the count on the reference, the specifier on the noun. The
         * sibling rule underneath is the uncounted reading, where "another" is the whole
         * quantifier. */
        rule! {
            [
                ParserNode::QuantifierActiveOther { count },
                ParserNode::SpecifiedPermanent { permanent },
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
                        quantifier: count.count.clone(),
                        permanent: permanent.add_factor_specifier(object::specified_object::PermanentSpecifier::Another(
                            count.another.clone(),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span.merge(&permanent.span()),
                    }),
                })
            }
        },
        /* "another <specified permanent>" is a + other permanent */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedPermanent {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedPermanent { permanent },
                ] => Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::Reference(object::reference::PermanentReference {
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
                        permanent: permanent.add_factor_specifier(object::specified_object::PermanentSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card own name>" is a self referencing permanent */
        /* Fixme: this rule shall only be used when parsing permanents, otherwise cards may think they are permanents */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: *start_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified permanent>" is a self referencing permanent, in both voices.
         *
         * The bare noun had neither: every other permanent kind can name itself with "this"
         * ("this creature", "this land", "this enchantment"), but "this permanent" -- what a card
         * whose type line has more than one permanent type calls itself -- had no rule at all, so
         * "sacrifice this permanent." and "{0}: this permanent becomes an enchantment." both died
         * on the noun. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::SpecifiedPermanent { permanent },
            ] => ParserNode::PermanentPassive { permanent } => {
                #[cfg(not(feature = "spanned_tree"))]
                let _ = permanent;
                Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(start_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::SpecifiedPermanent { permanent },
            ] => ParserNode::PermanentActive { permanent } => {
                #[cfg(not(feature = "spanned_tree"))]
                let _ = permanent;
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(start_span),
                    }),
                })
            }
        },
        /* "enchanted <specified permanent>" is an attached permanent creature reference */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::AttachedObject(
                intermediate::AttachedObject::AttachedPermanent {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::AttachedPermanent {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "enchanted creature" and "equipped creature" can be upscaled to enchanted permanents */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::AttachedObject(
                intermediate::AttachedObject::AttachedCreature {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::AttachedCreature {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "fortified land" can be upscaled to attached permanent */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::AttachedObject(
                intermediate::AttachedObject::FortifiedLand {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AttachedObject(intermediate::AttachedObject::FortifiedLand {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::Attached(object::AttachedObject {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" makes a previously mentionned permanent */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned permanent, as
         * in "create three 2/2 white knight creature tokens. exile them at the beginning of
         * the next cleanup step." */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "they" is the nominative of "them" and makes the same previously mentionned
         * permanent, as in "destroy all creatures. they can't be regenerated." and "exile
         * those cards. they lose all abilities."
         *
         * The lexer has no case distinction to make here -- `EnglishPronoun::They` and
         * `EnglishPronoun::Them` are two tokens because they are two words, not because they
         * refer to two things -- so the subject form needs the same rule the object form
         * already has. "they" also reads as a player ("whenever a player casts a spell, they
         * draw a card"), which makes the pronoun ambiguous rather than wrong: the two readings
         * are told apart by the verb that follows, and the grammar is ambiguous on purpose. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::They {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "that permanent" is a previously mentionned permanent, as in "destroy that
         * permanent". Written against the raw noun rather than against a whole
         * specified permanent, the way the other anaphors are: the counted wordings
         * ("target permanent") go through the quantifier rules above, and an anaphor
         * names no count. */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), permanent_token_id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::PermanentActive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that permanent" also makes a previously mentionned permanent that is only
         * described, as in "as long as that permanent is tapped" */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), permanent_token_id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::PermanentPassive {
                    permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<artifact active>" is permanent active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ArtifactActive {
                artifact: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ArtifactActive { artifact }] => Ok(ParserNode::PermanentActive {
                    permanent: artifact.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature active>" is permanent active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CreatureActive {
                creature: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CreatureActive { creature }] => Ok(ParserNode::PermanentActive {
                    permanent: creature.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<enchatment active>" is permanent active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::EnchantmentActive {
                enchantment: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::EnchantmentActive { enchantment }] => Ok(ParserNode::PermanentActive {
                    permanent: enchantment.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<land active>" is permanent active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LandActive {
                land: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LandActive { land }] => Ok(ParserNode::PermanentActive {
                    permanent: land.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<artifact passive>" is permanent passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ArtifactPassive { artifact }] => Ok(ParserNode::PermanentPassive {
                    permanent: artifact.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature passive>" is permanent passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CreaturePassive {
                creature: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CreaturePassive { creature }] => Ok(ParserNode::PermanentPassive {
                    permanent: creature.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<enchatment passive>" is permanent passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::EnchantmentPassive {
                enchantment: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::EnchantmentPassive { enchantment }] => Ok(ParserNode::PermanentPassive {
                    permanent: enchantment.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<land passive>" is permanent passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LandPassive {
                land: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LandPassive { land }] => Ok(ParserNode::PermanentPassive {
                    permanent: land.to_permanent(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active permanent> or <active permanent>" is one among those permanents */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentActive { permanent: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::PermanentActive { permanent: right },
                ] => Ok(ParserNode::PermanentActive {
                    permanent: one_among_permanents(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive permanent> or <passive permanent>" is one among those permanents */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentPassive { permanent: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::PermanentPassive { permanent: right },
                ] => Ok(ParserNode::PermanentPassive {
                    permanent: one_among_permanents(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(those_anaphor_rules())
    .chain(attached_by_type_rules())
    .chain(token_anaphor_rules())
}

/// Builds the "one among" reference of "<permanent> or <permanent>".
///
/// Every other object family upscales into a permanent, so this is the rule that
/// covers the mixed wordings ("~ or another enchantment you control", "another
/// Dwarf or Equipment you control"): both sides become permanents first.
///
/// The rule is binary, so "<a> or <b> or <c>" nests to the left: when the left
/// hand side already is a one among reference, its alternatives are spliced in
/// instead of nested, so that every alternative of a single enumeration ends up
/// as a sibling of the others.
fn one_among_permanents<Q>(
    left: &object::Permanent<Q>,
    right: &object::Permanent<Q>,
) -> Result<object::Permanent<Q>, &'static str>
where
    Q: quantifier::Quantifier,
{
    const TOO_MANY: &str = "Too many alternatives for a single one among reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        object::Permanent::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(object::Permanent::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}
