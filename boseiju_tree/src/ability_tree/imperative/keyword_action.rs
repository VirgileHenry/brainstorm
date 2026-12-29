// mod keyword_to_abilities;

pub mod activate;
pub mod adapt;
pub mod airbend;
pub mod amass;
pub mod attach;
pub mod behold;
pub mod blight;
pub mod bolster;
pub mod cast;
pub mod clash;
pub mod cloak;
pub mod collect_evidence;
pub mod connive;
pub mod convert;
pub mod counter;
pub mod create;
pub mod destroy;
pub mod detain;
pub mod discard;
pub mod discover;
pub mod double;
pub mod earthbend;
pub mod endure;
pub mod exchange;
pub mod exert;
pub mod exile;
pub mod explore;
pub mod fateseal;
pub mod fight;
pub mod goad;
pub mod incubate;
pub mod manifest;
pub mod meld;
pub mod mill;
pub mod monstrosity;
pub mod play;
pub mod plot;
pub mod regenerate;
pub mod reveal;
pub mod sacrifice;
pub mod scry;
pub mod search;
pub mod support;
pub mod surveil;
pub mod suspect;
pub mod tap;
pub mod transform;
pub mod untap;
pub mod vote;
pub mod waterbend;

// pub use keyword_to_abilities::keyword_action_to_abilities;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A Keyword Action.
///
/// From the comprehensive rules:
/// A verb, such as “destroy” or “cast,” used as a game term rather than
/// as its normal English meaning. See rule 701, “Keyword Actions.”
///
/// See also <https://mtg.fandom.com/wiki/Keyword_action>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordAction {
    pub keyword: ExpandedKeywordAction,
    pub ability: crate::ability_tree::ability::spell::SpellAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for KeywordAction {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::KeywordActionIdMarker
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
impl boseiju_span::Spanned for KeywordAction {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for KeywordAction {
    fn default() -> Self {
        Self {
            keyword: Default::default(),
            ability: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// This is basically a 1-1 copy of the [`mtg_data::KeywordAbility`],
/// expect all keyword abilities required additional text also have this text.
///
/// For instance, "Ward" on its own isn't truly a keyword abilty: It's "ward: pay 2 life".
///
/// Fixme: destroy shall be here, and the imperative is to move a creature from battlefield to graveyard.
/// We shall ensure the thing gets the state "destroyed", so indestructible can be written as
/// "event cant happen" -> "creature has state" -> "destroyed"
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "keyword ability", label = "keyword ability:", kind = ExpandedKeywordAbilityIdMarker)]
pub enum ExpandedKeywordAction {
    Adapt(adapt::AdaptKeywordAction),
    Airbend(airbend::AirbendKeywordAction),
    Amass(amass::AmassKeywordAction),
    Attach(attach::AttachKeywordAction),
    Behold(behold::BeholdKeywordAction),
    Blight(blight::BlightKeywordAction),
    Bolster(bolster::BolsterKeywordAction),
    Cast(cast::CastKeywordAction),
    Clash(clash::ClashKeywordAction),
    Cloak(cloak::CloakKeywordAction),
    CollectEvidence(collect_evidence::CollectEvidenceKeywordAction),
    Connive(connive::ConniveKeywordAction),
    Convert(convert::ConvertKeywordAction),
    Counter(counter::CounterKeywordAction),
    Create(create::CreateKeywordAction),
    Destroy(destroy::DestroyKeywordAction),
    Detain(detain::DetainKeywordAction),
    Discard(discard::DiscardKeywordAction),
    Discover(discover::DiscoverKeywordAction),
    Earthbend(earthbend::EarthbendKeywordAction),
    Endure(endure::EndureKeywordAction),
    Exert(exert::ExertKeywordAction),
    Exile(exile::ExileKeywordAction),
    Explore(explore::ExploreKeywordAction),
    Fateseal(fateseal::FatesealKeywordAction),
    Goad(goad::GoadKeywordAction),
    Incubate(incubate::IncubateKeywordAction),
    Manifest(manifest::ManifestKeywordAction),
    Mill(mill::MillKeywordAction),
    Monstrosity(monstrosity::MonstrosityKeywordAction),
    Play(play::PlayKeywordAction),
    Plot(plot::PlotKeywordAction),
    Regenerate(regenerate::RegenerateKeywordAction),
    Reveal(reveal::RevealKeywordAction),
    Sacrifice(sacrifice::SacrificeKeywordAction),
    Scry(scry::ScryKeywordAction),
    Search(search::SearchKeywordAction),
    Standalone(StandaloneKeywordAction),
    Support(support::SupportKeywordAction),
    Surveil(surveil::SurveilKeywordAction),
    Suspect(suspect::SuspectKeywordAction),
    Tap(tap::TapKeywordAction),
    Transform(transform::TransformKeywordAction),
    Untap(untap::UntapKeywordAction),
    Waterbend(waterbend::WaterbendKeywordAction),
}

impl Default for ExpandedKeywordAction {
    fn default() -> Self {
        Self::Standalone(Default::default())
    }
}

/// Wrapper around the mtg type for the standalone keyword ability.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneKeywordAction {
    pub keyword_action: boseiju_lexer::terminal::StandaloneKeywordAction,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for StandaloneKeywordAction {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ExpandedKeywordAction(self.keyword_action.clone())
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let child_id = crate::NodeKind::ExpandedKeywordAction(self.keyword_action.clone());
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "standalone: {}", self.keyword_action)
    }

    fn node_tag(&self) -> &'static str {
        "standalone keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for StandaloneKeywordAction {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for StandaloneKeywordAction {
    /* `id()` indexes `StandaloneKeywordAction`, so `COUNT` and `name_from_id` are its too (D-200). */
    const COUNT: usize = boseiju_lexer::terminal::StandaloneKeywordAction::COUNT;
    fn id(&self) -> usize {
        self.keyword_action.id()
    }
    fn name_from_id(id: usize) -> &'static str {
        boseiju_lexer::terminal::StandaloneKeywordAction::name_from_id(id)
    }
}

impl Default for StandaloneKeywordAction {
    fn default() -> Self {
        Self {
            keyword_action: boseiju_lexer::terminal::StandaloneKeywordAction::Investigate,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
