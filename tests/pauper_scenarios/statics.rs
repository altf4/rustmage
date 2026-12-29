//! Continuous effects, combat obligations, and triggered abilities in the Pauper creature pool.
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
fn begin_attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}
#[track_caller]
fn play(g: &mut Game, name: &str) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    id
}

#[test]
fn blocking_restrictions_differ_from_evasion() {
    for (name, evade) in [
        ("Craven Giant", false),
        ("Craven Knight", false),
        ("Goblin Raider", false),
        ("Hulking Goblin", false),
        ("Hulking Ogre", false),
        ("Jungle Lion", false),
        ("Ogre Taskmaster", false),
        ("Scavenging Scarab", false),
        ("Spineless Thug", false),
        ("Yellow Scarves Troops", false),
        ("Young Wei Recruits", false),
        ("Tormented Soul", true),
        ("Changeling Outcast", true),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, name, Zone::Battlefield);
        let opponent = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        assert!(!g.can_block_pair(unit, opponent), "{name}");
        assert_eq!(g.has_subtype(unit, "Camel"), name == "Changeling Outcast");
        g.state.active = Q;
        assert_eq!(g.can_block_pair(opponent, unit), !evade, "{name}");
    }
}

#[test]
fn evasion_uses_the_blockers_actual_power_color_type_and_abilities() {
    for (name, able, unable) in [
        ("Amrou Kithkin", "Bear Cub", "Hill Giant"),
        ("Fleet-Footed Monk", "Elvish Mystic", "Bear Cub"),
        ("Wandering Wolf", "Bear Cub", "Elvish Mystic"),
        ("Audacious Infiltrator", "Bear Cub", "Palladium Myr"),
        ("Fen Hauler", "Bear Cub", "Palladium Myr"),
        ("Bog Rats", "Bear Cub", "Wall of Wood"),
        ("Rampart Crawler", "Bear Cub", "Wall of Wood"),
        ("Deathcult Rogue", "Deathcult Rogue", "Bear Cub"),
        ("Barrenton Cragtreads", "Bear Cub", "Hill Giant"),
        ("Mudbrawler Raiders", "Bear Cub", "Wind Drake"),
        ("Raven's Run Dragoon", "Bear Cub", "Walking Corpse"),
        ("Sacred Knight", "Bear Cub", "Hill Giant"),
        ("Sootwalkers", "Bear Cub", "Savannah Lions"),
        ("Wanderbrine Rootcutters", "Hill Giant", "Bear Cub"),
        ("Orchard Spirit", "Deadly Recluse", "Bear Cub"),
        ("Spire Tracer", "Wind Drake", "Bear Cub"),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let yes = put(&mut g, Q, able, Zone::Battlefield);
        let no = put(&mut g, Q, unable, Zone::Battlefield);
        assert!(g.can_block_pair(yes, unit), "{name}");
        assert!(!g.can_block_pair(no, unit), "{name}");
        if name == "Sacred Knight" {
            let black = put(&mut g, Q, "Walking Corpse", Zone::Battlefield);
            assert!(!g.can_block_pair(black, unit));
        }
        if name == "Fen Hauler" {
            let mut cast_game = scenario(P);
            let card = put(&mut cast_game, P, name, Zone::Hand);
            cast_game.state.players[0].mana = [0, 0, 1, 0, 0, 5];
            reject(&mut cast_game, Action::AnnounceCast { card });
            put(&mut cast_game, P, "Ornithopter", Zone::Battlefield);
            apply_raw_and_index(&mut cast_game, Action::AnnounceCast { card });
        }
    }
}

