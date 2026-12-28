//! Pauper artifacts, enchantments, and activated abilities.
use super::permanents::{activate, granted, play, pool, produce, resolve_on};
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn enter_targeting(g: &mut Game, name: &str, target: Target) -> CardId {
    let source = put(g, P, name, Zone::Hand);
    cast(g, source, None);
    choose_when_ready(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    settle(g);
    source
}
fn trade_for_card(g: &Game, id: CardId) {
    let mut branch = g.clone();
    activate(&mut branch, id, 1, None);
    assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
    assert_eq!(branch.state.players[0].cards_drawn_this_turn, 1);
}
#[test]
fn sacrificed_sources_still_resolve_damage_life_and_card_draw() {
    for (name, loss, draw, tapped, sacrificed) in [
        ("Aeolipile", 2, 0, false, true),
        ("Moonglove Extract", 2, 0, false, true),
        ("Seal of Fire", 2, 0, false, true),
        ("Font of Ire", 5, 0, false, true),
        ("Implement of Combustion", 1, 1, false, true),
        ("Pyrite Spellbomb", 2, 0, false, true),
        ("Onyx Goblet", 1, 0, true, false),
        ("Razortip Whip", 1, 0, true, false),
        ("Fireforger's Puzzleknot", 1, 0, false, true),
    ] {
        let mut g = scenario(P);
        let source = if name == "Fireforger's Puzzleknot" {
            let source = enter_targeting(&mut g, name, Target::Player(Q));
            assert_eq!(g.state.players[1].life, 19);
            source
        } else {
            play(&mut g, name, None)
        };
        if name == "Pyrite Spellbomb" {
            trade_for_card(&g, source);
        }
        let before = g.state.players[1].life;
        activate(&mut g, source, 0, Some(Target::Player(Q)));
        assert_eq!(g.state.players[1].life, before - loss, "{name}");
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draw, "{name}");
        assert_eq!(g.object_view(source).tapped, tapped);
        assert_eq!(
            g.object_view(source).zone,
            if sacrificed {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
            "{name}"
        );
    }
}

#[test]
fn life_and_draw_abilities_distinguish_payments_entry_and_graveyard_triggers() {
    for (name, life, draws) in [
        ("Courier's Capsule", 0, 2),
        ("Font of Fortunes", 0, 2),
        ("Font of Vigor", 7, 0),
        ("Fountain of Youth", 1, 0),
        ("Tanglebloom", 1, 0),
        ("Implement of Examination", 0, 2),
        ("Implement of Improvement", 2, 1),
        ("Metalspinner's Puzzleknot", -2, 2),
        ("Sunbeam Spellbomb", 5, 0),
        ("Ichor Wellspring", 0, 2),
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(matches!(
                name,
                "Ichor Wellspring" | "Metalspinner's Puzzleknot"
            ))
        );
        if name == "Sunbeam Spellbomb" {
            trade_for_card(&g, source);
        }
        if name == "Ichor Wellspring" {
            resolve_on(&mut g, "Disenchant", source);
        } else {
            activate(&mut g, source, 0, None);
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draws, "{name}");
        assert_eq!(g.state.players[0].life, 20 + life, "{name}");
        if matches!(name, "Tanglebloom" | "Fountain of Youth") {
            assert!(g.object_view(source).tapped);
        } else {
            assert_eq!(g.object_view(source).zone, Zone::Graveyard, "{name}");
        }
    }
}

