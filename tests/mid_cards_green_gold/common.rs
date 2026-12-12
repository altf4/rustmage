use crate::support::*;
use rustmage_core::{cards::*, engine::*};

pub(super) fn cast_card(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let p = g.state.priority;
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, target);
    id
}
pub(super) fn enter(g: &mut Game, name: &str) -> CardId {
    let id = cast_card(g, name, None);
    finish(g);
    id
}
pub(super) fn finish(g: &mut Game) {
    for _ in 0..96 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending_triggers.is_empty()
        {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::FinishStackTargets
            )
        });
    }
    panic!("scenario did not reach priority with an empty stack")
}
pub(super) fn activate(g: &mut Game, id: CardId, slot: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: slot,
            counter_payment: Counters::default(),
        },
    );
    if g.state.announcing.is_some() {
        pay(g);
    }
}
pub(super) fn tokens(g: &Game, p: Player, sub: &str) -> Vec<CardId> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.is_token() && o.zone == Zone::Battlefield && o.controller == p && o.has_subtype(sub)
        })
        .map(|o| o.id)
        .collect()
}
pub(super) fn resolve_one(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
pub(super) fn step(g: &mut Game, s: Step) {
    g.begin_step(s);
    g.prepare_triggers();
}
pub(super) fn attackers(g: &mut Game, cards: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in cards {
        g.state.objects[card as usize].summoning_sick = false;
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
pub(super) fn select(g: &mut Game, wanted: Action) {
    for _ in 0..32 {
        if g.legal_actions().contains(&wanted) {
            act(g, wanted);
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::FinishStackTargets
            )
        });
    }
    panic!("missing choice {wanted:?} at {:?}", g.state.pending);
}
pub(super) fn if_legal(g: &mut Game, a: Action) {
    if g.legal_actions().contains(&a) {
        act(g, a);
    }
}
pub(super) fn ability_on(g: &mut Game, id: CardId, i: u16, targets: &[CardId]) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: i,
            counter_payment: Counters::default(),
        },
    );
    for &id in targets {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if_legal(g, Action::FinishTargets);
    if g.state.announcing.is_some() {
        pay(g);
    }
}

pub(super) fn flashback(g: &mut Game, card: CardId, targets: &[CardId], payment: Mana) {
    act(g, Action::AnnounceFlashback { card });
    for &card in targets {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if_legal(g, Action::FinishTargets);
    act(g, Action::PayCosts { payment });
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Flashback
    );
}
