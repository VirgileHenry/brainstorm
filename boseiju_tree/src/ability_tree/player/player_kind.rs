use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

use crate::ability_tree::object::specified_object::Specifiers;
use crate::ability_tree::player::player_specifier::PlayerSpecifier;

/// A player described by its specifiers alone, with no count of its own.
///
/// It is [`super::SpecifiedPlayer`] minus the `count`, and it exists for the same
/// reason the object kinds do: when an enumeration shares a single quantifier --
/// "target player or planeswalker" picks one target among two kinds, not one target
/// per kind -- every alternative has to sit *below* that quantifier, so none of them
/// may carry a count. `SpecifiedPlayer` cannot be such an alternative because its
/// `count` is not optional.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerKind<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub specifiers: Option<Specifiers<PlayerSpecifier<Q>>>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for PlayerKind<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PlayerKind
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self.specifiers.as_ref() {
            Some(specifiers) => children.push(specifiers as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "player kind:")?;
        out.push_final_branch()?;
        write!(out, "specifier(s):")?;
        out.push_final_branch()?;
        match self.specifiers.as_ref() {
            Some(specifiers) => specifiers.display(out)?,
            None => write!(out, "none")?,
        }
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "player kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for PlayerKind<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> idris::Idris for PlayerKind<Q>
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

impl<Q> Default for PlayerKind<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            specifiers: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