#[test]
fn single_target_removal_and_bounce_keep_their_own_destinations() {
    for (name, fixture, destination) in [
        ("Universal Solvent", "Forest", Zone::Graveyard),
        ("Unstable Obelisk", "Forest", Zone::Graveyard),
        ("Dispeller's Capsule", "Manalith", Zone::Graveyard),
        ("Seal of Cleansing", "Manalith", Zone::Graveyard),
        ("Seal of Primordium", "Manalith", Zone::Graveyard),
        ("Executioner's Capsule", "Hill Giant", Zone::Graveyard),
        ("Disruptor Pistol", "Shivan Dragon", Zone::Graveyard),
        ("Seal of Removal", "Hill Giant", Zone::Hand),
        ("Aether Spellbomb", "Hill Giant", Zone::Hand),
    ] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, fixture, Zone::Battlefield);
        let source = play(&mut g, name, None);
        if name == "Unstable Obelisk" {
            let mut branch = g.clone();
            branch.state.players[0].mana = [0; 6];
            produce(&mut branch, source, pool("C"));
            assert_eq!(branch.state.players[0].mana, pool("C"));
        }
        if name == "Aether Spellbomb" {
            trade_for_card(&g, source);
        }
        if name == "Executioner's Capsule" {
            let mut branch = g.clone();
            let black = put(&mut branch, Q, "Walking Corpse", Zone::Battlefield);
            announce_activation(&mut branch, source, 0);
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(black),
                },
            );
        }
        activate(
            &mut g,
            source,
            u16::from(name == "Unstable Obelisk"),
            Some(Target::Card(target)),
        );
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.object_view(target).zone, destination, "{name}");
    }
}

#[test]
fn temporary_bonuses_tap_or_sacrifice_the_correct_permanent() {
    for (name, x, y, kw, tap, sacrifice, affinity) in [
        ("Flying Carpet", 0, 0, Keywords::FLYING, true, false, false),
        ("Elven Lyre", 2, 2, Keywords::NONE, true, true, false),
        ("Seal of Strength", 3, 3, Keywords::NONE, false, true, false),
        (
            "Noble Steeds",
            0,
            0,
            Keywords::FIRST_STRIKE,
            false,
            false,
            false,
        ),
        ("Staff of Zegon", -2, 0, Keywords::NONE, true, false, false),
        (
            "Scale of Chiss-Goria",
            0,
            1,
            Keywords::NONE,
            true,
            false,
            true,
        ),
        (
            "Tooth of Chiss-Goria",
            1,
            0,
            Keywords::NONE,
            true,
            false,
            true,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if affinity {
            put(&mut g, P, "Ornithopter", Zone::Battlefield);
            g.state.players[0].mana = pool("CC");
        }
        let source = play(&mut g, name, None);
        assert_eq!(g.keywords(source).contains(Keywords::FLASH), affinity);
        if affinity {
            assert_eq!(g.state.players[0].mana, [0; 6]);
        }
        activate(&mut g, source, 0, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (2 + x, 2 + y), "{name}");
        assert_eq!(g.keywords(unit), kw, "{name}");
        assert_eq!(g.on_battlefield(source), !sacrifice);
        assert_eq!(g.object_view(source).tapped, tap && !sacrifice);
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (2, 2));
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
    let mut g = scenario(P);
    let source = play(&mut g, "Skyshaper", None);
    let mine = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    activate(&mut g, source, 0, None);
    assert!(g.keywords(mine).contains(Keywords::FLYING));
    assert!(!g.keywords(other).contains(Keywords::FLYING));
    g.finish_cleanup();
    assert!(!g.keywords(mine).contains(Keywords::FLYING));
}

#[test]
fn tappers_untappers_and_stun_counters_respect_target_types() {
    for name in [
        "Tyrant's Machine",
        "Flood",
        "Collector's Case",
        "Galvanic Key",
        "Burden of Guilt",
        "Freed from the Real",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Palladium Myr", Zone::Battlefield);
        let flying = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
        let attaches = matches!(name, "Burden of Guilt" | "Freed from the Real");
        let source = if name == "Collector's Case" {
            let source = enter_targeting(&mut g, name, Target::Card(flying));
            assert!(g.object_view(flying).tapped);
            assert_eq!(g.counter_count(flying, CounterKind::Stun), 2);
            source
        } else {
            play(&mut g, name, attaches.then_some(Target::Card(unit)))
        };
        if name == "Galvanic Key" {
            assert!(g.keywords(source).contains(Keywords::FLASH));
            g.state.objects[unit as usize].tapped = true;
        }
        if name == "Flood" {
            let mut branch = g.clone();
            announce_activation(&mut branch, source, 0);
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(flying),
                },
            );
        }
        activate(&mut g, source, 0, (!attaches).then_some(Target::Card(unit)));
        assert_eq!(g.object_view(unit).tapped, name != "Galvanic Key", "{name}");
        if name == "Freed from the Real" {
            activate(&mut g, source, 1, None);
            assert!(!g.object_view(unit).tapped);
        }
    }
}

