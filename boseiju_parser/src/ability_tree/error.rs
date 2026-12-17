use crate::ability_tree::ParserNode;
use idris::Idris;

/// Errors that can be thrown by the parser.
#[derive(Debug, Clone)]
pub enum ParserError {
    UnexpectedToken {
        found: FoundToken,
        expecting: Vec<PossibleExpectedToken>,
    },
    FailedToApplyRule {
        merge_error: &'static str,
        for_rule: crate::ability_tree::rules::ParserRuleDeclarationLocation,
    },
    InvalidEarleyTable,  /* Fixme: this shall never happen I think */
    AmbiguousCandidates, /* Fixme: is this ever appears, we have problems ? */
}

impl ParserError {
    pub(super) fn from_earley_table(table: &super::EarleyTable, tokens: &[boseiju_lexer::Token]) -> Self {
        #[cfg(feature = "spanned_tree")]
        use boseiju_span::Spanned;

        let error_row = table.table.iter().enumerate().rev().find(|(_, row)| !row.is_empty());
        let (stuck_index, last_non_empty_row) = match error_row {
            Some(error) => error,
            None => return Self::InvalidEarleyTable,
        };

        let stuck_on_token = match tokens.get(stuck_index) {
            Some(token) => FoundToken {
                name: ParserNode::name_from_id(ParserNode::from(token.clone()).id()),
                #[cfg(feature = "spanned_tree")]
                position: token.span().start,
                #[cfg(feature = "spanned_tree")]
                length: token.span().end - token.span().start,
            },
            None => FoundToken {
                name: "EOF",
                #[cfg(feature = "spanned_tree")]
                position: match tokens.last() {
                    Some(last) => last.span().end,
                    None => 0,
                },
                #[cfg(feature = "spanned_tree")]
                length: 0,
            },
        };

        /* Build a list of possible expected tokens (use a set to avoid repetitions) */
        let mut expecting = std::collections::HashMap::new();
        for (expecting_token, awaiting_items) in last_non_empty_row.uncompleted_items.iter() {
            for awaiting_item in awaiting_items {
                let entry = expecting.entry(awaiting_item.rule.merged).or_insert(PossibleExpectedToken {
                    for_node: awaiting_item.rule.merged,
                    expected: Vec::new(),
                });
                entry.expected.push(*expecting_token);
            }
        }

        Self::UnexpectedToken {
            found: stuck_on_token,
            expecting: expecting.into_values().collect(),
        }
    }
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedToken { found, expecting, .. } => {
                #[cfg(feature = "spanned_tree")]
                write!(
                    f,
                    "Unexpected token at position {}, length {}: \"{}\"",
                    found.position, found.length, found.name,
                )?;
                #[cfg(not(feature = "spanned_tree"))]
                write!(f, "Unexpected token: \"{}\"", found.name,)?;
                if !expecting.is_empty() {
                    write!(f, "\nExpecting one of:")?;
                    const MAX_SHOWN_EXPECTING: usize = 30;
                    for expecting in expecting.iter().take(MAX_SHOWN_EXPECTING) {
                        let node_name = <ParserNode as idris::Idris>::name_from_id(expecting.for_node);
                        write!(f, "\n - trying to create \"{node_name}\", requiring ")?;
                        for (i, for_node) in expecting.expected.iter().take(3).enumerate() {
                            let node_name = <ParserNode as idris::Idris>::name_from_id(*for_node);
                            if i == 0 {
                                write!(f, " \"{node_name}\"")?;
                            } else {
                                write!(f, ", \"{node_name}\"")?;
                            }
                        }
                        if expecting.expected.len() > 3 {
                            write!(f, " or {} others", expecting.expected.len() - 3)?;
                        }
                    }
                    if expecting.len() > MAX_SHOWN_EXPECTING {
                        write!(f, "\nAnd {} others", expecting.len() - MAX_SHOWN_EXPECTING)?;
                    }
                } else {
                    write!(f, "\nNo tokens were expected !")?;
                }
            }
            Self::FailedToApplyRule { merge_error, for_rule } => {
                write!(f, "Failed to use rule (declared at: {}): {}", for_rule, merge_error)?;
            }
            Self::InvalidEarleyTable => write!(f, "Empty Earley table !")?,
            Self::AmbiguousCandidates => write!(f, "Multiple candidates for rule completion !")?,
        }

        Ok(())
    }
}

impl std::error::Error for ParserError {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PossibleExpectedToken {
    pub for_node: usize,
    pub expected: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FoundToken {
    pub name: &'static str,
    #[cfg(feature = "spanned_tree")]
    pub position: usize,
    #[cfg(feature = "spanned_tree")]
    pub length: usize,
}
