use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let default_rules = [
        /* Ability as an written ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::WrittenAbility {
                ability: Default::default(),
            }
            .id()]),
            merged: ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::WrittenAbility { ability }] => Ok(ParserNode::Ability {
                    ability: boseiju_tree::ability_tree::ability::Ability::Written(ability.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Ability as a keyword ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::KeywordAbility {
                keyword_ability: Default::default(),
            }
            .id()]),
            merged: ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::KeywordAbility { keyword_ability }] => Ok(ParserNode::Ability {
                    ability: boseiju_tree::ability_tree::ability::Ability::KeywordAbility(keyword_ability.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Ability as a saga chapter: "<chapters> — <written ability>" */
        rule! {
            [
                ParserNode::SagaChapters { chapters },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: _long_dash_span,
                })),
                ParserNode::WrittenAbility { ability },
            ] => ParserNode::Ability { ability } => {
                Ok(ParserNode::Ability {
                    ability: boseiju_tree::ability_tree::ability::Ability::SagaChapter(
                        boseiju_tree::ability_tree::ability::saga_chapter::SagaChapterAbility {
                            chapters: chapters.clone(),
                            ability: ability.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: chapters.span().merge(&ability.span()),
                        },
                    ),
                })
            }
        },
        /* Ability as an Ability word with the em dash keyword ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::AbilityWord {
                    ability_word: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::WrittenAbility {
                    ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::AbilityWord { ability_word },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash { .. })),
                    ParserNode::WrittenAbility { ability },
                ] => Ok(ParserNode::Ability {
                    ability: boseiju_tree::ability_tree::ability::Ability::AbilityWord(
                        boseiju_tree::ability_tree::ability::AbilityWordAbility {
                            word: ability_word.clone(),
                            ability: ability.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: ability_word.span().merge(&ability.span()),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
    ];

    /* Ability as a flavor word with the em dash: "Jump — During your turn, ~ has flying."
     *
     * A flavor word is italic and has no meaning in the rules [CR 207.2d], so the ability it
     * labels parses exactly as it would without the label -- everything a written ability can be
     * comes free. One rule per flavor word, because the id a `LexerToken` rule is keyed on is the
     * id of the value the token carries. See `D-199` for why this is its own node rather than a
     * variant of the ability word. */
    let flavor_word_rules = boseiju_lexer::terminal::FlavorWord::all().map(|flavor_word| {
        rule! {
            [
                /* The id depends on which flavor word this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::FlavorWord(flavor_word))
                    = ParserNode::LexerToken(Token::FlavorWord(flavor_word)),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: _long_dash_span,
                })),
                ParserNode::WrittenAbility { ability },
            ] => ParserNode::Ability { ability } => {
                Ok(ParserNode::Ability {
                    ability: boseiju_tree::ability_tree::ability::Ability::FlavorWord(
                        boseiju_tree::ability_tree::ability::FlavorWordAbility {
                            word: *flavor_word,
                            ability: ability.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: flavor_word.span().merge(&ability.span()),
                        },
                    ),
                })
            }
        }
    });

    default_rules.into_iter().chain(flavor_word_rules)
}
