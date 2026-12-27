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

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "another <quantifier active> <specified creature>" is the same "other" specifier in front
         * of a quantifier the text spells out: "untap another target creature.", "tap another target
         * creature.", "put a +1/+1 counter on another target creature with flying."
         *
         * "another" is "an" plus "other", and the rule below reads both halves off the one word.
         * Here the count is written as well -- "target" carries it -- so only the "other" half is
         * left for the determiner, and the quantifier the text wrote is kept as it stands. The
         * specifier is the same `Another` specifier the word "other" already builds in front of a
         * noun ("other creatures you control get +1/+1."); what the corpus writes is the determiner
         * *before* the quantifier, which is why it needs a rule of its own rather than falling out
         * of the specifier list. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: another_span,
                })),
                ParserNode::QuantifierActive { count },
                ParserNode::SpecifiedCreature { creature },
            ] => ParserNode::CreatureActive { creature } => {
                Ok(ParserNode::CreatureActive {
                    creature: object::Creature::Reference(object::reference::CreatureReference {
                        quantifier: count.clone(),
                        creature: creature.add_factor_specifier(object::specified_object::CreatureSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(another_span),
                    }),
                })
            }
        },
        /* "another <specified creature>" is a + other creature */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCreature {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreaturePassive {
                creature: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Another {
                        #[cfg(feature = "spanned_tree")]
                            span: another_span,
                    })),
                    ParserNode::SpecifiedCreature { creature },
                ] => Ok(ParserNode::CreaturePassive {
                    creature: object::Creature::Reference(object::reference::CreatureReference {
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
                        creature: creature.add_factor_specifier(object::specified_object::CreatureSpecifier::Another(
                            object::specified_object::AnotherObjectSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *another_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(another_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
