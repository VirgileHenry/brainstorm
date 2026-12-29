use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies a color set and adds one more color to it.
///
/// Used by the two rules that read a comma separated color list. `Colors` is five booleans, so
/// adding a color cannot overflow and the step never fails; the span grows with the set.
fn with_color(
    colors: &boseiju_tree::ability_tree::colors::Colors,
    color: &boseiju_lexer::terminal::Color,
) -> boseiju_tree::ability_tree::colors::Colors {
    let grown = boseiju_tree::ability_tree::colors::Colors::from_iter(colors.iter().chain(std::iter::once(color.color.clone())));
    #[cfg(feature = "spanned_tree")]
    let grown = grown.with_span(colors.span().merge(&color.span()));
    grown
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let single_color_to_colors = boseiju_lexer::terminal::Color::all()
        .map(|color| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Color(color)).id()]),
            merged: ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::Color(color))] => Ok(ParserNode::Colors {
                    colors: {
                        let colors = boseiju_tree::ability_tree::colors::Colors::from_iter([color.color.clone()].into_iter());
                        #[cfg(feature = "spanned_tree")]
                        let colors = colors.with_span(color.span());
                        colors
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let dual_color_to_colors = boseiju_lexer::terminal::Color::all()
        .map(move |color_1| boseiju_lexer::terminal::Color::all().map(move |color_2| (color_1.clone(), color_2)))
        .flatten()
        .filter(|(c1, c2)| c1 != c2)
        .map(|(c1, c2)| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::Color(c1)).id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::Color(c2)).id(),
            ]),
            merged: ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Color(c1)),
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                    ParserNode::LexerToken(Token::Color(c2)),
                ] => Ok(ParserNode::Colors {
                    colors: {
                        let colors = boseiju_tree::ability_tree::colors::Colors::from_iter([c1.color, c2.color].into_iter());
                        #[cfg(feature = "spanned_tree")]
                        let colors = colors.with_span(c1.span().merge(&c2.span()));
                        colors
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* From three colors on the corpus writes a comma separated list with an Oxford comma:
     * "create a 1/1 red, green, and white sand warrior creature token.",
     * "~ is white, blue, black, red, and green."
     *
     * Two rules rather than one per length, so a list of any length is read: a comma step that
     * grows the set, and a closing step that reads ", and <color>". The pair of them has exactly
     * one derivation per list, because the closing step needs the comma that the growing step
     * never leaves at the end of a set -- "white and blue" goes to the two color rule above and
     * can reach neither.
     *
     * One rule per color on each side, because the id of a `Token::Color` depends on which color
     * it carries, the same reason the two rules above are generated rather than written. */
    let color_list_step = boseiju_lexer::terminal::Color::all()
        .map(|color| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Colors {
                    colors: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::Color(color)).id(),
            ]),
            merged: ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Colors { colors },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::Color(color)),
                ] => Ok(ParserNode::Colors {
                    colors: with_color(colors, color),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let color_list_close = boseiju_lexer::terminal::Color::all()
        .map(|color| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Colors {
                    colors: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::Color(color)).id(),
            ]),
            merged: ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Colors { colors },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                    ParserNode::LexerToken(Token::Color(color)),
                ] => Ok(ParserNode::Colors {
                    colors: with_color(colors, color),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "all colors" names the five of them at once: "~ is all colors.",
     * "{1}: this creature becomes all colors until end of turn."
     *
     * The distributive "all" lexes as `CountSpecifier::All` -- the same token "each creature"
     * carries -- and the bare noun "colors" as `AmbiguousToken::Color`, so the pair is the only
     * thing that says this is a color set rather than a reference to some objects. Written as
     * one rule rather than as a five color spelling of the list above, because the corpus never
     * writes the five out. */
    let all_colors = vec![rule! {
        [
            ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                #[cfg(feature = "spanned_tree")]
                span: all_span,
            })),
            ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                #[cfg(feature = "spanned_tree")]
                span: color_span,
            })),
        ] => ParserNode::Colors { colors } => {
            let colors = boseiju_tree::ability_tree::colors::Colors::from_iter(
                [
                    mtg_data::Color::White,
                    mtg_data::Color::Blue,
                    mtg_data::Color::Black,
                    mtg_data::Color::Red,
                    mtg_data::Color::Green,
                ]
                .into_iter(),
            );
            #[cfg(feature = "spanned_tree")]
            let colors = colors.with_span(all_span.merge(color_span));
            Ok(ParserNode::Colors { colors })
        }
    }];

    let create_token_rules = vec![
        /* "<p/t> <colors> <creature token type line>" is a token definition for creatures  */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PowerToughness {
                    power_toughness: Default::default(),
                }
                .id(),
                ParserNode::Colors {
                    colors: Default::default(),
                }
                .id(),
                ParserNode::CreatureTokenTypeLine {
                    type_line: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TokenDefinition {
                token: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PowerToughness {
                        power_toughness: _power_toughness,
                    },
                    ParserNode::Colors { colors },
                    ParserNode::CreatureTokenTypeLine { type_line },
                ] => Ok(ParserNode::TokenDefinition {
                    token: boseiju_tree::card::layout::TokenLayout {
                        name: type_line.to_string(),
                        card_type: type_line.clone(),
                        color_identity: colors.clone(),
                        abilities: boseiju_tree::AbilityTree::empty(),
                        #[cfg(feature = "spanned_tree")]
                        span: type_line.span().merge(&_power_toughness.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<p/t> <colors> <creature token type line> with <ability>" is a token definition for creatures  */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PowerToughness {
                    power_toughness: Default::default(),
                }
                .id(),
                ParserNode::Colors {
                    colors: Default::default(),
                }
                .id(),
                ParserNode::CreatureTokenTypeLine {
                    type_line: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::KeywordAbility {
                    keyword_ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TokenDefinition {
                token: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PowerToughness {
                        power_toughness: _power_toughness,
                    },
                    ParserNode::Colors { colors },
                    ParserNode::CreatureTokenTypeLine { type_line },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With { .. })),
                    ParserNode::KeywordAbility { keyword_ability },
                ] => Ok(ParserNode::TokenDefinition {
                    token: boseiju_tree::card::layout::TokenLayout {
                        name: type_line.to_string(),
                        card_type: type_line.clone(),
                        color_identity: colors.clone(),
                        abilities: boseiju_tree::AbilityTree {
                            abilities: {
                                let mut abilities = boseiju_tree::HeapArrayVec::new();
                                abilities.push(boseiju_tree::ability_tree::ability::Ability::KeywordAbility(
                                    keyword_ability.clone(),
                                ));
                                abilities
                            },
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_ability.span(),
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: keyword_ability.span().merge(&_power_toughness.span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    [
        single_color_to_colors,
        dual_color_to_colors,
        color_list_step,
        color_list_close,
        all_colors,
        create_token_rules,
    ]
    .into_iter()
    .flatten()
}
