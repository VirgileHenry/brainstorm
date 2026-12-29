use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// "<past participle> with <object>" restricts a noun to the cards a named object's own ability
/// did that deed to: "you may cast spells from among **cards exiled with this artifact**" (Forger's
/// Foundry, Idol of Endurance, Serpent's Soul-Jar, Rod of Absorption), "return **a card exiled with
/// this creature** to its owner's hand" (Bane Alley Broker, Jester's Scepter, Currency Converter),
/// "this creature has all activated abilities of **all creature cards exiled with it**" (Dark
/// Impostor, Myr Welder, Patchwork Crawler), "put **a card exiled with this saga** into its owner's
/// hand" (Roads Go Ever, Ever On).
///
/// The postfix sibling of `affected_this_way_specifiers.rs`, reading the same participles in the
/// same position with the doer written out instead of left as "this way", so the participle list
/// and its deed lookup are shared with `object/affected_by_deed.rs` rather than written a third
/// time (D-180, D-228). As there, the words come after the noun and leave the rest of the noun
/// phrase alone -- "all creature cards exiled with it" keeps its count and its card kind -- which
/// is why this is a specifier and not a reference.
///
/// Only the card family gets the lift. Every wording the corpus writes is on "card" or on a card
/// kind ("creature cards", "land cards", "all cards"), which is what the phrase is for: the pile an
/// object tracks is a pile of cards in exile, not of permanents on the battlefield. A lift into the
/// other families would be a rule no text can reach.
///
/// The object after "with" is read as a whole permanent reference, which is what makes one rule per
/// participle enough: "this artifact", "this creature", "this enchantment", "this saga", "this
/// land", "this vehicle", "this equipment", "~" and "it" all reduce through it already, and
/// nothing here assumes which of them the card wrote.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    crate::ability_tree::rules::object::affected_by_deed::deed_tokens().map(|deed| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(deed).id(),
            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::CardSpecifier {
            specifier: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(deed_token),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With { .. })),
                ParserNode::PermanentActive { permanent },
            ] => Ok(ParserNode::CardSpecifier {
                specifier: object::specified_object::CardSpecifier::AffectedWith(object::AffectedByDeedWith {
                    deed: crate::ability_tree::rules::object::affected_by_deed::named_deed(deed_token)?,
                    source: Box::new(permanent.clone()),
                    #[cfg(feature = "spanned_tree")]
                    span: boseiju_span::Spanned::span(deed_token).merge(&boseiju_span::Spanned::span(permanent)),
                }),
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
