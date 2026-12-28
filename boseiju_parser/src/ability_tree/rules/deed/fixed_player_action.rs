use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

/// The sentences the lexer matches whole, because the rules spell them out whole: "you become the
/// monarch." and "the ring tempts you."
///
/// Each of them is one [`boseiju_lexer::intermediate::PlayerAction`] token covering the entire
/// clause, subject included, so the only grammar there is to write is "that token is a deed". The
/// node it builds,
/// [`boseiju_tree::ability_tree::deed::fixed_player_action::FixedPlayerAction`], has no children at
/// all and is not parameterised by the deed form, which is why one `ParserNode` variant feeds the
/// active lift, the passive lift and the player-action lift alike.
///
/// A rule id depends on the whole token value — [`boseiju_lexer::Tensed`]'s `Idris::id` mixes in
/// both the variant and the tense — so the rule for a sentence written in two tenses is two rules,
/// named with the `<pattern> = <expression>` id form the way [`super::standalone_keyword_action`]
/// names its own.
///
/// What the corpus writes: 45 failing abilities on "you become the monarch" and 39 on "the ring
/// tempts you", nearly all of them the bare sentence inside a larger one — "when this creature
/// enters, you become the monarch.", "draw a card. the ring tempts you.", "{4}, {t}, sacrifice this
/// land: you become the monarch." — plus the trigger reading, "whenever the ring tempts you, …",
/// which the passive lift reaches through [`crate::ability_tree::rules::event`].
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    become_the_monarch_rules().chain(ring_tempts_you_rules())
}

/// "you become the monarch", written in the base form only.
fn become_the_monarch_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let sentence = intermediate::TensedPlayerAction::base_form(intermediate::PlayerAction::YouBecomeTheMonarch {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    });

    /* "you become the monarch" is that deed */
    std::iter::once(rule! {
        [
            ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                tense: _,
                token: intermediate::PlayerAction::YouBecomeTheMonarch {
                    #[cfg(feature = "spanned_tree")]
                    span: sentence_span,
                },
            })) = ParserNode::LexerToken(Token::PlayerAction(sentence)),
        ] => ParserNode::DeedFixedPlayerAction { deed } => {
            Ok(ParserNode::DeedFixedPlayerAction {
                deed: boseiju_tree::ability_tree::deed::fixed_player_action::FixedPlayerAction {
                    action: boseiju_tree::ability_tree::deed::fixed_player_action::FixedPlayerActionKind::BecomeTheMonarch,
                    #[cfg(feature = "spanned_tree")]
                    span: *sentence_span,
                },
            })
        }
    })
}

/// "the ring tempts you", in the base form the effect is written in and in the simple past the
/// clauses looking back at it use ("the ring has tempted you"). Both read the same sentence, so
/// both build the same node and only the rule id differs.
fn ring_tempts_you_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let ring_tempts_you = intermediate::PlayerAction::TheRingTemptsYou {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    };

    [
        intermediate::TensedPlayerAction::base_form(ring_tempts_you),
        intermediate::TensedPlayerAction::simple_past(ring_tempts_you),
    ]
    .into_iter()
    .map(|sentence| {
        /* "the ring tempts you" is that deed */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: _,
                    token: intermediate::PlayerAction::TheRingTemptsYou {
                        #[cfg(feature = "spanned_tree")]
                        span: sentence_span,
                    },
                })) = ParserNode::LexerToken(Token::PlayerAction(sentence)),
            ] => ParserNode::DeedFixedPlayerAction { deed } => {
                Ok(ParserNode::DeedFixedPlayerAction {
                    deed: boseiju_tree::ability_tree::deed::fixed_player_action::FixedPlayerAction {
                        action: boseiju_tree::ability_tree::deed::fixed_player_action::FixedPlayerActionKind::TheRingTemptsYou,
                        #[cfg(feature = "spanned_tree")]
                        span: *sentence_span,
                    },
                })
            }
        }
    })
}
