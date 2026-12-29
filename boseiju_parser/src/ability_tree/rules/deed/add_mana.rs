use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "add <mana to add>" is a add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana },
                ] => Ok(ParserNode::DeedAddManaActive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "add <mana to add> or <mana to add>" is a add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana: mana_1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::ManaToAdd { mana: mana_2 },
                ] => Ok(ParserNode::DeedAddManaActive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana_1.clone(), mana_2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana_2.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "add <mana to add>, <mana to add> or <mana to add>" is a add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana: mana_1 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::ManaToAdd { mana: mana_2 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::ManaToAdd { mana: mana_3 },
                ] => Ok(ParserNode::DeedAddManaActive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana_1.clone(), mana_2.clone(), mana_3.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana_2.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "add <mana to add>" is a add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana },
                ] => Ok(ParserNode::DeedAddManaActive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "add <mana to add> or <mana to add>" is a add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana: mana_1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::ManaToAdd { mana: mana_2 },
                ] => Ok(ParserNode::DeedAddManaPassive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana_1.clone(), mana_2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana_2.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "add <mana to add>, <mana to add> or <mana to add>" is a Passive add mana deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Add {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ManaToAdd {
                    mana: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedAddManaPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Add {
                                #[cfg(feature = "spanned_tree")]
                                    span: add_span,
                            },
                    })),
                    ParserNode::ManaToAdd { mana: mana_1 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::ManaToAdd { mana: mana_2 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::ManaToAdd { mana: mana_3 },
                ] => Ok(ParserNode::DeedAddManaPassive {
                    deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: add_span.empty_at_start(),
                            },
                        ),
                        possibilities: [mana_1.clone(), mana_2.clone(), mana_3.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: mana_2.span().merge(add_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> mana of any color" is a mana to add, one free choice of color per mana */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ManaToAdd {
                mana: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any { .. })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                        #[cfg(feature = "spanned_tree")]
                            span: color_span,
                    })),
                ] => Ok(ParserNode::ManaToAdd {
                    mana: boseiju_tree::ability_tree::deed::add_mana::ManaToAdd::AnyColor(
                        boseiju_tree::ability_tree::deed::add_mana::ManaToAddOfAnyColor {
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(color_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> mana of any <number> color" is a mana to add, all of a single color.
         * The inner number is always "one", which lexes as the same number literal
         * terminal as the amount, so this rule is the previous one with one more
         * `Number` between "any" and "color" and can never match the same input. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ManaToAdd {
                mana: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any { .. })),
                    ParserNode::Number { .. },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                        #[cfg(feature = "spanned_tree")]
                            span: color_span,
                    })),
                ] => Ok(ParserNode::ManaToAdd {
                    mana: boseiju_tree::ability_tree::deed::add_mana::ManaToAdd::AnyOneColor(
                        boseiju_tree::ability_tree::deed::add_mana::ManaToAddOfAnyOneColor {
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(color_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> mana of the chosen <characteristic>" is a mana to add, all of the
         * characteristic a choose deed earlier on the card picked out: "add one mana of the
         * chosen color." (Temple of the Dragon Queen). The three words that name the choice
         * are the ones `object_specifiers/chosen_characteristic_specifiers.rs` reads on every
         * other half of the wording, down to the past participle of "choose". */
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: _mana_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::PastParticiple,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _chosen_span,
                    },
                })),
                ParserNode::Characteristic { characteristic },
            ] => ParserNode::ManaToAdd { mana } => {
                Ok(ParserNode::ManaToAdd {
                    mana: boseiju_tree::ability_tree::deed::add_mana::ManaToAdd::ChosenCharacteristic(
                        boseiju_tree::ability_tree::deed::add_mana::ManaToAddOfChosenCharacteristic {
                            amount: number.clone(),
                            characteristic: characteristic.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(&characteristic.span()),
                        },
                    ),
                })
            }
        },
        /* "<number> mana in any combination of colors" is a mana to add whose color is chosen
         * once per mana out of the five: "add two mana in any combination of colors."
         * (Manamorphose), "{4}, {t}: add four mana in any combination of colors." (Baxter
         * Building).
         *
         * "combination of" is one token, and the bare plural "colors" lexes as the same
         * `AmbiguousToken::Color` that "all colors" and "one mana of any color" are written
         * with, so the five colors are named by the words rather than assumed: this wording
         * draws from every color there is, and `custom_tokens.rs` spells "all colors" the same
         * way. The restricted spelling, "in any combination of {R} and/or {G}", fills the same
         * `colors` set with the colors its mana symbols name. */
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: _mana_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::In {
                    #[cfg(feature = "spanned_tree")]
                    span: _in_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                    #[cfg(feature = "spanned_tree")]
                    span: any_span,
                })),
                ParserNode::LexerToken(Token::NumberOperation(intermediate::NumberOperation::CombinationOf {
                    #[cfg(feature = "spanned_tree")]
                    span: _combination_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                    #[cfg(feature = "spanned_tree")]
                    span: color_span,
                })),
            ] => ParserNode::ManaToAdd { mana } => {
                let colors = boseiju_tree::ability_tree::colors::Colors::from_iter([
                    mtg_data::Color::White,
                    mtg_data::Color::Blue,
                    mtg_data::Color::Black,
                    mtg_data::Color::Red,
                    mtg_data::Color::Green,
                ]);
                #[cfg(feature = "spanned_tree")]
                let colors = colors.with_span(any_span.merge(color_span));
                Ok(ParserNode::ManaToAdd {
                    mana: boseiju_tree::ability_tree::deed::add_mana::ManaToAdd::InAnyCombination(
                        boseiju_tree::ability_tree::deed::add_mana::ManaToAddInAnyCombination {
                            amount: number.clone(),
                            colors,
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(color_span),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
    .chain(symbol_run_rules())
    .chain(oxford_comma_or_list_rules())
}

/// Reads "add <mana to add>, <mana to add>, …, or <mana to add>" back into a
/// [`ParserNode::DeedAddManaActive`].
///
/// Like [`symbols_to_mana_to_add`] this reads one *family* of shapes rather
/// than one: the rules [`oxford_comma_or_list_rules`] generates differ only in
/// how many "<comma> <mana to add>" steps sit in the middle, so the punctuation
/// is checked by position and the possibilities are the `ManaToAdd` nodes in
/// order.
fn oxford_comma_or_list_to_deed(nodes: &[ParserNode]) -> Result<ParserNode, &'static str> {
    const MISMATCH: &str = "Provided tokens do not match rule definition";

    #[cfg(feature = "spanned_tree")]
    let add_span = match nodes.first() {
        Some(ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
            tense: boseiju_lexer::Tense::BaseForm,
            token: intermediate::PlayerAction::Add { span },
        }))) => *span,
        _ => return Err(MISMATCH),
    };
    #[cfg(not(feature = "spanned_tree"))]
    if !matches!(
        nodes.first(),
        Some(ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(
            intermediate::TensedPlayerAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::PlayerAction::Add { .. },
            }
        )))
    ) {
        return Err(MISMATCH);
    }

    let possibilities = nodes[1..]
        .iter()
        .filter_map(|node| match node {
            ParserNode::ManaToAdd { mana } => Some(Ok(mana.clone())),
            /* the separators carry nothing: the list is an "or" list whatever its length */
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. }))
            | ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })) => None,
            _ => Some(Err(MISMATCH)),
        })
        .collect::<Result<Vec<_>, _>>()?;

    let last = possibilities.last().ok_or(MISMATCH)?;
    #[cfg(feature = "spanned_tree")]
    let span = last.span().merge(&add_span);
    #[cfg(not(feature = "spanned_tree"))]
    let _ = last;

    Ok(ParserNode::DeedAddManaActive {
        deed: boseiju_tree::ability_tree::deed::add_mana::AddMana {
            player: boseiju_tree::ability_tree::player::PlayerReference::You(boseiju_tree::ability_tree::player::You {
                #[cfg(feature = "spanned_tree")]
                span: add_span.empty_at_start(),
            }),
            possibilities: possibilities.iter().cloned().collect(),
            #[cfg(feature = "spanned_tree")]
            span,
        },
    })
}

