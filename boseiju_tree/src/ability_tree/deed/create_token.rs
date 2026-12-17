use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

const MAX_TOKEN_CREATION: usize = MAX_CHILDREN_PER_NODE - 1;

/// Imperative to create tokens.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateToken<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub tokens: crate::HeapArrayVec<TokenCreation, MAX_TOKEN_CREATION>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for CreateToken<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DealsDamageImperative
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        for child in self.tokens.iter() {
            children.push(child as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "create tokens:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "tokens:")?;
        for (i, token) in self.tokens.iter().enumerate() {
            if i == self.tokens.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            token.display(out)?;
            out.pop_branch();
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "create tokens imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for CreateToken<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for CreateToken<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            tokens: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type CreateTokenActive = CreateToken<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type CreateTokenPassive = CreateToken<crate::ability_tree::quantifier::PassiveQuantifier>;

/// A kind of created token as well as an amount for this token.
///
/// This node regroups a group of created tokens, e.g. "3 1/1 red goblins".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenCreation {
    pub amount: crate::ability_tree::number::Number,
    pub token: CreatedTokenKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TokenCreation {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TokenCreation
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.token as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "create token:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "of token:")?;
        out.push_final_branch()?;
        self.token.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "token creation"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TokenCreation {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// The kind of token that we shall create with a token creation imperative.
///
/// This will either be a given token kind, e.g. "create a 2/2 red warrior token"
/// or will reference a token previously mentionned in the ability, e.g.
/// "create twice as many of those tokens instead".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreatedTokenKind {
    NewToken(crate::card::layout::TokenLayout),
}

impl Node for CreatedTokenKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ReplacedTokenKind
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::NewToken(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "token kind:")?;
        out.push_final_branch()?;
        match self {
            Self::NewToken(token) => token.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "token kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CreatedTokenKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::NewToken(child) => child.span(),
        }
    }
}

impl Default for CreatedTokenKind {
    fn default() -> Self {
        Self::NewToken(Default::default())
    }
}
