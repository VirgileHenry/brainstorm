mod any_owner_zone;
mod anywhere;
mod exile;
mod implicit_owner_zone;
mod origin_zone;
mod owned_zone;
mod position_in_zone;
mod the_battlefield;

pub use any_owner_zone::AnyOwnerZone;
pub use anywhere::Anywhere;
pub use exile::Exile;
pub use implicit_owner_zone::ImplicitOwnerZone;
pub use origin_zone::OriginZone;
pub use owned_zone::OwnedZone;
pub use position_in_zone::PositionInZone;
pub use position_in_zone::ZonePositionKind;
pub use the_battlefield::TheBattlefield;

use crate::Node;

/// Reference to a "zone", which are the various places of the game.
///
/// Some references are to zone that are common to all players: exile, the battlefield, etc.
/// Otherwise, there are "owned zones" such as the players hand, libraries, etc.
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "zone reference type", custom_display)]
pub enum ZoneReference {
    Anywhere(Anywhere),
    Exile(Exile),
    OwnedZone(OwnedZone),
    TheBattlefield(TheBattlefield),
    /* appended last so that no existing zone reference id moves */
    AnyOwnerZone(AnyOwnerZone),
    /* The other way of not naming an owner: "cards in hand", whose owner the clause around it
     * supplies. */
    ImplicitOwnerZone(ImplicitOwnerZone),
    /* One end of an ordered zone, which goes where a zone goes: "the bottom of its owner's
     * library". */
    PositionInZone(PositionInZone),
    /* The zone a move takes an object out of, said as the zone it goes back to: "put them back
     * in any order". */
    OriginZone(OriginZone),
}

impl ZoneReference {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::Anywhere(owned) => owned.display(out),
            Self::Exile(owned) => owned.display(out),
            Self::OwnedZone(owned) => owned.display(out),
            Self::TheBattlefield(owned) => owned.display(out),
            Self::AnyOwnerZone(owned) => owned.display(out),
            Self::ImplicitOwnerZone(owned) => owned.display(out),
            Self::PositionInZone(owned) => owned.display(out),
            Self::OriginZone(owned) => owned.display(out),
        }
    }
}

impl Default for ZoneReference {
    fn default() -> Self {
        Self::Anywhere(Default::default())
    }
}
