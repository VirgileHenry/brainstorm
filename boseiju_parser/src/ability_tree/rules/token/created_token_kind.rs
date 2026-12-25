use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::terminal;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let spelled_out_token = vec![
        /* A token the text describes in full -- its power and toughness, its colours and
         * its type line -- is the kind of token to create. */
        rule! {
            [
                ParserNode::TokenDefinition { token },
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(ParserNode::CreatedTokenKind {
                    kind: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::NewToken(
                        token.clone(),
                    ),
                })
            }
        },
    ];

    /* "<artifact subtype> token" names a predefined token [CR 111.10]: the rules, not the
     * text, say what it is, so the subtype is the whole description. "create a treasure
     * token", "create three food tokens", "create a clue token". */
    let predefined_tokens = terminal::ArtifactSubtype::all().map(|subtype| {
        rule! {
            [
                /* The id depends on which subtype this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::ArtifactSubtype(subtype))
                    = ParserNode::LexerToken(Token::ArtifactSubtype(subtype)),
                ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                    supertype: mtg_data::Supertype::Token,
                    #[cfg(feature = "spanned_tree")]
                    span: token_span,
                })),
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(ParserNode::CreatedTokenKind {
                    kind: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::PredefinedToken(
                        boseiju_tree::ability_tree::deed::create_token::PredefinedToken {
                            subtype: *subtype,
                            #[cfg(feature = "spanned_tree")]
                            span: subtype.span().merge(token_span),
                        },
                    ),
                })
            }
        }
    });

    spelled_out_token.into_iter().chain(predefined_tokens)
}
