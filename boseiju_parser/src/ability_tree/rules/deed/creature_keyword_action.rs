use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The keyword actions whose only participant is the creature performing them.
///
/// CR 701.40 ("a permanent explores") and CR 701.47 ("a permanent connives") spell both of them
/// out as a fixed procedure on the creature, with no argument and no player named: everything the
/// sentence says is which creature did it. So these are
/// [`super::standalone_keyword_action`]'s rules with a creature reference where that module has a
/// player reference, and they build
/// [`boseiju_tree::ability_tree::deed::creature_keyword_action::CreatureKeywordAction`].
///
/// The list is written here rather than taken from a lexer table, because it is not vocabulary:
/// "explore" and "connive" already lex as
/// [`boseiju_lexer::intermediate::KeywordAction`]s like every other keyword action, and what
/// distinguishes them is only which grammatical slot their subject fills. A rule id is keyed on
/// the keyword the token carries, so each shape below is generated once per keyword and names its
/// id with `rule!`'s `<pattern> = <expression>` form.
///
/// What the corpus writes, counted over the 85 abilities that fail on one of these two keywords:
/// 43 on `connive` and 42 on `explore`, with "it `<keyword>`s." the commonest wording by far
/// ("when this creature enters, it explores."), then "target creature you control `<keyword>`s."
/// and "this creature `<keyword>`s.", then the passive "whenever a creature you control
/// `<keyword>`s, …" which eight cards trigger off.
///
/// Three things on top of these are left to other rules: "it explores, then it explores again"
/// and "it explores x times" repeat the whole deed, as "proliferate twice" does for the
/// standalone family; "connives x, where x is …" names an amount the keyword takes and falls in
/// the `Where` group; and "you may have it connive" is the causative, whose bare-infinitive inner
/// clause the third shape below covers.
const CREATURE_KEYWORD_ACTIONS: [mtg_data::KeywordAction; 2] =
    [mtg_data::KeywordAction::Explore, mtg_data::KeywordAction::Connive];

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    CREATURE_KEYWORD_ACTIONS.into_iter().flat_map(|keyword_action| {
        /* The two token values this keyword's rules are keyed on. A rule's id depends on the
         * keyword, which the patterns below only bind, so each of them names its id with the
         * `<pattern> = <expression>` form and these are the expressions. */
        let keyword = intermediate::KeywordAction {
            keyword_action,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        };
        let imperative = intermediate::TensedKeywordAction::base_form(keyword);
        let third_person = intermediate::TensedKeywordAction::third_person_singular_present(keyword);

        [
            /* "<active creature> <creature keyword action>s" is that active deed:
             * "it explores.", "target creature you control connives." */
            rule! {
                [
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::KeywordAction {
                            keyword_action,
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_span,
                        },
                    })) = ParserNode::LexerToken(Token::KeywordAction(third_person)),
                ] => ParserNode::DeedCreatureKeywordActionActive { deed } => {
                    Ok(ParserNode::DeedCreatureKeywordActionActive {
                        deed: boseiju_tree::ability_tree::deed::creature_keyword_action::CreatureKeywordActionActive {
                            keyword_action: *keyword_action,
                            creature: creature.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(keyword_span),
                        },
                    })
                }
            },
            /* "<active creature> <creature keyword action>" is that active deed.
             *
             * The bare infinitive is the inner clause of the causative
             * "you may have it connive". */
            rule! {
                [
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token: intermediate::KeywordAction {
                            keyword_action,
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_span,
                        },
                    })) = ParserNode::LexerToken(Token::KeywordAction(imperative)),
                ] => ParserNode::DeedCreatureKeywordActionActive { deed } => {
                    Ok(ParserNode::DeedCreatureKeywordActionActive {
                        deed: boseiju_tree::ability_tree::deed::creature_keyword_action::CreatureKeywordActionActive {
                            keyword_action: *keyword_action,
                            creature: creature.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(keyword_span),
                        },
                    })
                }
            },
            /* "<passive creature> <creature keyword action>s" is that passive deed, which is the
             * form every "whenever a creature you control explores" trigger condition reads. */
            rule! {
                [
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::KeywordAction {
                            keyword_action,
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_span,
                        },
                    })) = ParserNode::LexerToken(Token::KeywordAction(third_person)),
                ] => ParserNode::DeedCreatureKeywordActionPassive { deed } => {
                    Ok(ParserNode::DeedCreatureKeywordActionPassive {
                        deed: boseiju_tree::ability_tree::deed::creature_keyword_action::CreatureKeywordActionPassive {
                            keyword_action: *keyword_action,
                            creature: creature.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(keyword_span),
                        },
                    })
                }
            },
            /* "<passive creature> <creature keyword action>" is that passive deed */
            rule! {
                [
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token: intermediate::KeywordAction {
                            keyword_action,
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_span,
                        },
                    })) = ParserNode::LexerToken(Token::KeywordAction(imperative)),
                ] => ParserNode::DeedCreatureKeywordActionPassive { deed } => {
                    Ok(ParserNode::DeedCreatureKeywordActionPassive {
                        deed: boseiju_tree::ability_tree::deed::creature_keyword_action::CreatureKeywordActionPassive {
                            keyword_action: *keyword_action,
                            creature: creature.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: creature.span().merge(keyword_span),
                        },
                    })
                }
            },
        ]
    })
}
