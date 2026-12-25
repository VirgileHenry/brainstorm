//! Attempt to parse all abilities, and report the tokens that block the most.
//!
//! Usage: `most_required_nodes [number of groups to show (defaults to 20)]`
//!
//! A group is the `ParserNode` the parse was sitting on when it gave up, which
//! is the same attribution `debug_many` reports as `parse @<char> <TokenName>`.
//!
//! **Counted per ability, not per card.** A card's Oracle text is usually
//! several abilities and `parse_ability_tree` takes all of them at once, so a
//! card used to be attributed to whichever token its *hardest* ability died on.
//! That is how the top of this list came to be `Be`, `Dot`, `Comma`, `Card`,
//! `And`, `Of` -- punctuation and copulas, 675 groups, counts within a factor of
//! two of each other, and nothing a session could act on. Splitting first means
//! a card with nine working abilities and one gap reports the gap, which is what
//! the question "which construction is missing" was always about.
//!
//! The examples are the **shortest** abilities in each group, one per wording
//! shape, shown as preprocessed text with the character the parse stopped at.

use indicatif::ParallelProgressIterator;
use rayon::prelude::*;
use std::collections::HashMap;

/// One blocked ability, as an example of its group.
struct Example {
    /// Characters of preprocessed text. The sort key: short abilities are the
    /// ones a single rule can finish.
    length: usize,
    /// Character the parse gave up at, into `text`.
    position: usize,
    name: String,
    /// The preprocessed text of this one ability.
    ///
    /// Preprocessed because it is what the parser saw and what `position`
    /// indexes: lowercased, the card's own name replaced by `~`, reminder text
    /// in parentheses stripped.
    text: String,
    /// The shape of the wording: the sequence of node ids the tokens reduce to,
    /// hashed. Two abilities with the same signature say the same thing about
    /// different nouns, so only one of them is worth printing.
    signature: u64,
}

#[derive(Default)]
struct MostRequiredNode {
    count: usize,
    /// The shortest `KEPT_EXAMPLES` abilities seen so far, shortest first.
    as_in: Vec<Example>,
}

impl MostRequiredNode {
    /// Count a blocked ability, keeping it as an example if it earns a place.
    fn record(&mut self, example: Example) {
        self.count += 1;
        self.keep(example);
    }

    /// Insert into the shortest-first window, or drop it.
    ///
    /// One example per wording. Shortest-first clusters hard -- the six shortest
    /// members of the `Comma` group were the Obelisk cycle saying "add {g}, {w},
    /// or {u}" six times over, which tells a session one thing about 446 cards
    /// and spends five lines of its prompt doing it.
    fn keep(&mut self, example: Example) {
        if self.as_in.iter().any(|kept| kept.signature == example.signature) {
            return;
        }
        let at = self.as_in.partition_point(|kept| kept.length <= example.length);
        if at >= KEPT_EXAMPLES {
            return;
        }
        self.as_in.insert(at, example);
        self.as_in.truncate(KEPT_EXAMPLES);
    }

    /// Fold a per-thread tally into the shared one.
    ///
    /// The count comes over whole and the examples are re-offered, so the merged
    /// window holds the shortest across both sides rather than the shortest of
    /// whichever thread got there first.
    fn merge(&mut self, other: MostRequiredNode) {
        self.count += other.count;
        for example in other.as_in {
            self.keep(example);
        }
    }
}

