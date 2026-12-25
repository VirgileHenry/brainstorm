//! Attempt to parse all cards, and report the tokens that block the most of them.
//!
//! Usage: `most_required_nodes [number of groups to show (defaults to 20)]`
//!
//! A group is the `ParserNode` the parse was sitting on when it gave up, which
//! is the same attribution `debug_many` reports as `parse @<char> <TokenName>`.
//!
//! The examples are the **shortest** cards in each group, not the first five
//! seen. That is not cosmetic. This list used to print whichever five cards the
//! threads happened to reach first, and for a group of four hundred those are
//! four-ability cards that need ten rules between them -- so the list said
//! nothing a session could act on. `Dot` at 468 cards reads as a mystery about
//! punctuation until its shortest members come up as "exile target white
//! permanent." and "{2}: untap target artifact creature.", at which point it is
//! obviously a pair of missing deeds whose parse ran to the end of the ability
//! with nothing to close it.
//!
//! Each example carries its card name and the character it failed at, because a
//! session's next move is to put it through `debug` or `debug_many`, and it had
//! to go and find the name by hand first.

use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// One blocked card, as an example of its group.
struct Example {
    /// Characters of preprocessed text. The sort key: short cards are the ones
    /// a single rule can finish.
    length: usize,
    /// Character the parse gave up at, into the preprocessed text.
    position: usize,
    name: String,
    /// The *preprocessed* text, not the raw oracle text.
    ///
    /// It is what the parser saw and what `position` indexes, and it is what a
    /// session has to reason about anyway. It is also sometimes the whole story:
    /// "Manifest Dread" is the shortest card in the `Dot` group because its
    /// entire text preprocesses to `"~."` -- the card's own name and nothing
    /// else, the rest being reminder text that `preprocess` strips. Printed as
    /// raw oracle text that card looks like a four-line monster and its place at
    /// the top of the group looks like a bug.
    preprocessed: String,
    /// The shape of the wording: the sequence of node ids the tokens reduce to,
    /// hashed. Two cards with the same signature say the same thing about
    /// different nouns, so only one of them is worth printing.
    signature: u64,
}

#[derive(Default)]
struct MostRequiredNode {
    count: usize,
    /// The shortest `KEPT_EXAMPLES` cards seen so far, shortest first.
    as_in: Vec<Example>,
}

impl MostRequiredNode {
    /// Count a blocked card, keeping it as an example if it is short enough.
    ///
    /// Bounded on purpose: the previous version pushed every blocked card's
    /// oracle text into a `Vec` and printed five of them, so a full run held the
    /// corpus in memory several times over to throw almost all of it away.
    fn record(&mut self, example: Example) {
        self.count += 1;
        self.keep(example);
    }

    /// Insert into the shortest-first window, or drop it.
    ///
    /// One example per wording. Shortest-first clusters hard -- the six shortest
    /// cards in the `Comma` group were the Obelisk cycle saying "add {g}, {w},
    /// or {u}" six times over, which tells a session one thing about 446 cards
    /// and wastes five lines of its prompt doing it. Dropping repeats of a shape
    /// already shown buys five different wordings for nothing.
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
    /// window holds the shortest cards across both sides rather than the
    /// shortest of whichever thread got there first.
    fn merge(&mut self, other: MostRequiredNode) {
        self.count += other.count;
        for example in other.as_in {
            self.keep(example);
        }
    }
}

