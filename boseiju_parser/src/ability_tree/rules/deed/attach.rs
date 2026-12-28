use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed::attach;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* "attach <object> to <host>" is the whole of this deed: every printing in the corpus is this one
 * shape, with the two participants varying over the ordinary object vocabulary -- "attach target
 * equipment to target creature.", "{3}{u}: attach this aura to target creature.", "attach all
 * equipment you control to ~.", "when this equipment enters, attach it to target creature you
 * control.", "you may attach any number of target equipment to it."
 *
 * Both participants are `PermanentActive`, so the quantifiers ("target", "all", "any number of",
 * "up to one"), the anaphora ("it", "that creature", "this equipment") and the relative clauses
 * ("you control", "on the battlefield") all come for free from the object rules, and the
 * attachment-vs-host distinction is left to the tree rather than encoded in two narrower node
 * types.
 *
 * Only the base form is written: the verb is always an instruction. The passive "attached to" is
 * not an event anywhere in the corpus -- it is the object specifier in "target aura attached to a
 * creature", which belongs to the object side. */

/* "attach <active permanent> to <active permanent>" */
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    std::iter::once(rule! {
        [
            ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Attach,
                    #[cfg(feature = "spanned_tree")]
                    span: attach_span,
                },
            })),
            ParserNode::PermanentActive { permanent: object },
            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                #[cfg(feature = "spanned_tree")]
                span: _to_span,
            })),
            ParserNode::PermanentActive { permanent: host },
        ] => ParserNode::DeedAttachActive { deed } => {
            Ok(ParserNode::DeedAttachActive {
                deed: attach::Attach {
                    object: object.clone(),
                    host: host.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: attach_span.merge(&host.span()),
                },
            })
        }
    })
}
