mod additional_number;
mod any_number;
mod flat_number;
mod for_each_number;
mod game_state_count_number;
mod more_than_number;
mod or_more_number;
mod that_many_number;
mod up_to_number;
mod x_number;

pub mod game_state_number;
pub mod x_definition;

pub use additional_number::AdditionalNumber;
pub use any_number::AnyNumber;
pub use flat_number::FlatNumber;
pub use for_each_number::ForEachNumber;
pub use game_state_count_number::GameStateCountNumber;
pub use game_state_number::GameStateNumber;
pub use more_than_number::MoreThanNumber;
pub use or_more_number::OrMoreNumber;
pub use that_many_number::ThatManyNumber;
pub use up_to_number::UpToNumber;
pub use x_definition::XDefinition;
pub use x_number::XNumber;

use crate::Node;

/// A number.
///
/// A number can be as simple as a literal number (e.g. "1", "two", "4") or
/// a value that references some other objects (e.g. "ward X, where X is ...").
///
/// Number can also be "any number" where the player can choose whatever, or
/// a reference to a previosuly mentionned number in the ability.
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number", custom_display)]
pub enum Number {
    AnyNumber(AnyNumber),
    Flat(FlatNumber),
    /* An amount multiplied by a count read off the board: "+1/+1 for each Swamp you control". */
    ForEach(ForEachNumber),
    GameState(GameStateCountNumber),
    OrMore(OrMoreNumber),
    UpTo(UpToNumber),
    X(XNumber),
    /* appended last so that no existing variant id moves */
    MoreThan(MoreThanNumber),
    /* The amount an earlier clause of the same ability named: "draw that many cards". */
    ThatMany(ThatManyNumber),
    /* A count said relative to the one that would otherwise apply: "draw an additional card". */
    Additional(AdditionalNumber),
}

impl Number {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::AnyNumber(number) => number.display(out)?,
            Self::Flat(number) => number.display(out)?,
            Self::ForEach(number) => number.display(out)?,
            Self::GameState(number) => number.display(out)?,
            Self::OrMore(number) => number.display(out)?,
            Self::UpTo(number) => number.display(out)?,
            Self::X(number) => number.display(out)?,
            Self::MoreThan(number) => number.display(out)?,
            Self::ThatMany(number) => number.display(out)?,
            Self::Additional(number) => number.display(out)?,
        }
        Ok(())
    }
}

impl Default for Number {
    fn default() -> Self {
        Self::Flat(Default::default())
    }
}
