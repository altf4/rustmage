//! Branch and target helpers shared by resolution-choice scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) const fn object(zone: TargetZone, kinds: u8, relation: i8) -> TargetRule {
    TargetRule::Object {
        zone,
        kinds,
        relation,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

pub(super) fn resolve(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

pub(super) use crate::iko::{aim, branch};

pub(super) fn pick(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}
