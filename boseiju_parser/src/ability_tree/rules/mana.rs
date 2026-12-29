use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies a mana cost and appends one more symbol to it.
///
/// Used by the left recursive joining rule. A mana cost cannot hold more
/// symbols than a node can hold children, so an over long cost is a rule that
/// does not apply rather than a panic -- `HeapArrayVec`'s `FromIterator`
/// panics on overflow, which is why this goes through `try_push`, the same
/// guard `rules/saga_chapters.rs` uses for the same reason.
fn append_symbol(
    cost: &boseiju_tree::ability_tree::mana_cost::ManaCost,
    symbol: &boseiju_lexer::terminal::ManaSymbol,
) -> Result<boseiju_tree::ability_tree::mana_cost::ManaCost, &'static str> {
    let mut symbols = cost.symbols.clone();
    symbols
        .try_push(symbol.clone())
        .map_err(|_| "Too many mana symbols in a single mana cost")?;

    Ok(boseiju_tree::ability_tree::mana_cost::ManaCost {
        symbols,
        #[cfg(feature = "spanned_tree")]
        span: cost.span().merge(&symbol.span()),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* A single mana symbol is a mana cost of one: "{t}: add {g}." */
        rule! {
            [
                ParserNode::LexerToken(Token::ManaSymbol(symbol)),
            ] => ParserNode::ManaCost { mana_cost } => {
                Ok(ParserNode::ManaCost {
                    mana_cost: boseiju_tree::ability_tree::mana_cost::ManaCost {
                        symbols: std::iter::once(symbol.clone()).collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: symbol.span(),
                    },
                })
            }
        },
        /* A mana cost is a run of symbols of any length, so one left recursive
         * rule reads them all: "{2}{w}{u}{b}{r}{g}", "{r}{r}{r}{r}{r}{r}".
         *
         * The recursion is what keeps it unambiguous: the run's first symbol is
         * the anchor and every later symbol needs a finished cost on its left,
         * so a run of n symbols has exactly one derivation. Five hand written
         * rules, one per length up to five, stood here before and silently
         * stopped at five. */
        rule! {
            [
                ParserNode::ManaCost { mana_cost },
                ParserNode::LexerToken(Token::ManaSymbol(symbol)),
            ] => ParserNode::ManaCost { mana_cost } => {
                Ok(ParserNode::ManaCost {
                    mana_cost: append_symbol(mana_cost, symbol)?,
                })
            }
        },
    ]
    .into_iter()
}
