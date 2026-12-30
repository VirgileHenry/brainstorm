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

impl Coordinated for object::DamageReceiver {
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
/// The families are the ones that already carry an [`object::OneAmong`] of
/// themselves at the reference level. Artifacts, enchantments and lands are not
/// among them because they upscale into a permanent first, exactly as they do
/// for the alternative reading, so "artifacts and lands" coordinates as two
/// permanents.
///
/// A damage receiver is the one family with no voice of its own, so it takes one
/// rule rather than a pair: "~ deals 2 damage to each creature and each player"
/// coordinates two members that are not even of the same family -- an object
/// reference and a player reference -- and the receiver is the node both of them
/// already reduce to. It also takes no comma form, because no card writes a
/// damage receiver list of three: the serial comma the other families need shows
/// up on subjects and on destroy-style object lists, never after "damage to".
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
        /* "<damage receiver> and <damage receiver>" */
        rule! {
            [
                ParserNode::DamageReceiver { receiver: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::DamageReceiver { receiver: right },
            ] => ParserNode::DamageReceiver { receiver } => {
                Ok(ParserNode::DamageReceiver { receiver: all_of(left, right)? })
            }
        },
    ]
    .into_iter()
    .chain(comma_rules())
}

/// "<reference>, <reference>" and "<reference>, and <reference>", the longer form of the
/// coordination above.
///
/// A coordination of three or more members is written as a comma list closed by "and" --
/// "destroy all artifacts, creatures, and enchantments.", "artifacts, creatures, and lands your
/// opponents control enter tapped.", "destroy target artifact, target creature, target
/// enchantment, and target land." -- with Oracle text keeping the serial comma, so the last
/// member arrives as ", and <reference>" where the ones before it took a bare comma. Both
/// joiners splice through the same `all_of`, so one enumeration stays one flat list however it
/// is punctuated.
///
/// This is the "and" twin of what `object_kind/permanent_kind.rs` already does for the
/// alternative reading, and it is written at the reference level rather than the kind level
/// because that is where [`object::AllOf`] lives: the kind enums carry an
/// [`object::OneAmong`] and nothing else, so a comma list read there can only ever come out as
/// a choice. "all artifacts, creatures" does reduce today, through that kind level comma rule,
/// and as a choice between an artifact and a creature -- the reading these rules add is the
/// union the sentence actually means. Both derivations stay, which costs nothing: they merge
/// into the same reference node above, so the ability still completes exactly once.
fn comma_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active permanent>, <active permanent>" */
        rule! {
            [
                ParserNode::PermanentActive { permanent: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::PermanentActive { permanent: right },
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive { permanent: all_of(left, right)? })
            }
        },
        /* "<active permanent>, and <active permanent>" */
        rule! {
            [
                ParserNode::PermanentActive { permanent: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::PermanentActive { permanent: right },
            ] => ParserNode::PermanentActive { permanent } => {
                Ok(ParserNode::PermanentActive { permanent: all_of(left, right)? })
            }
        },
        /* "<passive permanent>, <passive permanent>" */
        rule! {
            [
                ParserNode::PermanentPassive { permanent: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::PermanentPassive { permanent: right },
            ] => ParserNode::PermanentPassive { permanent } => {
                Ok(ParserNode::PermanentPassive { permanent: all_of(left, right)? })
            }
        },
        /* "<passive permanent>, and <passive permanent>" */
        rule! {
            [
                ParserNode::PermanentPassive { permanent: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::PermanentPassive { permanent: right },
            ] => ParserNode::PermanentPassive { permanent } => {
                Ok(ParserNode::PermanentPassive { permanent: all_of(left, right)? })
            }
        },
        /* "<active creature>, <active creature>" */
        rule! {
            [
                ParserNode::CreatureActive { creature: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CreatureActive { creature: right },
            ] => ParserNode::CreatureActive { creature } => {
                Ok(ParserNode::CreatureActive { creature: all_of(left, right)? })
            }
        },
        /* "<active creature>, and <active creature>" */
        rule! {
            [
                ParserNode::CreatureActive { creature: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CreatureActive { creature: right },
            ] => ParserNode::CreatureActive { creature } => {
                Ok(ParserNode::CreatureActive { creature: all_of(left, right)? })
            }
        },
        /* "<passive creature>, <passive creature>" */
        rule! {
            [
                ParserNode::CreaturePassive { creature: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CreaturePassive { creature: right },
            ] => ParserNode::CreaturePassive { creature } => {
                Ok(ParserNode::CreaturePassive { creature: all_of(left, right)? })
            }
        },
        /* "<passive creature>, and <passive creature>" */
        rule! {
            [
                ParserNode::CreaturePassive { creature: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CreaturePassive { creature: right },
            ] => ParserNode::CreaturePassive { creature } => {
                Ok(ParserNode::CreaturePassive { creature: all_of(left, right)? })
            }
        },
        /* "<active card>, <active card>" */
        rule! {
            [
                ParserNode::CardActive { card: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CardActive { card: right },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive { card: all_of(left, right)? })
            }
        },
        /* "<active card>, and <active card>" */
        rule! {
            [
                ParserNode::CardActive { card: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CardActive { card: right },
            ] => ParserNode::CardActive { card } => {
                Ok(ParserNode::CardActive { card: all_of(left, right)? })
            }
        },
        /* "<passive card>, <passive card>" */
        rule! {
            [
                ParserNode::CardPassive { card: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CardPassive { card: right },
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive { card: all_of(left, right)? })
            }
        },
        /* "<passive card>, and <passive card>" */
        rule! {
            [
                ParserNode::CardPassive { card: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::CardPassive { card: right },
            ] => ParserNode::CardPassive { card } => {
                Ok(ParserNode::CardPassive { card: all_of(left, right)? })
            }
        },
        /* "<active spell>, <active spell>" */
        rule! {
            [
                ParserNode::SpellActive { spell: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::SpellActive { spell: right },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive { spell: all_of(left, right)? })
            }
        },
        /* "<active spell>, and <active spell>" */
        rule! {
            [
                ParserNode::SpellActive { spell: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::SpellActive { spell: right },
            ] => ParserNode::SpellActive { spell } => {
                Ok(ParserNode::SpellActive { spell: all_of(left, right)? })
            }
        },
        /* "<passive spell>, <passive spell>" */
        rule! {
            [
                ParserNode::SpellPassive { spell: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::SpellPassive { spell: right },
            ] => ParserNode::SpellPassive { spell } => {
                Ok(ParserNode::SpellPassive { spell: all_of(left, right)? })
            }
        },
        /* "<passive spell>, and <passive spell>" */
        rule! {
            [
                ParserNode::SpellPassive { spell: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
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
