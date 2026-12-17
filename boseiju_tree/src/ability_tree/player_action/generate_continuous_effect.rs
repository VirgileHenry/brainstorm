use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Player action that generates a continuous effect for a given duration.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateContinuousEffect {
    pub effect: crate::ability_tree::continuous_effect::ContinuousEffect,
    pub duration: boseiju_lexer::terminal::ForwardDuration,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for GenerateContinuousEffect {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::GenerateContinuousEffectImperative
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.effect as &dyn Node);
        children.push(&self.duration as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "generate continuous effect:")?;
        out.push_inter_branch()?;
        self.effect.display(out)?;
        out.next_final_branch()?;
        write!(out, "for duration:")?;
        out.push_final_branch()?;
        self.duration.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "generate continuous effect"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for GenerateContinuousEffect {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for GenerateContinuousEffect {
    fn default() -> Self {
        Self {
            effect: Default::default(),
            duration: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
