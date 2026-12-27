use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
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

    /* "of their choice" and "of your choice" name the player the passive quantifier in front of
     * the noun leaves the pick to: "each player sacrifices a creature of their choice", "put a
     * +1/+1 counter on a creature of your choice". The two possessives are the same two anaphors
     * the zone rules read, so they build the same player references and differ only in which. */
    let choice_specifier = vec![
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: of_span,
                })),
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: _chooser_span,
                })),
                ParserNode::LexerToken(Token::Mode(intermediate::Mode::Choice {
                    #[cfg(feature = "spanned_tree")]
                    span: choice_span,
                })),
            ] => ParserNode::ChoiceSpecifier { specifier } => {
                Ok(ParserNode::ChoiceSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ChoiceSpecifier {
                        chooser: boseiju_tree::ability_tree::player::PlayerReference::Them(
                            boseiju_tree::ability_tree::player::Them {
                                #[cfg(feature = "spanned_tree")]
                                span: *_chooser_span,
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: of_span.merge(choice_span),
                    },
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: of_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _chooser_span,
                })),
                ParserNode::LexerToken(Token::Mode(intermediate::Mode::Choice {
                    #[cfg(feature = "spanned_tree")]
                    span: choice_span,
                })),
            ] => ParserNode::ChoiceSpecifier { specifier } => {
                Ok(ParserNode::ChoiceSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::ChoiceSpecifier {
                        chooser: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *_chooser_span,
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: of_span.merge(choice_span),
                    },
                })
            }
        },
    ];

    [color_to_specifier, control_specifier, zone_specifier, choice_specifier]
        .into_iter()
        .flatten()
}
