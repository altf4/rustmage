//! Pauper attachments, triggered abilities, and continuous effects.
use super::permanents::{activate, granted, play, resolve_on};
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn auras_count_lands_and_other_enchantments_under_the_right_controller() {
    for (name, x, y, kw, first) in [
        ("Ancestral Mask", 2, 2, Keywords::NONE, "Holy Strength"),
        ("Granite Grip", 1, 0, Keywords::NONE, "Mountain"),
        ("Claws of Valakut", 1, 0, Keywords::FIRST_STRIKE, "Mountain"),
        ("Quag Sickness", -1, -1, Keywords::NONE, "Swamp"),
        ("Exotic Curse", -1, -1, Keywords::NONE, "Forest"),
        ("Strength of Unity", 1, 1, Keywords::NONE, "Forest"),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
        if name != "Ancestral Mask" {
            put(&mut g, Q, first, Zone::Battlefield);
        }
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (9, 9), "{name}");
        assert_eq!(g.keywords(unit), kw);
        let (a, b) = if name == "Ancestral Mask" {
            (
                put(&mut g, Q, "Ajani's Mantra", Zone::Battlefield),
                put(&mut g, P, "Ajani's Mantra", Zone::Battlefield),
            )
        } else {
            let a = put(&mut g, P, first, Zone::Battlefield);
            if first == "Forest" {
                put(&mut g, P, first, Zone::Battlefield);
                assert_eq!(stats(&g, unit), (9 + x, 9 + y));
            }
            (
                a,
                put(
                    &mut g,
                    P,
                    if first == "Forest" { "Island" } else { first },
                    Zone::Battlefield,
                ),
            )
        };
        assert_eq!(stats(&g, unit), (9 + 2 * x, 9 + 2 * y), "{name}");
        g.move_object(b, Zone::Exile);
        assert_eq!(stats(&g, unit), (9 + x, 9 + y));
        g.move_object(a, Zone::Exile);
        g.move_object(aura, Zone::Exile);
        assert_eq!(stats(&g, unit), (9, 9));
        assert_eq!(g.keywords(unit), Keywords::NONE);
    }
}

#[test]
fn aura_bonuses_track_hand_size_and_graveyard_facts() {
    for (name, x, y) in [
        ("Empyrial Armor", 1, 1),
        ("Kagemaro's Clutch", -1, -1),
        ("Spontaneous Mutation", -1, 0),
        ("Taste for Mayhem", 2, 0),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        let flash = name == "Spontaneous Mutation";
        let empty = name == "Taste for Mayhem";
        assert_eq!(g.keywords(aura).contains(Keywords::FLASH), flash);
        assert_eq!(
            stats(&g, unit),
            if empty { (13, 9) } else { (9, 9) },
            "{name}"
        );
        let zone = if flash { Zone::Graveyard } else { Zone::Hand };
        put(&mut g, Q, "Island", zone);
        let other = put(&mut g, P, "Forest", zone);
        assert_eq!(stats(&g, unit), (9 + x, 9 + y), "{name}");
        g.move_object(other, Zone::Exile);
        assert_eq!(stats(&g, unit), if empty { (13, 9) } else { (9, 9) });
    }
    for (name, initial, enhanced) in [
        ("Strange Augmentation", (10, 10), (12, 12)),
        ("Kamahl's Desire", (9, 9), (12, 9)),
        ("Patriarch's Desire", (11, 7), (13, 5)),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
        play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(
            g.keywords(unit).contains(Keywords::FIRST_STRIKE),
            name == "Kamahl's Desire"
        );
        put(&mut g, Q, "Bonesplitter", Zone::Graveyard);
        for card in ["Forest", "Island", "Bear Cub", "Shock", "Bear Cub", "Shock"] {
            put(&mut g, P, card, Zone::Graveyard);
        }
        assert_eq!(stats(&g, unit), initial, "{name}");
        let extra = put(&mut g, P, "Holy Strength", Zone::Graveyard);
        assert_eq!(stats(&g, unit), enhanced, "{name}");
        g.move_object(extra, Zone::Exile);
        assert_eq!(stats(&g, unit), initial);
    }
}

