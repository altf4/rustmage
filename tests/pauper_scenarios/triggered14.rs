//! Threshold grants and a permanent animation with a base of zero.
use crate::flows::{advance, resolve};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn werewolf_uses_threshold_before_the_death() {
    for (count, power, life) in [(6, 2, 20), (7, 4, 16)] {
        let mut g = scenario(P);
        let grave: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, "Island", Zone::Graveyard))
            .collect();
        let id = put(&mut g, P, "Treacherous Werewolf", Zone::Battlefield);
        assert_eq!(stats(&g, id), (power, power));
        g.move_object(id, Zone::Graveyard);
        g.prepare_triggers();
        if count == 7 {
            g.move_object(grave[0], Zone::Exile);
            g.move_object(grave[1], Zone::Exile);
        }
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, life);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}

#[test]
fn kenku_animates_only_noncreature_artifacts_indefinitely() {
    let mut g = scenario(P);
    let food = put(&mut g, Q, "Candy Trail", Zone::Battlefield);
    let creature = put(&mut g, P, "Gingerbrute", Zone::Battlefield);
    let id = play(&mut g, "Kenku Artificer");
    pass_pair(&mut g);
    for invalid in [id, creature] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    resolve(&mut skip);
    assert!(!skip.object_view(food).is_creature());
    assert_eq!(skip.counter_count(food, CounterKind::PlusOne), 0);
    triggered(&mut g, &[Target::Card(food)]);
    assert_eq!(g.counter_count(food, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, food), (3, 3));
    g.move_object(id, Zone::Graveyard);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Upkeep
    });
    assert!(g.object_view(food).is_creature());
    assert!(g.has_subtype(food, "Food") && g.has_subtype(food, "Homunculus"));
    assert!(g.keywords(food).contains(Keywords::FLYING));
    assert_eq!(stats(&g, food), (3, 3));
}
