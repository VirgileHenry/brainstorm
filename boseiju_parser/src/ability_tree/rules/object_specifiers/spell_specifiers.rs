use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "<player> cast" / "<player> casts" is a caster specifier, in both tenses the corpus uses:
     * "spells you cast", "spells a player casts". The caster is a *passive* player: nothing
     * instructs them to cast, the spell is only described by who casts it. */
    let caster_specifier = [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .map(|tense| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Cast,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                tense,
            }))
            .id(),
        ]),
        merged: ParserNode::SpellSpecifier {
            specifier: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token:
                        intermediate::KeywordAction {
                            keyword_action: mtg_data::KeywordAction::Cast,
                            #[cfg(feature = "spanned_tree")]
                                span: end_span,
                        },
                    ..
                })),
            ] => Ok(ParserNode::SpellSpecifier {
                specifier: object::specified_object::SpellSpecifier::Caster(object::specified_object::CasterSpecifier {
                    caster: player.clone(),
                    timeframe: None,
                    #[cfg(feature = "spanned_tree")]
                    span: player.span().merge(end_span),
                }),
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
    .collect::<Vec<_>>();

    /* "<player> cast <backward duration>" is the same caster specifier with a timeframe on it:
     * "spells you cast this turn", "the next spell you cast this turn", "the first spell you
     * cast this game".
     *
     * The clause says when as well as who, and the when is the same backward duration a
     * condition reads in "if you cast a spell this turn". Written as its own rule rather than
     * folded into a specifier list, because a duration is not a property of the spell -- it
     * belongs to the casting the clause describes, which is what `CasterSpecifier` is. */
    let timed_caster_specifier = [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .flat_map(|tense| {
        [
            boseiju_lexer::terminal::BackwardDuration::ThisGame {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::terminal::BackwardDuration::ThisTurn {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ]
        .into_iter()
        .map(move |duration| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense,
                }))
                .id(),
                ParserNode::LexerToken(Token::BackwardDuration(duration)).id(),
            ]),
            merged: ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                ..
                            },
                        ..
                    })),
                    ParserNode::LexerToken(Token::BackwardDuration(duration)),
                ] => Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Caster(object::specified_object::CasterSpecifier {
                        caster: player.clone(),
                        timeframe: Some(*duration),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&duration.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
    })
    .collect::<Vec<_>>();

    let characteristic_specifiers = vec![/* "with mana value <number>" makes a mana value specifier */ rule! {
        [
            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                #[cfg(feature = "spanned_tree")]
                span: start_span,
            })),
            ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::ManaValue {
                #[cfg(feature = "spanned_tree")]
                span: _mana_value_span,
            })),
            ParserNode::Number { number },
        ] => ParserNode::SpellSpecifier { specifier } => {
            Ok(ParserNode::SpellSpecifier {
                specifier: object::specified_object::SpellSpecifier::ManaValue(
                    object::specified_object::CardManaValueSpecifier {
                        mana_value: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(start_span),
                    },
                ),
            })
        }
    }];

    let common_specifiers = vec![
        /* "<control specifier>" is a spell specifier, as in "spells you control".
         *
         * A spell on the stack has a controller as well as a caster [CR 608.1], and the two are
         * different specifiers: a spell cast from an opponent's library is controlled by whoever
         * cast it, not by its owner. `SpellSpecifier::Control` had no rule building it, so
         * "spells you cast" reduced to a spell and "spells you control" did not. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Control(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<color specifier>" is a spell specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<zone specifier>" is a spell specifier: "creature spells from the top of your
         * library", "instant and sorcery spells from the top of your graveyard".
         *
         * The zone is where the card sits before the casting the clause permits, which is what
         * picks out the spells it is talking about -- the same reading the card, creature,
         * land, artifact, enchantment and permanent families already give "from <zone>". It is
         * a specifier on the spell rather than a child of the cast deed because "you may cast
         * <spell>" is read whole by
         * `continuous_effect_kind/modify_rules_effects/deed_may_happen.rs` (D-117): there is no
         * cast deed between "may" and the tail for a deed-level child to attach to. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ZoneSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ZoneSpecifier { specifier }] => Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Zone(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell specifier>" on its own can make a spell specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpellSpecifier { specifier }] => Ok(ParserNode::SpellSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    let merging_specifiers = vec![
        /* "<spell specifier>" on its own can make a spell specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpellSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpellSpecifier { specifier }] => Ok(ParserNode::SpellSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell specifiers> <spell specifier>" -> and list, one factor longer (D-243) */
        rule! {
            [
                ParserNode::SpellSpecifiers { specifiers },
                ParserNode::SpellSpecifier { specifier },
            ] => ParserNode::SpellSpecifiers { specifiers } => {
                Ok(ParserNode::SpellSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<spell specifier>, <spell specifier>" is the same and list written with the comma
         * oracle text sometimes puts between two factors of one noun phrase, as in "a
         * noncreature, nonland spell". */
        rule! {
            [
                ParserNode::SpellSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::SpellSpecifier { specifier: s2 },
            ] => ParserNode::SpellSpecifiers { specifiers } => {
                Ok(ParserNode::SpellSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<spell specifier> or <spell specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::SpellSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpellSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::SpellSpecifier { specifier: s2 },
                ] => Ok(ParserNode::SpellSpecifiers {
                    specifiers: object::specified_object::Specifiers::Or(object::specified_object::SpecifierOrList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell specifier> and/or <spell specifier>" is the same or list: at the specifier
         * level "and/or" says what "or" says, because a specifier narrows one object rather than
         * picking between objects. See the same rule in `creature_specifiers` for why, and D-147
         * for the kind level above it. */
        rule! {
            [
                ParserNode::SpellSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::SpellSpecifier { specifier: s2 },
            ] => ParserNode::SpellSpecifiers { specifiers } => {
                Ok(ParserNode::SpellSpecifiers {
                    specifiers: object::specified_object::Specifiers::Or(object::specified_object::SpecifierOrList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
    ];

    /* "that's <specifiers>" is the same specifiers written as a contracted relative clause,
     * behind the noun instead of in front of it. See `super::relative_clause`. */
    let relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs(
                opener,
                ParserNode::SpellSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::SpellSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::SpellSpecifiers { specifiers }) => Ok(ParserNode::SpellSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "that targets <object>" describes a spell by what it is aimed at: "counter target spell
     * that targets a creature", "spells that target this creature cost {2} less to cast".
     *
     * The lexer gives "target" and "targets" as one token with no tense, so the singular
     * relative clause ("a spell that targets ...") and the plural one ("spells that target ...")
     * are token for token the same and both of these rules read both.
     *
     * The object the clause names is only mentioned, never targeted by the ability that reads
     * the clause, so it is a passive reference on either alternative. */
    let target_specifiers = vec![
        /* "that targets <passive permanent>". `PermanentPassive` already subsumes the creature
         * and artifact families, so this one rule reads "this creature", "a creature",
         * "a creature you control" and "a permanent you control" alike. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: _targets_span,
                })),
                ParserNode::PermanentPassive { permanent },
            ] => ParserNode::SpellSpecifier { specifier } => {
                Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Target(
                        object::specified_object::SpellTargetSpecifier::Permanent(permanent.clone()),
                    ),
                })
            }
        },
        /* "that targets <passive player>", as in "counter target spell that targets a player"
         * and "counter target spell that targets you". */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: _targets_span,
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::SpellSpecifier { specifier } => {
                Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Target(
                        object::specified_object::SpellTargetSpecifier::Player(player.clone()),
                    ),
                })
            }
        },
    ];

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun: "spells you cast this turn that are black and/or red cost {x}
     * less to cast." (Jet Medallion's cousins). See
     * `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::SpellSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::SpellSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::SpellSpecifiers { specifiers: leading }),
                    Some(ParserNode::SpellSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::SpellSpecifiers {
                    specifiers: leading.merge_specifiers(trailing.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        caster_specifier,
        timed_caster_specifier,
        characteristic_specifiers,
        common_specifiers,
        merging_specifiers,
        relative_clause_specifiers,
        trailing_relative_clause_specifiers,
        target_specifiers,
    ]
    .into_iter()
    .flatten()
}