#[test]
fn runemarks_need_a_permanent_of_either_printed_color() {
    for (name, kw, fixtures) in [
        (
            "Abzan Runemark",
            Keywords::VIGILANCE,
            ["Walking Corpse", "Bear Cub"],
        ),
        (
            "Jeskai Runemark",
            Keywords::FLYING,
            ["Hill Giant", "Squire"],
        ),
        (
            "Mardu Runemark",
            Keywords::FIRST_STRIKE,
            ["Squire", "Walking Corpse"],
        ),
        (
            "Sultai Runemark",
            Keywords::DEATHTOUCH,
            ["Bear Cub", "Wind Drake"],
        ),
        (
            "Temur Runemark",
            Keywords::TRAMPLE,
            ["Wind Drake", "Hill Giant"],
        ),
        (
            "Way of the Thief",
            Keywords::CANT_BE_BLOCKED,
            ["Simic Guildgate", "Rakdos Guildgate"],
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (4, 4));
        for fixture in fixtures {
            put(&mut g, Q, fixture, Zone::Battlefield);
            assert_eq!(g.keywords(unit), Keywords::NONE, "{name}");
            let enabler = put(&mut g, P, fixture, Zone::Battlefield);
            assert_eq!(g.keywords(unit), kw, "{name}");
            g.move_object(enabler, Zone::Exile);
            assert_eq!(g.keywords(unit), Keywords::NONE);
        }
    }
}

#[test]
fn attachment_bonuses_follow_subtypes_and_legendary_status() {
    for (name, who, base_x, base_y, kw, x, y, k) in [
        (
            "True-Faith Censer",
            "Squire",
            1,
            1,
            Keywords::VIGILANCE,
            2,
            1,
            Keywords::VIGILANCE,
        ),
        (
            "Heavy Mattock",
            "Squire",
            1,
            1,
            Keywords::NONE,
            2,
            2,
            Keywords::NONE,
        ),
        (
            "Bladed Bracers",
            "Squire",
            1,
            1,
            Keywords::NONE,
            1,
            1,
            Keywords::VIGILANCE,
        ),
        (
            "Bladed Bracers",
            "Tormented Angel",
            1,
            1,
            Keywords::NONE,
            1,
            1,
            Keywords::VIGILANCE,
        ),
        (
            "Gimli's Axe",
            "Molly Hayes, Runaway",
            3,
            0,
            Keywords::NONE,
            3,
            0,
            Keywords::MENACE,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, who, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let (p, t) = stats(&g, unit);
        let original = g.keywords(unit);
        let source = play(&mut g, name, None);
        activate(&mut g, source, 0, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (p + x, t + y), "{name}");
        assert_eq!(g.keywords(unit), original.union(k), "{name}");
        activate(&mut g, source, 0, Some(Target::Card(other)));
        assert_eq!(stats(&g, other), (2 + base_x, 2 + base_y));
        assert_eq!(g.keywords(other), kw);
        assert_eq!(stats(&g, unit), (p, t));
        assert_eq!(g.keywords(unit), original);
    }
    for (name, who, amount, kw) in [
        ("Equestrian Skill", "Squire", 3, Keywords::TRAMPLE),
        ("Equestrian Skill", "Bear Cub", 3, Keywords::NONE),
        ("Clutch of Undeath", "Walking Corpse", 3, Keywords::NONE),
        ("Clutch of Undeath", "Ancient Brontodon", -3, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, who, Zone::Battlefield);
        let (p, t) = stats(&g, unit);
        play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), (p + amount, t + amount), "{name}");
        assert_eq!(g.keywords(unit), kw);
    }
}

