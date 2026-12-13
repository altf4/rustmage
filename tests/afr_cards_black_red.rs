use crate::support;
use rustmage_core::{
    cards::Card,
    engine::{Action, Error, Game, ObjectView, Observation, Player, Zone},
};

mod black_payments;
mod combat;
mod costs;
mod dice_and_tokens;
mod dungeon_entries;
mod equipment;
mod levels;
mod linked_zones;
mod modal_creatures;
mod pack_combat;
mod planeswalkers;
mod public_contract;
mod red_spells;
mod removal_and_timing;

fn tokens(view: &Observation, player: Player, identity: Card) -> Vec<&ObjectView> {
    view.objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == player
                && o.card == identity
                && o.token.is_some()
        })
        .collect()
}

fn replay_observed_choice(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let decision = game.observe(actor);
    let index = decision.actions.iter().position(|a| *a == action).unwrap();
    let wire = serde_json::to_value(&decision.actions[index]).unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(actor, decision.revision, index)
        .unwrap();
    game.apply(actor, serde_json::from_value(wire).unwrap())
        .unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(actor, decision.revision, index),
        Err(Error::StaleRevision)
    );
    indexed.apply(actor, action).unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn pass_pair(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}

fn order_triggers(game: &mut Game) {
    for _ in 0..12 {
        let actions = game.observe(game.actor().unwrap()).actions;
        let Some(action) = actions
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
        else {
            return;
        };
        support::act(game, action);
    }
    panic!("trigger ordering did not finish");
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        support::act(game, Action::FinishTargets);
    }
}

fn pay_if_offered(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        support::pay(game);
    }
}
