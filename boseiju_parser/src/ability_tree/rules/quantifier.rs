use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "A" is the minimal passive quantifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(
                &[ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id()],
            ),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "An" is also the minimal passive quantifier specifier. Is this `allomorphy` ? */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Numbers on their own can make passive quantifiers */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::Number {
                number: Default::default(),
            }
            .id()]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::Number { number }] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* A number on its own is an active quantifier too: "untap up to two lands.", "exile two
         * cards from your graveyard.", "put up to two land cards from your hand onto the
         * battlefield tapped."
         *
         * Nothing in those says *which* objects, the way "target" and "all" do -- the player
         * resolving the effect picks them -- but the text still acts on them, so the count has
         * to be readable in the active voice as well. Written against the finished number rather
         * than against the words, so every number the corpus can write in front of a noun
         * ("two", "x", "up to three", "that many") reads the same way here as it already does in
         * the passive rule above. */
        rule! {
            [
                ParserNode::Number { number },
            ] => ParserNode::QuantifierActive { count } => {
                Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                })
            }
        },
        /* "A" is the minimal active quantifier, the active twin of the first rule in this
         * module: "exile a card from a graveyard.", "untap a land." */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::QuantifierActive { count } => {
                Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
        /* "An" is the same minimal active quantifier, spelled for a vowel. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::QuantifierActive { count } => {
                Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
        /* "<number> target" is an active quantifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target { .. })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Target(
                        boseiju_tree::ability_tree::quantifier::TargetQuantifier {
                            number: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "Target" alone is a shortcut for "a target" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::CountSpecifier(
                intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Target(
                        boseiju_tree::ability_tree::quantifier::TargetQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: span.empty_at_start(),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "All" is a count specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                        boseiju_tree::ability_tree::quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "All" is a passive count specifier too, as in "at the beginning of each player's
         * upkeep": there the set is described rather than acted upon, so the same word that
         * reads as an active quantifier above has to have a passive reading as well. */
        rule! {
            [
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::QuantifierPassive { count } => {
                Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::All(
                        boseiju_tree::ability_tree::quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
        /* "another <quantifier active>" is an active quantifier with an "other" in it:
         * "another target creature", "another target permanent", "another target artifact".
         *
         * "another" is "an" plus "other". When the count is written as well -- and "target" is
         * the only count the corpus writes after it -- the "an" has nothing left to say, so the
         * quantifier the text wrote is kept as it stands and the word contributes only the
         * "other". That half is the same `Another` specifier the bare word "other" already
         * builds in front of a noun ("other creatures you control get +1/+1."); what needs a
         * rule is that the corpus writes it *before* the count, where a specifier list cannot
         * reach. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: another_span,
                })),
                ParserNode::QuantifierActive { count },
            ] => ParserNode::QuantifierActiveOther { count } => {
                Ok(ParserNode::QuantifierActiveOther {
                    count: crate::ability_tree::node::OtherActiveQuantifier {
                        count: count.clone(),
                        another: boseiju_tree::ability_tree::object::specified_object::AnotherObjectSpecifier {
                            #[cfg(feature = "spanned_tree")]
                            span: *another_span,
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: another_span.merge(&count.span()),
                    },
                })
            }
        },
        /* "<number> other target" is the same quantifier with the count spelled out separately:
         * "untap two other target legendary creatures.", "exile up to one other target
         * creature.", "destroy one other target creature."
         *
         * Here the two halves of "another" are two words with the count in between, so the
         * count cannot be read off a finished active quantifier -- "two other target" is not
         * "two target" with a word in front of it. The rule rebuilds the target quantifier from
         * the number the way "<number> target" above does, and takes the specifier off "other". */
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: other_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: target_span,
                })),
            ] => ParserNode::QuantifierActiveOther { count } => {
                Ok(ParserNode::QuantifierActiveOther {
                    count: crate::ability_tree::node::OtherActiveQuantifier {
                        count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Target(
                            boseiju_tree::ability_tree::quantifier::TargetQuantifier {
                                number: number.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: number.span(),
                            },
                        ),
                        another: boseiju_tree::ability_tree::object::specified_object::AnotherObjectSpecifier {
                            #[cfg(feature = "spanned_tree")]
                            span: *other_span,
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(target_span),
                    },
                })
            }
        },
        /* "the next" is the ordinal quantifier, as in "the next spell you cast this turn has
         * convoke." and "the next creature spell you cast this turn can't be countered."
         *
         * It is written where a count would be and it reads like one, but it does not count a
         * set that already exists: the object it picks is the first one to come along after the
         * effect is created, so neither "all" nor a flat one can stand in for it (see
         * `NextQuantifier`). Both readings are given, because the same phrase introduces an
         * object the text only describes ("the next spell you cast this turn costs {1} less to
         * cast") and one it acts upon ("the next spell you cast this turn gains storm"). */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                    #[cfg(feature = "spanned_tree")]
                    span: next_span,
                })),
            ] => ParserNode::QuantifierPassive { count } => {
                Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Next(
                        boseiju_tree::ability_tree::quantifier::NextQuantifier {
                            #[cfg(feature = "spanned_tree")]
                            span: the_span.merge(next_span),
                        },
                    ),
                })
            }
        },
        /* "the next" read as the quantifier of an object the text acts upon, the active twin of
         * the rule above. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                    #[cfg(feature = "spanned_tree")]
                    span: next_span,
                })),
            ] => ParserNode::QuantifierActive { count } => {
                Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Next(
                        boseiju_tree::ability_tree::quantifier::NextQuantifier {
                            #[cfg(feature = "spanned_tree")]
                            span: the_span.merge(next_span),
                        },
                    ),
                })
            }
        },
        /* "No" is the zero count passive quantifier, as in "you control no creatures" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 0,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
