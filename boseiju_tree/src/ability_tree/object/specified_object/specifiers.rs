mod and_list;
mod common_specifier;
mod or_list;
mod or_of_ands;

pub use and_list::SpecifierAndList;
pub use common_specifier::*;
pub use or_list::SpecifierOrList;
pub use or_of_ands::SpecifierOrOfAndList;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Marker trait to regroup the specifiers of the various specified objects.
pub trait Specifier {}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Specifiers<T: Specifier + Node> {
    Single(T),
    And(and_list::SpecifierAndList<T>),
    Or(SpecifierOrList<T>),
    OrOfAnd(SpecifierOrOfAndList<T>),
}

impl<T> Specifiers<T>
where
    T: Specifier + Node + Clone,
{
    /// Conjoin two specifier sets.
    ///
    /// The two sides are the specifiers written before and after the same noun ("white artifact
    /// creature you control"), so the result is everything on the left *and* everything on the
    /// right. `add_factor_specifier` already distributes one factor over any shape, including an
    /// or-list, so the work is to reduce the right-hand side to factors.
    ///
    /// A `Single` is one factor and an `And` is a list of factors, which covers every shape the
    /// grammar builds on both sides at once — an or-list only ever appears on one side of a noun.
    /// A disjunction on *both* sides would be a product of two or-lists, which
    /// `SpecifierOrOfAndList` cannot hold (its outer list caps at three), so that case keeps the
    /// left-hand reading and drops the right-hand disjunction rather than panicking: it is not
    /// reachable from any wording in the corpus, and a `#[non_exhaustive]`-style abort in a
    /// reduction takes down the whole process, not just the card.
    pub fn merge_specifiers(&self, other: Self) -> Self {
        match (self, other) {
            (current, Self::Single(single)) => current.add_factor_specifier(single),
            (Self::Single(single), current) => current.add_factor_specifier(single.clone()),
            (current, Self::And(and)) => and
                .specifiers
                .iter()
                .fold(current.clone(), |acc, factor| acc.add_factor_specifier(factor.clone())),
            (Self::And(and), current) => and
                .specifiers
                .iter()
                .fold(current, |acc, factor| acc.add_factor_specifier(factor.clone())),
            (current, _) => current.clone(),
        }
    }
}

#[cfg(feature = "spanned_tree")]
impl<T> Specifiers<T>
where
    T: Specifier + Node + Clone,
    T: boseiju_span::Spanned,
{
    pub fn add_factor_specifier(&self, factor_specifier: T) -> Self {
        use boseiju_span::Spanned;

        match self {
            Self::Single(specifier) => Self::And(SpecifierAndList {
                span: self.span().merge(&factor_specifier.span()),
                specifiers: {
                    let mut specifiers = crate::HeapArrayVec::new();
                    specifiers.push(specifier.clone());
                    specifiers.push(factor_specifier);
                    specifiers
                },
            }),
            Self::And(and) => Self::And(SpecifierAndList {
                span: and.span.merge(&factor_specifier.span()),
                specifiers: {
                    let mut and_specifiers = and.specifiers.clone();
                    and_specifiers.push(factor_specifier);
                    and_specifiers
                },
            }),
            Self::Or(or) => Self::OrOfAnd({
                let mut or_specifiers = crate::HeapArrayVec::new();
                for specifier in or.specifiers.iter() {
                    let mut and_specifiers = arrayvec::ArrayVec::new_const();
                    and_specifiers.push(specifier.clone());
                    and_specifiers.push(factor_specifier.clone());
                    or_specifiers.push(and_specifiers);
                }
                SpecifierOrOfAndList {
                    specifiers: or_specifiers,
                    span: or.span.merge(&factor_specifier.span()),
                }
            }),
            Self::OrOfAnd(or_of_and) => Self::OrOfAnd({
                let mut or_specifiers = or_of_and.specifiers.clone();
                for and_specifiers in or_specifiers.iter_mut() {
                    and_specifiers.push(factor_specifier.clone());
                }
                SpecifierOrOfAndList {
                    specifiers: or_specifiers,
                    span: or_of_and.span.merge(&factor_specifier.span()),
                }
            }),
        }
    }
}
#[cfg(not(feature = "spanned_tree"))]
impl<T> Specifiers<T>
where
    T: Specifier + Node + Clone,
{
    pub fn add_factor_specifier(&self, factor_specifier: T) -> Self {
        match self {
            Self::Single(specifier) => Self::And(SpecifierAndList {
                specifiers: {
                    let mut specifiers = crate::HeapArrayVec::new();
                    specifiers.push(specifier.clone());
                    specifiers.push(factor_specifier);
                    specifiers
                },
            }),
            Self::And(and) => Self::And(SpecifierAndList {
                specifiers: {
                    let mut and_specifiers = and.specifiers.clone();
                    and_specifiers.push(factor_specifier);
                    and_specifiers
                },
            }),
            Self::Or(or) => Self::OrOfAnd({
                let mut or_specifiers = crate::HeapArrayVec::new();
                for specifier in or.specifiers.iter() {
                    let mut and_specifiers = arrayvec::ArrayVec::new_const();
                    and_specifiers.push(specifier.clone());
                    and_specifiers.push(factor_specifier.clone());
                    or_specifiers.push(and_specifiers);
                }
                SpecifierOrOfAndList {
                    specifiers: or_specifiers,
                }
            }),
            Self::OrOfAnd(or_of_and) => Self::OrOfAnd({
                let mut or_specifiers = or_of_and.specifiers.clone();
                for and_specifiers in or_specifiers.iter_mut() {
                    and_specifiers.push(factor_specifier.clone());
                }
                SpecifierOrOfAndList {
                    specifiers: or_specifiers,
                }
            }),
        }
    }
}

impl<T: Specifier + Node> crate::Node for Specifiers<T> {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ObjectSpecifiers
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::Single(child) => children.push(child as &dyn Node),
            Self::And(child) => children.push(child as &dyn Node),
            Self::Or(child) => children.push(child as &dyn Node),
            Self::OrOfAnd(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::Single(child) => child.display(out)?,
            Self::And(child) => child.display(out)?,
            Self::Or(child) => child.display(out)?,
            Self::OrOfAnd(child) => child.display(out)?,
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "object specifiers"
    }
}

#[cfg(feature = "spanned_tree")]
impl<T: Specifier + Node + boseiju_span::Spanned> boseiju_span::Spanned for Specifiers<T> {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Single(child) => child.span(),
            Self::And(child) => child.span(),
            Self::Or(child) => child.span(),
            Self::OrOfAnd(child) => child.span(),
        }
    }
}

impl<T: Specifier + Node + Default> Default for Specifiers<T> {
    fn default() -> Self {
        Self::Single(Default::default())
    }
}
