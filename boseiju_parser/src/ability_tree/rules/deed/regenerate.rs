use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "regenerate <active permanent>" is an active regenerate deed (CR 701.15). The
     * permanent is the only thing the sentence names -- "regenerate this creature",
     * "regenerate target creature", "regenerate enchanted creature" -- so this is the
     * same single-object shape `deed/destroy.rs` has.
     *
     * There is no passive form: the corpus never writes "<permanent> is regenerated". */
    std::iter::once(rule! {
        [
            ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Regenerate,
                    #[cfg(feature = "spanned_tree")]
                    span: regenerate_span,
                },
            })),
            ParserNode::PermanentActive { permanent },
        ] => ParserNode::DeedRegenerateActive { deed } => {
            Ok(ParserNode::DeedRegenerateActive {
                deed: boseiju_tree::ability_tree::deed::regenerate::Regenerate {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: regenerate_span.merge(&permanent.span()),
                },
            })
        }
    })
}
