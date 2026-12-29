mod top_cards_of_library;

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "that card" and "those cards" are anaphoric card references, as in "exile that card" or
/// "put those cards into your graveyard". The card family had no demonstrative anaphor at all
/// -- only "this card", which is the self reference -- although every permanent kind has had
/// one for a while, so these are the four rules that bring it in line.
///
/// Like the other families' anaphors they are written against the bare "card" noun rather than
/// against a whole specified card: the counted wordings ("target card", "two cards") go through
/// the quantifier rules above, and an anaphor names no count. For the same reason the plural
/// says no more about how many than the singular does -- the count belongs to the antecedent,
/// which the sentence that introduced it already carries -- so both demonstratives reduce to
/// the same node, read both ways (active, for a clause acting on the cards, and passive, for
/// one only describing them).
fn demonstrative_anaphor_rules() -> [ParserRule; 4] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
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
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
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
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// "the rest" is the anaphor naming what is left of a set after the clause before it took part of
/// it: "reveal the top four cards of your library. put all goblin cards revealed this way into
/// your hand and the rest on the bottom of your library in any order." (Goblin Ringleader), "look
/// at the top four cards of your library. you may reveal a creature card from among them and put
/// it into your hand. put the rest on the bottom of your library in any order." (Foul Emissary).
///
/// Written here beside the demonstratives above, and for the same reasons: the lexer hands "the
/// rest" over as one token with nothing under it, an anaphor names no count, and the clause around
/// it decides whether the cards are being acted on or only described -- hence the same two
/// readings, active and passive.
///
/// `Token::Number` is the family the word lexes into, which is a statement about the English and
/// not about the tree: no rule in the grammar reads `Number::TheRest` as a count, and no card
/// writes it as one. "for the rest of the game" is a `ForwardDuration` token of its own, so it
/// never reaches here.
fn the_rest_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::Number(intermediate::Number::TheRest {
                    #[cfg(feature = "spanned_tree")]
                    span: the_rest_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::TheRest(object::TheRest {
                        #[cfg(feature = "spanned_tree")]
                        span: *the_rest_span,
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::Number(intermediate::Number::TheRest {
                    #[cfg(feature = "spanned_tree")]
                    span: the_rest_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::TheRest(object::TheRest {
                        #[cfg(feature = "spanned_tree")]
                        span: *the_rest_span,
                    }),
                })
            }
        },
    ]
}

/// "<number> of <cards>" is the partitive naming the part of a set a clause takes out of it:
/// "look at the top three cards of your library. put **one of them** into your hand and the rest
/// into your graveyard." (Strategic Planning), "put **two of those cards** into your hand and the
/// rest on the bottom of your library in any order." (Stock Up).
///
/// It is the complement of [`the_rest_rules`] above and is written beside them for the same
/// reasons. One rule per reading rather than one: the clause around the partitive decides whether
/// the cards are acted on or only described.
///
/// The count is a whole `Number`, not a literal, so the four spellings the corpus writes -- "one
/// of them", "two of those cards", "up to two of them", "any number of them" -- are this one rule
/// read with four numbers. The set is a whole card reference for the same reason: it is an anaphor
/// in every card that writes it today, and nothing here needs it to be.
fn partitive_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::CardActive { card },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::SomeOf(object::SomeOf {
                        amount: number.clone(),
                        objects: Box::new(card.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(&card.span()),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::SomeOf(object::SomeOf {
                        amount: number.clone(),
                        objects: Box::new(card.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(&card.span()),
                    }),
                })
            }
        },
    ]
}

/// "the other" is the anaphor naming the single object left of a two-object set the clause before
/// it took the first of: "look at the top two cards of your library. put one of them into your hand
/// and **the other** on the bottom of your library." (Sleight of Hand, Teferi, Temporal Archmage,
/// A Little Chat), "exile one of them and put **the other** into your hand." (Ashiok, Wicked
/// Manipulator), "put one of them into your hand and **the other** into your graveyard." (Tower
/// Geist, Talas Lookout, Sibsig Appraiser, Ral's Outburst, Waker of Waves).
///
/// It is the one-card reading of [`the_rest_rules`] above and is written beside them, and beside
/// the partitive it is almost always paired with, for the same reasons: it is written as an
/// article plus a determiner with no noun after it, it names no count of its own, and the clause
/// around it decides whether the card is acted on or only described -- hence the same two
/// readings.
///
/// The noun-ful "the other card" and "the other pile" are *not* this construction: there the
/// determiner modifies a noun that says what the set held, which the quantifier rules above are
/// the place for. Only the bare anaphor is here.
fn the_other_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::TheOther(object::TheOther {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::TheOther(object::TheOther {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                })
            }
        },
    ]
}

