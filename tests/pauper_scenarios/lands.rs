//! The lands in the Pauper import exercise their printed mana abilities, costs and triggers.
use crate::flows::{
    TREASURE, advance, announce_activation, apply_raw_and_index, attack, choose_targets, tokens,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const B: Mana = [0, 0, 1, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];
const C: Mana = [0, 0, 0, 0, 0, 1];

fn play(g: &mut Game, name: &str, tapped: bool) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::PlayLand { card });
    assert!(g.on_battlefield(card), "{name}");
    assert_eq!(g.object_view(card).tapped, tapped, "{name}");
    card
}

fn resolve_one(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn check_mana(g: &Game, land: CardId, expected: &[Mana]) {
    let mut ready = g.clone();
    ready.state.players[0].mana = [0; 6];
    let name = ready.object_view(land).card.name();
    if ready.object_view(land).tapped {
        assert!(
            !ready
                .legal_actions()
                .iter()
                .any(|a| matches!(a, Action::ActivateMana{ card,.. } if *card == land)),
            "{name}"
        );
        ready.untap_objects(&[land], untap_rules::UntapCause::Effect);
    }
    let outputs: Vec<_> = ready
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::ActivateMana {
                card,
                ability: 0,
                production,
                ..
            } if card == land => Some((a, production)),
            _ => None,
        })
        .collect();
    assert_eq!(outputs.len(), expected.len(), "{name}");
    for &color in expected {
        let mut branch = ready.clone();
        let action = outputs
            .iter()
            .find(|(_, production)| *production == color)
            .unwrap_or_else(|| panic!("missing {color:?} on {name}"));
        act(&mut branch, action.0.clone());
        assert_eq!(branch.state.players[0].mana, color, "{name}");
        assert!(branch.object_view(land).tapped);
    }
}

#[test]
fn artifact_lands_have_their_printed_entry_mana_and_indestructibility() {
    let cases: &[(&str, &[Mana])] = &[
        ("Ancient Den", &[W]),
        ("Seat of the Synod", &[U]),
        ("Vault of Whispers", &[B]),
        ("Great Furnace", &[R]),
        ("Darksteel Citadel", &[C]),
        ("Darkmoss Bridge", &[B, G]),
        ("Drossforge Bridge", &[B, R]),
        ("Goldmire Bridge", &[W, B]),
        ("Mistvault Bridge", &[U, B]),
        ("Razortide Bridge", &[W, U]),
        ("Rustvale Bridge", &[R, W]),
        ("Silverbluff Bridge", &[U, R]),
        ("Slagwoods Bridge", &[R, G]),
        ("Tanglepool Bridge", &[G, U]),
        ("Thornglint Bridge", &[G, W]),
    ];
    for &(name, outputs) in cases {
        let mut g = scenario(P);
        let indestructible = outputs.len() == 2 || name == "Darksteel Citadel";
        let land = play(&mut g, name, outputs.len() == 2);
        assert_eq!(g.object_view(land).kinds, 2 | 16);
        assert_eq!(g.object_view(land).colors, 0);
        assert_eq!(
            g.keywords(land).contains(Keywords::INDESTRUCTIBLE),
            indestructible
        );
        check_mana(&g, land, outputs);
        let spell = put(&mut g, P, "Disenchant", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(land)));
        settle(&mut g);
        assert_eq!(g.on_battlefield(land), indestructible, "{name}");
    }
}

