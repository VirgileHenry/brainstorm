use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// An amount multiplied by a count read off the board: "+1/+1 for each Swamp you control".
///
/// The `amount` is what one match is worth, and `per` is the thing being counted,
/// so the value of the number is the product of the two.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForEachNumber {
    /* Both children are boxed because `Number` reaches back to itself through either of them
     * (an amount is a `Number`, and a counted reference can hold one), which is a layout cycle
     * rather than a style choice. */
    pub amount: Box<crate::ability_tree::number::Number>,
    pub per: Box<crate::ability_tree::number::GameStateNumber>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ForEachNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberForEach
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.amount.as_ref() as &dyn Node);
        children.push(self.per.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "for each:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "per:")?;
        out.push_final_branch()?;
        self.per.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "for each number"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ForEachNumber {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for ForEachNumber {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "for each"
    }
}

impl Default for ForEachNumber {
    fn default() -> Self {
        Self {
            amount: Default::default(),
            per: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
