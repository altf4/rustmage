//! Shared paid actions and combat steps for Eldraine scenarios.
pub(super) use crate::eld::{aim, branch};
pub(super) use crate::support::*;
pub(super) use Player::{P0, P1};
pub(super) use rustmage_core::{cards::*, engine::*};

pub(super) fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn life(g: &Game) -> [i128; 2] {
    [g.state.players[0].life, g.state.players[1].life]
}

pub(super) fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    branch(g, Action::FinishAttackers);
}

pub(super) fn unblocked(g: &mut Game) {
    pass_pair(g);
    act(g, Action::FinishBlockers);
    pass_pair(g);
}

pub(super) fn order(g: &mut Game) {
    for _ in 0..12 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("trigger ordering exceeded the fixture budget");
}

pub(super) fn tokens(g: &Game, seat: Player) -> Vec<ObjectView> {
    g.observe(seat)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token() && o.controller == seat)
        .collect()
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn select(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    branch(g, Action::ChooseEffectObject { object });
}

pub(super) fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

pub(super) fn additional(g: &mut Game, cards: &[CardId]) {
    for &id in cards {
        let object = g.object_ref(id);
        branch(g, Action::ChooseAdditionalCost { object });
    }
    if g.state.announcing.is_some() {
        pay(g);
    }
}

pub(super) fn adventure(g: &mut Game, card: CardId, target: Option<Target>) {
    branch(g, Action::AnnounceAdventure { card });
    if let Some(target) = target {
        aim(g, target);
    }
    pay(g);
}

pub(super) fn recast(g: &mut Game, card: CardId) {
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    branch(g, Action::AnnounceExile { card });
    pay(g);
    settle(g);
    assert!(g.on_battlefield(card));
}

pub(super) fn cast_exact(g: &mut Game, card: CardId, target: Option<Target>, payment: Mana) {
    act(g, Action::AnnounceCast { card });
    if let Some(target) = target {
        aim(g, target);
    }
    branch(g, Action::PayCosts { payment });
}