#[test]
fn bounce_lands_allow_self_or_another_land_and_produce_both_colors() {
    for (name, pair) in [
        ("Azorius Chancery", [1, 1, 0, 0, 0, 0]),
        ("Dimir Aqueduct", [0, 1, 1, 0, 0, 0]),
        ("Rakdos Carnarium", [0, 0, 1, 1, 0, 0]),
        ("Gruul Turf", [0, 0, 0, 1, 1, 0]),
        ("Selesnya Sanctuary", [1, 0, 0, 0, 1, 0]),
        ("Orzhov Basilica", [1, 0, 1, 0, 0, 0]),
        ("Izzet Boilerworks", [0, 1, 0, 1, 0, 0]),
        ("Golgari Rot Farm", [0, 0, 1, 0, 1, 0]),
        ("Boros Garrison", [1, 0, 0, 1, 0, 0]),
        ("Simic Growth Chamber", [0, 1, 0, 0, 1, 0]),
    ] {
        let mut g = scenario(P);
        let ours = put(&mut g, P, "Plains", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Forest", Zone::Battlefield);
        let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let land = play(&mut g, name, true);
        resolve_one(&mut g);
        for invalid in [theirs, creature] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        for id in [land, ours] {
            let mut child = g.clone();
            let object = g.object_ref(id);
            apply_raw_and_index(&mut child, Action::ChooseEffectObject { object });
            settle(&mut child);
            assert_eq!(child.object_view(id).zone, Zone::Hand);
            if id == ours {
                check_mana(&child, land, &[pair]);
            }
        }
    }
}

#[test]
fn sacrificial_lands_offer_a_separate_burst_or_any_color() {
    let cases: &[(&str, Mana, &[Mana])] = &[
        ("Abandoned Outpost", W, &[W, U, B, R, G]),
        ("Seafloor Debris", U, &[W, U, B, R, G]),
        ("Bog Wreckage", B, &[W, U, B, R, G]),
        ("Ravaged Highlands", R, &[W, U, B, R, G]),
        ("Timberland Ruins", G, &[W, U, B, R, G]),
        ("Ancient Spring", U, &[[1, 0, 1, 0, 0, 0]]),
        ("Geothermal Crevice", R, &[[0, 0, 1, 0, 1, 0]]),
        ("Irrigation Ditch", W, &[[0, 1, 0, 0, 1, 0]]),
        ("Sulfur Vent", B, &[[0, 1, 0, 1, 0, 0]]),
        ("Tinder Farm", G, &[[1, 0, 0, 1, 0, 0]]),
    ];
    for &(name, color, options) in cases {
        let mut g = scenario(P);
        let land = play(&mut g, name, true);
        check_mana(&g, land, &[color]);
        g.untap_objects(&[land], untap_rules::UntapCause::Effect);
        g.state.players[0].mana = [0; 6];
        let burst = |production| Action::ActivateMana {
            card: land,
            ability: 1,
            production,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        reject(&mut g, burst(C));
        for &output in options {
            let mut child = g.clone();
            apply_raw_and_index(&mut child, burst(output));
            assert!(child.state.stack.is_empty());
            assert_eq!(child.object_view(land).zone, Zone::Graveyard);
            assert_eq!(child.state.players[0].mana, output);
        }
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn cycle(name: &str, ability: u16, payment: Mana) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Hand);
    let draw = put(&mut g, P, "Island", Zone::Library);
    let mut short = payment;
    *short.iter_mut().find(|x| **x > 0).unwrap() -= 1;
    g.state.players[0].mana = short;
    reject(&mut g, activation(card, ability));
    g.state.players[0].mana = payment;
    announce_activation(&mut g, card, ability);
    act(&mut g, Action::PayCosts { payment });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(draw).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Hand, "{name}");
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn cycling_lands_can_be_played_or_discarded_for_the_exact_cost() {
    for (color, colored, generic, desert) in [
        (
            W,
            "Secluded Steppe",
            "Drifting Meadow",
            "Desert of the True",
        ),
        (U, "Lonely Sandbar", "Remote Isle", "Desert of the Mindful"),
        (B, "Barren Moor", "Polluted Mire", "Desert of the Glorified"),
        (
            R,
            "Forgotten Cave",
            "Smoldering Crater",
            "Desert of the Fervent",
        ),
        (
            G,
            "Tranquil Thicket",
            "Slippery Karst",
            "Desert of the Indomitable",
        ),
    ] {
        let mut desert_cost = color;
        desert_cost[5] = 1;
        for (name, payment) in [
            (colored, color),
            (generic, [0, 0, 0, 0, 0, 2]),
            (desert, desert_cost),
        ] {
            let mut g = scenario(P);
            let land = play(&mut g, name, true);
            assert_eq!(g.has_subtype(land, "Desert"), name == desert);
            check_mana(&g, land, &[color]);
            cycle(name, 1, payment);
        }
    }
}

#[test]
fn search_lands_pay_their_exact_cost_then_search_privately_for_basic_types() {
    for (name, cost, types) in [
        ("Bant Panorama", 1, [1, 1, 0, 0, 1, 0]),
        ("Esper Panorama", 1, [1, 1, 1, 0, 0, 0]),
        ("Grixis Panorama", 1, [0, 1, 1, 1, 0, 0]),
        ("Jund Panorama", 1, [0, 0, 1, 1, 1, 0]),
        ("Naya Panorama", 1, [1, 0, 0, 1, 1, 0]),
        ("Bountiful Landscape", 0, [0, 1, 0, 1, 1, 0]),
        ("Contaminated Landscape", 0, [1, 1, 1, 0, 0, 0]),
        ("Deceptive Landscape", 0, [1, 0, 1, 0, 1, 0]),
        ("Foreboding Landscape", 0, [0, 1, 1, 0, 1, 0]),
        ("Perilous Landscape", 0, [1, 1, 0, 1, 0, 0]),
        ("Seething Landscape", 0, [0, 1, 1, 1, 0, 0]),
        ("Shattered Landscape", 0, [1, 0, 1, 1, 0, 0]),
        ("Sheltering Landscape", 0, [1, 0, 0, 1, 1, 0]),
        ("Tranquil Landscape", 0, [1, 1, 0, 0, 1, 0]),
        ("Twisted Landscape", 0, [0, 0, 1, 1, 1, 0]),
        ("Terminal Moraine", 2, [1, 1, 1, 1, 1, 1]),
        ("Warped Landscape", 2, [1, 1, 1, 1, 1, 1]),
    ] {
        let mut g = scenario(P);
        let land = play(&mut g, name, false);
        check_mana(&g, land, &[C]);
        let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes"]
            .map(|s| put(&mut g, P, s, Zone::Library));
        let nonbasic = put(&mut g, P, "Jetmir's Garden", Zone::Library);
        let enemy = put(&mut g, Q, "Plains", Zone::Library);
        if cost > 0 {
            g.state.players[0].mana = [0, 0, 0, 0, 0, cost - 1];
            reject(&mut g, activation(land, 1));
        } else {
            cycle(name, 2, types);
        }
        g.state.players[0].mana = [0, 0, 0, 0, 0, cost];
        announce_activation(&mut g, land, 1);
        pay(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        resolve_one(&mut g);
        assert!(g.observe(P).search_choice.is_some());
        assert!(g.observe(Q).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: nonbasic });
        reject(&mut g, Action::ChooseSearch { card: enemy });
        for (allowed, card) in types.into_iter().zip(basics) {
            if allowed == 0 {
                reject(&mut g, Action::ChooseSearch { card });
                continue;
            }
            let mut child = g.clone();
            act(&mut child, Action::ChooseSearch { card });
            if child.legal_actions().contains(&Action::FinishSearch) {
                act(&mut child, Action::FinishSearch);
            }
            settle(&mut child);
            assert!(
                child.on_battlefield(card) && child.object_view(card).tapped,
                "{name}"
            );
        }
        apply_raw_and_index(&mut g, Action::FinishSearch);
        assert!(
            basics
                .iter()
                .all(|&card| g.object_view(card).zone == Zone::Library)
        );
    }
}

#[test]
fn ash_barrens_cycles_for_a_revealed_basic_instead_of_drawing() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Ash Barrens", Zone::Hand);
    let mut played = g.clone();
    act(&mut played, Action::PlayLand { card: land });
    assert!(!played.object_view(land).tapped);
    check_mana(&played, land, &[C]);
    let basic = put(&mut g, P, "Mountain", Zone::Library);
    let invalid = put(&mut g, P, "Jetmir's Garden", Zone::Library);
    g.state.players[0].mana = C;
    announce_activation(&mut g, land, 1);
    pay(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    resolve_one(&mut g);
    reject(&mut g, Action::ChooseSearch { card: invalid });
    act(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.object_view(basic).zone, Zone::Hand);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(basic)));
}

