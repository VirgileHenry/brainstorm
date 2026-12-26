use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// An object restricted to the characteristic some earlier ability had a player choose:
/// "creatures of the chosen type", "spells you cast of the chosen color",
/// "creatures you control with the chosen name".
///
/// The preposition the corpus writes follows from the characteristic rather than the other
/// way round -- a type is something an object is *of*, a name is something an object is
/// *with* -- so only the characteristic is recorded here.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenCharacteristicSpecifier {
    pub characteristic: crate::ability_tree::characteristic::Characteristic,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ChosenCharacteristicSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ChosenCharacteristicSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.characteristic as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "of the chosen:")?;
        out.push_final_branch()?;
        self.characteristic.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "chosen characteristic specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ChosenCharacteristicSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ChosenCharacteristicSpecifier {
    fn default() -> Self {
        Self {
            characteristic: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
