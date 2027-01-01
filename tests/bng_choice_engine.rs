//! BNG spell-source damage, prevention, draw restrictions and choices.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn spell_damage_observers_follow_a_resolved_instant_instead_of_the_prevented_spell() {
    let mut game = scenario(Q);
    let phoenix = put(&mut game, P, "Bloodfeather Phoenix", Zone::Graveyard);
    put(&mut game, Q, "Bloodfeather Phoenix", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    let palm = put(&mut game, P, "Deflecting Palm", Zone::Hand);
    cast(&mut game, palm, None);
    passes(&mut game);
    let source = game.object_ref(shock);
    act(&mut game, Action::ChooseDamageSource { source });
    assert_eq!(game.object_view(palm).zone, Zone::Graveyard);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.stack.len(), 1, "only Palm damaged an opponent");
    passes(&mut game);
    assert_eq!(game.observe(P).resolution_payment.unwrap().payer, P);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
}