#[test]
fn entry_life_and_damage_triggers_have_distinct_recipients() {
    let mut g = scenario(P);
    let land = play(&mut g, "Kabira Crossroads", true);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.state.players[1].life, 20);
    check_mana(&g, land, &[W]);
    for (name, color) in [("Piranha Marsh", B), ("Sunscorched Desert", C)] {
        let mut g = scenario(P);
        let walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
        g.state.objects[walker as usize].counters.loyalty = 3;
        let land = play(&mut g, name, color == B);
        assert_eq!(g.has_subtype(land, "Desert"), color == C);
        if color == C {
            let mut child = g.clone();
            choose_targets(&mut child, &[Target::Card(walker)]);
            settle(&mut child);
            assert_eq!(child.object_view(walker).counters.loyalty, 2);
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(walker),
                },
            );
        }
        for target in [P, Q] {
            let mut child = g.clone();
            choose_targets(&mut child, &[Target::Player(target)]);
            settle(&mut child);
            assert_eq!(child.state.players[target.index()].life, 19);
            assert_eq!(child.state.players[target.other().index()].life, 20);
            check_mana(&child, land, &[color]);
        }
    }
}

#[test]
fn sanctuary_rewards_its_own_entry_and_each_friendly_angel() {
    let mut g = scenario(P);
    let land = play(&mut g, "Seraph Sanctuary", false);
    settle(&mut g);
    check_mana(&g, land, &[C]);
    assert_eq!(g.state.players[0].life, 21);
    for (name, life) in [("Bear Cub", 21), ("Serra Angel", 22), ("Serra Angel", 23)] {
        let spell = put(&mut g, P, name, Zone::Hand);
        g.state.players[0].mana = [8; 6];
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(g.state.players[0].life, life);
    }
    let angel = put(&mut g, Q, "Serra Angel", Zone::Hand);
    g.state.active = Q;
    g.state.priority = Q;
    cast(&mut g, angel, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
}

#[test]
fn bojuka_bog_exiles_only_the_chosen_players_graveyard() {
    for target in [P, Q] {
        let mut g = scenario(P);
        let cards =
            ["Mountain", "Bear Cub", "Opt"].map(|name| put(&mut g, target, name, Zone::Graveyard));
        let untouched = put(&mut g, target.other(), "Mountain", Zone::Graveyard);
        let land = play(&mut g, "Bojuka Bog", true);
        choose_targets(&mut g, &[Target::Player(target)]);
        let late = put(&mut g, target, "Island", Zone::Graveyard);
        settle(&mut g);
        for id in cards.into_iter().chain([late]) {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(g.object_view(untouched).zone, Zone::Graveyard);
        check_mana(&g, land, &[B]);
    }
}

#[test]
fn khalni_garden_creates_a_green_plant() {
    let mut g = scenario(P);
    let land = play(&mut g, "Khalni Garden", true);
    settle(&mut g);
    check_mana(&g, land, &[G]);
    let plants = tokens(&g, P, Card::from_catalogue_id(5682));
    assert_eq!(plants.len(), 1);
    let plant = g.object_view(plants[0]);
    assert!(plant.has_subtype("Plant") && !plant.tapped);
    assert_eq!(plant.colors, 16);
    assert_eq!(stats(&g, plant.id), (0, 1));
}

#[test]
fn vestige_makes_one_colored_mana_on_entry_and_colorless_later() {
    let mut g = scenario(P);
    g.state.players[0].mana = [0; 6];
    let land = play(&mut g, "Crumbling Vestige", true);
    resolve_one(&mut g);
    reject(&mut g, Action::ChooseMana { production: C });
    for production in [W, U, B, R, G] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseMana { production });
        settle(&mut child);
        assert_eq!(child.state.players[0].mana, production);
        check_mana(&child, land, &[C]);
    }
}