#[test]
fn upkeep_auras_observe_the_bearers_controller() {
    for (name, buff, life, damage) in [
        ("Wanderlust", 0, 1, true),
        ("Warp Artifact", 0, 1, true),
        ("Soul Bleed", 0, 1, false),
        ("Stab Wound", -2, 2, false),
        ("Unstable Mutation", 3, 0, false),
        ("Curse of Chains", 0, 0, false),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Palladium Myr", Zone::Battlefield);
        let other = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
        let bearer = if name == "Warp Artifact" { unit } else { other };
        let (p, t) = stats(&g, bearer);
        play(&mut g, name, Some(Target::Card(bearer)));
        crate::flows::start_step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(stats(&g, bearer), (p + buff, t + buff), "{name}");
        assert_eq!(g.object_view(bearer).tapped, name == "Curse of Chains");
        g.state.objects[bearer as usize].tapped = false;
        assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
        g.state.active = Q;
        crate::flows::start_step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 20 - life, "{name}");
        assert_eq!(g.object_view(bearer).tapped, name == "Curse of Chains");
        assert_eq!(
            g.counter_count(bearer, CounterKind::MinusOne),
            if name == "Unstable Mutation" { 1 } else { 0 }
        );
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.state.players[1].damage_received_this_turn > 0, damage);
    }
}

#[test]
fn optional_life_and_end_step_return_follow_the_source() {
    for name in ["Ajani's Mantra", "Recumbent Bliss"] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let lock = name == "Recumbent Bliss";
        play(&mut g, name, lock.then_some(Target::Card(unit)));
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        assert_eq!(g.can_block_pair(unit, attacker), !lock);
        crate::flows::start_step(&mut g, Step::Upkeep);
        for accept in [true, false] {
            let mut copy = g.clone();
            choose_when_ready(&mut copy, Action::ChooseOptional { accept });
            settle(&mut copy);
            assert_eq!(copy.state.players[0].life, if accept { 21 } else { 20 });
        }
    }
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mark = play(&mut g, "Mark of Fury", Some(Target::Card(unit)));
    assert!(g.keywords(unit).contains(Keywords::HASTE));
    crate::flows::start_step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(g.object_view(mark).zone, Zone::Hand);
    assert_eq!(g.keywords(unit), Keywords::NONE);
}

#[test]
fn tapped_creature_triggers_use_the_enchanted_object() {
    for name in ["Betrayal", "Insolence"] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, P, "Squire", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        if name == "Betrayal" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(other),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(unit)]);
        pay(&mut g);
        settle(&mut g);
        let tapper = put(&mut g, P, "Tyrant's Machine", Zone::Battlefield);
        activate(&mut g, tapper, 0, Some(Target::Card(unit)));
        assert!(g.object_view(unit).tapped);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Betrayal" { 1 } else { 0 }
        );
        assert_eq!(
            g.state.players[1].life,
            if name == "Insolence" { 18 } else { 20 }
        );
        assert_eq!(g.state.players[0].life, 20);
    }
}

#[test]
fn aura_targets_are_independent_of_entry_trigger_targets() {
    for (name, boost, kw) in [
        ("Galvanic Arc", 0, Keywords::FIRST_STRIKE),
        ("Lightning Diadem", 2, Keywords::NONE),
        ("Ancestral Vengeance", -1, Keywords::NONE),
        ("Cartouche of Strength", 1, Keywords::TRAMPLE),
        ("Cartouche of Zeal", 1, Keywords::HASTE),
        ("Cartouche of Ambition", 1, Keywords::LIFELINK),
        ("Triclopean Sight", 1, Keywords::VIGILANCE),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let targeted = name == "Ancestral Vengeance";
        let unit = if targeted { enemy } else { ally };
        let aura = put(&mut g, P, name, Zone::Hand);
        let untap = name == "Triclopean Sight";
        g.state.objects[unit as usize].tapped = untap;
        if name.starts_with("Cartouche") {
            let mut branch = g.clone();
            act(&mut branch, Action::AnnounceCast { card: aura });
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
        }
        cast(&mut g, aura, Some(Target::Card(unit)));
        if !untap {
            let target = match name {
                "Galvanic Arc" | "Lightning Diadem" => Target::Player(Q),
                "Ancestral Vengeance" => Target::Card(ally),
                _ => Target::Card(enemy),
            };
            choose_when_ready(&mut g, Action::ChooseTarget { target });
            if matches!(name, "Cartouche of Strength" | "Cartouche of Ambition") {
                choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
            }
        }
        settle(&mut g);
        let pt = if targeted { 2 + boost } else { 3 + boost };
        assert_eq!(stats(&g, unit), (pt, pt), "{name}");
        assert_eq!(g.keywords(unit), kw);
        match name {
            "Galvanic Arc" => assert_eq!(g.state.players[1].life, 17),
            "Lightning Diadem" => assert_eq!(g.state.players[1].life, 18),
            "Ancestral Vengeance" => assert_eq!(g.counter_count(ally, CounterKind::PlusOne), 1),
            "Cartouche of Strength" => {
                assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
                assert_eq!(g.object_view(ally).damage, 2);
            }
            "Cartouche of Zeal" => assert!(!g.can_block_pair(enemy, ally)),
            "Cartouche of Ambition" => assert_eq!(g.counter_count(enemy, CounterKind::MinusOne), 1),
            _ => {
                assert!(!g.object_view(unit).tapped);
                assert!(g.keywords(aura).contains(Keywords::FLASH));
            }
        }
    }
}

