use crate::support::{act, cast, choose, pay, put, reject, scenario, settle};
use rustmage::{
    Action, Card, CardId, CounterKind, Game, Keywords, ObjectView, Player, Target, Zone,
};

mod cards_and_life;
mod choices;
mod combat;
mod graveyard_costs;
mod learning;
mod lessons;
mod mastery_and_copies;
mod modal_effects;
mod permissions;

fn visible(game: &Game, viewer: Player, card: CardId) -> ObjectView {
    game.observe(viewer)
        .objects
        .into_iter()
        .find(|view| view.id == card)
        .expect("card visible in this scenario")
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
        counter_payment: rustmage::Counters::default(),
    }
}

fn reach(game: &mut Game, expected: &Action) {
    for _ in 0..40 {
        if game.legal_actions().contains(expected) {
            return;
        }
        choose(game, |a| {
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
    panic!("missing {expected:?}");
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn finish_if_asked(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn resolve_triggers(game: &mut Game, viewer: Player) {
    for _ in 0..64 {
        let view = game.observe(viewer);
        if view.stack.is_empty() && view.decision == "priority" {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("trigger sequence did not return priority");
}

fn next_main(game: &mut Game, player: Player) {
    for _ in 0..80 {
        let observation = game.observe(player);
        if observation.active == player && observation.step == rustmage::Step::Main1 {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
                    | Action::AssignDamage { .. }
                    | Action::Discard { .. }
            )
        });
    }
    panic!("failed to reach the next main phase");
}
