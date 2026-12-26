use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;
use boseiju_tree::ability_tree::ability::KeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::ExpandedKeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::NumericKeywordAbility;
use idris::Idris;

/// The keyword abilities whose whole parameter is a number: "modular 2",
/// "dredge 3", "soulshift 4", …
///
/// `mtg_data::KeywordAbility` carries no "takes a number" metadata, so the set
/// has to be written down here. It is vocabulary, like
/// `terminal::StandaloneKeywordAbility::all()`: no card is named, and each rule
/// applies to every card carrying its keyword.
///
/// The keywords that own a rule module of their own (rampage, crew,
/// annihilator, vanishing, afterlife, bloodthirst, bushido, reinforce, renown,
/// ripple) are deliberately absent: a second rule over `<that keyword>
/// <number>` would give those cards two complete parses.
const NUMERIC_KEYWORD_ABILITIES: &[mtg_data::KeywordAbility] = &[
    mtg_data::KeywordAbility::Absorb,
    mtg_data::KeywordAbility::Afflict,
    mtg_data::KeywordAbility::Amplify,
    mtg_data::KeywordAbility::Casualty,
    mtg_data::KeywordAbility::Devour,
    mtg_data::KeywordAbility::Dredge,
    mtg_data::KeywordAbility::Fading,
    mtg_data::KeywordAbility::Frenzy,
    mtg_data::KeywordAbility::Graft,
    mtg_data::KeywordAbility::Hideaway,
    mtg_data::KeywordAbility::Mobilize,
    mtg_data::KeywordAbility::Modular,
    mtg_data::KeywordAbility::Poisonous,
    mtg_data::KeywordAbility::Saddle,
    mtg_data::KeywordAbility::Soulshift,
    mtg_data::KeywordAbility::Toxic,
    mtg_data::KeywordAbility::Tribute,
];

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<keyword> <number>".
     *
     * One rule per keyword rather than one rule for all of them: the Earley
     * table keys a terminal on `Idris::id()`, and an `intermediate::KeywordAbility`'s
     * id is its `mtg_data::KeywordAbility`'s id, so "modular" and "dredge" are
     * two different terminals. They all share the one reduction below, which
     * reads the keyword back out of the token it consumed. */
    NUMERIC_KEYWORD_ABILITIES.iter().map(|keyword_ability| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: *keyword_ability,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Number {
                number: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::KeywordAbility {
            keyword_ability: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(Token::KeywordAbility(keyword)),
                ParserNode::Number { number },
            ] => {
                /* Go through the standalone mapping rather than duplicating the
                 * `mtg_data` -> `terminal` keyword translation here. */
                let base = super::standalone::keyword_to_abilities(*keyword)?;
                let ExpandedKeywordAbility::Standalone(standalone) = base.keyword else {
                    return Err("keyword is not a standalone keyword ability");
                };
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: KeywordAbility {
                        keyword: ExpandedKeywordAbility::Numeric(NumericKeywordAbility {
                            keyword_ability: standalone.keyword_ability,
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: standalone.span.merge(&number.span()),
                        }),
                        ability: base.ability,
                        #[cfg(feature = "spanned_tree")]
                        span: base.span.merge(&number.span()),
                    },
                })
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
