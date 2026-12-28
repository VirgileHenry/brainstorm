use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for a spell being cast.
///
/// The optional [`ManaCostWaiver`](super::mana_cost_waiver::ManaCostWaiver) is
/// the "without paying its mana cost" tail the corpus writes on more than six
/// hundred castings: it belongs to this one performance of the deed and not to
/// the spell, so it is a child here rather than a specifier on `spell`.
/// Appended last so that no existing child index moves.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cast<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub caster: crate::ability_tree::player::PlayerReference<Q>,
    pub spell: crate::ability_tree::object::PassiveSpell,
    pub mana_cost_waiver: Option<super::mana_cost_waiver::ManaCostWaiver>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Cast<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Cast)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.caster as &dyn Node);
        children.push(&self.spell as &dyn Node);
        match self.mana_cost_waiver.as_ref() {
            Some(waiver) => children.push(waiver as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "cast:")?;
        out.push_inter_branch()?;
        write!(out, "caster:")?;
        out.push_final_branch()?;
        self.caster.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "spell:")?;
        out.push_final_branch()?;
        self.spell.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "mana cost waiver:")?;
        match self.mana_cost_waiver.as_ref() {
            Some(waiver) => {
                out.push_final_branch()?;
                waiver.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cast"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Cast<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Cast<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            caster: Default::default(),
            spell: Default::default(),
            mana_cost_waiver: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type CastActive = Cast<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type CastPassive = Cast<crate::ability_tree::quantifier::PassiveQuantifier>;