#[test]
fn mire_targets_own_creatures_and_may_leave_them_in_place() {
    let mut g = scenario(P);
    let ours = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, P, "Opt", Zone::Graveyard);
    let land = play(&mut g, "Mortuary Mire", true);
    for wrong in [theirs, spell] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(ours)]);
    resolve_one(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        assert_eq!(child.top_library_card(P) == Some(ours), accept);
        assert_eq!(
            child.object_view(ours).zone,
            if accept {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
        check_mana(&child, land, &[B]);
    }
}

#[test]
fn steppe_grants_a_chosen_protection_to_a_friendly_creature() {
    let mut g = scenario(P);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = play(&mut g, "Sejiri Steppe", true);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    choose_targets(&mut g, &[Target::Card(friend)]);
    resolve_one(&mut g);
    for (index, keyword) in [
        Keywords::PROTECTION_WHITE,
        Keywords::PROTECTION_BLUE,
        Keywords::PROTECTION_BLACK,
        Keywords::PROTECTION_RED,
        Keywords::PROTECTION_GREEN,
    ]
    .into_iter()
    .enumerate()
    {
        let mut child = g.clone();
        act(
            &mut child,
            Action::ChooseKeyword {
                index: index as u16,
            },
        );
        settle(&mut child);
        check_mana(&child, land, &[W]);
        assert_eq!(child.keywords(friend), keyword);
        child.begin_step(Step::Cleanup);
        child.finish_cleanup();
        assert_eq!(child.keywords(friend), Keywords::NONE);
    }
}

#[test]
fn cascade_skips_only_the_opponents_next_untap() {
    let mut g = scenario(P);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = play(&mut g, "Skyline Cascade", true);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    choose_targets(&mut g, &[Target::Card(foe)]);
    settle(&mut g);
    check_mana(&g, land, &[U]);
    assert!(!g.object_view(foe).tapped);
    g.state.objects[foe as usize].tapped = true;
    g.state.active = Q;
    for locked in [true, false] {
        g.begin_step(Step::Untap);
        assert!(!g.untap_active_player());
        assert_eq!(g.object_view(foe).tapped, locked);
    }
}

#[test]
fn entry_triggers_modify_one_creature_until_cleanup() {
    for (name, color, expected, keyword) in [
        ("Looming Spires", R, (3, 3), Keywords::FIRST_STRIKE),
        ("Sandstone Bridge", W, (3, 3), Keywords::VIGILANCE),
        ("Soaring Seacliff", U, (2, 2), Keywords::FLYING),
        ("Teetering Peaks", R, (4, 2), Keywords::NONE),
        ("Turntimber Grove", G, (3, 3), Keywords::NONE),
        ("Smoldering Spires", R, (2, 2), Keywords::CANT_BLOCK),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let land = play(&mut g, name, true);
        choose_targets(&mut g, &[Target::Card(foe)]);
        settle(&mut g);
        check_mana(&g, land, &[color]);
        assert_eq!(stats(&g, foe), expected, "{name}");
        assert_eq!(stats(&g, attacker), (2, 2));
        assert_eq!(g.keywords(foe), keyword, "{name}");
        if name == "Smoldering Spires" {
            let mut combat = g.clone();
            attack(&mut combat, attacker);
            advance(&mut combat, |g| g.state.pending == Pending::Blockers);
            reject(
                &mut combat,
                Action::Block {
                    blocker: foe,
                    attacker,
                },
            );
        }
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, foe), (2, 2));
        assert_eq!(g.keywords(foe), Keywords::NONE);
    }
}

