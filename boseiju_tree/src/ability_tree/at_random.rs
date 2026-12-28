use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Something whose choice is made by chance rather than by a player: "discard a card at
/// random", "choose an opponent at random", "return a creature card at random".
///
/// "At random" is an adverbial on the whole clause, not a property of the object the clause
/// names. *Which* choice chance makes depends on the verb -- which card leaves the hand for
/// `discard`, which player is picked for `choose`, which card comes back for a return -- so
/// there is nothing left to record beyond "this performance was random", and recording it as a
/// wrapper is what lets one shape serve every verb.
///
/// It is generic over what it wraps for the reason [`crate::ability_tree::object::OneAmong`]
/// is: the tail is written the same way after an imperative and after a trigger condition, and
/// those are two unrelated node families.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtRandom<T: Node> {
    pub inner: Box<T>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<T: Node> Node for AtRandom<T> {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::AtRandom
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.inner.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "at random:")?;
        out.push_final_branch()?;
        self.inner.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "at random"
    }
}

#[cfg(feature = "spanned_tree")]
impl<T: Node> boseiju_span::Spanned for AtRandom<T> {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
