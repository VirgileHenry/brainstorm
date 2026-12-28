use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The number of players matching an actively quantified player reference.
///
/// The player sibling of [`super::NumberOfActivePermanents`] and
/// [`super::NumberOfActiveCards`]: "you gain 1 life for each opponent", "create
/// a treasure token for each opponent other than defending player". A player is
/// neither a permanent nor a card [CR 109.1], so the reference it counts is a
/// [`crate::ability_tree::player::ActivePlayerReference`] and none of the
/// existing counts can hold it.
///
/// As with those two, the "each" of "for each" lexes as the active
/// [`crate::ability_tree::quantifier::All`] and belongs to the player
/// reference, not to the count.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberOfActivePlayers {
    pub player: crate::ability_tree::player::ActivePlayerReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumberOfActivePlayers {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberOfActivePlayers
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "number of players:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "number of players"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumberOfActivePlayers {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NumberOfActivePlayers {
    fn default() -> Self {
        Self {
            player: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
