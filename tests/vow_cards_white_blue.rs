//! White and blue Crimson Vow card scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target_card(g: &mut Game, card: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn begin_attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn cast_disturbed(g: &mut Game, card: CardId, target: Target) {
    act(
        g,
        Action::AnnounceDisturb {
            object: g.object_ref(card),
            flash_surcharge: false,
        },
    );
    act(g, Action::ChooseTarget { target });
    pay(g);
    settle(g);
}

fn choose_trigger_target(g: &mut Game, target: Target) {
    let wanted = Action::ChooseTarget { target };
    for _ in 0..20 {
        if g.legal_actions().contains(&wanted) {
            act(g, wanted);
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("missing trigger target in {:?}", g.state.pending);
}

#[path = "vow_cards_white_blue/spirits.rs"]
mod spirits;

#[path = "vow_cards_white_blue/table_effects.rs"]
mod table_effects;

#[path = "vow_cards_white_blue/transformation.rs"]
mod transformation;

#[path = "vow_cards_white_blue/white_permanents.rs"]
mod white_permanents;

#[path = "vow_cards_white_blue/spells.rs"]
mod spells;

#[path = "vow_cards_white_blue/double_faces.rs"]
mod double_faces;

#[path = "vow_cards_white_blue/blue.rs"]
mod blue;

#[path = "vow_cards_white_blue/other_white.rs"]
mod other_white;

#[path = "vow_cards_white_blue/final_faces.rs"]
mod final_faces;

#[path = "vow_cards_white_blue/kindred.rs"]
mod kindred;
