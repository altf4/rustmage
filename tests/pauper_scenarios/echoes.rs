use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

const Q: Player = Player::P1;
#[test]
fn burst_counts_both_graveyards_and_keeps_the_announced_targets() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let c = put(&mut g, Q, "Elite Vanguard", Zone::Battlefield);
    let spell = put(&mut g, P, "Aether Burst", Zone::Hand);
    let mut one = g.clone();
    cast(&mut one, spell, Some(Target::Card(b)));
    settle(&mut one);
    assert_eq!(one.object_view(b).zone, Zone::Hand);
    let x = put(&mut g, Q, "Aether Burst", Zone::Graveyard);
    let y = put(&mut g, P, "Aether Burst", Zone::Graveyard);
    announce(
        &mut g,
        spell,
        &[Target::Card(a), Target::Card(b), Target::Card(c)],
    );
    for grave in [x, y] {
        g.move_object(grave, Zone::Exile);
    }
    settle(&mut g);
    for id in [a, b, c] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}
#[test]
fn wolf_bonuses_follow_identically_named_cards_in_both_graveyards() {
    let mut g = scenario(P);
    let other = put(&mut g, Q, "Sound the Call", Zone::Graveyard);
    let spell = put(&mut g, P, "Sound the Call", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let wolf = g.controlled_token_ids(P).next().unwrap();
    assert!(g.has_subtype(wolf, "Wolf"));
    assert_eq!(stats(&g, wolf), (3, 3));
    g.move_object(other, Zone::Exile);
    assert_eq!(stats(&g, wolf), (2, 2));
    g.move_object(spell, Zone::Hand);
    assert_eq!(stats(&g, wolf), (1, 1));
}
