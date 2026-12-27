use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "<statement>. When you do, <statement>" — reflexive triggered abilities [CR 603.11].
///
/// The corpus writes this 420 times, against 1497 for the "if you do" sibling
/// [`super::may_ability`] already reads. The two are not interchangeable: "if you do" names a
/// consequence of the same resolution, while "when you do" puts a *new* ability on the stack,
/// which is why only the reflexive wording can name targets of its own ("when you do, tap target
/// creature."). So this builds its own node rather than a fourth field on `MayAbility`.
///
/// The rule takes a whole statement on the left, not a `may` statement, because two thirds of the
/// corpus occurrences follow "you may <deed>" ("you may pay {1}. when you do, draw a card.") and
/// the rest follow a plain imperative that the player has just carried out ("{t}: add {c}. when
/// you do, mill two cards.", "when this land enters, sacrifice it. when you do, …"). Both are
/// statements, so one rule reads both.
fn reflexive_trigger(
    action: &boseiju_tree::ability_tree::statement::Statement,
    effect: &boseiju_tree::ability_tree::statement::Statement,
) -> boseiju_tree::ability_tree::statement::Statement {
    boseiju_tree::ability_tree::statement::Statement::ReflexiveTrigger(
        boseiju_tree::ability_tree::statement::ReflexiveTrigger {
            action: Box::new(action.clone()),
            effect: Box::new(effect.clone()),
            #[cfg(feature = "spanned_tree")]
            span: action.span().merge(&effect.span()),
        },
    )
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<statement>. when you do, <statement>" */
        rule! {
            [
                ParserNode::Statement { statement: action },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _dot_span,
                })),
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: _when_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::You {
                    #[cfg(feature = "spanned_tree")]
                    span: _you_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Do {
                        #[cfg(feature = "spanned_tree")]
                        span: _do_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::Statement { statement: effect },
            ] => ParserNode::Statement { statement } => {
                Ok(ParserNode::Statement {
                    statement: reflexive_trigger(action, effect),
                })
            }
        },
        /* "<statement>. when they do, <statement>" — the same trigger when the player who acts is
         * named by the action rather than being "you": "target player sacrifices a creature. when
         * they do, …". */
        rule! {
            [
                ParserNode::Statement { statement: action },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _dot_span,
                })),
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: _when_span,
                })),
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::They {
                    #[cfg(feature = "spanned_tree")]
                    span: _they_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Do {
                        #[cfg(feature = "spanned_tree")]
                        span: _do_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::Statement { statement: effect },
            ] => ParserNode::Statement { statement } => {
                Ok(ParserNode::Statement {
                    statement: reflexive_trigger(action, effect),
                })
            }
        },
    ]
    .into_iter()
}
