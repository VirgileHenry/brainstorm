use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::object;

/// The past participles the corpus writes the [`object::AffectedByDeed`] anaphor on, whether
/// before the noun as "the <deed> <noun>" or after it as "<noun> <deed> this way".
///
/// Two token families spell the same thing, which is why this is a list of whole tokens rather
/// than a list of [`mtg_data::KeywordAction`]: most participles lex as the keyword action in its
/// simple past tense ("sacrificed", "discarded", "milled"), while the few the rules also use as
/// an adjective of a card lex as a [`intermediate::CardState`] carrying no tense at all
/// ("exiled", "revealed", "countered").
///
/// It is shared with `object_specifiers/affected_this_way_specifiers.rs`, which reads the same
/// participles in the postfix position (D-180), so a participle added here is understood in both
/// positions at once. That is why "destroyed" and "countered" are in the list even though the
/// corpus only writes them after the noun: the prefix reading of a participle the corpus does not
/// write prefixed costs one unreachable rule and nothing else.
pub(crate) fn deed_tokens() -> impl Iterator<Item = Token> {
    [
        Token::KeywordAction(intermediate::TensedKeywordAction {
            tense: boseiju_lexer::Tense::SimplePast,
            token: intermediate::KeywordAction {
                keyword_action: mtg_data::KeywordAction::Destroy,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        }),
        Token::KeywordAction(intermediate::TensedKeywordAction {
            tense: boseiju_lexer::Tense::SimplePast,
            token: intermediate::KeywordAction {
                keyword_action: mtg_data::KeywordAction::Discard,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        }),
        Token::KeywordAction(intermediate::TensedKeywordAction {
            tense: boseiju_lexer::Tense::SimplePast,
            token: intermediate::KeywordAction {
                keyword_action: mtg_data::KeywordAction::Mill,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        }),
        Token::KeywordAction(intermediate::TensedKeywordAction {
            tense: boseiju_lexer::Tense::SimplePast,
            token: intermediate::KeywordAction {
                keyword_action: mtg_data::KeywordAction::Sacrifice,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        }),
        Token::CardState(intermediate::CardState::Exiled {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::CardState(intermediate::CardState::Revealed {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::CardState(intermediate::CardState::Countered {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
    .into_iter()
}

/// Which deed a participle from [`deed_tokens`] names.
///
/// The rules below are keyed on one of those tokens, so the fallback is as unreachable as the
/// `_ => Err(...)` arm every reduction ends on.
pub(crate) fn named_deed(token: &Token) -> Result<mtg_data::KeywordAction, &'static str> {
    match token {
        Token::KeywordAction(intermediate::TensedKeywordAction {
            tense: boseiju_lexer::Tense::SimplePast,
            token: intermediate::KeywordAction { keyword_action, .. },
        }) => Ok(*keyword_action),
        Token::CardState(intermediate::CardState::Exiled { .. }) => Ok(mtg_data::KeywordAction::Exile),
        Token::CardState(intermediate::CardState::Revealed { .. }) => Ok(mtg_data::KeywordAction::Reveal),
        Token::CardState(intermediate::CardState::Countered { .. }) => Ok(mtg_data::KeywordAction::Counter),
        _ => Err("Provided tokens do not name a deed this anaphor can point back through"),
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    deed_tokens().flat_map(|deed| {
        [
            /* "the sacrificed creature" names an object by the deed an earlier clause of the
             * same ability did to it, as in "{t}, sacrifice a creature: ~ deals damage equal to
             * the sacrificed creature's power to any target". Written against the bare noun, the
             * way the "that creature" anaphor next door is: an anaphor names no count, so it
             * goes through none of the quantifier rules. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Creature,
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::CreatureActive { creature } => {
                    Ok(ParserNode::CreatureActive {
                        creature: object::Creature::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            /* The same anaphor read as a description rather than as something acted upon, as in
             * "if the sacrificed creature was red" */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Creature,
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::CreaturePassive { creature } => {
                    Ok(ParserNode::CreaturePassive {
                        creature: object::Creature::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            /* "the sacrificed artifact", as in "{3}{r}, sacrifice an artifact: ~ deals damage
             * equal to the sacrificed artifact's mana value to any target" */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Artifact,
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::ArtifactActive { artifact } => {
                    Ok(ParserNode::ArtifactActive {
                        artifact: object::Artifact::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Artifact,
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::ArtifactPassive { artifact } => {
                    Ok(ParserNode::ArtifactPassive {
                        artifact: object::Artifact::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            /* "the sacrificed permanent", as in "when you sacrifice a permanent, you gain life
             * equal to the sacrificed permanent's mana value" */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::PermanentActive { permanent } => {
                    Ok(ParserNode::PermanentActive {
                        permanent: object::Permanent::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::PermanentPassive { permanent } => {
                    Ok(ParserNode::PermanentPassive {
                        permanent: object::Permanent::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            /* "the exiled card", by far the commonest of the family, as in "you may play the
             * exiled card for as long as it remains exiled", and its plural "the exiled cards",
             * which lexes as the same bare `card` game term: a demonstrative-less anaphor says
             * no more about how many than the singular does. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::CardActive { card } => {
                    Ok(ParserNode::CardActive {
                        card: object::Card::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(deed_token) = ParserNode::LexerToken(deed.clone()),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                        span: noun_span,
                    })),
                ] => ParserNode::CardPassive { card } => {
                    Ok(ParserNode::CardPassive {
                        card: object::Card::AffectedByDeed(object::AffectedByDeed {
                            deed: named_deed(deed_token)?,
                            #[cfg(feature = "spanned_tree")]
                            span: article_span.merge(noun_span),
                        }),
                    })
                }
            },
        ]
        .into_iter()
    })
}