#[test]
fn extra_blockers_and_combat_requirements_use_the_current_declaration() {
    for (name, printed, extra, alone) in [
        ("Flameborn Hellion", Keywords::HASTE, false, false),
        (
            "Impetuous Sunchaser",
            Keywords::FLYING.union(Keywords::HASTE),
            false,
            false,
        ),
        ("Reckless Brute", Keywords::HASTE, false, false),
        ("Riot Piker", Keywords::FIRST_STRIKE, false, false),
        ("Urborg Drake", Keywords::FLYING, false, false),
        ("Utvara Scalper", Keywords::FLYING, false, false),
        ("Valley Dasher", Keywords::HASTE, false, false),
        ("Mage-Ring Bully", Keywords::NONE, false, false),
        ("Jackal Familiar", Keywords::NONE, false, true),
        ("Mogg Flunkies", Keywords::NONE, false, true),
        ("Ember Beast", Keywords::NONE, false, true),
        (
            "Foriysian Interceptor",
            Keywords::FLASH.union(Keywords::DEFENDER),
            true,
            false,
        ),
        ("Night Market Guard", Keywords::NONE, true, false),
        ("Spike-Tailed Ceratops", Keywords::NONE, true, false),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(unit), printed, "{name}");
        if extra {
            assert_eq!(g.blocker_capacity(unit), 2, "{name}");
            continue;
        }
        if name == "Mage-Ring Bully" {
            let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(unit)));
            settle(&mut g);
            assert_eq!(stats(&g, unit), (6, 6));
        }
        begin_attackers(&mut g);
        if alone {
            reject(&mut g, Action::Attack { card: unit });
            let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            act(&mut g, Action::Attack { card: unit });
            reject(&mut g, Action::FinishAttackers);
            act(&mut g, Action::Attack { card: friend });
        } else {
            reject(&mut g, Action::FinishAttackers);
            act(&mut g, Action::Attack { card: unit });
        }
        act(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn subtype_checks_follow_controller_and_other_permanent_qualifiers() {
    for (name, power, toughness, x, y, bonus, printed, other, player) in [
        (
            "Armory Guard",
            2,
            5,
            0,
            0,
            Keywords::VIGILANCE,
            Keywords::NONE,
            "Dimir Guildgate",
            P,
        ),
        (
            "Boggart Sprite-Chaser",
            1,
            2,
            1,
            1,
            Keywords::FLYING,
            Keywords::NONE,
            "Glamermite",
            P,
        ),
        (
            "Griffin Rider",
            1,
            1,
            3,
            3,
            Keywords::FLYING,
            Keywords::NONE,
            "Wild Griffin",
            P,
        ),
        (
            "Headstrong Brute",
            3,
            3,
            0,
            0,
            Keywords::MENACE,
            Keywords::CANT_BLOCK,
            "Swab Goblin",
            P,
        ),
        (
            "Kird Ape",
            1,
            1,
            1,
            2,
            Keywords::NONE,
            Keywords::NONE,
            "Forest",
            P,
        ),
        (
            "Kithkin Greatheart",
            2,
            1,
            1,
            1,
            Keywords::FIRST_STRIKE,
            Keywords::NONE,
            "Hill Giant",
            P,
        ),
        (
            "Mire Kavu",
            3,
            2,
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Swamp",
            P,
        ),
        (
            "Night Revelers",
            4,
            4,
            0,
            0,
            Keywords::HASTE,
            Keywords::NONE,
            "Squire",
            Q,
        ),
        (
            "Pterodon Knight",
            3,
            3,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            "Ancient Brontodon",
            P,
        ),
        (
            "Shaper Apprentice",
            2,
            1,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            "Mire Triton",
            P,
        ),
        (
            "Skirk Outrider",
            2,
            2,
            2,
            2,
            Keywords::TRAMPLE,
            Keywords::NONE,
            "Bogstomper",
            P,
        ),
        (
            "Thrash of Raptors",
            3,
            3,
            2,
            0,
            Keywords::TRAMPLE,
            Keywords::NONE,
            "Ancient Brontodon",
            P,
        ),
        (
            "Water Wurm",
            1,
            1,
            0,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Island",
            Q,
        ),
        (
            "Woolly Mammoths",
            3,
            2,
            0,
            0,
            Keywords::TRAMPLE,
            Keywords::NONE,
            "Ice Tunnel",
            P,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        put(&mut g, player.other(), other, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
        let aid = put(&mut g, player, other, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power + x, toughness + y), "{name}");
        assert_eq!(g.keywords(unit), printed.union(bonus), "{name}");
        let twice = put(&mut g, player, other, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power + x, toughness + y), "{name}");
        g.move_object(aid, Zone::Exile);
        g.move_object(twice, Zone::Exile);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
    }
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Wild Nacatl", Zone::Battlefield);
    assert_eq!(stats(&g, cat), (1, 1));
    for (land, size) in [("Plains", 2), ("Plains", 2), ("Mountain", 3)] {
        put(&mut g, P, land, Zone::Battlefield);
        assert_eq!(stats(&g, cat), (size, size));
    }
}

#[test]
fn control_thresholds_include_the_source_and_count_each_permanent_once() {
    for (name, power, toughness, x, y, bonus, printed, needed) in [
        (
            "Aeronaut Tinkerer",
            2,
            3,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            1,
        ),
        (
            "Foundry Screecher",
            2,
            1,
            1,
            0,
            Keywords::NONE,
            Keywords::FLYING,
            1,
        ),
        (
            "Scrapyard Mongrel",
            3,
            3,
            2,
            0,
            Keywords::TRAMPLE,
            Keywords::NONE,
            1,
        ),
        (
            "Ardent Recruit",
            1,
            1,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            3,
        ),
        (
            "Auriok Sunchaser",
            1,
            1,
            2,
            2,
            Keywords::FLYING,
            Keywords::NONE,
            3,
        ),
        (
            "Carapace Forger",
            2,
            2,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            3,
        ),
        (
            "Chrome Steed",
            2,
            2,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            2,
        ),
        (
            "Ghalma's Warden",
            2,
            4,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            3,
        ),
        (
            "Razorfield Rhino",
            4,
            4,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            2,
        ),
        (
            "Snapsail Glider",
            2,
            2,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            2,
        ),
        (
            "Spire Serpent",
            3,
            5,
            2,
            2,
            Keywords::NONE,
            Keywords::DEFENDER,
            3,
        ),
        (
            "Crash of Rhino Beetles",
            5,
            5,
            10,
            10,
            Keywords::NONE,
            Keywords::TRAMPLE,
            10,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let fixture = if needed == 10 {
            "Forest"
        } else {
            "Ornithopter"
        };
        put(&mut g, Q, fixture, Zone::Battlefield);
        for _ in 1..needed {
            put(&mut g, P, fixture, Zone::Battlefield);
        }
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
        if name == "Spire Serpent" {
            let mut attack = g.clone();
            begin_attackers(&mut attack);
            reject(&mut attack, Action::Attack { card: unit });
        }
        let final_one = put(&mut g, P, fixture, Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power + x, toughness + y), "{name}");
        assert_eq!(g.keywords(unit), printed.union(bonus), "{name}");
        if name == "Spire Serpent" {
            let mut attack = g.clone();
            begin_attackers(&mut attack);
            act(&mut attack, Action::Attack { card: unit });
        }
        g.move_object(final_one, Zone::Exile);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
    }
}

#[test]
fn graveyard_checks_distinguish_card_count_from_distinct_card_types() {
    for (name, power, toughness, x, y, bonus, printed, threshold) in [
        (
            "Anurid Barkripper",
            2,
            2,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            7,
        ),
        (
            "Battlewise Aven",
            2,
            2,
            1,
            1,
            Keywords::FIRST_STRIKE,
            Keywords::FLYING,
            7,
        ),
        (
            "Mystic Familiar",
            1,
            2,
            1,
            1,
            Keywords::PROTECTION_BLACK,
            Keywords::FLYING,
            7,
        ),
        (
            "Mystic Visionary",
            2,
            1,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            7,
        ),
        (
            "Mystic Zealot",
            2,
            4,
            1,
            1,
            Keywords::FLYING,
            Keywords::NONE,
            7,
        ),
        (
            "Springing Tiger",
            3,
            3,
            2,
            2,
            Keywords::NONE,
            Keywords::NONE,
            7,
        ),
        (
            "Backwoods Survivalists",
            4,
            3,
            1,
            1,
            Keywords::TRAMPLE,
            Keywords::NONE,
            4,
        ),
        (
            "Hound of the Farbogs",
            5,
            3,
            0,
            0,
            Keywords::MENACE,
            Keywords::NONE,
            4,
        ),
        (
            "Inquisitor's Ox",
            2,
            5,
            1,
            0,
            Keywords::VIGILANCE,
            Keywords::NONE,
            4,
        ),
        (
            "Kessig Dire Swine",
            6,
            6,
            0,
            0,
            Keywords::TRAMPLE,
            Keywords::NONE,
            4,
        ),
        (
            "Moldgraf Scavenger",
            0,
            4,
            3,
            0,
            Keywords::NONE,
            Keywords::NONE,
            4,
        ),
        (
            "Moorland Drifter",
            2,
            2,
            0,
            0,
            Keywords::FLYING,
            Keywords::NONE,
            4,
        ),
        (
            "Thraben Foulbloods",
            3,
            2,
            1,
            1,
            Keywords::MENACE,
            Keywords::NONE,
            4,
        ),
        (
            "Jace's Phantasm",
            1,
            1,
            4,
            4,
            Keywords::NONE,
            Keywords::FLYING,
            10,
        ),
        (
            "Murasa Behemoth",
            5,
            5,
            3,
            3,
            Keywords::NONE,
            Keywords::TRAMPLE,
            1,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let owner = if threshold == 10 { Q } else { P };
        put(&mut g, owner.other(), "Forest", Zone::Graveyard);
        if threshold == 4 {
            for card in ["Bear Cub", "Hill Giant", "Shock", "Manalith"] {
                put(&mut g, owner, card, Zone::Graveyard);
            }
        } else {
            for _ in 1..threshold {
                put(&mut g, owner, "Bear Cub", Zone::Graveyard);
            }
        }
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
        let last = put(&mut g, owner, "Forest", Zone::Graveyard);
        assert_eq!(stats(&g, unit), (power + x, toughness + y), "{name}");
        assert_eq!(g.keywords(unit), printed.union(bonus), "{name}");
        g.move_object(last, Zone::Exile);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
    }
}

#[test]
fn dynamic_power_or_toughness_uses_the_right_side_of_the_board() {
    for (name, printed, permanent, first, second) in [
        (
            "Aven Trailblazer",
            Keywords::FLYING,
            "Plains",
            (2, 1),
            (2, 2),
        ),
        ("Matca Rioters", Keywords::NONE, "Plains", (1, 1), (2, 2)),
        (
            "Drift of the Dead",
            Keywords::DEFENDER,
            "Ice Tunnel",
            (1, 1),
            (2, 2),
        ),
        (
            "Freedom Fighter Recruit",
            Keywords::NONE,
            "Bear Cub",
            (2, 2),
            (3, 2),
        ),
        (
            "Krovikan Mist",
            Keywords::FLYING,
            "Narcomoeba",
            (3, 3),
            (4, 4),
        ),
        (
            "Pestilence Rats",
            Keywords::NONE,
            "Muck Rats",
            (2, 3),
            (3, 3),
        ),
        // A noncreature Kindred permanent with changeling counts for its subtypes.
        (
            "Krovikan Mist",
            Keywords::FLYING,
            "Firdoch Core",
            (3, 3),
            (4, 4),
        ),
        (
            "Pestilence Rats",
            Keywords::NONE,
            "Firdoch Core",
            (2, 3),
            (3, 3),
        ),
        (
            "Swarm of Rats",
            Keywords::NONE,
            "Firdoch Core",
            (2, 1),
            (3, 1),
        ),
        ("Swarm of Rats", Keywords::NONE, "Muck Rats", (2, 1), (3, 1)),
        (
            "Traproot Kami",
            Keywords::DEFENDER.union(Keywords::REACH),
            "Forest",
            (0, 2),
            (0, 3),
        ),
    ] {
        let mut g = scenario(P);
        put(&mut g, Q, permanent, Zone::Battlefield);
        put(&mut g, P, permanent, Zone::Battlefield);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(unit), printed);
        assert_eq!(stats(&g, unit), first, "{name}");
        let another = put(
            &mut g,
            P,
            if permanent == "Plains" {
                "Island"
            } else {
                permanent
            },
            Zone::Battlefield,
        );
        assert_eq!(stats(&g, unit), second, "{name}");
        g.move_object(another, Zone::Exile);
        assert_eq!(stats(&g, unit), first, "{name}");
    }
}

#[test]
fn scaling_bonuses_count_matching_cards_or_permanents() {
    for (name, power, toughness, x, y, _, _, other, zone) in [
        (
            "Kavu Scout",
            0,
            2,
            1,
            0,
            Keywords::NONE,
            Keywords::NONE,
            "Plains",
            Zone::Battlefield,
        ),
        (
            "Militant Inquisitor",
            2,
            3,
            1,
            0,
            Keywords::NONE,
            Keywords::NONE,
            "Bone Saw",
            Zone::Battlefield,
        ),
        (
            "Nim Lasher",
            1,
            1,
            1,
            0,
            Keywords::NONE,
            Keywords::NONE,
            "Ornithopter",
            Zone::Battlefield,
        ),
        (
            "Liliana's Elite",
            1,
            1,
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Hill Giant",
            Zone::Graveyard,
        ),
        (
            "Salvage Slasher",
            1,
            1,
            1,
            0,
            Keywords::NONE,
            Keywords::NONE,
            "Ornithopter",
            Zone::Graveyard,
        ),
        (
            "Yavimaya Enchantress",
            2,
            2,
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Pacifism",
            Zone::Battlefield,
        ),
        (
            "Aura Gnarlid",
            2,
            2,
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            "Pacifism",
            Zone::Battlefield,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        put(&mut g, Q, other, zone);
        let count = i128::from(other == "Pacifism");
        assert_eq!(
            stats(&g, unit),
            (power + count * x, toughness + count * y),
            "{name}"
        );
        put(&mut g, P, other, zone);
        let last = put(
            &mut g,
            P,
            if other == "Plains" { "Island" } else { other },
            zone,
        );
        assert_eq!(
            stats(&g, unit),
            (power + (count + 2) * x, toughness + (count + 2) * y),
            "{name}"
        );
        if name == "Aura Gnarlid" {
            assert!(!g.can_block_pair(blocker, unit));
        }
        g.move_object(last, Zone::Exile);
        assert_eq!(
            stats(&g, unit),
            (power + (count + 1) * x, toughness + (count + 1) * y),
            "{name}"
        );
    }
}

fn equip(g: &mut Game, source: CardId, recipient: CardId) {
    announce_activation(g, source, 0);
    choose_targets(g, &[Target::Card(recipient)]);
    pay(g);
    settle(g);
}
#[test]
fn equipment_bonuses_count_attachments_and_move_with_the_equipment() {
    for (name, power, toughness, x, y, bonus, printed, each) in [
        (
            "Armed Assailant",
            1,
            3,
            2,
            0,
            Keywords::MENACE,
            Keywords::DEATHTOUCH,
            false,
        ),
        (
            "Auriok Glaivemaster",
            1,
            1,
            1,
            1,
            Keywords::FIRST_STRIKE,
            Keywords::NONE,
            false,
        ),
        (
            "Kitesail Apprentice",
            1,
            1,
            1,
            1,
            Keywords::FLYING,
            Keywords::NONE,
            false,
        ),
        (
            "Leonin Den-Guard",
            1,
            3,
            1,
            1,
            Keywords::VIGILANCE,
            Keywords::NONE,
            false,
        ),
        (
            "Skyhunter Cub",
            2,
            2,
            1,
            1,
            Keywords::FLYING,
            Keywords::NONE,
            false,
        ),
        (
            "Sunspear Shikari",
            2,
            2,
            0,
            0,
            Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
            Keywords::NONE,
            false,
        ),
        (
            "Goblin Gaveleer",
            1,
            1,
            2,
            0,
            Keywords::NONE,
            Keywords::TRAMPLE,
            true,
        ),
        (
            "Myr Adapter",
            1,
            1,
            1,
            1,
            Keywords::NONE,
            Keywords::NONE,
            true,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let next = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let first = put(&mut g, P, "Bone Saw", Zone::Battlefield);
        let second = put(&mut g, P, "Bone Saw", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        for item in [first, second] {
            equip(&mut g, item, unit);
        }
        let times = if each { 2 } else { 1 };
        assert_eq!(
            stats(&g, unit),
            (power + 2 + x * times, toughness + y * times),
            "{name}"
        );
        assert_eq!(g.keywords(unit), printed.union(bonus), "{name}");
        equip(&mut g, first, next);
        assert_eq!(stats(&g, unit), (power + 1 + x, toughness + y), "{name}");
        equip(&mut g, second, next);
        assert_eq!(stats(&g, unit), (power, toughness), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
    }
}

#[test]
fn conditional_bonuses_follow_draws_hand_size_life_and_turn_changes() {
    for (name, power, toughness, x, y, bonus, printed) in [
        (
            "Akki Underling",
            2,
            1,
            2,
            1,
            Keywords::FIRST_STRIKE,
            Keywords::NONE,
        ),
        (
            "Demon's Jester",
            2,
            2,
            2,
            1,
            Keywords::NONE,
            Keywords::FLYING,
        ),
        (
            "Thresher Lizard",
            3,
            2,
            1,
            2,
            Keywords::NONE,
            Keywords::NONE,
        ),
        ("Eyekite", 1, 2, 2, 0, Keywords::NONE, Keywords::FLYING),
        (
            "Spinehorn Minotaur",
            2,
            3,
            0,
            0,
            Keywords::DOUBLE_STRIKE,
            Keywords::NONE,
        ),
        ("Giant Tortoise", 1, 1, 0, 3, Keywords::NONE, Keywords::NONE),
        (
            "Castle Raptors",
            3,
            3,
            0,
            2,
            Keywords::NONE,
            Keywords::FLYING,
        ),
        (
            "Prickleboar",
            3,
            3,
            2,
            0,
            Keywords::FIRST_STRIKE,
            Keywords::NONE,
        ),
        ("Wildwood Geist", 3, 3, 2, 2, Keywords::NONE, Keywords::NONE),
        (
            "Ruthless Cullblade",
            2,
            1,
            2,
            1,
            Keywords::NONE,
            Keywords::NONE,
        ),
        ("Spur Grappler", 2, 1, 2, 1, Keywords::NONE, Keywords::NONE),
        (
            "Ainok Artillerist",
            4,
            1,
            0,
            0,
            Keywords::REACH,
            Keywords::NONE,
        ),
        ("Lightwalker", 2, 1, 0, 0, Keywords::FLYING, Keywords::NONE),
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let unit = put(&mut g, P, name, Zone::Battlefield);
            let mut counters = 0;
            match name {
                "Eyekite" | "Spinehorn Minotaur" => {
                    g.state.players[0].cards_drawn_this_turn = if enabled { 2 } else { 1 }
                }
                "Giant Tortoise" | "Castle Raptors" => {
                    g.state.objects[unit as usize].tapped = !enabled
                }
                "Prickleboar" | "Wildwood Geist" => g.state.active = if enabled { P } else { Q },
                "Ruthless Cullblade" => g.state.players[1].life = if enabled { 10 } else { 11 },
                "Spur Grappler" => {
                    let land = put(&mut g, P, "Forest", Zone::Battlefield);
                    g.state.objects[land as usize].tapped = enabled;
                }
                "Ainok Artillerist" | "Lightwalker" => {
                    counters = i128::from(enabled);
                    g.state.objects[unit as usize].counters.plus_one = u64::from(enabled);
                }
                _ => {
                    let size = match name {
                        "Akki Underling" => 6 + usize::from(enabled),
                        "Demon's Jester" => usize::from(!enabled),
                        "Thresher Lizard" => 1 + usize::from(!enabled),
                        _ => unreachable!(),
                    };
                    for _ in 0..size {
                        put(&mut g, P, "Forest", Zone::Hand);
                    }
                }
            }
            let (dx, dy, kw) = if enabled {
                (x, y, printed.union(bonus))
            } else {
                (0, 0, printed)
            };
            assert_eq!(
                stats(&g, unit),
                (power + counters + dx, toughness + counters + dy),
                "{name}"
            );
            assert_eq!(g.keywords(unit), kw, "{name}");
        }
    }
}

#[test]
fn stat_lords_qualify_both_controller_and_creature_type() {
    for (name, fixture, (p, t), x, y, mine, theirs, self_boost) in [
        (
            "Anaba Spirit Crafter",
            "Canyon Minotaur",
            (1, 3),
            1,
            0,
            true,
            true,
            true,
        ),
        (
            "Battleground Geist",
            "Moss Kami",
            (3, 3),
            1,
            0,
            true,
            false,
            false,
        ),
        (
            "Bonesplitter Sliver",
            "Metallic Sliver",
            (2, 2),
            2,
            0,
            true,
            true,
            true,
        ),
        (
            "Cleaving Sliver",
            "Metallic Sliver",
            (2, 2),
            2,
            0,
            true,
            false,
            true,
        ),
        (
            "Kobold Taskmaster",
            "Crimson Kobolds",
            (1, 2),
            1,
            0,
            true,
            false,
            false,
        ),
        (
            "Muscle Sliver",
            "Metallic Sliver",
            (1, 1),
            1,
            1,
            true,
            true,
            true,
        ),
        (
            "Plated Sliver",
            "Metallic Sliver",
            (1, 1),
            0,
            1,
            true,
            true,
            true,
        ),
        (
            "Predatory Sliver",
            "Metallic Sliver",
            (1, 1),
            1,
            1,
            true,
            false,
            true,
        ),
        (
            "Sinew Sliver",
            "Metallic Sliver",
            (1, 1),
            1,
            1,
            true,
            true,
            true,
        ),
        (
            "Watcher Sliver",
            "Metallic Sliver",
            (2, 2),
            0,
            2,
            true,
            true,
            true,
        ),
        (
            "Veteran Armorer",
            "Bear Cub",
            (2, 2),
            0,
            1,
            true,
            false,
            false,
        ),
        (
            "Veteran Armorsmith",
            "Squire",
            (2, 3),
            0,
            1,
            true,
            false,
            false,
        ),
        (
            "Veteran Swordsmith",
            "Squire",
            (3, 2),
            1,
            0,
            true,
            false,
            false,
        ),
        (
            "One-Eyed Scarecrow",
            "Wind Drake",
            (2, 3),
            -1,
            0,
            false,
            true,
            false,
        ),
        (
            "Stalwart Shield-Bearers",
            "Wall of Wood",
            (0, 3),
            0,
            2,
            true,
            false,
            false,
        ),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, fixture, Zone::Battlefield);
        let b = put(&mut g, Q, fixture, Zone::Battlefield);
        let (u, v) = stats(&g, a);
        let lord = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(
            stats(&g, lord),
            if self_boost { (p + x, t + y) } else { (p, t) },
            "{name}"
        );
        for (unit, affected) in [(a, mine), (b, theirs)] {
            assert_eq!(
                stats(&g, unit),
                if affected { (u + x, v + y) } else { (u, v) },
                "{name}"
            );
        }
        g.move_object(lord, Zone::Exile);
        assert_eq!(stats(&g, a), (u, v), "{name}");
        assert_eq!(stats(&g, b), (u, v), "{name}");
    }
}

#[test]
fn keyword_lords_distinguish_symmetric_and_one_sided_grants() {
    for (name, keyword, both) in [
        ("Battering Sliver", Keywords::TRAMPLE, true),
        ("Blur Sliver", Keywords::HASTE, false),
        ("Groundshaker Sliver", Keywords::TRAMPLE, false),
        ("Heart Sliver", Keywords::HASTE, true),
        ("Horned Sliver", Keywords::TRAMPLE, true),
        ("Lancer Sliver", Keywords::FIRST_STRIKE, false),
        ("Reflex Sliver", Keywords::HASTE, true),
        ("Sentinel Sliver", Keywords::VIGILANCE, false),
        ("Spinneret Sliver", Keywords::REACH, true),
        ("Spitting Sliver", Keywords::FIRST_STRIKE, true),
        ("Striking Sliver", Keywords::FIRST_STRIKE, false),
        ("Synchronous Sliver", Keywords::VIGILANCE, true),
        ("Talon Sliver", Keywords::FIRST_STRIKE, true),
        ("Two-Headed Sliver", Keywords::MENACE, true),
        ("Winged Sliver", Keywords::FLYING, true),
        ("Herald of Dromoka", Keywords::VIGILANCE, false),
        ("Caterwauling Boggart", Keywords::MENACE, false),
    ] {
        let mut g = scenario(P);
        let fixture = match name {
            "Herald of Dromoka" => "Canyon Minotaur",
            "Caterwauling Boggart" => "Swab Goblin",
            _ => "Metallic Sliver",
        };
        let a = put(&mut g, P, fixture, Zone::Battlefield);
        let b = put(&mut g, Q, fixture, Zone::Battlefield);
        let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let lord = put(&mut g, P, name, Zone::Battlefield);
        let core = put(&mut g, P, "Firdoch Core", Zone::Battlefield);
        // The Boggart says “Goblins” and “Elementals”. The other grants
        // explicitly say “creatures”, even when they apply to both players.
        let includes_kindred = name == "Caterwauling Boggart";
        assert_eq!(
            g.keywords(core).contains(keyword),
            includes_kindred,
            "{name}"
        );
        announce_activation(&mut g, core, 1);
        pay(&mut g);
        settle(&mut g);
        assert!(g.keywords(core).contains(keyword), "{name}");
        g.finish_cleanup();
        assert_eq!(
            g.keywords(core).contains(keyword),
            includes_kindred,
            "{name}"
        );
        assert!(g.keywords(lord).contains(keyword), "{name}");
        assert!(g.keywords(a).contains(keyword), "{name}");
        assert_eq!(g.keywords(b).contains(keyword), both, "{name}");
        assert!(!g.keywords(cub).contains(keyword), "{name}");
        if name == "Caterwauling Boggart" {
            let elemental = put(&mut g, P, "Air Elemental", Zone::Battlefield);
            assert!(g.keywords(elemental).contains(keyword));
        }
        g.move_object(lord, Zone::Exile);
        assert!(!g.keywords(a).contains(keyword), "{name}");
        assert!(!g.keywords(b).contains(keyword), "{name}");
    }
}

#[test]
fn lords_grant_only_to_controlled_creatures_with_plus_one_counters() {
    for (name, keyword) in [
        ("Bushmaster, Coiled Henchman", Keywords::DEATHTOUCH),
        ("Crowned Ceratok", Keywords::TRAMPLE),
    ] {
        let mut g = scenario(P);
        let lord = put(&mut g, P, name, Zone::Battlefield);
        assert!(g.keywords(lord).contains(keyword));
        for owner in [P, Q] {
            let unit = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
            assert!(!g.keywords(unit).contains(keyword));
            g.state.objects[unit as usize].counters.plus_one = 1;
            assert_eq!(g.keywords(unit).contains(keyword), owner == P);
        }
    }
}

#[test]
fn landfall_resolves_only_for_own_lands_and_expires_at_cleanup() {
    for (name, (p, t), printed, growth, temporary) in [
        (
            "Belligerent Whiptail",
            (4, 2),
            Keywords::NONE,
            0,
            Keywords::FIRST_STRIKE,
        ),
        (
            "Fledgling Griffin",
            (2, 2),
            Keywords::NONE,
            0,
            Keywords::FLYING,
        ),
        (
            "Geyserfield Stalker",
            (3, 2),
            Keywords::MENACE,
            2,
            Keywords::NONE,
        ),
        (
            "Hagra Crocodile",
            (3, 1),
            Keywords::CANT_BLOCK,
            2,
            Keywords::NONE,
        ),
        (
            "Makindi Sliderunner",
            (2, 1),
            Keywords::TRAMPLE,
            1,
            Keywords::NONE,
        ),
        (
            "Ondu Greathorn",
            (2, 3),
            Keywords::FIRST_STRIKE,
            2,
            Keywords::NONE,
        ),
        (
            "Plated Geopede",
            (1, 1),
            Keywords::FIRST_STRIKE,
            2,
            Keywords::NONE,
        ),
        (
            "Snapping Creeper",
            (2, 3),
            Keywords::NONE,
            0,
            Keywords::VIGILANCE,
        ),
        (
            "Wave-Wing Elemental",
            (3, 4),
            Keywords::FLYING,
            2,
            Keywords::NONE,
        ),
        ("Windrider Eel", (2, 2), Keywords::FLYING, 2, Keywords::NONE),
        ("Sporemound", (3, 3), Keywords::NONE, 0, Keywords::NONE),
        (
            "Grazing Gladehart",
            (2, 2),
            Keywords::NONE,
            0,
            Keywords::NONE,
        ),
        (
            "Jaddi Offshoot",
            (0, 3),
            Keywords::DEFENDER,
            0,
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let land = put(&mut g, P, "Forest", Zone::Hand);
        act(&mut g, Action::PlayLand { card: land });
        if name == "Grazing Gladehart" {
            crate::flows::choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
        }
        settle(&mut g);
        assert_eq!(stats(&g, unit), (p + growth, t + growth), "{name}");
        assert_eq!(g.keywords(unit), printed.union(temporary), "{name}");
        assert_eq!(
            g.state.players[0].life,
            match name {
                "Jaddi Offshoot" => 21,
                "Grazing Gladehart" => 22,
                _ => 20,
            }
        );
        if name == "Sporemound" {
            let saproling = (g.state.objects.len() - 1) as CardId;
            assert!(g.has_subtype(saproling, "Saproling"));
            assert_eq!(stats(&g, saproling), (1, 1));
            assert_eq!(g.object_view(saproling).controller, P);
        }
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (p, t), "{name}");
        assert_eq!(g.keywords(unit), printed, "{name}");
        let land = put(&mut g, Q, "Forest", Zone::Hand);
        g.state.active = Q;
        g.state.step = Step::Main1;
        g.state.priority = Q;
        g.state.pending = Pending::Priority;
        act(&mut g, Action::PlayLand { card: land });
        assert!(g.state.stack.is_empty(), "{name}");
    }
}

#[test]
fn heroic_watches_the_cast_target_and_keeps_permanent_counters() {
    for (name, (p, t), printed, amount) in [
        ("Akroan Skyguard", (1, 1), Keywords::FLYING, 1),
        ("Lagonna-Band Trailblazer", (0, 4), Keywords::NONE, 1),
        ("Pheres-Band Thunderhoof", (3, 4), Keywords::NONE, 2),
        ("Satyr Hoplite", (1, 1), Keywords::NONE, 1),
        ("Setessan Oathsworn", (1, 1), Keywords::NONE, 2),
        ("Staunch-Hearted Warrior", (2, 2), Keywords::NONE, 2),
        ("War-Wing Siren", (1, 3), Keywords::FLYING, 1),
        ("Wingsteed Rider", (2, 2), Keywords::FLYING, 1),
        ("Setessan Battle Priest", (1, 3), Keywords::NONE, 0),
        ("Chorus of the Tides", (3, 2), Keywords::FLYING, 0),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for recipient in [other, unit] {
            let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(recipient)));
            if recipient == unit && name == "Chorus of the Tides" {
                let card = g.top_library_card(P).unwrap();
                crate::flows::choose_when_ready(
                    &mut g,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Bottom,
                    },
                );
                assert_ne!(g.top_library_card(P), Some(card));
            }
            settle(&mut g);
            assert_eq!(
                g.object_view(unit).counters.plus_one,
                if recipient == unit { amount } else { 0 },
                "{name}"
            );
        }
        assert_eq!(g.keywords(unit), printed, "{name}");
        assert_eq!(
            g.state.players[0].life,
            if name == "Setessan Battle Priest" {
                22
            } else {
                20
            }
        );
        g.finish_cleanup();
        assert_eq!(
            stats(&g, unit),
            (p + i128::from(amount), t + i128::from(amount)),
            "{name}"
        );
    }
}

