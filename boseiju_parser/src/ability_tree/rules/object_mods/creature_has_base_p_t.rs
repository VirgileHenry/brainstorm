//! "<permanent> has/have base power and toughness <power>/<toughness>".
//!
//! "enchanted creature has base power and toughness 0/2." (Illusory Wrappings), "other creatures
//! have base power and toughness 1/1." (Godhead of Awe), "non-Archon creatures have base power
//! and toughness 3/3." (Harmonious Archon), "{2}{G}: ~ has base power and toughness 4/4 until end
//! of turn." The corpus writes the phrase 135 times with this verb.
//!
//! What it denotes is the layer-7b modification the tree already has:
//! [`power_toughness::PowerToughnessModifiers::Set`], the same one an animation's "3/3" builds in
//! `object_set_type_line.rs` and the same one a characteristic-defining ability builds in
//! `characteristic_defining.rs`. "Base" is not a second kind of setting -- an effect that sets a
//! creature's power and toughness to 1/1 *is* an effect in layer 7b [CR 613.4b], and "+1/+1" from
//! a counter or a pump spell still applies over it -- so this needs no modification of its own
//! and no new node. What was missing is only the rule that reads the phrase.
//!
//! Keyed on [`ParserNode::PermanentActive`] for the reason `creature_has_ab.rs` gives: the
//! sentence is the same whatever the subject is a permanent of, and `rules/object/permanent.rs`
//! lifts a `CreatureActive` to a `PermanentActive` so a creature subject builds the tree it
//! built before. A permanent that is not a creature has no power and toughness to set, which is a
//! fact about the game and not about the grammar; restricting the subject here would only have
//! cost the wordings whose subject reaches `PermanentActive` by another route.
//!
//! The duration is deliberately not consumed, for the reason `object_set_colors.rs` gives:
//! "until end of turn" is closed above this node, so it comes free.
//!
//! `object_mod_clauses.rs` reads the subject-less clause out of the same two helpers, which is
//! what makes "enchanted creature loses all abilities and has base power and toughness 1/1."
//! (Kasmina's Transmutation) and "enchanted creature has base power and toughness 9/10 and has
//! indestructible." (Almost Perfect) fall out.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object_mods::object_mod;
use boseiju_tree::ability_tree::power_toughness;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two forms of the verb that sets an object's base power and toughness.
///
/// "has" for a singular subject and "have" for a plural one, the same pair
/// `creature_has_ab.rs` takes. "gains" is not one of them: a creature gains an ability, it does
/// not gain a base power and toughness, and the corpus never writes it here.
pub(super) fn base_power_toughness_setting_verbs() -> [Token; 2] {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .map(|tense| {
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        })
    })
}

/// Builds the one modification behind "base power and toughness <power>/<toughness>".
///
/// Shared with the clause rule in `object_mod_clauses.rs`, so that the sentence and the conjunct
/// build the same modification.
pub(super) fn set_base_power_toughness(power_toughness: &power_toughness::PowerToughness) -> object_mod::ObjectMod {
    object_mod::ObjectMod::CreaturePowerToughness(
        object_mod::creature_power_toughness_modifier::CreaturePowerToughnessModifier {
            modifier: power_toughness::PowerToughnessModifiers::Set(power_toughness::PowerToughnessModifiersSet {
                power: power_toughness.power.clone(),
                toughness: power_toughness.toughness.clone(),
                #[cfg(feature = "spanned_tree")]
                span: power_toughness.span(),
            }),
            #[cfg(feature = "spanned_tree")]
            span: power_toughness.span(),
        },
    )
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<object> has/have base power and toughness <power>/<toughness>" */
    base_power_toughness_setting_verbs().into_iter().map(|verb| {
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                /* The id depends on which tense this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishVerb(_)) = ParserNode::LexerToken(verb.clone()),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::BasePowerAndToughness {
                    #[cfg(feature = "spanned_tree")]
                    span: _property_span,
                })),
                ParserNode::PowerToughness { power_toughness },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(set_base_power_toughness(power_toughness)).collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&power_toughness.span()),
                    },
                })
            }
        }
    })
}
