use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds the "token that's a copy of `<permanent>`" description, with the exceptions the text
/// writes after it or with none at all.
///
/// Shared by the three rules below so that the one description is built in one place: they differ
/// only in whether an "except" clause follows the copied permanent and whether a comma separates
/// the two.
fn copied_permanent_token(
    #[cfg(feature = "spanned_tree")] token_span: &boseiju_span::Span,
    permanent: &boseiju_tree::ability_tree::object::ActivePermanent,
    exception: Option<&boseiju_tree::ability_tree::continuous_effect::ContinuousEffectKind>,
) -> ParserNode {
    #[cfg(feature = "spanned_tree")]
    let span = exception
        .iter()
        .map(|exception| exception.span())
        .fold(token_span.merge(&permanent.span()), |span, next| span.merge(&next));

    ParserNode::CreatedTokenKind {
        kind: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::CopiedPermanent(
            boseiju_tree::ability_tree::deed::create_token::CopiedPermanentToken {
                copied: permanent.clone(),
                exceptions: exception.cloned().map(Box::new),
                #[cfg(feature = "spanned_tree")]
                span,
            },
        ),
    }
}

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
        /* "token that's a copy of <permanent>" describes the token by the permanent it
         * copies [CR 707.2] rather than by a type line of its own, so the reference is the
         * whole description: "create a token that's a copy of target creature", "create a
         * token that's a copy of this creature".
         *
         * "that's" is the contraction of "that is", which the lexer splits into the
         * demonstrative and the ambiguous "'s", and "copy" is the base form of the verb
         * token even though it reads as a noun here. */
        rule! {
            [
                ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                    supertype: mtg_data::Supertype::Token,
                    #[cfg(feature = "spanned_tree")]
                    span: token_span,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _is_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: _a_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(copied_permanent_token(
                    #[cfg(feature = "spanned_tree")]
                    token_span,
                    permanent,
                    None,
                ))
            }
        },
        /* "token that's a copy of <permanent>, except <exceptions>" is the same description with
         * the characteristics the copy takes from the effect instead of from the object it copies
         * [CR 707.9]: "create a token that's a copy of target creature, except it's a 1/1 green
         * frog." (Croaking Counterpart), "create a token that's a copy of target creature you
         * control, except it has haste." (Kiki-Jiki, Mirror Breaker), "create a token that's a
         * copy of equipped creature, except the token isn't legendary." (Helm of the Host).
         *
         * Written as its own rule rather than as "<token kind>, except <exceptions>" over the
         * finished description, because only a copy can carry an exception: the other three token
         * kinds spell their characteristics out, so a rule over all of them would have nothing to
         * do for three quarters of what it matches and would have to say so by failing. "tapped"
         * still reaches this one, since it wraps a whole description and this is one. */
        rule! {
            [
                ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                    supertype: mtg_data::Supertype::Token,
                    #[cfg(feature = "spanned_tree")]
                    span: token_span,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _is_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: _a_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::Except {
                    #[cfg(feature = "spanned_tree")]
                    span: _except_span,
                })),
                ParserNode::ContinuousEffectKind { kind: exception },
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(copied_permanent_token(
                    #[cfg(feature = "spanned_tree")]
                    token_span,
                    permanent,
                    Some(exception),
                ))
            }
        },
        /* The same description with no comma in front of the "except", which a handful of cards
         * write: "create a token that's a copy of ~ except it's not legendary and its starting
         * loyalty is 1." (Jace, Mirror Mage), "create a token that's a copy of that creature
         * except it's an artifact in addition to its other types." (Faerie Artisans). */
        rule! {
            [
                ParserNode::LexerToken(Token::Supertype(terminal::Supertype {
                    supertype: mtg_data::Supertype::Token,
                    #[cfg(feature = "spanned_tree")]
                    span: token_span,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _is_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: _a_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::Except {
                    #[cfg(feature = "spanned_tree")]
                    span: _except_span,
                })),
                ParserNode::ContinuousEffectKind { kind: exception },
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(copied_permanent_token(
                    #[cfg(feature = "spanned_tree")]
                    token_span,
                    permanent,
                    Some(exception),
                ))
            }
        },
        /* "tapped <token>" is the same token with the status it enters with [CR 111.6]:
         * "create a tapped powerstone token.", "create two tapped treasure tokens.",
         * "create a tapped 2/2 black zombie creature token."
         *
         * Written over the whole token description rather than once per description, because
         * "tapped" reaches a predefined token, a spelled out one and a copy alike and says the
         * same thing about each. It also leaves the amount above it alone, so "create that many
         * tapped treasure tokens" and "create x tapped powerstone tokens" come out of the
         * existing `<amount> <token kind>` rule with no second spelling. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Tapped {
                    #[cfg(feature = "spanned_tree")]
                    span: tapped_span,
                })),
                ParserNode::CreatedTokenKind { kind: inner_kind },
            ] => ParserNode::CreatedTokenKind { kind } => {
                Ok(ParserNode::CreatedTokenKind {
                    kind: boseiju_tree::ability_tree::deed::create_token::CreatedTokenKind::Tapped(
                        boseiju_tree::ability_tree::deed::create_token::TappedToken {
                            token: Box::new(inner_kind.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: tapped_span.merge(&inner_kind.span()),
                        },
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
