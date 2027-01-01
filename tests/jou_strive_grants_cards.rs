use super::jou_strive_cards::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn fleet_grants_stack_on_declared_attackers_and_armory_counts_only_its_bearer() {
    verify_cost(
        "Launch the Fleet",
        "Bear Cub",
        [1, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 1],
        false,
    );
    let mut g = scenario(P);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let armory = put(&mut g, P, "Armory of Iroas", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(armory), g.object_ref(first)));
    group(&mut g, "Launch the Fleet", &[first, second, idle]);
    settle(&mut g);
    group(&mut g, "Launch the Fleet", &[first]);
    settle(&mut g);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [second, first] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(second, CounterKind::PlusOne), 0);
    assert_eq!(g.state.attackers.len(), 5);
    assert_eq!(g.controlled_token_ids(P).count(), 3);
    for id in g.controlled_token_ids(P) {
        assert!(g.state.attackers.iter().any(|a| a.card == id));
        assert_eq!(stats(&g, id), (1, 1));
        assert!(g.object_view(id).tapped);
        assert!(g.has_subtype(id, "Soldier"));
        assert_eq!(g.object_view(id).colors, colors::WHITE);
    }
}

#[test]
fn tactics_fighters_must_be_ready_and_damage_each_other_using_modified_power() {
    verify_cost(
        "Setessan Tactics",
        "Bear Cub",
        [0, 0, 0, 0, 1, 1],
        [0, 0, 0, 0, 1, 0],
        false,
    );
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let fresh = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.state.objects[fresh as usize].summoning_sick = true;
    let foe = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    group(&mut g, "Setessan Tactics", &[bear, fresh]);
    settle(&mut g);
    assert_eq!(stats(&g, fresh), (4, 4));
    assert_eq!(stats(&g, bear), (3, 3));
    let sick = g.object_ref(fresh);
    let ready = g.object_ref(bear);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if *source==sick))
    );
    choose(
        &mut g,
        |a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if *source==ready),
    );
    reject(&mut g, target(bear));
    act(&mut g, target(foe));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(g.object_view(bear).tapped);
    assert!(!g.object_view(fresh).tapped);
    settle(&mut g);
    assert_eq!(g.state.objects[bear as usize].damage, 2);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    cleanup(&mut g);
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(
        g.state
            .self_granted_abilities
            .as_ref()
            .is_none_or(|rows| rows.is_empty())
    );
}
