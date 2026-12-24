use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<player> control <permanent reference>" condition */
        control_rule(boseiju_lexer::Tense::BaseForm),
        /* "<player> controls <permanent reference>" condition, the third person form */
        control_rule(boseiju_lexer::Tense::ThirdPersonSingularPresent),
    ]
    .into_iter()
}

/// "<player> control(s) <permanent reference>" is a condition, in the tense the
/// subject calls for: "you control a Dragon" but "defending player controls a Swamp".
#[track_caller]
fn control_rule(tense: boseiju_lexer::Tense) -> ParserRule {
    ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                token: intermediate::EnglishVerb::Control {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                tense,
            }))
            .id(),
            ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::Condition {
            condition: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control { .. },
                    ..
                })),
                ParserNode::PermanentPassive { permanent },
            ] => Ok(ParserNode::Condition {
                condition: conditional::Condition::PlayerControlsObject(conditional::ConditionPlayerControlsPermanent {
                    player: player.clone(),
                    permanent: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: player.span().merge(&permanent.span()),
                }),
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    }
}
