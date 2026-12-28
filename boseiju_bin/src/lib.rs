//! Shared parts of `oracle` and `debug_many`.
//!
//! Both ask the same question of the same text and differ only in what they do
//! with the answer -- `oracle` counts it over the corpus, `debug_many` prints it
//! for the cards you name -- so the pipeline, the verdict and the split into
//! abilities live here rather than being copied into each.

/// How far one run of the pipeline got, in the terms the error lists use.
#[derive(Clone)]
pub enum Outcome {
    Parsed,
    /// The lexer matched nothing at this character, for this run of words.
    NoToken { at: usize, words: String },
    /// No rule covers the token at this character. `token` is the group name the
    /// error lists sort by.
    NoRule { at: usize, token: &'static str },
    /// A rule matched and its reduction returned `Err`, which fails the whole
    /// input rather than dropping that derivation.
    ReductionFailed { message: &'static str },
    /// Ambiguous completions, or a table the parser could not read.
    BadTable,
}

impl Outcome {
    /// Run preprocessed text through lex + parse.
    pub fn of_preprocessed(preprocessed: &str) -> Self {
        let tokens = match boseiju_lexer::lex(preprocessed) {
            Ok(tokens) => tokens,
            Err(boseiju_lexer::LexerError::NoTokenMatch { start, tokens, .. }) => {
                return Self::NoToken { at: start, words: tokens };
            }
        };
        Self::of_tokens(&tokens)
    }

    pub fn of_tokens(tokens: &[boseiju_lexer::Token]) -> Self {
        match boseiju_parser::parse_ability_tree(tokens) {
            Ok(_) => Self::Parsed,
            Err(boseiju_parser::ParserError::UnexpectedToken { found, .. }) => Self::NoRule {
                at: found.position,
                token: found.name,
            },
            Err(boseiju_parser::ParserError::FailedToApplyRule { merge_error, .. }) => {
                Self::ReductionFailed { message: merge_error }
            }
            Err(boseiju_parser::ParserError::InvalidEarleyTable) => Self::BadTable,
            Err(boseiju_parser::ParserError::AmbiguousCandidates) => Self::BadTable,
        }
    }

    pub fn parsed(&self) -> bool {
        matches!(self, Self::Parsed)
    }

    /// The group this failure counts towards, if it is one the error lists
    /// group by. `None` for a parse that succeeded or failed in a way that is
    /// about the rule set rather than about a missing construction.
    pub fn group(&self) -> Option<&'static str> {
        match self {
            Self::NoRule { token, .. } => Some(token),
            _ => None,
        }
    }

    /// A fixed-width left column, so a column of these reads as a column.
    pub fn render(&self) -> String {
        match self {
            Self::Parsed => "ok                        ".to_string(),
            Self::NoToken { at, words } => {
                let words: String = words.chars().take(24).collect();
                format!("lex   @{at:<4} {:<18}", format!("{words:?}"))
            }
            Self::NoRule { at, token } => format!("parse @{at:<4} {token:<18}"),
            Self::ReductionFailed { message } => format!("rule  {message:<24}"),
            Self::BadTable => "table                     ".to_string(),
        }
    }
}

/// The group name as the error lists print it and `--group` accepts it.
///
/// `ParserNode::name_from_id` returns a fully qualified type path for some
/// nodes, so a group can come out as
/// `boseiju_lexer::token::terminal::saga_chapter_number::SagaChapterNumber`.
/// Printed that way it buries the one word that matters and makes the group
/// impossible to type back in, so everything that prints or matches a group name
/// goes through here.
pub fn short_group_name(group: &str) -> &str {
    group.rsplit("::").next().unwrap_or(group)
}

/// One ability of a card: a line of its preprocessed Oracle text.
pub struct Ability {
    /// Character this ability starts at in the card's preprocessed text, so a
    /// position reported inside it can be related back to the whole card.
    pub offset: usize,
    pub text: String,
}

/// Split preprocessed Oracle text into abilities.
///
/// Magic separates a card's abilities by newlines, so this is a line split --
/// with one correction. A modal spell writes its modes on their own lines
/// ("choose one —", then a `•` line per mode) and they are all one ability, so a
/// line beginning with a bullet joins the line above instead of standing alone.
///
/// This is an approximation and the cases it gets wrong are known: a Saga's
/// chapters and a leveler's level blocks are also written across lines and are
/// counted here as separate abilities. It is deliberately approximate. The
/// number it feeds is a progress signal, never the gate's ratchet -- the same
/// standing `parse_frontier` has, and for the same reason. What it has to be is
/// monotonic (fixing a construction can only move it up) and much finer than the
/// card count, and both hold however the modal lines are grouped.
pub fn abilities(preprocessed: &str) -> Vec<Ability> {
    let mut abilities: Vec<Ability> = Vec::new();
    let mut offset = 0;

    for line in preprocessed.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            offset += line.chars().count() + 1;
            continue;
        }

        /* A mode belongs to the "choose one" that introduced it. */
        let is_mode = trimmed.starts_with('•');
        match abilities.last_mut() {
            Some(previous) if is_mode => {
                previous.text.push('\n');
                previous.text.push_str(line);
            }
            _ => abilities.push(Ability {
                offset,
                text: line.to_string(),
            }),
        }

        offset += line.chars().count() + 1;
    }

    abilities
}

/// The shape of a wording, as one number.
///
/// The node id a token reduces to is finer than the `Token` variant -- `Dot` and
/// `Comma` are both `Token::ControlFlow` and have different ids, which is why
/// the error lists' groups are named the way they are -- so a sequence of them
/// describes what an ability says, independent of which nouns and symbols it
/// says it about.
///
/// Two abilities with the same signature say the same thing about different
/// things, so a list of examples prints one of them rather than six: the six
/// shortest members of the `Comma` group were the Obelisk cycle saying "add
/// {g}, {w}, or {u}" six times over.
pub fn wording_signature(tokens: &[boseiju_lexer::Token]) -> u64 {
    use idris::Idris;
    use std::hash::Hash;
    use std::hash::Hasher;

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for token in tokens {
        boseiju_parser::ParserNode::from(token.clone()).id().hash(&mut hasher);
    }
    hasher.finish()
}
