//! Target legality, zone changes and temporary effects on entry or death.
use crate::flows::{advance, resolve};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn a_short_library_skips_optional_milling_but_not_mandatory_milling() {
    for (name, left, after) in [
        ("Daggerfang Duo", 1, 1),
        ("Circle of the Land Druid", 3, 3),
        ("Stitcher's Supplier", 2, 0),
    ] {
        let mut g = scenario(P);
        while g.library_card_count(P) > left {
            let id = *g.state.players[P.index()].library.last().unwrap();
            g.move_object(id, Zone::Exile);
        }
        play(&mut g, name);
        // No optional decision is legal when the whole amount is unavailable.
        settle(&mut g);
        assert_eq!(g.library_card_count(P), after, "{name}");
        assert!(!g.state.players[P.index()].attempted_empty_draw);
    }
}

// When a death trigger is under test, verify that entry didn't cause
// the effect. Resolve the complete stack before moving the creature.
pub(super) fn event(g: &mut Game, name: &str, death: bool) -> CardId {
    let id = play(g, name);
    if death {
        resolve(g);
        assert!(g.on_battlefield(id), "{name}");
        g.move_object(id, Zone::Graveyard);
    }
    id
}

#[test]
fn entry_targets_return_only_the_appropriate_permanent() {
    for name in [
        "Aether Adept",
        "Aven Fogbringer",
        "Deputy of Acquittals",
        "Dispersal Technician",
        "Man-o'-War",
        "Mist Raven",
        "Separatist Voidmage",
        "Surrakar Banisher",
        "Vedalken Dismisser",
        "Voidwielder",
        "Winter Eladrin",
    ] {
        let mut g = scenario(P);
        let owner = if name == "Deputy of Acquittals" { P } else { Q };
        let target = match name {
            "Aven Fogbringer" => "Island",
            "Dispersal Technician" => "Manakin",
            _ => "Bear Cub",
        };
        let other = put(&mut g, owner, target, Zone::Battlefield);
        g.state.objects[other as usize].tapped = name == "Surrakar Banisher";
        let card = play(&mut g, name);
        pass_pair(&mut g);
        if matches!(
            name,
            "Winter Eladrin"
                | "Deputy of Acquittals"
                | "Surrakar Banisher"
                | "Aven Fogbringer"
                | "Dispersal Technician"
        ) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        triggered(&mut g, &[Target::Card(other)]);
        assert!(g.on_battlefield(card), "{name}");
        if name == "Vedalken Dismisser" {
            assert_eq!(g.state.players[owner.index()].library.last(), Some(&other));
        } else {
            assert_eq!(g.object_view(other).zone, Zone::Hand, "{name}");
        }
    }
}

