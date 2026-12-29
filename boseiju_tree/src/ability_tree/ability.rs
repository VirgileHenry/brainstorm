pub mod ability_word;
pub mod activated;
pub mod keyword_ability;
pub mod level_band;
pub mod saga_chapter;
pub mod spell;
pub mod statik;
pub mod triggered;
pub mod x_defined;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The ability kind regroups all abilities that can be seen on MTG cards.
/// The different kind of abilities are not abiltities in the MTG ruling sense,
/// but in the "how they are constructed" sense.
///
/// The different kind of abilities are:
/// - Ability word, which is a text ability with a keyword that thematically groups them, such as "landfall".
/// - Keyword, which is a simple keyword that grants a more complicated ability, such as "flying"
/// - Written, which is the standard ability as text.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability", custom_display, kind = AbilityKind)]
pub enum Ability {
    AbilityWord(AbilityWordAbility),
    /// An ability the card names in its own fiction: "Jump — During your turn, ~ has flying."
    FlavorWord(FlavorWordAbility),
    KeywordAbility(KeywordAbility),
    /// A Saga's chapter ability: "I, II — Create a Treasure token."
    SagaChapter(saga_chapter::SagaChapterAbility),
    Written(WrittenAbility),
    /* Appended last so that no already-exported variant id moves. */
    /// An ability whose whole text is the word, with no "— `<ability>`" after it: "Start your
    /// engines!". See `D-202`.
    StandaloneAbilityWord(ability_word::ExpandedAbilityWord),
    /// A Level Up creature's level band: "LEVEL 1-3" and the "4/4" on the line under it.
    /// See `D-207`.
    LevelBand(level_band::LevelBandAbility),
    /// "~ gets -X/-X, where X is your life total." — an ability that defines its own X.
    /// Appended last so that no existing ability id moves. See `D-234`.
    XDefined(x_defined::XDefinedAbility),
}

impl Ability {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::AbilityWord(ability) => ability.display(out),
            Self::FlavorWord(ability) => ability.display(out),
            Self::KeywordAbility(ability) => ability.display(out),
            Self::SagaChapter(ability) => ability.display(out),
            Self::Written(ability) => ability.display(out),
            Self::StandaloneAbilityWord(word) => word.display(out),
            Self::LevelBand(band) => band.display(out),
            Self::XDefined(ability) => ability.display(out),
        }
    }
}

impl Default for Ability {
    fn default() -> Self {
        Self::Written(Default::default())
    }
}

/// A MTG Ability.
///
/// From the comprehensive rules 113:
/// 1. Text on an object that explains what that object does or can do.
/// 2. An activated or triggered ability on the stack. This kind of ability is an object.
///
/// See rule 113, “Abilities,” and section 6, “Spells, Abilities, and Effects.”
///
/// See also <https://mtg.fandom.com/wiki/Ability>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "text ability", custom_display, kind = Ability)]
pub enum WrittenAbility {
    /// A spell abilty, [CR 113.3a]
    Spell(spell::SpellAbility),
    /// An activated abilty, [CR 113.3b]
    Activated(activated::ActivatedAbility),
    /// A triggerd abilty, [CR 113.3c]
    Triggered(triggered::TriggeredAbility),
    /// A static abilty, [CR 113.3d]
    Static(statik::StaticAbility),
}

impl WrittenAbility {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            WrittenAbility::Spell(spell) => spell.display(out)?,
            WrittenAbility::Activated(activated) => activated.display(out)?,
            WrittenAbility::Triggered(triggered) => triggered.display(out)?,
            WrittenAbility::Static(statik) => statik.display(out)?,
        }
        Ok(())
    }
}

impl Default for WrittenAbility {
    fn default() -> Self {
        Self::Spell(Default::default())
    }
}

/// A Keyword Ability.
///
/// From the comprehensive rules:
/// A game term, such as “flying” or “haste,” used as shorthand for a longer
/// ability or group of abilities. See rule 702, “Keyword Abilities.”
///
/// In the tree, keyword abilities are expanded such that they keep the
/// keyword, but also carry the full ability expanded to its actual meaning.
///
/// See also <https://mtg.fandom.com/wiki/Keyword_ability>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct KeywordAbility {
    pub keyword: keyword_ability::ExpandedKeywordAbility,
    pub ability: WrittenAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for KeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::node_kind::NodeKind::KeywordAbilityIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut abilities = arrayvec::ArrayVec::new_const();
        abilities.push(&self.keyword as &dyn Node);
        abilities.push(&self.ability as &dyn Node);
        abilities
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "keyword ability:")?;
        out.push_inter_branch()?;
        write!(out, "keyword: ")?;
        self.keyword.display(out)?;
        out.next_final_branch()?;
        write!(out, "expanded ability: ")?;
        self.ability.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for KeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// An ability word.
///
/// An ability word is a word that thematically groups cards with a common functionality,
/// but has no special meaning in the Comprehensive Rules.
///
/// See also <https://mtg.fandom.com/wiki/Ability_word>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct AbilityWordAbility {
    pub word: ability_word::ExpandedAbilityWord,
    pub ability: WrittenAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for AbilityWordAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::node_kind::NodeKind::AbilityWordAbility
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut abilities = arrayvec::ArrayVec::new_const();
        abilities.push(&self.word as &dyn Node);
        abilities.push(&self.ability as &dyn Node);
        abilities
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "keyword ability:")?;
        out.push_inter_branch()?;
        write!(out, "keyword: ")?;
        self.word.display(out)?;
        out.next_final_branch()?;
        write!(out, "expanded ability: ")?;
        self.ability.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "ability word"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for AbilityWordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// A flavor word.
///
/// A flavor word, like an ability word, is italicized and has no special meaning in the
/// Comprehensive Rules [CR 207.2d]. Unlike an ability word it names *this one card's* ability
/// rather than tying cards together across sets, which is why it is a node of its own rather
/// than a variant of [`ability_word::ExpandedAbilityWord`]. See `D-199`.
///
/// See also <https://mtg.fandom.com/wiki/Flavor_word>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability", label = "flavor word ability:")]
pub struct FlavorWordAbility {
    #[node(label = "flavor word")]
    pub word: boseiju_lexer::terminal::FlavorWord,
    #[node(label = "named ability")]
    pub ability: WrittenAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
