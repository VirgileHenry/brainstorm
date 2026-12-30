mod card_exists;
mod card_is_in_zone;
mod card_is_of_kind;
mod creature_has_state;
mod event_happens;
mod event_occured;
mod object_is_of_kind;
mod permanent_had_counters;
mod permanent_has_counters;
mod permanent_has_state;
mod player_controls_permanent;
mod player_had_event_occur;
mod player_has_cards;
mod player_has_designation;
mod player_has_life;
mod player_has_players;
mod stack_object_has_state;
mod this_is_your_turn;

pub use card_exists::ConditionCardExists;
pub use card_is_in_zone::ConditionCardIsInZone;
pub use card_is_of_kind::ConditionCardIsOfKind;
pub use creature_has_state::ConditionCreatureHasState;
pub use event_happens::ConditionEventHappens;
pub use event_occured::ConditionEventOccured;
pub use object_is_of_kind::ConditionCreatureMatchSpecifier;
pub use permanent_had_counters::ConditionCounterKind;
pub use permanent_had_counters::ConditionPermanentHadCounters;
pub use permanent_has_counters::ConditionPermanentHasCounters;
pub use permanent_has_state::ConditionPermanentHasState;
pub use player_controls_permanent::ConditionPlayerControlsPermanent;
pub use player_had_event_occur::ConditionPlayerHadEventOccur;
pub use player_has_cards::ConditionPlayerHasCards;
pub use player_has_designation::ConditionPlayerHasDesignation;
pub use player_has_life::ConditionPlayerHasLife;
pub use player_has_players::ConditionPlayerHasPlayers;
pub use stack_object_has_state::ConditionStackObjectHasState;
pub use this_is_your_turn::ConditionThisIsYourTurn;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A conditional clause allows ability to only trigger or happen when some other
/// conditions are met.
///
/// There are two kind of contional, an "if" that requires that a condition is met,
/// and an "unless" that requires that the condition has not been met.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "conditional", label = "conditional:")]
pub enum Conditional {
    If(ConditionalIf),
    Unless(ConditionalUnless),
}

impl Default for Conditional {
    fn default() -> Self {
        Self::If(Default::default())
    }
}

/// "If" variant of the [`Conditional`].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ConditionalIf {
    pub condition: Condition,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ConditionalIf {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionalIf
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.condition as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "if:")?;
        out.push_final_branch()?;
        self.condition.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "if condition"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionalIf {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// "Unless" variant of the [`Conditional`].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ConditionalUnless {
    pub condition: Condition,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ConditionalUnless {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionalUnless
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.condition as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "unless:")?;
        out.push_final_branch()?;
        self.condition.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "unless condition"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionalUnless {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// A condition regroups what can be used as conditions for conditinals.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "condition:")]
pub enum Condition {
    CreatureHasState(ConditionCreatureHasState),
    EventHappens(ConditionEventHappens),
    EventOccured(ConditionEventOccured),
    ObjectMatchSpecifiers(ConditionCreatureMatchSpecifier),
    PermanentHasState(ConditionPermanentHasState),
    PlayerControlsObject(ConditionPlayerControlsPermanent),
    StackObjectHasState(ConditionStackObjectHasState),
    ThisIsYourTurn(ConditionThisIsYourTurn),
    /* appended last so that no existing variant id moves */
    PermanentHasCounters(ConditionPermanentHasCounters),
    CardIsOfKind(ConditionCardIsOfKind),
    /* The two counts a player is said to "have": the cards somewhere and the life total. */
    PlayerHasCards(ConditionPlayerHasCards),
    PlayerHasLife(ConditionPlayerHasLife),
    /* The existential "there is <card>", which names no player at all. */
    CardExists(ConditionCardExists),
    /* The copular "<card> is in <zone>", which takes a card the text already has in hand and
     * asks where it is. */
    CardIsInZone(ConditionCardIsInZone),
    /* "if it had counters on it", the past tense of `PermanentHasCounters`, which a condition
     * node cannot say with the same variant because it carries no tense. */
    PermanentHadCounters(ConditionPermanentHadCounters),
    /* "if you had a land enter the battlefield under your control this turn", the causative
     * frame `EventOccured` has no subject for. */
    PlayerHadEventOccur(ConditionPlayerHadEventOccur),
    /* "unless you have two or more opponents", the third count a player is said to "have": not
     * cards and not life, but the other players the game holds. */
    PlayerHasPlayers(ConditionPlayerHasPlayers),
    /* "as long as you have the city's blessing", "unless you have max speed" -- the one thing a
     * player is said to "have" that is not a count of anything, but a marker they either have or
     * do not. */
    PlayerHasDesignation(ConditionPlayerHasDesignation),
}

impl Default for Condition {
    fn default() -> Self {
        Self::ThisIsYourTurn(Default::default())
    }
}