#[test]
fn basilisk_gate_counts_only_friendly_gates_on_resolution() {
    let mut g = scenario(P);
    let gate = play(&mut g, "Basilisk Gate", false);
    assert!(g.has_subtype(gate, "Gate"));
    check_mana(&g, gate, &[C]);
    let other = put(&mut g, P, "Heap Gate", Zone::Battlefield);
    put(&mut g, Q, "Heap Gate", Zone::Battlefield);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.step = Step::BeginCombat;
    reject(&mut g, activation(gate, 1));
    g.state.step = Step::Main1;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    announce_activation(&mut g, gate, 1);
    choose_targets(&mut g, &[Target::Card(target)]);
    pay(&mut g);
    assert!(g.object_view(gate).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut fewer = g.clone();
    fewer.move_object(other, Zone::Graveyard);
    settle(&mut fewer);
    assert_eq!(stats(&fewer, target), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, target), (4, 4));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, target), (2, 2));
}

#[test]
fn cradle_sacrifices_at_sorcery_speed_to_make_a_black_zombie() {
    let mut g = scenario(P);
    let land = play(&mut g, "Cradle of the Accursed", false);
    assert!(g.has_subtype(land, "Desert"));
    check_mana(&g, land, &[C]);
    g.state.step = Step::BeginCombat;
    reject(&mut g, activation(land, 1));
    g.state.step = Step::Main1;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    announce_activation(&mut g, land, 1);
    pay(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    let zombies = tokens(&g, P, Card::from_catalogue_id(5258));
    assert_eq!(zombies.len(), 1);
    let zombie = g.object_view(zombies[0]);
    assert!(zombie.has_subtype("Zombie") && !zombie.tapped);
    assert_eq!(zombie.colors, 4);
    assert_eq!(stats(&g, zombie.id), (2, 2));
}

#[test]
fn quicksand_can_shrink_only_attacking_nonflyers() {
    let mut g = scenario(P);
    let land = play(&mut g, "Quicksand", false);
    check_mana(&g, land, &[C]);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activation(land, 1));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [attacker, flyer] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    announce_activation(&mut g, land, 1);
    for wrong in [flyer, idle] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(attacker)]);
    pay(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (2, 1));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn settlements_need_an_untapped_friendly_creature_for_colored_mana() {
    for name in ["Holdout Settlement", "Survivors' Encampment"] {
        let mut g = scenario(P);
        let land = play(&mut g, name, false);
        check_mana(&g, land, &[C]);
        assert_eq!(
            g.has_subtype(land, "Desert"),
            name == "Survivors' Encampment"
        );
        g.state.players[0].mana = [0; 6];
        let announce = |production| Action::AnnounceMana {
            card: land,
            ability: 1,
            production,
            counter_payment: Counters::default(),
        };
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let tapped = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[tapped as usize].tapped = true;
        reject(&mut g, announce(W));
        let helper = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[helper as usize].summoning_sick = true;
        reject(&mut g, announce(C));
        for production in [W, U, B, R, G] {
            let mut child = g.clone();
            apply_raw_and_index(&mut child, announce(production));
            for id in [land, enemy, tapped] {
                let object = child.object_ref(id);
                reject(&mut child, Action::ChooseAdditionalCost { object });
            }
            let object = child.object_ref(helper);
            apply_raw_and_index(&mut child, Action::ChooseAdditionalCost { object });
            pay(&mut child);
            assert!(child.state.stack.is_empty());
            assert!(child.object_view(land).tapped && child.object_view(helper).tapped);
            assert_eq!(child.state.players[0].mana, production);
        }
    }
}

