use rustmage as _;

#[path = "m21_reprints/creatures.rs"]
mod creatures;
#[path = "m21_reprints/graveyard.rs"]
mod graveyard;
#[path = "m21_reprints/lands_and_artifacts.rs"]
mod lands_and_artifacts;
#[path = "m21_reprints/sorceries.rs"]
mod sorceries;
mod support;

use rustmage_core::{Counters, engine::*};
use support::act;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_activation(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
