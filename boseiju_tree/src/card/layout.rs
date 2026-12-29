mod normal;
mod single_faced;
mod token;

pub use normal::NormalLayout;
pub use single_faced::SingleFacedLayout;
pub use token::TokenLayout;

/// Grouping of functions common to all layouts
pub trait LayoutImpl: Sized {
    fn card_types(&self) -> crate::ability_tree::type_line::SimplifiedCardTypes;
    fn mana_value(&self) -> usize;
}

/// All the layouts of Magic: The Gathering for playable cards.
#[derive(idris_derive::Idris)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    Normal { layout: NormalLayout },
    Split {},
    Flip {},
    Transform {},
    ModalDfc {},
    Meld {},
    Leveler { layout: SingleFacedLayout },
    Class { layout: SingleFacedLayout },
    Case { layout: SingleFacedLayout },
    Adventure {},
    Mutate { layout: SingleFacedLayout },
    Prototype { layout: SingleFacedLayout },
    Battle {},
    Planar {},
    Scheme {},
    Vanguard {},
    Token { layout: TokenLayout },
    DoubleFaced {},
    Emblem {},
    /* Appended last so that no existing layout id moves. A Saga is the one single faced frame
     * this enum had no variant for at all. */
    Saga { layout: SingleFacedLayout },
}

impl Layout {
    pub fn layout_id(&self) -> usize {
        use idris::Idris;
        self.id()
    }

    pub fn root(&self) -> &dyn crate::Node {
        match self {
            Self::Normal { layout } => layout,
            Self::Split {} => unimplemented!(),
            Self::Flip {} => unimplemented!(),
            Self::Transform {} => unimplemented!(),
            Self::ModalDfc {} => unimplemented!(),
            Self::Meld {} => unimplemented!(),
            Self::Leveler { layout } => layout,
            Self::Class { layout } => layout,
            Self::Case { layout } => layout,
            Self::Adventure {} => unimplemented!(),
            Self::Mutate { layout } => layout,
            Self::Prototype { layout } => layout,
            Self::Battle {} => unimplemented!(),
            Self::Planar {} => unimplemented!(),
            Self::Scheme {} => unimplemented!(),
            Self::Vanguard {} => unimplemented!(),
            Self::Token { layout } => layout,
            Self::DoubleFaced {} => unimplemented!(),
            Self::Emblem {} => unimplemented!(),
            Self::Saga { layout } => layout,
        }
    }

    pub fn mana_value(&self) -> usize {
        match self {
            Self::Normal { layout } => layout.mana_value(),
            Self::Split {} => 0,
            Self::Flip {} => 0,
            Self::Transform {} => 0,
            Self::ModalDfc {} => 0,
            Self::Meld {} => 0,
            Self::Leveler { layout } => layout.mana_value(),
            Self::Class { layout } => layout.mana_value(),
            Self::Case { layout } => layout.mana_value(),
            Self::Adventure {} => 0,
            Self::Mutate { layout } => layout.mana_value(),
            Self::Prototype { layout } => layout.mana_value(),
            Self::Battle {} => 0,
            Self::Planar {} => 0,
            Self::Scheme {} => 0,
            Self::Vanguard {} => 0,
            Self::Token { layout } => layout.mana_value(),
            Self::DoubleFaced {} => 0,
            Self::Emblem {} => 0,
            Self::Saga { layout } => layout.mana_value(),
        }
    }

    pub fn card_types(&self) -> crate::ability_tree::type_line::SimplifiedCardTypes {
        match self {
            Self::Normal { layout } => layout.card_types(),
            Self::Split {} => Default::default(),
            Self::Flip {} => Default::default(),
            Self::Transform {} => Default::default(),
            Self::ModalDfc {} => Default::default(),
            Self::Meld {} => Default::default(),
            Self::Leveler { layout } => layout.card_types(),
            Self::Class { layout } => layout.card_types(),
            Self::Case { layout } => layout.card_types(),
            Self::Adventure {} => Default::default(),
            Self::Mutate { layout } => layout.card_types(),
            Self::Prototype { layout } => layout.card_types(),
            Self::Battle {} => Default::default(),
            Self::Planar {} => Default::default(),
            Self::Scheme {} => Default::default(),
            Self::Vanguard {} => Default::default(),
            Self::Token { layout } => layout.card_types(),
            Self::DoubleFaced {} => Default::default(),
            Self::Emblem {} => Default::default(),
            Self::Saga { layout } => layout.card_types(),
        }
    }
}
