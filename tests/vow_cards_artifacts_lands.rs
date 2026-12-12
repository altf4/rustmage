use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[path = "vow_cards_artifacts_lands/artifacts.rs"]
mod artifacts;
#[path = "vow_cards_artifacts_lands/creatures.rs"]
mod creatures;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn start(g: &mut Game, id: CardId, n: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: n,
            counter_payment: Counters::default(),
        },
    );
}
fn choose_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn cast_hand(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, None);
    id
}
fn tokens(g: &Game, p: Player, sub: &str) -> Vec<CardId> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.controller == p && o.zone == Zone::Battlefield && o.is_token() && o.has_subtype(sub)
        })
        .map(|o| o.id)
        .collect()
}
