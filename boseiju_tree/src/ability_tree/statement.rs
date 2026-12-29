use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::imperative_list::ImperativeList;

/// Fixme: doc
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "statement", custom_display)]
pub enum Statement {
    Imperatives(ImperativeList),
    May(MayAbility),
    ConditionalImperative(ConditionalImperative),
    ReflexiveTrigger(ReflexiveTrigger),
    /// "spend this mana only to cast a creature spell." — a restriction on mana the text added
    /// in an earlier sentence. Appended last so that no existing statement id moves.
    ManaRestriction(crate::ability_tree::mana_restriction::ManaSpendRestriction),
    /// "cast this spell only during combat." — a restriction on when the spell printing it may
    /// be cast, which is a sentence of its own in the same way the mana restriction above is.
    /// Appended last so that no existing statement id moves.
    CastRestriction(crate::ability_tree::cast_restriction::CastRestriction),
}

impl Statement {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "statement:")?;
        out.push_final_branch()?;
        match self {
            Statement::Imperatives(imp) => imp.display(out)?,
            Statement::May(may) => may.display(out)?,
            Statement::ConditionalImperative(may) => may.display(out)?,
            Statement::ReflexiveTrigger(reflexive) => reflexive.display(out)?,
            Statement::ManaRestriction(restriction) => restriction.display(out)?,
            Statement::CastRestriction(restriction) => restriction.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }
}

impl Default for Statement {
    fn default() -> Self {
        Self::Imperatives(Default::default())
    }
}

/// Fixme: own file
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MayAbility {
    pub player: crate::ability_tree::player::ActivePlayerReference,
    pub action: crate::ability_tree::imperative_list::ImperativeList,
    pub if_it_is_done: Option<Box<Statement>>,
    pub if_not_done: Option<Box<Statement>>,
    /// The condition the offer is gated on: "if it's a land card, you may reveal it and put it
    /// into your hand." Appended last so that no existing child index moves; `None` is the
    /// unconditional "you may draw a card." every rule before this one built.
    pub condition: Option<crate::ability_tree::conditional::Conditional>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for MayAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::MayAbility
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        use crate::dummy_terminal::TreeNodeDummyTerminal;

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.action as &dyn Node);
        match self.if_it_is_done.as_ref() {
            Some(child) => children.push(child.as_ref() as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        match self.if_not_done.as_ref() {
            Some(child) => children.push(child.as_ref() as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        match self.condition.as_ref() {
            Some(child) => children.push(child as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "may ability")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        self.player.display(out)?;
        out.next_inter_branch()?;
        write!(out, "may:")?;
        self.action.display(out)?;
        out.next_inter_branch()?;
        write!(out, "if it is done:")?;
        match self.if_it_is_done.as_ref() {
            Some(action) => action.display(out)?,
            None => write!(out, "none")?,
        }
        out.next_inter_branch()?;
        write!(out, "if it is not done:")?;
        match self.if_not_done.as_ref() {
            Some(action) => action.display(out)?,
            None => write!(out, "none")?,
        }
        out.next_final_branch()?;
        write!(out, "only if:")?;
        match self.condition.as_ref() {
            Some(condition) => condition.display(out)?,
            None => write!(out, "none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "may ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for MayAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for MayAbility {
    fn default() -> Self {
        Self {
            player: Default::default(),
            action: Default::default(),
            if_it_is_done: None,
            if_not_done: None,
            condition: None,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// "<action>. When you do, <effect>" — a reflexive triggered ability [CR 603.11].
///
/// The stack-using sibling of [`MayAbility::if_it_is_done`]. "you may pay {1}. if you do, draw a
/// card." resolves as one event: the payment and the draw happen together, as part of the same
/// resolution. "you may pay {1}. when you do, draw a card." does not — paying triggers a *new*
/// ability that goes on the stack, can be responded to, and may have its own targets, which is
/// why the corpus writes "when you do, tap target creature." and never "if you do, tap target
/// creature.". So the two readings are different nodes rather than two fields of one.
///
/// Both halves are plain statements and the actor is not stored: the player who may act is named
/// by `action` ("you may pay {1}", "target player sacrifices a creature"), and "you"/"they" in
/// the trigger only points back at them.
///
/// Fixme: own file
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "reflexive trigger")]
pub struct ReflexiveTrigger {
    pub action: Box<Statement>,
    #[node(label = "when it is done")]
    pub effect: Box<Statement>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ReflexiveTrigger {
    fn default() -> Self {
        Self {
            action: Default::default(),
            effect: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// Replacable imperatives are a list of imperatives that can be replaced by another
/// list if some condition is met.
///
/// They always take the form: "do X. if Y, do Z instead".
///
/// Fixme: own file
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionalImperative {
    pub condition: crate::ability_tree::conditional::Conditional,
    pub condition_met_clause: crate::ability_tree::imperative_list::ImperativeList,
    pub cond_not_met_clause: Option<crate::ability_tree::imperative_list::ImperativeList>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ConditionalImperative {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ReplacableImperatives
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.condition as &dyn Node);
        children.push(&self.condition_met_clause as &dyn Node);
        match self.cond_not_met_clause.as_ref() {
            Some(child) => children.push(child as &dyn Node),
            None => {
                let dummy_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(dummy_node as &dyn Node)
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "conditional imperative")?;
        out.push_inter_branch()?;
        write!(out, "condition:")?;
        out.push_final_branch()?;
        self.condition.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "if condition met imperative:")?;
        out.push_final_branch()?;
        self.condition_met_clause.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "if condition not met imperative:")?;
        out.push_final_branch()?;
        match self.cond_not_met_clause.as_ref() {
            Some(child) => child.display(out)?,
            None => write!(out, "none")?,
        }
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "conditional imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionalImperative {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ConditionalImperative {
    fn default() -> Self {
        Self {
            condition_met_clause: Default::default(),
            condition: Default::default(),
            cond_not_met_clause: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
