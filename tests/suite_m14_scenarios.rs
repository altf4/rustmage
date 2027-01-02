use rustmage as _;
use rustmage_core::engine::{Action, Game};

#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

mod m14_black_red_reprint_black;
mod m14_black_red_reprint_red;
mod m14_casting_grants_engine;
mod m14_casting_hand_engine;
mod m14_casting_imprint_engine;
mod m14_casting_mill_engine;
mod m14_choices_attachment_engine;
mod m14_choices_color_engine;
mod m14_choices_engine;
mod m14_colorless_reprint_interactions;
mod m14_damage_engine;
mod m14_emblem_engine;
mod m14_grants_combat_engine;
mod m14_grants_mana_engine;
mod m14_grants_triggers_engine;
mod m14_green_reprint_creatures;
mod m14_green_reprint_lands;
mod m14_library_engine;
mod m14_named_costs_engine;
mod m14_white_blue_reprint_blue;
mod m14_white_blue_reprint_flying;
mod m14_white_blue_reprint_white;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
