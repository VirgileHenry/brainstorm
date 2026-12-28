use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A keyword action whose only participant is the *creature* that performs it, as in "it
/// explores.", "target creature you control connives." or "whenever a creature you control
/// explores".
///
/// This is [`super::standalone_keyword_action::StandaloneKeywordAction`]'s shape with a creature
/// where that one has a player, and the comprehensive rules are why: CR 701.40 defines exploring
/// as something "a permanent" does and CR 701.47 defines conniving the same way, so the subject of
/// the sentence is the creature and the controller is only reached through it. Writing the
/// controller as the deed's participant would lose which creature explored, which is exactly what
/// the rest of the card reads back ("whenever a creature you control explores, put a +1/+1 counter
/// on that creature").
///
/// One node covers the whole family rather than one node per keyword, for the same reason
/// `StandaloneKeywordAction` does: there is nothing to tell them apart in the tree, every one of
/// them being "`<creature>` does `<keyword>`", and the keyword itself is data.
///
/// What the corpus writes on top of this is left to other rules, as it is for the standalone
/// family: "it explores, then it explores again" and "it explores x times" repeat the whole deed,
/// and "connives x" names an amount the keyword takes, which this node does not carry.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    /// The keyword action performed: `Explore` for "explores", `Connive` for "connives".
    pub keyword_action: mtg_data::KeywordAction,
    pub creature: crate::ability_tree::object::Creature<Q>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/* Hand-written rather than `#[derive(Node)]`, as every other deed node is: a deed's `node_id` is
 * `NodeKind::DeedKind(DeedNodeKind::…)` and the derive can only build a bare `NodeKind` variant. */
impl<Q> crate::Node for CreatureKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::CreatureKeywordAction)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.creature as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{}:", self.keyword_action)?;
        out.push_final_branch()?;
        write!(out, "creature:")?;
        out.push_final_branch()?;
        self.creature.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "creature keyword action"
    }

    fn node_description(&self) -> String {
        format!("a creature performs the {} keyword action.", self.keyword_action)
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for CreatureKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for CreatureKeywordAction<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    /// `mtg_data::KeywordAction` has no `Default` of its own and `mtg_data` is generated, so the
    /// placeholder is picked here. It is only ever read by the parser's rule-id machinery, which
    /// keys a rule on the `ParserNode` variant and never on this payload.
    fn default() -> Self {
        Self {
            keyword_action: mtg_data::KeywordAction::Explore,
            creature: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type CreatureKeywordActionActive = CreatureKeywordAction<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type CreatureKeywordActionPassive = CreatureKeywordAction<crate::ability_tree::quantifier::PassiveQuantifier>;
