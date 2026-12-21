//! Shared play sequences for green and multicolored Eldraine scenarios.
pub(super) use crate::common::*;

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;
pub(super) const GREEN: Mana = [0, 0, 0, 0, 1, 0];
pub(super) const BLUE: Mana = [0, 1, 0, 0, 0, 0];

pub(super) fn food(g: &mut Game) -> CardId {
    spawn(g, P, Card::from_catalogue_id(5246), Zone::Battlefield)
}

pub(super) fn our_tokens(g: &Game, subtype: &str) -> Vec<CardId> {
    crate::common::tokens(g, P)
        .into_iter()
        .filter(|view| view.has_subtype(subtype))
        .map(|o| o.id)
        .collect()
}

pub(super) fn hand(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Hand)
}

pub(super) fn field(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}

pub(super) fn finish_turn(g: &mut Game) {
    let turn = g.state.turn;
    g.begin_step(Step::End);
    for _ in 0..12 {
        if g.state.turn != turn {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority);
        act(g, Action::Pass);
    }
    panic!("turn did not reach cleanup");
}

pub(super) fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

pub(super) fn payment(g: &mut Game, payment: Mana) {
    branch(g, Action::PayCosts { payment });
}

pub(super) fn offer(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    branch(g, Action::ChooseAdditionalCost { object });
}

pub(super) fn sacrifice(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    branch(g, Action::Sacrifice { object });
}

pub(super) fn paid(g: &mut Game, name: &str, cost: Mana) -> CardId {
    let card = hand(g, name);
    cast_exact(g, card, None, cost);
    card
}

pub(super) fn summon(g: &mut Game, name: &str) -> CardId {
    let card = hand(g, name);
    cast(g, card, None);
    settle(g);
    assert!(g.on_battlefield(card));
    card
}

pub(super) fn venture(g: &mut Game, name: &str, target: Option<Target>, cost: Mana) -> CardId {
    let card = hand(g, name);
    act(g, Action::AnnounceAdventure { card });
    if let Some(target) = target {
        aim(g, target);
    }
    payment(g, cost);
    card
}

pub(super) fn replay(g: &mut Game, card: CardId, cost: Mana) {
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    branch(g, Action::AnnounceExile { card });
    payment(g, cost);
    order(g);
    settle(g);
    assert!(g.on_battlefield(card));
}

pub(super) fn upkeep(g: &mut Game, active: Player) {
    g.state.active = active;
    g.state.priority = active;
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
}

pub(super) fn use_ability(g: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(g, activate(card, ability));
    if let Some(target) = target {
        aim(g, target);
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
