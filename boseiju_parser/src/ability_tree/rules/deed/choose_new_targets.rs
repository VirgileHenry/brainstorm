//! Rules for the retargeting deed.
//!
//! "you may choose new targets for the copy.", "you may choose new targets for target spell." The
//! sentence is written with a "may" on every card that writes it at all, and the "may" is read by
//! the "`<player>` may `<imperative list>`" shape already, so this module builds the imperative
//! alone: the bare "choose new targets for `<retargeted>`" with its implicit "you".
//!
//! "choose" here is not `deed/choose.rs`'s verb. That one picks a characteristic ("choose a
//! creature type"); this one names something already on the stack and changes how it resolves,
//! which is why the two take different objects and are different deeds.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "the copy" is the one copy the effect before this sentence has just made. The noun is
         * the same `PlayerAction::Copy` token the verb is, so the plural is told from the
         * singular by its tense: "copy" is the base form, "copies" the third person one. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span,
                    },
                })),
            ] => ParserNode::RetargetedObject { retargeted } => {
                Ok(ParserNode::RetargetedObject {
                    retargeted: boseiju_tree::ability_tree::deed::choose_new_targets::RetargetedObject::Copies(
                        boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopies {
                            count: boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopiesCount::One,
                            #[cfg(feature = "spanned_tree")]
                            span: the_span.merge(&copy_span),
                        },
                    ),
                })
            }
        },
        /* "the copies", the plural of the rule above */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span,
                    },
                })),
            ] => ParserNode::RetargetedObject { retargeted } => {
                Ok(ParserNode::RetargetedObject {
                    retargeted: boseiju_tree::ability_tree::deed::choose_new_targets::RetargetedObject::Copies(
                        boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopies {
                            count: boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopiesCount::Several,
                            #[cfg(feature = "spanned_tree")]
                            span: the_span.merge(&copy_span),
                        },
                    ),
                })
            }
        },
        /* "that copy" -- the demonstrative the same sentence writes when the copy was made by an
         * earlier sentence rather than by this one. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: that_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span,
                    },
                })),
            ] => ParserNode::RetargetedObject { retargeted } => {
                Ok(ParserNode::RetargetedObject {
                    retargeted: boseiju_tree::ability_tree::deed::choose_new_targets::RetargetedObject::Copies(
                        boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopies {
                            count: boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopiesCount::One,
                            #[cfg(feature = "spanned_tree")]
                            span: that_span.merge(&copy_span),
                        },
                    ),
                })
            }
        },
        /* "those copies", the plural of the rule above */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::Those {
                    #[cfg(feature = "spanned_tree")]
                    span: those_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span,
                    },
                })),
            ] => ParserNode::RetargetedObject { retargeted } => {
                Ok(ParserNode::RetargetedObject {
                    retargeted: boseiju_tree::ability_tree::deed::choose_new_targets::RetargetedObject::Copies(
                        boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopies {
                            count: boseiju_tree::ability_tree::deed::choose_new_targets::CreatedCopiesCount::Several,
                            #[cfg(feature = "spanned_tree")]
                            span: those_span.merge(&copy_span),
                        },
                    ),
                })
            }
        },
        /* "<active spell>" is retargetable too: "target spell", "target spell or ability",
         * "that spell", "it" -- the same reference `deed/counter.rs` and `deed/copy.rs` take. */
        rule! {
            [ParserNode::SpellActive { spell }] => ParserNode::RetargetedObject { retargeted } => {
                Ok(ParserNode::RetargetedObject {
                    retargeted: boseiju_tree::ability_tree::deed::choose_new_targets::RetargetedObject::Spell(
                        spell.clone(),
                    ),
                })
            }
        },
        /* "choose new targets for <retargeted>" is an active retargeting deed with an implicit
         * "you". "targets" is the same `CountSpecifier::Target` token "target creature" writes;
         * the determiner "new" before it is what makes this phrase a noun rather than a
         * quantifier. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::New {
                    #[cfg(feature = "spanned_tree")]
                    span: _new_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: _targets_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                    #[cfg(feature = "spanned_tree")]
                    span: _for_span,
                })),
                ParserNode::RetargetedObject { retargeted },
            ] => ParserNode::DeedChooseNewTargetsActive { deed } => {
                Ok(ParserNode::DeedChooseNewTargetsActive {
                    deed: boseiju_tree::ability_tree::deed::choose_new_targets::ChooseNewTargetsActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span.empty_at_start(),
                            },
                        ),
                        retargeted: retargeted.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span.merge(&retargeted.span()),
                    },
                })
            }
        },
        /* "choose a new target for <retargeted>", the singular of the rule above: a spell with one
         * target is retargeted with "you may choose a new target for the copy." and one with
         * several with "you may choose new targets for the copy.", which is agreement with the
         * retargeted spell rather than a second reading, so both rules build the same deed. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: _a_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::New {
                    #[cfg(feature = "spanned_tree")]
                    span: _new_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: _target_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                    #[cfg(feature = "spanned_tree")]
                    span: _for_span,
                })),
                ParserNode::RetargetedObject { retargeted },
            ] => ParserNode::DeedChooseNewTargetsActive { deed } => {
                Ok(ParserNode::DeedChooseNewTargetsActive {
                    deed: boseiju_tree::ability_tree::deed::choose_new_targets::ChooseNewTargetsActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span.empty_at_start(),
                            },
                        ),
                        retargeted: retargeted.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span.merge(&retargeted.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
