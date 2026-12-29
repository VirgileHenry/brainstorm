mod characteristic_defining;
mod creature_get_p_t;
mod creature_has_base_p_t;
mod creature_get_p_t_and_has_ab;
mod creature_has_ab;
mod object_loses_ab;
mod object_mod_clauses;
mod object_set_card_type;
mod object_set_chosen_characteristic;
mod object_set_colors;
mod object_set_creature_type;
mod object_set_land_type;
mod object_set_supertype;
mod object_set_type_line;

/// The four verbs and the one contraction Oracle text uses to set a characteristic of an object:
/// its colors, its land types, or the characteristic an earlier ability chose.
///
/// A singular subject takes "is" or "becomes", a plural one "are" or "become". `Be` and `Become`
/// are different tokens, so the pair cannot be collapsed into a tense, and all five take the same
/// subject and the same complement.
///
/// The fifth is the contraction: "it's a 4/4 black Zombie" says exactly what "it is a 4/4 black
/// Zombie" says, and the lexer cannot tell the contracted "is" from the possessive, so both lex as
/// [`boseiju_lexer::intermediate::AmbiguousToken::ApostropheS`] and the grammar is where they are
/// told apart -- here, by the complement that follows. Every rule generated over this list
/// therefore matches the verb slot with a bare `_`: the rule's own id pins which of the five it was
/// built for, so the reduction has nothing left to discriminate.
fn characteristic_setting_verbs() -> [boseiju_lexer::Token; 5] {
    let contraction = boseiju_lexer::Token::AmbiguousToken(boseiju_lexer::intermediate::AmbiguousToken::ApostropheS {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    });

    let verbs = [
        (
            boseiju_lexer::intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
        ),
        (
            boseiju_lexer::intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::BaseForm,
        ),
        (
            boseiju_lexer::intermediate::EnglishVerb::Become {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
        ),
        (
            boseiju_lexer::intermediate::EnglishVerb::Become {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            boseiju_lexer::Tense::BaseForm,
        ),
    ]
    .map(|(token, tense)| boseiju_lexer::Token::EnglishVerb(boseiju_lexer::intermediate::TensedEnglishVerb { token, tense }));

    let [is, are, becomes, become_] = verbs;
    [is, are, becomes, become_, contraction]
}

/// Collects the abilities an object is given by one clause into one ability tree.
///
/// "has flying and vigilance" grants both abilities as a single effect, so the
/// whole list goes into one `GainAbility` modification rather than one per
/// ability. Shared by the rules that end in an ability list.
fn gained_ability_tree(abilities: &[&boseiju_tree::ability_tree::ability::Ability]) -> boseiju_tree::AbilityTree {
    boseiju_tree::AbilityTree {
        abilities: abilities.iter().map(|ability| (*ability).clone()).collect(),
        #[cfg(feature = "spanned_tree")]
        span: {
            use boseiju_span::Spanned;

            abilities
                .iter()
                .map(|ability| ability.span())
                .reduce(|span, next| span.merge(&next))
                .unwrap_or_default()
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        characteristic_defining::rules().collect::<Vec<_>>(),
        creature_get_p_t::rules().collect::<Vec<_>>(),
        creature_get_p_t_and_has_ab::rules().collect::<Vec<_>>(),
        creature_has_base_p_t::rules().collect::<Vec<_>>(),
        creature_has_ab::rules().collect::<Vec<_>>(),
        object_loses_ab::rules().collect::<Vec<_>>(),
        object_mod_clauses::rules().collect::<Vec<_>>(),
        object_set_card_type::rules().collect::<Vec<_>>(),
        object_set_chosen_characteristic::rules().collect::<Vec<_>>(),
        object_set_colors::rules().collect::<Vec<_>>(),
        object_set_creature_type::rules().collect::<Vec<_>>(),
        object_set_land_type::rules().collect::<Vec<_>>(),
        object_set_supertype::rules().collect::<Vec<_>>(),
        object_set_type_line::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
