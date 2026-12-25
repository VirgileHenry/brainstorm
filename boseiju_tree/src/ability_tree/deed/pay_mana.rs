use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed to pay mana.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayMana {
    /// The player who pays, when the text names one.
    ///
    /// This is [`None`] in cost position ("{2}, {T}: ...", "equip {3}", "ward {1}"),
    /// where the payer is whoever pays the cost and is never written down. It is
    /// [`Some`] where the payment is an event the text spells a subject for, as in
    /// "unless you pay {1}" or "unless an opponent pays {2}".
    ///
    /// Like [`super::etb::EntersTheBattlefield::permanent`], this can only ever be a
    /// passive reference: a payer is always written as a bare noun phrase, never as a
    /// targeted or counted one.
    pub player: Option<crate::ability_tree::player::PassivePlayerReference>,
    pub amount: crate::ability_tree::mana_cost::ManaCost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for PayMana {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::PayMana)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self.player.as_ref() {
            Some(player) => children.push(player as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children.push(&self.amount as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "pay mana:")?;
        out.push_inter_branch()?;
        match self.player.as_ref() {
            Some(player) => {
                write!(out, "player:")?;
                out.push_final_branch()?;
                player.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "player: none")?,
        }
        out.next_final_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "pay mana imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PayMana {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for PayMana {
    fn default() -> Self {
        Self {
            player: None,
            amount: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
