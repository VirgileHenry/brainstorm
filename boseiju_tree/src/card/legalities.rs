/// For each format in [mtg_data::Format], the associated [mtg_data::Legality].
///
/// Field names mirror the keys of Scryfall's `legalities` object, which is also
/// where [mtg_data::Format] is generated from.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Legalities {
    pub alchemy: mtg_data::Legality,
    pub brawl: mtg_data::Legality,
    pub commander: mtg_data::Legality,
    pub competitivebrawl: mtg_data::Legality,
    pub duel: mtg_data::Legality,
    pub future: mtg_data::Legality,
    pub gladiator: mtg_data::Legality,
    pub historic: mtg_data::Legality,
    pub legacy: mtg_data::Legality,
    pub modern: mtg_data::Legality,
    pub oathbreaker: mtg_data::Legality,
    pub oldschool: mtg_data::Legality,
    pub pauper: mtg_data::Legality,
    pub paupercommander: mtg_data::Legality,
    pub penny: mtg_data::Legality,
    pub pioneer: mtg_data::Legality,
    pub predh: mtg_data::Legality,
    pub premodern: mtg_data::Legality,
    pub standard: mtg_data::Legality,
    pub standardbrawl: mtg_data::Legality,
    pub timeless: mtg_data::Legality,
    pub tlr: mtg_data::Legality,
    pub vintage: mtg_data::Legality,
}

impl Legalities {
    pub fn iter(&self) -> impl Iterator<Item = (mtg_data::Format, mtg_data::Legality)> {
        [
            (mtg_data::Format::Alchemy, self.alchemy),
            (mtg_data::Format::Brawl, self.brawl),
            (mtg_data::Format::Commander, self.commander),
            (mtg_data::Format::Competitivebrawl, self.competitivebrawl),
            (mtg_data::Format::Duel, self.duel),
            (mtg_data::Format::Future, self.future),
            (mtg_data::Format::Gladiator, self.gladiator),
            (mtg_data::Format::Historic, self.historic),
            (mtg_data::Format::Legacy, self.legacy),
            (mtg_data::Format::Modern, self.modern),
            (mtg_data::Format::Oathbreaker, self.oathbreaker),
            (mtg_data::Format::Oldschool, self.oldschool),
            (mtg_data::Format::Pauper, self.pauper),
            (mtg_data::Format::Paupercommander, self.paupercommander),
            (mtg_data::Format::Penny, self.penny),
            (mtg_data::Format::Pioneer, self.pioneer),
            (mtg_data::Format::Predh, self.predh),
            (mtg_data::Format::Premodern, self.premodern),
            (mtg_data::Format::Standard, self.standard),
            (mtg_data::Format::Standardbrawl, self.standardbrawl),
            (mtg_data::Format::Timeless, self.timeless),
            (mtg_data::Format::Tlr, self.tlr),
            (mtg_data::Format::Vintage, self.vintage),
        ]
        .into_iter()
    }
}
