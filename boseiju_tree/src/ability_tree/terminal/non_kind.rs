use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/* `NonKind` lives in the lexer's `intermediate` module, but it is a terminal in every way that
 * matters here: it carries a concrete game quality, it has one arm per word, and nothing is
 * built on top of it. It is stored in the tree the way `Order` and `DamageKind` are, with a
 * dummy terminal child per quality so that a consumer walking `children()` can tell "nonland"
 * from "nontoken" without matching on the node type. */
impl Node for boseiju_lexer::intermediate::NonKind {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::TerminalNodeKind;
        crate::NodeKind::Terminal(TerminalNodeKind::NonKindIdMarker)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let node_kind = crate::node_kind::TerminalNodeKind::NonKind(*self);
        let child_id = crate::NodeKind::Terminal(node_kind);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{self}")
    }

    fn node_tag(&self) -> &'static str {
        "non kind"
    }
}
