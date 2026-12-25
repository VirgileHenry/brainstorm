mod created_token_kind;
mod custom_tokens;
mod token_type_line;

/* `known_tokens.rs` is a dead stub: it never compiled (it calls a
 * `ability::common::treasure_token_ability` that does not exist) and it only ever covered
 * the treasure token. `created_token_kind.rs` covers every predefined token instead, so
 * the stub is superseded and deliberately left unregistered. */

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        created_token_kind::rules().collect::<Vec<_>>(),
        custom_tokens::rules().collect::<Vec<_>>(),
        token_type_line::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