#[test]
fn graveyard_triggers_recover_exile_or_reorder_real_cards() {
    for (name, target, death) in [
        ("Circle of the Land Druid", "Plains", true),
        ("Anarchist", "Divination", false),
        ("Auramancer", "Pacifism", false),
        ("Cadaver Imp", "Bear Cub", false),
        ("Cartographer", "Island", false),
        ("Disciple of the Sun", "Phyrexian Arena", false),
        (
            "Disciple of the Sun",
            "Invasion of Gobakhan // Lightshield Array",
            false,
        ),
        ("Disposal Mummy", "Shock", false),
        ("Dukhara Scavenger", "Bear Cub", false),
        ("Dutiful Attendant", "Bear Cub", true),
        ("Griffin Dreamfinder", "Pacifism", false),
        ("Ironclad Slayer", "Pacifism", false),
        ("Leonin Squire", "Ornithopter", false),
        ("Living Lightning", "Shock", true),
        ("Lotus-Eye Mystics", "Phyrexian Arena", false),
        ("Mnemonic Wall", "Divination", false),
        ("Monk Idealist", "Phyrexian Arena", false),
        ("Moriok Scavenger", "Manakin", false),
        ("Myr Retriever", "Manakin", true),
        ("Nantuko Tracer", "Forest", false),
        ("Revolutionist", "Shock", false),
        ("Ruin Rat", "Island", true),
        ("Sanctum Gargoyle", "Manakin", false),
        ("Scrivener", "Shock", false),
        ("Stoic Builder", "Plains", false),
        ("Tilling Treefolk", "Mountain", false),
        ("Workshop Assistant", "Ornithopter", true),
    ] {
        let mut g = scenario(P);
        let owner = if matches!(name, "Nantuko Tracer" | "Disposal Mummy" | "Ruin Rat") {
            Q
        } else {
            P
        };
        let good = put(&mut g, owner, target, Zone::Graveyard);
        let wrong = put(&mut g, owner.other(), target, Zone::Graveyard);
        let card = play(&mut g, name);
        if death {
            triggered(&mut g, &[]);
            if name == "Circle of the Land Druid" {
                assert_eq!(g.state.players[P.index()].library.len(), 4);
            }
            g.move_object(card, Zone::Graveyard);
            g.prepare_triggers();
        } else {
            pass_pair(&mut g);
        }
        if name != "Nantuko Tracer" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(wrong),
                },
            );
        }
        if matches!(
            name,
            "Workshop Assistant" | "Myr Retriever" | "Dutiful Attendant"
        ) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        let mut picks = vec![Target::Card(good)];
        if name == "Tilling Treefolk" {
            picks.push(Target::Card(put(&mut g, P, "Swamp", Zone::Graveyard)));
        }
        triggered(&mut g, &picks);
        assert_eq!(g.object_view(wrong).zone, Zone::Graveyard, "{name}");
        match name {
            "Nantuko Tracer" => {
                assert_eq!(g.state.players[owner.index()].library.first(), Some(&good))
            }
            "Dukhara Scavenger" => {
                assert_eq!(g.state.players[owner.index()].library.last(), Some(&good))
            }
            "Disposal Mummy" | "Ruin Rat" => assert_eq!(g.object_view(good).zone, Zone::Exile),
            _ => {
                for pick in picks {
                    if let Target::Card(id) = pick {
                        assert_eq!(g.object_view(id).zone, Zone::Hand, "{name}");
                    }
                }
            }
        }
    }
}

#[test]
fn destruction_checks_types_and_timing() {
    for (name, target, death) in [
        ("Aven Cloudchaser", "Phyrexian Arena", false),
        ("Bala Ged Scorpion", "Ornithopter", false),
        ("Batterhorn", "Manakin", false),
        ("Cloudchaser Eagle", "Phyrexian Arena", false),
        ("Enlightened Ascetic", "Phyrexian Arena", false),
        ("Final-Sting Faerie", "Shimmerscale Drake", false),
        ("Fire Snake", "Mountain", true),
        ("Goblin Gardener", "Forest", true),
        ("Goblin Masons", "Wall of Wood", true),
        ("Manic Vandal", "Manakin", false),
        ("Monk Realist", "Phyrexian Arena", false),
        ("Myconid Spore Tender", "Manakin", false),
        ("Ogre Gatecrasher", "Wall of Wood", false),
        ("Polluted Dead", "Island", true),
        ("Reliquary Monk", "Phyrexian Arena", true),
        ("Setessan Starbreaker", "Pacifism", false),
        ("Wild Celebrants", "Ornithopter", false),
    ] {
        let mut g = scenario(P);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let id = if target == "Pacifism" {
            let aura = put(&mut g, P, target, Zone::Hand);
            cast(&mut g, aura, Some(Target::Card(other)));
            resolve(&mut g);
            aura
        } else {
            put(&mut g, Q, target, Zone::Battlefield)
        };
        if name == "Final-Sting Faerie" {
            let shock = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(id)));
            resolve(&mut g);
        }
        event(&mut g, name, death);
        if death {
            g.prepare_triggers();
        } else {
            pass_pair(&mut g);
        }
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        triggered(&mut g, &[Target::Card(id)]);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        assert!(g.on_battlefield(other));
    }
}

