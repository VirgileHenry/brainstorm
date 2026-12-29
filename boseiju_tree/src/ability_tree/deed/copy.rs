use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for copying a spell.
///
/// Modelled on [`crate::ability_tree::deed::counter::Counter`], which is the
/// closest deed in shape: a player copies a spell on the stack, the player
/// being implicit "you" for the imperative wording ("copy target instant or
/// sorcery spell") and explicit for the "<player> copies ..." wording.
///
/// Unlike "counter", "copy" and "copies" are a tensed
/// `boseiju_lexer::intermediate::PlayerAction::Copy`, so the rules match on the
/// tense as well as on the shape.
///
/// This is only the deed. "you may choose new targets for the copy.", the
/// sentence that follows it on most cards, is a statement of its own and is not
/// part of this node.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub spell: CopiedSpell,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for Copy<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Copy)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.spell as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "copy:")?;
        out.push_inter_branch()?;
        write!(out, "player")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "copied:")?;
        out.push_final_branch()?;
        self.spell.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "copy"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Copy<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Copy<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            spell: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// What a [`Copy`] deed copies.
///
/// Its own node for the reason
/// [`crate::ability_tree::deed::counter::CounteredSpell`] is one: the
/// quantifier family of the copied spell does not follow from who copies.
/// - an active spell: the imperative either targets or points back at a spell
///   the ability already named, as in "copy target instant or sorcery spell"
///   and "when you cast this spell, copy it".
/// - a passive spell: a trigger condition over the same deed names a bare one,
///   as in "whenever you copy a spell".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "copied spell", custom_display)]
pub enum CopiedSpell {
    ActiveSpell(crate::ability_tree::object::ActiveSpell),
    PassiveSpell(crate::ability_tree::object::PassiveSpell),
}

impl CopiedSpell {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::ActiveSpell(child) => child.display(out)?,
            Self::PassiveSpell(child) => child.display(out)?,
        }
        Ok(())
    }
}

impl Default for CopiedSpell {
    fn default() -> Self {
        Self::ActiveSpell(Default::default())
    }
}

pub type CopyActive = Copy<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type CopyPassive = Copy<crate::ability_tree::quantifier::PassiveQuantifier>;
