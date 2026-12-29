use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for retargeting something already on the stack: "you may choose new targets for the
/// copy.", "you may choose new targets for target spell."
///
/// It is a deed rather than a sentence of its own, even though the Oracle text almost always
/// writes it as a whole sentence after a [`super::copy::Copy`] effect. The verb takes a subject
/// and an object the way every other deed's does -- the subject is the imperative's implicit
/// "you", the object is the thing being retargeted -- so written as a deed it reaches the
/// "`<player>` may `<imperative list>`" shape through the machinery that already exists, and it
/// also covers the bare mode "• you may choose new targets for target spell." that is not a
/// follow-up to anything.
///
/// It is **not** [`super::choose::Choose`]'s shape: that one picks a characteristic ("choose a
/// creature type"), where this one names an object on the stack and changes how it resolves.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseNewTargets<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub retargeted: RetargetedObject,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for ChooseNewTargets<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::ChooseNewTargets)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.retargeted as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "choose new targets:")?;
        out.push_inter_branch()?;
        write!(out, "player")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "retargeted:")?;
        out.push_final_branch()?;
        self.retargeted.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "choose new targets"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for ChooseNewTargets<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for ChooseNewTargets<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            retargeted: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// What a [`ChooseNewTargets`] deed retargets.
///
/// Two readings, which the Oracle text tells apart by its determiner:
/// - the copies the effect has just made, which no earlier sentence named as an object: "the
///   copy", "the copies", "that copy", "those copies".
/// - a spell reference, which either targets or points back at something the ability already
///   named: "target spell", "target spell or ability", "that spell", "it".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "retargeted", custom_display)]
pub enum RetargetedObject {
    Copies(CreatedCopies),
    Spell(crate::ability_tree::object::ActiveSpell),
}

impl RetargetedObject {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::Copies(child) => child.display(out)?,
            Self::Spell(child) => child.display(out)?,
        }
        Ok(())
    }
}

impl Default for RetargetedObject {
    fn default() -> Self {
        Self::Copies(Default::default())
    }
}

/// The copies a copy effect has just made, as the sentence that follows it refers back to them:
/// "the copy", "the copies", "that copy", "those copies".
///
/// It has **no children**, for [`super::fixed_player_action::FixedPlayerAction`]'s reason: the
/// phrase names no object the grammar can build a reference to, because the copies do not exist
/// until the effect before it resolves. How many of them there are is the only thing the wording
/// says that the node could carry, so that is its only data.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatedCopies {
    /// Whether the sentence writes one copy or several.
    pub count: CreatedCopiesCount,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// How many copies a [`CreatedCopies`] phrase refers back to.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatedCopiesCount {
    /// "the copy", "that copy" -- the effect made exactly one.
    One,
    /// "the copies", "those copies" -- the effect made more than one.
    Several,
}

impl std::fmt::Display for CreatedCopiesCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::One => write!(f, "the copy"),
            Self::Several => write!(f, "the copies"),
        }
    }
}

impl Node for CreatedCopies {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CreatedCopies
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{}", self.count)
    }

    fn node_tag(&self) -> &'static str {
        "created copies"
    }

    fn node_description(&self) -> String {
        format!(
            "\"{}\": the copies the effect before this sentence has just made.",
            self.count
        )
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CreatedCopies {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CreatedCopies {
    /// Only ever read by the parser's rule-id machinery, which keys a rule on the `ParserNode`
    /// variant and never on this payload.
    fn default() -> Self {
        Self {
            count: CreatedCopiesCount::One,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// Only the active form is built: every wording in the corpus is an instruction the effect gives,
/// and no trigger condition reads "whenever a player chooses new targets".
pub type ChooseNewTargetsActive = ChooseNewTargets<crate::ability_tree::quantifier::ActiveQuantifier>;
