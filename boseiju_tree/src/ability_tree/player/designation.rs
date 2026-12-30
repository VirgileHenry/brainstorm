use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A marker a player either has or does not have, named by the text as a bare noun phrase:
/// "the city's blessing", "the monarch", "the initiative", "poisoned", "max speed".
///
/// These are not objects and not characteristics: nothing in the game holds them, they are
/// recorded on the player themself [CR 700.1a, 702.184], and the only thing a card ever asks
/// about one is whether a given player has it. So the node carries **no children at all** and the
/// marker it names is its only data, exactly as [`crate::ability_tree::deed::FixedPlayerAction`]
/// carries the sentence it stands for.
///
/// One node for the whole family rather than one node each, for the same reason
/// `FixedPlayerAction` is one node for two sentences: there is nothing in the tree that would
/// tell them apart, each being a bare name for a marker, and every frame that reads one reads
/// all of them.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerDesignation {
    /// Which marker this is.
    pub designation: PlayerDesignationKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The markers [`PlayerDesignation`] covers.
///
/// The four designations proper come from the lexer's
/// [`boseiju_lexer::intermediate::PlayerDesignation`] one for one. [`Self::MaxSpeed`] is written
/// with the same verb ("unless you have max speed") but comes from a keyword-ability token, being
/// shorthand for a player's speed having reached its maximum of 4 [CR 702.184b] rather than a
/// designation the rules hand out; it sits here because the text treats it as one more thing a
/// player has, and no frame that reads a marker distinguishes it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerDesignationKind {
    /// "if you're the monarch" [CR 720].
    Monarch,
    /// "unless defending player is poisoned" -- a player with one or more poison counters.
    Poisoned,
    /// "as long as you have the city's blessing" [CR 702.131].
    TheCitysBlessing,
    /// "if you have the initiative" [CR 720.5].
    TheInitiative,
    /// "unless you have max speed" [CR 702.184b].
    MaxSpeed,
}

impl std::fmt::Display for PlayerDesignationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Monarch => write!(f, "the monarch"),
            Self::Poisoned => write!(f, "poisoned"),
            Self::TheCitysBlessing => write!(f, "the city's blessing"),
            Self::TheInitiative => write!(f, "the initiative"),
            Self::MaxSpeed => write!(f, "max speed"),
        }
    }
}

impl Node for PlayerDesignation {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PlayerDesignation
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{}", self.designation)
    }

    fn node_tag(&self) -> &'static str {
        "player designation"
    }

    fn node_description(&self) -> String {
        format!("\"{}\": a marker a player either has or does not have.", self.designation)
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PlayerDesignation {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for PlayerDesignation {
    /// Only ever read by the parser's rule-id machinery, which keys a rule on the `ParserNode`
    /// variant and never on this payload.
    fn default() -> Self {
        Self {
            designation: PlayerDesignationKind::TheCitysBlessing,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
