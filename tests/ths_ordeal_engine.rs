//! Both parts of an Ordeal's attack trigger refer to the same attacker.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::CounterKind, engine::*};

fn moved_ordeal() -> (Game, CardId, CardId, CardId) {
    let mut g = scenario(P);
    let god = put(&mut g, Q, "Mogis, God of Slaughter", Zone::Battlefield);
    let black = put(&mut g, Q, "Phyrexian Obliterator", Zone::Battlefield);
    let other = put(&mut g, Q, "Boggart Brute", Zone::Battlefield);
    let aura = put(&mut g, P, "Ordeal of Nylea", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(god)));
    settle(&mut g);
    g.add_counter(god, CounterKind::PlusOne, 2);
    g.state.active = Q;
    g.state.priority = Q;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: god });
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(other));
    (g, aura, god, black)
}

#[test]
fn ordeal_follows_the_attacking_god_through_devotion_loss() {
    let (mut g, aura, god, black) = moved_ordeal();
    g.move_object(black, Zone::Graveyard);
    g.state_based_actions();
    assert!(!g.is_creature(god));
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(god).counters.plus_one, 3);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, P);
}

#[test]
fn ordeal_uses_the_departed_attackers_last_counter_count() {
    let (mut g, aura, god, _) = moved_ordeal();
    for reaches_three in [false, true] {
        let mut child = g.clone();
        if reaches_three {
            child.add_counter(god, CounterKind::PlusOne, 1);
        }
        child.move_object(god, Zone::Exile);
        child.move_object(god, Zone::Battlefield);
        act(&mut child, Action::Pass);
        branch(&mut child, Action::Pass);
        assert_eq!(child.object_view(god).counters.plus_one, 0);
        assert_eq!(
            child.object_view(aura).zone == Zone::Graveyard,
            reaches_three
        );
        assert_eq!(child.state.stack.len(), usize::from(reaches_three));
    }
    g.state.objects[aura as usize].controller = Q;
    settle(&mut g);
    assert_eq!(g.object_view(god).counters.plus_one, 3);
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
}
