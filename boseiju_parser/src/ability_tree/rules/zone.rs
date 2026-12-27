use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let default_rules = vec![/* The battlefield is a zone reference */ rule! {
        [
            ParserNode::LexerToken(Token::GlobalZone(intermediate::GlobalZone::TheBattlefield {
                #[cfg(feature = "spanned_tree")]
                span,
            })),
        ] => ParserNode::ZoneReference { zone } => {
            Ok(ParserNode::ZoneReference {
                zone: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                    boseiju_tree::ability_tree::zone::TheBattlefield {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                ),
            })
        }
    }];

    let owned_zone_rules = [
        boseiju_lexer::terminal::OwnableZone::Graveyard {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        boseiju_lexer::terminal::OwnableZone::Hand {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        boseiju_lexer::terminal::OwnableZone::Library {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .map(|zone| {
        [
            /* For zones, ambiguous token "your" is valid */
            rule! {
                [
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: owner_span,
                    })),
                    /* The id depends on which zone this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::OwnedZone(
                            boseiju_tree::ability_tree::zone::OwnedZone {
                                zone: zone.clone(),
                                owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                                    boseiju_tree::ability_tree::player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *owner_span,
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: owner_span.merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
            /* The anaphoric possessive "their" owns a zone the same way "your" does:
             * "target opponent reveals their hand", "that player shuffles their library" */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                        #[cfg(feature = "spanned_tree")]
                        span: owner_span,
                    })),
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::OwnedZone(
                            boseiju_tree::ability_tree::zone::OwnedZone {
                                zone: zone.clone(),
                                owner: boseiju_tree::ability_tree::player::PlayerReference::Them(
                                    boseiju_tree::ability_tree::player::Them {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *owner_span,
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: owner_span.merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
            /* "a graveyard", "a library": the zone is named but not whose it is, which is a
             * reference to any one of them [CR 400.2]. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::AnyOwnerZone(
                            boseiju_tree::ability_tree::zone::AnyOwnerZone {
                                zone: zone.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: article_span.merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
            /* "any graveyard" is the same reference written with the determiner instead of the
             * article: "exile target card from any graveyard". */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Any {
                        #[cfg(feature = "spanned_tree")]
                        span: determiner_span,
                    })),
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::AnyOwnerZone(
                            boseiju_tree::ability_tree::zone::AnyOwnerZone {
                                zone: zone.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: determiner_span.merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
            /* "hand", "graveyard", "library" on their own: the zone is named and whose it is is
             * left to the clause around it, which is how English writes it when the owner is the
             * subject of that clause -- "you have no cards in hand" is your hand, "each opponent
             * with no cards in hand" is theirs. Unlike "a graveyard" above there *is* an owner;
             * it is simply not written here, which is what
             * `zone::ZoneReference::ImplicitOwnerZone` says. */
            rule! {
                [
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::ImplicitOwnerZone(
                            boseiju_tree::ability_tree::zone::ImplicitOwnerZone {
                                zone: zone.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: zone.span(),
                            },
                        ),
                    })
                }
            },
            /* Otherwise, any player specifier is valid: "enchanted creature's controller graveyard" is valid */
            rule! {
                [
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: _,
                    })),
                    ParserNode::LexerToken(Token::OwnableZone(zone))
                        = ParserNode::LexerToken(Token::OwnableZone(zone)),
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::OwnedZone(
                            boseiju_tree::ability_tree::zone::OwnedZone {
                                zone: zone.clone(),
                                owner: player.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
        ]
    })
    .flatten()
    .collect::<Vec<_>>();

    [default_rules, owned_zone_rules].into_iter().flatten()
}