const DEFAULT_SHOWN_NODES: usize = 20;
/// Examples kept per group. Short texts, so a few more than five still costs
/// the worker's prompt very little and shows the range of wordings.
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

    /* Change to true for hand usage and pretty print */
    let writing_to_console = false;

    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    let num_threads = rayon::current_num_threads();
    let chunk_size = cards_vec.len().div_ceil(num_threads);

    let multi = indicatif::MultiProgress::new();
    let template = "Thread {prefix:>2} [{bar:40.yellow/white}] {pos:>6}/{len:6} ({percent}%)";
    let style = indicatif::ProgressStyle::with_template(template)
        .unwrap()
        .progress_chars("─● ");

    let chunks: Vec<_> = cards_vec.chunks(chunk_size).collect();
    let bars: Vec<indicatif::ProgressBar> = chunks
        .iter()
        .enumerate()
        .map(|(i, chunk)| {
            let pb = multi.add(indicatif::ProgressBar::new(chunk.len() as u64));
            pb.set_style(style.clone());
            pb.set_prefix(format!("{i}"));
            pb
        })
        .collect();

    let most_required_nodes: Mutex<HashMap<&str, MostRequiredNode>> = Mutex::new(HashMap::new());
    let blocked_total = std::sync::atomic::AtomicUsize::new(0);

    chunks.par_iter().zip(bars.par_iter()).for_each(|(chunk, pb)| {
        let mut local: HashMap<&str, MostRequiredNode> = HashMap::new();
        let total = chunk.len();
        let mut last_shown_percentage = 0usize;
        let mut blocked = 0usize;

        for (i, card) in chunk.iter().enumerate() {
            // Only tick the bar when the integer percentage advances.
            let progress = (i + 1) * 100 / total;
            if progress != last_shown_percentage {
                pb.set_position(((i + 1) as u64).min(total as u64));
                last_shown_percentage = progress;
            }

            let oracle_text = match card.oracle_text.as_ref() {
                Some(text) => text,
                None => continue,
            };
            let preprocessed = boseiju_lexer::preprocess(card.name.as_str(), oracle_text);
            let tokens = match boseiju_lexer::lex(&preprocessed) {
                Ok(preprocessed) => preprocessed,
                Err(_) => continue,
            };
            let token = match boseiju_parser::parse_ability_tree(&tokens) {
                Err(boseiju_parser::ParserError::UnexpectedToken { found, .. }) => found,
                _ => continue,
            };

            blocked += 1;
            local.entry(token.name).or_default().record(Example {
                length: preprocessed.chars().count(),
                position: token.position,
                name: card.name.clone(),
                signature: wording_signature(&tokens),
                preprocessed,
            });
        }

        let done_template = "Thread {prefix:>2} [{bar:40.green/white}] {pos:>6}/{len:6} ({percent}%)";
        let style = indicatif::ProgressStyle::with_template(done_template)
            .unwrap()
            .progress_chars("─● ");
        pb.set_style(style);
        pb.finish_with_message("done");

        blocked_total.fetch_add(blocked, std::sync::atomic::Ordering::Relaxed);

        // Single lock per thread: drain the local map into the shared one.
        let mut shared = most_required_nodes.lock().unwrap();
        for (key, local_node) in local {
            shared.entry(key).or_default().merge(local_node);
        }
    });

    let most_required_nodes = most_required_nodes.into_inner().unwrap();
    let blocked_total = blocked_total.into_inner();
    let mut most_required_tokens: Vec<_> = most_required_nodes.into_iter().collect();
    most_required_tokens.sort_by(|(a_name, a), (b_name, b)| {
        b.count.cmp(&a.count).then_with(|| a_name.cmp(b_name))
    });

    let underline_on: &str = if writing_to_console { "\x1b[4m" } else { "" };
    let underline_reset: &str = if writing_to_console { "\x1b[24m" } else { "" };

    if most_required_tokens.is_empty() {
        println!("You're all good my guy, no nodes required :)");
        return;
    }

    let shown = shown_nodes.min(most_required_tokens.len());
    let shown_cards: usize = most_required_tokens.iter().take(shown).map(|(_, n)| n.count).sum();

    println!();
    println!("Most required nodes: showing {shown} of {} groups.", most_required_tokens.len());
    println!(
        "Between them they cover {shown_cards} of the {blocked_total} cards that lexed and then did not parse."
    );
    println!();
    println!("Two things to know before picking one.");
    println!();
    println!("The counts are flat. No group here is a decisive win -- the largest is a few");
    println!("percent of the failures and the next ten are within a factor of two of it -- so");
    println!("pick by what the examples tell you is missing, not by the count. A group is");
    println!("named after the token the parse was *sitting on*, which is often punctuation and");
    println!("says nothing on its own: `Dot` is not about periods, it is a set of deeds with no");
    println!("rule, where the parse reached the end of the ability with nothing to close it.");
    println!();
    println!("The examples are the shortest cards in each group, which are the ones a single");
    println!("rule can finish, and the text shown is the *preprocessed* form -- lowercased,");
    println!("the card's own name replaced by `~`, reminder text in parentheses stripped. `@N`");
    println!("is the character it gave up at, into that text. For more cards in a group, with");
    println!("the verdict on each, run");
    println!("`cargo run --release --bin debug_many -- --group <name>`.");
    println!();

    for (token, node) in most_required_tokens.iter().take(shown) {
        println!("{underline_on}`{token}`{underline_reset} ({} cards) as in:", node.count);
        for example in node.as_in.iter() {
            println!(" - @{} {:?}: {:?}", example.position, example.name, example.preprocessed);
        }
        println!();
    }
}

/// The shape of a wording, as one number.
///
/// The node id a token reduces to is finer than the `Token` variant -- `Dot` and
/// `Comma` are both `Token::ControlFlow` and have different ids, which is why
/// the groups above are named the way they are -- so a sequence of them is a
/// good description of "what this card says", independent of which nouns and
/// symbols it says it about.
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
