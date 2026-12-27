use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "instant" and "sorcery" are card kinds in their own right, as in "target instant card" or,
/// through the "<card kind> or <card kind>" rule below, "target instant or sorcery card".
///
/// The permanent types never need a rule of their own here: "creature" builds a specified
/// creature, which lifts to a specified permanent, which the `Permanent` rule below turns into a
/// card kind. The two non permanent types have no permanent family to lift through, so the type
/// word is all there is and this is where it becomes a kind.
fn non_permanent_rules() -> impl Iterator<Item = ParserRule> {
    super::non_permanent_card_types().into_iter().map(|card_type| {
        rule! {
            [
                /* The id depends on which card type this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::CardType(card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::CardKind { card } => {
                Ok(ParserNode::CardKind {
                    card: object::kind::CardKind::NonPermanent(object::kind::NonPermanentKind {
                        card_type: *card_type,
                        #[cfg(feature = "spanned_tree")]
                        span: card_type.span(),
                    }),
                })
            }
        }
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "card" is the default card kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::CardKind {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::CardKind {
                    card: object::kind::CardKind::Card {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified permanent> card" can be used as a card kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardKind {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPermanent { permanent }] => Ok(ParserNode::CardKind {
                    card: object::kind::CardKind::Permanent(permanent.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card kind> or <card kind>" makes a one among kind */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CardKind {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CardKind {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardKind {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CardKind { card: c1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::CardKind { card: c2 },
                ] => Ok(ParserNode::CardKind {
                    card: object::kind::CardKind::OneAmong(object::OneAmong {
                        references: {
                            let mut references = boseiju_tree::HeapArrayVec::new();
                            references.push(c1.clone());
                            references.push(c2.clone());
                            references
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: c1.span().merge(&c2.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card kind> and/or <card kind>" is the same one among kind, for the reason stated on
         * `permanent_kind`'s "and/or" rule: the wording says what a card may be, and the count
         * that tells it from a plain "or" sits above the kind. "return up to x target instant
         * and/or sorcery cards from your graveyard to your hand." */
        rule! {
            [
                ParserNode::CardKind { card: c1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::CardKind { card: c2 },
            ] => ParserNode::CardKind { card } => {
                Ok(ParserNode::CardKind {
                    card: object::kind::CardKind::OneAmong(object::OneAmong {
                        references: [c1.clone(), c2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: c1.span().merge(&c2.span()),
                    }),
                })
            }
        },
    ]
    .into_iter()
    .chain(non_permanent_rules())
}