#[test]
fn mill_and_draw_effects_use_the_specified_players() {
    for name in [
        "Ghoulcaller's Bell",
        "Vessel of Paramnesia",
        "Jace's Erasure",
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        match name {
            "Jace's Erasure" => {
                let artifact = put(&mut g, P, "Ichor Wellspring", Zone::Hand);
                cast(&mut g, artifact, None);
                choose_when_ready(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Player(Q),
                    },
                );
                if g.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut g, Action::FinishTargets);
                }
                choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
                settle(&mut g);
            }
            _ => activate(
                &mut g,
                source,
                0,
                (name == "Vessel of Paramnesia").then_some(Target::Player(Q)),
            ),
        }
        assert_eq!(g.state.players[0].library.len(), 7, "{name}");
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name != "Ghoulcaller's Bell")
        );
        assert_eq!(
            g.state.players[1].library.len(),
            if name == "Vessel of Paramnesia" { 5 } else { 7 }
        );
    }
}

#[test]
fn charge_counters_are_removed_as_costs_and_sunburst_counts_colors() {
    for (name, charges) in [
        ("Baton of Courage", 2),
        ("Tumble Magnet", 3),
        ("Surge Node", 6),
        ("Shriekhorn", 3),
        ("Necrogen Censer", 2),
        ("Pentad Prism", 2),
        ("Sphere of the Suns", 3),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Palladium Myr", Zone::Battlefield);
        if name == "Baton of Courage" {
            g.state.players[0].mana = pool("WWU");
        }
        if name == "Pentad Prism" {
            g.state.players[0].mana = pool("WU");
        }
        let source = play(&mut g, name, None);
        assert_eq!(
            g.counter_count(source, CounterKind::Charge),
            charges,
            "{name}"
        );
        assert_eq!(g.object_view(source).tapped, name == "Sphere of the Suns");
        assert_eq!(
            g.keywords(source).contains(Keywords::FLASH),
            name == "Baton of Courage"
        );
        g.untap_active_player();
        if matches!(name, "Pentad Prism" | "Sphere of the Suns") {
            g.state.players[0].mana = [0; 6];
            produce(&mut g, source, pool("G"));
            assert_eq!(g.state.players[0].mana, pool("G"));
        } else {
            act(
                &mut g,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::of(CounterKind::Charge, 1),
                },
            );
            let target = if matches!(name, "Shriekhorn" | "Necrogen Censer") {
                Target::Player(Q)
            } else {
                Target::Card(unit)
            };
            choose_targets(&mut g, &[target]);
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            settle(&mut g);
            match name {
                "Baton of Courage" => assert_eq!(stats(&g, unit), (3, 3)),
                "Tumble Magnet" => assert!(g.object_view(unit).tapped),
                "Surge Node" => assert_eq!(g.counter_count(unit, CounterKind::Charge), 1),
                "Shriekhorn" => assert_eq!(g.state.players[1].library.len(), 6),
                "Necrogen Censer" => assert_eq!(g.state.players[1].life, 18),
                _ => unreachable!(),
            }
        }
        assert_eq!(g.counter_count(source, CounterKind::Charge), charges - 1);
    }
}

