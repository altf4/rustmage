use rustmage::{Action, CardId, Counters, Game, ObjectView, Player, Target};

mod support;

#[path = "afr_cards_white_blue/artifacts.rs"]
mod artifacts;
#[path = "afr_cards_white_blue/combat.rs"]
mod combat;
#[path = "afr_cards_white_blue/dice.rs"]
mod dice;
#[path = "afr_cards_white_blue/dungeons.rs"]
mod dungeons;
#[path = "afr_cards_white_blue/forms.rs"]
mod forms;
#[path = "afr_cards_white_blue/libraries.rs"]
mod libraries;
#[path = "afr_cards_white_blue/modes.rs"]
mod modes;
#[path = "afr_cards_white_blue/payments.rs"]
mod payments;
#[path = "afr_cards_white_blue/resolution.rs"]
mod resolution;
#[path = "afr_cards_white_blue/walkers.rs"]
mod walkers;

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

fn advance_to(game: &mut Game, action: &Action) {
    for _ in 0..80 {
        if game.legal_actions().contains(action) {
            return;
        }
        support::choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("no opportunity for {action:?}");
}

fn equip(game: &mut Game, equipment: CardId, creature: CardId) {
    support::act(game, activate(equipment, 0));
    support::act(game, target(creature));
    finish_announcement(game);
    support::settle(game);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    advance_to(game, &Action::Attack { card: attackers[0] });
    for &card in attackers {
        support::act(game, Action::Attack { card });
    }
    support::act(game, Action::FinishAttackers);
}

fn next_main(game: &mut Game, player: Player) {
    for _ in 0..80 {
        let view = game.observe(player);
        if view.active == player && view.step == rustmage::Step::Main1 {
            return;
        }
        support::choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
                    | Action::PutTrigger { .. }
                    | Action::Discard { .. }
            )
        });
    }
    panic!("failed to reach the next main phase");
}
