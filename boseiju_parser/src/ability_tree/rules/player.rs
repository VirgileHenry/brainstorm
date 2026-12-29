use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::player;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "You" as an active specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::PlayerSpecifier(
                intermediate::PlayerSpecifier::You {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::You {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::You(player::You {
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "You" as an passive specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::PlayerSpecifier(
                intermediate::PlayerSpecifier::You {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::You {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::You(player::You {
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<active quantifier> player" makes for an active specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(player_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<passive quantifier> player" makes for an passive specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierPassive { count },
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(player_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<active quantifier> opponent" makes for an active specified player with the "opponent" specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                        #[cfg(feature = "spanned_tree")]
                            span: opponent_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Opponent(player::player_specifier::OpponentSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *opponent_span,
                            }),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(opponent_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<passive quantifier> opponent" makes for a passive specified player with the "opponent" specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierPassive { count },
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                        #[cfg(feature = "spanned_tree")]
                            span: opponent_span,
                    })),
                ] => Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Opponent(player::player_specifier::OpponentSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *opponent_span,
                            }),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(opponent_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Object's controller is a player specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. })),
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectController(player::ObjectController {
                        object: Box::new(permanent.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Object's owner is a player specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::CardActive {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Owner {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CardActive { card },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. })),
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Owner {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectOwner(player::ObjectOwner {
                        object: Box::new(card.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "its controller" is the controller of a previously mentionned object, as in
         * "counter target spell unless its controller pays {2}". It is the anaphoric form of
         * the "<object>'s controller" rule above: "its" names no object of its own, so the
         * object it owns is a previously mentionned one spanning the possessive itself. */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                        #[cfg(feature = "spanned_tree")]
                            span: its_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                        #[cfg(feature = "spanned_tree")]
                            span: controller_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectController(player::ObjectController {
                        object: Box::new(boseiju_tree::ability_tree::object::Permanent::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *its_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: its_span.merge(controller_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "its owner" is the owner of a previously mentionned card, as in "return it to its
         * owner's hand". The anaphoric counterpart of the "<object>'s owner" rule above; note
         * that the lexer fuses the whole phrase into a single token, so there is no
         * possessive to match separately the way "its controller" has one. */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::OwnerSpecifier(
                boseiju_lexer::terminal::OwnerSpecifier::ObjectOwner {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::OwnerSpecifier(boseiju_lexer::terminal::OwnerSpecifier::ObjectOwner {
                        #[cfg(feature = "spanned_tree")]
                            span: owner_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectOwner(player::ObjectOwner {
                        object: Box::new(boseiju_tree::ability_tree::object::Card::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *owner_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: *owner_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "them" also names a player the surrounding text already picked out, as in "target
         * opponent may have ~ deal 4 damage to them". That is the player the possessive
         * "their" already reads as in the zone rules, so it builds the same node. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span: them_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::Them(player::Them {
                        #[cfg(feature = "spanned_tree")]
                        span: *them_span,
                    }),
                })
            }
        },
        /* "they" is the same anaphor in the nominative, the case the card writes when the player
         * it points back at is the one *doing* something: "whenever an opponent draws a card,
         * they lose 2 life.", "each player loses 1 life for each creature they control.".
         * Grammatical case is a fact about the sentence and not about the game, so it builds the
         * same node "them" does. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::They {
                    #[cfg(feature = "spanned_tree")]
                    span: they_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::Them(player::Them {
                        #[cfg(feature = "spanned_tree")]
                        span: *they_span,
                    }),
                })
            }
        },
        /* "their controller" is the plural counterpart of "its controller": the controller of
         * objects the surrounding text already picked out, as in "creatures can't attack you
         * unless their controller pays {1}". Only an object has a controller, so "their" here
         * can never be the player anaphor the zone rules read it as. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: their_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                    #[cfg(feature = "spanned_tree")]
                    span: controller_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectController(player::ObjectController {
                        object: Box::new(boseiju_tree::ability_tree::object::Permanent::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *their_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: their_span.merge(controller_span),
                    }),
                })
            }
        },
        /* "their owner" is the plural counterpart of "its owner", as in "return them to their
         * owners' hands". Unlike "its owner" the lexer does not fuse the phrase, so the
         * possessive pronoun is matched separately here. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: their_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Owner {
                    #[cfg(feature = "spanned_tree")]
                    span: owner_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::ObjectOwner(player::ObjectOwner {
                        object: Box::new(boseiju_tree::ability_tree::object::Card::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *their_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: their_span.merge(owner_span),
                    }),
                })
            }
        },
        /* The five anaphors above read as passive players too, the way "you" does a few rules
         * up: the active/passive split is about the quantifier a player phrase was counted
         * with, and an anaphor names no count at all, so neither reading is more natural than
         * the other. The passive one is what a payment asks for -- `deed/pay_mana.rs` takes a
         * passive payer, which is why "counter target spell unless its controller pays {2}."
         * could not parse while "unless you pay {2}" could. */
        rule! {
            [
                ParserNode::LexerToken(Token::OwnerSpecifier(boseiju_lexer::terminal::OwnerSpecifier::ObjectOwner {
                    #[cfg(feature = "spanned_tree")]
                    span: owner_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::ObjectOwner(player::ObjectOwner {
                        object: Box::new(boseiju_tree::ability_tree::object::Card::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *owner_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: *owner_span,
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                    #[cfg(feature = "spanned_tree")]
                    span: its_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                    #[cfg(feature = "spanned_tree")]
                    span: controller_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::ObjectController(player::ObjectController {
                        object: Box::new(boseiju_tree::ability_tree::object::Permanent::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *its_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: its_span.merge(controller_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: their_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Controller {
                    #[cfg(feature = "spanned_tree")]
                    span: controller_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::ObjectController(player::ObjectController {
                        object: Box::new(boseiju_tree::ability_tree::object::Permanent::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *their_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: their_span.merge(controller_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: their_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Owner {
                    #[cfg(feature = "spanned_tree")]
                    span: owner_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::ObjectOwner(player::ObjectOwner {
                        object: Box::new(boseiju_tree::ability_tree::object::Card::PreviouslyMentionned(
                            boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                #[cfg(feature = "spanned_tree")]
                                span: *their_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: their_span.merge(owner_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span: them_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::Them(player::Them {
                        #[cfg(feature = "spanned_tree")]
                        span: *them_span,
                    }),
                })
            }
        },
        /* "Defending player" as an active specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::PlayerSpecifier(
                intermediate::PlayerSpecifier::DefendingPlayer {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::DefendingPlayer {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::DefendingPlayer(player::DefendingPlayer {
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "Defending player" as a passive specified player */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::PlayerSpecifier(
                intermediate::PlayerSpecifier::DefendingPlayer {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::DefendingPlayer {
                        #[cfg(feature = "spanned_tree")]
                            span: player_span,
                    })),
                ] => Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::DefendingPlayer(player::DefendingPlayer {
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "that player" is the anaphoric player reference, acted upon, as in
         * "that player draws a card". It carries no count of its own, so it is a
         * player reference on its own and never a quantifier plus a noun. */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::PreviouslyMentionned(
                        boseiju_tree::ability_tree::object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(end_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "that player" also makes an anaphoric player that is only described, as
         * in "whenever ~ deals combat damage to that player" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::PreviouslyMentionned(
                        boseiju_tree::ability_tree::object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(end_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "your opponents" names every opponent at once, exactly like "each opponent" does: the
         * possessive is what makes the plural noun exhaustive, so it plays the part the "all"
         * count specifier plays in "each opponent", and the count takes its span. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: your_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span: opponent_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: *your_span,
                            },
                        ),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Opponent(player::player_specifier::OpponentSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *opponent_span,
                            }),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: your_span.merge(opponent_span),
                    }),
                })
            }
        },
        /* "your opponents" as a player the text only describes, as in
         * "creatures your opponents control get -1/-0." */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: your_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span: opponent_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Any(
                            boseiju_tree::ability_tree::quantifier::Any {
                                #[cfg(feature = "spanned_tree")]
                                span: *your_span,
                            },
                        ),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Opponent(player::player_specifier::OpponentSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *opponent_span,
                            }),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: your_span.merge(opponent_span),
                    }),
                })
            }
        },
        /* "<active quantifier> other player" is every player but you, as in "each other player
         * discards a card." and "each other player loses x life."
         *
         * `OtherPlayerSpecifier` records what the set is taken apart from, and MTG never writes
         * that comparand out for a player: "other" on a player always means other than the
         * ability's controller, so the reference is the same implicit "you" that "draw a card"
         * elides, spanning nothing at the start of the determiner. */
        rule! {
            [
                ParserNode::QuantifierActive { count },
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: other_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Other(
                                player::player_specifier::OtherPlayerSpecifier {
                                    other_than: Box::new(player::PlayerReference::You(player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: other_span.empty_at_start(),
                                    })),
                                    #[cfg(feature = "spanned_tree")]
                                    span: *other_span,
                                },
                            ),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(player_span),
                    }),
                })
            }
        },
        /* "<passive quantifier> other player" is the same set, only described rather than
         * acted upon, as in "whenever each other player loses life". */
        rule! {
            [
                ParserNode::QuantifierPassive { count },
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: other_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: count.clone(),
                        specifiers: Some(boseiju_tree::ability_tree::object::specified_object::Specifiers::Single(
                            player::player_specifier::PlayerSpecifier::Other(
                                player::player_specifier::OtherPlayerSpecifier {
                                    other_than: Box::new(player::PlayerReference::You(player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: other_span.empty_at_start(),
                                    })),
                                    #[cfg(feature = "spanned_tree")]
                                    span: *other_span,
                                },
                            ),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(player_span),
                    }),
                })
            }
        },
        /* A bare "players" names every player at once, as in "players can't gain life." and
         * "players play with their hands revealed."
         *
         * The lexer gives the plural no marker of its own -- "players" and "player" are the
         * same `PlayerSpecifier::Player` token -- so the exhaustive reading has to come from
         * the rule, exactly as `object/creature/count_specified.rs` supplies it for the
         * article-less plural of "creatures you control get +1/+1.". The count spans nothing
         * at the start of the noun, because no word in the text carries it. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: player_span.empty_at_start(),
                            },
                        ),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                })
            }
        },
        /* A bare "players" as a player the text only describes, as in "whenever players
         * finish voting, ...". The passive "all" is what D-120 added for "each player's
         * upkeep", and it means the same thing here. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span: player_span,
                })),
            ] => ParserNode::PlayerPassive { player } => {
                Ok(ParserNode::PlayerPassive {
                    player: player::PlayerReference::SpecifiedPlayer(player::SpecifiedPlayer {
                        count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: player_span.empty_at_start(),
                            },
                        ),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *player_span,
                    }),
                })
            }
        },
        /* "<active player> and <active player> each" names both players at once and hands them
         * the one deed that follows, as in "you and target opponent each draw a card." and
         * "you and that player each gain that much life."
         *
         * The distributive "each" lexes as the `All` count specifier, the same word that makes
         * "each player" exhaustive, but here it does not count a set of its own: it says that
         * the deed happens once per member of the conjunction the two references already name.
         * So it is consumed as the marker of the conjunction and contributes no quantifier,
         * which is why the node that comes out is a `Several` reference rather than a counted
         * one.
         *
         * Nothing else is needed to reach the deeds: a plural subject takes the bare infinitive,
         * and every deed that has a "<player> <base form verb>" rule -- written for the
         * causative "have target player draw a card" -- reads this reference with it. */
        rule! {
            [
                ParserNode::PlayerActive { player: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _,
                })),
                ParserNode::PlayerActive { player: second },
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
            ] => ParserNode::PlayerActive { player } => {
                Ok(ParserNode::PlayerActive {
                    player: player::PlayerReference::Several(player::SeveralPlayers {
                        players: [first.clone(), second.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: first.span().merge(each_span),
                    }),
                })
            }
        },
    ]
    .into_iter()
}
