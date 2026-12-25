//! "<player> controls" needs a controller, in either quantifier family.
//!
//! "an opponent controls" is 960 printings and "a player controls" 14, both
//! passive; "target player controls" is 71 and "target opponent controls" 46,
//! both active. Before `ControllerReference` the controller slot was an
//! `ActivePlayerReference`, so the parser predicted only `QuantifierActive`
//! there and "destroy target creature an opponent controls." died on
//! `Opponent` -- the parser wanting "target" where the card wrote "an".
//!
//! These two rules are the only way to build one, and nothing else consumes it,
//! so lifting a player reference here does not give player references a new
//! meaning anywhere else in the grammar.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_tree::ability_tree::object::specified_object::ControllerReference;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "target player", "target opponent": the controller is itself targeted */
        rule! {
            [ParserNode::PlayerActive { player }] => ParserNode::ControllerReference { controller } => {
                Ok(ParserNode::ControllerReference {
                    controller: ControllerReference::Active(player.clone()),
                })
            }
        },
        /* "an opponent", "a player": indefinite, chosen on resolution */
        rule! {
            [ParserNode::PlayerPassive { player }] => ParserNode::ControllerReference { controller } => {
                Ok(ParserNode::ControllerReference {
                    controller: ControllerReference::Passive(player.clone()),
                })
            }
        },
    ]
    .into_iter()
}
