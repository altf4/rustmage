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

/// Exercise the same decision on independent raw and indexed descendants. After
/// restoring the discarded branch, neither its parent nor the child may change.
pub(super) fn branch(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let legal = game.legal_actions();
    let at = legal
        .iter()
        .position(|a| a == &action)
        .unwrap_or_else(|| panic!("no {action:?} among {legal:?}"));
    let mut sibling = game.clone();
    sibling
        .apply_index(sibling.actor().unwrap(), sibling.revision(), at)
        .unwrap();
    assert_eq!(game.snapshot(), before);
    act(game, action);
    let after = game.snapshot();
    assert_eq!(sibling.snapshot(), after);
    sibling.restore(&before).unwrap();
    assert_eq!(sibling.snapshot(), before);
    assert_eq!(game.snapshot(), after);
}

pub(super) fn pick(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

pub(super) fn aim(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
