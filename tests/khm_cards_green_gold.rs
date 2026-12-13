use rustmage as _;

mod support;
use rustmage_core::{cards::*, engine::*};
use support::*;

mod green_basics;

fn passes(g: &mut Game) {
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
fn choose_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let source = put(g, p, name, Zone::Hand);
    cast(g, source, None);
    passes(g);
    source
}
fn creature_tokens(g: &Game, p: Player, definition: u16) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card == Card::from_catalogue_id(definition)
        })
        .collect()
}
