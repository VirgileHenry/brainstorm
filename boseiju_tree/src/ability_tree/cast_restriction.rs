/// "cast this spell only `<restriction>`" — a restriction on when a spell may be
/// cast [CR 601.3e].
///
/// The sentence is the spell sibling of the "activate only ..." instruction an
/// activated ability carries
/// ([`crate::ability_tree::ability::activated::ActivationRestriction`]): it
/// names no effect at all, it restricts the casting of the spell printing it.
/// It is a [`crate::ability_tree::statement::Statement`] rather than a field of
/// the spell ability for the reason D-186 gives for the mana restriction: the
/// restriction is a whole sentence that the corpus writes after the effect
/// sentences ("destroy target creature. cast this spell only during combat."),
/// so as a statement it chains through the sentence joining
/// `rules/spell_ability.rs` already has.
///
/// The two shapes the corpus writes are independent, hence the two groups of
/// variants:
/// - a condition: "only if you control a snow land.", "only during your turn.",
///   which is the [`crate::ability_tree::conditional::Conditional`] every other
///   reader of a condition takes.
/// - a window in the turn: "only during combat.", "only during the declare
///   blockers step.", "only after combat." -- a
///   [`crate::ability_tree::time::StepOrPhase`] the cast has to fall inside or
///   after.
///
/// There is deliberately no "before" sibling of [`CastAfterStepOrPhase`]. Every
/// "before" wording in the corpus names something that is not a step or a phase
/// -- "before blockers are declared", "before attackers are declared", "before
/// the combat damage step", whose words lex as a damage kind rather than as a
/// step -- so there is nothing yet to build one from, and appending it later
/// moves no id.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cast restriction", label = "cast restriction")]
pub enum CastRestriction {
    Conditional(crate::ability_tree::conditional::Conditional),
    DuringStepOrPhase(CastDuringStepOrPhase),
    AfterStepOrPhase(CastAfterStepOrPhase),
}

impl Default for CastRestriction {
    fn default() -> Self {
        Self::Conditional(Default::default())
    }
}

/// "cast this spell only during combat.", "cast this spell only during the
/// declare blockers step." — the spell may be cast only while that step or
/// phase is the current one.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cast restriction", label = "only during")]
pub struct CastDuringStepOrPhase {
    pub step_or_phase: crate::ability_tree::time::StepOrPhase,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CastDuringStepOrPhase {
    fn default() -> Self {
        Self {
            step_or_phase: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// "cast this spell only after combat." — the spell may be cast only once that
/// step or phase of the turn is over, which is a different window from the one
/// [`CastDuringStepOrPhase`] names rather than another way of saying it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cast restriction", label = "only after")]
pub struct CastAfterStepOrPhase {
    pub step_or_phase: crate::ability_tree::time::StepOrPhase,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CastAfterStepOrPhase {
    fn default() -> Self {
        Self {
            step_or_phase: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
