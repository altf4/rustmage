use super::interoperability::{apply_observed, continue_decision, take};
use crate::support::spawn;
use rustmage_core::{cards::*, engine::*};

pub(super) fn staged(g: &mut Game, owner: Player, id: u16, zone: Zone) -> CardId {
    spawn(g, owner, Card::from_catalogue_id(id), zone)
}

pub(super) fn reach(g: &mut Game, accepts: impl Fn(&Observation) -> bool) -> Observation {
    for _ in 0..64 {
        let view = g.observe(g.actor().expect("game ended before the requested decision"));
        if accepts(&view) {
            return view;
        }
        // Move through an empty combat without declaring an optional attack or block.
        if let Some(index) = view
            .actions
            .iter()
            .position(|action| matches!(action, Action::FinishAttackers | Action::FinishBlockers))
        {
            apply_observed(g, &view, index);
        } else {
            continue_decision(g, &view);
        }
    }
    panic!("requested public decision was never reached");
}

pub(super) fn reach_action(g: &mut Game, action: Action) {
    reach(g, |view| view.actions.contains(&action));
}

pub(super) fn pass_pair(g: &mut Game) {
    take(g, Action::Pass);
    take(g, Action::Pass);
}

pub(super) fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

pub(super) fn pay(g: &mut Game) {
    let view = g.observe(g.actor().unwrap());
    let index = view
        .actions
        .iter()
        .position(|a| matches!(a, Action::PayCosts { .. }))
        .unwrap_or_else(|| panic!("no payment at {}", view.decision));
    apply_observed(g, &view, index);
}

pub(super) fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

pub(super) fn attackers(g: &mut Game, cards: &[CardId]) {
    let first = *cards.first().unwrap();
    reach_action(g, Action::Attack { card: first });
    for &card in cards {
        take(g, Action::Attack { card });
    }
    take(g, Action::FinishAttackers);
}

pub(super) fn tokens(g: &Game, owner: Player, id: u16) -> Vec<CardId> {
    g.observe(owner)
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.is_token()
                && o.controller == owner
                && o.card == Card::from_catalogue_id(id)
        })
        .map(|o| o.id)
        .collect()
}
