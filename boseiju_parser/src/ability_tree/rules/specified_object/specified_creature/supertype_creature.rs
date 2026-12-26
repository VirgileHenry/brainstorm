//! "<specifiers> <supertype> <specifiers>" read as a creature, as in "attacking tokens you
//! control" and "tokens you control get +1/+1."
//!
//! A supertype written as a bare noun leaves out the card type it would modify, and which type
//! that is comes from the rest of the sentence. `specified_permanent.rs` carries the reading where
//! nothing narrows it down — "tokens you control have flying." is about permanents of any type —
//! and these rules carry the reading where something does: only a creature attacks or blocks
//! [CR 506.3], and only a creature has power and toughness [CR 208.1], so "attacking tokens" and
//! "tokens ... get +1/+1" are creatures. Those two are not reachable from the permanent reading at
//! all: `CreatureStateSpecifier` lifts to no other family, and `rules/object_mods/creature_get_p_t*`
//! is keyed on `CreatureActive` for the same reason.
//!
//! `specifiers_creature_specifiers.rs` already does exactly this for a *sub*type — "goblins you
//! control" puts the word in as a `CreatureSpecifier::Subtype` over an elided "creature" noun —
//! so this is the same construction one row up the type line. The four placements are written out
//! separately for the reason that file's siblings are: English puts some specifiers before the
//! noun and some after it, and each arity needs its own rule.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds the specified creature behind a supertype used in place of the "creature" noun.
///
/// Both specifier lists are optional, one per placement the rules below spell out. The elided noun
/// sits right after the supertype word that stands in for it.
fn creature_from_bare_supertype(
    leading: Option<&object::specified_object::Specifiers<object::specified_object::CreatureSpecifier>>,
    _supertype: &object::specified_object::SupertypeSpecifier,
    trailing: Option<&object::specified_object::Specifiers<object::specified_object::CreatureSpecifier>>,
) -> ParserNode {
    let mut specifiers = object::specified_object::Specifiers::Single(
        object::specified_object::CreatureSpecifier::Supertype(_supertype.clone()),
    );
    if let Some(leading) = leading {
        specifiers = leading.merge_specifiers(specifiers);
    }
    if let Some(trailing) = trailing {
        specifiers = specifiers.merge_specifiers(trailing.clone());
    }

    #[cfg(feature = "spanned_tree")]
    let span = {
        let mut span = _supertype.span();
        if let Some(leading) = leading {
            span = span.merge(&leading.span());
        }
        if let Some(trailing) = trailing {
            span = span.merge(&trailing.span());
        }
        span
    };

    ParserNode::SpecifiedCreature {
        creature: object::specified_object::SpecifiedCreature {
            kind: object::kind::CreatureKind::Creature {
                #[cfg(feature = "spanned_tree")]
                span: _supertype.span().empty_at_end(),
            },
            specifiers: Some(specifiers),
            #[cfg(feature = "spanned_tree")]
            span,
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<supertype>" on its own is a creature of that supertype, as in "tokens get +1/+1." */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::SpecifiedCreature { creature } => {
                Ok(creature_from_bare_supertype(None, specifier, None))
            }
        },
        /* "<supertype> <creature specifiers>", as in "tokens you control get +1/+1." */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
                ParserNode::CreatureSpecifiers { specifiers },
            ] => ParserNode::SpecifiedCreature { creature } => {
                Ok(creature_from_bare_supertype(None, specifier, Some(specifiers)))
            }
        },
        /* "<creature specifiers> <supertype>", as in "attacking tokens". */
        rule! {
            [
                ParserNode::CreatureSpecifiers { specifiers },
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::SpecifiedCreature { creature } => {
                Ok(creature_from_bare_supertype(Some(specifiers), specifier, None))
            }
        },
        /* "<creature specifiers> <supertype> <creature specifiers>", as in "attacking tokens you
         * control have deathtouch." */
        rule! {
            [
                ParserNode::CreatureSpecifiers { specifiers: leading },
                ParserNode::SupertypeSpecifier { specifier },
                ParserNode::CreatureSpecifiers { specifiers: trailing },
            ] => ParserNode::SpecifiedCreature { creature } => {
                Ok(creature_from_bare_supertype(Some(leading), specifier, Some(trailing)))
            }
        },
    ]
    .into_iter()
}
