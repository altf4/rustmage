use rustmage as _;
use rustmage_core::cards::Counters;
use rustmage_core::engine::{Action, CardId, Game, Target};

mod dgm_casts_engine;
mod dgm_combat_engine;
mod dgm_copies_engine;
mod dgm_creatures_engine;
mod dgm_draw_engine;
mod dgm_draw_engine_regression;
mod dgm_events_engine;
mod dgm_events_engine_regression;
mod dgm_first_choices_cards;
mod dgm_first_combat_cards;
mod dgm_first_control_cards;
mod dgm_first_creatures_cards;
mod dgm_first_spells_cards;
mod dgm_first_tokens_cards;
mod dgm_fuse_engine;
mod dgm_graveyard_engine;
mod dgm_graveyard_engine_regression;
mod dgm_groups_engine;
mod dgm_library_engine;
mod dgm_library_engine_miracle;
mod dgm_library_engine_moves;
mod dgm_links_engine;
mod dgm_mono_black_cards;
mod dgm_mono_blue_cards;
mod dgm_mono_combat_cards;
mod dgm_mono_exchange_cards;
mod dgm_mono_guilds_cards;
mod dgm_mono_white_cards;
mod dgm_names_engine;
mod dgm_random_engine;
mod dgm_reprint_early;
mod dgm_reprint_gold;
mod dgm_reprint_lands;
mod dgm_sacrifice_engine;
mod dgm_second_activations_cards;
mod dgm_second_combat_cards;
mod dgm_second_graveyard_cards;
mod dgm_second_library_cards;
mod dgm_split_effects_cards;
mod dgm_split_sequence_cards;
mod dgm_split_targets_cards;
mod dgm_text_engine;
mod dgm_turn_engine;
mod dgm_words_cast_engine;
mod dgm_words_event_engine;
mod dgm_words_live_engine;
mod dgm_words_retained;
mod dgm_words_review;
#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

fn passes(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}

fn pay_if_pending(game: &mut Game) {
    if matches!(
        game.state.pending,
        rustmage_core::engine::Pending::PayCosts { .. }
    ) {
        support::pay(game);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target_card(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
