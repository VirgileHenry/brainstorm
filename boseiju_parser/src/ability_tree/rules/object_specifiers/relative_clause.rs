//! The contracted relative clause "that's ...", shared by every object family.
//!
//! Magic writes a quality either in front of the noun ("target black or red creature") or
//! behind it as a relative clause ("target creature that's black or red"). Both say the same
//! thing, and every family already reads the postfix position -- "<kind> <specifiers>" is the
//! shape that gives "target creature you control" and "target card in your graveyard". What
//! was missing is only the clause's opening words.
//!
//! "that's" is the contraction of "that is", which the lexer splits into the demonstrative and
//! the ambiguous "'s", and a predicate noun takes an article after it: "that's a wolf", "that's
//! an artifact". None of those three words carries a quality of its own, so the clause reduces
//! to exactly the specifiers it contains and the rule is transparent -- which is why this module
//! only hands out the left-hand side, and each family's own `*_specifiers.rs` writes the rule
//! that produces its own node.
//!
//! The span of the result is the specifiers' span, not the whole clause: "that's" is scaffolding
//! and `Specifiers` takes its span from the specifiers it holds, so there is nowhere to record
//! the three extra words without rebuilding every specifier underneath.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

/// What may stand between "that's" and the specifiers: nothing, or the indefinite article a
/// predicate noun takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativeClauseOpener {
    /// "that's black or red", "that's attacking", "that's not historic".
    Bare,
    /// "that's a wolf", "that's a fungus or saproling".
    WithA,
    /// "that's an artifact".
    WithAn,
}

/// Every way the corpus opens a contracted relative clause.
pub fn openers() -> impl Iterator<Item = RelativeClauseOpener> {
    [
        RelativeClauseOpener::Bare,
        RelativeClauseOpener::WithA,
        RelativeClauseOpener::WithAn,
    ]
    .into_iter()
}

/// The left-hand side of "that's <opener> <specifiers>", for the family whose specifiers node
/// is `specifiers_id`.
pub fn lhs(opener: RelativeClauseOpener, specifiers_id: usize) -> RuleLhs {
    let that = ParserNode::LexerToken(Token::EnglishDemonstrative(
        intermediate::EnglishDemonstrative::That {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ))
    .id();
    let is = ParserNode::LexerToken(Token::AmbiguousToken(
        intermediate::AmbiguousToken::ApostropheS {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ))
    .id();
    let article = |article: intermediate::EnglishArticle| ParserNode::LexerToken(Token::EnglishArticle(article)).id();

    match opener {
        RelativeClauseOpener::Bare => RuleLhs::new(&[that, is, specifiers_id]),
        RelativeClauseOpener::WithA => RuleLhs::new(&[
            that,
            is,
            article(intermediate::EnglishArticle::A {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }),
            specifiers_id,
        ]),
        RelativeClauseOpener::WithAn => RuleLhs::new(&[
            that,
            is,
            article(intermediate::EnglishArticle::An {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }),
            specifiers_id,
        ]),
    }
}
