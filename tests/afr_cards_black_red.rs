use rustmage as _;
use rustmage_core::{
    cards::Card,
    engine::{Action, Error, Game, ObjectView, Observation, Player, Zone},
};

#[path = "afr_cards_black_red/black_payments.rs"]
mod black_payments;
#[path = "afr_cards_black_red/combat.rs"]
mod combat;
#[path = "afr_cards_black_red/costs.rs"]
mod costs;
#[path = "afr_cards_black_red/dice_and_tokens.rs"]
mod dice_and_tokens;
#[path = "afr_cards_black_red/dungeon_entries.rs"]
mod dungeon_entries;
#[path = "afr_cards_black_red/equipment.rs"]
mod equipment;
#[path = "afr_cards_black_red/levels.rs"]
mod levels;
#[path = "afr_cards_black_red/linked_zones.rs"]
mod linked_zones;
#[path = "afr_cards_black_red/modal_creatures.rs"]
mod modal_creatures;
#[path = "afr_cards_black_red/pack_combat.rs"]
mod pack_combat;
#[path = "afr_cards_black_red/planeswalkers.rs"]
mod planeswalkers;
#[path = "afr_cards_black_red/public_contract.rs"]
mod public_contract;
#[path = "afr_cards_black_red/red_spells.rs"]
mod red_spells;
#[path = "afr_cards_black_red/removal_and_timing.rs"]
mod removal_and_timing;
mod support;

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