#[test]
fn aura_tokens_resolve_on_entry_death_or_a_granted_activation() {
    for (name, subtype, size, qty) in [
        ("Elephant Guide", "Elephant", 3, 1),
        ("Fists of Ironwood", "Saproling", 1, 2),
        ("Presence of Gond", "Elf", 1, 1),
        ("Cogworker's Puzzleknot", "Servo", 1, 2),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let source = play(
            &mut g,
            name,
            (subtype != "Servo").then_some(Target::Card(unit)),
        );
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
        match subtype {
            "Elephant" => {
                assert_eq!(stats(&g, unit), (5, 5));
                assert_eq!(count(&g), 0);
                resolve_on(&mut g, "Murder", unit);
            }
            "Saproling" => assert!(g.keywords(unit).contains(Keywords::TRAMPLE)),
            "Elf" => {
                granted(&mut g, source, 0, None);
                assert!(g.object_view(unit).tapped);
            }
            _ => {
                assert_eq!(count(&g), 1);
                activate(&mut g, source, 0, None);
                assert_eq!(g.object_view(source).zone, Zone::Graveyard);
            }
        }
        assert_eq!(count(&g), qty, "{name}");
        let token = (g.state.objects.len() - 1) as CardId;
        assert_eq!(stats(&g, token), (size, size));
        assert_eq!(g.object_view(token).controller, P);
        if subtype == "Elf" {
            assert!(g.has_subtype(token, "Warrior"));
        }
    }
}

