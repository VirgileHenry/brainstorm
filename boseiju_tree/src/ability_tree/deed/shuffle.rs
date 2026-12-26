use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed to shuffle a zone [CR 701.22].
///
/// Two children, because Oracle text may or may not say what gets shuffled. "then shuffle." --
/// the clause that closes almost every library search -- names only the action, and CR 701.22c
/// fills the object in: a player instructed to shuffle with no object shuffles their own library.
/// "shuffle your library." and "that player shuffles their library." say it outright. So the zone
/// is an `Option`, `None` standing for the wording that leaves it to the rules rather than for an
/// unknown: the player child is the one that says whose library it is either way.
///
/// The forms that move cards into a library and shuffle it in the same breath ("shuffle ~ into its
/// owner's library.", "shuffle their graveyard into their library.") are a move followed by this
/// deed, not this deed with an extra child, and are left to the move rules.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shuffle<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub zone: Option<crate::ability_tree::zone::ZoneReference>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Shuffle<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Shuffle)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        use crate::dummy_terminal::TreeNodeDummyTerminal;

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        match self.zone.as_ref() {
            Some(zone) => children.push(zone as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "shuffle:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "zone:")?;
        out.push_final_branch()?;
        match self.zone.as_ref() {
            Some(zone) => zone.display(out)?,
            None => write!(out, "none")?,
        }
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "shuffle"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Shuffle<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Shuffle<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            zone: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type ShuffleActive = Shuffle<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type ShufflePassive = Shuffle<crate::ability_tree::quantifier::PassiveQuantifier>;
