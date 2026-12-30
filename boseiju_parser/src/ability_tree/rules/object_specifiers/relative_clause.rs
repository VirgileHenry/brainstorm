//! The copular relative clause "that's ...", "that are ...", "that is ...", shared by every
//! object family.
//!
//! Magic writes a quality either in front of the noun ("target black or red creature") or
//! behind it as a relative clause ("target creature that's black or red"). Both say the same
//! thing, and every family already reads the postfix position -- "<kind> <specifiers>" is the
//! shape that gives "target creature you control" and "target card in your graveyard". What
//! was missing is only the clause's opening words.
//!
//! "that's" is the contraction of "that is", which the lexer splits into the demonstrative and
//! the ambiguous "'s", and a predicate noun takes an article after it: "that's a wolf", "that's
//! an artifact". None of those three words carries a quality of its own, so the clause reduces
//! to exactly the specifiers it contains and the rule is transparent -- which is why this module
//! only hands out the left-hand side, and each family's own `*_specifiers.rs` writes the rule
//! that produces its own node.
//!
//! The copula is also written out, and then it agrees with the noun: a plural noun takes "that
//! are" ("destroy all creatures that are black or red", "two tokens that are tapped and
//! attacking", "creatures you control that are fungi and/or saprolings") and a singular one takes
//! "that is" ("each land that is snow or a gate"). Those are the *same* clause as the contraction
//! -- `Token::EnglishVerb(Be)` in two tenses where "'s" is one `AmbiguousToken` -- so they are two
//! more openers rather than a second family of rules. Neither takes an article: the corpus writes
//! no "that is a <noun>" or "that are a <noun>" at all, and "that are <plural noun>" needs none,
//! so the article openers stay contraction-only.
//!
//! The span of the result is the specifiers' span, not the whole clause: "that's" is scaffolding
//! and `Specifiers` takes its span from the specifiers it holds, so there is nowhere to record
//! the three extra words without rebuilding every specifier underneath.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

/// How the clause spells its copula, and what may stand between it and the specifiers: nothing,
/// or the indefinite article a singular predicate noun takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativeClauseOpener {
    /// "that's black or red", "that's attacking", "that's not historic".
    Bare,
    /// "that's a wolf", "that's a fungus or saproling".
    WithA,
    /// "that's an artifact".
    WithAn,
    /// "that are black or red", "that are tapped and attacking" -- the copula written out and
    /// agreeing with a plural noun.
    Are,
    /// "that is snow or a gate" -- the copula written out and agreeing with a singular noun.
    Is,
}

/// Every way the corpus opens a copular relative clause.
pub fn openers() -> impl Iterator<Item = RelativeClauseOpener> {
    [
        RelativeClauseOpener::Bare,
        RelativeClauseOpener::WithA,
        RelativeClauseOpener::WithAn,
        RelativeClauseOpener::Are,
        RelativeClauseOpener::Is,
    ]
    .into_iter()
}

/// The left-hand side of "that <copula> <article?> <specifiers>", for the family whose specifiers
/// node is `specifiers_id`.
pub fn lhs(opener: RelativeClauseOpener, specifiers_id: usize) -> RuleLhs {
    let that = ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id();
    let is = ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id();
    /* The written-out copula, keyed on its tense: the lexer reads "are" as the base form and "is"
     * as the third person singular, so the two spellings are two ids on one token family. */
    let be = |tense: boseiju_lexer::Tense| {
        ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        }))
        .id()
    };
    let article = |article: intermediate::EnglishArticle| ParserNode::LexerToken(Token::EnglishArticle(article)).id();

    match opener {
        RelativeClauseOpener::Bare => RuleLhs::new(&[that, is, specifiers_id]),
        RelativeClauseOpener::WithA => RuleLhs::new(&[
            that,
            is,
            article(intermediate::EnglishArticle::A {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }),
            specifiers_id,
        ]),
        RelativeClauseOpener::WithAn => RuleLhs::new(&[
            that,
            is,
            article(intermediate::EnglishArticle::An {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }),
            specifiers_id,
        ]),
        RelativeClauseOpener::Are => RuleLhs::new(&[that, be(boseiju_lexer::Tense::BaseForm), specifiers_id]),
        RelativeClauseOpener::Is => RuleLhs::new(&[that, be(boseiju_lexer::Tense::ThirdPersonSingularPresent), specifiers_id]),
    }
}

/// The left-hand side of "`<specifiers>` that `<copula>` `<article?>` `<specifiers>`", the same
/// clause written behind a noun phrase that already carries postfix specifiers of its own.
///
/// "creatures you control that are enchanted get +1/+1." (Three Dreams) and "spells you cast this
/// turn that are black and/or red cost {X} less to cast." (Jet Medallion's cousins) put *two*
/// groups of specifiers behind one noun, and every family's "`<specifiers>` `<kind>`
/// `<specifiers>`" rule reads exactly one on each side. Conjoining the two into a single group
/// before the kind rule sees them is what makes the second group reachable, and conjunction is
/// what the English means: the object is one the player controls *and* one that is enchanted.
///
/// Only the clause joins this way, not any two adjacent groups: a general "`<specifiers>`
/// `<specifiers>`" juxtaposition would give every multi-specifier noun phrase a second derivation
/// for no new wording.
pub fn lhs_after_specifiers(opener: RelativeClauseOpener, specifiers_id: usize) -> RuleLhs {
    let clause = lhs(opener, specifiers_id);
    let mut tokens = Vec::with_capacity(clause.len() + 1);
    tokens.push(specifiers_id);
    tokens.extend_from_slice(&clause);
    RuleLhs::new(&tokens)
}
