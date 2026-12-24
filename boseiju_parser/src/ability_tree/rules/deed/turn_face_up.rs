use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<passive permanent> is turned face up" is a passive turn face up deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::TurnedFaceUp {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedTurnFaceUpPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::EnglishVerb::Be { .. },
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::TurnedFaceUp {
                        #[cfg(feature = "spanned_tree")]
                            span: turned_face_up_span,
                    })),
                ] => Ok(ParserNode::DeedTurnFaceUpPassive {
                    deed: deed::turn_face_up::TurnFaceUp {
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(turned_face_up_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
