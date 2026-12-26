use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The keyword abilities that grant nothing by themselves and instead gate an
/// ability the card spells out after an em-dash: "Boast — {1}{R}: this creature
/// deals 1 damage to any target.", "Exhaust — {3}: put a double strike counter
/// on this creature.", "Max speed — {T}: Add {R}{R}."
///
/// What each of them adds is a restriction on when the ability that follows may
/// be used -- boast only after this creature attacked, exhaust only once,
/// max speed only while the speed is 4 -- not an ability of its own, which is
/// why the keyword and the ability are one [CR 702.142, 702.179, 702.184].
///
/// `mtg_data::KeywordAbility` carries no "gates an ability" metadata, so the
/// set has to be written down here, exactly as the keywords parameterised by a
/// cost are written down in [`super::cost`]: no card is named, and each rule
/// applies to every card carrying its keyword.
const ABILITY_GATING_KEYWORD_ABILITIES: &[mtg_data::KeywordAbility] = &[
    mtg_data::KeywordAbility::Boast,
    mtg_data::KeywordAbility::Exhaust,
    mtg_data::KeywordAbility::MaxSpeed,
];

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<keyword> — <written ability>".
     *
     * One rule per keyword rather than one rule for all of them: the Earley
     * table keys a terminal on `Idris::id()`, and an `intermediate::KeywordAbility`'s
     * id is its `mtg_data::KeywordAbility`'s id, so "boast" and "exhaust" are two
     * different terminals. They share the one reduction below, which reads the
     * keyword back out of the token it consumed.
     *
     * The ability goes in `KeywordAbility.ability`, the child the node already
     * carries for exactly this and which every other keyword rule fills with the
     * empty spell ability `standalone::keyword_to_abilities` builds. The em-dash
     * is the same separator `rules/ability.rs` reads between a saga's chapters
     * and its ability, and between an ability word and its ability. */
    ABILITY_GATING_KEYWORD_ABILITIES.iter().map(|gating_keyword| {
        rule! {
            [
                /* The id depends on which keyword this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::KeywordAbility(keyword))
                    = ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                        keyword_ability: *gating_keyword,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    })),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: _dash_span,
                })),
                ParserNode::WrittenAbility { ability },
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                /* Go through the standalone mapping rather than duplicating the
                 * `mtg_data` -> `terminal` keyword translation here. */
                let base = super::standalone::keyword_to_abilities(*keyword)?;
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: boseiju_tree::ability_tree::ability::KeywordAbility {
                        keyword: base.keyword,
                        ability: ability.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: base.span.merge(&ability.span()),
                    },
                })
            }
        }
    })
}
