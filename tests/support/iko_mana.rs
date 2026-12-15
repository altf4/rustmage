//! Check actual payment options on separate descendants of a single position.
use crate::iko::branch;
use rustmage_core::engine::{Action, CardId, Game};

fn tap_options(g: &Game, id: CardId) -> Vec<Action> {
    g.legal_actions()
        .into_iter()
        .filter(|a| {
            matches!(a, Action::ActivateMana { card, .. }
            | Action::TapGrantedMana { card, .. }
            | Action::TapMana { card } if *card == id)
        })
        .collect()
}

pub(crate) fn assert_colors(g: &mut Game, id: CardId, expected: &[usize]) {
    if g.object_view(id).tapped {
        assert!(tap_options(g, id).is_empty());
        assert!(!g.untap_active_player());
        assert!(!g.object_view(id).tapped);
    }
    let player = g.actor().unwrap().index();
    g.state.players[player].mana = [0; 6];
    let mut colors = Vec::new();
    for action in tap_options(g, id) {
        let mut child = g.clone();
        branch(&mut child, action);
        let mana = child.state.players[player].mana;
        let color = mana.iter().position(|&amount| amount == 1).unwrap();
        let mut exactly_one = [0; 6];
        exactly_one[color] = 1;
        assert_eq!(mana, exactly_one);
        assert!(child.object_view(id).tapped);
        assert!(tap_options(&child, id).is_empty());
        assert!(child.state.stack.is_empty());
        colors.push(color);
    }
    colors.sort_unstable();
    assert_eq!(colors, expected);
}
