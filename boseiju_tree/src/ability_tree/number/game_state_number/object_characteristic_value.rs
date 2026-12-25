use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

type Object = crate::ability_tree::object::Permanent<crate::ability_tree::quantifier::ActiveQuantifier>;

/// A numeric characteristic read off a single object, as in "equal to its power" or
/// "equal to that creature's mana value".
///
/// This is the one-object sibling of the counting game state numbers
/// ([`super::NumberOfPermanents`] and [`super::NumberOfActivePermanents`]): those ask how many
/// objects match a reference, this one names a single object and reads one of its amounts.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectCharacteristicValue {
    /* Boxed as the object reference can itself hold a number, as
     * [`crate::ability_tree::player::ObjectController`] boxes it for the same reason. */
    pub object: Box<Object>,
    pub characteristic: super::ObjectCharacteristicKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ObjectCharacteristicValue {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ObjectCharacteristicValue
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.object.as_ref() as &dyn Node);
        children.push(&self.characteristic as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "object's characteristic:")?;
        out.push_inter_branch()?;
        self.object.display(out)?;
        out.next_final_branch()?;
        self.characteristic.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "object's characteristic"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ObjectCharacteristicValue {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ObjectCharacteristicValue {
    fn default() -> Self {
        Self {
            object: Default::default(),
            characteristic: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
