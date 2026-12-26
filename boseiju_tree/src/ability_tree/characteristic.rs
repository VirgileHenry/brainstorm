use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A kind of characteristic a player can be asked to choose, and that the card then reads
/// back as "the chosen <characteristic>".
///
/// Both halves of the wording name the same thing, so they share this node:
/// "as ~ enters, choose a creature type." names the characteristic to be chosen, and
/// "creatures of the chosen type get +1/+1." names the characteristic to be read. The
/// setter is the more precise of the two -- it says *which* kind of type is wanted --
/// because by the time the reader runs the choice has already been made, which is why
/// [`Characteristic::Type`] exists alongside [`Characteristic::Subtype`].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Characteristic {
    /// "type", with no kind of type named, as in "the chosen type".
    Type {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "a card type" [CR 205.2].
    CardType {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// A subtype of the card type named: "a creature type", "a land type",
    /// "a planeswalker type" [CR 205.3].
    Subtype {
        card_type: boseiju_lexer::terminal::CardType,
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "a basic land type": the five land types a basic land may have [CR 205.3i], which is
    /// a strictly smaller choice than "a land type" and so a kind of its own.
    BasicLandType {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "a color", as in "as ~ enters, choose a color." [CR 105.1].
    Color {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "a card name", as in "as this aura enters, choose a card name." [CR 201.1].
    Name {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "a word", as in "choose a word." -- the Unhinged-style characteristic that is not a
    /// characteristic of a card at all, but is chosen and read back the same way.
    Word {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for Characteristic {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Characteristic
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::Subtype { card_type, .. } => children.push(card_type as &dyn Node),
            Self::Type { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicType,
            ) as &dyn Node),
            Self::CardType { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicCardType,
            ) as &dyn Node),
            Self::BasicLandType { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicBasicLandType,
            ) as &dyn Node),
            Self::Color { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicColor,
            ) as &dyn Node),
            Self::Name { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicName,
            ) as &dyn Node),
            Self::Word { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::CharacteristicWord,
            ) as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "characteristic:")?;
        out.push_final_branch()?;
        match self {
            Self::Type { .. } => write!(out, "type")?,
            Self::CardType { .. } => write!(out, "card type")?,
            Self::Subtype { card_type, .. } => {
                write!(out, "subtype of:")?;
                out.push_final_branch()?;
                card_type.display(out)?;
                out.pop_branch();
            }
            Self::BasicLandType { .. } => write!(out, "basic land type")?,
            Self::Color { .. } => write!(out, "color")?,
            Self::Name { .. } => write!(out, "name")?,
            Self::Word { .. } => write!(out, "word")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "characteristic"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for Characteristic {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Type { span } => *span,
            Self::CardType { span } => *span,
            Self::Subtype { span, .. } => *span,
            Self::BasicLandType { span } => *span,
            Self::Color { span } => *span,
            Self::Name { span } => *span,
            Self::Word { span } => *span,
        }
    }
}

impl Default for Characteristic {
    fn default() -> Self {
        Self::Color {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
