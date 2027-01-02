use rustmage as _;
use rustmage_core::engine::{Action, Game};

#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

mod ths_auras_bestow_cards;
mod ths_auras_combat_cards;
mod ths_auras_emissary_cards;
mod ths_auras_green_cards;
mod ths_auras_ordeal_cards;
mod ths_black_red_combat_cards;
mod ths_black_red_damage_cards;
mod ths_black_red_devotion_cards;
mod ths_black_red_monsters_cards;
mod ths_black_red_returns_cards;
mod ths_black_red_spells_cards;
mod ths_block_history_engine;
mod ths_choice_engine;
mod ths_combat_engine;
mod ths_damage_engine;
mod ths_delayed_returns_engine;
mod ths_divided_engine;
mod ths_exile_engine;
mod ths_fate_engine;
mod ths_funding_engine;
mod ths_grants_engine;
mod ths_green_gold_cards;
mod ths_green_gold_combat_cards;
mod ths_green_gold_devotion_cards;
mod ths_green_gold_exile_cards;
mod ths_green_gold_permanents_cards;
mod ths_lands_engine;
mod ths_layers_engine;
mod ths_ordeal_engine;
mod ths_reprint_combat;
mod ths_reprint_effects;
mod ths_reprint_interactions;
mod ths_reprint_searches;
mod ths_returns_engine;
mod ths_sacrifice_returns_engine;
mod ths_turns_engine;
mod ths_white_blue_combat_cards;
mod ths_white_blue_devotion_cards;
mod ths_white_blue_heroic_cards;
mod ths_white_blue_monsters_cards;
mod ths_white_blue_removal_cards;
mod ths_white_blue_stack_cards;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
