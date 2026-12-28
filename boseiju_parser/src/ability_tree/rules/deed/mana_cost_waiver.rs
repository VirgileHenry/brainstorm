use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The possessives the clause agrees with the deed's object through.
///
/// "Without paying its mana cost" and "without paying their mana costs" are the
/// same waiver: the possessive and the plural of "cost" only agree in number
/// with the object the deed already holds -- one spell for "its", any number of
/// them for "their" -- and "mana cost" and "mana costs" are one token either
/// way. So the clause is generated once per possessive rather than read as two
/// different things.
fn object_possessives() -> impl Iterator<Item = Token> {
    [
        Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
    .into_iter()
}

/// "without paying its mana cost" is the mana cost waiver a cast or a play deed
/// may carry.
///
/// Reading the clause as a node of its own is what keeps the deeds that take it
/// to one rule each: the tail is written the same way after "you may cast it",
/// after "you may cast spells from your hand" and after "you may play that
/// card", and the only variation in it is the possessive, which agrees with an
/// object the deed has already read.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    object_possessives().map(|possessive| {
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Without {
                    #[cfg(feature = "spanned_tree")]
                    span: without_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::PresentParticiple,
                    token: intermediate::PlayerAction::Pay {
                        #[cfg(feature = "spanned_tree")]
                        span: _pay_span,
                    },
                })),
                ParserNode::LexerToken(_possessive) = ParserNode::LexerToken(possessive.clone()),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::ManaValue {
                    #[cfg(feature = "spanned_tree")]
                    span: mana_cost_span,
                })),
            ] => ParserNode::ManaCostWaiver { waiver } => {
                Ok(ParserNode::ManaCostWaiver {
                    waiver: deed::mana_cost_waiver::ManaCostWaiver {
                        #[cfg(feature = "spanned_tree")]
                        span: without_span.merge(mana_cost_span),
                    },
                })
            }
        }
    })
}
