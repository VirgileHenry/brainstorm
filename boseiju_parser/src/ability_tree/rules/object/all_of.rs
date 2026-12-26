use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::MAX_CHILDREN_PER_NODE;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier::Quantifier;

/// An object family that can be the subject of a coordination, "<a> and <b>".
///
/// The four families below all hold the same shape — an [`object::AllOf`] of
/// themselves — so the splicing is written once, generically, instead of once
/// per family the way the `one_among_*` helpers are. The trait is what lets
/// the generic function look inside the left hand side and put the list back.
trait Coordinated: boseiju_tree::Node + Clone + Sized {
    /// The references already coordinated, when this is itself an "all of".
    fn as_all_of(&self) -> Option<&boseiju_tree::HeapArrayVec<Self, MAX_CHILDREN_PER_NODE>>;

    /// Reads a coordination back as a reference of this family.
    fn from_all_of(all_of: object::AllOf<Self>) -> Self;
}

impl<Q: Quantifier> Coordinated for object::Permanent<Q> {
    fn as_all_of(&self) -> Option<&boseiju_tree::HeapArrayVec<Self, MAX_CHILDREN_PER_NODE>> {
        match self {
            Self::AllOf(all_of) => Some(&all_of.references),
            _ => None,
        }
    }

    fn from_all_of(all_of: object::AllOf<Self>) -> Self {
        Self::AllOf(all_of)
    }
}

impl<Q: Quantifier> Coordinated for object::Creature<Q> {
    fn as_all_of(&self) -> Option<&boseiju_tree::HeapArrayVec<Self, MAX_CHILDREN_PER_NODE>> {
        match self {
            Self::AllOf(all_of) => Some(&all_of.references),
            _ => None,
        }
    }

    fn from_all_of(all_of: object::AllOf<Self>) -> Self {
        Self::AllOf(all_of)
    }
}

impl<Q: Quantifier> Coordinated for object::Card<Q> {
    fn as_all_of(&self) -> Option<&boseiju_tree::HeapArrayVec<Self, MAX_CHILDREN_PER_NODE>> {
        match self {
            Self::AllOf(all_of) => Some(&all_of.references),
            _ => None,
        }
    }

    fn from_all_of(all_of: object::AllOf<Self>) -> Self {
        Self::AllOf(all_of)
    }
}

impl<Q: Quantifier> Coordinated for object::Spell<Q> {
    fn as_all_of(&self) -> Option<&boseiju_tree::HeapArrayVec<Self, MAX_CHILDREN_PER_NODE>> {
        match self {
            Self::AllOf(all_of) => Some(&all_of.references),
            _ => None,
        }
    }

    fn from_all_of(all_of: object::AllOf<Self>) -> Self {
        Self::AllOf(all_of)
    }
}

/// Builds the "all of" reference of "<reference> and <reference>".
///
/// The rule is binary, so "<a> and <b> and <c>" nests to the left: when the
/// left hand side already is a coordination, its references are spliced in
/// instead of nested, so that every member of a single enumeration ends up as
/// a sibling of the others. This is what `one_among_permanents` does for the
/// alternative reading, and the only difference is which node comes out.
fn all_of<T: Coordinated>(left: &T, right: &T) -> Result<T, &'static str> {
    const TOO_MANY: &str = "Too many references for a single all of reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left.as_all_of() {
        Some(already) => {
            for reference in already.iter() {
                references.try_push(reference.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        None => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(T::from_all_of(object::AllOf {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

/// "<reference> and <reference>" is a coordinated reference to both of them.
///
/// Magic writes a coordinated subject wherever a single one would do — "artifacts
/// and enchantments you control have shroud", "goblins you control and elementals
/// you control have menace", "return target creature and target land to their
/// owners' hands" — and nothing above the reference needs to know: the predicate
/// rule still sees one reference of the family it expects. That is why this is
/// eight rules over one node rather than a second subject slot on every rule
/// that takes a subject.
///
/// The families are the four that already carry an [`object::OneAmong`] of
/// themselves at the reference level. Artifacts, enchantments and lands are not
/// among them because they upscale into a permanent first, exactly as they do
/// for the alternative reading, so "artifacts and lands" coordinates as two
/// permanents.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active permanent> and <active permanent>" */
        rule! {
            [
                ParserNode::PermanentActive { permanent: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::PermanentActive { permanent: right },
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive { permanent: all_of(left, right)? })
            }
        },
        /* "<passive permanent> and <passive permanent>" */
        rule! {
            [
                ParserNode::PermanentPassive { permanent: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::PermanentPassive { permanent: right },
            ] => ParserNode::PermanentPassive { permanent } => {
                Ok(ParserNode::PermanentPassive { permanent: all_of(left, right)? })
            }
        },
        /* "<active creature> and <active creature>" */
        rule! {
            [
                ParserNode::CreatureActive { creature: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CreatureActive { creature: right },
            ] => ParserNode::CreatureActive { creature } => {
                Ok(ParserNode::CreatureActive { creature: all_of(left, right)? })
            }
        },
        /* "<passive creature> and <passive creature>" */
        rule! {
            [
                ParserNode::CreaturePassive { creature: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CreaturePassive { creature: right },
            ] => ParserNode::CreaturePassive { creature } => {
                Ok(ParserNode::CreaturePassive { creature: all_of(left, right)? })
            }
        },
        /* "<active card> and <active card>" */
        rule! {
            [
                ParserNode::CardActive { card: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CardActive { card: right },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive { card: all_of(left, right)? })
            }
        },
        /* "<passive card> and <passive card>" */
        rule! {
            [
                ParserNode::CardPassive { card: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CardPassive { card: right },
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive { card: all_of(left, right)? })
            }
        },
        /* "<active spell> and <active spell>" */
        rule! {
            [
                ParserNode::SpellActive { spell: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::SpellActive { spell: right },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive { spell: all_of(left, right)? })
            }
        },
        /* "<passive spell> and <passive spell>" */
        rule! {
            [
                ParserNode::SpellPassive { spell: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::SpellPassive { spell: right },
            ] => ParserNode::SpellPassive { spell } => {
                Ok(ParserNode::SpellPassive { spell: all_of(left, right)? })
            }
        },
    ]
    .into_iter()
}
