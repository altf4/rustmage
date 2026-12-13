use crate::support::{act, cast, choose, pay, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};
mod artifacts;
mod lands;
mod multicolor;

fn checked(g: &mut Game, a: Action) {
    let p = g.actor().unwrap();
    let view = g.observe(p);
    let i = view
        .actions
        .iter()
        .position(|v| v == &a)
        .unwrap_or_else(|| {
            panic!(
                "missing {a:?} at {:?}, available {:?}",
                g.state.pending, view.actions
            )
        });
    let saved = g.snapshot();
    let mut branch = g.clone();
    branch.apply_index(p, view.revision, i).unwrap();
    act(g, a);
    assert_eq!(branch.snapshot(), g.snapshot());
    branch.restore(&saved).unwrap();
    branch.apply_index(p, branch.revision(), i).unwrap();
    assert_eq!(branch.snapshot(), g.snapshot());
}
fn reach(g: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..100 {
        if stop(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
                    | Action::PutTrigger { .. }
                    | Action::ChooseEntryTimestamp { .. }
            )
        });
    }
    panic!("decision not reached at {:?}", g.state.pending);
}
fn finish(g: &mut Game) {
    reach(g, |g| {
        g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending == Pending::Priority
    });
}
fn next_main(g: &mut Game) {
    let turn = g.state.turn;
    reach(g, |g| {
        g.state.turn > turn && g.state.step == Step::Main1 && g.state.pending == Pending::Priority
    });
}
fn ability(card: CardId, slot: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability: slot,
        counter_payment: Counters::default(),
    }
}
fn mana(card: CardId, slot: u16, color: usize, payment: Mana) -> Action {
    let mut production = [0; 6];
    production[color] = 1;
    Action::ActivateMana {
        card,
        ability: slot,
        counter_payment: Counters::default(),
        production,
        payment,
    }
}
fn target(g: &mut Game, t: Target) {
    checked(g, Action::ChooseTarget { target: t });
}
fn activate(g: &mut Game, id: CardId, slot: u16, t: Option<Target>) {
    act(g, ability(id, slot));
    if let Some(targeted) = t {
        target(g, targeted);
    }
    pay(g);
}
fn play(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    checked(g, Action::PlayLand { card: id });
    id
}
fn attack(g: &mut Game, ids: &[CardId]) {
    reach(g, |g| g.state.pending == Pending::Attackers);
    for &card in ids {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
