use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<player active> create <number> <token>" is an active create token deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Create,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::TokenDefinition {
                    token: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCreateTokenActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Create,
                                ..
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::Number { number },
                    ParserNode::TokenDefinition { token },
                ] => Ok(ParserNode::DeedCreateTokenActive {
                    deed: boseiju_tree::ability_tree::deed::create_token::CreateToken {
                        player: player.clone(),
                        tokens: std::iter::once(boseiju_tree::ability_tree::deed::create_token::TokenCreation {
                            amount: number.clone(),
                            token: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::NewToken(token.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(&token.span()),
                        })
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&token.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player passive> create <number> <token>" is an passive create token deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Create,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::TokenDefinition {
                    token: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCreateTokenPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Create,
                                ..
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::Number { number },
                    ParserNode::TokenDefinition { token },
                ] => Ok(ParserNode::DeedCreateTokenPassive {
                    deed: boseiju_tree::ability_tree::deed::create_token::CreateToken {
                        player: player.clone(),
                        tokens: std::iter::once(boseiju_tree::ability_tree::deed::create_token::TokenCreation {
                            amount: number.clone(),
                            token: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::NewToken(token.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(&token.span()),
                        })
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&token.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "create <number> <token>" is an active create token deed with an implicit "you". */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Create,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::TokenDefinition {
                    token: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCreateTokenActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Create,
                                #[cfg(feature = "spanned_tree")]
                                    span: create_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::Number { number },
                    ParserNode::TokenDefinition { token },
                ] => Ok(ParserNode::DeedCreateTokenActive {
                    deed: boseiju_tree::ability_tree::deed::create_token::CreateToken {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: create_span.empty_at_start(),
                            },
                        ),
                        tokens: std::iter::once(boseiju_tree::ability_tree::deed::create_token::TokenCreation {
                            amount: number.clone(),
                            token: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::NewToken(token.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(&token.span()),
                        })
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: token.span().merge(create_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
