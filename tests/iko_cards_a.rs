use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

#[path = "iko_cards_a/bodies.rs"]
mod bodies;
mod support;

fn card(g: &mut Game, p: Player, name: &str, zone: Zone) -> CardId {
    let def = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
    spawn(g, p, def, zone)
}

fn hand(g: &mut Game, p: Player, name: &str) -> CardId {
    card(g, p, name, Zone::Hand)
}

fn field(g: &mut Game, p: Player, name: &str) -> CardId {
    card(g, p, name, Zone::Battlefield)
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn complete(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn deploy(g: &mut Game, name: &str, payment: Mana) -> CardId {
    let p = g.actor().unwrap();
    let id = hand(g, p, name);
    g.state.players[p.index()].mana = payment;
    cast(g, id, None);
    assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Battlefield, "{name}");
    id
}

fn declare(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn advance(g: &mut Game, reached: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if reached(g) {
            return;
        }
        if g.state.pending == Pending::Damage {
            let range = g.damage_assignment_range().unwrap();
            act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                )
            });
        }
    }
    panic!("did not reach expected step from {:?}", g.state.step);
}

fn next_main(g: &mut Game) {
    let next = g.state.active.other();
    advance(g, |game| {
        game.state.active == next && game.state.step == Step::Main1
    });
}
