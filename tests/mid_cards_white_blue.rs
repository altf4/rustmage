//! Rules exercised with Midnight Hunt's white and blue cards and their reverse faces.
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

fn attack(g: &mut Game, card: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
}

fn resolve_top(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn trigger_target(g: &mut Game, target: Target) {
    let choice = Action::ChooseTarget { target };
    for _ in 0..20 {
        if g.legal_actions().contains(&choice) {
            act(g, choice);
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("missing trigger target in {:?}", g.state.pending);
}

fn disturb(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceDisturb {
            object: g.object_ref(card),
            flash_surcharge: false,
        },
    );
    pay(g);
}

#[path = "mid_cards_white_blue/disturb.rs"]
mod disturb;

fn tokens(g: &Game, player: Player, kind: Card) -> Vec<CardId> {
    g.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.zone == Zone::Battlefield && o.controller == player && o.is_token() && o.card == kind
        })
        .map(|(i, _)| i as CardId)
        .collect()
}

#[path = "mid_cards_white_blue/commons.rs"]
mod commons;

#[path = "mid_cards_white_blue/rares.rs"]
mod rares;

#[path = "mid_cards_white_blue/attachments.rs"]
mod attachments;
#[path = "mid_cards_white_blue/coven.rs"]
mod coven;

#[path = "mid_cards_white_blue/daylight.rs"]
mod daylight;

#[path = "mid_cards_white_blue/library.rs"]
mod library;

#[path = "mid_cards_white_blue/craft.rs"]
mod craft;
