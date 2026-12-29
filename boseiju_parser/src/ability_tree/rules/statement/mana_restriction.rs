use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "spend this mana only to `<verb>` `<stack object>`" — a restriction on the mana an earlier
/// sentence added [CR 106.6].
///
/// 192 printings write one of these, and the sentence is always whole: "{t}: add {g}. spend this
/// mana only to cast a creature spell." It builds a statement rather than reaching back for the
/// add-mana deed it restricts, because the two sentences are not always adjacent — see D-186 — and
/// as a statement it chains through `super::super::spell_ability`'s existing sentence joining for
/// free, both in an activated ability and in a bare spell ability.
///
/// The restricted object is a whole [`ParserNode::SpellPassive`], which is what makes two rules
/// reach every wording at once: the singular "a creature spell", the article-less plural "creature
/// spells" (which `rules/object/spell.rs` already reads as a passive spell with an implicit "any")
/// and every specifier above them — "legendary spells", "an elf creature spell", "a knight or
/// equipment spell". The same slot is what the "activate" wording needs too: an ability on the
/// stack already lives there, `StackAbilityKind` being a variant of `SpellKind`, so only the verb
/// tells the two purposes apart.
fn mana_restriction(
    purpose: boseiju_tree::ability_tree::mana_restriction::ManaSpendPurpose,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> boseiju_tree::ability_tree::statement::Statement {
    boseiju_tree::ability_tree::statement::Statement::ManaRestriction(
        boseiju_tree::ability_tree::mana_restriction::ManaSpendRestriction {
            purpose,
            #[cfg(feature = "spanned_tree")]
            span,
        },
    )
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "spend this mana only to cast <spell>" */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Spend {
                        #[cfg(feature = "spanned_tree")]
                        span: spend_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: _mana_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::Statement { statement } => {
                Ok(ParserNode::Statement {
                    statement: mana_restriction(
                        boseiju_tree::ability_tree::mana_restriction::ManaSpendPurpose::CastSpell(spell.clone()),
                        #[cfg(feature = "spanned_tree")]
                        spend_span.merge(&spell.span()),
                    ),
                })
            }
        },
        /* "spend this mana only to activate <ability>" */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Spend {
                        #[cfg(feature = "spanned_tree")]
                        span: spend_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Mana {
                    #[cfg(feature = "spanned_tree")]
                    span: _mana_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: _activate_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::SpellPassive { spell },
            ] => ParserNode::Statement { statement } => {
                Ok(ParserNode::Statement {
                    statement: mana_restriction(
                        boseiju_tree::ability_tree::mana_restriction::ManaSpendPurpose::ActivateAbility(spell.clone()),
                        #[cfg(feature = "spanned_tree")]
                        spend_span.merge(&spell.span()),
                    ),
                })
            }
        },
    ]
    .into_iter()
}
