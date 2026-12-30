//! Creature decisions with visible timing, private information, live counts and temporary effects.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;
fn enter(g: &mut Game, name: &str, printed: Keywords) -> CardId {
    let source = put(g, P, name, Zone::Battlefield);
    assert_eq!(g.keywords(source), printed, "{name}");
    source
}
fn commit(g: &mut Game, material: Option<CardId>) {
    if let Some(id) = material {
        let object = g.object_ref(id);
        apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Loot {
    SelfDraw,
    Sorc,
    Player,
    Double,
    Pupil,
    Guarded,
    Return,
    Own,
}
#[track_caller]
fn loot(name: &str, mana: Mana, kw: Keywords, mode: Loot) {
    let mut g = scenario(P);
    let id = if mode == Loot::Pupil {
        let mut entry = scenario(P);
        let card = put(&mut entry, P, name, Zone::Hand);
        let top = put(&mut entry, P, "Opt", Zone::Library);
        cast(&mut entry, card, None);
        for _ in 0..4 {
            act(&mut entry, Action::Pass);
        }
        act(&mut entry, Action::Discard { card: top });
        settle(&mut entry);
        assert_eq!(entry.object_view(top).zone, Zone::Graveyard);
        put(&mut g, P, name, Zone::Graveyard)
    } else {
        enter(&mut g, name, kw)
    };
    let action = activate(id, 0);
    if mode == Loot::Guarded {
        reject(&mut g, action.clone());
        let spell = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(Q)));
        settle(&mut g);
    }
    if mode == Loot::Sorc {
        g.state.step = Step::BeginCombat;
        reject(&mut g, action.clone());
        g.state.step = Step::Main1;
    }
    if mode == Loot::Own {
        g.state.active = Q;
        reject(&mut g, action.clone());
        g.state.active = P;
        g.state.step = Step::BeginCombat;
    }
    let player = if matches!(mode, Loot::Sorc | Loot::Player | Loot::Double | Loot::Own) {
        Q
    } else {
        P
    };
    let old = put(&mut g, player, "Bear Cub", Zone::Hand);
    let other = put(&mut g, player, "Plains", Zone::Hand);
    let top = put(&mut g, player, "Island", Zone::Library);
    let land = (mode == Loot::Return).then(|| put(&mut g, P, "Forest", Zone::Battlefield));
    g.state.players[0].mana = mana;
    act(&mut g, action);
    if player == Q {
        choose_targets(&mut g, &[Target::Player(Q)]);
    }
    commit(&mut g, land);
    let drew = !matches!(mode, Loot::Sorc | Loot::Double | Loot::Own);
    assert_eq!(
        g.object_view(top).zone,
        if drew { Zone::Hand } else { Zone::Library }
    );
    assert_eq!(g.actor(), Some(player));
    apply_raw_and_index(&mut g, Action::Discard { card: old });
    if mode == Loot::Double {
        act(&mut g, Action::Discard { card: other });
    }
    settle(&mut g);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert_eq!(
        g.object_view(other).zone,
        if mode == Loot::Double {
            Zone::Graveyard
        } else {
            Zone::Hand
        }
    );
    if let Some(land) = land {
        assert_eq!(g.object_view(land).zone, Zone::Hand);
    }
    if mode == Loot::Pupil {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    if mode == Loot::Double || name == "Hapless Researcher" {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}
#[track_caller]
fn mill(name: &str, mana: Mana, kw: Keywords, amount: usize) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    put(&mut g, P, "Wall of Wood", Zone::Battlefield);
    put(&mut g, Q, "Wall of Wood", Zone::Battlefield);
    let player = if name == "Morgue Thrull" { P } else { Q };
    let cards = [0; 4].map(|_| put(&mut g, player, "Island", Zone::Library));
    let fee = (name == "Seer of the Last Tomorrow").then(|| put(&mut g, P, "Forest", Zone::Hand));
    exact_cost(&mut g, mana, activate(id, 0));
    if player == Q {
        choose_targets(&mut g, &[Target::Player(player)]);
    }
    commit(&mut g, fee);
    settle(&mut g);
    for (i, card) in cards.into_iter().rev().enumerate() {
        assert_eq!(
            g.object_view(card).zone,
            if i < amount {
                Zone::Graveyard
            } else {
                Zone::Library
            },
            "{name}"
        );
    }
}
#[track_caller]
fn arrange(name: &str) {
    let mut g = scenario(P);
    let id = put(&mut g, P, name, Zone::Battlefield);
    let fee = (name == "Viscera Seer").then(|| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let top = put(&mut g, P, "Island", Zone::Library);
    exact_cost(&mut g, [0; 6], activate(id, 0));
    commit(&mut g, fee);
    let surveil = name == "Sinister Starfish";
    let choice = g.observe(P).library_choice.unwrap();
    assert_eq!(choice.remaining[0].id, top);
    assert_eq!(choice.surveil, surveil);
    assert!(g.observe(Q).library_choice.is_none());
    for destination in [
        LibraryDestination::Top,
        LibraryDestination::Bottom,
        LibraryDestination::Graveyard,
    ] {
        let mut child = g.clone();
        let action = Action::ArrangeLibrary {
            card: top,
            destination,
        };
        if destination != LibraryDestination::Top
            && (destination == LibraryDestination::Graveyard) != surveil
        {
            reject(&mut child, action);
            continue;
        }
        apply_raw_and_index(&mut child, action);
        settle(&mut child);
        assert_eq!(
            child.top_library_card(P) == Some(top),
            destination == LibraryDestination::Top
        );
        assert_eq!(
            child.object_view(top).zone == Zone::Graveyard,
            destination == LibraryDestination::Graveyard
        );
    }
}
#[track_caller]
fn land_effect(name: &str, mana: Mana, kw: Keywords, returns: bool) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    let ranger = name == "Quirion Ranger";
    let mirror = name == "Soratami Mirror-Guard";
    let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Forest", Zone::Battlefield);
    let land = put(&mut g, P, "Plains", Zone::Battlefield);
    let fee = returns.then(|| put(&mut g, P, "Forest", Zone::Battlefield));
    let target = if ranger || mirror { creature } else { land };
    if ranger || name == "Oboro Breezecaller" {
        g.state.objects[target as usize].tapped = true;
    }
    g.state.players[0].mana = mana;
    act(&mut g, activate(id, 0));
    if name == "Grixis Illusionist" {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(foreign),
            },
        );
    }
    if mirror {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(blocker),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(target)]);
    if returns {
        let object = g.object_ref(foreign);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        if ranger {
            let object = g.object_ref(land);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
    }
    commit(&mut g, fee);
    if let Some(fee) = fee {
        assert_eq!(g.object_view(fee).zone, Zone::Hand);
    }
    match name {
        "Floodbringer" => assert!(g.object_view(target).tapped),
        "Oboro Breezecaller" | "Quirion Ranger" => {
            assert!(!g.object_view(target).tapped);
            if ranger {
                put(&mut g, P, "Forest", Zone::Battlefield);
                reject(&mut g, activate(id, 0));
            }
        }
        "Soratami Mirror-Guard" => {
            attack(&mut g, creature);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            reject(
                &mut g,
                Action::Block {
                    blocker,
                    attacker: creature,
                },
            );
        }
        _ => {
            apply_raw_and_index(
                &mut g,
                Action::ChooseBasicLandType {
                    land_type: BasicLandType::Island,
                },
            );
            settle(&mut g);
            assert!(g.has_subtype(land, "Island") && !g.has_subtype(land, "Plains"));
            cleanup(&mut g);
            assert!(g.has_subtype(land, "Plains") && !g.has_subtype(land, "Island"));
        }
    }
}