#[test]
fn granted_tap_abilities_belong_to_the_bearer() {
    for name in [
        "Hermetic Study",
        "Arcane Teachings",
        "Fire Whip",
        "Psionic Gift",
        "Power of Fire",
        "Quicksilver Dagger",
        "Viridian Longbow",
        "Claim of Erebos",
        "Ephara's Radiance",
        "Evanescent Intellect",
        "Ocular Halo",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let source = if name == "Viridian Longbow" {
            let equipment = play(&mut g, name, None);
            activate(&mut g, equipment, 0, Some(Target::Card(unit)));
            equipment
        } else {
            play(&mut g, name, Some(Target::Card(unit)))
        };
        assert_eq!(
            stats(&g, unit),
            if name == "Arcane Teachings" {
                (4, 4)
            } else {
                (2, 2)
            }
        );
        let target =
            (!matches!(name, "Ephara's Radiance" | "Ocular Halo")).then_some(Target::Player(Q));
        granted(
            &mut g,
            source,
            u16::from(name == "Viridian Longbow"),
            target,
        );
        assert!(g.object_view(unit).tapped, "{name}");
        assert!(!g.object_view(source).tapped, "{name}");
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(matches!(name, "Quicksilver Dagger" | "Ocular Halo"))
        );
        match name {
            "Claim of Erebos" => assert_eq!(g.state.players[1].life, 18),
            "Ephara's Radiance" => assert_eq!(g.state.players[0].life, 23),
            "Evanescent Intellect" => assert_eq!(g.state.players[1].library.len(), 5),
            "Ocular Halo" => {
                activate(&mut g, source, 1, None);
                assert!(g.keywords(unit).contains(Keywords::VIGILANCE));
            }
            _ => assert_eq!(g.state.players[1].life, 19, "{name}"),
        }
        if name == "Fire Whip" {
            activate(&mut g, source, 1, Some(Target::Player(Q)));
            assert_eq!(g.state.players[1].life, 18);
            assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn granted_growth_and_keywords_have_the_printed_duration() {
    for (name, x, y, dx, dy, keyword) in [
        ("Dragon Mantle", 0, 0, 1, 0, Keywords::NONE),
        ("Midnight Covenant", 0, 0, 1, 1, Keywords::NONE),
        ("Deviant Glee", 2, 1, 0, 0, Keywords::TRAMPLE),
        ("Pursuit of Flight", 2, 2, 0, 0, Keywords::FLYING),
        ("Talons of Falkenrath", 0, 0, 2, 0, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name == "Dragon Mantle")
        );
        assert_eq!(
            g.keywords(aura).contains(Keywords::FLASH),
            name == "Talons of Falkenrath"
        );
        granted(&mut g, aura, 0, None);
        assert_eq!(stats(&g, unit), (2 + x + dx, 2 + y + dy), "{name}");
        assert_eq!(g.keywords(unit), keyword, "{name}");
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (2 + x, 2 + y), "{name}");
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let aura = play(&mut g, "Torture", Some(Target::Card(unit)));
    for n in 1..=2 {
        activate(&mut g, aura, 0, None);
        assert_eq!(g.counter_count(unit, CounterKind::MinusOne), n);
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, unit), (1, 1));
}

#[test]
fn sacrificing_an_aura_removes_the_bonus_and_resolves_its_effect() {
    for (name, x, y, flying, damage) in [
        ("Capashen Standard", 1, 1, false, 0),
        ("Illuminated Wings", 0, 0, true, 0),
        ("Crackling Club", 1, 0, false, 1),
        ("Inferno Fist", 2, 0, false, 2),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (2 + x, 2 + y));
        assert_eq!(g.keywords(unit).contains(Keywords::FLYING), flying);
        activate(
            &mut g,
            aura,
            0,
            (damage > 0).then_some(Target::Card(victim)),
        );
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(g.object_view(victim).damage, damage);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(damage == 0)
        );
        assert_eq!(stats(&g, unit), (2, 2));
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Compulsory Rest", Some(Target::Card(unit)));
    assert!(g.combat_restricted(unit, true) && g.combat_restricted(unit, false));
    act(&mut g, Action::Pass);
    granted(&mut g, aura, 0, None);
    assert_eq!(g.state.players[1].life, 22);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn mana_auras_separate_additional_output_from_a_granted_activation() {
    for (name, output) in [
        ("Wild Growth", "UG"),
        ("Overgrowth", "UGG"),
        ("Sheltered Aerie", "RR"),
        ("Unbridled Growth", "R"),
        ("Karametra's Favor", "R"),
        ("Utopia Vow", "R"),
    ] {
        let mut g = scenario(P);
        let unit = put(
            &mut g,
            P,
            if matches!(name, "Karametra's Favor" | "Utopia Vow") {
                "Bear Cub"
            } else {
                "Island"
            },
            Zone::Battlefield,
        );
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        if name == "Utopia Vow" {
            assert!(g.combat_restricted(unit, true) && g.combat_restricted(unit, false));
        }
        g.state.players[0].mana = [0; 6];
        let ability = if output.contains('U') {
            Action::TapMana { card: unit }
        } else {
            Action::TapGrantedMana {
                card: unit,
                grantor: g.object_ref(aura),
                production: pool(output),
            }
        };
        apply_raw_and_index(&mut g, ability);
        assert_eq!(g.state.players[0].mana, pool(output), "{name}");
        assert!(g.object_view(unit).tapped);
        if name == "Unbridled Growth" {
            activate(&mut g, aura, 0, None);
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        }
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(matches!(name, "Karametra's Favor" | "Unbridled Growth"))
        );
    }
}

