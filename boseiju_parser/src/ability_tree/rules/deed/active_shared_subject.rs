use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed;
use boseiju_tree::ability_tree::object;

/// The bare verbs of an active-form enumeration, as in "this creature can't
/// attack or block".
///
/// They are the active-form twins of [`super::shared_subject`]: the subject is
/// written once, before the enumeration, so each alternative but the first has
/// none of its own and names the anaphoric "previously mentionned" creature
/// instead. The node they build is only ever consumed by the
/// "<forbidden deed> or <shared subject deed>" rule, so a bare verb can never
/// stand as a deed on its own.
///
/// "Previously mentionned" spans nothing: the subject it stands for is written
/// elsewhere in the sentence, so the reference starts where the verb does and is
/// empty.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "attack" alone is an attack deed of the subject shared with the deed it is
         * enumerated with, as in "this creature can't attack or block" */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
            ] => ParserNode::DeedActiveFormSharedSubject { deed } => {
                Ok(ParserNode::DeedActiveFormSharedSubject {
                    deed: deed::Deed::Attack(deed::attack::AttackActive::CreatureAttack(deed::attack::CreatureAttack {
                        creature: object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: attack_span.empty_at_start(),
                        }),
                        attacked: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *attack_span,
                    })),
                })
            }
        },
        /* "block" alone is a blocks deed of the subject shared with the deed it is
         * enumerated with, as in "this creature can't attack or block" */
        rule! {
            [
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: blocks_span,
                })),
            ] => ParserNode::DeedActiveFormSharedSubject { deed } => {
                Ok(ParserNode::DeedActiveFormSharedSubject {
                    deed: deed::Deed::Blocks(deed::blocks::BlocksActive {
                        creature: object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: blocks_span.empty_at_start(),
                        }),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *blocks_span,
                    }),
                })
            }
        },
        /* "be blocked" alone is a becomes blocked deed of the subject shared with the deed
         * it is enumerated with, as in "this creature can't attack or be blocked". The
         * passive voice names the attacker instead of the blocker, which is why the shared
         * subject lands in `creature` here and in `creature` of `Blocks` above: each
         * alternative puts it in the slot its own voice gives it. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: blocks_span,
                })),
            ] => ParserNode::DeedActiveFormSharedSubject { deed } => {
                Ok(ParserNode::DeedActiveFormSharedSubject {
                    deed: deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                        creature: object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: be_span.empty_at_start(),
                        }),
                        blocking_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: be_span.merge(blocks_span),
                    }),
                })
            }
        },
    ]
    .into_iter()
}
