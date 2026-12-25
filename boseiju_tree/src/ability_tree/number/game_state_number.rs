mod number_of_active_permanents;
mod number_of_counters;
mod number_of_permanents;
mod object_characteristic_kind;
mod object_characteristic_value;

pub use number_of_active_permanents::NumberOfActivePermanents;
pub use number_of_counters::NumberOfCounters;
pub use number_of_permanents::NumberOfPermanents;
pub use object_characteristic_kind::ObjectCharacteristicKind;
pub use object_characteristic_value::ObjectCharacteristicValue;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A number derived from the current state of the game.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameStateNumber {
    NumberOfPermanents(NumberOfPermanents),
    NumberOfActivePermanents(NumberOfActivePermanents),
    /* The counters on one object are counted off the board exactly as matching permanents are. */
    NumberOfCounters(NumberOfCounters),
    /* "its power" is read off the board at resolution exactly as "the number of creatures you
     * control" is; the two differ only in whether they count matches or read one object. */
    ObjectCharacteristic(ObjectCharacteristicValue),
}

impl Node for GameStateNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::GameStateNumber
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::NumberOfPermanents(child) => children.push(child as &dyn Node),
            Self::NumberOfActivePermanents(child) => children.push(child as &dyn Node),
            Self::NumberOfCounters(child) => children.push(child as &dyn Node),
            Self::ObjectCharacteristic(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "game state number")?;
        out.push_final_branch()?;
        match self {
            Self::NumberOfPermanents(child) => child.display(out)?,
            Self::NumberOfActivePermanents(child) => child.display(out)?,
            Self::NumberOfCounters(child) => child.display(out)?,
            Self::ObjectCharacteristic(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "number"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for GameStateNumber {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::NumberOfPermanents(child) => child.span(),
            Self::NumberOfActivePermanents(child) => child.span(),
            Self::NumberOfCounters(child) => child.span(),
            Self::ObjectCharacteristic(child) => child.span(),
        }
    }
}

impl Default for GameStateNumber {
    fn default() -> Self {
        Self::NumberOfPermanents(Default::default())
    }
}
