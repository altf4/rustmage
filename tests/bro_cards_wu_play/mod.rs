//! Shared action helpers for the named BRO scenarios.
#![allow(dead_code)]
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
pub fn spell(g: &mut Game, p: Player, name: &str, t: Option<Target>) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, t);
    id
}
pub fn pause(g: &mut Game, pred: impl Fn(&Action) -> bool) {
    for _ in 0..80 {
        let a = g.legal_actions();
        if a.iter().any(&pred) {
            return;
        }
        if g.state.pending == Pending::Priority && !g.state.stack.is_empty() {
            act(g, Action::Pass);
        } else if let Some(o) = a
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
        {
            act(g, o);
        } else {
            panic!("expected decision, got {:?}", g.state.pending);
        }
    }
    panic!("never reached expected decision");
}
pub fn finish(g: &mut Game) {
    for _ in 0..100 {
        if g.outcome().is_some()
            || g.state.pending == Pending::Priority
                && g.state.stack.is_empty()
                && g.state.resolving.is_none()
        {
            return;
        }
        if g.state.pending == Pending::Priority {
            act(g, Action::Pass);
            continue;
        }
        let options = g.legal_actions();
        let choice = options
            .iter()
            .find(|a| {
                matches!(
                    a,
                    Action::PutTrigger { .. }
                        | Action::ArrangeLibrary {
                            destination: LibraryDestination::Top,
                            ..
                        }
                        | Action::FinishLibrarySelection
                        | Action::FinishEffectChoice
                        | Action::FinishSearch
                        | Action::FinishTargets
                )
            })
            .or_else(|| options.first())
            .unwrap();
        act(g, choice.clone());
    }
    panic!("unresolved {:?}", g.state.pending);
}
pub fn can(g: &Game, id: CardId, a: u16) -> bool {
    g.legal_actions().contains(&activation(id, a))
}
pub fn activation(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}
pub fn finish_payment(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
pub fn activate(g: &mut Game, id: CardId, a: u16, target: Option<Target>) {
    act(g, activation(id, a));
    if let Some(target) = target {
        act(g, Action::ChooseTarget { target });
    }
    finish_payment(g);
}
pub fn mode(g: &mut Game, p: Player, name: &str, m: u16, targets: &[Target]) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    act(g, Action::AnnounceCast { card: id });
    act(g, Action::ChooseMode { mode: m });
    for &target in targets {
        act(g, Action::ChooseTarget { target });
    }
    finish_payment(g);
    id
}
pub fn attack(g: &mut Game, id: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: id });
    act(g, Action::FinishAttackers);
}
pub fn upkeep(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}
pub fn choose_card(g: &mut Game, id: CardId) {
    let o = g.object_ref(id);
    act(g, Action::ChooseEffectObject { object: o });
}
pub fn additional(g: &mut Game, id: CardId) {
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        let clause = g
            .observe(g.actor().unwrap())
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|s| s.clause == CastCostClause::Additional && !s.paid)
            .unwrap();
        act(
            g,
            Action::ChooseCastCost {
                clause: clause as u16,
            },
        );
    }
    let object = g.object_ref(id);
    act(g, Action::ChooseAdditionalCost { object });
}
pub fn tokens(g: &Game, id: u16) -> Vec<CardId> {
    g.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.zone == Zone::Battlefield && o.is_token() && o.card == Card::from_catalogue_id(id)
        })
        .map(|(i, _)| i as CardId)
        .collect()
}
pub fn replenish(g: &mut Game, p: Player) {
    g.state.players[p.index()].mana = [8; 6];
}