#[test]
fn battalion_fires_at_three_declared_attackers() {
    for (name, (p, t), x, y, keyword) in [
        ("Boros Elite", (1, 1), 2, 2, Keywords::NONE),
        ("Boros Mastiff", (2, 2), 0, 0, Keywords::LIFELINK),
        ("Daring Skyjek", (3, 1), 0, 0, Keywords::FLYING),
        ("Nav Squad Commandos", (3, 5), 1, 1, Keywords::NONE),
        ("Warmind Infantry", (2, 3), 2, 0, Keywords::NONE),
        ("Wojek Halberdiers", (3, 2), 0, 0, Keywords::FIRST_STRIKE),
        ("Bomber Corps", (1, 2), 0, 0, Keywords::NONE),
    ] {
        for total in [2, 3] {
            let mut g = scenario(P);
            let unit = put(&mut g, P, name, Zone::Battlefield);
            let allies = [
                unit,
                put(&mut g, P, "Bear Cub", Zone::Battlefield),
                put(&mut g, P, "Hill Giant", Zone::Battlefield),
            ];
            begin_attackers(&mut g);
            for &card in &allies[..total] {
                act(&mut g, Action::Attack { card });
            }
            act(&mut g, Action::FinishAttackers);
            if total == 3 && name == "Bomber Corps" {
                choose_targets(&mut g, &[Target::Player(Q)]);
            }
            settle(&mut g);
            assert_eq!(
                g.state.players[1].life,
                if total == 3 && name == "Bomber Corps" {
                    19
                } else {
                    20
                }
            );
            assert_eq!(
                g.object_view(unit).tapped,
                total < 3 || name != "Nav Squad Commandos"
            );
            assert_eq!(
                stats(&g, unit),
                if total == 3 { (p + x, t + y) } else { (p, t) },
                "{name}"
            );
            assert_eq!(
                g.keywords(unit),
                if total == 3 { keyword } else { Keywords::NONE },
                "{name}"
            );
            g.finish_cleanup();
            assert_eq!(stats(&g, unit), (p, t));
            assert_eq!(g.keywords(unit), Keywords::NONE);
        }
    }
}

