//! Pauper combat, modal, transformation and counterspell interactions.
use super::keywords::pass_pair;
use super::permanents::{activate, play, resolve_on};
use crate::flows::{
    apply_raw_and_index, attack, cast_x, choose_targets, choose_when_ready, spree, tokens,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn exiling_counterspells_enforce_spell_characteristics() {
    for name in ["Deny Existence", "Liquify"] {
        for (original, is_creature) in [("Hill Giant", true), ("Sacred Nectar", false)] {
            let mut g = scenario(Q);
            let subject = put(&mut g, Q, original, Zone::Hand);
            let card = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, subject, None);
            act(&mut g, Action::Pass);
            if is_creature == (name == "Deny Existence") {
                cast(&mut g, card, Some(Target::Spell(subject)));
                settle(&mut g);
                assert_eq!(g.object_view(subject).zone, Zone::Exile, "{name}");
            } else {
                reject(&mut g, Action::AnnounceCast { card });
            }
        }
    }
}
#[test]
fn tax_includes_wizards_or_matching_graveyard_cards_on_both_sides() {
    for (name, price) in [("Ixidor's Will", 4), ("Rune Snag", 6)] {
        let mut g = scenario(Q);
        for side in [P, Q] {
            put(&mut g, side, "Prodigal Sorcerer", Zone::Battlefield);
            put(&mut g, side, "Rune Snag", Zone::Graveyard);
            put(&mut g, side, "Grizzly Bears", Zone::Graveyard);
        }
        let unit = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, unit, None);
        act(&mut g, Action::Pass);
        cast(&mut g, card, Some(Target::Spell(unit)));
        g.state.players[1].mana = [0, 0, 0, 0, 0, price];
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, price - 1],
            },
        );
        let mut paid = g.clone();
        apply_raw_and_index(
            &mut paid,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, price],
            },
        );
        settle(&mut paid);
        assert!(paid.on_battlefield(unit));
        assert_eq!(paid.state.players[1].mana, [0; 6]);
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
    }
}
#[test]
fn excise_collects_x_from_the_attacking_creatures_controller() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut g, Q, "Excise", Zone::Hand);
    attack(&mut g, attacker);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [1, 0, 0, 0, 0, 3];
    cast_x(&mut g, card, 3, &[Target::Card(attacker)]);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(P));
    let mut paid = g.clone();
    reject(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    apply_raw_and_index(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(&mut paid);
    assert!(paid.on_battlefield(attacker));
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Exile);
}
#[test]
fn rhystic_lightning_offers_the_discount_to_the_affected_player() {
    for face in [true, false] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        let card = put(&mut g, P, "Rhystic Lightning", Zone::Hand);
        let target = if face {
            Target::Player(Q)
        } else {
            Target::Card(unit)
        };
        cast(&mut g, card, Some(target));
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        for (action, amount) in [
            (Action::DeclineResolutionMana, 4),
            (
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 2],
                },
                2,
            ),
        ] {
            let mut branch = g.clone();
            apply_raw_and_index(&mut branch, action);
            settle(&mut branch);
            assert_eq!(
                branch.state.players[1].life,
                if face { 20 - amount } else { 20 }
            );
            assert_eq!(
                branch.object_view(unit).damage,
                if face { 0 } else { amount }
            );
        }
    }
}
#[test]
fn damage_from_power_keeps_the_source_and_its_controller() {
    for (name, eldrazi, total) in [
        ("Horrific Assault", false, 3),
        ("Horrific Assault", true, 3),
        ("Combo Attack", false, 5),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        put(
            &mut g,
            if eldrazi { P } else { Q },
            "Eldrazi Devastator",
            Zone::Battlefield,
        );
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let mut list = vec![Target::Card(first)];
        if name == "Combo Attack" {
            list.push(Target::Card(second));
        }
        list.push(Target::Card(target));
        choose_targets(&mut g, &list);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(target).damage, total, "{name}");
        assert_eq!(g.object_view(first).damage, 0);
        assert_eq!(g.state.players[0].life, if eldrazi { 23 } else { 20 });
    }
}
#[test]
fn a_fight_can_have_a_preceding_power_check_or_a_death_trigger() {
    for (name, large) in [
        ("Ent's Fury", true),
        ("Ent's Fury", false),
        ("Time to Feed", true),
        ("Time to Feed", false),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let first = put(
            &mut g,
            P,
            if large { "Air Elemental" } else { "Hill Giant" },
            Zone::Battlefield,
        );
        let second = put(&mut g, Q, "Giant Spider", Zone::Battlefield);
        let feeds = name == "Time to Feed";
        act(&mut g, Action::AnnounceCast { card });
        let mut pair = [Target::Card(first), Target::Card(second)];
        if feeds {
            pair.reverse();
        }
        choose_targets(&mut g, &pair);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(first).damage, 2);
        assert_eq!(
            g.counter_count(first, CounterKind::PlusOne),
            u64::from(large && !feeds)
        );
        let base = if large { 4 } else { 3 };
        let bonus = if feeds {
            0
        } else if large {
            2
        } else {
            1
        };
        assert_eq!(stats(&g, first), (base + bonus, base + bonus));
        if feeds && !large {
            assert!(g.on_battlefield(second));
            assert_eq!(g.state.players[0].life, 20);
            resolve_on(&mut g, "Shock", second);
        }
        assert_eq!(g.object_view(second).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].life, if feeds { 23 } else { 20 });
        g.finish_cleanup();
        assert_eq!(
            stats(&g, first),
            (
                base + i128::from(large && !feeds),
                base + i128::from(large && !feeds)
            )
        );
    }
}
#[test]
fn a_mandatory_or_optional_second_target_is_distinct() {
    for (name, first, second, wrong) in [
        (
            "Ashes to Ashes",
            "Hill Giant",
            "Grizzly Bears",
            "Ornithopter",
        ),
        (
            "Relic Crush",
            "Manalith",
            "Goblin War Drums",
            "Grizzly Bears",
        ),
    ] {
        let mut g = scenario(P);
        let ashes = name == "Ashes to Ashes";
        let card = put(&mut g, P, name, Zone::Hand);
        let one = put(&mut g, P, first, Zone::Battlefield);
        let two = put(&mut g, Q, second, Zone::Battlefield);
        let other = put(&mut g, Q, wrong, Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(one),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(one),
            },
        );
        if ashes {
            reject(&mut g, Action::FinishTargets);
        } else {
            let mut fewer = g.clone();
            act(&mut fewer, Action::FinishTargets);
            pay(&mut fewer);
            settle(&mut fewer);
            assert_eq!(fewer.object_view(one).zone, Zone::Graveyard);
            assert!(fewer.on_battlefield(two));
        }
        choose_targets(&mut g, &[Target::Card(two)]);
        pay(&mut g);
        settle(&mut g);
        for id in [one, two] {
            assert_eq!(
                g.object_view(id).zone,
                if ashes { Zone::Exile } else { Zone::Graveyard }
            );
        }
        assert!(g.on_battlefield(other));
        assert_eq!(g.state.players[0].life, if ashes { 15 } else { 20 });
    }
}
#[test]
fn a_merfolk_may_be_both_targets_of_the_boon() {
    for extra in [false, true] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "River Heralds' Boon", Zone::Hand);
        let first = put(&mut g, Q, "Coral Merfolk", Zone::Battlefield);
        let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        if extra {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(first),
                },
            );
        } else {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.counter_count(first, CounterKind::PlusOne),
            1 + u64::from(extra)
        );
    }
}
#[test]
fn wither_and_bloom_has_a_sorcery_speed_second_use() {
    let mut g = scenario(P);
    let friend = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Wither and Bloom", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(foe)));
    settle(&mut g);
    for card in [foe, spell] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    let mut combat = g.clone();
    crate::flows::start_step(&mut combat, Step::BeginCombat);
    reject(
        &mut combat,
        Action::AnnounceActivate {
            card: spell,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut g, spell, 0, Some(Target::Card(friend)));
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.counter_count(friend, CounterKind::PlusOne), 1);
}
#[test]
fn far_wanderings_counts_the_graveyard_at_resolution() {
    for threshold in [false, true] {
        let mut g = scenario(P);
        for _ in 0..6 {
            put(&mut g, P, "Forest", Zone::Graveyard);
        }
        let spell = put(&mut g, P, "Far Wanderings", Zone::Hand);
        let lands = ["Island", "Swamp", "Mountain"].map(|n| put(&mut g, P, n, Zone::Library));
        let illegal = put(&mut g, P, "Hill Giant", Zone::Library);
        cast(&mut g, spell, None);
        if threshold {
            put(&mut g, P, "Shock", Zone::Graveyard);
        }
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: illegal });
        let n = if threshold { 3 } else { 1 };
        for &card in &lands[..n] {
            act(&mut g, Action::ChooseSearch { card });
        }
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        for (i, land) in lands.into_iter().enumerate() {
            assert_eq!(g.on_battlefield(land), i < n);
            if i < n {
                assert!(g.object_view(land).tapped);
            }
        }
    }
}
#[test]
fn orcish_medicine_grants_the_chosen_ability_before_amassing() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut g, P, "Orcish Medicine", Zone::Hand);
    cast(&mut g, card, Some(Target::Card(unit)));
    pass_pair(&mut g);
    for (index, keyword) in [(0, Keywords::LIFELINK), (1, Keywords::INDESTRUCTIBLE)] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseKeyword { index });
        settle(&mut child);
        assert_eq!(child.keywords(unit), keyword);
        let army = tokens(&child, P, Card::from_catalogue_id(15270));
        assert_eq!(army.len(), 1);
        assert_eq!(child.counter_count(army[0], CounterKind::PlusOne), 1);
        child.finish_cleanup();
        assert_eq!(child.keywords(unit), Keywords::NONE);
    }
}
#[test]
fn face_up_instruction_preserves_the_disguised_permanents_identity() {
    let mut g = scenario(Q);
    let original = put(&mut g, Q, "Riftburst Hellion", Zone::Hand);
    let disguised = announce_hand_disguise(&mut g, original);
    pay(&mut g);
    settle(&mut g);
    let unit = disguised.card;
    let exact = g.object_ref(unit);
    assert!(g.is_face_down(exact));
    let spell = put(&mut g, P, "Break Open", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, Some(Target::Card(unit)));
    choose_when_ready(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_ref(unit), exact);
    assert!(!g.is_face_down(exact));
    assert_eq!(stats(&g, unit), (6, 7));
    assert!(g.keywords(unit).contains(Keywords::REACH));
}
#[test]
fn base_changes_remove_abilities_but_leave_counters_in_place() {
    for (name, cost) in [
        ("Humble", 0),
        ("Ovinize", 0),
        ("Snakeform", 0),
        ("Snakeform", 1),
    ] {
        let mut g = scenario(P);
        let dragon = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        g.add_counter(dragon, CounterKind::PlusOne, 1);
        let spell = put(&mut g, P, name, Zone::Hand);
        let snake = name == "Snakeform";
        if snake {
            act(&mut g, Action::AnnounceCast { card: spell });
            act(&mut g, Action::ChooseSpellCost { cost });
            choose_targets(&mut g, &[Target::Card(dragon)]);
            pay(&mut g);
        } else {
            cast(&mut g, spell, Some(Target::Card(dragon)));
        }
        settle(&mut g);
        assert_eq!(
            stats(&g, dragon),
            if snake { (2, 2) } else { (1, 2) },
            "{name}"
        );
        assert_eq!(g.keywords(dragon), Keywords::NONE);
        assert_eq!(g.has_subtype(dragon, "Snake"), snake);
        assert_eq!(g.has_subtype(dragon, "Dragon"), !snake);
        assert_eq!(g.object_view(dragon).colors, if snake { 16 } else { 8 });
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if snake { 1 } else { 0 }
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, dragon), (6, 6));
        assert!(g.keywords(dragon).contains(Keywords::FLYING));
        assert!(g.has_subtype(dragon, "Dragon") && !g.has_subtype(dragon, "Snake"));
        assert_eq!(g.object_view(dragon).colors, 8);
    }
}
#[test]
fn temporary_flying_forms_preserve_card_types_and_add_characteristics() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    resolve_on(&mut g, "Hydroform", land);
    assert_eq!(stats(&g, land), (3, 3));
    assert_eq!(g.object_view(land).kinds & 3, 3);
    assert!(g.has_subtype(land, "Elemental") && g.has_subtype(land, "Forest"));
    assert!(g.keywords(land).contains(Keywords::FLYING));
    g.finish_cleanup();
    assert_eq!(g.object_view(land).kinds & 3, 2);
    assert!(!g.has_subtype(land, "Elemental"));
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let wings = put(&mut g, P, "Wings of Velis Vel", Zone::Hand);
    assert!(g.has_subtype(wings, "Merfolk") && g.has_subtype(wings, "Dragon"));
    cast(&mut g, wings, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    assert!(g.keywords(bear).contains(Keywords::FLYING));
    assert!(g.has_subtype(bear, "Merfolk") && g.has_subtype(bear, "Dragon"));
    g.finish_cleanup();
    assert!(!g.has_subtype(bear, "Dragon"));
    for pick in [0, 2] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Phantasmal Form", Zone::Hand);
        let units = [
            put(&mut g, P, "Grizzly Bears", Zone::Battlefield),
            put(&mut g, Q, "Hill Giant", Zone::Battlefield),
        ];
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &units.map(Target::Card)[..pick]);
        pay(&mut g);
        settle(&mut g);
        for (id, color, subtype) in [(units[0], 16, "Bear"), (units[1], 8, "Giant")] {
            assert!(g.has_subtype(id, subtype));
            assert_eq!(g.has_subtype(id, "Illusion"), pick > 0);
            assert_eq!(
                g.object_view(id).colors,
                if pick > 0 { color | 2 } else { color }
            );
            assert_eq!(g.keywords(id).contains(Keywords::FLYING), pick > 0);
            if pick > 0 {
                assert_eq!(stats(&g, id), (3, 3));
            }
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        g.finish_cleanup();
        assert_eq!(stats(&g, units[0]), (2, 2));
        assert!(!g.has_subtype(units[0], "Illusion"));
    }
}
#[test]
fn psychotic_fury_requires_a_creature_of_at_least_two_colors() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Psychotic Fury", Zone::Hand);
    let colorless = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let mono = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let multi = put(&mut g, Q, "Goblin Electromancer", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card });
    for id in [mono, colorless] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(multi)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(multi).contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.finish_cleanup();
    assert!(!g.keywords(multi).contains(Keywords::DOUBLE_STRIKE));
}
#[test]
fn charm_modes_apply_only_the_chosen_action() {
    for name in ["Hope Charm", "Emerald Charm"] {
        for mode in 0..3 {
            let mut g = scenario(P);
            let unit = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
            let aura = play(&mut g, "Holy Strength", Some(Target::Card(unit)));
            let anthem = put(&mut g, P, "Goblin War Drums", Zone::Battlefield);
            let land = put(&mut g, Q, "Forest", Zone::Battlefield);
            g.state.objects[land as usize].tapped = true;
            let spell = put(&mut g, P, name, Zone::Hand);
            let hope = name == "Hope Charm";
            let target = match (hope, mode) {
                (true, 0) | (false, 2) => Target::Card(unit),
                (true, 1) => Target::Player(Q),
                (true, 2) => Target::Card(aura),
                (false, 0) => Target::Card(land),
                _ => Target::Card(anthem),
            };
            act(&mut g, Action::AnnounceCast { card: spell });
            act(&mut g, Action::ChooseMode { mode });
            if target == Target::Card(aura) {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(anthem),
                    },
                );
            }
            if target == Target::Card(anthem) {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(aura),
                    },
                );
            }
            choose_targets(&mut g, &[target]);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.on_battlefield(aura), !(hope && mode == 2));
            assert_eq!(g.on_battlefield(anthem), hope || mode != 1);
            assert_eq!(g.object_view(land).tapped, hope || mode != 0);
            assert_eq!(
                g.state.players[1].life,
                if hope && mode == 1 { 22 } else { 20 }
            );
            assert_eq!(
                g.keywords(unit).contains(Keywords::FIRST_STRIKE),
                hope && mode == 0
            );
            assert_eq!(
                g.keywords(unit).contains(Keywords::FLYING),
                hope || mode != 2
            );
            g.finish_cleanup();
            assert!(g.keywords(unit).contains(Keywords::FLYING));
            assert!(!g.keywords(unit).contains(Keywords::FIRST_STRIKE));
        }
    }
}
#[test]
fn global_modes_select_the_correct_creature_group_or_players() {
    for name in ["Hurly-Burly", "Your Temple Is Under Attack"] {
        let temple = name == "Your Temple Is Under Attack";
        for mode in 0..2 {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            let teams = [P, Q].map(|side| {
                [
                    put(&mut g, side, "Grizzly Bears", Zone::Battlefield),
                    put(&mut g, side, "Shivan Dragon", Zone::Battlefield),
                ]
            });
            let deal = temple && mode == 1;
            let both = [Target::Player(Q)];
            spree(&mut g, card, mode, if deal { &both } else { &[] });
            settle(&mut g);
            for (side, team) in teams.into_iter().enumerate() {
                for (flying, unit) in team.into_iter().enumerate() {
                    assert_eq!(
                        g.object_view(unit).damage,
                        i128::from(!temple && flying == usize::from(mode))
                    );
                    assert_eq!(
                        g.keywords(unit).contains(Keywords::INDESTRUCTIBLE),
                        temple && side == 0 && !deal
                    );
                }
                assert_eq!(
                    g.state.players[side].cards_drawn_this_turn,
                    if deal { 2 } else { 0 }
                );
            }
            g.finish_cleanup();
            assert!(!g.keywords(teams[0][0]).contains(Keywords::INDESTRUCTIBLE));
        }
    }
}
#[test]
fn blink_effects_check_the_returned_permanent_and_drop_old_counters() {
    for spirit in [true, false] {
        let mut g = scenario(P);
        let friend = put(
            &mut g,
            P,
            if spirit {
                "Lantern Kami"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let prior = g.object_ref(friend);
        g.add_counter(friend, CounterKind::PlusOne, 3);
        resolve_on(&mut g, "Essence Flux", friend);
        assert_ne!(g.object_ref(friend), prior);
        assert!(g.on_battlefield(friend));
        assert_eq!(
            g.counter_count(friend, CounterKind::PlusOne),
            u64::from(spirit)
        );
    }
    for mode in 0..3 {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Settle Beyond Reality", Zone::Hand);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let foe = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let prior = g.object_ref(ally);
        g.add_counter(ally, CounterKind::PlusOne, 2);
        let mut list = vec![];
        if mode != 1 {
            list.push(Target::Card(foe));
        }
        if mode != 0 {
            list.push(Target::Card(ally));
        }
        spree(&mut g, card, mode, &list);
        settle(&mut g);
        assert_eq!(
            g.object_view(foe).zone,
            if mode == 1 {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert!(g.on_battlefield(ally));
        assert_eq!(g.object_ref(ally) == prior, mode == 0);
        assert_eq!(
            g.counter_count(ally, CounterKind::PlusOne),
            if mode == 0 { 2 } else { 0 }
        );
    }
}
#[test]
fn unagi_draws_at_most_once_for_controlled_aquatic_permanents() {
    for have in [false, true] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Frilled Sea Serpent", Zone::Battlefield);
        if have {
            put(&mut g, P, "Universal Automaton", Zone::Battlefield);
        }
        let (power, toughness) = stats(&g, unit);
        resolve_on(&mut g, "Unagi's Spray", unit);
        assert_eq!(stats(&g, unit), (power - 4, toughness));
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if have { 1 } else { 0 }
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (power, toughness));
    }
}
#[test]
fn waxing_moon_can_transform_a_werewolf_or_just_grant_trample() {
    for transform in [false, true] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Delver of Secrets", Zone::Battlefield);
        let friend = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, Q, "Universal Automaton", Zone::Battlefield);
        resolve_on(&mut g, "Wings of Velis Vel", unit);
        let card = put(&mut g, P, "Waxing Moon", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        for id in [friend, other] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        if transform {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(unit),
                },
            );
        } else {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        settle(&mut g);
        assert!(g.keywords(unit).contains(Keywords::TRAMPLE));
        assert!(g.keywords(friend).contains(Keywords::TRAMPLE));
        assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), if transform { (3, 2) } else { (1, 1) });
        assert!(!g.keywords(friend).contains(Keywords::TRAMPLE));
    }
}
