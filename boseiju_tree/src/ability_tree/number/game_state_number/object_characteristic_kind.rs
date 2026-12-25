use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The characteristics of an object that are themselves a number.
///
/// Only the characteristics that *are* an amount belong here: "equal to its power" is a number,
/// "equal to its name" is not. A reference to any other characteristic is not a
/// [`super::ObjectCharacteristicValue`].
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectCharacteristicKind {
    /// The loyalty of a planeswalker.
    Loyalty {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The mana value of an object, written "mana value" or, on older cards, "mana cost".
    ManaValue {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The power of a creature.
    Power {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The toughness of a creature.
    Toughness {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for ObjectCharacteristicKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ObjectCharacteristicKindIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let child_id = crate::NodeKind::ObjectCharacteristicKind(*self);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "characteristic:")?;
        out.push_final_branch()?;
        match self {
            Self::Loyalty { .. } => write!(out, "loyalty")?,
            Self::ManaValue { .. } => write!(out, "mana value")?,
            Self::Power { .. } => write!(out, "power")?,
            Self::Toughness { .. } => write!(out, "toughness")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "characteristic"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ObjectCharacteristicKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Loyalty { span } => *span,
            Self::ManaValue { span } => *span,
            Self::Power { span } => *span,
            Self::Toughness { span } => *span,
        }
    }
}

impl Default for ObjectCharacteristicKind {
    fn default() -> Self {
        Self::Power {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
