use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::intermediate::NumberOperation;
use boseiju_tree::ability_tree::number;
use boseiju_tree::ability_tree::power_toughness;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Multiply one amount by a count read off the board.
fn multiplied(amount: &number::Number, per: &number::GameStateNumber) -> number::Number {
    number::Number::ForEach(number::ForEachNumber {
        amount: Box::new(amount.clone()),
        per: Box::new(per.clone()),
        #[cfg(feature = "spanned_tree")]
        span: amount.span().merge(&per.span()),
    })
}

/// Multiply both halves of a power / toughness modifier by a count read off the board.
///
/// The count is duplicated into each half rather than applied once to the pair, because
/// "+2/+2 for each Aura" means +2 power per Aura *and* +2 toughness per Aura.
///
/// A modifier that *sets* power and toughness names a final value rather than an amount to
/// multiply, so there is nothing to multiply and the rule does not match. A reduction error
/// fails the whole card rather than merely dropping the derivation, so the three setting
/// variants have to stay out of this slot: the characteristic defining rules in
/// [`crate::ability_tree::rules::object_mods`] build them straight into an object modification
/// and never reduce to a bare `PowerToughnessModifiers`, which is what keeps these arms
/// unreachable. Whoever adds a "becomes X/Y" rule that *does* reduce to one pays for it here.
fn multiplied_modifiers(
    modifiers: &power_toughness::PowerToughnessModifiers,
    per: &number::GameStateNumber,
) -> Result<power_toughness::PowerToughnessModifiers, &'static str> {
    #[cfg(feature = "spanned_tree")]
    let span = modifiers.span().merge(&per.span());
    Ok(match modifiers {
        power_toughness::PowerToughnessModifiers::PlusPlus(mods) => {
            power_toughness::PowerToughnessModifiers::PlusPlus(power_toughness::PowerToughnessModifiersPlusPlus {
                power_mod: multiplied(&mods.power_mod, per),
                toughness_mod: multiplied(&mods.toughness_mod, per),
                #[cfg(feature = "spanned_tree")]
                span,
            })
        }
        power_toughness::PowerToughnessModifiers::PlusMinus(mods) => {
            power_toughness::PowerToughnessModifiers::PlusMinus(power_toughness::PowerToughnessModifiersPlusMinus {
                power_mod: multiplied(&mods.power_mod, per),
                toughness_mod: multiplied(&mods.toughness_mod, per),
                #[cfg(feature = "spanned_tree")]
                span,
            })
        }
        power_toughness::PowerToughnessModifiers::MinusPlus(mods) => {
            power_toughness::PowerToughnessModifiers::MinusPlus(power_toughness::PowerToughnessModifiersMinusPlus {
                power_mod: multiplied(&mods.power_mod, per),
                toughness_mod: multiplied(&mods.toughness_mod, per),
                #[cfg(feature = "spanned_tree")]
                span,
            })
        }
        power_toughness::PowerToughnessModifiers::MinusMinus(mods) => {
            power_toughness::PowerToughnessModifiers::MinusMinus(power_toughness::PowerToughnessModifiersMinusMinus {
                power_mod: multiplied(&mods.power_mod, per),
                toughness_mod: multiplied(&mods.toughness_mod, per),
                #[cfg(feature = "spanned_tree")]
                span,
            })
        }
        power_toughness::PowerToughnessModifiers::Set(_)
        | power_toughness::PowerToughnessModifiers::SetPower(_)
        | power_toughness::PowerToughnessModifiers::SetToughness(_) => {
            return Err("Provided tokens do not match rule definition");
        }
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "+<number>/+<nmber>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Number { number: power },
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol { .. })),
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol { .. })),
                    ParserNode::Number { number: toughness },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: power_toughness::PowerToughnessModifiers::PlusPlus(
                        power_toughness::PowerToughnessModifiersPlusPlus {
                            power_mod: power.clone(),
                            toughness_mod: toughness.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: toughness.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "+<number>/-<nmber>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Number { number: power },
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol { .. })),
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol { .. })),
                    ParserNode::Number { number: toughness },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: power_toughness::PowerToughnessModifiers::PlusMinus(
                        power_toughness::PowerToughnessModifiersPlusMinus {
                            power_mod: power.clone(),
                            toughness_mod: toughness.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: toughness.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "-<number>/+<nmber>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Number { number: power },
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol { .. })),
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol { .. })),
                    ParserNode::Number { number: toughness },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: power_toughness::PowerToughnessModifiers::MinusPlus(
                        power_toughness::PowerToughnessModifiersMinusPlus {
                            power_mod: power.clone(),
                            toughness_mod: toughness.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: toughness.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "-<number>/-<nmber>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Number { number: power },
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::BarSymbol { .. })),
                    ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol { .. })),
                    ParserNode::Number { number: toughness },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: power_toughness::PowerToughnessModifiers::MinusMinus(
                        power_toughness::PowerToughnessModifiersMinusMinus {
                            power_mod: power.clone(),
                            toughness_mod: toughness.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: toughness.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<modifiers> for each <permanent>" multiplies the modifiers by the counted permanents.
         *
         * The adjunct is read here rather than at the `Number` level because the number right
         * before "for" is the *toughness* half: a "<number> for each <permanent>" rule would
         * multiply the toughness alone and silently read a different card.
         *
         * The "each" of "for each" is the active count specifier, so the permanent reference
         * carries it and "each <permanent>" is already complete by the time "for" is read. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PowerToughnessModifiers {
                    modifiers: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PowerToughnessModifiers { modifiers },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For { .. })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: multiplied_modifiers(
                        modifiers,
                        &number::GameStateNumber::NumberOfActivePermanents(
                            number::game_state_number::NumberOfActivePermanents {
                                permanent: permanent.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span(),
                            },
                        ),
                    )?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<modifiers> for <game state number>" multiplies the modifiers by a count that reduces
         * on its own, as "+1/+1 for each oil counter on it" does: there the "each" quantifies the
         * counters rather than the object, so the count is already complete when "for" is read. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PowerToughnessModifiers {
                    modifiers: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::GameStateNumber {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PowerToughnessModifiers { modifiers },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For { .. })),
                    ParserNode::GameStateNumber { number },
                ] => Ok(ParserNode::PowerToughnessModifiers {
                    modifiers: multiplied_modifiers(modifiers, number)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
