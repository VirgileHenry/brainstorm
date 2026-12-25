use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A specifier for the zone an object is in, as in "a card from your graveyard"
/// or "a creature card in your hand".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSpecifier {
    pub zone: crate::ability_tree::zone::ZoneReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ZoneSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ZoneSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.zone as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "zone specifier:")?;
        out.push_final_branch()?;
        self.zone.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "zone specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ZoneSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ZoneSpecifier {
    fn default() -> Self {
        Self {
            zone: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
