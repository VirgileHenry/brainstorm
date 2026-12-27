/// A continuous effect *requiring* a creature to take an action, the positive
/// twin of [`super::CreatureCantDoAction`].
///
/// "This creature attacks each combat if able." and "Target creature blocks
/// this turn if able." are requirements in the sense of CR 509.1a/508.1a: they
/// change nothing about the creature, they constrain what the game lets its
/// controller declare, which is why this is a rule modification and not an
/// object modification.
///
/// It holds a [`CreatureAction`](crate::ability_tree::action::CreatureAction),
/// the same child `CreatureCantDoAction` holds, because the subject and the
/// verb of the requirement are the subject and the verb of the prohibition:
/// "this creature attacks" and "this creature can't attack" differ only in the
/// modality. The participants of a `CreatureAction` are passive creatures,
/// which is what every wording in the family wants -- "this creature", "all
/// creatures", "creatures you control", "enchanted creature". The
/// active-subject sibling ("target creature attacks this turn if able") is the
/// gap `DeedCantHappenEffect` fills on the prohibition side and has no
/// requirement node yet.
///
/// `duration` is how long the requirement stands. The corpus writes it two ways
/// and they are not the same thing: "each combat" names no end, so the
/// requirement lasts as long as whatever generated it -- the duration is
/// `Forever`, written back on the span of "each combat" the way
/// `rules/player_action/generate_continuous_effect.rs` writes it back for an
/// effect whose text names no end -- while "this turn" bounds it to the rest of
/// the turn. Nothing else sits between the verb and "if able", so the duration
/// cannot be read off the clause the way it is for "can't attack this turn",
/// where it follows the whole effect; hence a child rather than an outer node.
///
/// "if able" itself is not recorded. Every requirement in the corpus is
/// qualified by it, and a requirement that cannot be met is simply ignored
/// (CR 509.1a), so it states the rules rather than restricting the effect.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "creature must do action:")]
pub struct CreatureMustDoAction {
    #[node(label = "action")]
    pub action: crate::ability_tree::action::CreatureAction,
    #[node(label = "for duration")]
    pub duration: boseiju_lexer::terminal::ForwardDuration,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CreatureMustDoAction {
    fn default() -> Self {
        Self {
            action: Default::default(),
            duration: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
