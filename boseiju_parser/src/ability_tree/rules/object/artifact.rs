use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The demonstrative "that", which introduces an anaphoric reference.
fn that_token_id() -> usize {
    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

/// "those artifacts" is the same anaphor "that artifact" is, read both ways the "that" rules
/// below are read. A demonstrative names no count, so the plural says no more about how many
/// than the singular does: the count belongs to the antecedent.
fn those_anaphor_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Artifact,
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::ArtifactActive { artifact } => {
                Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Artifact,
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::ArtifactPassive { artifact } => {
                Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// The bare noun "artifact".
fn artifact_token_id() -> usize {
    ParserNode::LexerToken(Token::CardType(terminal::CardType {
        card_type: mtg_data::CardType::Artifact,
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<quantifier active> <specified artifact>" is an active artifact */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedArtifact {
                    artifact: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ArtifactActive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierActive { count },
                    ParserNode::SpecifiedArtifact { artifact },
                ] => Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: count.clone(),
                        artifact: artifact.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&artifact.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified artifact>" is a passive artifact */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedArtifact {
                    artifact: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::QuantifierPassive { count },
                    ParserNode::SpecifiedArtifact { artifact },
                ] => Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: count.clone(),
                        artifact: artifact.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&artifact.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "another <quantifier active> <specified artifact>" is the "other" half of "another" in
         * front of a quantifier the text spells out: "{1}, {t}: untap another target artifact.",
         * "{t}: tap another target artifact."
         *
         * "another" is "an" plus "other". The rule below is the reading where the count is
         * written as well -- "target" carries it -- so only the "other" half is left for the
         * determiner and the quantifier the text wrote is kept as it stands; the sibling rule
         * underneath is the reading where the determiner carries both. The specifier is the same
         * `Another` specifier the bare word "other" already builds in front of a noun; what needs
         * a rule of its own is only that the corpus writes the determiner *before* the
         * quantifier, where a specifier list cannot reach. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: another_span,
                })),
                ParserNode::QuantifierActive { count },
                ParserNode::SpecifiedArtifact { artifact },
            ] => ParserNode::ArtifactActive { artifact } => {
                Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: count.clone(),
                        artifact: artifact.add_factor_specifier(object::specified_object::ArtifactSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified artifact>" is a + other artifact */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedArtifact {
                    artifact: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedArtifact { artifact },
                ] => Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: quantifier::PassiveQuantifier::Count(quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *another_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *another_span,
                        }),
                        artifact: artifact.add_factor_specifier(object::specified_object::ArtifactSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified artifact>" is a artifact with an implicit "all" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedArtifact {
                artifact: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactActive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedArtifact { artifact }] => Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: quantifier::ActiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: artifact.span().empty_at_start(),
                        }),
                        artifact: artifact.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified artifact>" is a described artifact with an implicit "all", the passive
         * twin of the rule above: an article-less plural reads the same way whether the text
         * acts on the set or only describes it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedArtifact {
                artifact: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedArtifact { artifact }] => Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::Reference(object::reference::ArtifactReference {
                        quantifier: quantifier::PassiveQuantifier::All(quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: artifact.span().empty_at_start(),
                        }),
                        artifact: artifact.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified artifact>" can be used as a artifact reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedArtifact {
                    artifact: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedArtifact {
                        #[cfg(feature = "spanned_tree")]
                        artifact,
                        ..
                    },
                ] => Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified artifact>" is the active twin of the rule above: an artifact that names
         * itself as the subject of a clause, as in "{t}: this artifact deals 1 damage to any
         * target". See the same rule in `object/land.rs` for why both voices are needed. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::SpecifiedArtifact { artifact },
            ] => ParserNode::ArtifactActive { artifact } => {
                #[cfg(not(feature = "spanned_tree"))]
                let _ = artifact;
                Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: artifact.span().merge(start_span),
                    }),
                })
            }
        },
        /* "it" makes a previously mentionned artifact */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ArtifactActive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned artifact */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::ArtifactActive { artifact } => {
                Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "that artifact" is a previously mentionned artifact, as in "destroy that
         * artifact". Written against the raw noun rather than against a whole
         * specified artifact, the way the other anaphors are: the counted wordings
         * ("target artifact") go through the quantifier rules above, and an anaphor
         * names no count. */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), artifact_token_id()]),
            merged: ParserNode::ArtifactActive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Artifact,
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::ArtifactActive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "that artifact" also makes a previously mentionned artifact that is only
         * described, as in "if that artifact is a Vehicle" */
        ParserRule {
            expanded: RuleLhs::new(&[that_token_id(), artifact_token_id()]),
            merged: ParserNode::ArtifactPassive {
                artifact: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Artifact,
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::ArtifactPassive {
                    artifact: object::Artifact::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(those_anaphor_rules())
}
