/// A continuous effect forbidding a deed from happening at all.
///
/// "Target creature can't block this turn." changes nothing *about* the
/// creature -- it is the game that is not allowed to let it block -- so this is
/// a rule modification, the same family as
/// [`super::CreatureCantDoAction`] rather than an object modification.
///
/// It holds a whole [`crate::ability_tree::deed::ActiveFormDeed`], not a
/// restricted action of its own, because `Deed<F>` is already generic over the
/// quantifier form: "target creature can't block" is `Deed::Blocks` with an
/// active quantifier, and "target creature can't be blocked" is
/// `Deed::BecomesBlocked` -- the passive voice that names the attacker and
/// leaves the blocker unsaid. Every other "can't" the corpus writes ("can't
/// attack", "can't be countered", "can't draw more than one card") is likewise
/// a deed the vocabulary already knows, so the family needs no new participant
/// node for each new wording.
///
/// `CreatureCantDoAction` is the passive-subject sibling: it holds a
/// `CreatureAction`, whose participants are all passive creatures, which is
/// what "this creature can't block." wants. The quantifier families do not
/// correspond -- "all" has no active form and "target" no passive one -- so the
/// two nodes say the same thing about different subjects rather than one
/// subsuming the other.
///
/// The deed is boxed because `Deed` is large and `ModifyRuleEffect` would
/// otherwise carry it inline.
///
/// `restricted_to` is the slice of the turn the forbidding applies to, and is
/// `None` whenever the text names none -- "target creature can't block this
/// turn." forbids blocking for as long as the effect lasts, while "this
/// artifact doesn't untap during your untap step." forbids one untap and lets
/// every other one through (D-125). It is an
/// [`Instant`](crate::ability_tree::time::Instant) because that is what the
/// grammar already builds out of "<player>'s <step or phase>": the duration of
/// the step itself is not recorded anywhere, any more than the "beginning of"
/// in "at the beginning of your upkeep" is.
///
/// `exception` is the narrower deed the ban lets through, and is `None` whenever
/// the text names none. "This creature can't be blocked except by walls." bans
/// `BecomesBlocked` with no blocker named and permits `BecomesBlocked` by walls:
/// the exception is a whole deed rather than a participant of the banned one
/// because that is what the English says -- the sentence names a second, narrower
/// version of the same deed that *is* allowed -- and because nothing about the
/// family is specific to blocking (D-226). Appended last so that no existing
/// child moves.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct DeedCantHappenEffect {
    pub deed: Box<crate::ability_tree::deed::ActiveFormDeed>,
    pub restricted_to: Option<crate::ability_tree::time::Instant>,
    pub exception: Option<Box<crate::ability_tree::deed::ActiveFormDeed>>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for DeedCantHappenEffect {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedCantHappenEffect
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn crate::Node, { crate::MAX_CHILDREN_PER_NODE }> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.deed.as_ref() as &dyn crate::Node);
        match self.restricted_to.as_ref() {
            Some(restricted_to) => children.push(restricted_to as &dyn crate::Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn crate::Node);
            }
        }
        match self.exception.as_deref() {
            Some(exception) => children.push(exception as &dyn crate::Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn crate::Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "deed can't happen effect")?;
        out.push_inter_branch()?;
        self.deed.display(out)?;
        out.next_inter_branch()?;
        write!(out, "restricted to:")?;
        match self.restricted_to.as_ref() {
            Some(restricted_to) => {
                out.push_final_branch()?;
                restricted_to.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.next_final_branch()?;
        write!(out, "except:")?;
        match self.exception.as_deref() {
            Some(exception) => {
                out.push_final_branch()?;
                exception.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "modify rule effect"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for DeedCantHappenEffect {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
