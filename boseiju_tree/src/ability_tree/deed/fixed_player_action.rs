use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A deed the Oracle text writes as one fixed sentence that names every participant itself:
/// "you become the monarch.", "the ring tempts you."
///
/// These are the game's named procedures whose subject and object are part of the wording rather
/// than slots the grammar reads. CR 720.2 spells "you become the monarch" out in full — you are
/// the monarch until someone else becomes it — and CR 701.52 does the same for "the Ring tempts
/// you", and neither rule has a parameter: the player affected is always the one the ability is
/// resolving for, which is why the lexer matches each of them as a single
/// [`boseiju_lexer::intermediate::PlayerAction`] token rather than as a verb with a subject.
///
/// So this node has **no children at all**, and the sentence it stands for is its only data. It is
/// not [`super::standalone_keyword_action::StandaloneKeywordAction`]'s shape: that one takes a
/// player, because "proliferate" and "populate" are written with whichever subject the sentence
/// gives them ("its controller manifests dread."), where no card writes "target opponent becomes
/// the monarch" or "the Ring tempts them". The two families look alike in the text and differ in
/// exactly that.
///
/// One node for both sentences rather than one node each, for the same reason
/// `StandaloneKeywordAction` is one node for thirteen keywords: there is nothing in the tree that
/// would tell them apart, both being a bare designation of a fixed procedure.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedPlayerAction {
    /// Which sentence this is.
    pub action: FixedPlayerActionKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The sentences [`FixedPlayerAction`] covers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedPlayerActionKind {
    /// "you become the monarch."
    BecomeTheMonarch,
    /// "the ring tempts you." — and its past form, "the ring has tempted you".
    TheRingTemptsYou,
}

impl std::fmt::Display for FixedPlayerActionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BecomeTheMonarch => write!(f, "you become the monarch"),
            Self::TheRingTemptsYou => write!(f, "the Ring tempts you"),
        }
    }
}

impl Node for FixedPlayerAction {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::FixedPlayerAction)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{}", self.action)
    }

    fn node_tag(&self) -> &'static str {
        "fixed player action"
    }

    fn node_description(&self) -> String {
        format!("\"{}\": a fixed procedure the rules spell out in full.", self.action)
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for FixedPlayerAction {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for FixedPlayerAction {
    /// Only ever read by the parser's rule-id machinery, which keys a rule on the `ParserNode`
    /// variant and never on this payload.
    fn default() -> Self {
        Self {
            action: FixedPlayerActionKind::BecomeTheMonarch,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