#[test]
fn inspired_observes_only_an_actual_untap() {
    for (name, (p, t)) in [
        ("Kragma Butcher", (2, 3)),
        ("Oreskos Sun Guide", (2, 2)),
        ("Pheres-Band Tromper", (3, 3)),
        ("Sphinx's Disciple", (2, 2)),
        ("Deepwater Hypnotist", (2, 1)),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let opponent = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.untap_active_player();
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
        g.state.objects[unit as usize].tapped = true;
        g.untap_active_player();
        g.prepare_triggers();
        if name == "Deepwater Hypnotist" {
            choose_targets(&mut g, &[Target::Card(opponent)]);
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[0].life,
            if name == "Oreskos Sun Guide" { 22 } else { 20 }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name == "Sphinx's Disciple")
        );
        let boost = if name == "Kragma Butcher" { 2 } else { 0 };
        let counters = i128::from(name == "Pheres-Band Tromper");
        assert_eq!(
            stats(&g, unit),
            (p + boost + counters, t + counters),
            "{name}"
        );
        assert_eq!(
            stats(&g, opponent),
            if name == "Deepwater Hypnotist" {
                (0, 3)
            } else {
                (3, 3)
            }
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, unit), (p + counters, t + counters));
    }
}

#[test]
fn targeted_heroic_triggers_resolve_before_the_targeting_spell() {
    for name in ["Arena Athlete", "Wavecrash Triton", "Elite Skirmisher"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(unit)));
        if name != "Elite Skirmisher" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(unit),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(enemy)]);
        if name == "Elite Skirmisher" {
            crate::flows::choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
        }
        settle(&mut g);
        assert!(!g.can_block_pair(enemy, unit), "{name}");
        assert_eq!(g.object_view(enemy).tapped, name != "Arena Athlete");
        g.state.active = Q;
        g.untap_active_player();
        assert_eq!(g.object_view(enemy).tapped, name == "Wavecrash Triton");
        g.untap_active_player();
        assert!(!g.object_view(enemy).tapped);
    }
}

