use rustmage::{Action, CardId, Counters, Game, ObjectView, Player, Target};

mod support;

#[path = "afr_cards_white_blue/payments.rs"]
mod payments;

fn visible(game: &Game, player: Player, id: CardId) -> ObjectView {
    game.observe(player)
        .objects
        .into_iter()
        .find(|row| row.id == id)
        .expect("visible scenario object")
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_announcement(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        support::act(game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        support::pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}
