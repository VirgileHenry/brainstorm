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
        /* "<quantifier active with an other> <specified creature>" is the counted "other" reading:
         * "untap another target creature.", "tap another target creature.", "put a +1/+1 counter
         * on another target creature with flying.", "untap two other target legendary creatures."
         *
         * The quantifier rules read the count and the `Another` specifier off whichever of the
         * two wordings the text used and hand both over together; all that is left here is to
         * put each where it goes -- the count on the reference, the specifier on the noun. The
         * sibling rule underneath is the uncounted reading, where "another" is the whole
         * quantifier. */
        rule! {
            [
                ParserNode::QuantifierActiveOther { count },
                ParserNode::SpecifiedCreature { creature },
            ] => ParserNode::CreatureActive { creature } => {
                Ok(ParserNode::CreatureActive {
                    creature: object::Creature::Reference(object::reference::CreatureReference {
                        quantifier: count.count.clone(),
                        creature: creature.add_factor_specifier(object::specified_object::CreatureSpecifier::Another(
                            count.another.clone(),
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: count.span.merge(&creature.span()),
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
