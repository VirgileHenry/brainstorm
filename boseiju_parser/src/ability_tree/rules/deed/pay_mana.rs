use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "<passive player reference> pay(s) <mana cost>" is a passive pay mana deed.
///
/// Both tenses are written, as in "unless you pay {1}" and "unless an opponent pays
/// {2}", and they reduce to the same deed.
///
/// There is no active counterpart: a payment names its payer with a bare noun phrase,
/// never a targeted one, which is why [`boseiju_tree::ability_tree::deed::pay_mana::PayMana`]
/// holds a passive reference. The payer-less form, "pay <mana cost>" in cost position,
/// is built by `rules/cost/mana_cost.rs` and reduces to a different parser node, so the
/// two never compete.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .map(|tense| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PlayerPassive {
                player: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                token: intermediate::PlayerAction::Pay {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                tense,
            }))
            .id(),
            ParserNode::ManaCost {
                mana_cost: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::DeedPayManaPassive {
            deed: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Pay { .. },
                    ..
                })),
                ParserNode::ManaCost { mana_cost },
            ] => Ok(ParserNode::DeedPayManaPassive {
                deed: boseiju_tree::ability_tree::deed::pay_mana::PayMana {
                    player: Some(player.clone()),
                    amount: mana_cost.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: player.span().merge(&mana_cost.span()),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
