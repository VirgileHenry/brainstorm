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
        /* "return <active permanent> to <zone>" is an active move card deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                        #[cfg(feature = "spanned_tree")]
                            span: return_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::ZoneReference { zone: to_zone },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: permanent.to_card(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().empty_at_end(),
                            },
                        ),
                        to: to_zone.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "return <active card> from <zone> to <zone>" is an active move card deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CardActive {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                        #[cfg(feature = "spanned_tree")]
                            span: return_span,
                    })),
                    ParserNode::CardActive { card },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From { .. })),
                    ParserNode::ZoneReference { zone: from_zone },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::ZoneReference { zone: to_zone },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: card.clone(),
                        from: from_zone.clone(),
                        to: to_zone.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "exile <active permanent>" is an active move card deed to exile */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                        #[cfg(feature = "spanned_tree")]
                            span: exile_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: permanent.to_card(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: exile_span.empty_at_end(),
                            },
                        ),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(exile_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