#[test]
fn heap_gate_filters_mana_or_taps_a_second_gate_to_make_treasure() {
    let mut g = scenario(P);
    let land = play(&mut g, "Heap Gate", false);
    assert!(g.has_subtype(land, "Gate"));
    check_mana(&g, land, &[C]);
    g.state.players[0].mana = C;
    let filter = |production| Action::ActivateMana {
        card: land,
        ability: 1,
        production,
        payment: C,
        counter_payment: Counters::default(),
    };
    reject(&mut g, filter(C));
    for production in [W, U, B, R, G] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, filter(production));
        assert_eq!(child.state.players[0].mana, production);
        assert!(child.object_view(land).tapped);
    }
    let enemy = put(&mut g, Q, "Basilisk Gate", Zone::Battlefield);
    let plain = put(&mut g, P, "Plains", Zone::Battlefield);
    reject(&mut g, activation(land, 2));
    let helper = put(&mut g, P, "Basilisk Gate", Zone::Battlefield);
    announce_activation(&mut g, land, 2);
    for id in [land, enemy, plain] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(helper);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(land).tapped && g.object_view(helper).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(tokens(&g, P, TREASURE).is_empty());
    settle(&mut g);
    assert_eq!(tokens(&g, P, TREASURE).len(), 1);
}

#[test]
fn gates_and_thriving_lands_exclude_printed_color_on_entry() {
    let colors = [
        (ChoiceColor::White, W),
        (ChoiceColor::Blue, U),
        (ChoiceColor::Black, B),
        (ChoiceColor::Red, R),
        (ChoiceColor::Green, G),
    ];
    for (gate, thriving, printed) in [
        ("Citadel Gate", "Thriving Heath", W),
        ("Sea Gate", "Thriving Isle", U),
        ("Black Dragon Gate", "Thriving Moor", B),
        ("Cliffgate", "Thriving Bluff", R),
        ("Manor Gate", "Thriving Grove", G),
    ] {
        for name in [gate, thriving] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            g.state.players[0].mana = [0; 6];
            act(&mut g, Action::PlayLand { card });
            assert_eq!(
                g.legal_actions()
                    .iter()
                    .filter(|a| matches!(a, Action::ChooseEntryValue { .. }))
                    .count(),
                4
            );
            for (color, chosen) in colors {
                let value = EntryChoiceValue::Color(color);
                let entry = Action::ChooseEntryValue { value };
                if chosen == printed {
                    reject(&mut g, entry);
                    continue;
                }
                let mut child = g.clone();
                apply_raw_and_index(&mut child, entry);
                assert_eq!(child.object_view(card).entry_choice, Some(value));
                assert!(child.object_view(card).tapped);
                assert_eq!(child.has_subtype(card, "Gate"), name == gate);
                check_mana(&child, card, &[printed]);
                child.untap_objects(&[card], untap_rules::UntapCause::Effect);
                let tap = |production| Action::ActivateMana {
                    card,
                    ability: 1,
                    production,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                };
                for wrong in [W, U, B, R, G, C] {
                    if wrong != chosen {
                        reject(&mut child, tap(wrong));
                    }
                }
                apply_raw_and_index(&mut child, tap(chosen));
                assert_eq!(child.state.players[0].mana, chosen);
                assert!(child.object_view(card).tapped);
            }
        }
    }
}
