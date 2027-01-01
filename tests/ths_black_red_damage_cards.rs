//! Damage received, regeneration and the two different consequences of red removal.
use crate::{
    flows::{announce_activation, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn play(g: &mut Game, name: &str, id: CardId) {
    let spell = put(g, P, name, Hand);
    cast(g, spell, Some(Target::Card(id)));
}

fn shield(g: &mut Game, id: CardId, cost: Mana) {
    announce_activation(g, id, 0);
    branch(g, Action::PayCosts { payment: cost });
    settle(g);
    assert_eq!(g.observe(P).regeneration_shields.len(), 1);
}

#[test]
fn paid_regeneration_removes_an_attacker_from_combat_and_stops_one_destruction() {
    for (name, size, cost, life) in [
        ("Asphodel Wanderer", (1, 1), [0, 0, 1, 0, 0, 2], 20),
        ("Deathbellow Raider", (2, 3), [0, 0, 1, 0, 0, 2], 20),
        ("Sentry of the Underworld", (3, 3), [1, 0, 1, 0, 0, 0], 17),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Battlefield);
        assert_eq!(stats(&g, unit), size);
        if life == 17 {
            assert!(
                g.keywords(unit)
                    .contains(Keywords::VIGILANCE.union(Keywords::FLYING))
            );
            let mut low = g.clone();
            low.state.players[P.index()].life = 2;
            reject(
                &mut low,
                Action::AnnounceActivate {
                    card: unit,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
        }
        shield(&mut g, unit, cost);
        assert_eq!(g.state.players[P.index()].life, life);
        attack(&mut g, unit);
        assert!(g.object_view(unit).attacking);
        assert_eq!(g.object_view(unit).tapped, life == 20);
        g.state.players[P.index()].mana = [8; 6];
        play(&mut g, "Lightning Strike", unit);
        settle(&mut g);
        let body = g.object_view(unit);
        assert_eq!(body.zone, Battlefield);
        assert!(body.tapped);
        assert!(!body.attacking);
        assert_eq!(body.damage, 0);
        assert!(g.observe(P).regeneration_shields.is_empty());
        play(&mut g, "Murder", unit);
        settle(&mut g);
        assert_eq!(g.object_view(unit).zone, Graveyard);
    }
}

#[test]
fn boon_charges_life_only_on_resolution_and_the_bonus_survives_regeneration() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    play(&mut g, "Boon of Erebos", bear);
    assert_eq!(g.state.players[P.index()].life, 20);
    let mut stale = g.clone();
    stale.move_object(bear, Exile);
    stale.move_object(bear, Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[P.index()].life, 20);
    assert_eq!(stats(&stale, bear), (2, 2));
    assert!(stale.observe(Q).regeneration_shields.is_empty());
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.state.players[Q.index()].life, 20);
    play(&mut g, "Murder", bear);
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    assert_eq!(stats(&g, bear), (4, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn rage_ignores_shields_then_scries_privately_even_when_the_damage_was_prevented() {
    for prevented in [false, true] {
        let mut g = scenario(P);
        let sentry = put(&mut g, P, "Sentry of the Underworld", Battlefield);
        shield(&mut g, sentry, [1, 0, 1, 0, 0, 0]);
        if prevented {
            g.add_counter(sentry, CounterKind::Shield, 1);
        }
        play(&mut g, "Rage of Purphoros", sentry);
        let mut stale = g.clone();
        stale.move_object(sentry, Exile);
        stale.move_object(sentry, Battlefield);
        settle(&mut stale);
        assert!(stale.observe(P).library_choice.is_none());
        assert!(
            stale
                .observe(P)
                .regeneration_prohibited_this_turn
                .is_empty()
        );
        passes(&mut g);
        assert_eq!(g.object_view(sentry).damage, if prevented { 0 } else { 4 });
        assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 1);
        assert!(g.observe(Q).library_choice.is_none());
        let top = g.top_library_card(P).unwrap();
        assert!(!g.observe(Q).objects.iter().any(|o| o.id == top));
        assert_eq!(
            g.observe(Q).regeneration_prohibited_this_turn,
            [g.object_ref(sentry)]
        );
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].library.first(), Some(&top));
        if prevented {
            assert!(g.on_battlefield(sentry));
            let mut next = g.clone();
            next.finish_cleanup();
            assert!(next.observe(P).regeneration_prohibited_this_turn.is_empty());
            announce_activation(&mut g, sentry, 0);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.observe(P).regeneration_shields.len(), 2);
            play(&mut g, "Murder", sentry);
            settle(&mut g);
        }
        assert_eq!(g.object_view(sentry).zone, Graveyard);
    }
}

