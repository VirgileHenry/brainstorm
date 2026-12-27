//! "<permanent> lose/loses <ability>" and "<permanent> lose/loses all abilities".
//!
//! The negative of `creature_has_ab.rs`, and keyed the same way, on
//! [`ParserNode::PermanentActive`]: taking an ability away is a continuous effect over the
//! object in the same layer as granting one, so the subject is whatever permanent the sentence
//! names. "all creatures lose flying." (Gravity Sphere), "enchanted creature loses flying."
//! (Grounded), "{4}: this creature loses defender until end of turn." (Tidewater Minion),
//! "creatures lose all abilities." (Dress Down).
//!
//! One rule per shape and not one per tense: "lose" and "loses" are the same token,
//! [`intermediate::AmbiguousToken::Lose`], with no tense of its own, so a plural subject and a
//! singular one read the same rule. That is why this file has two rules where `creature_has_ab`
//! needs three for its single ability shape -- "have", "has" and "gains" are three tokens.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<object> loses <ability>" */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::Ability { ability },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(object_mod::ObjectMod::LoseAbility(object_mod::ObjectLoseAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(lose_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&ability.span()),
                    },
                })
            }
        },
        /* "<object> loses all abilities" names no ability at all: it names the whole set, so
         * the modification has no ability tree underneath it. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _all_span,
                })),
                ParserNode::LexerToken(Token::AbilityKind(intermediate::AbilityKind::Ability {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(object_mod::ObjectMod::LoseAllAbilities(
                            object_mod::ObjectLoseAllAbilities {
                                #[cfg(feature = "spanned_tree")]
                                span: lose_span.merge(end_span),
                            },
                        ))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(end_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}