const DEFAULT_SHOWN_NODES: usize = 20;
/// Examples kept per group. The texts are single abilities now, so a few more
/// than five costs the worker's prompt very little and shows the range.
const KEPT_EXAMPLES: usize = 6;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let shown_nodes = match args.as_slice() {
        [_bin] => DEFAULT_SHOWN_NODES,
        [_bin, shown_nodes] => match shown_nodes.parse() {
            Ok(shown_nodes) => shown_nodes,
            Err(e) => {
                eprintln!("Invalid number of nodes to show: {e}");
                exit_with_usage();
            }
        },
        _other => exit_with_usage(),
    };

    let cards = boseiju_bin::preprocessed_cards();

    let style = indicatif::ProgressStyle::with_template(
        "[{bar:40.yellow/white}] {pos:>6}/{len:6} ({percent}%)",
    )
    .unwrap()
    .progress_chars("─● ");

    /* One tally per rayon task, folded together at the end: a shared map behind
     * a mutex would serialise on every blocked ability, and there are tens of
     * thousands of them. */
    let tally = cards
        .par_iter()
        .progress_with_style(style)
        .fold(
            || (HashMap::<&str, MostRequiredNode>::new(), 0usize),
            |(mut groups, mut blocked), (name, preprocessed)| {
                for ability in boseiju_bin::abilities(preprocessed) {
                    let tokens = match boseiju_lexer::lex(&ability.text) {
                        Ok(tokens) => tokens,
                        /* A word with no token is the other list's business. */
                        Err(_) => continue,
                    };
                    let outcome = boseiju_bin::Outcome::of_tokens(&tokens);
                    let Some(group) = outcome.group() else {
                        continue;
                    };
                    let position = match outcome {
                        boseiju_bin::Outcome::NoRule { at, .. } => at,
                        _ => 0,
                    };

                    blocked += 1;
                    groups.entry(group).or_default().record(Example {
                        length: ability.text.chars().count(),
                        position,
                        name: name.clone(),
                        signature: wording_signature(&tokens),
                        text: ability.text,
                    });
                }
                (groups, blocked)
            },
        )
        .reduce(
            || (HashMap::<&str, MostRequiredNode>::new(), 0usize),
            |(mut groups, blocked), (other_groups, other_blocked)| {
                for (key, node) in other_groups {
                    groups.entry(key).or_default().merge(node);
                }
                (groups, blocked + other_blocked)
            },
        );

    let (groups, blocked_total) = tally;
    let mut most_required_nodes: Vec<_> = groups.into_iter().collect();
    most_required_nodes.sort_by(|(a_name, a), (b_name, b)| {
        b.count.cmp(&a.count).then_with(|| a_name.cmp(b_name))
    });

    if most_required_nodes.is_empty() {
        println!("You're all good my guy, no nodes required :)");
        return;
    }

    let shown = shown_nodes.min(most_required_nodes.len());
    let shown_abilities: usize = most_required_nodes.iter().take(shown).map(|(_, n)| n.count).sum();

    println!();
    println!("Most required nodes: showing {shown} of {} groups.", most_required_nodes.len());
    println!(
        "Counted per ability. Between them these cover {shown_abilities} of the {blocked_total} abilities"
    );
    println!("that lexed and then had no rule to parse them.");
    println!();
    println!("Two things to know before picking one.");
    println!();
    println!("A group is named after the token the parse was *sitting on*, which is not the");
    println!("thing that is missing and is often punctuation. Read the examples, not the name:");
    println!("they are the shortest abilities in the group, one per wording, shown as");
    println!("preprocessed text -- lowercased, the card's own name as `~`, reminder text in");
    println!("parentheses stripped -- with `@N` the character it gave up at.");
    println!();
    println!("The counts are flat: the largest group is a few percent of the failures and the");
    println!("next ten are within a factor of two of it. There is no group whose size makes it");
    println!("the obvious choice, so pick the one whose examples show you a construction you");
    println!("can state as a rule. For more abilities in a group, with the verdict on each,");
    println!("run `cargo run --release --bin debug_many -- --group <name>`.");
    println!();

    for (token, node) in most_required_nodes.iter().take(shown) {
        println!("`{}` ({} abilities) as in:", boseiju_bin::short_group_name(token), node.count);
        for example in node.as_in.iter() {
            println!(" - @{} {:?}: {:?}", example.position, example.name, example.text);
        }
        println!();
    }
}

/// The shape of a wording, as one number.
///
/// The node id a token reduces to is finer than the `Token` variant -- `Dot` and
/// `Comma` are both `Token::ControlFlow` and have different ids, which is why
/// the groups above are named the way they are -- so a sequence of them
/// describes what an ability says, independent of which nouns and symbols it
/// says it about.
fn wording_signature(tokens: &[boseiju_lexer::Token]) -> u64 {
    use idris::Idris;
    use std::hash::Hash;
    use std::hash::Hasher;

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for token in tokens {
        boseiju_parser::ParserNode::from(token.clone()).id().hash(&mut hasher);
    }
    hasher.finish()
}

fn exit_with_usage() -> ! {
    eprint!("Usage: most_required_nodes [number of shown nodes (defaults to 20)]");
    std::process::exit(-1);
}
