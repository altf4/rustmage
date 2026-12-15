//! Ikoria hybrid spells, artifacts and lands.
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "support/iko.rs"]
mod iko;
#[path = "support/iko_mana.rs"]
mod iko_mana;
mod support;
use iko::branch;
use support::*;

#[path = "iko_cards_d/bonders.rs"]
mod bonders;
#[path = "iko_cards_d/companion_play.rs"]
mod companion_play;
#[path = "iko_cards_d/companions.rs"]
mod companions;
#[path = "iko_cards_d/mana.rs"]
mod mana;
#[path = "iko_cards_d/power.rs"]
mod power;
#[path = "iko_cards_d/tools.rs"]
mod tools;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn attack(g: &mut Game, card: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    resolve(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

fn cast_hybrid(g: &mut Game, id: CardId, colored: Mana, generic: u32) {
    let player = g.actor().unwrap();
    g.state.players[player.index()].mana = colored;
    g.state.players[player.index()].mana[5] += generic;
    act(g, Action::AnnounceCast { card: id });
    let cost = g
        .observe(player)
        .cost_choices
        .into_iter()
        .find(|option| option.cost.colored == colored && option.cost.generic == generic)
        .unwrap_or_else(|| {
            panic!(
                "missing payment for {:?} with {colored:?} + {generic}",
                g.object_view(id).card
            )
        });
    branch(g, Action::ChooseSpellCost { cost: cost.index });
    pay(g);
    assert_eq!(g.state.players[player.index()].mana, [0; 6]);
}

fn check_hybrid(name: &str, colors: [usize; 2], symbols: u32, generic: u32) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Hand);
    g.state.players[0].mana = [0; 6];
    g.state.players[0].mana[5] = symbols + generic;
    reject(&mut g, Action::AnnounceCast { card });
    for first in 0..=symbols {
        let mut child = g.clone();
        let mut colored = [0; 6];
        colored[colors[0]] = first;
        colored[colors[1]] = symbols - first;
        cast_hybrid(&mut child, card, colored, generic);
        assert_eq!(child.object_view(card).zone, Zone::Stack);
    }
}