#[test]
fn constellation_triggers_for_itself_and_another_enchantment() {
    for name in [
        "Grim Guardian",
        "Humbler of Mortals",
        "Oakheart Dryads",
        "Thassa's Devourer",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let opp = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        for (number, spell, recipient) in [(1, name, None), (2, "Flight", Some(Target::Card(opp)))]
        {
            let id = put(&mut g, P, spell, Zone::Hand);
            cast(&mut g, id, recipient);
            match name {
                "Oakheart Dryads" | "Thassa's Devourer" => {
                    let target = if name == "Oakheart Dryads" {
                        Target::Card(unit)
                    } else {
                        Target::Player(Q)
                    };
                    crate::flows::choose_when_ready(&mut g, Action::ChooseTarget { target });
                    if g.legal_actions().contains(&Action::FinishTargets) {
                        act(&mut g, Action::FinishTargets);
                    }
                }
                _ => {}
            }
            settle(&mut g);
            match name {
                "Oakheart Dryads" => assert_eq!(stats(&g, unit), (2 + number, 2 + number)),
                "Thassa's Devourer" => {
                    assert_eq!(g.state.players[1].library.len(), 8 - 2 * number as usize)
                }
                "Grim Guardian" => assert_eq!(g.state.players[1].life, 20 - number),
                "Humbler of Mortals" => {
                    assert!(g.keywords(unit).contains(Keywords::TRAMPLE));
                    assert!(!g.keywords(opp).contains(Keywords::TRAMPLE));
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn entry_counters_use_only_the_relevant_payment_or_turn_history() {
    for (name, keyword) in [
        ("Festerhide Boar", Keywords::TRAMPLE),
        ("Somberwald Spider", Keywords::REACH),
        ("Night Market Aeronaut", Keywords::FLYING),
        ("Lifecraft Cavalry", Keywords::TRAMPLE),
        ("Frontier Mastodon", Keywords::NONE),
        ("Undergrowth Scavenger", Keywords::NONE),
        ("Tajuru Stalwart", Keywords::NONE),
        ("Faithful Watchdog", Keywords::VIGILANCE),
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let expected = match name {
                "Festerhide Boar" | "Somberwald Spider" => {
                    let id = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
                    g.move_object(
                        id,
                        if enabled {
                            Zone::Graveyard
                        } else {
                            Zone::Exile
                        },
                    );
                    if enabled { 2 } else { 0 }
                }
                "Night Market Aeronaut" | "Lifecraft Cavalry" => {
                    let id = put(
                        &mut g,
                        if enabled { P } else { Q },
                        "Forest",
                        Zone::Battlefield,
                    );
                    g.move_object(id, Zone::Exile);
                    if !enabled {
                        0
                    } else if name == "Night Market Aeronaut" {
                        1
                    } else {
                        2
                    }
                }
                "Frontier Mastodon" => {
                    put(
                        &mut g,
                        P,
                        if enabled {
                            "Ancient Brontodon"
                        } else {
                            "Hill Giant"
                        },
                        Zone::Battlefield,
                    );
                    u64::from(enabled)
                }
                "Undergrowth Scavenger" => {
                    put(&mut g, P, "Bear Cub", Zone::Graveyard);
                    put(
                        &mut g,
                        Q,
                        if enabled { "Hill Giant" } else { "Forest" },
                        Zone::Graveyard,
                    );
                    if enabled { 2 } else { 1 }
                }
                "Tajuru Stalwart" => {
                    g.state.players[0].mana = if enabled {
                        [1, 1, 0, 0, 1, 0]
                    } else {
                        [0, 0, 0, 0, 3, 0]
                    };
                    if enabled { 3 } else { 1 }
                }
                "Faithful Watchdog" => 3,
                _ => unreachable!(),
            };
            let unit = play(&mut g, name);
            assert!(g.on_battlefield(unit), "{name}");
            assert_eq!(g.keywords(unit), keyword, "{name}");
            assert_eq!(g.object_view(unit).counters.plus_one, expected, "{name}");
        }
    }
}

#[test]
fn kicker_counters_are_absent_from_the_normal_cast() {
    for (name, keywords, price, amount) in [
        ("Ardent Soldier", Keywords::VIGILANCE, 2, 1),
        ("Kavu Aggressor", Keywords::CANT_BLOCK, 4, 1),
        ("Llanowar Elite", Keywords::TRAMPLE, 8, 5),
        ("Pincer Spider", Keywords::REACH, 3, 1),
        ("Kavu Primarch", Keywords::NONE, 4, 4),
    ] {
        let mut spent = 0;
        for kicked in [false, true] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card });
            act(&mut g, Action::ChooseKicker { pay: kicked });
            pay(&mut g);
            settle(&mut g);
            assert_eq!(
                g.object_view(card).counters.plus_one,
                if kicked { amount } else { 0 },
                "{name}"
            );
            assert_eq!(g.keywords(card), keywords);
            let mana = 48 - g.state.players[0].mana.into_iter().sum::<u32>();
            if kicked {
                assert_eq!(mana, spent + price);
            } else {
                spent = mana;
            }
        }
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Kavu Primarch", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 2];
    reject(&mut g, Action::AnnounceCast { card });
    put(&mut g, P, "Bear Cub", Zone::Battlefield);
    apply_raw_and_index(&mut g, Action::AnnounceCast { card });
}

#[test]
fn tapped_creatures_and_sacrificing_a_clue() {
    for name in ["Custodian of the Trove", "Winter Soldier, Bucky Barnes"] {
        let mut g = scenario(P);
        let card = play(&mut g, name);
        assert!(g.object_view(card).tapped);
        assert_eq!(
            g.keywords(card).contains(Keywords::DEFENDER),
            name == "Custodian of the Trove"
        );
        g.untap_active_player();
        assert!(!g.object_view(card).tapped);
    }
    let mut g = scenario(P);
    let clue = play(&mut g, "Parcel Myr");
    assert!(g.has_subtype(clue, "Clue"));
    announce_activation(&mut g, clue, 0);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(clue).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn spell_discount_lowers_only_matching_generic_costs() {
    for (name, printed, spell, mana) in [
        (
            "Goblin Anarchomancer",
            Keywords::NONE,
            "Hill Giant",
            [0, 0, 0, 1, 0, 2],
        ),
        (
            "Goblin Anarchomancer",
            Keywords::NONE,
            "Bear Cub",
            [0, 0, 0, 0, 1, 0],
        ),
        (
            "Thornscape Familiar",
            Keywords::NONE,
            "Hill Giant",
            [0, 0, 0, 1, 0, 2],
        ),
        (
            "Thornscape Familiar",
            Keywords::NONE,
            "Squire",
            [1, 0, 0, 0, 0, 0],
        ),
        (
            "Stormscape Familiar",
            Keywords::FLYING,
            "Squire",
            [1, 0, 0, 0, 0, 0],
        ),
        (
            "Stormscape Familiar",
            Keywords::FLYING,
            "Walking Corpse",
            [0, 0, 1, 0, 0, 0],
        ),
        (
            "Sunscape Familiar",
            Keywords::DEFENDER,
            "Bear Cub",
            [0, 0, 0, 0, 1, 0],
        ),
        (
            "Sunscape Familiar",
            Keywords::DEFENDER,
            "Wind Drake",
            [0, 1, 0, 0, 0, 1],
        ),
        (
            "Thunderscape Familiar",
            Keywords::FIRST_STRIKE,
            "Walking Corpse",
            [0, 0, 1, 0, 0, 0],
        ),
        (
            "Thunderscape Familiar",
            Keywords::FIRST_STRIKE,
            "Bear Cub",
            [0, 0, 0, 0, 1, 0],
        ),
        (
            "Bosk Banneret",
            Keywords::NONE,
            "Redwood Treefolk",
            [0, 0, 0, 0, 1, 3],
        ),
        (
            "Bosk Banneret",
            Keywords::NONE,
            "Twinscroll Shaman",
            [0, 0, 0, 1, 0, 1],
        ),
        (
            "Frogtosser Banneret",
            Keywords::HASTE,
            "Goblin Roughrider",
            [0, 0, 0, 1, 0, 1],
        ),
        (
            "Frogtosser Banneret",
            Keywords::HASTE,
            "Tajuru Snarecaster",
            [0, 0, 0, 0, 1, 1],
        ),
        (
            "Kinjalli's Caller",
            Keywords::NONE,
            "Frenzied Raptor",
            [0, 0, 0, 1, 0, 1],
        ),
        (
            "Stinkdrinker Daredevil",
            Keywords::NONE,
            "Hill Giant",
            [0, 0, 0, 1, 0, 1],
        ),
        (
            "Krosan Drover",
            Keywords::NONE,
            "Ancient Brontodon",
            [0, 0, 0, 0, 2, 4],
        ),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, spell, Zone::Hand);
        g.state.players[0].mana = mana;
        reject(&mut g, Action::AnnounceCast { card });
        let source = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(source), printed, "{name}");
        cast(&mut g, card, None);
        settle(&mut g);
        assert!(g.on_battlefield(card), "{name}");
        assert_eq!(g.state.players[0].mana, [0; 6], "{name}");
        let rock = put(&mut g, P, "Manalith", Zone::Hand);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut g, Action::AnnounceCast { card: rock });
    }
}

