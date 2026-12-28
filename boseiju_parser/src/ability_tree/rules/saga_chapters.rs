use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies a chapter list and appends one more chapter number to it.
///
/// Used by the left recursive joining rule. A chapter list cannot hold more
/// chapters than a node can hold children, so an over long list is a rule that
/// does not apply rather than a panic -- the same guard
/// `rules/imperative_list.rs` uses for the same reason.
fn append_chapter(
    list: &boseiju_tree::ability_tree::ability::saga_chapter::SagaChapters,
    chapter: &boseiju_lexer::terminal::SagaChapterNumber,
) -> Result<boseiju_tree::ability_tree::ability::saga_chapter::SagaChapters, &'static str> {
    let mut chapters = list.chapters.clone();
    chapters
        .try_push(*chapter)
        .map_err(|_| "Too many chapters in a single saga chapter list")?;

    Ok(boseiju_tree::ability_tree::ability::saga_chapter::SagaChapters {
        chapters,
        #[cfg(feature = "spanned_tree")]
        span: list.span().merge(&chapter.span()),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* A single chapter number is a chapter list of one: "i — scry 2." */
        rule! {
            [
                ParserNode::LexerToken(Token::SagaChapterNumber(chapter)),
            ] => ParserNode::SagaChapters { chapters } => {
                Ok(ParserNode::SagaChapters {
                    chapters: boseiju_tree::ability_tree::ability::saga_chapter::SagaChapters {
                        chapters: std::iter::once(*chapter).collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: chapter.span(),
                    },
                })
            }
        },
        /* The corpus writes several chapters on one ability with bare commas:
         * "i, ii — create a treasure token." */
        rule! {
            [
                ParserNode::SagaChapters { chapters },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::SagaChapterNumber(chapter)),
            ] => ParserNode::SagaChapters { chapters } => {
                Ok(ParserNode::SagaChapters {
                    chapters: append_chapter(chapters, chapter)?,
                })
            }
        },
    ]
    .into_iter()
}
