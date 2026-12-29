pub mod creature_power_toughness_modifier;
pub mod object_gain_ability;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A modification to an object.
///
/// Fixme: some of those only works on creatures, they should be properly separated
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object modification:", kind = ObjectAbilitiesMod)]
pub enum ObjectMod {
    /// Fixme: some of these are only for creatures
    CreaturePowerToughness(creature_power_toughness_modifier::CreaturePowerToughnessModifier),
    GainAbility(ObjectGainAbility),
    /* Appended last so that no already-exported node kind id moves. */
    SetColors(ObjectSetColors),
    SetLandType(ObjectSetLandType),
    SetChosenCharacteristic(ObjectSetChosenCharacteristic),
    /* "enchanted creature loses flying.", "this creature loses defender until end of turn." */
    LoseAbility(ObjectLoseAbility),
    /* "creatures lose all abilities.", "target creature loses all abilities." */
    LoseAllAbilities(ObjectLoseAllAbilities),
    /* "enchanted creature is a Zombie in addition to its other types." */
    SetCreatureType(ObjectSetCreatureType),
    /* "target land becomes an artifact in addition to its other types.", the card-type sibling
     * of the two type changes above. */
    SetCardType(ObjectSetCardType),
    /* "target land becomes a 3/3 Elemental creature until end of turn." -- a whole type line at
     * once, which none of the three single-type changes above can carry. */
    SetTypeLine(ObjectSetTypeLine),
    /* "enchanted permanent is legendary.", "except it isn't legendary." -- the supertype row of
     * the type line, which is the one row none of the four type changes above names. */
    SetSupertype(ObjectSetSupertype),
}

impl Default for ObjectMod {
    fn default() -> Self {
        Self::CreaturePowerToughness(Default::default())
    }
}

/// An object modification that grants a new ability to that object.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ObjectGainAbility {
    pub ability: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ObjectGainAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ObjectGainAbility
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.ability as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "object gains ability:")?;
        out.push_final_branch()?;
        self.ability.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "object gain ability modification"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ObjectGainAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// An object modification that takes an ability away from that object.
