use rustmage as _;
use rustmage_core::{
    cards::Counters,
    engine::{Action, CardId, Game, Target},
};

#[path = "support/otj_e_l.rs"]
mod flows;
#[path = "support/iko.rs"]
mod forks;
mod support;

mod m14_black_red_apostles_cards;
mod m14_black_red_auras_cards;
mod m14_black_red_choices_cards;
mod m14_black_red_combat_cards;
mod m14_black_red_copies_cards;
mod m14_black_red_damage_cards;
mod m14_black_red_entrants_cards;
mod m14_black_red_reprint_black;
mod m14_black_red_reprint_red;
mod m14_black_red_returns_cards;
mod m14_casting_grants_engine;
mod m14_casting_hand_engine;
mod m14_casting_imprint_engine;
mod m14_casting_mill_engine;
mod m14_choices_attachment_engine;
mod m14_choices_color_engine;
mod m14_choices_engine;
mod m14_colorless_board_cards;
mod m14_colorless_exchange_cards;
mod m14_colorless_reprint_interactions;
mod m14_colorless_utility_cards;
mod m14_damage_engine;
mod m14_emblem_engine;
mod m14_grants_combat_engine;
mod m14_grants_mana_engine;
mod m14_grants_triggers_engine;
mod m14_green_combat_cards;
mod m14_green_growth_cards;
mod m14_green_library_cards;
mod m14_green_reprint_creatures;
mod m14_green_reprint_lands;
mod m14_library_engine;
mod m14_named_costs_engine;
mod m14_white_blue_auras_cards;
mod m14_white_blue_combat_cards;
mod m14_white_blue_exile_cards;
mod m14_white_blue_imprint_cards;
mod m14_white_blue_library_cards;
mod m14_white_blue_magic_cards;
mod m14_white_blue_reprint_blue;
mod m14_white_blue_reprint_flying;
mod m14_white_blue_reprint_white;
mod m14_white_blue_tokens_cards;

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

fn pay_with(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    forks::branch(game, Action::ChooseAdditionalCost { object });
    support::pay(game);
}
