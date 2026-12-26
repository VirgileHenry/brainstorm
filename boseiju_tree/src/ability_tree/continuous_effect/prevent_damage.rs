use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A continuous effect that prevents damage [CR 615].
///
/// "prevent all damage that would be dealt to ~." and "prevent all combat damage that would be
/// dealt to target creature this turn." are one construction, not two: both say that damage of
/// a kind, aimed a certain way, is not dealt. Which of the two the card is -- a prevention
/// shield that lasts as long as the permanent, or one generated for a turn -- is carried above
/// this node, exactly as it is for "<permanent> is/becomes <colors>": a bare continuous effect
/// becomes a static ability, and one followed by a duration becomes a
/// [`crate::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect`].
/// So no duration is recorded here and "this turn", "until end of turn" and "as long as
/// <condition>" all come from the rules above.
///
/// Both participants are optional because the wording names whichever ones it restricts the
/// shield to, and may name neither: "prevent all combat damage that would be dealt this turn."
/// (Jaheira's Respite) prevents damage whoever deals it and whoever takes it. `None` is "the
/// text did not say", which for a prevention means "any", not "nobody".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreventDamageEffect {
    pub amount: PreventedDamageAmount,
    pub kind: boseiju_lexer::terminal::DamageKind,
    /// Who or what the prevented damage would have been dealt *to*: "dealt to you",
    /// "dealt to any target", "dealt to target creature".
    pub to: Option<crate::ability_tree::object::DamageReceiver>,
    /// What the prevented damage would have been dealt *by*: "dealt by enchanted creature",
    /// "dealt by target attacking creature".
    pub by: Option<crate::ability_tree::object::ActiveCard>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for PreventDamageEffect {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PreventDamageEffect
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.kind as &dyn Node);
        match self.to.as_ref() {
            Some(to) => children.push(to as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        match self.by.as_ref() {
            Some(by) => children.push(by as &dyn Node),
            None => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "prevent damage:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "kind:")?;
        out.push_final_branch()?;
        self.kind.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        match self.to.as_ref() {
            Some(to) => {
                write!(out, "dealt to:")?;
                out.push_final_branch()?;
                to.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "dealt to: none")?,
        }
        out.next_final_branch()?;
        match self.by.as_ref() {
            Some(by) => {
                write!(out, "dealt by:")?;
                out.push_final_branch()?;
                by.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "dealt by: none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "prevent damage effect"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PreventDamageEffect {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for PreventDamageEffect {
    fn default() -> Self {
        Self {
            amount: Default::default(),
            kind: Default::default(),
            to: None,
            by: None,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// How much damage a prevention effect prevents.
///
/// The two wordings are different effects, not two spellings of one: "prevent all damage"
/// prevents every point of it for as long as the effect lasts, while "prevent the next 2
/// damage" is a shield that absorbs that much and is then used up [CR 615.3]. So the amount is
/// an enum rather than a [`crate::ability_tree::number::Number`] with "all" squeezed into it.
///
/// Hand-written rather than derived because [`Self::All`] holds no child: the derive rejects a
/// variant with named fields on purpose.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreventedDamageAmount {
    /// "prevent all damage that would be dealt to you."
    All {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "prevent the next 2 damage that would be dealt to any target this turn."
    Next(crate::ability_tree::number::Number),
}

impl Node for PreventedDamageAmount {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PreventedDamageAmount
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::All { .. } => children.push(crate::dummy_terminal::TreeNodeDummyTerminal::new(
                crate::NodeKind::PreventedDamageAmountAll,
            ) as &dyn Node),
            Self::Next(number) => children.push(number as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::All { .. } => {
                write!(out, "all damage")?;
            }
            Self::Next(number) => {
                write!(out, "the next:")?;
                out.push_final_branch()?;
                number.display(out)?;
                out.pop_branch();
            }
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "prevented damage amount"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PreventedDamageAmount {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::All { span } => *span,
            Self::Next(number) => number.span(),
        }
    }
}

impl Default for PreventedDamageAmount {
    fn default() -> Self {
        Self::All {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
