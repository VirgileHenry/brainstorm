use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::deed;
use boseiju_tree::ability_tree::object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps an active-form deed into the continuous effect that forbids it.
///
/// Every "<active subject> can't <deed>" wording produces the same shape, only
/// the deed and the slice of the turn it is forbidden in differ.
fn deed_cant_happen(
    deed: deed::ActiveFormDeed,
    restricted_to: Option<boseiju_tree::ability_tree::time::Instant>,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> ParserNode {
    deed_cant_happen_except(
        deed,
        restricted_to,
        None,
        #[cfg(feature = "spanned_tree")]
        span,
    )
}

/// The same wrapper with the narrower deed the ban lets through, as in "this creature can't be
/// blocked except by walls." -- see [`blocked_except_by_rule`].
fn deed_cant_happen_except(
    deed: deed::ActiveFormDeed,
    restricted_to: Option<boseiju_tree::ability_tree::time::Instant>,
    exception: Option<deed::ActiveFormDeed>,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::DeedCantHappen(
                continuous_effect::modify_rules::DeedCantHappenEffect {
                    deed: Box::new(deed),
                    restricted_to,
                    exception: exception.map(Box::new),
                    #[cfg(feature = "spanned_tree")]
                    span,
                },
            ),
        ),
    }
}

/// The auxiliaries that turn a clause into the statement that its deed does not happen.
///
/// "can't" and "doesn't" differ in English only in whether the deed was a choice to begin
/// with: a creature *can't* attack because a restriction forbids the player from declaring
/// it, while a permanent *doesn't* untap because the untap step's turn-based action skips it
/// and no one was choosing anything. Neither distinction reaches the tree -- both wordings say
/// the deed does not happen, which is exactly [`DeedCantHappenEffect`] -- so every rule in
/// this module is generated once per auxiliary rather than once for "can't" and again for a
/// parallel "doesn't" family.
///
/// [`DeedCantHappenEffect`]: continuous_effect::modify_rules::DeedCantHappenEffect
fn forbidding_auxiliaries() -> impl Iterator<Item = Token> {
    [
        Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        /* "lands don't untap ..." -- a plural subject takes the base form ... */
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::DoNot {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::BaseForm,
        }),
        /* ... and "this land doesn't untap ..." the third person singular. `Tensed` folds the
         * tense into the token id, so the two spellings are two tokens and the module has to
         * be generated over both. */
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::DoNot {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }),
    ]
    .into_iter()
}

/// "<active creature> can't be blocked except by <passive creature>" is a forbidden deed with the
/// narrower deed it lets through named, as in "this creature can't be blocked except by walls."
/// (Invisibility, Evil Eye of Orms-by-Gore), "this creature can't be blocked except by creatures
/// with flying." (Treetop Scout, Silhana Ledgewalker, Orchard Spirit, Spire Tracer, ~50 abilities)
/// and "slivers can't be blocked except by slivers." (Shifting Sliver).
///
/// It is **not** the "by <passive creature>" rule with a different preposition: that one bans
/// blocking *by* the creatures it names, and this one bans blocking by everything *but* them, so
/// reusing it would record the opposite of what the sentence says. What the exception holds is a
/// second, narrower deed -- the same `BecomesBlocked` with the blocker filled in -- because that is
/// what the English names, and `DeedCantHappenEffect::exception` is written for exactly that
/// (D-226).
///
/// The clause is read in one go rather than as a tail over a finished `DeedCantHappen`, for the
/// same reason every rule in this module reads its clause whole (D-117) and for one more: a tail
/// would have to reach inside an opaque deed to narrow it, and a reduction that cannot would have
/// to fail the card.
#[track_caller]
fn blocked_except_by_rule(aux: Token) -> ParserRule {
    rule! {
        [
            ParserNode::CreatureActive { creature },
            ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
            ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                token: intermediate::EnglishVerb::Be {
                    #[cfg(feature = "spanned_tree")]
                    span: _be_span,
                },
                tense: boseiju_lexer::Tense::BaseForm,
            })),
            ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                #[cfg(feature = "spanned_tree")]
                span: block_span,
            })),
            ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::Except {
                #[cfg(feature = "spanned_tree")]
                span: _except_span,
            })),
            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
                #[cfg(feature = "spanned_tree")]
                span: _by_span,
            })),
            ParserNode::CreaturePassive { creature: blocking_creature },
        ] => ParserNode::ContinuousEffectKind { kind } => {
            Ok(deed_cant_happen_except(
                deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                    creature: creature.clone(),
                    blocking_creature: None,
                    #[cfg(feature = "spanned_tree")]
                    span: creature.span().merge(block_span),
                }),
                None,
                Some(deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                    creature: creature.clone(),
                    blocking_creature: Some(blocking_creature.clone()),
                    #[cfg(feature = "spanned_tree")]
                    span: creature.span().merge(&blocking_creature.span()),
                })),
                #[cfg(feature = "spanned_tree")]
                creature.span().merge(&blocking_creature.span()),
            ))
        }
    }
}

