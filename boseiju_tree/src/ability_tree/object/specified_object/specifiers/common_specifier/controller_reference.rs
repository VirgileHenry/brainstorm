/// The player named as controlling an object, in either quantifier family.
///
/// A controller is *described*, never acted upon -- D-002 made the same call for
/// `ConditionPlayerControlsPermanent` -- but the corpus writes it both ways and
/// the two mean different things:
///
/// - "destroy target creature **an opponent** controls" — 960 printings. "an"
///   is indefinite: some opponent, chosen on resolution, not targeted.
/// - "gain control of target creature **target player** controls" — 71
///   printings for "target player", 46 for "target opponent". Here the
///   controller *is* targeted, which is a real rules difference: it can be
///   responded to, and hexproof applies.
///
/// `PlayerReference<Q>` is already generic over the quantifier, so both forms
/// exist as types; what was missing was somewhere to put either one. Making
/// `ControlSpecifier` generic instead would have forced the parameter through
/// all seven per-type specifier enums, `Specifiers<T>`, and every `SpecifiedX`
/// above them -- P-003 said as much. This holds the choice at the one node that
/// has it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "player", label = "controller:")]
pub enum ControllerReference {
    /// "target player controls", "target opponent controls".
    Active(crate::ability_tree::player::ActivePlayerReference),
    /// "an opponent controls", "a player controls".
    Passive(crate::ability_tree::player::PassivePlayerReference),
}

impl Default for ControllerReference {
    fn default() -> Self {
        Self::Active(Default::default())
    }
}