///
/// The negative of [`ObjectGainAbility`], and the same shape: "enchanted creature loses flying."
/// (Grounded), "{4}: this creature loses defender until end of turn." (Tidewater Minion),
/// "target creature loses protection from black until end of turn." (Cephalid Snitch). Removing
/// an ability is a continuous effect over the object in the same layer as granting one
/// [CR 613.1f], so it is a modification of the object and not a deed done to it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object loses ability")]
#[derive(Default)]
pub struct ObjectLoseAbility {
    pub ability: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// An object modification that takes *every* ability away from that object.
///
/// "creatures lose all abilities." (Dress Down), "until end of turn, target creature loses all
/// abilities and has base power and toughness 0/1." (Humble). The corpus writes it 86 times and
/// it is not [`ObjectLoseAbility`] over a list: the effect names no ability at all, it names the
/// whole set, including abilities the object has not been granted yet when the effect is created
/// [CR 613.1f]. There is therefore nothing underneath to hold.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object loses all abilities")]
#[derive(Default)]
pub struct ObjectLoseAllAbilities {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// An object modification that sets the object's colors.
///
/// "target creature becomes blue until end of turn." replaces the colors the object had rather
/// than adding to them [CR 613.1d, layer 5], which is why this carries the whole [`Colors`] set
/// and not one color: "becomes white and blue" names two, and "becomes colorless" names none.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object becomes colors")]
#[derive(Default)]
pub struct ObjectSetColors {
    pub colors: crate::ability_tree::colors::Colors,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// An object modification that gives the object a land type.
///
/// Changing an object's types is a continuous effect over that object [CR 613.1d, layer 4], the
/// layer right above the colors [`ObjectSetColors`] sets, so it is the same kind of modification
/// written with a different complement: "target land becomes a Swamp until end of turn."
/// (Slimy Kavu) next to "target land becomes black until end of turn."
///
/// The two variants are the two things Oracle text can mean by it, and they are not the same game
/// action. A land type written on its own *replaces* the land types the object had and takes away
/// the mana abilities that came with them [CR 305.7], which is the whole point of Evil Presence
/// and Convincing Mirage; "in addition to its other land types" says instead that the object keeps
/// what it had, which is the whole point of Urborg, Tomb of Yawgmoth. A single node with the
/// phrase dropped would read the first as the second.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetLandType {
    /// "enchanted land is a Swamp." — the type replaces the types the object had.
    Replacing(boseiju_lexer::terminal::LandSubtype),
    /// "each land is a Swamp in addition to its other land types." — the type is added to them.
    InAdditionToOtherTypes(boseiju_lexer::terminal::LandSubtype),
}

impl ObjectSetLandType {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Replacing(_) => write!(out, "object becomes land type:")?,
            Self::InAdditionToOtherTypes(_) => write!(out, "object becomes land type in addition to its others:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::Replacing(child) | Self::InAdditionToOtherTypes(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    /// The same land type, read as added to the object's other types rather than replacing them.
    ///
    /// Applying the phrase to a modification that already carries it is the same modification, so
    /// this is idempotent rather than an error: a reduction that can fail would fail the whole
    /// card, and "in addition to its other types" twice over means no more than once.
    pub fn in_addition_to_other_types(&self) -> Self {
        match self {
            Self::Replacing(subtype) | Self::InAdditionToOtherTypes(subtype) => Self::InAdditionToOtherTypes(*subtype),
        }
    }
}

impl Default for ObjectSetLandType {
    fn default() -> Self {
        Self::Replacing(Default::default())
    }
}

/// An object modification that gives the object a creature type.
///
/// The same layer-4 type change [`ObjectSetLandType`] records, written with a creature subtype
/// instead of a land one: "enchanted creature is a Zombie in addition to its other types."
/// (Unholy Indenture and a long tail of Auras and Equipment), "equipped creature is a Knight in
/// addition to its other types." The two kinds of type are kept apart rather than merged into one
/// subtype node because a land type carries mana abilities with it [CR 305.7] and a creature type
/// carries nothing, so what the `Replacing` variant *does* to the object differs; sharing the
/// node would make the distinction unreadable from the tree.
///
/// The variants are the two readings `ObjectSetLandType`'s are, for the same reason: a type
/// written bare replaces the object's subtypes, and "in addition to its other types" says it is
/// added to them. The corpus writes the second far more often here than it does for lands --
/// "in addition to its other types" and "in addition to its other creature types" are the same
/// sentence, the second naming the type-line row the first leaves implicit.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetCreatureType {
    /// "target creature is a Zombie." — the type replaces the subtypes the object had.
    Replacing(boseiju_lexer::terminal::CreatureSubtype),
    /// "enchanted creature is a Zombie in addition to its other types." — added to them.
    InAdditionToOtherTypes(boseiju_lexer::terminal::CreatureSubtype),
}

impl ObjectSetCreatureType {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Replacing(_) => write!(out, "object becomes creature type:")?,
            Self::InAdditionToOtherTypes(_) => write!(out, "object becomes creature type in addition to its others:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::Replacing(child) | Self::InAdditionToOtherTypes(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    /// The same creature type, read as added to the object's other types rather than replacing
    /// them. Idempotent for the reason [`ObjectSetLandType::in_addition_to_other_types`] is.
    pub fn in_addition_to_other_types(&self) -> Self {
        match self {
            Self::Replacing(subtype) | Self::InAdditionToOtherTypes(subtype) => Self::InAdditionToOtherTypes(*subtype),
        }
    }
}

impl Default for ObjectSetCreatureType {
    fn default() -> Self {
        Self::Replacing(Default::default())
    }
}

/// An object modification that gives the object a *card* type.
///
/// The third complement of the layer-4 type change [`ObjectSetLandType`] and
/// [`ObjectSetCreatureType`] record, and the one that names a row of the type line rather than a
/// subtype of it: "target land becomes an artifact in addition to its other types."
/// (Liquimetal Coating and its reprints), "all permanents are artifacts in addition to their
/// other types." (Mycosynth Lattice), "enchanted permanent is a creature in addition to its other
/// types." A card type is kept apart from the two subtype nodes for the same reason they are kept
/// apart from each other: becoming an artifact adds a row to the type line and changes which
/// spells can affect the object, where becoming a Zombie only changes a subtype, so one node
/// would make the difference unreadable from the tree.
///
/// The variants are the two readings its siblings have. Only `InAdditionToOtherTypes` has a rule
/// today, and deliberately: every one of the thirty-odd card-type changes in the corpus writes
/// the phrase, and a bare "<verb> a <card type>" complement would add a derivation over every
/// "a creature" and "an artifact" in the corpus -- tens of thousands of them -- for a reading
/// Oracle text does not use in this construction. `Replacing` is kept so that the node reads the
/// same as its siblings and so that a wording which does mean it has somewhere to go.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetCardType {
    /// "target permanent is an artifact." — the type replaces the types the object had.
    Replacing(boseiju_lexer::terminal::CardType),
    /// "target land becomes an artifact in addition to its other types." — added to them.
    InAdditionToOtherTypes(boseiju_lexer::terminal::CardType),
}

impl ObjectSetCardType {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Replacing(_) => write!(out, "object becomes card type:")?,
            Self::InAdditionToOtherTypes(_) => write!(out, "object becomes card type in addition to its others:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::Replacing(child) | Self::InAdditionToOtherTypes(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    /// The same card type, read as added to the object's other types rather than replacing them.
    /// Idempotent for the reason [`ObjectSetLandType::in_addition_to_other_types`] is.
    pub fn in_addition_to_other_types(&self) -> Self {
        match self {
            Self::Replacing(card_type) | Self::InAdditionToOtherTypes(card_type) => Self::InAdditionToOtherTypes(*card_type),
        }
    }
}

impl Default for ObjectSetCardType {
    fn default() -> Self {
        Self::Replacing(Default::default())
    }
}

/// An object modification that gives the object a whole type line at once.
///
/// The animation wording: "target land becomes a 3/3 Elemental creature until end of turn."
/// (Animate Land and its long tail), "{2}: this artifact becomes a 4/4 green Bear artifact
/// creature until end of turn." (Chimeric Staff and the other chimerics), "enchanted land is a
/// 5/6 green Treefolk creature." (Living Terrain). It is the layer-4 type change
/// [`ObjectSetCardType`] and [`ObjectSetCreatureType`] record, written with a *complete* type
/// line as its complement instead of one type: "Golem artifact creature" names a creature
/// subtype and two card types in one breath, and "Human Soldier creature" names two subtypes.
///
/// None of the three single-type modifications can carry that. Splitting the phrase into one
/// `Replacing` modification per type would say that the object's types are replaced once per
/// type named, where the sentence says the object's types *are* this line; and
/// `ObjectSetCardType` holds a single [`boseiju_lexer::terminal::CardType`], so even "artifact
/// creature" has nowhere to go. A [`crate::ability_tree::type_line::TypeLine`] is the thing the
/// phrase denotes and the thing the card's own type line is already recorded as, so it is what
/// this carries.
///
/// What it deliberately does *not* carry is the rest of the animation. "a 3/3 green Elemental
/// creature" also sets power and toughness (layer 7b) and colors (layer 5), and the tree already
/// has a modification for each: [`creature_power_toughness_modifier::CreaturePowerToughnessModifier`]
/// over a `PowerToughnessModifiers::Set` and [`ObjectSetColors`]. One animation is therefore a
/// [`super::ObjectModsEffect`] with two or three modifications in its list, which is what that
/// list is for, and a wording that names no color simply contributes no `ObjectSetColors` --
/// where a colors field on this node would have had to read "becomes a 3/3 creature" as
/// "becomes colorless".
///
/// The two variants are the two readings its three single-type siblings have, and the corpus
/// writes both: "target land becomes a 3/3 creature until end of turn." replaces the types the
/// object had, where "target land becomes a 3/3 creature that's still a land." and "it becomes a
/// 3/3 Spirit creature in addition to its other types." say the line is *added* to them. Those
/// two clauses are the same statement written two ways -- "still a land" names the type the
/// object keeps and "its other types" leaves it implicit -- and neither needs to record which
/// type that is, because the object reference the effect modifies already said it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetTypeLine {
    /// "target land becomes a 3/3 creature." — the line replaces the rows it *names*, and says
    /// nothing about the rows it does not [CR 205.1a]. So a line that names only subtypes --
    /// "this creature becomes a Human Warrior with base power and toughness 3/3." -- means "its
    /// creature types become exactly these" and leaves its card types alone, and a line that
    /// names card types replaces those. "Target land becomes a 3/3 creature." does make the land
    /// stop being a land, but that follows from the *card type* row being replaced, not from the
    /// subtype row of the line being empty. See `D-198`.
    Replacing(crate::ability_tree::type_line::TypeLine),
    /// "target land becomes a 3/3 creature that's still a land." — added to them.
    InAdditionToOtherTypes(crate::ability_tree::type_line::TypeLine),
}

impl ObjectSetTypeLine {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Replacing(_) => write!(out, "object becomes type line:")?,
            Self::InAdditionToOtherTypes(_) => write!(out, "object becomes type line in addition to its others:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::Replacing(child) | Self::InAdditionToOtherTypes(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    /// The same type line, read as added to the object's other types rather than replacing them.
    /// Idempotent for the reason [`ObjectSetLandType::in_addition_to_other_types`] is.
    pub fn in_addition_to_other_types(&self) -> Self {
        match self {
            Self::Replacing(type_line) | Self::InAdditionToOtherTypes(type_line) => {
                Self::InAdditionToOtherTypes(type_line.clone())
            }
        }
    }
}

impl Default for ObjectSetTypeLine {
    fn default() -> Self {
        Self::Replacing(Default::default())
    }
}

/// An object modification that sets a characteristic the sentence *names* instead of spelling
/// out: "this creature is the chosen color." (Alloy Golem), "target land becomes the basic land
/// type of your choice until end of turn." (Reef Shaman), "this creature becomes the creature
/// type of your choice." (the shapeshifter wordings).
///
/// It is the same layer-4 and layer-5 modification [`ObjectSetLandType`] and [`ObjectSetColors`]
/// build, written with an indirect complement, so the characteristic it sets is the only thing it
/// carries: *which* color or type is not in the text at all, and the tree has nothing to put
/// there.
///
/// The two variants are the two ways the text points at that characteristic, and they are not
/// interchangeable. "the chosen color" refers back to a choice some earlier ability already made
/// ("as this creature enters, choose a color."), so the characteristic is already fixed when this
/// modification applies; "the color of your choice" makes the choice as the effect is applied,
/// which is why the same activated ability can be used twice for two different colors.
/// Collapsing them would read Alloy Golem as Tidal Visionary.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetChosenCharacteristic {
    /// "this creature is the chosen color." — the characteristic an earlier ability chose.
    PreviouslyChosen(crate::ability_tree::characteristic::Characteristic),
    /// "target creature becomes the color of your choice." — chosen as the effect applies.
    OfYourChoice(crate::ability_tree::characteristic::Characteristic),
}

impl ObjectSetChosenCharacteristic {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::PreviouslyChosen(_) => write!(out, "object becomes the chosen:")?,
            Self::OfYourChoice(_) => write!(out, "object becomes, its controller choosing:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::PreviouslyChosen(child) | Self::OfYourChoice(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }
}

impl Default for ObjectSetChosenCharacteristic {
    fn default() -> Self {
        Self::PreviouslyChosen(Default::default())
    }
}

/// An object modification that says whether the object has a supertype.
///
/// "enchanted permanent is legendary." (In Bolas's Clutches), "enchanted land is snow."
/// (Glittering Frost), "create a token that's a copy of target creature, except it isn't
/// legendary." (Helm of the Host and the long tail of copy effects), "~ isn't legendary if it's
/// a token." (Aeve, Progenitor Ooze).
///
/// A supertype is a row of the type line [CR 205.4] and setting it is the same layer-4 continuous
/// effect [`ObjectSetCardType`] and [`ObjectSetCreatureType`] record, so this is their fifth
/// sibling rather than anything new. It is a node of its own and not a reading of one of theirs
/// for the reason they are kept apart from each other: `ObjectSetCardType` holds a
/// [`boseiju_lexer::terminal::CardType`] and `ObjectSetCreatureType` a creature subtype, so a
/// supertype has nowhere to go in either, and [`ObjectSetTypeLine`] carries a whole
/// [`crate::ability_tree::type_line::TypeLine`], which would read "enchanted permanent is
/// legendary." as a line that replaces the permanent's card types with none.
///
/// **Why the two variants are polarity and not the siblings' replacing/adding pair.** A supertype
/// is never written as replacing the object's other supertypes -- "is legendary" adds Legendary
/// to whatever the object already has -- so there is nothing for a `Replacing` variant to mean.
/// What the corpus does write, and writes more often than the positive, is the *removal*: the
/// copy effects say "except it isn't legendary" precisely because the copy would otherwise have
/// the supertype it is copying [CR 707.9], and a node that could only record the positive would
/// read Helm of the Host as In Bolas's Clutches.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", custom_display)]
pub enum ObjectSetSupertype {
    /// "enchanted permanent is legendary." — the object has the supertype.
    Having(boseiju_lexer::terminal::Supertype),
    /// "except it isn't legendary." — the object does not have it.
    NotHaving(boseiju_lexer::terminal::Supertype),
}

impl ObjectSetSupertype {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Having(_) => write!(out, "object becomes supertype:")?,
            Self::NotHaving(_) => write!(out, "object stops being supertype:")?,
        }
        out.push_final_branch()?;
        match self {
            Self::Having(child) | Self::NotHaving(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    /// The same supertype, read as one the object does *not* have.
    ///
    /// The negation may be written on the verb ("isn't legendary") or on the complement ("is not
    /// legendary"), and only the second is visible to the rule that builds this node, so the
    /// first has to apply it afterwards. Negating a modification that is already negated is the
    /// same modification rather than an error, for the reason
    /// [`ObjectSetLandType::in_addition_to_other_types`] is idempotent: a reduction that can fail
    /// fails the whole card, and no sentence writes "isn't not legendary".
    pub fn negated(&self) -> Self {
        match self {
            Self::Having(supertype) | Self::NotHaving(supertype) => Self::NotHaving(*supertype),
        }
    }
}

impl Default for ObjectSetSupertype {
    fn default() -> Self {
        Self::Having(Default::default())
    }
}
