use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object::ActivePermanent;
use boseiju_tree::ability_tree::object_mods::object_mod;
use boseiju_tree::ability_tree::power_toughness;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds the one modification behind "<object>'s <characteristic> is equal to <number>".
///
/// A characteristic defining ability [CR 604.3] reads as a continuous effect over the object it
/// names, so it lands in the same [`object_mod::ObjectMod`] slot as "creatures you control get
/// +1/+1": only the modifier differs, as the ability sets a final value instead of shifting one.
fn defines_characteristic(permanent: &ActivePermanent, modifier: power_toughness::PowerToughnessModifiers) -> ParserNode {
    #[cfg(feature = "spanned_tree")]
    let modifier_span = modifier.span();

    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::CreaturePowerToughness(
                object_mod::creature_power_toughness_modifier::CreaturePowerToughnessModifier {
                    modifier,
                    #[cfg(feature = "spanned_tree")]
                    span: modifier_span,
                },
            ))
            .collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modifier_span),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<object>'s power is equal to <number>" defines the power alone and leaves the
         * printed toughness in place: "~'s power is equal to the number of Rats you control".
         *
         * The possessive "'s" lexes as `AmbiguousToken::ApostropheS` and the characteristic as
         * a `CardProperty`, the same two tokens the reading direction of the phrase consumes in
         * `rules/number/game_state_numbers.rs`. The two derivations overlap on that prefix on
         * purpose: "equal to ~'s power" reads the value and "~'s power is equal to" sets it,
         * and only the words after the characteristic tell them apart. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Power {
                    #[cfg(feature = "spanned_tree")]
                    span: power_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: _equal_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(defines_characteristic(
                    permanent,
                    power_toughness::PowerToughnessModifiers::SetPower(power_toughness::PowerToughnessModifiersSetPower {
                        power: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: power_span.merge(&number.span()),
                    }),
                ))
            }
        },
        /* "<object>'s toughness is equal to <number>", the toughness half of the same ability:
         * "~'s toughness is equal to the number of Forests you control". */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Toughness {
                    #[cfg(feature = "spanned_tree")]
                    span: toughness_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: _equal_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(defines_characteristic(
                    permanent,
                    power_toughness::PowerToughnessModifiers::SetToughness(
                        power_toughness::PowerToughnessModifiersSetToughness {
                            toughness: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: toughness_span.merge(&number.span()),
                        },
                    ),
                ))
            }
        },
        /* "<object>'s power and toughness are each equal to <number>" defines both halves from
         * the same count, which is the wording twice as common as either half on its own:
         * "~'s power and toughness are each equal to the number of lands you control".
         *
         * The plural subject takes "are", and the distributive "each" lexes as
         * `CountSpecifier::All` -- the same token "each creature" carries, here qualifying the
         * pair rather than a reference. Both characteristics take the *same* number node, which
         * is what "each equal to" says: one count read off the board, applied to both. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Power {
                    #[cfg(feature = "spanned_tree")]
                    span: power_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Toughness {
                    #[cfg(feature = "spanned_tree")]
                    span: _toughness_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _each_span,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: _equal_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(defines_characteristic(
                    permanent,
                    power_toughness::PowerToughnessModifiers::Set(power_toughness::PowerToughnessModifiersSet {
                        power: number.clone(),
                        toughness: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: power_span.merge(&number.span()),
                    }),
                ))
            }
        },
    ]
    .into_iter()
}
