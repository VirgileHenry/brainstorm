use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Conjoin two spell kinds into the one among kind a disjunction names.
///
/// This is `permanent_kind::one_among_permanent_kinds` over the spell enum, and for the same
/// reason: a three-way disjunction is parsed left to right, so by the time the last alternative
/// arrives the left side is already a `OneAmong` and the new alternative belongs *in* it. Pushing
/// both sides into a fresh list instead would make "instant, sorcery, or creature spell" a two-way
/// choice whose left branch is a two-way choice, which is not what the sentence says.
fn one_among_spell_kinds(
    left: &object::kind::SpellKind,
    right: &object::kind::SpellKind,
) -> Result<object::kind::SpellKind, &'static str> {
    const TOO_MANY: &str = "Too many alternatives for a single one among reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        object::kind::SpellKind::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(object::kind::SpellKind::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

/// "instant" and "sorcery" are spell kinds in their own right, as in "counter target instant
/// spell" or, through the "<spell kind> or <spell kind>" rule below, "whenever you cast an
/// instant or sorcery spell".
///
/// This is `card_kind::non_permanent_rules` with the other kind enum: the same two words name a
/// card in a graveyard and a spell on the stack, and neither has a permanent family to lift
/// through, so each enum needs the type word turned into a kind directly.
fn non_permanent_rules() -> impl Iterator<Item = ParserRule> {
    super::non_permanent_card_types().into_iter().map(|card_type| {
        rule! {
            [
                /* The id depends on which card type this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::CardType(card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: object::kind::SpellKind::NonPermanent(object::kind::NonPermanentKind {
                        card_type: *card_type,
                        #[cfg(feature = "spanned_tree")]
                        span: card_type.span(),
                    }),
                })
            }
        }
    })
}

/// The tree-side ability an ability word on the stack names.
///
/// Written as a free function because a reduction is a plain `fn` pointer and cannot capture the
/// word its rule was generated for; it reads it back out of the token that matched instead, the
/// same way `rules/zone.rs` reads an end of a zone back. Every `AbilityKind` word keys a rule, so
/// the match is total and there is nothing to fail on.
fn stack_ability_kind(ability_kind: &intermediate::AbilityKind) -> object::kind::StackAbilityKind {
    use object::kind::StackAbilityKind;
    #[cfg(feature = "spanned_tree")]
    let span = ability_kind.span();
    match ability_kind {
        intermediate::AbilityKind::Ability { .. } => StackAbilityKind::Ability {
            #[cfg(feature = "spanned_tree")]
            span,
        },
        intermediate::AbilityKind::ActivatedAbility { .. } => StackAbilityKind::Activated {
            #[cfg(feature = "spanned_tree")]
            span,
        },
        intermediate::AbilityKind::TriggeredAbility { .. } => StackAbilityKind::Triggered {
            #[cfg(feature = "spanned_tree")]
            span,
        },
        intermediate::AbilityKind::LoyaltyAbility { .. } => StackAbilityKind::Loyalty {
            #[cfg(feature = "spanned_tree")]
            span,
        },
        intermediate::AbilityKind::FinalChapterAbility { .. } => StackAbilityKind::FinalChapter {
            #[cfg(feature = "spanned_tree")]
            span,
        },
    }
}

/// "ability", "activated ability", "triggered ability", "loyalty ability" and "final chapter
/// ability" are spell kinds, which is what makes the coordination rules below reach them:
/// "counter target spell or ability", "counter up to four target spells and/or abilities".
///
/// An ability on the stack is the other stack object [CR 113.3], and `SpellKind` is the
/// stack-object kind in all but name -- the "and/or" rule below already cites
/// "spells and/or abilities" as its example.
fn stack_ability_rules() -> impl Iterator<Item = ParserRule> {
    [
        intermediate::AbilityKind::Ability {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::AbilityKind::ActivatedAbility {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::AbilityKind::TriggeredAbility {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::AbilityKind::LoyaltyAbility {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::AbilityKind::FinalChapterAbility {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .map(|ability_kind| {
        rule! {
            [
                /* The id depends on which word this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::AbilityKind(matched_ability_kind))
                    = ParserNode::LexerToken(Token::AbilityKind(ability_kind)),
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: object::kind::SpellKind::Ability(stack_ability_kind(matched_ability_kind)),
                })
            }
        }
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "spell" is the default spell kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::SpellKind {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::SpellKind {
                    spell: object::kind::SpellKind::Spell {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified permanent>" can be used as a spell kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPermanent {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellKind {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPermanent { permanent }] => Ok(ParserNode::SpellKind {
                    spell: object::kind::SpellKind::Permanent(permanent.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell kind> or <spell kind>" makes a one among kind */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::SpellKind {
                    spell: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpellKind {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellKind {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellKind { spell: c1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::SpellKind { spell: c2 },
                ] => Ok(ParserNode::SpellKind {
                    spell: one_among_spell_kinds(c1, c2)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell kind>, <spell kind>" is the same one among kind written with the comma oracle
         * text separates the alternatives of a longer list with: "counter target instant,
         * sorcery, or creature spell." is the "or" rule above over a list of three. */
        rule! {
            [
                ParserNode::SpellKind { spell: c1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::SpellKind { spell: c2 },
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: one_among_spell_kinds(c1, c2)?,
                })
            }
        },
        /* "<spell kind>, or <spell kind>" closes that list: oracle text keeps the serial comma,
         * so the last alternative of a three-way choice is written ", or creature" and the comma
         * there is glue on the conjunction rather than a separator of its own. */
        rule! {
            [
                ParserNode::SpellKind { spell: c1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: _or_span,
                })),
                ParserNode::SpellKind { spell: c2 },
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: one_among_spell_kinds(c1, c2)?,
                })
            }
        },
        /* "<spell kind> and/or <spell kind>" is the same one among kind, for the reason stated on
         * `permanent_kind`'s "and/or" rule: the wording says what an object may be, and the count
         * that tells it from a plain "or" sits above the kind. "counter up to four target spells
         * and/or abilities." */
        rule! {
            [
                ParserNode::SpellKind { spell: c1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::SpellKind { spell: c2 },
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: one_among_spell_kinds(c1, c2)?,
                })
            }
        },
        /* "<spell kind>, and/or <spell kind>" closes a longer such list */
        rule! {
            [
                ParserNode::SpellKind { spell: c1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::SpellKind { spell: c2 },
            ] => ParserNode::SpellKind { spell } => {
                Ok(ParserNode::SpellKind {
                    spell: one_among_spell_kinds(c1, c2)?,
                })
            }
        },
    ]
    .into_iter()
    .chain(non_permanent_rules())
    .chain(stack_ability_rules())
}
