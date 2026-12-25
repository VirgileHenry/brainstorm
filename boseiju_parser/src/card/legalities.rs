impl crate::card::Parse for boseiju_tree::card::legalities::Legalities {
    type Source = mtg_cardbase::Legalities;
    type Error = LegalitiesParseError;

    fn parse(from: &Self::Source) -> Result<Self, Self::Error> {
        use mtg_data::Legality;
        use std::str::FromStr;

        Ok(Self {
            alchemy: Legality::from_str(&from.alchemy).map_err(|e| LegalitiesParseError::new(e, "alchemy"))?,
            brawl: Legality::from_str(&from.brawl).map_err(|e| LegalitiesParseError::new(e, "brawl"))?,
            commander: Legality::from_str(&from.commander).map_err(|e| LegalitiesParseError::new(e, "commander"))?,
            // not carried by mtg_cardbase::Legalities yet
            competitivebrawl: Legality::Notlegal,
            duel: Legality::from_str(&from.duel).map_err(|e| LegalitiesParseError::new(e, "duel"))?,
            future: Legality::from_str(&from.future).map_err(|e| LegalitiesParseError::new(e, "future"))?,
            gladiator: Legality::from_str(&from.gladiator).map_err(|e| LegalitiesParseError::new(e, "gladiator"))?,
            historic: Legality::from_str(&from.historic).map_err(|e| LegalitiesParseError::new(e, "historic"))?,
            legacy: Legality::from_str(&from.legacy).map_err(|e| LegalitiesParseError::new(e, "legacy"))?,
            modern: Legality::from_str(&from.modern).map_err(|e| LegalitiesParseError::new(e, "modern"))?,
            oathbreaker: Legality::from_str(&from.oathbreaker).map_err(|e| LegalitiesParseError::new(e, "oathbreaker"))?,
            oldschool: Legality::from_str(&from.oldschool).map_err(|e| LegalitiesParseError::new(e, "oldschool"))?,
            pauper: Legality::from_str(&from.pauper).map_err(|e| LegalitiesParseError::new(e, "pauper"))?,
            paupercommander: Legality::from_str(&from.paupercommander)
                .map_err(|e| LegalitiesParseError::new(e, "paupercommander"))?,
            penny: Legality::from_str(&from.penny).map_err(|e| LegalitiesParseError::new(e, "penny"))?,
            pioneer: Legality::from_str(&from.pioneer).map_err(|e| LegalitiesParseError::new(e, "pioneer"))?,
            predh: Legality::from_str(&from.predh).map_err(|e| LegalitiesParseError::new(e, "predh"))?,
            premodern: Legality::from_str(&from.premodern).map_err(|e| LegalitiesParseError::new(e, "premodern"))?,
            standard: Legality::from_str(&from.standard).map_err(|e| LegalitiesParseError::new(e, "standard"))?,
            standardbrawl: Legality::from_str(&from.standardbrawl).map_err(|e| LegalitiesParseError::new(e, "standardbrawl"))?,
            timeless: Legality::from_str(&from.timeless).map_err(|e| LegalitiesParseError::new(e, "timeless"))?,
            // not carried by mtg_cardbase::Legalities yet
            tlr: Legality::Notlegal,
            vintage: Legality::from_str(&from.vintage).map_err(|e| LegalitiesParseError::new(e, "vintage"))?,
        })
    }
}

#[derive(Debug)]
pub struct LegalitiesParseError {
    error: mtg_data::LegalityParseError,
    for_format: &'static str,
}

impl LegalitiesParseError {
    fn new(error: mtg_data::LegalityParseError, for_format: &'static str) -> Self {
        Self { error, for_format }
    }
}

impl std::fmt::Display for LegalitiesParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error in legalities for format {}: {}", self.for_format, self.error)
    }
}

impl std::error::Error for LegalitiesParseError {}