#[test]
fn taps_untaps_and_restrictions_follow_the_chosen_object() {
    for name in [
        "Breaching Hippocamp",
        "Fervent Cathar",
        "Fogwalker",
        "Gilded Scuttler",
        "Leonin Snarecaster",
        "Niblis of the Mist",
        "Pestermite",
        "Somnomancer",
        "Stensia Innkeeper",
        "Stitched Mangler",
        "Village Bell-Ringer",
        "Voldaren Duelist",
    ] {
        let mut g = scenario(P);
        let untap = matches!(name, "Breaching Hippocamp" | "Village Bell-Ringer");
        let lock = matches!(name, "Fogwalker" | "Stensia Innkeeper" | "Stitched Mangler");
        let blocking = matches!(name, "Fervent Cathar" | "Voldaren Duelist");
        let target = if name == "Stensia Innkeeper" {
            "Island"
        } else {
            "Bear Cub"
        };
        let id = put(&mut g, if untap { P } else { Q }, target, Zone::Battlefield);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.objects[id as usize].tapped = untap || name == "Fogwalker";
        let source = play(&mut g, name);
        let aim = (name != "Village Bell-Ringer").then_some(Target::Card(id));
        triggered(&mut g, aim.as_slice());
        assert_eq!(g.object_view(source).tapped, name == "Stitched Mangler");
        assert_eq!(g.object_view(id).tapped, !untap && !blocking, "{name}");
        assert_eq!(
            g.object_view(id).counters.stun,
            if name == "Gilded Scuttler" { 1 } else { 0 }
        );
        if lock {
            g.state.active = Q;
            g.begin_step(Step::Untap);
            assert!(!g.untap_active_player());
            assert!(g.object_view(id).tapped, "{name}");
            g.begin_step(Step::Main1);
            g.begin_step(Step::Untap);
            assert!(!g.untap_active_player());
            assert!(!g.object_view(id).tapped);
        }
        if blocking {
            advance(&mut g, |g| g.state.pending == Pending::Attackers);
            act(&mut g, Action::Attack { card: attacker });
            act(&mut g, Action::FinishAttackers);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            reject(
                &mut g,
                Action::Block {
                    attacker,
                    blocker: id,
                },
            );
            act(
                &mut g,
                Action::Block {
                    attacker,
                    blocker: other,
                },
            );
        }
    }
}

#[test]
fn entry_and_death_triggers_change_stats_or_grant_abilities() {
    for (name, p, t, keyword) in [
        ("Battleflight Eagle", 2, 2, Keywords::FLYING),
        ("Blister Beetle", -1, -1, Keywords::NONE),
        ("Bogardan Rager", 4, 0, Keywords::NONE),
        ("Crookclaw Transmuter", 1, -1, Keywords::NONE),
        ("Cultbrand Cinder", -1, -1, Keywords::NONE),
        ("Disease Carriers", -2, -2, Keywords::NONE),
        ("Eyeblight Assassin", -1, -1, Keywords::NONE),
        ("Festering Goblin", -1, -1, Keywords::NONE),
        ("Festering Mummy", -1, -1, Keywords::NONE),
        ("Fourth Bridge Prowler", -1, -1, Keywords::NONE),
        ("Guardian of Pilgrims", 1, 1, Keywords::NONE),
        ("Hornet Harasser", -2, -2, Keywords::NONE),
        ("Intrepid Provisioner", 2, 2, Keywords::NONE),
        ("Jade Guardian", 1, 1, Keywords::NONE),
        ("Kinsbaile Skirmisher", 1, 1, Keywords::NONE),
        ("Minotaur Skullcleaver", 2, 0, Keywords::HASTE),
        ("Neurok Invisimancer", 0, 0, Keywords::CANT_BE_BLOCKED),
        ("Nivix Barrier", -4, 0, Keywords::NONE),
        ("Ornery Kudu", -1, -1, Keywords::NONE),
        ("Scourge of the Undercity", 0, 0, Keywords::LIFELINK),
        ("Soldier of the Grey Host", 2, 0, Keywords::NONE),
        ("Spider-Man, Hometown Hero", 0, 0, Keywords::CANT_BE_BLOCKED),
        ("Subterranean Scout", 0, 0, Keywords::CANT_BE_BLOCKED),
        ("Supply-Line Cranes", 1, 1, Keywords::NONE),
        ("Toucan-Puffin", 2, 0, Keywords::NONE),
        ("Undead Executioner", -2, -2, Keywords::NONE),
        ("Viashino Bladescout", 0, 0, Keywords::FIRST_STRIKE),
        ("Viashino Firstblade", 2, 2, Keywords::HASTE),
        ("Virtuous Variant", 1, 1, Keywords::NONE),
        ("Welkin Guide", 2, 2, Keywords::FLYING),
    ] {
        let mut g = scenario(P);
        let self_only = matches!(name, "Minotaur Skullcleaver" | "Viashino Firstblade");
        let creature = match name {
            "Intrepid Provisioner" | "Jade Guardian" => "Impostor of the Sixth Pride",
            "Spider-Man, Hometown Hero"
            | "Subterranean Scout"
            | "Battleflight Eagle"
            | "Welkin Guide" => "Bear Cub",
            _ => "Shimmerscale Drake",
        };
        let other = put(
            &mut g,
            if name == "Eyeblight Assassin" { Q } else { P },
            creature,
            Zone::Battlefield,
        );
        if name == "Nivix Barrier" {
            advance(&mut g, |g| g.state.pending == Pending::Attackers);
            act(&mut g, Action::Attack { card: other });
            act(&mut g, Action::FinishAttackers);
            g.state.players[P.index()].mana = [4; 6];
        }
        let (a, b) = if self_only { (2, 2) } else { stats(&g, other) };
        let death = matches!(
            name,
            "Disease Carriers"
                | "Festering Goblin"
                | "Festering Mummy"
                | "Hornet Harasser"
                | "Undead Executioner"
        );
        let id = event(&mut g, name, death);
        triggered(
            &mut g,
            (!self_only).then_some(Target::Card(other)).as_slice(),
        );
        let affected = if self_only { id } else { other };
        assert_eq!(stats(&g, affected), (a + p, b + t), "{name}");
        if keyword != Keywords::NONE {
            assert!(g.keywords(affected).contains(keyword), "{name}");
        }
        if matches!(name, "Ornery Kudu" | "Cultbrand Cinder" | "Festering Mummy") {
            assert_eq!(g.object_view(other).counters.minus_one, 1);
        }
        if matches!(
            name,
            "Jade Guardian" | "Supply-Line Cranes" | "Virtuous Variant"
        ) {
            assert_eq!(g.object_view(other).counters.plus_one, 1);
        }
    }
}