/// "add <mana to add>, <mana to add>, …, or <mana to add>" is an add mana deed.
///
/// Oracle text writes a choice of three or more manas with an Oxford comma —
/// "{T}: Add {R}, {G}, or {W}." is every tri-land and every obelisk — and the
/// rule above it only covers the comma-less "add A, B or C" and only at three.
/// The ceiling is whichever of two the text hits first: the capacity of
/// `AddMana::possibilities`, one less than a node's child count because the
/// player is the other child, or the number of elements a [`RuleLhs`] can hold,
/// which a list of n possibilities fills with 2n + 1. The second one binds, at
/// seven — two more than the five colours any printing lists.
fn oxford_comma_or_list_rules() -> impl Iterator<Item = ParserRule> {
    let add = ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
        tense: boseiju_lexer::Tense::BaseForm,
        token: intermediate::PlayerAction::Add {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    }))
    .id();
    let comma = ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id();
    let or = ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id();
    let mana = ParserNode::ManaToAdd {
        mana: Default::default(),
    }
    .id();

    let max_arity = ((RuleLhs::MAX_TOKENS - 1) / 2).min(boseiju_tree::MAX_CHILDREN_PER_NODE - 1);

    (3..=max_arity).map(move |arity| {
        let mut expanded = vec![add, mana];
        for _ in 0..arity - 1 {
            expanded.extend_from_slice(&[comma, mana]);
        }
        expanded.insert(expanded.len() - 1, or);

        ParserRule {
            expanded: RuleLhs::new(&expanded),
            merged: ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id(),
            reduction: oxford_comma_or_list_to_deed,
            creation_loc: ParserRuleDeclarationLocation::here(),
        }
    })
}

