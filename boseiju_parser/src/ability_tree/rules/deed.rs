mod active_deeds;
mod passive_deeds;

mod active_shared_subject;
mod add_mana;
mod amass;
mod attach;
mod attack;
mod become_level;
mod becomes_blocked;
mod becomes_the_target;
mod blocks;
mod cast;
mod choose;
mod choose_new_targets;
mod choose_player;
mod copy;
mod counter;
mod create_token;
mod creature_keyword_action;
mod deal_damages;
mod destroy;
mod discard;
mod discover;
mod draw;
mod etb;
mod fixed_player_action;
mod gain_life;
mod get_counters;
mod investigate;
mod look_at;
mod lose_life;
mod ltb;
pub(crate) mod mana_cost_waiver;
mod mill;
mod move_card;
mod pay_counters;
mod pay_life;
mod pay_mana;
mod play;
mod put_counters;
mod recruit;
mod regenerate;
mod remove_counters;
mod reveal;
mod sacrifice;
mod scry;
mod search;
pub(crate) mod shared_subject;
mod shuffle;
mod standalone_keyword_action;
mod surveil;
mod tap;
mod turn_face_up;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* all active/passive deeds into generic active/passive deeds */
        active_deeds::rules().collect::<Vec<_>>(),
        passive_deeds::rules().collect::<Vec<_>>(),
        /* deeds constructions */
        add_mana::rules().collect::<Vec<_>>(),
        amass::rules().collect::<Vec<_>>(),
        attach::rules().collect::<Vec<_>>(),
        attack::rules().collect::<Vec<_>>(),
        become_level::rules().collect::<Vec<_>>(),
        becomes_blocked::rules().collect::<Vec<_>>(),
        becomes_the_target::rules().collect::<Vec<_>>(),
        blocks::rules().collect::<Vec<_>>(),
        cast::rules().collect::<Vec<_>>(),
        choose_new_targets::rules().collect::<Vec<_>>(),
        copy::rules().collect::<Vec<_>>(),
        counter::rules().collect::<Vec<_>>(),
        create_token::rules().collect::<Vec<_>>(),
        creature_keyword_action::rules().collect::<Vec<_>>(),
        deal_damages::rules().collect::<Vec<_>>(),
        destroy::rules().collect::<Vec<_>>(),
        discard::rules().collect::<Vec<_>>(),
        discover::rules().collect::<Vec<_>>(),
        draw::rules().collect::<Vec<_>>(),
        etb::rules().collect::<Vec<_>>(),
        fixed_player_action::rules().collect::<Vec<_>>(),
        gain_life::rules().collect::<Vec<_>>(),
        get_counters::rules().collect::<Vec<_>>(),
        investigate::rules().collect::<Vec<_>>(),
        look_at::rules().collect::<Vec<_>>(),
        lose_life::rules().collect::<Vec<_>>(),
        ltb::rules().collect::<Vec<_>>(),
        mana_cost_waiver::rules().collect::<Vec<_>>(),
        mill::rules().collect::<Vec<_>>(),
        move_card::rules().collect::<Vec<_>>(),
        pay_counters::rules().collect::<Vec<_>>(),
        pay_life::rules().collect::<Vec<_>>(),
        pay_mana::rules().collect::<Vec<_>>(),
        play::rules().collect::<Vec<_>>(),
        put_counters::rules().collect::<Vec<_>>(),
        choose::rules().collect::<Vec<_>>(),
        choose_player::rules().collect::<Vec<_>>(),
        recruit::rules().collect::<Vec<_>>(),
        regenerate::rules().collect::<Vec<_>>(),
        remove_counters::rules().collect::<Vec<_>>(),
        reveal::rules().collect::<Vec<_>>(),
        sacrifice::rules().collect::<Vec<_>>(),
        scry::rules().collect::<Vec<_>>(),
        search::rules().collect::<Vec<_>>(),
        shuffle::rules().collect::<Vec<_>>(),
        standalone_keyword_action::rules().collect::<Vec<_>>(),
        shared_subject::rules().collect::<Vec<_>>(),
        active_shared_subject::rules().collect::<Vec<_>>(),
        surveil::rules().collect::<Vec<_>>(),
        tap::rules().collect::<Vec<_>>(),
        turn_face_up::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
