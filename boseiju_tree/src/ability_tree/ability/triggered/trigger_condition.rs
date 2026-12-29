use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Condition for a trigger ability.
///
/// This is always an event, and can optionnaly have conditions for the event to happen.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct TriggerCondition {
    pub kind: TriggerConditionKind,
    pub condition: Option<crate::ability_tree::conditional::Conditional>,
    /// Which occurrence of the event the ability answers, when the text limits
    /// it: "whenever you gain life **for the first time each turn**". Appended
    /// last so that no existing child index moves; `None` is the unlimited
    /// "whenever you gain life" every rule before this one built.
    pub frequency: Option<super::TriggerFrequency>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TriggerCondition {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TriggerCondition
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.kind as &dyn Node);
        match self.condition.as_ref() {
            Some(condition) => children.push(condition as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        match self.frequency.as_ref() {
            Some(frequency) => children.push(frequency as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "trigger condition:")?;
        out.push_inter_branch()?;
        self.kind.display(out)?;
        out.next_inter_branch()?;
        match self.condition.as_ref() {
            Some(condition) => condition.display(out)?,
            None => write!(out, "condition: none")?,
        }
        out.next_final_branch()?;
        match self.frequency.as_ref() {
            Some(frequency) => frequency.display(out)?,
            None => write!(out, "trigger frequency: none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "trigger condition"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TriggerCondition {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// Kind of trigger condition
///
/// This is always an event, and can optionnaly have conditions for the event to happen.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "trigger condition", label = "trigger condition kind:")]
pub enum TriggerConditionKind {
    Event(crate::ability_tree::event::Event),
    /// Triggered ability that triggers at a given instant.
    /// The instant has to be a recurrent instant I think ?
    /// Maybe some cards will prove me wrong here
    AtInstant(crate::ability_tree::time::RecurrentInstant),
    /* appended last so that no existing variant id moves */
    /// State triggered ability (CR 603.8): the trigger watches a *state* of the
    /// game rather than an event.
    ///
    /// "When you control no artifacts, sacrifice this creature." does not wait for
    /// a thing to happen; it fires as soon as the condition is true, and does not
    /// fire again until the condition has been false in between. That is a
    /// genuinely different thing from an [`Event`](crate::ability_tree::event::Event),
    /// which is why it is its own variant instead of being squeezed into
    /// [`TriggerConditionKind::Event`].
    State(crate::ability_tree::conditional::Condition),
    /// Two or more trigger conditions printed as one ability: "when this enchantment enters and
    /// whenever you expend 4, put a stash counter on it.", "at the beginning of your upkeep and
    /// whenever you cast a black spell, put a charge counter on this artifact."
    ///
    /// Each of them triggers the ability on its own, so the "and" of the text is a disjunction of
    /// *occasions* -- which is the reading
    /// [`OneAmong`](crate::ability_tree::object::OneAmong) already carries for the event
    /// disjunction of "whenever this creature enters or attacks". The alternatives are whole
    /// trigger conditions rather than bare events, because each brings its own opening word and
    /// its own subject, and may bring its own "if" clause.
    OneAmong(crate::ability_tree::object::OneAmong<TriggerCondition>),
}

impl Default for TriggerConditionKind {
    fn default() -> Self {
        Self::Event(Default::default())
    }
}
