use crate::{passes, support::*};
use rustmage_core::engine::*;

#[test]
fn first_draw_step_child_unlocks_the_second_doubler() {
    let player = Player::P0;
    let mut game = scenario(player);
    for card in ["Mr. Spock, Science Officer", "Teferi's Ageless Insight"] {
        put(&mut game, player, card, Zone::Battlefield);
    }
    game.begin_step(Step::Upkeep);
    passes(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    // Spock replaces the turn draw with two. Only the first is exempt
    // from Insight. The second draws twice, without reapplying Spock.
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}
