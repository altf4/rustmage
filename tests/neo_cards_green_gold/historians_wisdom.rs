use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn attached_creature_can_tie_for_greatest_power_and_must_still_qualify() {
    let player = Player::P1;
    for (host, starting_counters, triggers) in [
        ("Grizzly Bears", 1, true),
        ("Grizzly Bears", 2, false),
        ("Prophetic Prism", 0, false),
    ] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player.other(), host, Zone::Battlefield);
        let rival = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        if starting_counters != 0 {
            game.add_counter(rival, CounterKind::PlusOne, starting_counters);
        }
        let aura = put(&mut game, player, "Historian's Wisdom", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(recipient)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), usize::from(triggers));
        if triggers {
            assert_eq!(game.stats(recipient).power, 4);
            let checkpoint = game.snapshot();
            let mut pumped = game.clone();
            pumped.add_counter(rival, CounterKind::PlusOne, 1);
            settle(&mut pumped);
            assert_eq!(
                pumped.state.players[player.index()].cards_drawn_this_turn,
                0
            );
            let mut removed = game.clone();
            removed.move_object(recipient, Zone::Hand);
            removed.move_object(recipient, Zone::Battlefield);
            settle(&mut removed);
            assert_eq!(
                removed.state.players[player.index()].cards_drawn_this_turn,
                0
            );
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
            game.restore(&checkpoint).unwrap();
            game.move_object(rival, Zone::Hand);
            game.move_object(aura, Zone::Graveyard);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        }
    }
}
