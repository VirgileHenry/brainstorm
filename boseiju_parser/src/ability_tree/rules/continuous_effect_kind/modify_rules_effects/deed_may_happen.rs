use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::deed;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps an active-form deed into the continuous effect that permits it.
///
/// Every "<active subject> may <deed>" wording produces the same shape, only
/// the deed differs, so the span of the effect is the span of the whole clause
/// the rule read.
fn deed_may_happen(deed: deed::ActiveFormDeed, #[cfg(feature = "spanned_tree")] span: boseiju_span::Span) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::DeedMayHappen(
                continuous_effect::modify_rules::DeedMayHappenEffect {
                    deed: Box::new(deed),
                    #[cfg(feature = "spanned_tree")]
                    span,
                },
            ),
        ),
    }
}

/// The card a casting names, as the spell reference the cast deed expects.
///
/// "you may cast that card" names a card, not a spell: it is on the stack only after the
/// casting the clause permits [CR 601.2a]. `Spell::Card` is the reference that keeps it a card
/// (D-242), and wrapping it here is all the two card-object rules below need to build the same
/// cast deed their spell-object siblings do.
fn cast_card(card: &boseiju_tree::ability_tree::object::PassiveCard) -> boseiju_tree::ability_tree::object::PassiveSpell {
    boseiju_tree::ability_tree::object::Spell::Card(Box::new(card.clone()))
}

/// "<active subject> may <deed>" is the permission sibling of `deed_cant_happen`.
///
/// The modal auxiliary sits between the subject and the verb exactly as "can't"
/// does, so the clause can never be built as a deed and then permitted: each
/// rule reads the subject, "may" and the verb phrase in one go (D-117). That is
/// also why there is no `DeedMayHappen` node of its own to hang an "or" chain
/// or a "during" tail off -- the corpus writes neither on a permission.
///
/// No duration is read here. "You may play lands from your graveyard." names
/// none and "until end of turn, you may play that card." writes it in front of
/// the whole clause, where the fronted-duration rule in
/// `player_action/generate_continuous_effect.rs` already takes it; a permission
/// with no duration written is permanent, which is what the bare-effect rule
/// beside it says.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<active player> may play <passive card>" is a permitted deed, as in "you may play
         * lands from your graveyard." and "you may play that card."
         *
         * It is the play deed `deed/play.rs` builds, read whole because of the auxiliary. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Play(deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&card.span()),
                ))
            }
        },
        /* The same permission with the mana cost waived, as in "you may play those cards
         * without paying their mana costs."
         *
         * The tail cannot be taken by `deed/play.rs`'s rule the way it is on every other play
         * deed, because the auxiliary makes this clause read whole: there is no play deed
         * between "may" and the waiver for the waiver to attach to. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Play(deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&waiver.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&waiver.span()),
                ))
            }
        },
        /* "<active player> may cast <passive card>" is the same permission over a card, as in
         * "you may cast that card without paying its mana cost." (Dread Return), "you may cast
         * this card from your graveyard." (Gravecrawler) and "you may cast target instant or
         * sorcery card from your graveyard."
         *
         * The object of a casting is a card until it reaches the stack [CR 601.2a], and this is
         * the construction the corpus writes it in: a permission naming the card an earlier
         * sentence exiled or milled. `Spell::Card` (D-242) is the spell reference that keeps it
         * a card, so the deed below is the same cast deed as the spell-object sibling and the
         * waiver tail is read the same way. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Cast(deed::cast::Cast {
                        caster: player.clone(),
                        spell: cast_card(card),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&card.span()),
                ))
            }
        },
        /* The same permission over a card with the mana cost waived, as in "you may cast that
         * card without paying its mana cost." -- read whole for the same reason the play and
         * spell siblings are. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::CardPassive { card },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Cast(deed::cast::Cast {
                        caster: player.clone(),
                        spell: cast_card(card),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&waiver.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&waiver.span()),
                ))
            }
        },
        /* "<active player> may cast <passive spell>" is a permitted deed, as in "you may cast
         * spells from your hand without paying their mana costs." */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Cast(deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&spell.span()),
                ))
            }
        },
        /* The same permission with the mana cost waived, as in "you may cast spells from your
         * hand without paying their mana costs." (Omniscience), read whole for the same reason
         * the play sibling above is. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::SpellPassive { spell },
                ParserNode::ManaCostWaiver { waiver },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_may_happen(
                    deed::Deed::Cast(deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: Some(waiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&waiver.span()),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(&waiver.span()),
                ))
            }
        },
    ]
    .into_iter()
}
