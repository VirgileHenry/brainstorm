use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// How often a triggered ability answers its own trigger event: which numbered
/// occurrence, inside a window that starts over.
///
/// "whenever you gain life for the first time each turn, surveil 1.", "whenever
/// an opponent loses life for the first time during each of their turns, draw a
/// card."
///
/// This is part of the trigger event itself [CR 603.2] and not a check made
/// when the ability resolves, which is why it sits beside
/// [`super::TriggerCondition::condition`] rather than inside it: the two can be
/// written at once and neither subsumes the other. The event is not repeated
/// here either -- the ability has exactly one, and it is the `kind` of the
/// trigger condition this hangs off.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerFrequency {
    /// Which occurrence inside the window the ability answers. "The first time"
    /// is the only ordinal the corpus prints today, but it is written out as a
    /// number rather than baked into the node so that a later "the second time"
    /// needs no new node.
    pub occurrence: crate::ability_tree::number::FlatNumber,
    /// The repeating window the count starts over in.
    pub window: OccurrenceWindow,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TriggerFrequency {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TriggerFrequency
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.occurrence as &dyn Node);
        children.push(&self.window as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "trigger frequency:")?;
        out.push_inter_branch()?;
        write!(out, "occurrence:")?;
        out.push_final_branch()?;
        self.occurrence.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        self.window.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "trigger frequency"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TriggerFrequency {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for TriggerFrequency {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for TriggerFrequency {
    fn default() -> Self {
        Self {
            occurrence: Default::default(),
            window: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// The repeating window a [`TriggerFrequency`] count starts over in.
///
/// The three the corpus writes: "each turn" counts over every turn, "during each
/// of your turns" and "during each of their turns" only over the turns of one
/// player, and the possessive is the only thing that tells those two apart.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OccurrenceWindow {
    EachTurn {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    EachOfYourTurns {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    EachOfTheirTurns {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// The whole game: "this ability triggers only once." -- the window never starts over, so the
    /// ability answers its event at most once per game. Appended last so that no existing
    /// occurrence window id moves.
    EachGame {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for OccurrenceWindow {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::OccurrenceWindow
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::EachTurn { .. } => write!(out, "each turn"),
            Self::EachOfYourTurns { .. } => write!(out, "each of your turns"),
            Self::EachOfTheirTurns { .. } => write!(out, "each of their turns"),
            Self::EachGame { .. } => write!(out, "each game"),
        }
    }

    fn node_tag(&self) -> &'static str {
        "occurrence window"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for OccurrenceWindow {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::EachTurn { span } => *span,
            Self::EachOfYourTurns { span } => *span,
            Self::EachOfTheirTurns { span } => *span,
            Self::EachGame { span } => *span,
        }
    }
}

impl Default for OccurrenceWindow {
    fn default() -> Self {
        Self::EachTurn {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
