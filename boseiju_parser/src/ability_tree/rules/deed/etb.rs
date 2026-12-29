use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<passive permanent ref> enters the battlefield" is a etb deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::CardActions(intermediate::CardActions::Enters {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GlobalZone(intermediate::GlobalZone::TheBattlefield {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedEtb {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(boseiju_lexer::Token::CardActions(intermediate::CardActions::Enters { .. })),
                    ParserNode::LexerToken(boseiju_lexer::Token::GlobalZone(intermediate::GlobalZone::TheBattlefield {
                        #[cfg(feature = "spanned_tree")]
                            span: the_bf_span,
                    })),
                ] => Ok(ParserNode::DeedEtb {
                    deed: boseiju_tree::ability_tree::deed::etb::EntersTheBattlefield {
                        permanent: permanent.clone(),
                        controller: None,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(the_bf_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive permanent ref> enters" is a etb deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::CardActions(intermediate::CardActions::Enters {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedEtb {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(boseiju_lexer::Token::CardActions(intermediate::CardActions::Enters {
                        #[cfg(feature = "spanned_tree")]
                            span: enters_span,
                    })),
                ] => Ok(ParserNode::DeedEtb {
                    deed: boseiju_tree::ability_tree::deed::etb::EntersTheBattlefield {
                        permanent: permanent.clone(),
                        controller: None,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(enters_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<etb deed> under <player>'s control" says whose the permanent becomes as it enters:
         * "an artifact enter the battlefield under that player's control".
         *
         * Written over the finished deed rather than inside the two rules above, so that both
         * spellings of the entry -- "enters the battlefield" and the modern bare "enters" --
         * take the clause for free, the same way `rules/deed/move_card.rs` writes it. The deed
         * the text wrote without one has `controller: None`. */
        rule! {
            [
                ParserNode::DeedEtb { deed },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::Under {
                    #[cfg(feature = "spanned_tree")]
                    span: _under_span,
                })),
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: control_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
            ] => ParserNode::DeedEtb { deed } => {
                Ok(ParserNode::DeedEtb {
                    deed: boseiju_tree::ability_tree::deed::etb::EntersTheBattlefield {
                        controller: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(control_span),
                        ..deed.clone()
                    },
                })
            }
        },
        /* The same clause with the first person possessive, which has no apostrophe to match:
         * "a land enter the battlefield under your control" -- the landfall wording, and the
         * commonest spelling of the clause by far. */
        rule! {
            [
                ParserNode::DeedEtb { deed },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::Under {
                    #[cfg(feature = "spanned_tree")]
                    span: _under_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: your_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: control_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
            ] => ParserNode::DeedEtb { deed } => {
                Ok(ParserNode::DeedEtb {
                    deed: boseiju_tree::ability_tree::deed::etb::EntersTheBattlefield {
                        controller: Some(boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *your_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(control_span),
                        ..deed.clone()
                    },
                })
            }
        },
        /* And with the anaphoric possessive, which points back at whoever the surrounding
         * sentence is about: "an artifact enter the battlefield under their control". The same
         * reading `rules/zone.rs` gives "their graveyard". */
        rule! {
            [
                ParserNode::DeedEtb { deed },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::Under {
                    #[cfg(feature = "spanned_tree")]
                    span: _under_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
                    #[cfg(feature = "spanned_tree")]
                    span: their_span,
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: control_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
            ] => ParserNode::DeedEtb { deed } => {
                Ok(ParserNode::DeedEtb {
                    deed: boseiju_tree::ability_tree::deed::etb::EntersTheBattlefield {
                        controller: Some(boseiju_tree::ability_tree::player::PlayerReference::Them(
                            boseiju_tree::ability_tree::player::Them {
                                #[cfg(feature = "spanned_tree")]
                                span: *their_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(control_span),
                        ..deed.clone()
                    },
                })
            }
        },
    ]
    .into_iter()
}
