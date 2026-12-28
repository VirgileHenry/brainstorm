use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed::becomes_the_target;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* "<object> become(s) the target of <stack object>" is the exact structural twin of
 * `deed/becomes_blocked.rs`: an object, and the thing that did it to it. English writes this one
 * in the passive only -- there is no "<spell> targets <creature>" wording in the corpus -- so the
 * participant the text names first is the one the deed happens *to*, and "the target of" is read
 * as one piece.
 *
 * The verb is the same tenseless "become" `becomes_blocked.rs` reads the voice off, so the two
 * tenses the corpus writes ("whenever ~ becomes", "when ~ becomes") are two rules per form. */

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
        boseiju_lexer::Tense::BaseForm,
    ]
    .into_iter()
    .flat_map(|tense| {
        [
            /* "<active permanent> become(s) the target of <passive stack object>" */
            rule! {
                [
                    ParserNode::PermanentActive { permanent },
                    /* The id depends on the tense this rule was generated for, and the pattern
                     * below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        tense: _become_tense,
                    })) = ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                        tense,
                    })),
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: _article_span,
                    })),
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                        #[cfg(feature = "spanned_tree")]
                        span: _target_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::SpellPassive { spell },
                ] => ParserNode::DeedBecomesTheTargetActive { deed } => {
                    Ok(ParserNode::DeedBecomesTheTargetActive {
                        deed: becomes_the_target::BecomesTheTarget {
                            object: permanent.clone(),
                            stack_obj: spell.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(&spell.span()),
                        },
                    })
                }
            },
            /* "<passive permanent> become(s) the target of <passive stack object>", the form a
             * trigger condition reads: "whenever a creature you control becomes the target of a
             * spell or ability an opponent controls, ..." */
            rule! {
                [
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        tense: _become_tense,
                    })) = ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                        tense,
                    })),
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: _article_span,
                    })),
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                        #[cfg(feature = "spanned_tree")]
                        span: _target_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::SpellPassive { spell },
                ] => ParserNode::DeedBecomesTheTargetPassive { deed } => {
                    Ok(ParserNode::DeedBecomesTheTargetPassive {
                        deed: becomes_the_target::BecomesTheTarget {
                            object: permanent.clone(),
                            stack_obj: spell.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(&spell.span()),
                        },
                    })
                }
            },
        ]
    })
}
