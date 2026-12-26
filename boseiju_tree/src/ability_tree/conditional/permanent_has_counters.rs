/// A condition that is met when a given permanent carries a given number of counters.
///
/// For example, "as long as it has a +1/+1 counter on it" (Lightwalker) or "if that creature
/// has three or more -1/-1 counters on it".
///
/// Kept apart from [`super::ConditionPermanentHasState`]: the counters sitting on a permanent
/// are not one of its states but a piece of game state of their own [CR 122.1], which is the
/// same call D-109 already made for
/// [`crate::ability_tree::object::specified_object::CounterSpecifier`] -- the "with a +1/+1
/// counter on it" specifier this condition is the predicative form of.
///
/// The amount is a whole [`crate::ability_tree::number::Number`] for the same reason that
/// specifier spells it that way: the article in "has a +1/+1 counter on it" is the same "one"
/// the rest of the grammar reads, so "has two +1/+1 counters on it" and "has three or more time
/// counters on it" are the same condition written with a different count.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "permanent has counters")]
pub struct ConditionPermanentHasCounters {
    pub permanent: crate::ability_tree::object::PassivePermanent,
    pub amount: crate::ability_tree::number::Number,
    pub counter: boseiju_lexer::terminal::Counter,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ConditionPermanentHasCounters {
    fn default() -> Self {
        Self {
            permanent: Default::default(),
            amount: Default::default(),
            counter: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