#[test]
fn auras_force_attacks_and_equipment_rewards_the_attacker() {
    for (name, x, y) in [
        ("Bloodshed Fever", 0, 0),
        ("Guise of Fire", 1, -1),
        ("Uncontrollable Anger", 2, 2),
        ("Armory of Iroas", 0, 0),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let equip = name == "Armory of Iroas";
        if equip {
            let gear = play(&mut g, name, None);
            activate(&mut g, gear, 0, Some(Target::Card(unit)));
        } else {
            let aura = play(&mut g, name, Some(Target::Card(unit)));
            assert_eq!(
                g.keywords(aura).contains(Keywords::FLASH),
                name == "Uncontrollable Anger"
            );
        }
        assert_eq!(stats(&g, unit), (2 + x, 2 + y));
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        if !equip {
            reject(&mut g, Action::FinishAttackers);
        }
        act(&mut g, Action::Attack { card: unit });
        act(&mut g, Action::FinishAttackers);
        settle(&mut g);
        assert_eq!(
            g.counter_count(unit, CounterKind::PlusOne),
            u64::from(equip),
            "{name}"
        );
    }
}

#[test]
fn conditional_mana_and_activated_alternatives_observe_timing() {
    for (name, cost, production) in [
        ("Pristine Talisman", "", "C"),
        ("Vessel of Volatility", "CR", "RRRR"),
        ("Terrarion", "CC", "WB"),
        ("Sol Grail", "", "G"),
        ("Hierophant's Chalice", "", "C"),
        ("Seer's Lantern", "", "C"),
        ("Darksteel Pendant", "", ""),
    ] {
        let mut g = scenario(P);
        let source = match name {
            "Sol Grail" => {
                let card = put(&mut g, P, name, Zone::Hand);
                cast(&mut g, card, None);
                choose_when_ready(
                    &mut g,
                    Action::ChooseEntryValue {
                        value: EntryChoiceValue::Color(ChoiceColor::Green),
                    },
                );
                settle(&mut g);
                card
            }
            "Hierophant's Chalice" => enter_targeting(&mut g, name, Target::Player(Q)),
            _ => play(&mut g, name, None),
        };
        assert_eq!(g.object_view(source).tapped, name == "Terrarion");
        assert_eq!(
            g.keywords(source).contains(Keywords::INDESTRUCTIBLE),
            name == "Darksteel Pendant"
        );
        if matches!(name, "Darksteel Pendant" | "Seer's Lantern") {
            let mut branch = g.clone();
            let card = branch.top_library_card(P).unwrap();
            announce_activation(&mut branch, source, u16::from(name == "Seer's Lantern"));
            pay(&mut branch);
            choose_when_ready(
                &mut branch,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
            settle(&mut branch);
            assert_eq!(branch.state.players[0].library.first(), Some(&card));
            if production.is_empty() {
                continue;
            }
        }
        g.untap_active_player();
        g.state.players[0].mana = pool(cost);
        produce(&mut g, source, pool(production));
        assert_eq!(g.state.players[0].mana, pool(production), "{name}");
        assert_eq!(
            g.state.players[0].life,
            if matches!(name, "Pristine Talisman" | "Hierophant's Chalice") {
                21
            } else {
                20
            }
        );
        assert_eq!(
            g.state.players[1].life,
            if name == "Hierophant's Chalice" {
                19
            } else {
                20
            }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name == "Terrarion")
        );
        assert_eq!(g.on_battlefield(source), cost.is_empty());
    }
}

