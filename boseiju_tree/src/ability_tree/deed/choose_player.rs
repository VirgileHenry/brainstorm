use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The player a [`ChoosePlayer`] deed picks out.
///
/// The chooser's voice and the chosen player's are independent of each other, which is why
/// this is a node of its own rather than the deed's own quantifier: "choose target
/// opponent." has an elided "you" choosing a *targeted* player, while "each player chooses
/// an opponent." has a passively counted chooser picking an untargeted one. Both wordings
/// are in the corpus, and the deed is generic over the chooser, so the chosen player has to
/// carry which of the two kinds of quantifier counted it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "player", label = "chosen player:")]
pub enum ChosenPlayer {
    /// "choose target opponent.", "choose target player."
    Active(crate::ability_tree::player::ActivePlayerReference),
    /// "choose an opponent.", "choose a player."
    Passive(crate::ability_tree::player::PassivePlayerReference),
}

impl Default for ChosenPlayer {
    fn default() -> Self {
        Self::Passive(Default::default())
    }
}

/// Deed for choosing a *player*: "choose an opponent", "as ~ enters, choose a player",
/// "each player chooses an opponent".
///
/// This is the sibling of [`super::choose::Choose`], which picks a characteristic. A
/// player is not a characteristic of anything -- it is an entity of the game, named the
/// same way every other player reference is -- so the choice it records is a player
/// reference and not a
/// [`crate::ability_tree::characteristic::Characteristic`]. The eligible players matter:
/// "choose an opponent" and "choose a player" are different choices, and only the
/// reference says which.
///
/// The rest of the card reads the choice back as "the chosen player".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoosePlayer<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    /// Who makes the choice. Elided to "you" by the bare imperative "choose an opponent."
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    /// The player being chosen.
    pub chosen: ChosenPlayer,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for ChoosePlayer<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::ChoosePlayer)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.chosen as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "choose player:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "chosen:")?;
        out.push_final_branch()?;
        self.chosen.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "choose player"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for ChoosePlayer<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for ChoosePlayer<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            chosen: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type ChoosePlayerActive = ChoosePlayer<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type ChoosePlayerPassive = ChoosePlayer<crate::ability_tree::quantifier::PassiveQuantifier>;
