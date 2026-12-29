/// A condition that is met when a given player saw a given event happen in a given timeframe.
///
/// The causative frame oracle text writes the landfall family in: "if you had a land enter the
/// battlefield under your control this turn" (Mysteries of the Deep, Akoum Hellhound and the rest
/// of the landfall cycle), "if an opponent had an artifact enter the battlefield under their
/// control this turn" (the Kaladesh evoke cycle), "activate only if you had a creature enter the
/// battlefield under your control this turn" (Zhalfirin Decoy).
///
/// Kept apart from [`super::ConditionEventOccured`], which is the same question asked without a
/// subject -- "if a creature died this turn". The player is not a participant in the event here;
/// it is who the sentence is about, and it is the only thing that says whose permanents the
/// anaphoric "under their control" means. Folding the two together would either drop that player
/// or leave `ConditionEventOccured` with a subject its own wordings never name.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "player had event occur")]
#[derive(Default)]
pub struct ConditionPlayerHadEventOccur {
    pub player: crate::ability_tree::player::ActivePlayerReference,
    pub event: crate::ability_tree::event::Event,
    pub timeframe: boseiju_lexer::terminal::BackwardDuration,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