#[track_caller]
fn paint(name: &str, mana: Mana, kw: Keywords, targeted: bool, color: Option<u8>) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    let target = if targeted {
        put(&mut g, Q, "Bear Cub", Zone::Battlefield)
    } else {
        id
    };
    let original = g.object_view(target).colors;
    let baseline = stats(&g, target);
    let caldera = name == "Caldera Kavu";
    if caldera {
        let mut pump = g.clone();
        act(&mut pump, activate(id, 0));
        pay(&mut pump);
        settle(&mut pump);
        assert_eq!(stats(&pump, id), (3, 3));
    }
    let fee = (name == "Wild Mongrel").then(|| put(&mut g, P, "Opt", Zone::Hand));
    exact_cost(&mut g, mana, activate(id, u16::from(caldera)));
    if targeted {
        choose_targets(&mut g, &[Target::Card(target)]);
    }
    commit(&mut g, fee);
    if color.is_none() {
        apply_raw_and_index(
            &mut g,
            Action::ChooseResolutionColor {
                color: ChoiceColor::Black,
            },
        );
    }
    settle(&mut g);
    assert_eq!(g.object_view(target).colors, color.unwrap_or(4));
    if name == "Disciple of Kangee" {
        assert!(g.keywords(target).contains(Keywords::FLYING));
    }
    if name == "Wild Mongrel" {
        assert_eq!(stats(&g, target), (3, 3));
    }
    cleanup(&mut g);
    assert_eq!(g.object_view(target).colors, original);
    assert_eq!(stats(&g, target), baseline);
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Hand,
    Library,
    Untap,
    Attack,
}
#[track_caller]
fn move_or_attack(name: &str, mana: Mana, kw: Keywords, mode: Mode) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    if mode == Mode::Attack {
        let mut child = g.clone();
        put(&mut child, P, "Bear Cub", Zone::Battlefield);
        advance(&mut child, |g| g.state.pending == Pending::Attackers);
        reject(&mut child, Action::Attack { card: id });
    }
    if mode == Mode::Untap {
        g.state.objects[id as usize].tapped = true;
    }
    exact_cost(&mut g, mana, activate(id, 0));
    commit(&mut g, None);
    settle(&mut g);
    match mode {
        Mode::Hand => {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            assert_eq!(
                g.state.players[0].life,
                if name == "Foul Familiar" { 19 } else { 20 }
            );
        }
        Mode::Library => assert_eq!(g.top_library_card(P), Some(id)),
        Mode::Untap => assert!(!g.object_view(id).tapped),
        Mode::Attack => {
            assert!(g.keywords(id).contains(Keywords::DEFENDER));
            attack(&mut g, id);
            assert!(g.object_view(id).tapped);
        }
    }
}
#[track_caller]
fn team(name: &str, mana: Mana, kw: Keywords, change: (i128, i128), grant: Keywords) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let fee = matches!(name, "Ghost Tactician" | "Viashino Lashclaw")
        .then(|| put(&mut g, P, "Island", Zone::Hand));
    exact_cost(&mut g, mana, activate(id, 0));
    commit(&mut g, fee);
    settle(&mut g);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for card in [first, second] {
        assert_eq!(stats(&g, card), (2 + change.0, 2 + change.1));
        assert_eq!(g.keywords(card), grant);
    }
    for card in [foe, late] {
        assert_eq!(stats(&g, card), (2, 2));
        assert_eq!(g.keywords(card), Keywords::NONE);
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(g.keywords(second), Keywords::NONE);
}
#[track_caller]
fn count(name: &str, mana: Mana, kw: Keywords) {
    let mut g = scenario(P);
    let id = enter(&mut g, name, kw);
    let target = put(&mut g, Q, "Elite Vanguard", Zone::Battlefield);
    for owner in [P, Q] {
        for ally in ["Llanowar Elves", "Wall of Wood", "Walking Corpse"] {
            put(&mut g, owner, ally, Zone::Battlefield);
        }
        put(&mut g, owner, "Llanowar Elves", Zone::Graveyard);
    }
    for land in ["Forest", "Island", "Island"] {
        put(&mut g, P, land, Zone::Battlefield);
    }
    for card in ["Opt", "Forest", "Bear Cub"] {
        put(&mut g, P, card, Zone::Hand);
    }
    g.state.players[0].mana = mana;
    let action = activate(id, 0);
    if name == "Stallion of Ashmouth" {
        for card in ["Opt", "Forest"] {
            put(&mut g, P, card, Zone::Graveyard);
        }
        put(&mut g, Q, "Short Bow", Zone::Graveyard);
        assert!(!g.legal_actions().contains(&action));
        reject(&mut g, action.clone());
        put(&mut g, P, "Short Bow", Zone::Graveyard);
    }
    act(&mut g, action);
    if name == "Sif's Spearmaster" {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        g.state.objects[id as usize].counters.plus_one = 2;
    }
    match name {
        "Timberwatch Elf" | "Merfolk Thaumaturgist" => {
            choose_targets(&mut g, &[Target::Card(target)])
        }
        "Mournful Zombie" | "Sif's Spearmaster" | "Vent Sentinel" => {
            choose_targets(&mut g, &[Target::Player(Q)])
        }
        _ => {}
    }
    commit(&mut g, None);
    settle(&mut g);
    match name {
        "Timberwatch Elf" => assert_eq!(stats(&g, target), (5, 4)),
        "Merfolk Thaumaturgist" => assert_eq!(stats(&g, target), (1, 2)),
        "Mournful Zombie" => assert_eq!(g.state.players[1].life, 21),
        "Elvish Eulogist" => assert_eq!(g.state.players[0].life, 22),
        "Wellwisher" => assert_eq!(g.state.players[0].life, 23),
        "Shepherd of Rot" => {
            assert_eq!((g.state.players[0].life, g.state.players[1].life), (17, 17))
        }
        "Sif's Spearmaster" => assert_eq!(g.state.players[1].life, 17),
        "Vent Sentinel" => assert_eq!(g.state.players[1].life, 18),
        "Kitsune Loreweaver" => assert_eq!(stats(&g, id), (2, 4)),
        "Stallion of Ashmouth" => {
            assert_eq!(stats(&g, id), (4, 4));
            cleanup(&mut g);
            assert_eq!(stats(&g, id), (3, 3));
        }
        "Wandering Goblins" => assert_eq!(stats(&g, id), (2, 3)),
        _ => unreachable!(),
    }
}

