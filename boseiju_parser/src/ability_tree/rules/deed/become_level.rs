use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed::become_level;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* A Class reaching one of its levels [CR 717], in the two voices the corpus writes.
 *
 * The active one is the effect of the level-up activated ability -- "{1}{R}: Level 2" -- and it
 * names no subject at all: the whole effect is the bare word "level" and a number. So the
 * permanent is filled with the self reference, the way `cost/tap_cost.rs` does for "{T}"
 * [CR 717.2b]. There is no "<permanent> becomes level N" imperative anywhere in the corpus, which
 * is why the active rule is the subjectless one.
 *
 * The passive one is a trigger condition -- "when this Class becomes level 2, <effect>" -- and
 * that one does name its subject, which "this class" already reduces to a `PermanentPassive`.
 * Its verb is the same tenseless "become" `deed/becomes_the_target.rs` reads the voice off, so
 * the two tenses a trigger may write it in are two rules over the same shape. */

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [/* "level <number>", the subjectless active form */ rule! {
        [
            ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Level {
                #[cfg(feature = "spanned_tree")]
                span: level_span,
            })),
            ParserNode::Number { number },
        ] => ParserNode::DeedBecomeLevelActive { deed } => {
            Ok(ParserNode::DeedBecomeLevelActive {
                deed: become_level::BecomeLevelActive {
                    object: boseiju_tree::ability_tree::object::Permanent::SelfReferencing(
                        boseiju_tree::ability_tree::object::SelfReferencing {
                            #[cfg(feature = "spanned_tree")]
                            span: level_span.empty_at_start(),
                        },
                    ),
                    level: number.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: level_span.merge(&number.span()),
                },
            })
        }
    }]
    .into_iter()
    .chain(
        [
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
            boseiju_lexer::Tense::BaseForm,
        ]
        .into_iter()
        .map(|tense| {
            /* "<passive permanent> become(s) level <number>", the form a trigger condition reads */
            rule! {
                [
                    ParserNode::PermanentPassive { permanent },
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
                    ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Level {
                        #[cfg(feature = "spanned_tree")]
                        span: _level_span,
                    })),
                    ParserNode::Number { number },
                ] => ParserNode::DeedBecomeLevelPassive { deed } => {
                    Ok(ParserNode::DeedBecomeLevelPassive {
                        deed: become_level::BecomeLevelPassive {
                            object: permanent.clone(),
                            level: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(&number.span()),
                        },
                    })
                }
            }
        }),
    )
}