/// The elided subject of a restriction coordinated with an earlier clause.
///
/// "equipped creature gets +2/+2 and can't block." (Copper Carapace) writes the subject once and
/// lets the second conjunct share it; "equipped creature gets +2/+2 and **it** can't block."
/// writes the same sentence with the pronoun spelled out, and that pronoun already reads as
/// [`boseiju_tree::ability_tree::object::PreviouslyMentionned`]. So the elided subject is that
/// very anaphor with an empty span -- it is the same node, with no text of its own, the way the
/// implicit "you" of "draw a card" is (D-248).
fn elided_creature_subject(#[cfg(feature = "spanned_tree")] span: &boseiju_span::Span) -> object::ActiveCreature {
    object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
        #[cfg(feature = "spanned_tree")]
        span: span.empty_at_start(),
    })
}

/// The same anaphor as the subject of a permanent-subject restriction, for "and doesn't untap".
fn elided_permanent_subject(#[cfg(feature = "spanned_tree")] span: &boseiju_span::Span) -> object::ActivePermanent {
    object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
        #[cfg(feature = "spanned_tree")]
        span: span.empty_at_start(),
    })
}

/// The subject-less twin of each verb phrase [`rules_for_auxiliary`] reads, for one auxiliary.
///
/// English coordinates verb phrases under one subject -- "equipped creature gets +2/+2 **and
/// can't block**." -- and the second conjunct then has no subject node for the rules above to
/// read. Each twin is its rule with that node dropped and the anaphor of
/// [`elided_creature_subject`] put in its place.
///
/// They stop at [`ParserNode::DeedCantHappen`], the same node the spelled-out rules stop at, and
/// that is the whole point of writing them here rather than beside the conjunction: every tail
/// this module hangs on a finished forbidden deed -- "or <deed>", "during <instant>", "by
/// <creature>", "except by <creature>" -- and the rule that closes it into a
/// [`ParserNode::ContinuousEffectKind`] then applies to the elided conjunct for free, so
/// "... and can't attack or block." and "... and doesn't untap during your untap step." need no
/// rule of their own. The imperative list's own "and" joiner puts the two conjuncts together,
/// which is why there is no conjunction rule here and no new node (D-248).
///
/// Only the verb phrases whose subject the coordination actually elides are twinned: the corpus
/// coordinates "can't attack", "can't block", "can't be blocked" and "doesn't untap" after a
/// first conjunct, and spells the subject out for the player-subject and target-subject wordings.
fn elided_subject_rules_for_auxiliary(aux: Token) -> impl Iterator<Item = ParserRule> {
    [
        /* "... and can't attack." */
        rule! {
            [
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Attack(deed::attack::AttackActive::CreatureAttack(deed::attack::CreatureAttack {
                        creature: elided_creature_subject(
                            #[cfg(feature = "spanned_tree")]
                            attack_span,
                        ),
                        attacked: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *attack_span,
                    })),
                })
            }
        },
        /* "... and can't block." */
        rule! {
            [
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Blocks(deed::blocks::BlocksActive {
                        creature: elided_creature_subject(
                            #[cfg(feature = "spanned_tree")]
                            block_span,
                        ),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *block_span,
                    }),
                })
            }
        },
        /* "... and doesn't untap during its controller's next untap step." */
        rule! {
            [
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Untap,
                        #[cfg(feature = "spanned_tree")]
                        span: untap_span,
                    },
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Untap(deed::untap::UntapActive {
                        object: elided_permanent_subject(
                            #[cfg(feature = "spanned_tree")]
                            untap_span,
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: *untap_span,
                    }),
                })
            }
        },
        /* "... and can't be blocked.", and with the "by <creature>" tail of the rule above it,
         * "... and can't be blocked by creatures with flying." */
        rule! {
            [
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                        creature: elided_creature_subject(
                            #[cfg(feature = "spanned_tree")]
                            block_span,
                        ),
                        blocking_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *block_span,
                    }),
                })
            }
        },
        /* "... and can't be blocked by <creature>.", as in "equipped creature gets +3/+3 and
         * can't be blocked by creatures with power 3 or less." (Saddle of the Cavalier). The
         * "by" phrase cannot be a tail over the rule above it -- the spelled-out pair is two
         * rules for the same reason (D-117), a reduction that had to reach into a finished deed
         * to name its blocker would have to fail the card instead. */
        rule! {
            [
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
                    #[cfg(feature = "spanned_tree")]
                    span: _by_span,
                })),
                ParserNode::CreaturePassive { creature: blocking_creature },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                        creature: elided_creature_subject(
                            #[cfg(feature = "spanned_tree")]
                            block_span,
                        ),
                        blocking_creature: Some(blocking_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: block_span.merge(&blocking_creature.span()),
                    }),
                })
            }
        },
    ]
    .into_iter()
}

