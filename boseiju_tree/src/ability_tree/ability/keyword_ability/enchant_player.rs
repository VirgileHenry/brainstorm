use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "Enchant player", the half of the enchant keyword ability whose subject is a player rather
/// than a permanent, as on Eye of Singularity's "enchant player" or Cruel Reality's.
///
/// A sibling of [`super::EnchantKeywordAbility`] rather than a widening of it: that node's
/// `enchantable_object` is an `object::ActivePermanent` and a player is not a permanent, so the
/// two subjects are two nodes. CR 702.5b makes the subject a target either way, so the implicit
/// "target" the wording leaves out is built into the reference the same way.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnchantPlayerKeywordAbility {
    pub enchantable_player: crate::ability_tree::player::ActivePlayerReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for EnchantPlayerKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::EnchantPlayer)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.enchantable_player as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "enchant player:")?;
        out.push_final_branch()?;
        self.enchantable_player.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "enchant player keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for EnchantPlayerKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for EnchantPlayerKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for EnchantPlayerKeywordAbility {
    fn default() -> Self {
        Self {
            enchantable_player: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