/// Reads "<mana symbol> …" back into a [`ParserNode::ManaToAdd`].
///
/// This is the one reduction in the file that does not mirror a single
/// `expanded` shape: every rule [`symbol_run_rules`] generates is a run of the
/// same terminal, so one function can read a run of any length back, and
/// spelling the arities out one by one would be twelve copies of this body —
/// which is how the file came to stop at two and leave "add {b}{b}{b}."
/// unparsable.
fn symbols_to_mana_to_add(nodes: &[ParserNode]) -> Result<ParserNode, &'static str> {
    let symbols = nodes
        .iter()
        .map(|node| match node {
            ParserNode::LexerToken(boseiju_lexer::Token::ManaSymbol(mana_symbol)) => Ok(*mana_symbol),
            _ => Err("Provided tokens do not match rule definition"),
        })
        .collect::<Result<Vec<_>, _>>()?;

    #[cfg(feature = "spanned_tree")]
    let span = {
        let first = symbols.first().ok_or("Provided tokens do not match rule definition")?;
        let last = symbols.last().ok_or("Provided tokens do not match rule definition")?;

        first.span().merge(&last.span())
    };

    Ok(ParserNode::ManaToAdd {
        mana: boseiju_tree::ability_tree::deed::add_mana::ManaToAdd::Symbols(
            boseiju_tree::ability_tree::deed::add_mana::ManaToAddSymbols {
                symbols: symbols.into_iter().collect(),
                #[cfg(feature = "spanned_tree")]
                span,
            },
        ),
    })
}

/// "<mana symbol> …" of every length a [`ManaToAddSymbols`] can hold is a mana
/// to add.
///
/// "add {b}{b}{b}.", "{t}: add {c}{c}{c}." and "add {w}{u}{b}{r}{g}." spell the
/// mana they make as a run of symbols the way a mana cost does, and the run is
/// as long as the mana is; `mana.rs` has carried the same ladder for
/// `ManaCost` all along. The ceiling is the capacity of the node's symbol list,
/// so a run that cannot be stored has no rule rather than a reduction that
/// would have to fail.
///
/// [`ManaToAddSymbols`]: boseiju_tree::ability_tree::deed::add_mana::ManaToAddSymbols
fn symbol_run_rules() -> impl Iterator<Item = ParserRule> {
    let mana_symbol = ParserNode::LexerToken(boseiju_lexer::Token::ManaSymbol(Default::default())).id();

    (1..=boseiju_tree::MAX_CHILDREN_PER_NODE).map(move |arity| ParserRule {
        expanded: RuleLhs::new(&vec![mana_symbol; arity]),
        merged: ParserNode::ManaToAdd {
            mana: Default::default(),
        }
        .id(),
        reduction: symbols_to_mana_to_add,
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