#[test]
fn death_triggers_distinguish_the_bearer_from_other_creatures() {
    for name in ["Sadistic Glee", "Fate Foretold", "Dying Wail"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.record_control(g.object_ref(unit), Q, None);
        assert_eq!(g.object_view(unit).controller, Q);
        let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        play(&mut g, name, Some(Target::Card(unit)));
        resolve_on(&mut g, "Murder", other);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
        if name == "Sadistic Glee" {
            assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
            continue;
        }
        let cards = [0; 2].map(|_| put(&mut g, Q, "Plains", Zone::Hand));
        let spell = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(unit)));
        if name == "Dying Wail" {
            choose_when_ready(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            for card in cards {
                choose_when_ready(&mut g, Action::Discard { card });
            }
        }
        settle(&mut g);
        if name == "Fate Foretold" {
            for player in [P, Q] {
                assert_eq!(g.state.players[player.index()].cards_drawn_this_turn, 1);
            }
        } else {
            for card in cards {
                assert_eq!(g.object_view(card).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn equipment_can_be_reassigned_or_spent_at_instant_speed() {
    for (name, x, y, kw) in [
        ("Lightning Spear", 1, 0, Keywords::TRAMPLE),
        ("Leonin Bola", 0, 0, Keywords::NONE),
        ("Horned Helm", 1, 1, Keywords::TRAMPLE),
        ("Sparring Collar", 0, 0, Keywords::FIRST_STRIKE),
        ("Dúnedain Blade", 2, 1, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, P, "Squire", Zone::Battlefield);
        let (p, t) = stats(&g, second);
        let gear = play(&mut g, name, None);
        activate(&mut g, gear, 0, Some(Target::Card(first)));
        assert_eq!(stats(&g, first), (2 + x, 2 + y));
        assert_eq!(g.keywords(first), kw);
        if name == "Dúnedain Blade" {
            let mut branch = g.clone();
            announce_activation(&mut branch, gear, 1);
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(first),
                },
            );
        } else {
            crate::flows::start_step(&mut g, Step::BeginCombat);
            reject(
                &mut g,
                Action::AnnounceActivate {
                    card: gear,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
        }
        match name {
            "Lightning Spear" => {
                activate(&mut g, gear, 1, Some(Target::Player(Q)));
                assert_eq!(g.state.players[1].life, 17);
                assert_eq!(g.object_view(gear).zone, Zone::Graveyard);
            }
            "Leonin Bola" => {
                granted(&mut g, gear, 1, Some(Target::Card(second)));
                assert!(g.object_view(first).tapped && g.object_view(second).tapped);
                assert_eq!(g.object_view(gear).attached_to, None);
            }
            _ => {
                activate(&mut g, gear, 1, Some(Target::Card(second)));
                assert_eq!(stats(&g, second), (p + x, t + y));
                assert_eq!(g.keywords(second), kw);
            }
        }
        assert_eq!(stats(&g, first), (2, 2));
        assert_eq!(g.keywords(first), Keywords::NONE);
    }
}

#[test]
fn equipment_counts_charge_counters_or_attachments() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = super::permanents::pool("WWUB");
    let bracers = play(&mut g, "Opaline Bracers", None);
    assert_eq!(g.counter_count(bracers, CounterKind::Charge), 3);
    g.state.players[0].mana = [8; 6];
    let gauntlets = play(&mut g, "Golem-Skin Gauntlets", None);
    activate(&mut g, gauntlets, 0, Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (3, 2));
    activate(&mut g, bracers, 0, Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (7, 5));
    resolve_on(&mut g, "Disenchant", bracers);
    assert_eq!(stats(&g, unit), (3, 2));
}

#[test]
fn entry_attachments_trigger_and_can_move_to_another_creature() {
    for (name, x, y, kw) in [
        ("Galadhrim Bow", 1, 2, Keywords::REACH),
        ("Javelin of Lightning", 2, 0, Keywords::FIRST_STRIKE),
        ("Infinity Formula", 1, 2, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let gear = put(&mut g, P, name, Zone::Hand);
        g.state.objects[first as usize].tapped = true;
        cast(&mut g, gear, None);
        choose_when_ready(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        settle(&mut g);
        assert_eq!(
            g.keywords(gear).contains(Keywords::FLASH),
            name != "Infinity Formula"
        );
        assert_eq!(g.object_view(first).tapped, name != "Galadhrim Bow");
        assert_eq!(stats(&g, first), (2 + x, 2 + y));
        assert_eq!(g.keywords(first), kw);
        activate(&mut g, gear, 0, Some(Target::Card(second)));
        assert_eq!(stats(&g, first), (2, 2));
        assert_eq!(stats(&g, second), (3 + x, 3 + y));
        if name == "Infinity Formula" {
            crate::flows::attack(&mut g, second);
            settle(&mut g);
            assert_eq!(g.state.players[0].life, 22);
        }
        if name == "Javelin of Lightning" {
            g.state.active = Q;
            assert_eq!(stats(&g, second), (3, 3));
            assert_eq!(g.keywords(second), Keywords::NONE);
        }
    }
}

#[test]
fn attached_blocking_rules_survive_the_loss_of_creature_abilities() {
    for name in [
        "Cloak of Mists",
        "Aether Tunnel",
        "Tricks of the Trade",
        "Aqueous Form",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        play(&mut g, "Witness Protection", Some(Target::Card(unit)));
        crate::flows::attack(&mut g, unit);
        assert!(!g.can_block_pair(blocker, unit), "{name}");
        g.move_object(aura, Zone::Graveyard);
        assert!(g.can_block_pair(blocker, unit), "{name}");
    }
}

#[test]
fn battlehorns_grant_removable_trample_but_limit_blocks_independently() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let left = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let right = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let gear = play(&mut g, "Vorrac Battlehorns", None);
    activate(&mut g, gear, 0, Some(Target::Card(unit)));
    assert!(g.keywords(unit).contains(Keywords::TRAMPLE));
    play(&mut g, "Witness Protection", Some(Target::Card(unit)));
    assert!(!g.keywords(unit).contains(Keywords::TRAMPLE));
    crate::flows::attack(&mut g, unit);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    apply_raw_and_index(
        &mut g,
        Action::Block {
            attacker: unit,
            blocker: left,
        },
    );
    let second = Action::Block {
        attacker: unit,
        blocker: right,
    };
    assert!(!g.legal_actions().contains(&second));
    reject(&mut g, second.clone());
    g.move_object(gear, Zone::Graveyard);
    apply_raw_and_index(&mut g, second);
}

#[test]
fn attack_and_damage_events_grant_separate_rewards() {
    for name in [
        "Aqueous Form",
        "Vorrac Battlehorns",
        "Goggles of Night",
        "Prying Blade",
        "Shard of Broken Glass",
        "Greatsword of Tyr",
        "Favor of the Woods",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let left = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let right = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if matches!(name, "Aqueous Form" | "Favor of the Woods") {
            play(
                &mut g,
                name,
                Some(Target::Card(if name == "Aqueous Form" {
                    unit
                } else {
                    left
                })),
            );
        } else {
            let gear = play(&mut g, name, None);
            activate(&mut g, gear, 0, Some(Target::Card(unit)));
        }
        let card = g.top_library_card(P).unwrap();
        crate::flows::attack(&mut g, unit);
        match name {
            "Aqueous Form" => {
                assert!(!g.can_block_pair(left, unit));
                choose_when_ready(
                    &mut g,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Bottom,
                    },
                );
                settle(&mut g);
                assert_eq!(g.state.players[0].library.first(), Some(&card));
            }
            "Greatsword of Tyr" => {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(unit),
                    },
                );
                choose_targets(&mut g, &[Target::Card(left)]);
                settle(&mut g);
                assert!(g.object_view(left).tapped);
                assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
            }
            "Shard of Broken Glass" => {
                choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
                settle(&mut g);
                assert_eq!(stats(&g, unit), (4, 3));
                assert_eq!(g.state.players[0].library.len(), 6);
            }
            "Vorrac Battlehorns" | "Favor of the Woods" => {
                crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
                apply_raw_and_index(
                    &mut g,
                    Action::Block {
                        attacker: unit,
                        blocker: left,
                    },
                );
                if name == "Vorrac Battlehorns" {
                    assert!(g.keywords(unit).contains(Keywords::TRAMPLE));
                    reject(
                        &mut g,
                        Action::Block {
                            attacker: unit,
                            blocker: right,
                        },
                    );
                }
                act(&mut g, Action::FinishBlockers);
                settle(&mut g);
                assert_eq!(
                    g.state.players[0].life,
                    if name == "Favor of the Woods" { 23 } else { 20 }
                );
            }
            _ => {
                crate::flows::advance(&mut g, |g| g.state.step == Step::CombatDamage);
                if name == "Goggles of Night" {
                    choose_when_ready(
                        &mut g,
                        Action::ArrangeLibrary {
                            card,
                            destination: LibraryDestination::Bottom,
                        },
                    );
                    settle(&mut g);
                    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
                    assert_eq!(g.state.players[0].library.first(), Some(&card));
                } else {
                    settle(&mut g);
                    assert_eq!(g.state.players[1].life, 16);
                    assert_eq!(crate::flows::tokens(&g, P, Card(5302)).len(), 1);
                }
            }
        }
    }
}
