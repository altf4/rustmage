use crate::support::{act, choose, pay};
use rustmage_core::{cards::*, engine::*};

mod combat_and_copies;
mod commands;
mod dragons_and_offers;
mod graveyard;
mod ordinary_spells;
mod payments_tokens;
mod permanent_triggers;
mod private_choices;

fn begin_cast(g: &mut Game, card: CardId, mode: Option<u16>, x: Option<u32>, targets: &[Target]) {
    act(g, Action::AnnounceCast { card });
    let mut targets = targets.iter();
    for _ in 0..16 {
        match g.state.pending {
            Pending::Modes { .. } => act(
                g,
                Action::ChooseMode {
                    mode: mode.expect("expected mode"),
                },
            ),
            Pending::X { .. } => act(
                g,
                Action::ChooseX {
                    value: x.expect("expected X"),
                },
            ),
            Pending::SpellCost { .. } => choose(g, |a| matches!(a, Action::ChooseSpellCost { .. })),
            Pending::Targets { .. } => {
                if let Some(&target) = targets.next() {
                    act(g, Action::ChooseTarget { target });
                } else {
                    act(g, Action::FinishTargets);
                }
            }
            Pending::PayCosts { .. } => {
                assert!(targets.next().is_none());
                pay(g);
                return;
            }
            _ => panic!("unexpected cast decision {:?}", g.state.pending),
        }
    }
    panic!("uncommitted cast");
}
fn resolve_top(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn finish(g: &mut Game) {
    for _ in 0..72 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseEntryTimestamp { .. }
            )
        });
    }
    panic!("unresolved batch");
}
fn factory(g: &Game, p: Player, id: u16) -> Vec<ObjectView> {
    let expected = Card::from_catalogue_id(id);
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield && o.controller == p && o.is_token() && o.card == expected
        })
        .collect()
}
fn checked(g: &mut Game, a: Action) {
    let actor = g.actor().unwrap();
    let view = g.observe(actor);
    let index = view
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
    let mut indexed = g.clone();
    indexed.apply_index(actor, view.revision, index).unwrap();
    act(g, a);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&saved).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(indexed.snapshot(), g.snapshot());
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
                    | Action::PutTrigger { .. }
                    | Action::ChooseEntryTimestamp { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("decision not reached at {:?}", g.state.pending);
}
fn next_main(g: &mut Game) {
    let turn = g.state.turn;
    reach(g, |g| {
        g.state.turn > turn && g.state.step == Step::Main1 && g.state.pending == Pending::Priority
    });
}
fn priority(g: &mut Game, p: Player) {
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(p));
}
fn ability(card: CardId, slot: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability: slot,
        counter_payment: Counters::default(),
    }
}
