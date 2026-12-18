//! Raw and indexed action parity checks shared by the Ikoria and Theros suites.
use crate::support::*;
use rustmage_core::engine::*;

/// Exercise the same decision on independent raw and indexed descendants. After
/// restoring the discarded branch, neither its parent nor the child may change.
pub(crate) fn branch(game: &mut Game, action: Action) {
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

pub(crate) fn aim(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
