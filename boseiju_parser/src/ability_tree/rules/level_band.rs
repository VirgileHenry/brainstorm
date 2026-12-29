use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "level 1-3" and the "4/4" written on the line under it are one level band [CR 711.2],
     * so the band is read across the newline that separates them. Both halves carry no
     * closing period, which is why this produces a band of its own rather than a
     * `ParserNode::Ability`: an ability only closes into a tree with a dot after it, and the
     * rule that lifts a band into an ability tree is in `rules/ability_tree.rs` beside the
     * other two periodless abilities. See `D-207`. */
    std::iter::once(rule! {
        [
            ParserNode::LevelRange { range },
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                #[cfg(feature = "spanned_tree")]
                span: _new_line_span,
            })),
            ParserNode::PowerToughness { power_toughness },
        ] => ParserNode::LevelBand { band } => {
            Ok(ParserNode::LevelBand {
                band: boseiju_tree::ability_tree::ability::level_band::LevelBandAbility {
                    levels: range.clone(),
                    power_toughness: power_toughness.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: range.span().merge(&power_toughness.span()),
                },
            })
        }
    })
}