#[test]
fn loot_and_discard_obey_the_controller_and_timing() {
    loot(
        "Bloodfire Mentor",
        [0, 1, 0, 0, 0, 2],
        Keywords::NONE,
        Loot::SelfDraw,
    );
    loot(
        "Cat Burglar",
        [0, 0, 1, 0, 0, 2],
        Keywords::NONE,
        Loot::Sorc,
    );
    loot(
        "Cephalid Looter",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::Player,
    );
    loot(
        "Dementia Bat",
        [0, 0, 1, 0, 0, 4],
        Keywords::FLYING,
        Loot::Double,
    );
    loot(
        "Hapless Researcher",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::SelfDraw,
    );
    loot(
        "Merfolk Looter",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::SelfDraw,
    );
    loot(
        "Merfolk Pupil",
        [0, 1, 0, 0, 0, 1],
        Keywords::NONE,
        Loot::Pupil,
    );
    loot(
        "Reckless Scholar",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::Player,
    );
    loot(
        "Research Assistant",
        [0, 1, 0, 0, 0, 3],
        Keywords::NONE,
        Loot::SelfDraw,
    );
    loot(
        "Seeker of Insight",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::Guarded,
    );
    loot(
        "Soratami Cloudskater",
        [0, 0, 0, 0, 0, 2],
        Keywords::FLYING,
        Loot::Return,
    );
    loot(
        "Thought Courier",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        Loot::SelfDraw,
    );
    loot(
        "Wall of Distortion",
        [0, 0, 1, 0, 0, 2],
        Keywords::DEFENDER,
        Loot::Sorc,
    );
    loot(
        "Zuran Enchanter",
        [0, 0, 1, 0, 0, 2],
        Keywords::NONE,
        Loot::Own,
    );
}

