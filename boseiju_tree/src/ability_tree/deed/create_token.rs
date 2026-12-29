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
#[derive(boseiju_derive::Node)]
#[node(tag = "token kind", label = "token kind:", kind = ReplacedTokenKind)]
pub enum CreatedTokenKind {
    NewToken(crate::card::layout::TokenLayout),
    PredefinedToken(PredefinedToken),
    CopiedPermanent(CopiedPermanentToken),
    Tapped(TappedToken),
}

impl Default for CreatedTokenKind {
    fn default() -> Self {
        Self::NewToken(Default::default())
    }
}

/// A predefined token, named by its subtype alone: "create a Treasure token",
/// "create three Food tokens", "create a Clue token".
///
/// From the comprehensive rules [CR 111.10]: a predefined token has its name,
/// types and abilities defined by the rules, not by the effect that creates it.
/// So the text spells out neither a power and toughness nor a colour nor an
/// ability, and there is no layout to rebuild from it: the subtype *is* the
/// whole description.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "token kind", label = "predefined token")]
pub struct PredefinedToken {
    #[node(label = "subtype")]
    pub subtype: boseiju_lexer::terminal::ArtifactSubtype,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// A created token the text says enters the battlefield tapped: "create a tapped
/// Treasure token", "create two tapped Powerstone tokens", "create a tapped 2/2 black
/// Zombie creature token".
///
/// From the comprehensive rules [CR 111.6]: the effect that creates a token may say
/// something about the token's status, and a status is not a characteristic [CR 110.5],
/// so "tapped" describes neither the type line nor the predefined subtype it stands in
/// front of. It wraps whichever description follows it instead, which is why this holds
/// a whole [`CreatedTokenKind`]: the same word reaches a predefined token, a spelled out
/// one and a copy alike, and it stays attached to the one group of tokens it was written
/// for when a sentence creates several ("create X 1/1 white Halfling creature tokens and
/// X Food tokens").
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "token kind", label = "tapped token")]
pub struct TappedToken {
    /* Boxed because the description it wraps is a whole `CreatedTokenKind`, which this
     * struct is a variant of: the type would have no finite layout otherwise. */
    #[node(label = "token")]
    pub token: Box<CreatedTokenKind>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// A token described by the permanent it copies and, when the text writes one, the
/// characteristics the copy is created with instead: "create a token that's a copy of
/// target creature", "create a token that's a copy of target creature, except it's a 4/4
/// black Zombie", "create a token that's a copy of target creature, except it has haste".
///
/// From the comprehensive rules [CR 707.2]: a copy takes its copiable values from
/// the object it copies, so the effect spells out no power and toughness, no colour
/// and no type line of its own -- the reference to the copied permanent *is* the
/// whole description, exactly as the subtype is for a [`PredefinedToken`].
///
/// [CR 707.9] is what the "except" clause is for: the effect that creates the copy may
/// state an exception, and that exception is a characteristic the copy takes from the effect
/// rather than from the object it copies. The clause is a whole sentence with a subject of
/// its own -- "it", "the token", "the copy" -- so the exception is recorded as the
/// [`crate::ability_tree::continuous_effect::ContinuousEffectKind`] that sentence spells.
///
/// Boxed, and one rather than a list, because of the type depth: this field closes a cycle
/// through the ability tree (a copy exception may grant an ability, an ability may create a
/// token), and a `HeapArrayVec` of them here pushed `rustc`'s auto trait solver over its
/// recursion limit inside `boseiju_bin`, which a worker cannot annotate. See `P-014` for the
/// list the corpus does write ("except it's 1/1, it's a Spirit in addition to its other
/// types, and it has flying").
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CopiedPermanentToken {
    pub copied: crate::ability_tree::object::ActivePermanent,
    pub exceptions: Option<Box<crate::ability_tree::continuous_effect::ContinuousEffectKind>>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CopiedPermanentToken {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CopiedPermanentToken
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.copied as &dyn Node);
        if let Some(exception) = self.exceptions.as_ref() {
            children.push(exception.as_ref() as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "copy of permanent:")?;
        let Some(exception) = self.exceptions.as_ref() else {
            out.push_final_branch()?;
            write!(out, "copied permanent:")?;
            out.push_final_branch()?;
            self.copied.display(out)?;
            out.pop_branch();
            out.pop_branch();
            return Ok(());
        };
        out.push_inter_branch()?;
        write!(out, "copied permanent:")?;
        out.push_final_branch()?;
        self.copied.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "exception:")?;
        out.push_final_branch()?;
        exception.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "token kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CopiedPermanentToken {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
