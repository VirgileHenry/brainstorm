use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "<player> play(s) <card>", the deed behind every "play" wording in the corpus.
///
/// It is written over a [`CardPassive`] rather than over a land: the corpus
/// plays "a card", "that card", "lands" and "an additional land", and the card
/// kinds already reach a specified permanent, so one object node reads all
/// four. See [`boseiju_tree::ability_tree::deed::play::Play`] for why this is
/// not the cast deed under another name.
///
/// Both agreements of the verb and both quantifier forms of the subject are
/// written out, the way `deed/cast.rs` and `deed/draw.rs` do: only the verb
/// ending tells the finite clause of a trigger ("whenever a player plays a
/// land") apart from the bare infinitive a causative takes, and the active and
/// passive subject forms are different nodes rather than one node under two
/// names.
///
/// [`CardPassive`]: crate::ability_tree::rules::ParserNode::CardPassive
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active player> plays <passive card>" is an active play deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedPlayActive { deed } => {
                Ok(ParserNode::DeedPlayActive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player> plays <passive card>" is a passive play deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedPlayPassive { deed } => {
                Ok(ParserNode::DeedPlayPassive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<active player> play <passive card>" is an active play deed: the agreement
         * "you" and a plural subject take, as in "whenever you play a card". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedPlayActive { deed } => {
                Ok(ParserNode::DeedPlayActive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player> play <passive card>" is a passive play deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedPlayPassive { deed } => {
                Ok(ParserNode::DeedPlayPassive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<play deed> without paying its mana cost" is the same play, with the mana cost
         * waived: "until end of turn, you may play that card without paying its mana cost."
         *
         * The tail attaches to the finished deed, exactly as it does on the cast deed in
         * `deed/cast.rs`. */
        rule! {
            [
                ParserNode::DeedPlayActive { deed },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::DeedPlayActive { deed } => {
                Ok(ParserNode::DeedPlayActive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: deed.player.clone(),
                        card: deed.card.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&waiver.span()),
                    },
                })
            }
        },
        rule! {
            [
                ParserNode::DeedPlayPassive { deed },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::DeedPlayPassive { deed } => {
                Ok(ParserNode::DeedPlayPassive {
                    deed: boseiju_tree::ability_tree::deed::play::Play {
                        player: deed.player.clone(),
                        card: deed.card.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&waiver.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
