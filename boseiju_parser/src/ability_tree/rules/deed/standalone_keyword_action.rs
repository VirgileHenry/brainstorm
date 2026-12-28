use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The keyword actions that take no argument at all: the keyword is the whole deed.
///
/// [`boseiju_lexer::terminal::StandaloneKeywordAction`] is the list of them, and the rules below
/// are [`super::investigate`]'s shapes generated once per keyword, because a rule id is keyed on
/// the keyword the token carries ([`boseiju_lexer::intermediate::KeywordAction`]'s `Idris::id` is
/// its `mtg_data::KeywordAction`'s).
///
/// `Investigate` and `Shuffle` are left out: both already have a deed node and rules of their own,
/// and a second derivation of "investigate." would only add an ambiguity saying the same thing.
///
/// What the corpus writes, counted over the abilities that fail on one of these keywords: 77 on
/// `proliferate`, 31 on `manifest dread`, 30 on `venture into the dungeon`, 25 on `learn`, 24 on
/// `populate`, 13 on `forage`, and a dozen more between `time travel`, `planeswalk`, `set in
/// motion`, `roll to visit your attractions` and `open an attraction`. Nearly all of them are the
/// bare imperative inside a larger sentence -- "when this creature dies, proliferate.", "{4}, {t}:
/// venture into the dungeon.", "exile target creature, then populate." -- with the
/// explicit-subject form ("its controller manifests dread.") a distant second.
///
/// "proliferate twice" and "populate x times" repeat the whole deed rather than naming an amount
/// inside it, exactly as they do for `Investigate`, and are left to a repetition rule.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    boseiju_lexer::terminal::StandaloneKeywordAction::all()
        .filter(|keyword| {
            !matches!(
                keyword,
                boseiju_lexer::terminal::StandaloneKeywordAction::Investigate
                    | boseiju_lexer::terminal::StandaloneKeywordAction::Shuffle
            )
        })
        .map(mtg_data::KeywordAction::from)
        .flat_map(|keyword_action| {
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
                /* "<standalone keyword action>" is that active deed with an implicit "you" */
                rule! {
                    [
                        ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::KeywordAction {
                                keyword_action,
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_span,
                            },
                        })) = ParserNode::LexerToken(Token::KeywordAction(imperative)),
                    ] => ParserNode::DeedStandaloneKeywordActionActive { deed } => {
                        Ok(ParserNode::DeedStandaloneKeywordActionActive {
                            deed: boseiju_tree::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionActive {
                                keyword_action: *keyword_action,
                                player: boseiju_tree::ability_tree::player::PlayerReference::You(
                                    boseiju_tree::ability_tree::player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: keyword_span.empty_at_start(),
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: *keyword_span,
                            },
                        })
                    }
                },
                /* "<active player reference> <standalone keyword action>s" is that active deed */
                rule! {
                    [
                        ParserNode::PlayerActive { player },
                        ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                            token: intermediate::KeywordAction {
                                keyword_action,
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_span,
                            },
                        })) = ParserNode::LexerToken(Token::KeywordAction(third_person)),
                    ] => ParserNode::DeedStandaloneKeywordActionActive { deed } => {
                        Ok(ParserNode::DeedStandaloneKeywordActionActive {
                            deed: boseiju_tree::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionActive {
                                keyword_action: *keyword_action,
                                player: player.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(keyword_span),
                            },
                        })
                    }
                },
                /* "<active player reference> <standalone keyword action>" is that active deed.
                 *
                 * The bare infinitive is the inner clause of the causative
                 * "have <player> proliferate". */
                rule! {
                    [
                        ParserNode::PlayerActive { player },
                        ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::KeywordAction {
                                keyword_action,
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_span,
                            },
                        })) = ParserNode::LexerToken(Token::KeywordAction(imperative)),
                    ] => ParserNode::DeedStandaloneKeywordActionActive { deed } => {
                        Ok(ParserNode::DeedStandaloneKeywordActionActive {
                            deed: boseiju_tree::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionActive {
                                keyword_action: *keyword_action,
                                player: player.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(keyword_span),
                            },
                        })
                    }
                },
                /* "<passive player reference> <standalone keyword action>s" is that passive deed */
                rule! {
                    [
                        ParserNode::PlayerPassive { player },
                        ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                            token: intermediate::KeywordAction {
                                keyword_action,
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_span,
                            },
                        })) = ParserNode::LexerToken(Token::KeywordAction(third_person)),
                    ] => ParserNode::DeedStandaloneKeywordActionPassive { deed } => {
                        Ok(ParserNode::DeedStandaloneKeywordActionPassive {
                            deed: boseiju_tree::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionPassive {
                                keyword_action: *keyword_action,
                                player: player.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(keyword_span),
                            },
                        })
                    }
                },
                /* "<passive player reference> <standalone keyword action>" is that passive deed */
                rule! {
                    [
                        ParserNode::PlayerPassive { player },
                        ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::KeywordAction {
                                keyword_action,
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_span,
                            },
                        })) = ParserNode::LexerToken(Token::KeywordAction(imperative)),
                    ] => ParserNode::DeedStandaloneKeywordActionPassive { deed } => {
                        Ok(ParserNode::DeedStandaloneKeywordActionPassive {
                            deed: boseiju_tree::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionPassive {
                                keyword_action: *keyword_action,
                                player: player.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(keyword_span),
                            },
                        })
                    }
                },
            ]
        })
}
