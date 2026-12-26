use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The instants a turn's steps and phases name.
///
/// Every rule here reads a [`ParserNode::StepOrPhase`] rather than a raw `Token::Step`, so each
/// reading is stated once over both token families instead of generated once per step: "at the
/// beginning of your upkeep" and "at the beginning of your first main phase" are the same
/// sentence with a different slice of the turn in it, and before the lift the second one had no
/// rule at all (D-119).
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "the beginning of your <step or phase>" is a owned instant */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *player_span,
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(&step_or_phase.span()),
                    },
                })
            }
        },
        /* "the beginning of each <step or phase>" is a owned instant for all players */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: any_player(
                            #[cfg(feature = "spanned_tree")]
                            *player_span,
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(&step_or_phase.span()),
                    },
                })
            }
        },
        /* "the beginning of <player>'s <step or phase>" is that step of the turns a named
         * player takes: "at the beginning of each player's upkeep, that player mills a card."
         *
         * The owner is written out in front of the step instead of being the "your" or the
         * "each" of the two rules above, so the player reference goes straight into the
         * instant's owner -- exactly as the "the <step> on <player>'s turn" rule below does
         * with the same possessive. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(&step_or_phase.span()),
                    },
                })
            }
        },
        /* "the beginning of your next <step or phase>" is an incoming instant for "you" player */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                    #[cfg(feature = "spanned_tree")]
                    span: _next_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::IncomingInstant { instant } => {
                Ok(ParserNode::IncomingInstant {
                    instant: boseiju_tree::ability_tree::time::IncomingInstant::NextStepOrPhase(
                        boseiju_tree::ability_tree::time::IncomingNextStepOrPhase {
                            step_or_phase: step_or_phase.clone(),
                            owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                                boseiju_tree::ability_tree::player::You {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *player_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&step_or_phase.span()),
                        },
                    ),
                })
            }
        },
        /* "the beginning of the <step or phase>" is a recurrent instant with no stated owner:
         * "at the beginning of the end step, sacrifice this creature."
         *
         * Whose step it is is left out because it does not matter -- the step comes round
         * once a turn whoever's turn it is -- so this is the same instant "the beginning of
         * each <step>" above builds, and it takes the same any-player owner. The owner span
         * is empty at the article, where the player would have been written. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: any_player(
                            #[cfg(feature = "spanned_tree")]
                            start_span.empty_at_start(),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(&step_or_phase.span()),
                    },
                })
            }
        },
        /* "the beginning of the next <step or phase>" is an incoming instant nobody owns:
         * "exile it at the beginning of the next end step."
         *
         * The sibling of the rule above, and it reads the article the same way: the next end
         * step is whichever comes first, whoever's turn it falls in, so the owner is the same
         * elided any-player (D-074). Unlike "the beginning of the <step>" this one happens
         * once rather than every turn, which is what makes it incoming rather than
         * recurrent. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                    #[cfg(feature = "spanned_tree")]
                    span: _beginning_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                    #[cfg(feature = "spanned_tree")]
                    span: _next_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::IncomingInstant { instant } => {
                Ok(ParserNode::IncomingInstant {
                    instant: boseiju_tree::ability_tree::time::IncomingInstant::NextStepOrPhase(
                        boseiju_tree::ability_tree::time::IncomingNextStepOrPhase {
                            step_or_phase: step_or_phase.clone(),
                            owner: any_player(
                                #[cfg(feature = "spanned_tree")]
                                start_span.empty_at_start(),
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&step_or_phase.span()),
                        },
                    ),
                })
            }
        },
        /* "the <step or phase> on your turn" is that step of every turn you take:
         * "at the beginning of combat on your turn, create a treasure token."
         *
         * This wording cannot go through "the beginning of your <step>" above, because it
         * says whose turn it is *after* the step rather than before it -- "beginning of
         * combat" is one step token, so there is nowhere in front of it to put the owner.
         * The instant it names is the same one either way: a step that comes round every
         * turn, owned by the player whose turn it is. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                    #[cfg(feature = "spanned_tree")]
                    span: _on_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: your_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *your_span,
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(turn_span),
                    },
                })
            }
        },
        /* "the <step or phase> on <player>'s turn" is that step of the turns a named player
         * takes: "at the beginning of combat on each opponent's turn, ~ deals 1 damage to you."
         *
         * The sibling of the rule above with the owner written out instead of "your", so the
         * player reference goes straight into the instant's owner. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                    #[cfg(feature = "spanned_tree")]
                    span: _on_span,
                })),
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::RecurrentInstant { instant } => {
                Ok(ParserNode::RecurrentInstant {
                    instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                        step_or_phase: step_or_phase.clone(),
                        owner: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(turn_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}

/// "any player", the owner an instant takes when the text does not name one.
///
/// "the beginning of each upkeep" already reads this way, and the two rules that spell the step
/// with a definite article mean the same thing: the step comes round whoever's turn it is. The
/// span is the caller's, so that an elided owner is located where it would have been written.
fn any_player(
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> boseiju_tree::ability_tree::player::PassivePlayerReference {
    boseiju_tree::ability_tree::player::PlayerReference::SpecifiedPlayer(
        boseiju_tree::ability_tree::player::SpecifiedPlayer {
            count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Any(
                boseiju_tree::ability_tree::quantifier::Any {
                    #[cfg(feature = "spanned_tree")]
                    span,
                },
            ),
            specifiers: None,
            #[cfg(feature = "spanned_tree")]
            span,
        },
    )
}