#[test]
fn milling_and_library_arrangement_respect_visibility() {
    mill("Cathartic Adept", [0, 0, 0, 0, 0, 0], Keywords::NONE, 1);
    mill("Doorkeeper", [0, 1, 0, 0, 0, 2], Keywords::DEFENDER, 2);
    mill("Merfolk Mesmerist", [0, 1, 0, 0, 0, 0], Keywords::NONE, 2);
    mill("Morgue Thrull", [0, 0, 0, 0, 0, 0], Keywords::NONE, 3);
    mill(
        "Seer of the Last Tomorrow",
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
        3,
    );
    mill("Vedalken Entrancer", [0, 1, 0, 0, 0, 0], Keywords::NONE, 2);
    arrange("Sigiled Starfish");
    arrange("Sinister Starfish");
    arrange("Viscera Seer");
}

#[test]
fn land_effects_return_only_controlled_lands_and_replace_types() {
    land_effect("Quirion Ranger", [0, 0, 0, 0, 0, 0], Keywords::NONE, true);
    land_effect("Dream Thrush", [0, 0, 0, 0, 0, 0], Keywords::FLYING, false);
    land_effect("Floodbringer", [0, 0, 0, 0, 0, 2], Keywords::FLYING, true);
    land_effect(
        "Grixis Illusionist",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        false,
    );
    land_effect(
        "Moonbow Illusionist",
        [0, 0, 0, 0, 0, 2],
        Keywords::FLYING,
        true,
    );
    land_effect(
        "Oboro Breezecaller",
        [0, 0, 0, 0, 0, 2],
        Keywords::FLYING,
        true,
    );
    land_effect("Reef Shaman", [0, 0, 0, 0, 0, 0], Keywords::NONE, false);
    land_effect("Sea Snidd", [0, 0, 0, 0, 0, 0], Keywords::NONE, false);
    land_effect(
        "Soratami Mirror-Guard",
        [0, 0, 0, 0, 0, 2],
        Keywords::FLYING,
        true,
    );
}

