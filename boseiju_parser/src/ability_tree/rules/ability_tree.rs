use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<ability>." is an ability tree on its own */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Ability {
                    ability: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::AbilityTree {
                tree: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Ability { ability },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::AbilityTree {
                    tree: {
                        let mut abilities = boseiju_tree::HeapArrayVec::new();
                        abilities.push(ability.clone());
                        boseiju_tree::AbilityTree {
                            abilities,
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(end_span),
                        }
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<multiple keyword abilities>" is an ab tree */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::MultipleKeywordAbilities {
                abilities: Default::default(),
            }
            .id()]),
            merged: ParserNode::AbilityTree {
                tree: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::MultipleKeywordAbilities { abilities }] => Ok(ParserNode::AbilityTree {
                    tree: {
                        let mut ab_tree = boseiju_tree::HeapArrayVec::new();
                        for ab in abilities.abilities.iter() {
                            ab_tree.push(boseiju_tree::ability_tree::ability::Ability::KeywordAbility(ab.clone()));
                        }
                        boseiju_tree::AbilityTree {
                            abilities: ab_tree,
                            #[cfg(feature = "spanned_tree")]
                            span: abilities.span,
                        }
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Abilities separated by new lines can be merged into a single ability tree */
        /* Fixme: fixed number of abilities per cards ? */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::AbilityTree {
                    tree: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Ability {
                    ability: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::AbilityTree {
                tree: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::AbilityTree { tree },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine { .. })),
                    ParserNode::Ability { ability },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::AbilityTree {
                    tree: {
                        let mut abilities = tree.abilities.clone();
                        abilities.push(ability.clone());
                        boseiju_tree::AbilityTree {
                            abilities,
                            #[cfg(feature = "spanned_tree")]
                            span: tree.span.merge(end_span),
                        }
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Abilities separated by new lines can be merged into a single ability tree */
        /* Fixme: fixed number of abilities per cards ? */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::AbilityTree {
                    tree: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::MultipleKeywordAbilities {
                    abilities: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::AbilityTree {
                tree: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::AbilityTree { tree },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine { .. })),
                    ParserNode::MultipleKeywordAbilities { abilities },
                ] => Ok(ParserNode::AbilityTree {
                    tree: {
                        let mut ab_tree = tree.abilities.clone();
                        for ab in abilities.abilities.iter() {
                            ab_tree.push(boseiju_tree::ability_tree::ability::Ability::KeywordAbility(ab.clone()));
                        }
                        boseiju_tree::AbilityTree {
                            abilities: ab_tree,
                            #[cfg(feature = "spanned_tree")]
                            span: tree.span().merge(&abilities.span),
                        }
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "Start your engines!" is an ability tree on its own.
         *
         * It is the one ability word the corpus ever writes alone: every other one labels a
         * written ability and only means anything together with it, which is the em-dash rule in
         * `rules/ability.rs`. "Start your engines!" is a keyword ability [CR 702.179a] that
         * `mtg_data` types as an ability word, so like a keyword ability it is written with no
         * closing dot -- 41 abilities, not one of them followed by an em dash or a dot. That is
         * why these two rules build an `AbilityTree` directly: an `Ability` only closes into a
         * tree with a `Dot` after it, and the dot-less path above is reserved for
         * `MultipleKeywordAbilities`, which can only hold keyword abilities.
         *
         * They are keyed on the lexer token rather than on `ParserNode::AbilityWord` because a
         * named-field `ParserNode` variant carries exactly one id whatever its payload, so every
         * ability word is one and the same grammar symbol -- a rule keyed there could not tell
         * this word from "battalion". See `D-202`. */
        rule! {
            [
                ParserNode::LexerToken(Token::AbilityWord(intermediate::AbilityWord {
                    ability_word: mtg_data::AbilityWord::StartYourEngines,
                    #[cfg(feature = "spanned_tree")]
                    span: word_span,
                })),
            ] => ParserNode::AbilityTree { tree } => {
                let mut abilities = boseiju_tree::HeapArrayVec::new();
                abilities.push(start_your_engines(
                    #[cfg(feature = "spanned_tree")]
                    *word_span,
                ));
                Ok(ParserNode::AbilityTree {
                    tree: boseiju_tree::AbilityTree {
                        abilities,
                        #[cfg(feature = "spanned_tree")]
                        span: *word_span,
                    },
                })
            }
        },
        /* "<ability tree>\nStart your engines!" appends it to the abilities already read, which
         * is where most of the printings put it. */
        rule! {
            [
                ParserNode::AbilityTree { tree },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: _new_line_span,
                })),
                ParserNode::LexerToken(Token::AbilityWord(intermediate::AbilityWord {
                    ability_word: mtg_data::AbilityWord::StartYourEngines,
                    #[cfg(feature = "spanned_tree")]
                    span: word_span,
                })),
            ] => ParserNode::AbilityTree { tree } => {
                let mut abilities = tree.abilities.clone();
                abilities.push(start_your_engines(
                    #[cfg(feature = "spanned_tree")]
                    *word_span,
                ));
                Ok(ParserNode::AbilityTree {
                    tree: boseiju_tree::AbilityTree {
                        abilities,
                        #[cfg(feature = "spanned_tree")]
                        span: tree.span().merge(word_span),
                    },
                })
            }
        },
        /* "<ability tree>\n<level band>" appends a Level Up creature's band to the abilities
         * already read.
         *
         * A band is two lines -- "level 1-3" and the "4/4" under it -- and neither carries a
         * closing dot, so like "Start your engines!" above it cannot reach a tree through the
         * `Ability` + `Dot` rule. It is keyed on `ParserNode::LevelBand`, a symbol only
         * `rules/level_band.rs` produces, so the dot-less path it opens cannot widen to any
         * other ability. See `D-207`.
         *
         * There is no standalone "<level band>" rule beside it: a leveler's text always opens
         * with its "level up <cost>" keyword ability [CR 711.1], so a band is never the first
         * line of a card. */
        rule! {
            [
                ParserNode::AbilityTree { tree },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: _new_line_span,
                })),
                ParserNode::LevelBand { band },
            ] => ParserNode::AbilityTree { tree } => {
                let mut abilities = tree.abilities.clone();
                abilities
                    .try_push(boseiju_tree::ability_tree::ability::Ability::LevelBand(band.clone()))
                    .map_err(|_| "Too many abilities on a single card")?;
                Ok(ParserNode::AbilityTree {
                    tree: boseiju_tree::AbilityTree {
                        abilities,
                        #[cfg(feature = "spanned_tree")]
                        span: tree.span().merge(&band.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}

/// The ability "Start your engines!" writes, with the span of the word it was written as.
fn start_your_engines(#[cfg(feature = "spanned_tree")] span: boseiju_span::Span) -> boseiju_tree::ability_tree::ability::Ability {
    use boseiju_tree::ability_tree::ability::ability_word::ExpandedAbilityWord;
    use boseiju_tree::ability_tree::ability::ability_word::StandaloneAbilityWord;

    boseiju_tree::ability_tree::ability::Ability::StandaloneAbilityWord(ExpandedAbilityWord::Standalone(StandaloneAbilityWord {
        ability_word: boseiju_lexer::terminal::StandaloneAbilityWord::StartYourEngines,
        #[cfg(feature = "spanned_tree")]
        span,
    }))
}
