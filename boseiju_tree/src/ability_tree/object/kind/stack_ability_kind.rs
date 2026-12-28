use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The word a card uses for an ability on the stack: "counter target spell **or ability**",
/// "whenever this creature becomes the target of a spell or **ability** an opponent controls".
///
/// An ability on the stack is an object [CR 113.3], and the only thing a card ever says about
/// which one it means is one of these five words. There is no family of specifiers behind them
/// the way there is behind a permanent, so this is a leaf, built the way
/// [`crate::ability_tree::state::CreatureState`] is: one dummy-terminal child per word, so a
/// consumer walking `children()` can tell an activated ability from a triggered one without
/// matching on the node type.
///
/// It is a variant of [`super::SpellKind`] rather than a kind enum of its own because that is
/// where the corpus puts it: "spell or ability" and "spells and/or abilities" coordinate the two
/// in one noun phrase, and `SpellKind`'s `OneAmong` is what joins them. `SpellKind` is the
/// stack-object kind in all but name -- the `Fixme: spell or ability` on
/// [`crate::ability_tree::imperative::keyword_action::CounterKeywordAction`] and the
/// `Fixme: stack object` on
/// [`crate::ability_tree::conditional::ConditionStackObjectHasState`] both say so.
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackAbilityKind {
    /// The bare word: "ability", "abilities".
    Ability {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "activated ability", [CR 113.3b].
    Activated {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "triggered ability", [CR 113.3c].
    Triggered {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "loyalty ability", the activated ability of a planeswalker [CR 606].
    Loyalty {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "final chapter ability", the last chapter ability of a Saga [CR 714.4].
    FinalChapter {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for StackAbilityKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::StackAbilityKindIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let child_id = crate::NodeKind::StackAbilityKind(*self);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Ability { .. } => write!(out, "ability"),
            Self::Activated { .. } => write!(out, "activated ability"),
            Self::Triggered { .. } => write!(out, "triggered ability"),
            Self::Loyalty { .. } => write!(out, "loyalty ability"),
            Self::FinalChapter { .. } => write!(out, "final chapter ability"),
        }
    }

    fn node_tag(&self) -> &'static str {
        "stack ability kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for StackAbilityKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Ability { span } => *span,
            Self::Activated { span } => *span,
            Self::Triggered { span } => *span,
            Self::Loyalty { span } => *span,
            Self::FinalChapter { span } => *span,
        }
    }
}

impl Default for StackAbilityKind {
    fn default() -> Self {
        Self::Ability {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
