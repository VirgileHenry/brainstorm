//! "<card in a zone> has/have/gains <ability>".
//!
//! The card-subject sibling of `rules/object_mods/creature_has_ab.rs`. Those
//! rules key on [`ParserNode::PermanentActive`] and build an
//! `ObjectModsEffect`, whose `object` is an `ActivePermanent`: a card in a
//! graveyard, a hand or a library is not a permanent, so "each creature card in
//! your graveyard has unearth {2}{b}." cannot reach them however much the
//! permanent side is widened. It therefore gets a node of its own,
//! [`boseiju_tree::ability_tree::card_mods::CardGainsAbilitiesEffect`] (see
//! D-129), the way "you have shroud." got one in D-067.
//!
//! The subject needs no new grammar at all: `rules/object/card.rs` already
//! reduces "each creature card in your graveyard", "land cards in your
//! graveyard" and "nonland cards in your hand" to a [`ParserNode::CardActive`],
//! so this file is the verb and nothing else.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The three verbs Oracle text uses to give an object abilities.
///
/// A plural subject takes "have", a singular one "has", and a generated effect
/// "gains". All three take the same subject and the same ability, and the id a
/// rule is keyed on includes both the verb's token family and its tense, so the
/// rule below is generated once per verb -- the same shape
/// `object_mods::creature_has_ab::ability_gaining_verbs()` and
/// `player_mods::ability_gaining_verbs()` use on their own subjects.
fn ability_gaining_verbs() -> [Token; 3] {
    [
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::BaseForm,
        }),
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }),
        Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    ability_gaining_verbs().into_iter().map(|verb| {
        /* "<card> <verb> <ability>", as in "each creature card in your graveyard has
         * unearth {2}{b}.", "land cards in your graveyard have dredge 2." or "each land
         * card in your hand has cycling {r}." */
        rule! {
            [
                ParserNode::CardActive { card },
                /* The verb decides the id and the pattern below only binds it, hence the
                 * explicit id expression. */
                ParserNode::LexerToken(_) = ParserNode::LexerToken(verb),
                ParserNode::Ability { ability },
            ] => ParserNode::CardGainsAbilitiesEffect { effect } => {
                Ok(ParserNode::CardGainsAbilitiesEffect {
                    effect: boseiju_tree::ability_tree::card_mods::CardGainsAbilitiesEffect {
                        card: card.clone(),
                        abilities: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(&ability.span()),
                    },
                })
            }
        }
    })
}