#[test]
fn color_changes_expire_after_the_turn() {
    paint(
        "Ancient Kavu",
        [0, 0, 0, 0, 0, 2],
        Keywords::NONE,
        false,
        Some(0),
    );
    paint(
        "Aurora Griffin",
        [1, 0, 0, 0, 0, 0],
        Keywords::FLYING,
        true,
        Some(1),
    );
    paint(
        "Caldera Kavu",
        [0, 0, 0, 0, 1, 0],
        Keywords::NONE,
        false,
        None,
    );
    paint(
        "Disciple of Kangee",
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
        true,
        Some(2),
    );
    paint(
        "Raging Spirit",
        [0, 0, 0, 0, 0, 2],
        Keywords::NONE,
        false,
        Some(0),
    );
    paint(
        "Tidal Visionary",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        true,
        None,
    );
    paint(
        "Wild Mongrel",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        false,
        None,
    );
}

#[test]
fn untap_return_and_defender_abilities_change_legal_actions() {
    move_or_attack(
        "Darting Merfolk",
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
        Mode::Hand,
    );
    move_or_attack(
        "Fencer Clique",
        [0, 1, 0, 0, 0, 0],
        Keywords::FLYING,
        Mode::Library,
    );
    move_or_attack(
        "Foul Familiar",
        [0, 0, 1, 0, 0, 0],
        Keywords::CANT_BLOCK,
        Mode::Hand,
    );
    move_or_attack(
        "Horseshoe Crab",
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
        Mode::Untap,
    );
    move_or_attack(
        "Mirror Wall",
        [1, 0, 0, 0, 0, 0],
        Keywords::DEFENDER,
        Mode::Attack,
    );
    move_or_attack(
        "Returned Phalanx",
        [0, 1, 0, 0, 0, 1],
        Keywords::DEFENDER,
        Mode::Attack,
    );
    move_or_attack(
        "Simic Ragworm",
        [0, 1, 0, 0, 0, 0],
        Keywords::NONE,
        Mode::Untap,
    );
    move_or_attack("Soliton", [0, 1, 0, 0, 0, 0], Keywords::NONE, Mode::Untap);
    move_or_attack(
        "Vigilant Drake",
        [0, 1, 0, 0, 0, 2],
        Keywords::FLYING,
        Mode::Untap,
    );
    move_or_attack(
        "Wall of One Thousand Cuts",
        [1, 0, 0, 0, 0, 0],
        Keywords::DEFENDER.union(Keywords::FLYING),
        Mode::Attack,
    );
    move_or_attack(
        "Wayward Soul",
        [0, 1, 0, 0, 0, 0],
        Keywords::FLYING,
        Mode::Library,
    );
}

#[test]
fn team_effects_modify_only_the_controller_s_creatures() {
    team(
        "Encampment Keeper",
        [1, 0, 0, 0, 0, 7],
        Keywords::FIRST_STRIKE,
        (2, 2),
        Keywords::NONE,
    );
    team(
        "Frostwind Invoker",
        [0, 0, 0, 0, 0, 8],
        Keywords::FLYING,
        (0, 0),
        Keywords::FLYING,
    );
    team(
        "Ghost Tactician",
        [1, 0, 0, 0, 0, 0],
        Keywords::NONE,
        (1, 0),
        Keywords::NONE,
    );
    team(
        "Lavafume Invoker",
        [0, 0, 0, 0, 0, 8],
        Keywords::NONE,
        (3, 0),
        Keywords::NONE,
    );
    team(
        "Selfless Cathar",
        [1, 0, 0, 0, 0, 1],
        Keywords::NONE,
        (1, 1),
        Keywords::NONE,
    );
    team(
        "Spectral Hunt-Caller",
        [0, 0, 0, 0, 1, 5],
        Keywords::NONE,
        (1, 1),
        Keywords::TRAMPLE,
    );
    team(
        "Viashino Lashclaw",
        [0, 0, 0, 0, 0, 0],
        Keywords::NONE,
        (0, 0),
        Keywords::HASTE,
    );
}

#[test]
fn live_counts_affect_life_damage_and_power() {
    count("Timberwatch Elf", [0, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Elvish Eulogist", [0, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Kitsune Loreweaver", [1, 0, 0, 0, 0, 1], Keywords::NONE);
    count("Merfolk Thaumaturgist", [0, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Mournful Zombie", [1, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Shepherd of Rot", [0, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Sif's Spearmaster", [0, 0, 0, 0, 0, 0], Keywords::NONE);
    count("Stallion of Ashmouth", [0, 0, 1, 0, 0, 1], Keywords::NONE);
    count("Vent Sentinel", [0, 0, 0, 1, 0, 1], Keywords::DEFENDER);
    count("Wandering Goblins", [0, 0, 0, 0, 0, 3], Keywords::NONE);
    count("Wellwisher", [0, 0, 0, 0, 0, 0], Keywords::NONE);
}