#[test]
fn self_discounts_read_graveyard_devotion_or_counter_bearers() {
    for (name, payment) in [
        ("Cryptic Serpent", [0, 2, 0, 0, 0, 3]),
        ("Marshmist Titan", [0, 0, 1, 0, 0, 4]),
        ("Prehistoric Turtlesaurus", [0, 0, 0, 0, 1, 3]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        g.state.players[0].mana = payment;
        reject(&mut g, Action::AnnounceCast { card });
        match name {
            "Cryptic Serpent" => {
                put(&mut g, P, "Shock", Zone::Graveyard);
                put(&mut g, P, "Divination", Zone::Graveyard);
            }
            "Marshmist Titan" => {
                for _ in 0..2 {
                    put(&mut g, P, "Walking Corpse", Zone::Battlefield);
                }
            }
            _ => {
                let helper = put(&mut g, P, "Bear Cub", Zone::Battlefield);
                g.state.objects[helper as usize].counters.plus_one = 1;
            }
        }
        cast(&mut g, card, None);
        settle(&mut g);
        assert!(g.on_battlefield(card), "{name}");
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(
            g.keywords(card).contains(Keywords::VIGILANCE),
            name == "Prehistoric Turtlesaurus"
        );
    }
}

#[test]
fn conditional_combat_and_attacking_bonuses_update_after_declaration() {
    for (name, attack, block) in [
        ("Blind-Spot Giant", true, true),
        ("Deep-Sea Terror", true, false),
        ("Olog-hai Crusher", false, true),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.combat_restricted(unit, true), attack, "{name}");
        assert_eq!(g.combat_restricted(unit, false), block, "{name}");
        match name {
            "Blind-Spot Giant" => {
                put(&mut g, P, "Hill Giant", Zone::Battlefield);
            }
            "Deep-Sea Terror" => {
                for _ in 0..7 {
                    put(&mut g, P, "Forest", Zone::Graveyard);
                }
            }
            _ => {
                put(&mut g, P, "Swab Goblin", Zone::Battlefield);
            }
        }
        assert!(!g.combat_restricted(unit, true), "{name}");
        assert!(!g.combat_restricted(unit, false), "{name}");
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Ogre Jailbreaker", Zone::Battlefield);
    begin_attackers(&mut g);
    reject(&mut g, Action::Attack { card });
    put(&mut g, P, "Dimir Guildgate", Zone::Battlefield);
    act(&mut g, Action::Attack { card });
    for name in ["Kor Scythemaster", "Thorned Moloch"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        if name == "Thorned Moloch" {
            let spell = put(&mut g, P, "Giant Growth", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(card)));
            settle(&mut g);
            assert_eq!(stats(&g, card), (6, 6));
        }
        assert!(!g.keywords(card).contains(Keywords::FIRST_STRIKE));
        begin_attackers(&mut g);
        act(&mut g, Action::Attack { card });
        act(&mut g, Action::FinishAttackers);
        assert!(g.keywords(card).contains(Keywords::FIRST_STRIKE), "{name}");
    }
}