/// "<card> from among <cards>" names a card picked out of a set another clause introduced, by
/// description rather than by count: "look at the top four cards of your library. you may reveal **a
/// creature card from among them** and put it into your hand." (Foul Emissary, Glint-Nest Crane,
/// Commune with Nature, Courageous Outrider, Harald King of Skemfar, Trail of Crumbs, +90 more),
/// "you may reveal **any number of artifact cards from among them** and put the revealed cards into
/// your hand." (Forging the Anchor).
///
/// It is the described reading of [`partitive_rules`] above -- "one of them" counts the cards off
/// the same set this describes them out of -- and is written beside them for the same reasons: one
/// rule per reading, because the clause around the phrase decides whether the cards are acted on or
/// only described.
///
/// Both halves are whole card references rather than narrower nodes, which is what makes one rule
/// enough: the quantifier on the selection ("a creature card", "any number of artifact cards", "a
/// land card") rides along inside it, and the set is an anaphor in nearly every card that writes
/// the phrase ("them", "those cards") but is written out in a few ("cards exiled with ~"), so
/// nothing here assumes which.
fn from_among_rules() -> [ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::CardActive { card: selected },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Among {
                    #[cfg(feature = "spanned_tree")]
                    span: _among_span,
                })),
                ParserNode::CardActive { card: among },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::FromAmong(object::FromAmong {
                        selected: Box::new(selected.clone()),
                        among: Box::new(among.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: selected.span().merge(&among.span()),
                    }),
                })
            }
        },
        rule! {
            [
                ParserNode::CardPassive { card: selected },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Among {
                    #[cfg(feature = "spanned_tree")]
                    span: _among_span,
                })),
                ParserNode::CardPassive { card: among },
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive {
                    card: object::Card::FromAmong(object::FromAmong {
                        selected: Box::new(selected.clone()),
                        among: Box::new(among.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: selected.span().merge(&among.span()),
                    }),
                })
            }
        },
    ]
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let default_card_rules = vec![
        /* "<quantifier active> <specified card>" is an active card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierActive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierActive { count }, ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&card.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier passive> <specified card>" is a passive card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::QuantifierPassive {
                    count: Default::default(),
                }
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::QuantifierPassive { count }, ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span().merge(&card.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified card>" is a card with an implicit "all", in both voices.
         *
         * Cards were the one object family with no reading at all for the article-less
         * plural -- "cards in graveyards lose all abilities." (Yixlid Jailer) died at the
         * first word -- so both twins are new here where the other six only lacked the
         * passive one. The count spans nothing at the start of the noun, because no word in
         * the text carries it. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().empty_at_start(),
                            },
                        ),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCard { card }] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::All(
                            boseiju_tree::ability_tree::quantifier::All {
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().empty_at_start(),
                            },
                        ),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<quantifier active with an other> <specified card>" is the counted "other" reading:
         * "return another target elf card from your graveyard to your hand.", "return another
         * target creature card from your graveyard to your hand.", "exile one other target
         * card."
         *
         * The quantifier rules read the count and the `Another` specifier off whichever of the
         * two wordings the text used and hand both over together; all that is left here is to
         * put each where it goes -- the count on the reference, the specifier on the noun. The
         * sibling rule underneath is the uncounted reading, where "another" is the whole
         * quantifier. */
        rule! {
            [
                ParserNode::QuantifierActiveOther { count },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::Reference(object::reference::CardReference {
                        quantifier: count.count.clone(),
                        card: card.add_factor_specifier(object::specified_object::CardSpecifier::Another(
                            count.another.clone(),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span.merge(&card.span()),
                    }),
                })
            }
        },
        /* "another <specified card>" is a + other card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedCard { card },
                ] => Ok(ParserNode::CardPassive {
                    card: object::Card::Reference(object::reference::CardReference {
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
                        card: card.add_factor_specifier(object::specified_object::CardSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this <specified card>" can be used as a card reference */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::SpecifiedCard {
                        #[cfg(feature = "spanned_tree")]
                        card,
                        ..
                    },
                ] => Ok(ParserNode::CardPassive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this card" is the active twin of the rule above: a card that names itself as the object
         * an imperative acts upon, as in "return this card from your graveyard to your hand".
         *
         * It is written against the bare "card" noun rather than against a whole specified card,
         * which the passive rule accepts, because the kinds that carry a noun of their own already
         * reach an active card through the permanent path: "this creature" is a creature, which
         * lifts to a permanent, which lifts to a card, and that derivation keeps the creature-ness
         * that a self referencing card throws away. Only the bare noun has no other derivation. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span.merge(end_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<own card name>" is always a self referencing card */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CardOwnName(intermediate::CardOwnName {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::SelfReferencing(object::SelfReferencing {
                        #[cfg(feature = "spanned_tree")]
                        span: *start_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "it" makes a previously mentionned card */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::It {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "them" is the plural of "it" and makes the same previously mentionned card, as in
         * "search your library for up to two enchantment cards, reveal them". The anaphor
         * names no antecedent, so it states no count of its own either: the count belongs to
         * the antecedent, which the preceding deed already carries. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive {
                    card: object::Card::PreviouslyMentionned(object::PreviouslyMentionned {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    }),
                })
            }
        },
        /* "<permanent active>" is a card active */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardActive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentActive { permanent }] => Ok(ParserNode::CardActive {
                    card: permanent.to_card(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent passive>" is a card passive */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardPassive {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentPassive { permanent }] => Ok(ParserNode::CardPassive {
                    card: permanent.to_card(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    [
        default_card_rules,
        demonstrative_anaphor_rules().into_iter().collect::<Vec<_>>(),
        the_rest_rules().into_iter().collect::<Vec<_>>(),
        partitive_rules().into_iter().collect::<Vec<_>>(),
        the_other_rules().into_iter().collect::<Vec<_>>(),
        from_among_rules().into_iter().collect::<Vec<_>>(),
        top_cards_of_library::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
