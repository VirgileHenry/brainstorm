//! The markers a player either has or does not have, each written as a bare noun phrase: "the
//! city's blessing", "the monarch", "the initiative", "poisoned", "max speed".
//!
//! The lexer matches the first four as one
//! [`boseiju_lexer::intermediate::PlayerDesignation`] token each and "max speed" as a keyword
//! ability, because that is what it is elsewhere -- "max speed — {T}: add {R}{R}" gates an
//! ability behind the speed being 4, which [`super::keyword_ability::gated_ability`] reads. The
//! two token families meet here: every frame that asks whether a player has a marker reads all
//! five the same way, so they all reduce to the one
//! [`boseiju_tree::ability_tree::player::PlayerDesignation`] node.

use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::player;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The four designations proper, as the tokens the lexer writes them as.
///
/// Each of them is a terminal of its own -- an `intermediate::PlayerDesignation`'s id is its
/// variant -- so the rule below is generated once per designation rather than matching an
/// or-pattern.
fn designation_tokens() -> [intermediate::PlayerDesignation; 4] {
    [
        intermediate::PlayerDesignation::Monarch {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerDesignation::Poisoned {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerDesignation::TheCitysBlessing {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerDesignation::TheInitiative {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
}

/// Which marker a designation token names.
fn designation_kind(token: &intermediate::PlayerDesignation) -> player::PlayerDesignationKind {
    match token {
        intermediate::PlayerDesignation::Monarch { .. } => player::PlayerDesignationKind::Monarch,
        intermediate::PlayerDesignation::Poisoned { .. } => player::PlayerDesignationKind::Poisoned,
        intermediate::PlayerDesignation::TheCitysBlessing { .. } => player::PlayerDesignationKind::TheCitysBlessing,
        intermediate::PlayerDesignation::TheInitiative { .. } => player::PlayerDesignationKind::TheInitiative,
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    designation_tokens()
        .into_iter()
        .map(|lexed_designation| {
            /* "the city's blessing", "the monarch", "the initiative", "poisoned" */
            rule! {
                [
                    /* The id depends on which designation this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::PlayerDesignation(designation_token))
                        = ParserNode::LexerToken(Token::PlayerDesignation(lexed_designation)),
                ] => ParserNode::PlayerDesignation { designation } => {
                    Ok(ParserNode::PlayerDesignation {
                        designation: player::PlayerDesignation {
                            designation: designation_kind(designation_token),
                            #[cfg(feature = "spanned_tree")]
                            span: designation_token.span(),
                        },
                    })
                }
            }
        })
        .chain(std::iter::once(
            /* "max speed", which the lexer matches as the keyword ability it also is. */
            rule! {
                [
                    ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                        keyword_ability: mtg_data::KeywordAbility::MaxSpeed,
                        #[cfg(feature = "spanned_tree")]
                        span: keyword_span,
                    })),
                ] => ParserNode::PlayerDesignation { designation } => {
                    Ok(ParserNode::PlayerDesignation {
                        designation: player::PlayerDesignation {
                            designation: player::PlayerDesignationKind::MaxSpeed,
                            #[cfg(feature = "spanned_tree")]
                            span: *keyword_span,
                        },
                    })
                }
            },
        ))
}
