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
        /* "<cost>: level <number>" is a Class's level-up activated ability [CR 717.2], and it is
         * an ability tree on its own.
         *
         * This is the one activated ability Oracle text writes with no closing period, because
         * its effect is a bare level rather than a sentence: all 68 printings of it read
         * "{3}{R}{G}: Level 3", not one of them dotted. So, like "Start your engines!" above, it
         * cannot reach a tree through the `Ability` + `Dot` rule.
         *
         * Making `Ability -> AbilityTree` dot-less in general is what must *not* happen instead:
         * it would hand every dotted card a second derivation of its last ability, and
         * `parse_ability_tree` reports a top-level ambiguity as a failure -- the same argument
         * the comment at the top of `rules/imperative_list.rs` makes about why there is no dot
         * joiner there. Keying on `DeedBecomeLevelActive`, a symbol only
         * `rules/deed/become_level.rs` produces, means these two rules cannot reach any other
         * wording. See `D-206`. */
        rule! {
            [
                ParserNode::Cost { cost },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Colons {
                    #[cfg(feature = "spanned_tree")]
                    span: _colons_span,
                })),
                ParserNode::DeedBecomeLevelActive { deed },
            ] => ParserNode::AbilityTree { tree } => {
                let mut abilities = boseiju_tree::HeapArrayVec::new();
                abilities.push(level_up_ability(cost, deed));
                Ok(ParserNode::AbilityTree {
                    tree: boseiju_tree::AbilityTree {
                        abilities,
                        #[cfg(feature = "spanned_tree")]
                        span: cost.span().merge(&deed.span()),
                    },
                })
            }
        },
        /* "<ability tree>\n<cost>: level <number>" appends it to the abilities already read,
         * which is where every printing but the first level puts it. */
        rule! {
            [
                ParserNode::AbilityTree { tree },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: _new_line_span,
                })),
                ParserNode::Cost { cost },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Colons {
                    #[cfg(feature = "spanned_tree")]
                    span: _colons_span,
                })),
                ParserNode::DeedBecomeLevelActive { deed },
            ] => ParserNode::AbilityTree { tree } => {
                let mut abilities = tree.abilities.clone();
                abilities
                    .try_push(level_up_ability(cost, deed))
                    .map_err(|_| "Too many abilities on a single card")?;
                Ok(ParserNode::AbilityTree {
                    tree: boseiju_tree::AbilityTree {
                        abilities,
                        #[cfg(feature = "spanned_tree")]
                        span: tree.span().merge(&deed.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}

/// The activated ability "`<cost>`: Level `<number>`" writes.
///
/// The nesting between the ability and the deed -- imperative, imperative list, statement, spell
/// ability -- has one child each and nothing of its own to carry, so it is built here once for
/// both of the rules above, beside the [`start_your_engines`] helper that does the same job for
/// the other ability Oracle text writes with no period.
fn level_up_ability(
    cost: &boseiju_tree::ability_tree::cost::Cost,
    deed: &boseiju_tree::ability_tree::deed::become_level::BecomeLevelActive,
) -> boseiju_tree::ability_tree::ability::Ability {
    use boseiju_tree::ability_tree::ability::Ability;
    use boseiju_tree::ability_tree::ability::WrittenAbility;
    use boseiju_tree::ability_tree::ability::activated::ActivatedAbility;
    use boseiju_tree::ability_tree::ability::spell::SpellAbility;
    use boseiju_tree::ability_tree::imperative::Imperative;
    use boseiju_tree::ability_tree::imperative_list::ImperativeList;
    use boseiju_tree::ability_tree::player_action::PlayerAction;
    use boseiju_tree::ability_tree::statement::Statement;

    let imperative = Imperative {
        action: PlayerAction::BecomeLevel(deed.clone()),
        #[cfg(feature = "spanned_tree")]
        span: deed.span(),
    };

    let mut imperatives = boseiju_tree::HeapArrayVec::new();
    imperatives.push(imperative);
    let list = ImperativeList {
        imperatives,
        #[cfg(feature = "spanned_tree")]
        span: deed.span(),
    };

    let mut effects = boseiju_tree::HeapArrayVec::new();
    effects.push(Statement::Imperatives(list));
    let effect = SpellAbility {
        effects,
        #[cfg(feature = "spanned_tree")]
        span: deed.span(),
    };

    Ability::Written(WrittenAbility::Activated(ActivatedAbility {
        effect,
        cost: cost.clone(),
        restriction: None,
        #[cfg(feature = "spanned_tree")]
        span: cost.span().merge(&deed.span()),
    }))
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
