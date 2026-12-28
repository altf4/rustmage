//! Additional Pauper creatures with conditional abilities and nonstandard costs.
use super::permanents::{activate, play};
use crate::flows::{apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn continuous_color_bonuses_count_matching_creatures_or_permanents() {
    for (name, (p, t), x, y, printed, bonus, fixture) in [
        (
            "Ashenmoor Cohort",
            (4, 3),
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Walking Corpse",
        ),
        (
            "Ballynock Cohort",
            (2, 2),
            1,
            1,
            Keywords::FIRST_STRIKE,
            Keywords::NONE,
            "Squire",
        ),
        (
            "Briarberry Cohort",
            (1, 1),
            1,
            1,
            Keywords::FLYING,
            Keywords::NONE,
            "Wind Drake",
        ),
        (
            "Crabapple Cohort",
            (4, 4),
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Bear Cub",
        ),
        (
            "Mudbrawler Cohort",
            (1, 1),
            1,
            1,
            Keywords::HASTE,
            Keywords::NONE,
            "Hill Giant",
        ),
        (
            "Ember Weaver",
            (2, 3),
            1,
            0,
            Keywords::REACH,
            Keywords::FIRST_STRIKE,
            "Hill Giant",
        ),
        (
            "Toxic Iguanar",
            (1, 1),
            0,
            0,
            Keywords::NONE,
            Keywords::DEATHTOUCH,
            "Bear Cub",
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        put(&mut g, Q, fixture, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (p, t), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
        let other = put(&mut g, P, fixture, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (p + x, t + y), "{name}");
        assert_eq!(g.keywords(unit), printed.union(bonus), "{name}");
        g.move_object(other, Zone::Exile);
        assert_eq!(stats(&g, unit), (p, t), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
    }
    for (name, first, second, a, b) in [
        (
            "Blazethorn Scarecrow",
            "Hill Giant",
            "Bear Cub",
            Keywords::HASTE,
            Keywords::WITHER,
        ),
        (
            "Thornwatch Scarecrow",
            "Bear Cub",
            "Squire",
            Keywords::WITHER,
            Keywords::VIGILANCE,
        ),
        (
            "Watchwing Scarecrow",
            "Squire",
            "Wind Drake",
            Keywords::VIGILANCE,
            Keywords::FLYING,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(unit), Keywords::NONE);
        let enabler = put(&mut g, P, first, Zone::Battlefield);
        assert_eq!(g.keywords(unit), a);
        put(&mut g, P, second, Zone::Battlefield);
        assert_eq!(g.keywords(unit), a.union(b));
        g.move_object(enabler, Zone::Exile);
        assert_eq!(g.keywords(unit), b);
    }
    let mut g = scenario(P);
    let source = put(&mut g, P, "Minotaur Tactician", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::HASTE));
    let (p, t) = stats(&g, source);
    put(&mut g, P, "Squire", Zone::Battlefield);
    assert_eq!(stats(&g, source), (p + 1, t + 1));
    put(&mut g, P, "Wind Drake", Zone::Battlefield);
    assert_eq!(stats(&g, source), (p + 2, t + 2));
}

#[test]
fn blade_creatures_need_another_multicolored_permanent() {
    for (name, bonus) in [
        ("Bant Sureblade", Keywords::FIRST_STRIKE),
        ("Esper Stormblade", Keywords::FLYING),
        ("Grixis Grimblade", Keywords::DEATHTOUCH),
        ("Jund Hackblade", Keywords::HASTE),
    ] {
        let mut g = scenario(P);
        let unit = play(&mut g, name, None);
        put(&mut g, Q, "Wojek Halberdiers", Zone::Battlefield);
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (2, 1), "{name}");
        assert_eq!(g.keywords(unit), Keywords::NONE);
        let multicolored = put(&mut g, P, "Wojek Halberdiers", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (3, 2), "{name}");
        assert_eq!(g.keywords(unit), bonus);
        g.move_object(multicolored, Zone::Exile);
        assert_eq!(stats(&g, unit), (2, 1));
    }
}

#[test]
fn named_and_subtype_counts_observe_both_fields_only_when_specified() {
    let mut g = scenario(P);
    let rat = put(&mut g, P, "Plague Rats", Zone::Battlefield);
    put(&mut g, P, "Muck Rats", Zone::Battlefield);
    assert_eq!(stats(&g, rat), (1, 1));
    let other = put(&mut g, Q, "Plague Rats", Zone::Battlefield);
    for unit in [rat, other] {
        assert_eq!(stats(&g, unit), (2, 2));
    }
    let warg = put(&mut g, P, "Snarling Warg", Zone::Battlefield);
    let (x, y) = stats(&g, warg);
    assert!(g.keywords(warg).contains(Keywords::MENACE));
    put(&mut g, Q, "Swab Goblin", Zone::Battlefield);
    assert_eq!(stats(&g, warg), (x, y));
    let goblin = put(&mut g, P, "Swab Goblin", Zone::Battlefield);
    assert_eq!(stats(&g, warg), (x + 1, y));
    put(&mut g, P, "Armory Veteran", Zone::Battlefield);
    assert_eq!(stats(&g, warg), (x + 1, y));
    g.move_object(goblin, Zone::Exile);
    assert_eq!(stats(&g, warg), (x + 1, y));
}

fn require_both_blockers(g: &mut Game, attacker: CardId) {
    let blockers = [0; 2].map(|_| put(g, Q, "Hill Giant", Zone::Battlefield));
    crate::flows::attack(g, attacker);
    crate::flows::advance(g, |g| g.state.pending == Pending::Blockers);
    for blocker in blockers {
        reject(g, Action::FinishBlockers);
        act(g, Action::Block { blocker, attacker });
    }
    act(g, Action::FinishBlockers);
}
#[test]
fn channel_discards_the_card_and_grants_only_the_printed_effect() {
    for (name, keyword) in [
        ("Shinen of Fear's Chill", Keywords::CANT_BLOCK),
        ("Shinen of Flight's Wings", Keywords::FLYING),
        ("Shinen of Fury's Fire", Keywords::HASTE),
        ("Shinen of Stars' Light", Keywords::FIRST_STRIKE),
        ("Shinen of Life's Roar", Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let target = if keyword == Keywords::CANT_BLOCK {
            other
        } else {
            unit
        };
        activate(&mut g, card, 0, Some(Target::Card(target)));
        assert_eq!(g.object_view(card).zone, Zone::Graveyard, "{name}");
        if keyword == Keywords::NONE {
            let mut duel = g.clone();
            duel.move_object(other, Zone::Exile);
            require_both_blockers(&mut duel, unit);
        } else if keyword == Keywords::CANT_BLOCK {
            assert!(!g.can_block_pair(other, unit));
        } else {
            assert!(g.keywords(unit).contains(keyword));
        }
        g.finish_cleanup();
        assert_eq!(g.keywords(unit), Keywords::NONE);
        let mut normal = scenario(P);
        let permanent = put(&mut normal, P, name, Zone::Battlefield);
        assert_eq!(normal.keywords(permanent), keyword);
        if keyword == Keywords::NONE {
            require_both_blockers(&mut normal, permanent);
        }
    }
}

#[test]
fn graveyard_additional_costs_require_creature_cards() {
    for (name, required, keyword) in [
        ("Headless Skaab", 1, Keywords::NONE),
        ("Makeshift Mauler", 1, Keywords::NONE),
        ("Skaab Goliath", 2, Keywords::TRAMPLE),
        ("Stitched Drake", 1, Keywords::FLYING),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let land = put(&mut g, P, "Island", Zone::Graveyard);
        let foreign = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
        let mut costs = vec![];
        for _ in 0..required {
            reject(&mut g, Action::AnnounceCast { card });
            costs.push(put(&mut g, P, "Bear Cub", Zone::Graveyard));
        }
        apply_raw_and_index(&mut g, Action::AnnounceCast { card });
        for _ in 0..12 {
            if g.state.announcing.is_none() {
                break;
            }
            choose(&mut g, |a| match a {
                Action::ChooseAdditionalCost { object } => costs.contains(&object.card),
                Action::ChooseCastCost { .. }
                | Action::BeginOrderedCosts
                | Action::FinishAdditionalCostGroup
                | Action::PayCosts { .. } => true,
                _ => false,
            });
        }
        settle(&mut g);
        assert!(g.on_battlefield(card), "{name}");
        assert_eq!(g.keywords(card), keyword);
        assert_eq!(g.object_view(card).tapped, name == "Headless Skaab");
        for id in costs {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        for id in [land, foreign] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn power_up_applies_once_and_adapt_checks_counters_on_resolution() {
    for name in [
        "Molly Hayes, Runaway",
        "Extremis Elite",
        "Temperamental Oozewagg",
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Battlefield);
        let top = g.top_library_card(P).unwrap();
        activate(
            &mut g,
            source,
            0,
            (name == "Extremis Elite").then_some(Target::Player(Q)),
        );
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
        if name == "Temperamental Oozewagg" {
            assert!(g.keywords(source).contains(Keywords::TRAMPLE));
            activate(&mut g, source, 0, None);
            assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
            let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
            g.state.objects[other as usize].counters.plus_one = 1;
            assert!(g.keywords(other).contains(Keywords::TRAMPLE));
        } else {
            reject(
                &mut g,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            if name == "Molly Hayes, Runaway" {
                assert_eq!(g.object_view(top).zone, Zone::Exile);
                act(&mut g, Action::PlayLand { card: top });
                assert!(g.on_battlefield(top));
            } else {
                assert_eq!(g.state.players[1].life, 19);
            }
        }
    }
}

#[test]
fn evasion_and_blocking_requirements_differ_for_a_lone_attacker() {
    for alone in [true, false] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Dream Prowler", Zone::Battlefield);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        act(&mut g, Action::Attack { card });
        if !alone {
            act(&mut g, Action::Attack { card: ally });
        }
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.can_block_pair(blocker, card), !alone);
    }
    for (a, b) in [
        ("Inescapable Brute", "Bear Cub"),
        ("Hill Giant", "Razorgrass Screen"),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, a, Zone::Battlefield);
        let blocker = put(&mut g, Q, b, Zone::Battlefield);
        assert_eq!(
            g.keywords(attacker).contains(Keywords::WITHER),
            a == "Inescapable Brute"
        );
        assert_eq!(
            g.keywords(blocker).contains(Keywords::DEFENDER),
            b == "Razorgrass Screen"
        );
        crate::flows::attack(&mut g, attacker);
        crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
        reject(&mut g, Action::FinishBlockers);
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn optional_landfall_damage_and_targeted_heroic_choose_live_recipients() {
    let mut g = scenario(P);
    put(&mut g, P, "Cosi's Ravager", Zone::Battlefield);
    let card = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card });
    choose_targets(&mut g, &[Target::Player(Q)]);
    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    let priest = put(&mut g, P, "Tethmos High Priest", Zone::Battlefield);
    let low = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let high = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(priest)));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(high),
        },
    );
    choose_targets(&mut g, &[Target::Card(low)]);
    settle(&mut g);
    assert!(g.on_battlefield(low));
}

#[test]
fn battle_cry_bonuses_only_other_attackers() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Kuldotha Ringleader", Zone::Battlefield);
    let attacking = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let initial = stats(&g, source);
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
    act(&mut g, Action::Attack { card: attacking });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert_eq!(stats(&g, source), initial);
    assert_eq!(stats(&g, attacking), (3, 2));
    assert_eq!(stats(&g, idle), (2, 2));
}

#[test]
fn arctic_merfolk_can_return_a_creature_to_be_kicked() {
    for kicked in [false, true] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Squire", Zone::Battlefield);
        let card = put(&mut g, P, "Arctic Merfolk", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseKicker { pay: kicked });
        if kicked {
            let object = g.object_ref(theirs);
            reject(&mut g, Action::ChooseAdditionalCost { object });
            let object = g.object_ref(own);
            apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(own).zone,
            if kicked {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert!(g.on_battlefield(card));
        assert_eq!(
            g.counter_count(card, CounterKind::PlusOne),
            if kicked { 1 } else { 0 }
        );
    }
}