#[test]
fn entry_and_departure_token_triggers_make_the_expected_objects() {
    for (name, subtype) in [
        ("Prized Statue", "Treasure"),
        ("Nimblewright Schematic", "Construct"),
        ("Vessel of Ephemera", "Spirit"),
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        let count = |g: &Game| {
            g.state
                .objects
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    o.zone == Zone::Battlefield && g.has_subtype(*i as CardId, subtype)
                })
                .count()
        };
        if name == "Vessel of Ephemera" {
            assert_eq!(count(&g), 0);
            activate(&mut g, source, 0, None);
        } else {
            assert_eq!(count(&g), 1);
            resolve_on(&mut g, "Disenchant", source);
        }
        assert_eq!(count(&g), 2, "{name}");
        let token = (g.state.objects.len() - 1) as CardId;
        if subtype != "Treasure" {
            assert_eq!(stats(&g, token), (1, 1));
            assert_eq!(
                g.keywords(token).contains(Keywords::FLYING),
                subtype == "Spirit"
            );
        }
    }
}

#[test]
fn tutors_restrict_the_search_and_honor_the_destination() {
    for name in [
        "Wayfarer's Bauble",
        "Font of Fertility",
        "Armillary Sphere",
        "Mycosynth Wellspring",
    ] {
        let mut g = scenario(P);
        let illegal = put(&mut g, P, "Manalith", Zone::Library);
        let first = put(&mut g, P, "Island", Zone::Library);
        let second = put(&mut g, P, "Mountain", Zone::Library);
        let source = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, source, None);
        let may = name == "Mycosynth Wellspring";
        if !may {
            settle(&mut g);
            announce_activation(&mut g, source, 0);
            pay(&mut g);
        }
        for card in [first, second] {
            if may {
                if card == second {
                    let removal = put(&mut g, P, "Disenchant", Zone::Hand);
                    cast(&mut g, removal, Some(Target::Card(source)));
                }
                choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
            }
            crate::flows::checkpoint(&mut g, Action::ChooseSearch { card });
            reject(&mut g, Action::ChooseSearch { card: illegal });
            act(&mut g, Action::ChooseSearch { card });
            if name == "Armillary Sphere" && card == first {
                continue;
            }
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
            settle(&mut g);
            if !may {
                break;
            }
        }
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        if may || name == "Armillary Sphere" {
            for card in [first, second] {
                assert_eq!(g.object_view(card).zone, Zone::Hand, "{name}");
            }
        } else {
            assert!(
                g.on_battlefield(first) && g.object_view(first).tapped,
                "{name}"
            );
            assert_eq!(g.object_view(second).zone, Zone::Library);
        }
    }
}

#[test]
fn exile_enchantments_differ_if_the_source_leaves_before_resolution() {
    for name in ["Journey to Nowhere", "Oblivion Ring", "Isolation Zone"] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let old = g.object_ref(victim);
        let source = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, source, None);
        choose_when_ready(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        let mut early = g.clone();
        resolve_on(&mut early, "Disenchant", source);
        assert_eq!(
            early.on_battlefield(victim),
            name == "Isolation Zone",
            "{name}"
        );
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Exile, "{name}");
        resolve_on(&mut g, "Disenchant", source);
        assert!(g.on_battlefield(victim), "{name}");
        assert_eq!(g.object_view(victim).controller, Q);
        assert_ne!(g.object_ref(victim), old);
    }
}

