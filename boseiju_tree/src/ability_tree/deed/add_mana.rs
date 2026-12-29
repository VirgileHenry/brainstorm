use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

const MAX_MANA_POSSIBILITIES: usize = MAX_CHILDREN_PER_NODE - 1;

/// Deed to add mana to the mana pool.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddMana<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub possibilities: crate::HeapArrayVec<ManaToAdd, MAX_MANA_POSSIBILITIES>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for AddMana<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::PayMana)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        for mana in self.possibilities.iter() {
            children.push(mana as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "pay mana:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "possiblities:")?;
        for (i, possibility) in self.possibilities.iter().enumerate() {
            if i == self.possibilities.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            possibility.display(out)?;
            out.pop_branch();
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "pay mana imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for AddMana<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for AddMana<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            possibilities: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type AddManaActive = AddMana<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type AddManaPassive = AddMana<crate::ability_tree::quantifier::PassiveQuantifier>;

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "mana to add", label = "mana to add")]
pub enum ManaToAdd {
    AnyColor(ManaToAddOfAnyColor),
    Symbols(ManaToAddSymbols),
    AnyOneColor(ManaToAddOfAnyOneColor),
    /* Appended last so that no existing mana-to-add id moves. */
    ChosenCharacteristic(ManaToAddOfChosenCharacteristic),
    InAnyCombination(ManaToAddInAnyCombination),
}

impl Default for ManaToAdd {
    fn default() -> Self {
        Self::Symbols(Default::default())
    }
}

/// List of mana symbols to add to the mana pool.
///
/// For instance:
/// - {R}
/// - {R}{R}{R}{R}{R}
/// - {B}{R}{G}
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ManaToAddSymbols {
    pub symbols: crate::HeapArrayVec<boseiju_lexer::terminal::ManaSymbol, MAX_CHILDREN_PER_NODE>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ManaToAddSymbols {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaToAddSymbols
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        for symbol in self.symbols.iter() {
            children.push(symbol as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "mana symbols")?;
        out.push_final_branch()?;
        for symbol in self.symbols.iter() {
            symbol.display(out)?;
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "mana to add kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaToAddSymbols {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// A mana of any color to add.
///
/// This is the equivalent of "<amount> mana of any color"
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ManaToAddOfAnyColor {
    pub amount: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ManaToAddOfAnyColor {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaToAddOfAnyColor
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "mana of any color:")?;
        out.push_final_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "mana to add kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaToAddOfAnyColor {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// Several mana, all of a single color of the player's choosing.
///
/// This is the equivalent of "<amount> mana of any one color".
///
/// It is a distinct node from [`ManaToAddOfAnyColor`] because the restriction is
/// real: "add three mana of any one color" produces three mana sharing one
/// color, where "add three mana of any color" lets each mana be any color.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ManaToAddOfAnyOneColor {
    pub amount: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ManaToAddOfAnyOneColor {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaToAddOfAnyOneColor
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "mana of any one color:")?;
        out.push_final_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "mana to add kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaToAddOfAnyOneColor {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// Several mana, all of the characteristic a [`super::choose::Choose`] deed picked out
/// earlier on the card: "add one mana of the chosen color" (Temple of the Dragon Queen),
/// "add {W} or one mana of the chosen color" (Citadel Gate).
///
/// The characteristic is kept rather than assumed, the same way
/// [`crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier`] keeps it
/// on the reader half of every other chosen-characteristic wording. Only the colour is
/// attested here -- mana has no other characteristic a player could be asked to choose --
/// but the three words that name the choice are the three words that name it everywhere
/// else, and reading them the same way is what keeps the two halves of the wording in step.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ManaToAddOfChosenCharacteristic {
    pub amount: crate::ability_tree::number::Number,
    pub characteristic: crate::ability_tree::characteristic::Characteristic,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ManaToAddOfChosenCharacteristic {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaToAddOfChosenCharacteristic
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.characteristic as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "mana of the chosen characteristic:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        self.characteristic.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "mana to add kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaToAddOfChosenCharacteristic {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// Several mana whose colors are chosen one at a time out of a named set.
///
/// This is the equivalent of "<amount> mana in any combination of <colors>": "add two mana in
/// any combination of colors" (Manamorphose and 28 more abilities), "add two mana in any
/// combination of {U}, {B}, and/or {R}" (Relic of Sauron).
///
/// `colors` is the set the choices are made from, which the unrestricted "of colors" spelling
/// fills with all five. It is a distinct node from [`ManaToAddOfAnyColor`] because of that set:
/// "any combination of {R} and/or {G}" is the same free per-mana choice over two colors rather
/// than five, and that is a restriction the colorless node has nowhere to put. It is a distinct
/// node from [`ManaToAddOfAnyOneColor`] for the opposite reason -- there the colors are *not*
/// chosen one at a time, every mana shares the one color the player picks.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ManaToAddInAnyCombination {
    pub amount: crate::ability_tree::number::Number,
    pub colors: crate::ability_tree::colors::Colors,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ManaToAddInAnyCombination {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaToAddInAnyCombination
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.colors as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "mana in any combination of:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        self.colors.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "mana to add kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaToAddInAnyCombination {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
