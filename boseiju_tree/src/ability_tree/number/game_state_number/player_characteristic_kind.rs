use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The properties of a player that are themselves a number.
///
/// The player counterpart of [`super::ObjectCharacteristicKind`], and filtered the same way: only
/// the properties that *are* an amount belong here. The lexer's
/// [`boseiju_lexer::intermediate::PlayerProperties`] also carries "devotion", which is not a
/// number until a color is named, and "starting deck" and "opening hand", which are sets of cards
/// rather than amounts; none of the three is a [`super::PlayerCharacteristicValue`].
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerCharacteristicKind {
    /// How many cards are in a player's hand, written "hand size".
    HandSize {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// A player's life total [CR 119.1].
    LifeTotal {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The hand size a player is allowed to keep at the cleanup step [CR 514.1].
    MaximumHandSize {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The smallest deck the format allows, as Battle of Wits reads it.
    MinimumDeckSize {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// A player's speed, the Start Your Engines designation's counter [CR 702.179].
    Speed {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// How many cards a player drew for their opening hand.
    StartingHandSize {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The life total a player began the game at [CR 103.3].
    StartingLifeTotal {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for PlayerCharacteristicKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PlayerCharacteristicKindIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let child_id = crate::NodeKind::PlayerCharacteristicKind(*self);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "player property:")?;
        out.push_final_branch()?;
        match self {
            Self::HandSize { .. } => write!(out, "hand size")?,
            Self::LifeTotal { .. } => write!(out, "life total")?,
            Self::MaximumHandSize { .. } => write!(out, "maximum hand size")?,
            Self::MinimumDeckSize { .. } => write!(out, "minimum deck size")?,
            Self::Speed { .. } => write!(out, "speed")?,
            Self::StartingHandSize { .. } => write!(out, "starting hand size")?,
            Self::StartingLifeTotal { .. } => write!(out, "starting life total")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "player property"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PlayerCharacteristicKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::HandSize { span } => *span,
            Self::LifeTotal { span } => *span,
            Self::MaximumHandSize { span } => *span,
            Self::MinimumDeckSize { span } => *span,
            Self::Speed { span } => *span,
            Self::StartingHandSize { span } => *span,
            Self::StartingLifeTotal { span } => *span,
        }
    }
}

impl Default for PlayerCharacteristicKind {
    fn default() -> Self {
        Self::LifeTotal {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
