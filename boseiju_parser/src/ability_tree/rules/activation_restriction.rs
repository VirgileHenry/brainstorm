use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::activated;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* The "Activate only ..." sentence an activated ability may carry after its effect
 * (CR 113.3b). Every rule here starts on the same two tokens -- the keyword action
 * "activate" and the restrictive adverb "only" -- and differs only in what the
 * restriction turns out to be. */
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "activate only as a sorcery" / "activate only as an instant": the two timings the
     * comprehensive rules give an activation (CR 602.5d). The article is part of the
     * rule because "a" and "an" are distinct tokens, so each timing comes with the one
     * English spells it with. */
    let timing_rules = [
        (
            mtg_data::CardType::Sorcery,
            intermediate::EnglishArticle::A {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ),
        (
            mtg_data::CardType::Instant,
            intermediate::EnglishArticle::An {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ),
    ]
    .into_iter()
    .map(|(card_type, article)| {
        let card_type = boseiju_lexer::terminal::CardType {
            card_type,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        };
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::As {
                    #[cfg(feature = "spanned_tree")]
                    span: _as_span,
                })),
                /* Both the article and the card type decide the id of the rule this
                 * closure generates, and the patterns only bind them. */
                ParserNode::LexerToken(Token::EnglishArticle(_article))
                    = ParserNode::LexerToken(Token::EnglishArticle(article)),
                ParserNode::LexerToken(Token::CardType(card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: activated::ActivationRestriction::Timing(
                        activated::ActivationTimingRestriction {
                            card_type: *card_type,
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&card_type.span()),
                        },
                    ),
                })
            }
        }
    });

    let default_rules = vec![
        /* "activate only once each turn" is a cap of one activation per turn
         * (CR 602.5e). The count is a number rather than a flag so that a wording
         * naming another cap has somewhere to go. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Once {
                    #[cfg(feature = "spanned_tree")]
                    span: once_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _each_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: activated::ActivationRestriction::Frequency(
                        activated::ActivationFrequencyRestriction {
                            count: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *once_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(turn_span),
                        },
                    ),
                })
            }
        },
        /* "activate only if <condition>" is the condition the ability already knows how
         * to build, read as the "if" clause of a conditional. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: _start_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: if_span,
                })),
                ParserNode::Condition { condition },
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: activated::ActivationRestriction::Conditional(conditional::Conditional::If(
                        conditional::ConditionalIf {
                            condition: condition.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: if_span.merge(&condition.span()),
                        },
                    )),
                })
            }
        },
        /* "activate only during your turn" is the same "it is your turn" condition the
         * trigger conditions build out of the same three words. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: _start_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: during_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _your_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: activated::ActivationRestriction::Conditional(conditional::Conditional::If(
                        conditional::ConditionalIf {
                            condition: conditional::Condition::ThisIsYourTurn(
                                conditional::ConditionThisIsYourTurn {
                                    #[cfg(feature = "spanned_tree")]
                                    span: during_span.merge(turn_span),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: during_span.merge(turn_span),
                        },
                    )),
                })
            }
        },
    ];

    default_rules.into_iter().chain(timing_rules)
}
