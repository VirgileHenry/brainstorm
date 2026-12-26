use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for choosing a characteristic: "choose a creature type", "choose a color",
/// "as this aura enters, choose a card name", "each player chooses a creature type".
///
/// The thing chosen is a kind of characteristic, not an object: a card that says
/// "choose a creature" names a creature reference and is an entirely different sentence.
/// What this deed records is the choice that the rest of the card then reads back as
/// "the chosen <characteristic>", which is why the child is the very same
/// [`crate::ability_tree::characteristic::Characteristic`] the reader is built from.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choose<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    /// Who makes the choice. Elided to "you" by the bare imperative "choose a color."
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub characteristic: crate::ability_tree::characteristic::Characteristic,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Choose<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Choose)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.characteristic as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "choose:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        self.characteristic.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "choose"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Choose<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Choose<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            characteristic: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type ChooseActive = Choose<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type ChoosePassive = Choose<crate::ability_tree::quantifier::PassiveQuantifier>;