#[test]
fn team_effects_respect_control_subtype_and_source() {
    for (name, ours, theirs) in [
        ("Death's-Head Buzzard", (1, 1), (1, 1)),
        ("Drogskol Shieldmate", (2, 3), (2, 2)),
        ("Phyrexian Driver", (3, 3), (3, 3)),
        ("Scourge Devil", (3, 2), (2, 2)),
    ] {
        let mut g = scenario(P);
        let target = if name == "Phyrexian Driver" {
            "Woodland Changeling"
        } else {
            "Bear Cub"
        };
        let us = put(&mut g, P, target, Zone::Battlefield);
        let them = put(&mut g, Q, target, Zone::Battlefield);
        let card = event(&mut g, name, name == "Death's-Head Buzzard");
        resolve(&mut g);
        assert_eq!(stats(&g, us), ours, "{name}");
        assert_eq!(stats(&g, them), theirs, "{name}");
        match name {
            "Phyrexian Driver" => assert_eq!(stats(&g, card), (1, 1)),
            "Drogskol Shieldmate" => assert_eq!(stats(&g, card), (2, 3)),
            "Scourge Devil" => {
                assert_eq!(stats(&g, card), (4, 3));
                g.move_object(card, Zone::Graveyard);
                pay_activation(&mut g, card, 0, [0, 0, 0, 1, 0, 2], None);
                resolve(&mut g);
                assert!(g.object_view(card).exile_on_exit);
                assert_eq!(stats(&g, us), (4, 2));
            }
            _ => {}
        }
    }
}

#[test]
fn damage_can_hit_only_a_legal_target() {
    for (name, death, amount, player) in [
        ("Bogardan Firefiend", true, 2, false),
        ("Cinder Hellion", false, 2, true),
        ("Goblin Commando", false, 2, false),
        ("Goretusk Firebeast", false, 4, true),
        ("Perilous Myr", true, 2, true),
        ("Whiptail Moloch", false, 3, false),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, "Shimmerscale Drake", Zone::Battlefield);
        let aim = if player {
            Target::Player(Q)
        } else {
            Target::Card(id)
        };
        event(&mut g, name, death);
        triggered(&mut g, &[aim]);
        assert_eq!(
            g.object_view(id).damage,
            if player { 0 } else { amount },
            "{name}"
        );
        assert_eq!(
            g.state.players[Q.index()].life,
            if player { 20 - amount } else { 20 },
            "{name}"
        );
    }
}
