//! "<permanent> is/are/becomes/become <colors>".
//!
//! Setting an object's colors is a continuous effect over that object [CR 613.1d, layer 5], so
//! it lands in the same [`object_mod::ObjectMod`] slot as "creatures you control get +1/+1" and
//! "all artifacts have shroud": only the modification differs.
//!
//! Keyed on [`ParserNode::PermanentActive`], the subject every other rule in this directory
//! takes, because the sentence is the same whatever the subject is a permanent of -- "target
//! creature becomes blue", "target permanent becomes white", "all lands become black".
//!
//! The four verb forms are one construction, not two. "becomes" generates the effect and "is"
//! states it, but both say that the object's colors are these, and the difference is already
//! carried above this node: a generated effect closes with a `ForwardDuration` in
//! `rules/player_action/generate_continuous_effect.rs`, a stated one becomes a static ability.
//! So the duration is deliberately not consumed here -- "until end of turn" and "until your next
//! turn" come free -- and the shape is written once and generated for each verb.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::colors::Colors;
use boseiju_tree::ability_tree::object::ActivePermanent;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The four verbs Oracle text uses to set an object's colors.
///
/// A singular subject takes "is" or "becomes", a plural one "are" or "become". `Be` and `Become`
/// are different tokens, so the pair cannot be collapsed into a tense, and all four take the
/// same subject and the same color set.
fn color_setting_verbs() -> [Token; 4] {
    [
        (
            intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
        ),
        (
            intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::BaseForm,
        ),
        (
            intermediate::EnglishVerb::Become {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
        ),
        (
            intermediate::EnglishVerb::Become {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::BaseForm,
        ),
    ]
    .map(|(token, tense)| Token::EnglishVerb(intermediate::TensedEnglishVerb { token, tense }))
}

/// Builds the one modification behind "<object> <verb> <colors>".
fn set_colors(permanent: &ActivePermanent, colors: &Colors) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetColors(object_mod::ObjectSetColors {
                colors: colors.clone(),
                #[cfg(feature = "spanned_tree")]
                span: colors.span(),
            }))
            .collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&colors.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<object> <verb> <colors>": "target creature becomes blue until end of turn.",
     * "{2}: this creature becomes colorless until end of turn.", "all creatures are black.",
     * "~ is all colors.", "one or more target creatures become red until end of turn." */
    color_setting_verbs().into_iter().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModsEffect {
            effect: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::EnglishVerb(_)),
                ParserNode::Colors { colors },
            ] => Ok(set_colors(permanent, colors)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
