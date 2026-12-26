use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A status word used as a specifier on a noun: the "tapped" of "tapped creature", the "untapped"
/// of "untapped land".
///
/// Tapped and untapped are a permanent's *status*, not one of its characteristics [CR 110.5], so
/// this is not a `CharacteristicSpecifier`; and every permanent has that status whatever its card
/// types are, so it is a common specifier rather than one family's. Written before the noun it
/// restricts, exactly like `TypeSpecifier` and `SupertypeSpecifier`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
/// The state is boxed because `PermanentState::Targeted` holds a spell reference, which can reach
/// back to a specifier through the object it specifies; without the box the crate fails to compile
/// with a layout cycle.
pub struct StateSpecifier {
    pub state: Box<crate::ability_tree::state::PermanentState>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for StateSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::StateSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.state.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is in state:")?;
        out.push_final_branch()?;
        self.state.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "state specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for StateSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for StateSpecifier {
    fn default() -> Self {
        Self {
            state: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
