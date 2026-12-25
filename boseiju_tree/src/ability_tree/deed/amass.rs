use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed to amass, that is to put that many +1/+1 counters on an Army the player controls, first
/// creating a 0/0 black Army creature token of that creature type if they control none
/// [CR 701.44].
///
/// It is [`crate::ability_tree::deed::scry::Scry`] plus the creature type the Army takes: every
/// printing in the corpus spells the type out ("amass Orcs 2", "amass Zombies X"), because the
/// type is what the token gets and what an existing Army keeps, so it is a child and not an
/// afterthought.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amass<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub army_type: boseiju_lexer::terminal::CreatureSubtype,
    pub amount: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Amass<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Amass)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.army_type as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "amass:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "army type:")?;
        out.push_final_branch()?;
        self.army_type.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "amass"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Amass<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Amass<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            army_type: Default::default(),
            amount: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type AmassActive = Amass<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type AmassPassive = Amass<crate::ability_tree::quantifier::PassiveQuantifier>;
