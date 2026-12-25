#[derive(idris_derive::Idris)]
#[idris(repr = usize)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Format {
    Alchemy,
    Brawl,
    Commander,
    Competitivebrawl,
    Duel,
    Future,
    Gladiator,
    Historic,
    Legacy,
    Modern,
    Oathbreaker,
    Oldschool,
    Pauper,
    Paupercommander,
    Penny,
    Pioneer,
    Predh,
    Premodern,
    Standard,
    Standardbrawl,
    Timeless,
    Tlr,
    Vintage,
}

impl std::str::FromStr for Format {
    type Err = crate::ParsingError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "alchemy" => Ok(Self::Alchemy),
            "brawl" => Ok(Self::Brawl),
            "commander" => Ok(Self::Commander),
            "competitivebrawl" => Ok(Self::Competitivebrawl),
            "duel" => Ok(Self::Duel),
            "future" => Ok(Self::Future),
            "gladiator" => Ok(Self::Gladiator),
            "historic" => Ok(Self::Historic),
            "legacy" => Ok(Self::Legacy),
            "modern" => Ok(Self::Modern),
            "oathbreaker" => Ok(Self::Oathbreaker),
            "oldschool" => Ok(Self::Oldschool),
            "pauper" => Ok(Self::Pauper),
            "paupercommander" => Ok(Self::Paupercommander),
            "penny" => Ok(Self::Penny),
            "pioneer" => Ok(Self::Pioneer),
            "predh" => Ok(Self::Predh),
            "premodern" => Ok(Self::Premodern),
            "standard" => Ok(Self::Standard),
            "standardbrawl" => Ok(Self::Standardbrawl),
            "timeless" => Ok(Self::Timeless),
            "tlr" => Ok(Self::Tlr),
            "vintage" => Ok(Self::Vintage),
            _ => Err(crate::ParsingError {
                item: "Format",
                message: "provided source does not match",
            }),
        }
    }
}

impl Format {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Alchemy => "alchemy",
            Self::Brawl => "brawl",
            Self::Commander => "commander",
            Self::Competitivebrawl => "competitivebrawl",
            Self::Duel => "duel",
            Self::Future => "future",
            Self::Gladiator => "gladiator",
            Self::Historic => "historic",
            Self::Legacy => "legacy",
            Self::Modern => "modern",
            Self::Oathbreaker => "oathbreaker",
            Self::Oldschool => "oldschool",
            Self::Pauper => "pauper",
            Self::Paupercommander => "paupercommander",
            Self::Penny => "penny",
            Self::Pioneer => "pioneer",
            Self::Predh => "predh",
            Self::Premodern => "premodern",
            Self::Standard => "standard",
            Self::Standardbrawl => "standardbrawl",
            Self::Timeless => "timeless",
            Self::Tlr => "tlr",
            Self::Vintage => "vintage",
        }
    }
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl Format {
    pub fn all() -> impl Iterator<Item = Self> {
        [
            Self::Alchemy,
            Self::Brawl,
            Self::Commander,
            Self::Competitivebrawl,
            Self::Duel,
            Self::Future,
            Self::Gladiator,
            Self::Historic,
            Self::Legacy,
            Self::Modern,
            Self::Oathbreaker,
            Self::Oldschool,
            Self::Pauper,
            Self::Paupercommander,
            Self::Penny,
            Self::Pioneer,
            Self::Predh,
            Self::Premodern,
            Self::Standard,
            Self::Standardbrawl,
            Self::Timeless,
            Self::Tlr,
            Self::Vintage,
        ]
        .into_iter()
    }
}
