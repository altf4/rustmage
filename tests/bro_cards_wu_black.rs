//! Named black-card costs, exact-object grants, and actual damage receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
#[path = "bro_cards_wu_play/mod.rs"]
mod play;
use play::*;
#[test]
fn ashnod_uses_two_distinct_costs_to_create_two_distinct_tapped_artifacts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ashnod = put(&mut g, p, "Ashnod, Flesh Mechanist", Zone::Battlefield);
    let another = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.keywords(ashnod).contains(Keywords::DEATHTOUCH));
    attack(&mut g, ashnod);
    pause(&mut g, |a| matches!(a, Action::Sacrifice { .. }));
    let source = g.object_ref(ashnod);
    reject(&mut g, Action::Sacrifice { object: source });
    let object = g.object_ref(another);
    act(&mut g, Action::Sacrifice { object });
    finish(&mut g);
    assert_eq!(g.object_view(another).zone, Zone::Graveyard);
    let stones = tokens(&g, 6972);
    assert_eq!(stones.len(), 1);
    assert!(g.object_view(stones[0]).tapped);
    act(&mut g, activation(ashnod, 0));
    additional(&mut g, another);
    finish_payment(&mut g);
    assert_eq!(g.object_view(another).zone, Zone::Exile);
    finish(&mut g);
    let zombies = tokens(&g, 6974);
    assert_eq!(zombies.len(), 1);
    assert_eq!(stats(&g, zombies[0]), (3, 3));
    assert!(g.object_view(zombies[0]).tapped);
}
#[test]
fn intervention_follows_the_exact_departed_creature_from_either_printed_destination() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    spell(
        &mut g,
        p,
        "Ashnod's Intervention",
        Some(Target::Card(target)),
    );
    finish(&mut g);
    assert_eq!(stats(&g, target), (4, 2));
    for zone in [Zone::Exile, Zone::Graveyard] {
        let mut branch = g.clone();
        branch.move_object(target, zone);
        branch.prepare_triggers();
        let mut stale = branch.clone();
        stale.move_object(target, Zone::Library);
        stale.move_object(target, zone);
        finish(&mut stale);
        assert_eq!(stale.object_view(target).zone, zone);
        finish(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Hand);
        assert_eq!(branch.object_view(target).owner, p.other());
    }
}
#[test]
fn battlefield_butcher_counts_only_its_controllers_graveyard_creature_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Battlefield Butcher", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    }
    put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    put(&mut g, p, "Shock", Zone::Graveyard);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, activation(source, 0));
    g.state.players[p.index()].mana[5] = 1;
    activate(&mut g, source, 0, None);
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(source).tapped);
}
#[test]
fn carrion_locust_checks_creature_type_and_opposing_graveyard() {
    let p = Player::P1;
    for (name, life) in [("Grizzly Bears", 19), ("Shock", 20)] {
        let mut g = scenario(p);
        let own = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let target = put(&mut g, p.other(), name, Zone::Graveyard);
        let locust = spell(&mut g, p, "Carrion Locust", None);
        pause(&mut g, |a| matches!(a, Action::ChooseTarget { .. }));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        finish(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        assert_eq!(g.state.players[p.other().index()].life, life);
        assert!(g.keywords(locust).contains(Keywords::FLYING));
    }
}
#[test]
fn corrupt_counts_swamps_and_life_tracks_actual_damage_after_prevention() {
    let p = Player::P0;
    for protected in [true, false] {
        let mut g = scenario(p);
        let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        if protected {
            g.add_counter(target, CounterKind::Shield, 1);
        }
        for _ in 0..3 {
            put(&mut g, p, "Swamp", Zone::Battlefield);
        }
        put(&mut g, p.other(), "Swamp", Zone::Battlefield);
        spell(&mut g, p, "Corrupt", Some(Target::Card(target)));
        finish(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            if protected { 20 } else { 23 }
        );
        assert_eq!(
            g.object_view(target).zone,
            if protected {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}
#[test]
fn diabolic_intent_sacrifices_before_resolution_and_searches_without_revealing() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Diabolic Intent", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let found = put(&mut g, p, "Shock", Zone::Library);
    act(&mut g, Action::AnnounceCast { card: spell });
    additional(&mut g, creature);
    finish_payment(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    pause(&mut g, |a| matches!(a, Action::ChooseSearch { .. }));
    assert!(g.observe(p.other()).search_choice.is_none());
    act(&mut g, Action::ChooseSearch { card: found });
    finish(&mut g);
    assert_eq!(g.object_view(found).zone, Zone::Hand);
}
