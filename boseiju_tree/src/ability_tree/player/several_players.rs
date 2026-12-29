use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

use crate::ability_tree::player::PlayerReference;

/// Two or more players named together and sharing one deed: "you and target opponent each draw
/// a card.", "you and that player each gain that much life."
///
/// This is a conjunction, not the disjunction [`crate::ability_tree::object::OneAmong`] records:
/// every player it lists takes the action, which is what the distributive "each" says. Each
/// member keeps its own count, so "you and *target* opponent" targets exactly one player while
/// naming two, and a reader that wants the targets has to look inside rather than at the
/// reference as a whole.
///
/// It is a [`PlayerReference`] in its own right rather than a wrapper around the deed, so the
/// deeds read it with the rules they already have: a plural subject takes the bare infinitive
/// ("you and target opponent each **draw**"), which is the very agreement the causative "have
/// target player draw a card" already needed.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeveralPlayers<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub players: crate::HeapArrayVec<PlayerReference<Q>, MAX_CHILDREN_PER_NODE>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for SeveralPlayers<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::SeveralPlayers
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        for player in self.players.iter() {
            children.push(player as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "each of:")?;
        for (i, player) in self.players.iter().enumerate() {
            if i == self.players.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            player.display(out)?;
            out.pop_branch();
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "several players"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for SeveralPlayers<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> idris::Idris for SeveralPlayers<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl<Q> Default for SeveralPlayers<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            players: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
