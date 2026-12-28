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
        /* "<player action> for each <card>" is that action performed once per counted card:
         * "you gain 1 life for each card in your hand.", "add {b} for each creature card in your
         * graveyard.", "~ deals damage to any target for each instant and sorcery card in your
         * graveyard."
         *
         * The card sibling of the permanent rule above, and it needs its own rule for the same
         * reason `NumberOfCards` needs its own node beside `NumberOfPermanents`: a card in a hand
         * or a graveyard is not a permanent [CR 110.1], so "each card in your hand" reduces to an
         * active *card* reference and nothing lifts it to a permanent one.
         *
         * By far the commonest "for each" the corpus writes after the permanent one -- "for each
         * creature card in your graveyard" alone is 31 abilities -- and like the permanent rule
         * it reads the "each" off the reference, which already carries it as an active count
         * specifier by the time "for" is read. */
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
                ParserNode::CardActive {
                    card: Default::default(),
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
                    ParserNode::CardActive { card },
                ] => Ok(ParserNode::PlayerAction {
                    action: player_action::PlayerAction::ForEach(player_action::for_each::ForEachAction {
                        action: Box::new(action.clone()),
                        count: number::GameStateNumber::NumberOfActiveCards(number::game_state_number::NumberOfActiveCards {
                            card: card.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: card.span(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: action.span().merge(&card.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player action> for each <player>" is that action performed once per counted player:
         * "you gain 1 life for each opponent.", "draw a card for each player.", "create a treasure
         * token for each opponent other than defending player."
         *
         * The player sibling of the two rules above, and it needs its own rule for the same reason
         * the card one does: a player is neither a permanent nor a card [CR 109.1], so "each
         * opponent" reduces to an active *player* reference and nothing lifts it to either of the
         * object references the rules above read.
         *
         * Like them it reads the "each" off the reference, which already carries it as an active
         * count specifier by the time "for" is read, so every specifier the player reference
         * accepts ("other than defending player", "you attacked this combat") comes for free. */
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
                ParserNode::PlayerActive {
                    player: Default::default(),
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
                    ParserNode::PlayerActive { player },
                ] => Ok(ParserNode::PlayerAction {
                    action: player_action::PlayerAction::ForEach(player_action::for_each::ForEachAction {
                        action: Box::new(action.clone()),
                        count: number::GameStateNumber::NumberOfActivePlayers(number::game_state_number::NumberOfActivePlayers {
                            player: player.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: action.span().merge(&player.span()),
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
    .chain(distributive_prefix_rules())
}

/* "for each <reference>, <player action>" says the same thing as "<player action> for each
 * <reference>" with the count moved to the front, so it reduces to the same `ForEachAction`:
 * "for each land you control, create a treasure token.", "for each opponent, gain control of
 * target permanent that player controls.", "for each token you control, create a token that's a
 * copy of that permanent."
 *
 * The corpus writes the count in front whenever the action needs to point back at the thing being
 * counted -- "that player", "that permanent", "it" -- because English wants the antecedent first.
 * That is a fact about word order and not about the action, and the anaphora in the clause are
 * already handled by `PreviouslyMentionned`, so nothing distinguishes the two orders in the tree.
 *
 * One rule per counted reference, mirroring the four postposed rules above exactly: a player, a
 * permanent and a card are three different references [CR 109.1, CR 110.1] and no node lifts one
 * to another, while `GameStateNumber` covers the counts that reduce on their own ("for each
 * counter on it"). */
fn distributive_prefix_rules() -> impl Iterator<Item = ParserRule> {
    macro_rules! prefix_rule {
        ($node:ident, $field:ident, $count:expr) => {
            ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::$node {
                        $field: Default::default(),
                    }
                    .id(),
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::PlayerAction {
                        action: Default::default(),
                    }
                    .id(),
                ]),
                merged: ParserNode::PlayerAction {
                    action: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                            #[cfg(feature = "spanned_tree")]
                                span: for_span,
                        })),
                        ParserNode::$node { $field },
                        ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                        ParserNode::PlayerAction { action },
                    ] => Ok(ParserNode::PlayerAction {
                        action: player_action::PlayerAction::ForEach(player_action::for_each::ForEachAction {
                            action: Box::new(action.clone()),
                            count: $count,
                            #[cfg(feature = "spanned_tree")]
                            span: for_span.merge(&action.span()),
                        }),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            }
        };
    }

    [
        prefix_rule!(
            PlayerActive,
            player,
            number::GameStateNumber::NumberOfActivePlayers(number::game_state_number::NumberOfActivePlayers {
                player: player.clone(),
                #[cfg(feature = "spanned_tree")]
                span: player.span(),
            })
        ),
        prefix_rule!(
            PermanentActive,
            permanent,
            number::GameStateNumber::NumberOfActivePermanents(number::game_state_number::NumberOfActivePermanents {
                permanent: permanent.clone(),
                #[cfg(feature = "spanned_tree")]
                span: permanent.span(),
            })
        ),
        prefix_rule!(
            CardActive,
            card,
            number::GameStateNumber::NumberOfActiveCards(number::game_state_number::NumberOfActiveCards {
                card: card.clone(),
                #[cfg(feature = "spanned_tree")]
                span: card.span(),
            })
        ),
        prefix_rule!(GameStateNumber, number, number.clone()),
    ]
    .into_iter()
}
