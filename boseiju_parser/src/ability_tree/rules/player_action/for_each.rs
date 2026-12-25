use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;
use boseiju_tree::ability_tree::player_action;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<player action> for each <permanent>" is that action performed once per counted permanent.
         *
         * The "each" of "for each" is the active count specifier, so it is the actively
         * quantified permanent reference that carries it, and the whole "each <permanent>"
         * is already a complete permanent reference by the time "for" is read. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerAction {
                    action: Default::default(),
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
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerAction { action },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For { .. })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::PlayerAction {
                    action: player_action::PlayerAction::ForEach(player_action::for_each::ForEachAction {
                        action: Box::new(action.clone()),
                        count: number::GameStateNumber::NumberOfActivePermanents(
                            number::game_state_number::NumberOfActivePermanents {
                                permanent: permanent.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: action.span().merge(&permanent.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player action> for <game state number>" is the same action per counted thing, for the
         * counts that reduce on their own rather than hiding their "each" inside a reference —
         * "for each oil counter on it", where the "each" quantifies the counters. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerAction {
                    action: Default::default(),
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
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerAction { action },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For { .. })),
                    ParserNode::GameStateNumber { number },
                ] => Ok(ParserNode::PlayerAction {
                    action: player_action::PlayerAction::ForEach(player_action::for_each::ForEachAction {
                        action: Box::new(action.clone()),
                        count: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: action.span().merge(&number.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