#[test]
fn graveyard_recovery_can_choose_up_to_three_creature_cards() {
    let mut g = scenario(P);
    let enchantment = play(&mut g, "Font of Return", None);
    let units = [0; 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Graveyard));
    let foreign = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let land = put(&mut g, P, "Island", Zone::Graveyard);
    announce_activation(&mut g, enchantment, 0);
    for invalid in [land, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    assert!(g.legal_actions().contains(&Action::FinishTargets));
    choose_targets(&mut g, &units.map(Target::Card));
    pay(&mut g);
    settle(&mut g);
    for id in units {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

pub(super) fn finish_cost(g: &mut Game, id: CardId) {
    for _ in 0..12 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |a| match a {
            Action::ChooseAdditionalCost { object } => object.card == id,
            Action::Discard { card } => *card == id,
            Action::BeginOrderedCosts
            | Action::ChooseActivationCost { .. }
            | Action::FinishAdditionalCostGroup
            | Action::FinishTargets
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    panic!("payment did not complete");
}
#[test]
fn costs_use_the_chosen_permanent_and_filter_legal_sacrifices() {
    for (name, victim) in [
        ("Ashnod's Altar", "Bear Cub"),
        ("Makeshift Munitions", "Manalith"),
        ("Makeshift Munitions", "Bear Cub"),
        ("Dark Heart of the Wood", "Forest"),
        ("Aura Fracture", "Island"),
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        let fodder = put(&mut g, P, victim, Zone::Battlefield);
        if name == "Ashnod's Altar" {
            g.state.players[0].mana = [0; 6];
            act(
                &mut g,
                Action::AnnounceMana {
                    card: source,
                    ability: 0,
                    production: pool("CC"),
                    counter_payment: Counters::default(),
                },
            );
        } else {
            announce_activation(&mut g, source, 0);
            if name == "Makeshift Munitions" {
                choose_targets(&mut g, &[Target::Player(Q)]);
            }
            if name == "Aura Fracture" {
                choose_targets(&mut g, &[Target::Card(source)]);
            }
        }
        finish_cost(&mut g, fodder);
        settle(&mut g);
        assert_eq!(g.object_view(fodder).zone, Zone::Graveyard, "{name}");
        match name {
            "Ashnod's Altar" => assert_eq!(g.state.players[0].mana, pool("CC")),
            "Dark Heart of the Wood" => assert_eq!(g.state.players[0].life, 23),
            "Makeshift Munitions" => assert_eq!(g.state.players[1].life, 19),
            _ => assert_eq!(g.object_view(source).zone, Zone::Graveyard),
        }
    }
}

#[test]
fn discard_costs_and_discard_effects_have_different_windows() {
    for name in [
        "Jalum Tome",
        "Mental Discipline",
        "Fodder Tosser",
        "Tortured Existence",
        "Tin Street Market",
        "Epiphany Storm",
        "Prophetic Ravings",
    ] {
        let mut g = scenario(P);
        let aura = matches!(
            name,
            "Tin Street Market" | "Epiphany Storm" | "Prophetic Ravings"
        );
        let unit = put(
            &mut g,
            P,
            if name == "Tin Street Market" {
                "Forest"
            } else {
                "Bear Cub"
            },
            Zone::Battlefield,
        );
        let source = play(&mut g, name, aura.then_some(Target::Card(unit)));
        let card = put(&mut g, P, "Hill Giant", Zone::Hand);
        let returned = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        if aura {
            assert_eq!(
                g.keywords(unit).contains(Keywords::HASTE),
                name == "Prophetic Ravings"
            );
            let grantor = g.object_ref(source);
            act(
                &mut g,
                Action::AnnounceAttachedAbility {
                    grantor,
                    ability: 0,
                },
            );
        } else {
            announce_activation(&mut g, source, 0);
            if name == "Fodder Tosser" {
                choose_targets(&mut g, &[Target::Player(Q)]);
            }
            if name == "Tortured Existence" {
                choose_targets(&mut g, &[Target::Card(returned)]);
            }
        }
        finish_cost(&mut g, card);
        if name == "Jalum Tome" {
            assert_eq!(g.object_view(card).zone, Zone::Hand);
            choose_when_ready(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(!matches!(name, "Tortured Existence" | "Fodder Tosser")),
            "{name}"
        );
        if name == "Fodder Tosser" {
            assert_eq!(g.state.players[1].life, 18);
        }
        if name == "Tortured Existence" {
            assert_eq!(g.object_view(returned).zone, Zone::Hand);
        }
        if aura {
            assert!(g.object_view(unit).tapped);
        }
    }
}

#[test]
fn spellbomb_and_implements_require_the_printed_timing() {
    for name in [
        "Necrogen Spellbomb",
        "Implement of Malice",
        "Implement of Ferocity",
    ] {
        let mut g = scenario(P);
        let source = play(&mut g, name, None);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let discard = put(&mut g, Q, "Forest", Zone::Hand);
        if name == "Necrogen Spellbomb" {
            trade_for_card(&g, source);
        } else {
            let mut branch = g.clone();
            branch.state.step = Step::BeginCombat;
            reject(
                &mut branch,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
        }
        if name == "Implement of Ferocity" {
            activate(&mut g, source, 0, Some(Target::Card(unit)));
            assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
        } else {
            announce_activation(&mut g, source, 0);
            choose_targets(&mut g, &[Target::Player(Q)]);
            pay(&mut g);
            choose_when_ready(&mut g, Action::Discard { card: discard });
            settle(&mut g);
            assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
        }
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name != "Necrogen Spellbomb")
        );
    }
}

#[test]
fn vehicles_gain_a_body_for_one_turn_and_trigger_when_attacking() {
    for (name, x, y, kw, minimum) in [
        ("Aradara Express", 8, 6, Keywords::MENACE, 4),
        ("Mobile Garrison", 3, 4, Keywords::NONE, 2),
        ("Renegade Freighter", 4, 3, Keywords::NONE, 2),
        ("Captain America's Motorcycle", 3, 1, Keywords::FLASH, 1),
    ] {
        let mut g = scenario(P);
        let pilot = put(
            &mut g,
            P,
            match minimum {
                4 => "Ancient Brontodon",
                2 => "Bear Cub",
                _ => "Elvish Mystic",
            },
            Zone::Battlefield,
        );
        let vehicle = if name == "Captain America's Motorcycle" {
            let vehicle = enter_targeting(&mut g, name, Target::Card(pilot));
            assert_eq!(stats(&g, pilot), (3, 1));
            vehicle
        } else {
            play(&mut g, name, None)
        };
        assert!(!g.is_creature(vehicle));
        assert_eq!(g.keywords(vehicle), kw);
        g.state.objects[vehicle as usize].summoning_sick = false;
        announce_activation(&mut g, vehicle, 0);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        reject(&mut g, Action::FinishCrew);
        let object = g.object_ref(pilot);
        act(&mut g, Action::ChooseCrewer { object });
        act(&mut g, Action::FinishCrew);
        settle(&mut g);
        assert!(g.object_view(pilot).tapped);
        assert_eq!(stats(&g, vehicle), (x, y), "{name}");
        if matches!(name, "Renegade Freighter" | "Mobile Garrison") {
            g.state.step = Step::Attackers;
            g.state.pending = Pending::Attackers;
            act(&mut g, Action::Attack { card: vehicle });
            act(&mut g, Action::FinishAttackers);
            if name == "Mobile Garrison" {
                choose_targets(&mut g, &[Target::Card(pilot)]);
            }
            settle(&mut g);
            if name == "Mobile Garrison" {
                assert!(!g.object_view(pilot).tapped);
            } else {
                assert_eq!(stats(&g, vehicle), (5, 4));
                assert!(g.keywords(vehicle).contains(Keywords::TRAMPLE));
            }
        }
        g.finish_cleanup();
        assert!(!g.is_creature(vehicle));
    }
}
