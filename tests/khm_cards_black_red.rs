use rustmage as _;

mod support;

#[path = "khm_cards_black_red/boast.rs"]
mod boast;

use rustmage_core::{cards::*, engine::*};
use support::*;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_if_offered(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(game, activation(card, ability));
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    finish_targets(game);
    pay_if_offered(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn declare(game: &mut Game, card: CardId) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    let player = game.state.active;
    game.state.players[player.index()].mana = [8; 6];
}

fn resolution_object(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    choose(
        game,
        |a| matches!(a, Action::ChooseEffectObject { object: picked } | Action::Sacrifice { object: picked } if *picked == object),
    );
}

fn additional(game: &mut Game, id: CardId) {
    let reference = game.object_ref(id);
    choose(game, |a| {
        matches!(a, Action::ChooseAdditionalCost { object } if *object == reference)
            || matches!(a, Action::Discard { card } if *card == id)
    });
}

fn factory_tokens(game: &Game, player: Player, factory: u16) -> Vec<CardId> {
    game.observe(player)
        .objects
        .iter()
        .filter(|view| {
            view.zone == Zone::Battlefield
                && view.controller == player
                && view.is_token()
                && view.card == Card::from_catalogue_id(factory)
        })
        .map(|view| view.id)
        .collect()
}

fn branch(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let observed = game.observe(actor);
    let index = observed.actions.iter().position(|a| *a == action).unwrap();
    let checkpoint = game.snapshot();
    let mut other = game.clone();
    other.apply_index(actor, observed.revision, index).unwrap();
    act(game, action.clone());
    assert_eq!(other.snapshot(), game.snapshot());
    other.restore(&checkpoint).unwrap();
    act(&mut other, action);
    assert_eq!(other.snapshot(), game.snapshot());
}