/// Every "<active subject> <auxiliary> <verb phrase>" reading, for one auxiliary.
///
/// The auxiliary sits between the subject and the verb, so the clause can never be built as a
/// deed and then negated: each rule has to read the subject, the auxiliary and the verb phrase
/// in one go (D-117). That is why the auxiliary is a parameter here instead of a node of its
/// own, and why its id has to be written as an explicit expression -- the pattern on the left
/// only binds the token, while which rule this *is* depends on its value.
fn rules_for_auxiliary(aux: Token) -> impl Iterator<Item = ParserRule> {
    [
        /* "<active creature> can't attack" is a forbidden deed */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Attack(deed::attack::AttackActive::CreatureAttack(deed::attack::CreatureAttack {
                        creature: creature.clone(),
                        attacked: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(attack_span),
                    })),
                })
            }
        },
        /* "<active creature> can't block" is a forbidden deed.
         *
         * The active voice names the blocker and leaves the attacker unsaid, which is what
         * `Blocks::blocked_creature` being optional is for. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Blocks(deed::blocks::BlocksActive {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    }),
                })
            }
        },
        /* "<active permanent> doesn't untap" is a forbidden deed.
         *
         * The subject is a permanent and not a creature: the corpus forbids untapping to
         * lands ("islands don't untap ..."), to artifacts ("this artifact doesn't untap
         * ...") and to the enchanted permanent whatever its type ("enchanted artifact
         * doesn't untap ..."), and `PermanentActive` is what every one of those reduces to.
         *
         * It is the same `Untap` deed "untap target land." builds, seen from the untapped
         * permanent's side -- the deed names the object, never the player whose turn-based
         * action would have done it. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Untap,
                        #[cfg(feature = "spanned_tree")]
                        span: untap_span,
                    },
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Untap(deed::untap::UntapActive {
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(untap_span),
                    }),
                })
            }
        },
        /* "<active creature> can't be blocked" is a forbidden deed.
         *
         * The passive voice names the attacker instead, and leaves the blocker unsaid, so the
         * deed is `BecomesBlocked` rather than `Blocks` with its participants swapped. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                        creature: creature.clone(),
                        blocking_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    }),
                })
            }
        },
        /* "<active creature> can't be blocked by <passive creature>" is a forbidden deed with
         * the blocker named, as in "this creature can't be blocked by creatures with flying."
         *
         * It is the rule above with `BecomesBlocked::blocking_creature` filled in rather than
         * left `None`: the attacker is still the subject of the passive voice, and the "by"
         * phrase names the set of blockers the restriction is about. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: _block_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
                    #[cfg(feature = "spanned_tree")]
                    span: _by_span,
                })),
                ParserNode::CreaturePassive { creature: blocking_creature },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::BecomesBlocked(deed::becomes_blocked::BecomesBlockedActive {
                        creature: creature.clone(),
                        blocking_creature: Some(blocking_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocking_creature.span()),
                    }),
                })
            }
        },
        /* "<active permanent> can't be the target of <passive stack object>" is a forbidden
         * deed, as in "this creature can't be the target of blue or black spells." and
         * "creatures you control can't be the targets of blue spells or abilities from blue
         * sources."
         *
         * The deed is the `BecomesTheTarget` of `deed/becomes_the_target.rs` (D-169), read
         * whole the way every rule in this module reads its clause: the auxiliary sits between
         * the subject and the verb, so the ban can never be built over a finished deed.
         *
         * The subject is a permanent and not a creature because the corpus bans targeting to
         * "creatures", "this creature", "enchanted creature" and "permanents you control"
         * alike, and the creature-to-permanent lifting rule makes all of those one rule --
         * the same argument the deed itself makes for typing its object that way.
         *
         * "the targets of" needs no rule of its own: the lexer folds "target" and "targets"
         * into one `CountSpecifier::Target`, so the plural subject reads with this rule. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _article_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: _target_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::BecomesTheTarget(deed::becomes_the_target::BecomesTheTargetActive {
                        object: permanent.clone(),
                        stack_obj: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&spell.span()),
                    }),
                })
            }
        },
        /* "<active player> can't cast <passive spell>" is a forbidden deed.
         *
         * The deed itself already exists as "<active player> cast <passive spell>" in
         * `deed/cast.rs`, but the modal auxiliary sits between the subject and the verb, so
         * the clause can never be built as a deed and then negated: the forbidden form has to
         * read the whole clause at once, which is what every rule in this module does. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Cast(deed::cast::Cast {
                        caster: player.clone(),
                        spell: spell.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    }),
                })
            }
        },
        /* "<active permanent> can't be regenerated" is a forbidden deed, as in "destroy target
         * nonblack creature. it can't be regenerated." and "destroy all creatures. they can't
         * be regenerated."
         *
         * The deed is the `Regenerate` of `deed/regenerate.rs` seen from the permanent's side:
         * the active form "regenerate target creature" names the permanent the shield would be
         * created for and never the player who would have created it, so the forbidden form
         * names exactly the same participant and the node needs no passive voice of its own.
         *
         * The subject is a permanent and not a creature because the corpus forbids
         * regeneration to anything it destroys -- "artifacts destroyed this way can't be
         * regenerated." -- and `PermanentActive` is what the creature wordings lift to anyway.
         *
         * "regenerated" lexes as the keyword action in the simple past, not the base form the
         * imperative "regenerate this creature" uses, which is what keeps this rule and the
         * active deed apart. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::SimplePast,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Regenerate,
                        #[cfg(feature = "spanned_tree")]
                        span: regenerate_span,
                    },
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Regenerate(deed::regenerate::Regenerate {
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(regenerate_span),
                    }),
                })
            }
        },
        /* "<active player> can't play <passive card>" is a forbidden deed, as in "you can't
         * play lands." and "target player can't play lands this turn."
         *
         * The same shape as "can't cast" above, over the play deed `deed/play.rs` builds: the
         * auxiliary sits between the subject and the verb, so the clause is read whole rather
         * than built as a deed and then negated. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::Play(deed::play::Play {
                        player: player.clone(),
                        card: card.clone(),
                        mana_cost_waiver: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    }),
                })
            }
        },
        /* "<active player> can't gain life" is a forbidden deed.
         *
         * No amount is named -- it is every gain that is forbidden, whatever its size -- so
         * the amount is the "any number" the amountless "whenever you gain life" already
         * uses, spanning nothing at the start of the noun. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(_aux) = ParserNode::LexerToken(aux.clone()),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: _gain_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: life_span,
                })),
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: deed::Deed::GainLife(deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                            boseiju_tree::ability_tree::number::AnyNumber {
                                #[cfg(feature = "spanned_tree")]
                                span: life_span.empty_at_start(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(life_span),
                    }),
                })
            }
        },
    ]
    .into_iter()
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    let per_auxiliary = forbidding_auxiliaries()
        .flat_map(rules_for_auxiliary)
        .chain(forbidding_auxiliaries().flat_map(elided_subject_rules_for_auxiliary))
        .chain(forbidding_auxiliaries().map(blocked_except_by_rule));

    let shared = [
        /* "<forbidden deed> or <shared subject deed>" forbids one among those deeds: the
         * subject and the "can't" are written once and every verb shares them, as in
         * "this creature can't attack or block". The rule is binary, so a longer
         * enumeration nests to the left and `one_among_deeds` splices the alternatives. */
        rule! {
            [
                ParserNode::DeedCantHappen { deed: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: _or_span,
                })),
                ParserNode::DeedActiveFormSharedSubject { deed: right },
            ] => ParserNode::DeedCantHappen { deed } => {
                Ok(ParserNode::DeedCantHappen {
                    deed: crate::ability_tree::rules::deed::shared_subject::one_among_deeds(left, right)?,
                })
            }
        },
        /* "<subject> can't <forbidden deed>" is a rule modification effect: it is the game
         * that is not allowed to let the deed happen, so nothing about the subject changes */
        rule! {
            [ParserNode::DeedCantHappen { deed }] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_cant_happen(
                    deed.clone(),
                    None,
                    #[cfg(feature = "spanned_tree")]
                    deed.span(),
                ))
            }
        },
        /* "<subject> doesn't <forbidden deed> during <recurrent instant>" forbids the deed
         * only in one slice of the turn, as in "this artifact doesn't untap during your untap
         * step."
         *
         * The restriction is written over the *finished* forbidden deed rather than once per
         * verb phrase, the way `deed/move_card.rs` writes "under <player>'s control" over a
         * finished move: the clause is a tail on the sentence and says nothing about which
         * deed it follows, so every "can't" and "doesn't" wording takes it for free. */
        rule! {
            [
                ParserNode::DeedCantHappen { deed },
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: _during_span,
                })),
                ParserNode::RecurrentInstant { instant },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_cant_happen(
                    deed.clone(),
                    Some(boseiju_tree::ability_tree::time::Instant::Reccurent(instant.clone())),
                    #[cfg(feature = "spanned_tree")]
                    deed.span().merge(&instant.span()),
                ))
            }
        },
        /* "<subject> doesn't <forbidden deed> during <incoming instant>" is the same tail over
         * the one-shot slice of the turn: "it doesn't untap during its controller's next
         * untap step." forbids exactly one untap rather than every one of them. */
        rule! {
            [
                ParserNode::DeedCantHappen { deed },
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: _during_span,
                })),
                ParserNode::IncomingInstant { instant },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_cant_happen(
                    deed.clone(),
                    Some(boseiju_tree::ability_tree::time::Instant::Incoming(instant.clone())),
                    #[cfg(feature = "spanned_tree")]
                    deed.span().merge(&instant.span()),
                ))
            }
        },
    ];

    per_auxiliary.chain(shared)
}
