use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn revival_and_turn_the_earth_respect_ownership_and_distinct_destinations() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Shock", Zone::Graveyard);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, p, "Dryad's Revival", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(b),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 4],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    g.move_object(a, Zone::Graveyard);
    let turn = put(&mut g, p, "Turn the Earth", Zone::Graveyard);
    flashback(&mut g, turn, &[a, b], [0, 0, 0, 0, 1, 1]);
    let mut stale = g.clone();
    stale.move_object(a, Zone::Hand);
    stale.move_object(b, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    settle(&mut g);
    assert!(g.state.players[p.index()].library.contains(&a));
    assert!(g.state.players[p.other().index()].library.contains(&b));
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.object_view(turn).zone, Zone::Exile);
    cast_card(&mut g, "Turn the Earth", None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
}

#[test]
fn angelfire_counters_last_and_sacred_fire_gains_life_while_dealing_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let fire = put(&mut g, p, "Angelfire Ignition", Zone::Graveyard);
    flashback(&mut g, fire, &[bear], [1, 0, 0, 1, 0, 2]);
    settle(&mut g);
    let keywords = Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::HASTE);
    assert!(g.keywords(bear).contains(keywords));
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 2);
    let mut cleaned = g.clone();
    cleaned.finish_cleanup();
    assert!(!cleaned.keywords(bear).intersects(keywords));
    assert_eq!(stats(&cleaned, bear), (4, 4));
    g.state.players[p.index()].mana = [8; 6];
    let burn = put(&mut g, p, "Sacred Fire", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: burn });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 0, 1, 0, 4],
        },
    );
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (22, 18)
    );
    for id in [burn, fire] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn flashback_mending_draws_before_discarding_the_two_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let drawn = [
        put(&mut g, p, "Island", Zone::Library),
        put(&mut g, p, "Shock", Zone::Library),
    ];
    let spell = put(&mut g, p, "Faithful Mending", Zone::Graveyard);
    flashback(&mut g, spell, &[], [1, 1, 0, 0, 0, 1]);
    resolve_one(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    for card in drawn {
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        act(&mut g, Action::Discard { card });
    }
    finish(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    for card in drawn {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn cant_stay_away_and_hallowed_respite_follow_the_returned_incarnation_and_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let spell = put(&mut g, p, "Can't Stay Away", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 1, 0, 0, 3],
        },
    );
    settle(&mut g);
    assert!(g.on_battlefield(small));
    let mut death = g.clone();
    cast_card(&mut death, "Murder", Some(Target::Card(small)));
    settle(&mut death);
    assert_eq!(death.object_view(small).zone, Zone::Exile);
    for owner in [p, p.other()] {
        let mut branch = g.clone();
        let subject = if owner == p {
            small
        } else {
            put(&mut branch, owner, "Bear Cub", Zone::Battlefield)
        };
        branch.record_control(branch.object_ref(subject), owner.other(), None);
        let old = branch.object_ref(subject);
        let blink = put(&mut branch, p, "Hallowed Respite", Zone::Graveyard);
        flashback(&mut branch, blink, &[subject], [1, 1, 0, 0, 0, 1]);
        settle(&mut branch);
        assert_ne!(branch.object_ref(subject), old);
        assert_eq!(branch.object_view(subject).controller, owner);
        assert_eq!(branch.object_view(subject).tapped, owner != p);
        assert_eq!(
            branch.counter_count(subject, CounterKind::PlusOne),
            u64::from(owner == p)
        );
        cast_card(&mut branch, "Murder", Some(Target::Card(subject)));
        settle(&mut branch);
        assert_eq!(branch.object_view(subject).zone, Zone::Graveyard);
    }
}

#[test]
fn frog_replaces_creature_subtypes_colors_and_stats_and_keeps_the_equipment_type() {
    let p = Player::P0;
    let mut g = scenario(p);
    let boar = put(&mut g, p.other(), "Bronzeplate Boar", Zone::Battlefield);
    let invalid = put(&mut g, p, "Poison Dart Frog", Zone::Battlefield);
    let spell = put(&mut g, p, "Croaking Counterpart", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(invalid),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(boar),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 1, 3],
        },
    );
    settle(&mut g);
    let result = tokens(&g, p, "Frog");
    assert_eq!(result.len(), 1);
    let frog = g.object_view(result[0]);
    assert_eq!(
        (frog.power, frog.toughness, frog.colors, frog.kinds),
        (1, 1, 16, 17)
    );
    assert!(frog.has_subtype("Equipment") && !frog.has_subtype("Boar"));
    assert!(frog.keywords.contains(Keywords::TRAMPLE));
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

#[test]
fn dire_strain_uses_the_first_targets_controller_and_actual_destruction_to_size_the_search() {
    let p = Player::P0;
    for (name, indestructible, expected) in [
        ("Forest", false, 2),
        ("Forest", true, 1),
        ("Short Bow", false, 1),
    ] {
        let mut g = scenario(p);
        let other = p.other();
        let subject = put(&mut g, p, name, Zone::Battlefield);
        g.record_control(g.object_ref(subject), other, None);
        if indestructible {
            g.state.objects[subject as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        let spell = put(&mut g, p, "Dire-Strain Rampage", Zone::Graveyard);
        flashback(&mut g, spell, &[subject], [0, 0, 0, 1, 1, 3]);
        resolve_one(&mut g);
        assert_eq!(g.actor(), Some(other));
        let mut declined = g.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        finish(&mut declined);
        act(&mut g, Action::ChooseOptional { accept: true });
        assert!(g.observe(p).search_choice.is_none());
        let lands = g.state.players[other.index()].library.clone();
        for &card in lands.iter().take(expected) {
            act(&mut g, Action::ChooseSearch { card });
        }
        if_legal(&mut g, Action::FinishSearch);
        finish(&mut g);
        for &card in lands.iter().take(expected) {
            assert!(g.on_battlefield(card) && g.object_view(card).tapped);
            assert_eq!(g.object_view(card).controller, other);
        }
        assert_eq!(g.on_battlefield(subject), indestructible);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
    }
}
