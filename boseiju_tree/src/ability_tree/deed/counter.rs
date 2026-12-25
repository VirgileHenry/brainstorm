use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for countering a spell.
///
/// Modelled on [`crate::ability_tree::deed::reveal::Reveal`], which is the
/// closest deed in shape: a player counters something, the player being
/// implicit "you" for the imperative wording ("counter target spell") and
/// explicit for the "<player> counters ..." wording.
///
/// "counter" and "counters" both lex to the untensed
/// `boseiju_lexer::intermediate::AmbiguousToken::Counter`, so the two wordings
/// are told apart by the shape of the rule alone, not by a tense. See D-023.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counter<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub spell: CounteredSpell,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for Counter<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Counter)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.spell as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "counter:")?;
        out.push_inter_branch()?;
        write!(out, "player")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "countered:")?;
        out.push_final_branch()?;
        self.spell.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "counter"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Counter<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Counter<Q>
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

/// What a [`Counter`] deed counters.
///
/// Its own node for the reason
/// [`crate::ability_tree::deed::reveal::RevealedObject`] is one: the quantifier
/// family of the countered spell does not follow from who counters.
/// - an active spell: the imperative always targets, as in "counter target
///   spell" and "counter target creature spell".
/// - a passive spell: a trigger condition over the same deed names a bare one,
///   as in "whenever a player counters a spell".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounteredSpell {
    ActiveSpell(crate::ability_tree::object::ActiveSpell),
    PassiveSpell(crate::ability_tree::object::PassiveSpell),
}

impl Node for CounteredSpell {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CounteredSpell
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::ActiveSpell(child) => children.push(child as &dyn Node),
            Self::PassiveSpell(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::ActiveSpell(child) => child.display(out)?,
            Self::PassiveSpell(child) => child.display(out)?,
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "countered spell"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CounteredSpell {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::ActiveSpell(child) => child.span(),
            Self::PassiveSpell(child) => child.span(),
        }
    }
}

impl Default for CounteredSpell {
    fn default() -> Self {
        Self::ActiveSpell(Default::default())
    }
}

pub type CounterActive = Counter<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type CounterPassive = Counter<crate::ability_tree::quantifier::PassiveQuantifier>;
