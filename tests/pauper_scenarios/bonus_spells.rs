//! Pauper spells with alternate uses in hand and optional casting costs.
use super::keywords::{pay_activation, triggered};
use crate::flows::{apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn basic_landcycling_searches_for_a_basic_instead_of_drawing() {
    for (name, payment) in [
        ("Absorb Vis", [0, 0, 1, 0, 0, 1]),
        ("Gleam of Resistance", [1, 0, 0, 0, 0, 1]),
        ("Colossal Collision", [0, 0, 0, 0, 0, 2]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let mut search = g.clone();
        let nonbasic = put(&mut search, P, "Evolving Wilds", Zone::Library);
        let land = put(&mut search, P, "Plains", Zone::Library);
        pay_activation(&mut search, card, 0, payment, None);
        crate::flows::checkpoint(&mut search, Action::ChooseSearch { card: land });
        reject(&mut search, Action::ChooseSearch { card: nonbasic });
        act(&mut search, Action::ChooseSearch { card: land });
        if search.legal_actions().contains(&Action::FinishSearch) {
            act(&mut search, Action::FinishSearch);
        }
        settle(&mut search);
        assert_eq!(search.object_view(land).zone, Zone::Hand);
        assert_eq!(search.object_view(card).zone, Zone::Graveyard);
        assert_eq!(search.state.players[0].cards_drawn_this_turn, 0);

        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.state.objects[ally as usize].tapped = true;
        match name {
            "Absorb Vis" => cast(&mut g, card, Some(Target::Player(Q))),
            "Gleam of Resistance" => cast(&mut g, card, None),
            _ => announce(&mut g, card, &[Target::Card(ally), Target::Card(enemy)]),
        }
        settle(&mut g);
        match name {
            "Absorb Vis" => {
                assert_eq!((g.state.players[0].life, g.state.players[1].life), (24, 16))
            }
            "Gleam of Resistance" => {
                assert_eq!(stats(&g, ally), (3, 4));
                assert_eq!(stats(&g, enemy), (3, 3));
                assert!(!g.object_view(ally).tapped);
            }
            _ => {
                assert_eq!(g.counter_count(ally, CounterKind::PlusOne), 1);
                assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
                assert_eq!(g.object_view(ally).damage, 0);
            }
        }
    }
}
#[test]
fn cycling_a_fog_preserves_combat_damage() {
    for (name, generic) in [("Angelsong", 2), ("Lull", 2), ("Haze of Pollen", 3)] {
        for cycle in [true, false] {
            let mut g = scenario(P);
            let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let spell = put(&mut g, P, name, Zone::Hand);
            if cycle {
                pay_activation(&mut g, spell, 0, [0, 0, 0, 0, 0, generic], None);
            } else {
                cast(&mut g, spell, None);
            }
            settle(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, u64::from(cycle));
            crate::flows::attack(&mut g, unit);
            crate::flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
            assert_eq!(g.state.players[1].life, if cycle { 18 } else { 20 });
        }
    }
}
#[test]
fn cycling_then_flashback_and_reanimation_keep_zones_distinct() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let big = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let opposing = put(&mut g, Q, "Squire", Zone::Graveyard);
    let spell = put(&mut g, P, "Unearth", Zone::Hand);
    let cry = put(&mut g, P, "Marshaling Cry", Zone::Hand);
    let mut cycled = g.clone();
    pay_activation(&mut cycled, spell, 0, [0, 0, 0, 0, 0, 2], None);
    settle(&mut cycled);
    assert_eq!(cycled.object_view(unit).zone, Zone::Graveyard);
    assert_eq!(cycled.state.players[0].cards_drawn_this_turn, 1);
    act(&mut g, Action::AnnounceCast { card: spell });
    for card in [opposing, big] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(unit)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(unit));
    for flashback in [true, false] {
        let mut branch = g.clone();
        if flashback {
            pay_activation(&mut branch, cry, 0, [0, 0, 0, 0, 0, 2], None);
            settle(&mut branch);
            assert_eq!(branch.state.players[0].cards_drawn_this_turn, 1);
            branch.state.players[0].mana = [1, 0, 0, 0, 0, 3];
            act(&mut branch, Action::AnnounceFlashback { card: cry });
            super::sacrifices::pay_flashback(&mut branch, &[]);
        } else {
            cast(&mut branch, cry, None);
        }
        settle(&mut branch);
        assert_eq!(stats(&branch, unit), (3, 3));
        assert!(branch.keywords(unit).contains(Keywords::VIGILANCE));
        assert_eq!(
            branch.object_view(cry).zone,
            if flashback {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}
#[test]
fn a_cycled_spell_targets_on_its_trigger_and_resolves_before_the_draw() {
    for (name, payment, optional) in [
        ("Primal Boost", [0, 0, 0, 0, 1, 2], true),
        ("Resounding Roar", [1, 0, 0, 1, 1, 5], false),
        ("Solar Blast", [0, 0, 0, 2, 0, 1], true),
        ("Resounding Thunder", [0, 0, 1, 1, 1, 5], false),
        ("Renewed Faith", [1, 0, 0, 0, 0, 1], true),
        ("Resounding Scream", [0, 1, 1, 1, 0, 5], false),
    ] {
        for cycle in [false, true] {
            let mut g = scenario(P);
            let spell = put(&mut g, P, name, Zone::Hand);
            let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            for _ in 0..3 {
                put(&mut g, Q, "Forest", Zone::Hand);
            }
            let target = match name {
                "Primal Boost" | "Resounding Roar" => Some(Target::Card(unit)),
                "Renewed Faith" => None,
                _ => Some(Target::Player(Q)),
            };
            if cycle {
                pay_activation(&mut g, spell, 0, payment, None);
                assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
                if let Some(t) = target {
                    crate::flows::checkpoint(&mut g, Action::ChooseTarget { target: t });
                    choose_targets(&mut g, &[t]);
                }
                if optional {
                    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
                }
                crate::flows::advance(&mut g, |g| {
                    g.state.pending == Pending::Priority
                        && g.state.stack.len() == 1
                        && g.state.resolving.is_none()
                });
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
            } else {
                cast(&mut g, spell, target);
                settle(&mut g);
            }
            match name {
                "Primal Boost" => assert_eq!(stats(&g, unit), if cycle { (3, 3) } else { (6, 6) }),
                "Resounding Roar" => {
                    assert_eq!(stats(&g, unit), if cycle { (8, 8) } else { (5, 5) })
                }
                "Solar Blast" => assert_eq!(g.state.players[1].life, if cycle { 19 } else { 17 }),
                "Resounding Thunder" => {
                    assert_eq!(g.state.players[1].life, if cycle { 14 } else { 17 })
                }
                "Renewed Faith" => assert_eq!(g.state.players[0].life, if cycle { 22 } else { 26 }),
                _ => assert_eq!(g.hand_count(Q), if cycle { 1 } else { 2 }),
            }
            settle(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, u64::from(cycle));
        }
    }
}
#[test]
fn cycling_changes_how_many_permanents_are_tapped_returned_or_exiled() {
    for (name, payment) in [
        ("Choking Tethers", [0, 1, 0, 0, 0, 1]),
        ("Resounding Wave", [1, 1, 1, 0, 0, 5]),
        ("Resounding Silence", [1, 1, 0, 0, 1, 5]),
    ] {
        for cycle in [false, true] {
            let mut g = scenario(P);
            let spell = put(&mut g, P, name, Zone::Hand);
            let units = [0; 5].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
            if name == "Resounding Silence" {
                crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
                for &card in &units[..2] {
                    act(&mut g, Action::Attack { card });
                }
                act(&mut g, Action::FinishAttackers);
                g.state.players[0].mana = [8; 6];
            }
            let count = match (name, cycle) {
                ("Choking Tethers", false) => 4,
                ("Choking Tethers", true) => 1,
                (_, true) => 2,
                _ => 1,
            };
            let targets = units.map(Target::Card);
            if cycle {
                pay_activation(&mut g, spell, 0, payment, None);
                triggered(&mut g, &targets[..count]);
            } else {
                announce(&mut g, spell, &targets[..count]);
                settle(&mut g);
            }
            for (i, id) in units.into_iter().enumerate() {
                match name {
                    "Choking Tethers" => assert_eq!(g.object_view(id).tapped, i < count),
                    "Resounding Silence" => assert_eq!(
                        g.object_view(id).zone,
                        if i < count {
                            Zone::Exile
                        } else {
                            Zone::Battlefield
                        }
                    ),
                    _ => assert_eq!(
                        g.object_view(id).zone,
                        if i < count {
                            Zone::Hand
                        } else {
                            Zone::Battlefield
                        }
                    ),
                }
            }
            assert_eq!(g.state.players[0].cards_drawn_this_turn, u64::from(cycle));
        }
    }
}
pub(super) fn kicker(g: &mut Game, name: &str, kicked: bool, targets: &[Target], lands: &[CardId]) {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    if matches!(g.state.pending, Pending::Targets { .. }) {
        choose_targets(g, targets);
    }
    apply_raw_and_index(g, Action::ChooseKicker { pay: kicked });
    if matches!(g.state.pending, Pending::Targets { .. }) {
        choose_targets(g, targets);
    }
    for _ in 0..16 {
        if g.state.announcing.is_none() {
            break;
        }
        choose(g, |action| match action {
            Action::ChooseAdditionalCost { object } => lands.contains(&object.card),
            Action::BeginOrderedCosts
            | Action::ChooseCastCost { .. }
            | Action::FinishAdditionalCostGroup
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    for &id in lands {
        assert_eq!(
            g.object_view(id).zone,
            if kicked {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
#[test]
fn kicker_changes_the_pump_or_grants_lifelink() {
    for name in ["Explosive Growth", "Vampire's Bite"] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            kicker(&mut g, name, paid, &[Target::Card(unit)], &[]);
            settle(&mut g);
            let bite = name == "Vampire's Bite";
            assert_eq!(
                stats(&g, unit),
                if bite {
                    (5, 2)
                } else if paid {
                    (7, 7)
                } else {
                    (4, 4)
                }
            );
            assert_eq!(g.keywords(unit).contains(Keywords::LIFELINK), bite && paid);
            g.finish_cleanup();
            assert_eq!(stats(&g, unit), (2, 2));
            assert_eq!(g.keywords(unit), Keywords::NONE);
        }
    }
}
#[test]
fn savage_offensive_and_strength_of_night_apply_to_the_right_team() {
    for name in ["Savage Offensive", "Strength of Night"] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let own = put(&mut g, P, "Walking Corpse", Zone::Battlefield);
            let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let other = put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
            kicker(&mut g, name, paid, &[], &[]);
            settle(&mut g);
            let savage = name == "Savage Offensive";
            let base = if !savage || paid { 3 } else { 2 };
            assert_eq!(stats(&g, bear), (base, base));
            assert_eq!(
                stats(&g, own),
                if !savage && paid {
                    (5, 5)
                } else {
                    (base, base)
                }
            );
            for c in [own, bear] {
                assert_eq!(g.keywords(c).contains(Keywords::FIRST_STRIKE), savage);
            }
            assert_eq!(stats(&g, other), (2, 2));
            assert_eq!(g.keywords(other), Keywords::NONE);
        }
    }
}
#[test]
fn kicker_draws_after_destroying_a_legal_artifact_or_enchantment() {
    for paid in [false, true] {
        let mut g = scenario(P);
        let target = put(
            &mut g,
            Q,
            if paid { "Manalith" } else { "Goblin War Drums" },
            Zone::Battlefield,
        );
        kicker(
            &mut g,
            "Dismantling Blow",
            paid,
            &[Target::Card(target)],
            &[],
        );
        let mut lost = g.clone();
        lost.move_object(target, Zone::Exile);
        settle(&mut lost);
        assert_eq!(lost.hand_count(P), 0);
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        assert_eq!(g.hand_count(P), if paid { 2 } else { 0 });
    }
}
#[test]
fn kicker_changes_discard_counts_or_adds_an_opposing_target() {
    for name in ["Hypnotic Cloud", "Bog Down", "Probe"] {
        for paid in [false, true] {
            let mut g = scenario(P);
            for _ in 0..4 {
                put(&mut g, Q, "Forest", Zone::Hand);
            }
            let lands = if name == "Bog Down" {
                [0; 2]
                    .map(|_| put(&mut g, P, "Island", Zone::Battlefield))
                    .to_vec()
            } else {
                vec![]
            };
            let probe = name == "Probe";
            let targets = &[Target::Player(Q)][..usize::from(!probe || paid)];
            kicker(&mut g, name, paid, targets, &lands);
            triggered(&mut g, &[]);
            let discards = match name {
                "Probe" => {
                    if paid {
                        2
                    } else {
                        0
                    }
                }
                _ if paid => 3,
                "Bog Down" => 2,
                _ => 1,
            };
            assert_eq!(g.hand_count(Q), 4 - discards);
            assert_eq!(g.hand_count(P), usize::from(probe));
            assert_eq!(
                g.state.players[0].cards_drawn_this_turn,
                if probe { 3 } else { 0 }
            );
        }
    }
}
#[test]
fn a_second_distinct_target_is_announced_only_when_kicked() {
    for (name, num_lands) in [
        ("Dwarven Landslide", 1),
        ("Magma Burst", 2),
        ("Jilt", 0),
        ("Rushing River", 1),
    ] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let lands: Vec<_> = (0..num_lands)
                .map(|_| put(&mut g, P, "Forest", Zone::Battlefield))
                .collect();
            let [a, b] = [0; 2].map(|_| {
                put(
                    &mut g,
                    Q,
                    if name == "Dwarven Landslide" {
                        "Island"
                    } else {
                        "Shivan Dragon"
                    },
                    Zone::Battlefield,
                )
            });
            let targets = [Target::Card(a), Target::Card(b)];
            kicker(
                &mut g,
                name,
                paid,
                &targets[..1 + usize::from(paid)],
                &lands,
            );
            if paid {
                let mut copy = g.clone();
                copy.move_object(a, Zone::Exile);
                settle(&mut copy);
                assert!(copy.object_view(b).damage > 0 || !copy.on_battlefield(b));
            }
            settle(&mut g);
            for (unit, second) in [(a, false), (b, true)] {
                if second && !paid {
                    assert!(g.on_battlefield(unit));
                    assert_eq!(g.object_view(unit).damage, 0);
                    continue;
                }
                match name {
                    "Dwarven Landslide" => assert_eq!(g.object_view(unit).zone, Zone::Graveyard),
                    "Magma Burst" => assert_eq!(g.object_view(unit).damage, 3),
                    "Jilt" if second => assert_eq!(g.object_view(unit).damage, 2),
                    _ => assert_eq!(g.object_view(unit).zone, Zone::Hand),
                }
            }
        }
    }
}
#[test]
fn teamwork_taps_creatures_as_a_cost_and_rewards_the_cast() {
    for name in ["Beast Mode", "Heroic Teamwork"] {
        for paid in [false, true] {
            let mut g = scenario(P);
            let beast = name == "Beast Mode";
            let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let second = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let helper = put(
                &mut g,
                P,
                if beast { "Squire" } else { "Hill Giant" },
                Zone::Battlefield,
            );
            let card = put(&mut g, P, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card });
            apply_raw_and_index(&mut g, Action::ChooseTeamwork { pay: paid });
            let targets = [Target::Card(first), Target::Card(second)];
            choose_targets(&mut g, &targets[..if beast { 1 } else { 2 }]);
            for _ in 0..8 {
                match g.state.pending {
                    Pending::CastCosts { .. } => {
                        choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }))
                    }
                    Pending::TeamworkPayment { .. } => {
                        let object = g.object_ref(helper);
                        apply_raw_and_index(&mut g, Action::ChooseTeammate { object });
                        act(&mut g, Action::FinishTeamwork);
                    }
                    Pending::PayCosts { .. } => pay(&mut g),
                    Pending::Priority => break,
                    ref choice => panic!("unexpected teamwork payment {choice:?}"),
                }
            }
            assert_eq!(g.object_view(helper).tapped, paid);
            settle(&mut g);
            assert_eq!(g.hand_count(P), usize::from(paid && !beast));
            assert_eq!(g.keywords(first).contains(Keywords::TRAMPLE), beast);
            if beast {
                assert_eq!(stats(&g, first), if paid { (5, 5) } else { (4, 4) });
                assert_eq!(stats(&g, second), (2, 2));
            } else {
                for unit in [first, second] {
                    assert_eq!(stats(&g, unit), (4, 3));
                }
            }
            g.finish_cleanup();
            assert_eq!(
                stats(&g, first),
                if beast && paid { (3, 3) } else { (2, 2) }
            );
        }
    }
}
