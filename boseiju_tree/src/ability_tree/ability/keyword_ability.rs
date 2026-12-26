mod affinity;
mod afterlife;
mod annihilator;
mod backup;
mod bestow;
mod blitz;
mod bloodthirst;
mod bushido;
mod cleave;
mod cost;
mod crew;
mod cumulative_upkeep;
mod cycling;
mod dash;
mod disguise;
mod echo;
mod enchant;
mod enchant_player;
mod equip;
mod fabricate;
mod flashback;
mod freerunning;
mod kicker;
mod megamorph;
mod morph;
mod ninjutsu;
mod numeric;
mod numeric_cost;
mod outlast;
mod prototype;
mod protection;
mod rampage;
mod reconfigure;
mod reinforce;
mod renown;
mod ripple;
mod surge;
mod suspend;
mod vanishing;
mod ward;
mod warp;

pub use affinity::AffinityKeywordAbility;
pub use afterlife::AfterlifeKeywordAbility;
pub use annihilator::AnnihilatorKeywordAbility;
pub use backup::BackupKeywordAbility;
pub use bestow::BestowKeywordAbility;
pub use blitz::BlitzKeywordAbility;
pub use bloodthirst::BloodthirstKeywordAbility;
pub use bushido::BushidoKeywordAbility;
pub use cleave::CleaveKeywordAbility;
pub use cost::CostKeywordAbility;
pub use crew::CrewKeywordAbility;
pub use cumulative_upkeep::CumulativeUpkeepKeywordAbility;
pub use cycling::CyclingKeywordAbility;
pub use dash::DashKeywordAbility;
pub use disguise::DisguiseKeywordAbility;
pub use echo::EchoKeywordAbility;
pub use enchant::EnchantKeywordAbility;
pub use enchant_player::EnchantPlayerKeywordAbility;
pub use equip::EquipKeywordAbility;
pub use fabricate::FabricateKeywordAbility;
pub use flashback::FlashbackKeywordAbility;
pub use freerunning::FreerunningKeywordAbility;
pub use kicker::KickerKeywordAbility;
pub use megamorph::MegamorphKeywordAbility;
pub use morph::MorphKeywordAbility;
pub use ninjutsu::NinjutsuKeywordAbility;
pub use numeric::NumericKeywordAbility;
pub use numeric_cost::NumericCostKeywordAbility;
pub use outlast::OutlastKeywordAbility;
pub use prototype::PrototypeKeywordAbility;
pub use protection::ProtectionKeywordAbility;
pub use protection::ProtectionQuality;
pub use rampage::RampageKeywordAbility;
pub use reconfigure::ReconfigureKeywordAbility;
pub use reinforce::ReinforceKeywordAbility;
pub use renown::RenownKeywordAbility;
pub use ripple::RippleKeywordAbility;
pub use surge::SurgeKeywordAbility;
pub use suspend::SuspendKeywordAbility;
pub use vanishing::VanishingKeywordAbility;
pub use ward::WardKeywordAbility;
pub use warp::WarpKeywordAbility;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// This is basically a 1-1 copy of the [`mtg_data::KeywordAbility`],
/// expect all keyword abilities required additional text also have this text.
///
/// For instance, "Ward" on its own isn't truly a keyword abilty: It's "ward: pay 2 life".
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "keyword ability", label = "keyword ability:", kind = ExpandedKeywordAbilityIdMarker)]
pub enum ExpandedKeywordAbility {
    Affinity(AffinityKeywordAbility),
    Afterlife(AfterlifeKeywordAbility),
    Annihilator(AnnihilatorKeywordAbility),
    Backup(BackupKeywordAbility),
    Bestow(BestowKeywordAbility),
    Blitz(BlitzKeywordAbility),
    Bloodthirst(BloodthirstKeywordAbility),
    Bushido(BushidoKeywordAbility),
    Cleave(CleaveKeywordAbility),
    Crew(CrewKeywordAbility),
    CumulativeUpkeep(CumulativeUpkeepKeywordAbility),
    Cycling(CyclingKeywordAbility),
    Dash(DashKeywordAbility),
    Disguise(DisguiseKeywordAbility),
    Echo(EchoKeywordAbility),
    Enchant(EnchantKeywordAbility),
    Equip(EquipKeywordAbility),
    Fabricate(FabricateKeywordAbility),
    Flashback(FlashbackKeywordAbility),
    Freerunning(FreerunningKeywordAbility),
    Kicker(KickerKeywordAbility),
    Megamorph(MegamorphKeywordAbility),
    Morph(MorphKeywordAbility),
    Ninjutsu(NinjutsuKeywordAbility),
    Outlast(OutlastKeywordAbility),
    Prototype(PrototypeKeywordAbility),
    Rampage(RampageKeywordAbility),
    Reinforce(ReinforceKeywordAbility),
    Reconfigure(ReconfigureKeywordAbility),
    Renown(RenownKeywordAbility),
    Ripple(RippleKeywordAbility),
    Standalone(StandaloneKeywordAbility),
    Surge(SurgeKeywordAbility),
    Suspend(SuspendKeywordAbility),
    Vanishing(VanishingKeywordAbility),
    Ward(WardKeywordAbility),
    Warp(WarpKeywordAbility),
    /* Appended last so that no already-exported variant id moves. */
    Numeric(NumericKeywordAbility),
    Cost(CostKeywordAbility),
    Protection(ProtectionKeywordAbility),
    EnchantPlayer(EnchantPlayerKeywordAbility),
    NumericCost(NumericCostKeywordAbility),
}

impl Default for ExpandedKeywordAbility {
    fn default() -> Self {
        Self::Standalone(Default::default())
    }
}

/// Wrapper around the mtg type for the standalone keyword ability.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneKeywordAbility {
    pub keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for StandaloneKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ExpandedKeywordAbility(self.keyword_ability.clone())
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let child_id = crate::NodeKind::ExpandedKeywordAbility(self.keyword_ability.clone());
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "standalone: {}", self.keyword_ability)
    }

    fn node_tag(&self) -> &'static str {
        "standalone keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for StandaloneKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for StandaloneKeywordAbility {
    const COUNT: usize = boseiju_lexer::terminal::StandaloneKeywordAbility::COUNT;
    fn id(&self) -> usize {
        self.keyword_ability.id()
    }
    fn name_from_id(id: usize) -> &'static str {
        boseiju_lexer::terminal::StandaloneKeywordAbility::name_from_id(id)
    }
}

impl Default for StandaloneKeywordAbility {
    fn default() -> Self {
        Self {
            keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility::Haste,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
