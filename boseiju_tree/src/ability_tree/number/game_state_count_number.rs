use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A number read off the current game state: "the number of creatures you control".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameStateCountNumber {
    /* Boxed because the counted reference can itself hold a number
     * (e.g. "the number of creatures with two or more counters on them"). */
    pub count: Box<crate::ability_tree::number::GameStateNumber>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for GameStateCountNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberGameStateCountNumber
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.count.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        self.count.display(out)
    }

    fn node_tag(&self) -> &'static str {
        "game state count number"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for GameStateCountNumber {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for GameStateCountNumber {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "game state count"
    }
}

impl Default for GameStateCountNumber {
    fn default() -> Self {
        Self {
            count: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
