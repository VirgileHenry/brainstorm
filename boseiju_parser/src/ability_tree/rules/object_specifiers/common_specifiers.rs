use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<color>" makes a color specifier */
    let color_to_specifier = terminal::Color::all()
        .map(|color| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Color(color.clone())).id()]),
            merged: ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::Color(color))] => Ok(ParserNode::ColorSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ColorSpecifier {
                        color: color.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: color.span,
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let control_specifier = vec![
        /* "<player> controls" is a control specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ControllerReference {
                    controller: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ControllerReference { controller },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Control {
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::ControlSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ControlSpecifier {
                        controller: controller.clone(),
                        controlled: true,
                        #[cfg(feature = "spanned_tree")]
                        span: controller.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player> controls" is a control specifier, in the third person singular */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ControllerReference {
                    controller: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                }))
                .id(),
            ]),
            merged: ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ControllerReference { controller },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Control {
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    })),
                ] => Ok(ParserNode::ControlSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ControlSpecifier {
                        controller: controller.clone(),
                        controlled: true,
                        #[cfg(feature = "spanned_tree")]
                        span: controller.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player> doesn't control" is a control specifier, in the third person singular */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ControllerReference {
                    controller: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::DoNot {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ControllerReference { controller },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::DoNot { .. },
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    })),
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Control {
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::ControlSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ControlSpecifier {
                        controller: controller.clone(),
                        controlled: false,
                        #[cfg(feature = "spanned_tree")]
                        span: controller.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player> don't control" is a control specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ControllerReference {
                    controller: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::DoNot {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ControllerReference { controller },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::DoNot { .. },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Control {
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::ControlSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ControlSpecifier {
                        controller: controller.clone(),
                        controlled: false,
                        #[cfg(feature = "spanned_tree")]
                        span: controller.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "others" is a another specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::AnotherSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                ] => Ok(ParserNode::AnotherSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::AnotherObjectSpecifier {
                        #[cfg(feature = "spanned_tree")]
                        span: *another_span,
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    /* "from <zone>" and "in <zone>" both restrict an object to the zone it sits in: the first
     * names where it is about to leave from, the second where it currently is, and both denote
     * the same set of objects. They reduce to the same specifier. */
    let zone_specifier = [
        intermediate::EnglishPreposition::From {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPreposition::In {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .map(|preposition| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(Token::EnglishPreposition(preposition)).id(),
            ParserNode::ZoneReference {
                zone: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ZoneSpecifier {
            specifier: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(Token::EnglishPreposition(_preposition)),
                ParserNode::ZoneReference { zone },
            ] => Ok(ParserNode::ZoneSpecifier {
                specifier: boseiju_tree::ability_tree::object::specified_object::ZoneSpecifier {
                    zone: zone.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: zone.span().merge(&_preposition.span()),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
    .collect::<Vec<_>>();

    [color_to_specifier, control_specifier, zone_specifier].into_iter().flatten()
}
