use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::KeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::CostKeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::ExpandedKeywordAbility;
use idris::Idris;

/// The keyword abilities whose whole parameter is a cost: "madness {1}{r}",
/// "overload {1}{r}", "squad {3}", "level up {u}", …
///
/// `mtg_data::KeywordAbility` carries no "takes a cost" metadata, so the set
/// has to be written down here. It is vocabulary, like
/// `terminal::StandaloneKeywordAbility::all()`: no card is named, and each rule
/// applies to every card carrying its keyword.
///
/// The keywords that own a rule module of their own (bestow, blitz, cleave,
/// cycling, dash, disguise, echo, equip, flashback, freerunning, kicker,
/// megamorph, morph, ninjutsu, outlast, prototype, reconfigure, surge, ward,
/// warp) are deliberately absent: a second rule over `<that keyword> <cost>`
/// would give those cards two complete parses.
/// The typecycling family ("plainscycling {2}", "basic landcycling {1}{g}",
/// "slivercycling {3}") is in here rather than in `cycling.rs`: each of them is
/// its own `mtg_data::KeywordAbility`, so the card type the cycling is
/// restricted to is already carried by the keyword itself, and
/// `CostKeywordAbility` keeps it. `ExpandedKeywordAbility::Cycling`, which
/// plain "cycling {2}" reduces to, has nowhere to put that restriction.
/// `mtg_data::KeywordAbility::Cycling` is deliberately absent from this list,
/// for the same reason the keywords below it are: `cycling.rs` owns that rule.
const COST_KEYWORD_ABILITIES: &[mtg_data::KeywordAbility] = &[
    mtg_data::KeywordAbility::AuraSwap,
    mtg_data::KeywordAbility::BasicLandcycling,
    mtg_data::KeywordAbility::Buyback,
    mtg_data::KeywordAbility::Disturb,
    mtg_data::KeywordAbility::Embalm,
    mtg_data::KeywordAbility::Emerge,
    mtg_data::KeywordAbility::Encore,
    mtg_data::KeywordAbility::Entwine,
    mtg_data::KeywordAbility::Escalate,
    mtg_data::KeywordAbility::Eternalize,
    mtg_data::KeywordAbility::Evoke,
    mtg_data::KeywordAbility::Forestcycling,
    mtg_data::KeywordAbility::Foretell,
    mtg_data::KeywordAbility::Fortify,
    mtg_data::KeywordAbility::Harmonize,
    mtg_data::KeywordAbility::Islandcycling,
    mtg_data::KeywordAbility::Landcycling,
    mtg_data::KeywordAbility::LevelUp,
    mtg_data::KeywordAbility::Madness,
    mtg_data::KeywordAbility::Mayhem,
    mtg_data::KeywordAbility::Miracle,
    mtg_data::KeywordAbility::Mountaincycling,
    mtg_data::KeywordAbility::Multikicker,
    mtg_data::KeywordAbility::Mutate,
    mtg_data::KeywordAbility::Offspring,
    mtg_data::KeywordAbility::Overload,
    mtg_data::KeywordAbility::Plainscycling,
    mtg_data::KeywordAbility::Prowl,
    mtg_data::KeywordAbility::Recover,
    mtg_data::KeywordAbility::Replicate,
    mtg_data::KeywordAbility::Scavenge,
    mtg_data::KeywordAbility::Slivercycling,
    mtg_data::KeywordAbility::Spectacle,
    mtg_data::KeywordAbility::Squad,
    mtg_data::KeywordAbility::Swampcycling,
    mtg_data::KeywordAbility::Transfigure,
    mtg_data::KeywordAbility::Transmute,
    mtg_data::KeywordAbility::Typecycling,
    mtg_data::KeywordAbility::Unearth,
    mtg_data::KeywordAbility::WebSlinging,
    mtg_data::KeywordAbility::Wizardcycling,
];

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<keyword> <cost>".
     *
     * One rule per keyword rather than one rule for all of them: the Earley
     * table keys a terminal on `Idris::id()`, and an `intermediate::KeywordAbility`'s
     * id is its `mtg_data::KeywordAbility`'s id, so "madness" and "overload" are
     * two different terminals. They all share the one reduction below, which
     * reads the keyword back out of the token it consumed. */
    COST_KEYWORD_ABILITIES.iter().map(|keyword_ability| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: *keyword_ability,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Cost {
                cost: Default::default(),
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
                ParserNode::Cost { cost },
            ] => {
                /* Go through the standalone mapping rather than duplicating the
                 * `mtg_data` -> `terminal` keyword translation here. */
                let base = super::standalone::keyword_to_abilities(*keyword)?;
                let ExpandedKeywordAbility::Standalone(standalone) = base.keyword else {
                    return Err("keyword is not a standalone keyword ability");
                };
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: KeywordAbility {
                        keyword: ExpandedKeywordAbility::Cost(CostKeywordAbility {
                            keyword_ability: standalone.keyword_ability,
                            cost: cost.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: standalone.span.merge(&cost.span),
                        }),
                        ability: base.ability,
                        #[cfg(feature = "spanned_tree")]
                        span: base.span.merge(&cost.span),
                    },
                })
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
