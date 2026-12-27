use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Modification of the cost of objects.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostModificationEffect {
    pub applies_to: crate::ability_tree::object::PassiveSpell,
    pub modification: CostModification,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for CostModificationEffect {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CostModificationEffect
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.applies_to as &dyn Node);
        children.push(&self.modification as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "cost modification effect:")?;
        out.push_inter_branch()?;
        write!(out, "applies to:")?;
        out.push_final_branch()?;
        self.applies_to.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        self.modification.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost modification effect"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostModificationEffect {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CostModificationEffect {
    fn default() -> Self {
        Self {
            applies_to: Default::default(),
            modification: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// Modification of a cost.
/// Either an additional cost, a reduction cost or a "set to" cost.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cost modification", label = "cost modification effect:")]
pub enum CostModification {
    More(CostModificationCostMore),
    Less(CostModificationCostLess),
    Set(CostModificationCostSet),
    /* Appended last so that no already-exported node kind id moves. */
    /// An additional, non-mana cost: "as an additional cost to cast this spell, discard a card."
    AdditionalCost(CostModificationAdditionalCost),
    /// The same cost, offered rather than demanded: "as an additional cost to cast this spell,
    /// you may sacrifice any number of creatures."
    OptionalAdditionalCost(CostModificationOptionalAdditionalCost),
}

impl Default for CostModification {
    fn default() -> Self {
        Self::Less(Default::default())
    }
}

/// An "additionnal cost" cost modification.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostModificationCostMore {
    pub more: crate::ability_tree::mana_cost::ManaCost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CostModificationCostMore {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CostModificationCostMore
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.more as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "cost ")?;
        self.more.display(out)?;
        write!(out, " more to cast")?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost modification: cost more"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostModificationCostMore {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CostModificationCostMore {
    fn default() -> Self {
        Self {
            more: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// A "cost less" cost modification.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostModificationCostLess {
    pub less: crate::ability_tree::mana_cost::ManaCost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CostModificationCostLess {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CostModificationCostLess
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.less as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "cost ")?;
        self.less.display(out)?;
        write!(out, " less to cast")?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost modification: cost less"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostModificationCostLess {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CostModificationCostLess {
    fn default() -> Self {
        Self {
            less: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// An additional cost that is not a mana cost.
///
/// "As an additional cost to cast this spell, discard a card." [CR 601.2b]
/// The additional cost is any cost a player can be asked to pay, so it is the
/// same [`crate::ability_tree::cost::Cost`] an activated ability carries.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostModificationAdditionalCost {
    pub additional: crate::ability_tree::cost::Cost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CostModificationAdditionalCost {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CostModificationAdditionalCost
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.additional as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "additional cost:")?;
        out.push_final_branch()?;
        self.additional.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost modification: additional cost"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostModificationAdditionalCost {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CostModificationAdditionalCost {
    fn default() -> Self {
        Self {
            additional: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// An additional cost the caster may pay but does not have to [CR 601.2b].
///
/// "As an additional cost to cast this spell, you may sacrifice any number of creatures." The
/// corpus writes the optional form 91 times against 267 for the mandatory one, and the two differ
/// only by "you may" — but the difference decides whether the spell is castable at all when the
/// cost cannot be paid, so it is a separate variant rather than a flag the renderer has to read
/// out of a span.
///
/// Who may pay is not a child: an additional cost is always paid by the player casting the spell
/// [CR 601.2h], and "you" in this wording names them rather than choosing them, exactly as the
/// mandatory form names nobody at all.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cost modification: optional additional cost", label = "optional additional cost")]
pub struct CostModificationOptionalAdditionalCost {
    pub additional: crate::ability_tree::cost::Cost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CostModificationOptionalAdditionalCost {
    fn default() -> Self {
        Self {
            additional: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// A "cost set to" cost modification.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostModificationCostSet {
    pub set: crate::ability_tree::mana_cost::ManaCost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CostModificationCostSet {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CostModificationCostSet
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.set as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "cost ")?;
        self.set.display(out)?;
        write!(out, " to cast")?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost modification: set cost to"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostModificationCostSet {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CostModificationCostSet {
    fn default() -> Self {
        Self {
            set: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
