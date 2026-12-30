use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let default_rules = vec![
        /* The battlefield is a zone reference */
        rule! {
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
        },
        /* "anywhere" names no zone in particular but every one of them at once, which is what a
         * zone change written without a source zone means: "whenever a creature is put into a
         * graveyard from anywhere", "exile target card from anywhere". It is the same reference the
         * move rules already build when the text leaves the source unsaid, only here a word in the
         * text carries it. */
        rule! {
            [
                ParserNode::LexerToken(Token::GlobalZone(intermediate::GlobalZone::Anywhere {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::ZoneReference { zone } => {
                Ok(ParserNode::ZoneReference {
                    zone: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                        boseiju_tree::ability_tree::zone::Anywhere {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
        /* "exile" is a zone reference as well as a keyword action, and the corpus names it as a
         * zone wherever it names a graveyard: "you may cast this card from exile", "spells you
         * cast from exile have convoke", "cards exiled with ~ in exile".
         *
         * The zone node existed and only the move rules built it, each from its own
         * destination; nothing read the bare noun, so "from exile" reduced no further while
         * "from your graveyard" did. The token is the noun/verb ambiguity `AmbiguousToken`
         * exists for, so this rule adds a derivation at the start of every "exile <object>"
         * imperative too -- an extra Earley item that completes nowhere, not a competing
         * reading of the imperative. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::ZoneReference { zone } => {
                Ok(ParserNode::ZoneReference {
                    zone: boseiju_tree::ability_tree::zone::ZoneReference::Exile(
                        boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
    ];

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
    .flat_map(|zone| {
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
                                zone: *zone,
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
                                zone: *zone,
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
                                zone: *zone,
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
                                zone: *zone,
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
                                zone: *zone,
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
                                zone: *zone,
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
    .collect::<Vec<_>>();

    /* "the top of <zone>" and "the bottom of <zone>" name one end of an ordered zone, and they
     * go wherever a zone goes: the preposition in front of them belongs to the verb ("put it
     * **on** the bottom of your library", "exile cards **from** the top of your library"), not
     * to the position, so the rules below stop at the noun phrase and let the existing
     * move/exile/search rules supply the preposition.
     *
     * The article is optional because English drops it after "on": the corpus writes "on top of
     * your library" and "on the bottom of your library", never "on the top of". Two rules per
     * end rather than an `Option`, since the id a rule is keyed on is a fixed sequence. */
    let position_in_zone_rules = [
        intermediate::AdverbialPositional::Top {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::AdverbialPositional::Bottom {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .flat_map(|positional| {
        [
            /* "the <end> of <zone>", the form that keeps the article */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: article_span,
                    })),
                    /* The id depends on which end this rule was generated for, and the pattern
                     * below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::AdverbialPositional(matched_positional))
                        = ParserNode::LexerToken(Token::AdverbialPositional(positional)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::ZoneReference { zone },
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::PositionInZone(
                            boseiju_tree::ability_tree::zone::PositionInZone {
                                position: position_kind(matched_positional)?,
                                zone: Box::new(zone.clone()),
                                #[cfg(feature = "spanned_tree")]
                                span: article_span.merge(&zone.span()),
                            },
                        ),
                    })
                }
            },
            /* "<end> of <zone>", the bare form English uses after "on" */
            rule! {
                [
                    ParserNode::LexerToken(Token::AdverbialPositional(matched_positional))
                        = ParserNode::LexerToken(Token::AdverbialPositional(positional)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::ZoneReference { zone },
                ] => ParserNode::ZoneReference { zone } => {
                    Ok(ParserNode::ZoneReference {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::PositionInZone(
                            boseiju_tree::ability_tree::zone::PositionInZone {
                                position: position_kind(matched_positional)?,
                                #[cfg(feature = "spanned_tree")]
                                span: matched_positional.span().merge(&zone.span()),
                                zone: Box::new(zone.clone()),
                            },
                        ),
                    })
                }
            },
        ]
    })
    .collect::<Vec<_>>();

    [default_rules, owned_zone_rules, position_in_zone_rules]
        .into_iter()
        .flatten()
}

/// The tree-side end of a zone the lexer's positional adverb names.
///
/// Written as a free function because a reduction is a plain `fn` pointer and cannot capture the
/// end the rule was generated for; it reads it back out of the token that matched instead. The
/// fallback arm is unreachable: a rule is keyed on the id of the *value* in the token, so a rule
/// generated for `Top` only ever matches a `Top`, and "back" and "just beneath" key no rule here.
fn position_kind(
    positional: &intermediate::AdverbialPositional,
) -> Result<boseiju_tree::ability_tree::zone::ZonePositionKind, &'static str> {
    use boseiju_tree::ability_tree::zone::ZonePositionKind;
    match positional {
        intermediate::AdverbialPositional::Top { .. } => Ok(ZonePositionKind::Top {
            #[cfg(feature = "spanned_tree")]
            span: positional.span(),
        }),
        intermediate::AdverbialPositional::Bottom { .. } => Ok(ZonePositionKind::Bottom {
            #[cfg(feature = "spanned_tree")]
            span: positional.span(),
        }),
        _ => Err("Provided tokens do not match rule definition"),
    }
}
