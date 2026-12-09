//! The actual Aura's targeting, additive Toxic and death receipt.

use crate::support::*;
use rustmage_core::engine::*;

#[test]
fn necrogen_communion_grants_additive_toxic_and_returns_the_enchanted_incarnation() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let syphoner = put(&mut game, opponent, "Pestilent Syphoner", Zone::Battlefield);
        let communion = put(&mut game, player, "Necrogen Communion", Zone::Hand);
        assert!(!game.legal_actions().iter().any(|action| matches!(action,
            Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == communion)));
        game.record_control(game.object_ref(syphoner), player, None);
        cast(&mut game, communion, Some(Target::Card(syphoner)));
        settle(&mut game);
        assert_eq!(game.object_view(syphoner).toxic, 3);
        game.state.objects[syphoner as usize].tapped = true;
        game.move_object(syphoner, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        let receipt = game.object_ref(syphoner);
        let mut replaced = game.clone();
        replaced.move_object(syphoner, Zone::Exile);
        replaced.move_object(syphoner, Zone::Graveyard);
        assert_ne!(replaced.object_ref(syphoner), receipt);
        settle(&mut replaced);
        assert_eq!(replaced.object_view(syphoner).zone, Zone::Graveyard);
        settle(&mut game);
        let returned = game.object_view(syphoner);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!(returned.owner, opponent);
        assert_eq!(returned.controller, player);
        assert!(!returned.tapped);
        assert_eq!(returned.toxic, 1);
        assert_eq!(game.object_view(communion).zone, Zone::Graveyard);
    }
}
