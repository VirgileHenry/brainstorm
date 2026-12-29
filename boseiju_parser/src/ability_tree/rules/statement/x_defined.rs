use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "`<statement>`, where X is `<number>`" — the sentence-level sibling of the ability-level rule
/// in `rules/ability.rs`.
///
/// `D-234` merges the clause on a whole written ability, which is every wording that ends on it.
/// This one reaches the rest: "reveal the top x cards of your library, where x is the number of
/// creature cards in your graveyard. put the rest on the bottom of your library in a random
/// order." (Hatchery Spider) writes it on the first of three sentences, and "domain — whenever
/// this creature deals combat damage to a player, reveal the top x cards of your library, where x
/// is the number of basic land types among lands you control." (Sphinx of Clear Skies) writes it
/// under an ability word, where what sits above the statement is no longer a bare written ability.
///
/// Both rules fire on a one-sentence ability that ends on the clause, which is an ambiguity and
/// not a conflict: the two derivations build the same reading at two levels and neither reduction
/// can fail. See `D-235`.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [rule! {
        [
            ParserNode::Statement { statement },
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                #[cfg(feature = "spanned_tree")]
                span: _comma_span,
            })),
            ParserNode::XDefinition { definition },
        ] => ParserNode::Statement { statement } => {
            Ok(ParserNode::Statement {
                statement: boseiju_tree::ability_tree::statement::Statement::XDefined(
                    boseiju_tree::ability_tree::x_defined_statement::XDefinedStatement {
                        statement: Box::new(statement.clone()),
                        definition: definition.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: statement.span().merge(&definition.span()),
                    },
                ),
            })
        }
    }]
    .into_iter()
}
