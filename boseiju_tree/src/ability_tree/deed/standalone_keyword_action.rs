use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A keyword action that takes no argument at all, as in "proliferate.", "populate.",
/// "venture into the dungeon." or "its controller manifests dread."
///
/// These are the keyword actions whose whole meaning is in the keyword: the comprehensive rules
/// spell each of them out as a fixed procedure ("choose any number of permanents and/or players
/// with counters on them …" for CR 701.28 proliferate, "copy a creature token you control" for
/// CR 701.29 populate) and the text names nothing beyond who performs it. So a player is the only
/// child, exactly as it is for [`crate::ability_tree::deed::investigate::Investigate`], and the
/// keyword itself is data.
///
/// One node covers the whole family rather than one node per keyword, because there is nothing to
/// tell them apart in the tree: every one of them is "`<player>` does `<keyword>`", and a
/// dedicated node would only repeat `Investigate`'s shape under a different name. The keywords
/// that already have a node of their own — `Investigate`, `Shuffle` — keep it; this node is for
/// the rest, which is why the parser generates its rules from
/// [`boseiju_lexer::terminal::StandaloneKeywordAction`] minus those two.
///
/// The repetitions the corpus writes on top of this ("proliferate twice", "populate X times")
/// modify the whole deed rather than naming a quantity inside it and are left to a repetition
/// rule, as they are for `Investigate`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    /// The keyword action performed: `Proliferate` for "proliferate", `ManifestDread` for
    /// "manifest dread".
    pub keyword_action: mtg_data::KeywordAction,
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for StandaloneKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::StandaloneKeywordAction)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{}:", self.keyword_action)?;
        out.push_final_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "standalone keyword action"
    }

    fn node_description(&self) -> String {
        format!("a player performs the {} keyword action.", self.keyword_action)
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for StandaloneKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for StandaloneKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    /// `mtg_data::KeywordAction` has no `Default` of its own and `mtg_data` is generated, so the
    /// placeholder is picked here. It is only ever read by the parser's rule-id machinery, which
    /// keys a rule on the `ParserNode` variant and never on this payload.
    fn default() -> Self {
        Self {
            keyword_action: mtg_data::KeywordAction::Proliferate,
            player: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type StandaloneKeywordActionActive = StandaloneKeywordAction<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type StandaloneKeywordActionPassive = StandaloneKeywordAction<crate::ability_tree::quantifier::PassiveQuantifier>;
