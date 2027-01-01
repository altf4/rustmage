//! The five two-color Gods in Journey into Nyx.
use crate::{jou_green_cards::*, support::*};
use rustmage_core::{cards::*, engine::*};

const ATHREOS: &str = "Athreos, God of Passage";
const IROAS: &str = "Iroas, God of Victory";
const KERANOS: &str = "Keranos, God of Storms";
const KRUPHIX: &str = "Kruphix, God of Horizons";
const PHARIKA: &str = "Pharika, God of Affliction";

#[test]
fn each_god_contributes_two_symbols_and_needs_seven_for_creature_status() {
    for (name, first, second, size) in [
        (ATHREOS, "Glorious Anthem", "Walking Corpse", (5, 4)),
        (IROAS, "Glorious Anthem", "Hill Giant", (7, 4)),
        (KERANOS, "Sea-Dasher Octopus", "Hill Giant", (6, 5)),
        (KRUPHIX, "Colossal Dreadmaw", "Wind Drake", (4, 7)),
        (PHARIKA, "Colossal Dreadmaw", "Walking Corpse", (5, 5)),
    ] {
        let mut g = scenario(P);
        let god = put(&mut g, P, name, Zone::Hand);
        assert!(g.object_view(god).is_creature());
        cast(&mut g, god, None);
        settle(&mut g);
        assert!(!g.is_creature(god), "{name}");
        assert!(!g.object_view(god).has_subtype("God"));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        for _ in 0..2 {
            put(&mut g, P, first, Zone::Battlefield);
        }
        put(&mut g, Q, second, Zone::Battlefield);
        assert!(!g.is_creature(god), "{name}");
        let seventh = put(&mut g, P, second, Zone::Battlefield);
        let v = g.object_view(god);
        assert_eq!(v.kinds, ENCHANTMENT_KIND | CREATURE_KIND);
        assert!(v.has_subtype("God"));
        assert!(v.keywords.contains(Keywords::INDESTRUCTIBLE));
        let bonus = if first == "Glorious Anthem" { 2 } else { 0 };
        assert_eq!(stats(&g, god), (size.0 + bonus, size.1 + bonus));
        if name == IROAS {
            assert!(v.keywords.contains(Keywords::MENACE));
        }
        g.move_object(seventh, Zone::Hand);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND);
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn athreos_tracks_owned_deaths_even_when_stolen_and_the_opponent_pays_or_declines() {
    let mut g = scenario(Q);
    let god = put(&mut g, Q, ATHREOS, Zone::Battlefield);
    let ours = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.change_controller(g.object_ref(ours), P);
    g.change_controller(g.object_ref(theirs), Q);
    let sweep = put(&mut g, Q, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    fork(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(god).zone, Zone::Battlefield);
    let mut shield = g.clone();
    put(&mut shield, P, "Leyline of Sanctity", Zone::Battlefield);
    settle(&mut shield);
    assert_eq!(shield.object_view(ours).zone, Zone::Graveyard);
    let mut returned = g.clone();
    returned.move_object(ours, Zone::Exile);
    returned.move_object(ours, Zone::Graveyard);
    passes(&mut returned);
    act(&mut returned, Action::DeclineResolutionLife);
    assert_eq!(returned.object_view(ours).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    let mut paid = g.clone();
    fork(&mut paid, Action::PayResolutionLife);
    assert_eq!(paid.state.players[0].life, 17);
    assert_eq!(paid.object_view(ours).zone, Zone::Graveyard);
    fork(&mut g, Action::DeclineResolutionLife);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.object_view(ours).zone, Zone::Hand);
    assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn iroas_grants_menace_and_prevents_combat_and_spell_damage_only_to_our_attackers() {
    let mut g = scenario(P);
    put(&mut g, P, IROAS, Zone::Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, Q, "Centaur Courser", Zone::Battlefield);
    let next = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert!(!g.keywords(first).contains(Keywords::MENACE));
    assert!(g.keywords(idle).contains(Keywords::MENACE));
    attack(&mut g, &[attacker]);
    act(
        &mut g,
        Action::Block {
            blocker: first,
            attacker,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: next,
            attacker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    for (id, damage) in [(attacker, 0), (idle, 2)] {
        g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
        let burn = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, burn, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.object_view(id).damage, damage);
    }
    passes(&mut g);
    while let Some(range) = g.damage_assignment_range() {
        act(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: range.maximum,
            },
        );
    }
    assert!(
        g.object_view(first).zone == Zone::Graveyard || g.object_view(next).zone == Zone::Graveyard
    );
    assert_eq!(g.object_view(attacker).zone, Zone::Battlefield);
    assert_eq!(g.object_view(attacker).damage, 0);
}

#[test]
fn keranos_reveals_only_the_first_own_turn_draw_then_draws_or_deals_damage() {
    for (own, land) in [(false, false), (true, false), (true, true)] {
        let mut g = scenario(if own { P } else { Q });
        let god = put(&mut g, P, KERANOS, Zone::Battlefield);
        let draw = put(&mut g, P, "Quick Study", Zone::Hand);
        let bonus = put(&mut g, P, "Mountain", Zone::Library);
        let second = put(&mut g, P, "Hill Giant", Zone::Library);
        let first = put(
            &mut g,
            P,
            if land { "Island" } else { "Bear Cub" },
            Zone::Library,
        );
        if !own {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, draw, None);
        passes(&mut g);
        let visible = g.observe(Q).known_hand;
        assert_eq!(visible.contains(&g.object_ref(first)), own);
        assert!(!visible.contains(&g.object_ref(second)));
        assert_eq!(g.object_view(second).zone, Zone::Hand);
        if own && !land {
            reject(&mut g, target(god));
            fork(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
        }
        g.move_object(god, Zone::Exile);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if own && !land { 17 } else { 20 });
        assert_eq!(
            g.object_view(bonus).zone,
            if land { Zone::Hand } else { Zone::Library }
        );
        assert!(!g.observe(Q).known_hand.contains(&g.object_ref(bonus)));
    }
}

#[test]
fn kruphix_keeps_hand_and_unspent_mana_through_cleanup_until_it_leaves() {
    let mut g = scenario(Q);
    let god = put(&mut g, Q, KRUPHIX, Zone::Battlefield);
    for _ in 0..9 {
        put(&mut g, Q, "Forest", Zone::Hand);
    }
    g.state.players[1].mana = [1, 2, 0, 0, 2, 1];
    end_turn(&mut g);
    assert_eq!(g.hand_count(Q), 9);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[1].mana, [0, 0, 0, 0, 0, 6]);
    g.move_object(god, Zone::Exile);
    assert_eq!(g.state.players[1].mana[5], 6);
    passes(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
}

#[test]
fn pharika_exiles_a_creature_from_either_graveyard_for_its_owners_enchantment_snake() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let god = put(&mut g, P, PHARIKA, Zone::Battlefield);
        put(&mut g, owner, "Underworld Coinsmith", Zone::Battlefield);
        let creature = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        g.change_controller(g.object_ref(creature), owner.other());
        g.move_object(creature, Zone::Graveyard);
        let land = put(&mut g, owner, "Forest", Zone::Graveyard);
        g.state.players[0].mana = [0, 0, 1, 0, 1, 0];
        act(&mut g, activation(god, 0));
        reject(&mut g, target(land));
        fork(&mut g, target(creature));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        let mut stale = g.clone();
        stale.move_object(creature, Zone::Hand);
        settle(&mut stale);
        assert!(!stale.state.objects.iter().any(|o| o.is_token()));
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Exile);
        let snakes: Vec<_> = g
            .observe(P)
            .objects
            .into_iter()
            .filter(|v| v.token.is_some())
            .collect();
        assert_eq!(snakes.len(), 1);
        let v = &snakes[0];
        assert_eq!((v.owner, v.controller), (owner, owner));
        assert_eq!((v.colors, v.kinds, v.power, v.toughness), (20, 33, 1, 1));
        assert!(v.has_subtype("Snake") && v.keywords.contains(Keywords::DEATHTOUCH));
        assert_eq!(g.state.players[owner.index()].life, 21);
    }
}
