use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let creature_subtypes_to_subtypes = mtg_data::CreatureType::all()
        .map(|creature_subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CreatureSubtype(terminal::CreatureSubtype {
                creature_subtype,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::CreatureSubtype {
                subtype: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CreatureSubtype(subtype))] => Ok(ParserNode::CreatureSubtype {
                    subtype: subtype.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let type_line_rules = vec![
        /* "<creature subtypes> creature token" is a token type line */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureSubtype {
                    subtype: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Creature,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                    supertype: mtg_data::Supertype::Token,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::CreatureTokenTypeLine {
                type_line: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureSubtype { subtype },
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Creature,
                        ..
                    })),
                    ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                        supertype: mtg_data::Supertype::Token,
                        #[cfg(feature = "spanned_tree")]
                            span: token_span,
                    })),
                ] => Ok(ParserNode::CreatureTokenTypeLine {
                    type_line: boseiju_tree::ability_tree::type_line::TypeLine::creature_token(
                        &[subtype.creature_subtype],
                        #[cfg(feature = "spanned_tree")]
                        subtype.span().merge(token_span),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature subtype> <creature token type line>" is the same type line with one more
         * creature subtype, as in "create a 1/1 white human soldier creature token." and
         * "create a 2/2 black zombie warrior creature token." [CR 205.3m].
         *
         * Written right-recursively, so the *last* subtype of a run is the anchor -- the one
         * standing in front of "creature" -- and every subtype in front of it is a prefix.
         * That reads a run of any length with one rule, and leaves each run exactly one
         * derivation: a prefix needs a finished line on its right, so no subtype can be read
         * as the anchor while another follows it. */
        rule! {
            [
                ParserNode::CreatureSubtype { subtype },
                ParserNode::CreatureTokenTypeLine { type_line },
            ] => ParserNode::CreatureTokenTypeLine { type_line } => {
                let mut type_line = type_line.clone();
                type_line.creature[subtype.creature_subtype.id()] = true;
                #[cfg(feature = "spanned_tree")]
                {
                    type_line.span = subtype.span().merge(&type_line.span);
                }
                Ok(ParserNode::CreatureTokenTypeLine { type_line })
            }
        },
    ];

    /* "<creature subtypes> <card type> creature token" is the type line of a token that is a
     * creature *and* something else [CR 205.2b]: "create a 1/1 colorless thopter artifact
     * creature token.", "create a 1/1 white spirit enchantment creature token." The subtype
     * still comes first, exactly as in the single card type wording above, so the extra card
     * type is the only new thing between it and "creature".
     *
     * Generated over every card type other than Creature itself, the way the predefined token
     * rules in `created_token_kind` are generated over every artifact subtype: which card types
     * the corpus combines with Creature is a fact about the corpus rather than about the
     * grammar, and a combination it never writes costs nothing but a rule nothing matches. */
    let multi_card_type_line_rules = mtg_data::CardType::all()
        .filter(|card_type| *card_type != mtg_data::CardType::Creature)
        .map(|card_type| terminal::CardType {
            card_type,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        })
        .map(|extra_type| {
            rule! {
                [
                    ParserNode::CreatureSubtype { subtype },
                    /* The id depends on which card type this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::CardType(extra_type))
                        = ParserNode::LexerToken(Token::CardType(extra_type)),
                    ParserNode::LexerToken(Token::CardType(terminal::CardType {
                        card_type: mtg_data::CardType::Creature,
                        #[cfg(feature = "spanned_tree")]
                        span: _creature_span,
                    })),
                    ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                        supertype: mtg_data::Supertype::Token,
                        #[cfg(feature = "spanned_tree")]
                        span: token_span,
                    })),
                ] => ParserNode::CreatureTokenTypeLine { type_line } => {
                    Ok(ParserNode::CreatureTokenTypeLine {
                        type_line: boseiju_tree::ability_tree::type_line::TypeLine::creature_token_with_card_type(
                            extra_type.card_type,
                            &[subtype.creature_subtype],
                            #[cfg(feature = "spanned_tree")]
                            subtype.span().merge(token_span),
                        ),
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    [creature_subtypes_to_subtypes, type_line_rules, multi_card_type_line_rules]
        .into_iter()
        .flatten()
}
