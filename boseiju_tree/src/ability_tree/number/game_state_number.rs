mod extreme_characteristic_among;
mod extremum;
mod number_of_active_cards;
mod number_of_active_permanents;
mod number_of_active_players;
mod number_of_cards;
mod number_of_counters;
mod number_of_permanents;
mod object_characteristic_kind;
mod object_characteristic_value;
mod player_characteristic_kind;
mod player_characteristic_value;

pub use extreme_characteristic_among::ExtremeCharacteristicAmong;
pub use extremum::Extremum;
pub use number_of_active_cards::NumberOfActiveCards;
pub use number_of_active_permanents::NumberOfActivePermanents;
pub use number_of_active_players::NumberOfActivePlayers;
pub use number_of_cards::NumberOfCards;
pub use number_of_counters::NumberOfCounters;
pub use number_of_permanents::NumberOfPermanents;
pub use object_characteristic_kind::ObjectCharacteristicKind;
pub use object_characteristic_value::ObjectCharacteristicValue;
pub use player_characteristic_kind::PlayerCharacteristicKind;
pub use player_characteristic_value::PlayerCharacteristicValue;

/// A number derived from the current state of the game.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number", label = "game state number")]
pub enum GameStateNumber {
    NumberOfPermanents(NumberOfPermanents),
    NumberOfActivePermanents(NumberOfActivePermanents),
    /* "the number of cards in your hand" counts cards in a zone the same way the two above count
     * permanents on the battlefield; a card is not a permanent [CR 110.1], so it needs its own
     * reference rather than reusing one of theirs. */
    NumberOfCards(NumberOfCards),
    /* The counters on one object are counted off the board exactly as matching permanents are. */
    NumberOfCounters(NumberOfCounters),
    /* "its power" is read off the board at resolution exactly as "the number of creatures you
     * control" is; the two differ only in whether they count matches or read one object. */
    ObjectCharacteristic(ObjectCharacteristicValue),
    /* The actively quantified sibling of `NumberOfCards`, appended last so that no existing
     * variant id moves: "for each creature card in your graveyard" counts a reference that
     * brought its own "each", exactly as `NumberOfActivePermanents` does beside
     * `NumberOfPermanents`. */
    NumberOfActiveCards(NumberOfActiveCards),
    /* The player sibling of the two actively quantified counts above, appended last so that no
     * existing variant id moves: "you gain 1 life for each opponent" counts players, which are
     * neither permanents nor cards [CR 109.1]. */
    NumberOfActivePlayers(NumberOfActivePlayers),
    /* "the greatest power among creatures you control" reads one characteristic off every object
     * matching a reference and keeps the extreme, which neither the counting siblings nor the
     * one-object `ObjectCharacteristic` can say. Appended last so that no existing variant id
     * moves. See `D-236`. */
    ExtremeCharacteristicAmong(ExtremeCharacteristicAmong),
    /* "your life total", "that player's speed" -- a numeric property of a player, which is not an
     * object [CR 109.1] and so cannot go through `ObjectCharacteristic`. Appended last so that no
     * existing variant id moves. See `D-237`. */
    PlayerCharacteristic(PlayerCharacteristicValue),
}

impl Default for GameStateNumber {
    fn default() -> Self {
        Self::NumberOfPermanents(Default::default())
    }
}
