use crate::support::*;
use rustmage_core::{cards::*, engine::*};

mod classroom;
mod college_spells;
mod combat_and_graveyards;
mod green_interactions;
mod modal_exile;
mod modal_leaders;
mod modal_permanents;
mod red_payments;
mod searches_and_payments;

pub(super) fn identity(id: u16) -> Card {
    Card::from_catalogue_id(id)
}

pub(super) fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

pub(super) fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

pub(super) fn active_tokens(game: &Game, player: Player, card: Card) -> Vec<CardId> {
    game.observe(player)
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield && o.controller == player && o.is_token() && o.card == card
        })
        .map(|o| o.id)
        .collect()
}

pub(super) fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

pub(super) fn back(game: &mut Game, card: CardId, targets: &[Target]) {
    let expected = game.object_view(card).card.back_face().unwrap();
    act(game, Action::AnnounceBack { card });
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    finish_targets(game);
    pay(game);
    assert_eq!(
        game.state
            .stack
            .iter()
            .find(|item| item.kind == StackKind::Spell && item.source.is_some_and(|s| s.id == card))
            .unwrap()
            .source
            .unwrap()
            .card,
        expected
    );
}

fn choose_object(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

pub(super) fn pay_activation(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

pub(super) fn branch_choice(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let index = view
        .actions
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, view.revision, index).unwrap();
    let wire = serde_json::to_value(&view.actions[index]).unwrap();
    game.apply(actor, serde_json::from_value(wire).unwrap())
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(actor, view.revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

pub(super) fn until(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if goal(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::AssignDamage { .. }
            )
        });
    }
    panic!("decision not reached");
}
