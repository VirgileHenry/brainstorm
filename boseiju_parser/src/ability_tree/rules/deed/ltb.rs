use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "<passive permanent> leaves the battlefield", the mirror of `deed/etb.rs`.
///
/// Unlike "enters", which the lexer gives its own [`intermediate::CardActions`] variant, every
/// form of "leave" -- "leave", "leaves", "leaving" and the past "left" -- lexes as one
/// untensed [`intermediate::AmbiguousToken::Left`], shared with the direction of "choose left
/// or right". So there is nothing to generate per tense here, and the zone is what tells the
/// two readings apart: a direction is never followed by "the battlefield".
///
/// There is no bare "<permanent> leaves" the way there is a bare "<permanent> enters", because
/// leaving is always leaving *somewhere* -- the corpus writes the zone every time.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [rule! {
        [
            ParserNode::PermanentPassive { permanent },
            ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Left {
                #[cfg(feature = "spanned_tree")]
                span: _leaves_span,
            })),
            ParserNode::LexerToken(Token::GlobalZone(intermediate::GlobalZone::TheBattlefield {
                #[cfg(feature = "spanned_tree")]
                span: the_bf_span,
            })),
        ] => ParserNode::DeedLtb { deed } => {
            Ok(ParserNode::DeedLtb {
                deed: boseiju_tree::ability_tree::deed::ltb::LeavesTheBattlefield {
                    permanent: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: permanent.span().merge(the_bf_span),
                },
            })
        }
    }]
    .into_iter()
}
