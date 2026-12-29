use crate::card::Parse;
use crate::card::layout::LayoutParseError;
use boseiju_tree::LayoutNodeKind;
use boseiju_tree::card::layout::SingleFacedLayout;

/// Reads the layout of a single faced card printed in the given frame.
///
/// It is a free function rather than a [`Parse`] impl because the frame is not in the
/// fields being read: Oracle data says it in `layout`, which the dispatch in the parent
/// module has already matched on. Everything else is what a normal card has, and is read
/// the same way `normal.rs` reads it.
pub(super) fn parse_single_faced(from: &mtg_cardbase::Card, frame: LayoutNodeKind) -> Result<SingleFacedLayout, LayoutParseError> {
    let type_line = from.type_line.to_ascii_lowercase();

    Ok(SingleFacedLayout {
        frame,
        mana_cost: match from.mana_cost.as_ref() {
            Some(mana_cost) => Some(boseiju_tree::ability_tree::mana_cost::ManaCost::parse(mana_cost)?),
            None => None,
        },
        card_type: boseiju_tree::ability_tree::type_line::TypeLine::parse(&type_line)?,
        abilities: match from.oracle_text.as_ref() {
            Some(oracle_text) => {
                let preprocessed = boseiju_lexer::preprocess(&from.name, oracle_text);
                let tokens = boseiju_lexer::lex(&preprocessed)?;

                crate::parse_ability_tree(tokens.as_slice())?
            }
            None => boseiju_tree::AbilityTree::empty(),
        },
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    })
}