#[test]
fn anger_exiles_only_actual_damage_recipients_that_would_die_that_turn() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    let survivor = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    let prevented = put(&mut g, P, "Bear Cub", Battlefield);
    g.add_counter(prevented, CounterKind::Shield, 1);
    let skeleton = put(&mut g, P, "Asphodel Wanderer", Battlefield);
    shield(&mut g, skeleton, [0, 0, 1, 0, 0, 2]);
    let anger = put(&mut g, P, "Anger of the Gods", Hand);
    cast(&mut g, anger, None);
    settle(&mut g);
    for id in [ally, enemy] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.object_view(survivor).damage, 3);
    assert_eq!(g.object_view(prevented).damage, 0);
    assert_eq!(g.object_view(skeleton).damage, 0);
    assert!(g.object_view(skeleton).tapped);
    let mut next = g.clone();
    next.finish_cleanup();
    next.sacrifice_batch(&[(Q, survivor)]);
    assert_eq!(next.object_view(survivor).zone, Graveyard);
    let mut blinked = g.clone();
    blinked.move_object(survivor, Exile);
    blinked.move_object(survivor, Battlefield);
    blinked.sacrifice_batch(&[(Q, survivor)]);
    assert_eq!(blinked.object_view(survivor).zone, Graveyard);
    let late = put(&mut g, P, "Bear Cub", Battlefield);
    g.sacrifice_batch(&[(P, prevented), (P, late), (P, skeleton), (Q, survivor)]);
    for id in [prevented, late] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    for id in [skeleton, survivor] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
}

#[test]
fn satyr_pays_for_power_in_damage_and_reflects_the_full_lethal_hit() {
    let mut g = scenario(P);
    let satyr = put(&mut g, P, "Firedrinker Satyr", Battlefield);
    assert_eq!(stats(&g, satyr), (2, 1));
    announce_activation(&mut g, satyr, 0);
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    assert_eq!(g.state.players[P.index()].life, 20);
    let mut gone = g.clone();
    gone.move_object(satyr, Graveyard);
    settle(&mut gone);
    assert_eq!(gone.state.players[P.index()].life, 19);
    settle(&mut g);
    assert_eq!(stats(&g, satyr), (3, 1));
    assert_eq!(g.state.players[P.index()].life, 19);
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert_eq!(stats(&expired, satyr), (2, 1));
    play(&mut g, "Lightning Strike", satyr);
    let mut prevented = g.clone();
    prevented.add_counter(satyr, CounterKind::Shield, 1);
    settle(&mut prevented);
    assert!(prevented.on_battlefield(satyr));
    assert_eq!(prevented.state.players[P.index()].life, 19);
    passes(&mut g);
    assert_eq!(g.object_view(satyr).zone, Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 16);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn flamespeaker_bonuses_stack_once_per_own_scry_even_when_both_cards_stay_on_top() {
    let mut g = scenario(P);
    let adept = put(&mut g, P, "Flamespeaker Adept", Battlefield);
    let opposing = put(&mut g, Q, "Flamespeaker Adept", Battlefield);
    assert_eq!(stats(&g, adept), (2, 3));
    for power in [4, 6] {
        let jet = put(&mut g, P, "Magma Jet", Hand);
        cast(&mut g, jet, Some(Target::Player(Q)));
        passes(&mut g);
        for _ in 0..2 {
            assert!(g.observe(Q).library_choice.is_none());
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
                )
            });
        }
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(stats(&g, adept), (power, 3));
        assert!(g.keywords(adept).contains(Keywords::FIRST_STRIKE));
        assert_eq!(stats(&g, opposing), (2, 3));
        assert!(!g.keywords(opposing).contains(Keywords::FIRST_STRIKE));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, adept), (2, 3));
    assert!(!g.keywords(adept).contains(Keywords::FIRST_STRIKE));
}
