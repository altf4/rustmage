//! Green and multicolored Ikoria scenarios using the shared legal-action fixtures.
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

#[path = "iko_cards_c/cycling.rs"]
mod cycling;
#[path = "iko_cards_c/green.rs"]
mod green;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn aim(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let legal = g.legal_actions();
    let at = legal
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} in {legal:?}"));
    let mut other = g.clone();
    other
        .apply_index(other.actor().unwrap(), other.revision(), at)
        .unwrap();
    assert_eq!(g.snapshot(), before);
    act(g, action);
    let after = g.snapshot();
    assert_eq!(other.snapshot(), after);
    other.restore(&before).unwrap();
    assert_eq!(other.snapshot(), before);
    assert_eq!(g.snapshot(), after);
}

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
