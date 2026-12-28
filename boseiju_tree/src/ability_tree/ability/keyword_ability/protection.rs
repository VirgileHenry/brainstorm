use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "protection from <quality>", as in "protection from red".
///
/// Protection is in [`boseiju_lexer::terminal::StandaloneKeywordAbility`]
/// because the word itself carries no argument, but the ability always does:
/// CR 702.16 defines it as "protection from [quality]", and no printing in the
/// corpus writes a bare "protection". So it is its own node, holding the
/// quality, like [`super::EnchantKeywordAbility`] holds what it enchants.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectionKeywordAbility {
    pub quality: ProtectionQuality,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ProtectionKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::Protection)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.quality as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "protection from:")?;
        out.push_final_branch()?;
        self.quality.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "protection keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ProtectionKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for ProtectionKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for ProtectionKeywordAbility {
    fn default() -> Self {
        Self {
            quality: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// The quality a [`ProtectionKeywordAbility`] protects from.
///
/// CR 702.16b lists what a quality may be — a colour, a card type, a subtype,
/// a name, "everything" — so this is an enum with room to grow, not a bare
/// colour. Only the colour reading is built today; it is 190 of the ~370
/// printings, and every other reading needs a different child node.
///
/// [`Self::AllOf`] is the "protection from black and from red" wording, 31
/// printings: CR 702.16g reads it as several protection abilities at once, so
/// it is the same coordination [`crate::ability_tree::object::AllOf`] records
/// for object references, over qualities instead.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "protection quality", custom_display)]
pub enum ProtectionQuality {
    AllOf(crate::ability_tree::object::AllOf<Self>),
    /// "protection from artifacts", "protection from creatures": a card type
    /// [CR 205.2a], which the text writes as the plural of the type word.
    CardType(boseiju_lexer::terminal::CardType),
    Color(crate::ability_tree::object::specified_object::ColorSpecifier),
    /// "protection from the chosen color" (Ward Sliver, Order of the Stars),
    /// "protection from the chosen card name" (Runed Halo): the quality is not
    /// written on the card at all, only the kind of quality is, and which one it
    /// is was fixed earlier by a [`crate::ability_tree::deed::choose::Choose`]
    /// deed. This is the same reading
    /// [`crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier`]
    /// gives the other halves of the wording.
    ///
    /// Appended last so that no existing protection quality id moves.
    ChosenCharacteristic(crate::ability_tree::characteristic::Characteristic),
}

impl ProtectionQuality {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::AllOf(child) => child.display(out),
            Self::CardType(child) => child.display(out),
            Self::Color(child) => child.display(out),
            Self::ChosenCharacteristic(child) => child.display(out),
        }
    }
}

impl Default for ProtectionQuality {
    fn default() -> Self {
        Self::Color(Default::default())
    }
}
