//! Self-directed activated abilities use normal priority and expire at cleanup.
use crate::flows::{advance, apply_raw_and_index, attack};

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Repeat,
    Once,
    Tap,
    Life(i128),
    Evade,
}

#[track_caller]
fn exercise(
    name: &str,
    ability: u16,
    payment: Mana,
    delta: (i128, i128),
    printed: Keywords,
    gained: Keywords,
    mode: Case,
) {
    let mut g = scenario(P);
    let source = put(&mut g, P, name, Zone::Battlefield);
    let blocker = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let base = stats(&g, source);
    assert_eq!(g.keywords(source), printed, "{name}");
    if printed == Keywords::CHANGELING {
        assert!(g.has_subtype(source, "Angel") && g.has_subtype(source, "Goblin"));
    }
    let action = activate(source, ability);
    exact_cost(&mut g, payment, action.clone());
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(
        g.state.players[0].life,
        20 - if let Case::Life(n) = mode { n } else { 0 }
    );
    assert_eq!(g.object_view(source).tapped, mode == Case::Tap);
    assert_eq!(stats(&g, source), base);
    settle(&mut g);
    assert_eq!(
        stats(&g, source),
        (base.0 + delta.0, base.1 + delta.1),
        "{name}"
    );
    assert_eq!(stats(&g, blocker), (2, 2));
    assert_eq!(g.keywords(source), printed.union(gained), "{name}");
    g.state.players[0].mana = payment;
    if mode == Case::Once || mode == Case::Tap {
        reject(&mut g, action);
    } else {
        assert!(g.legal_actions().contains(&action), "{name}");
    }
    if mode == Case::Evade {
        let mut combat = g.clone();
        attack(&mut combat, source);
        advance(&mut combat, |g| g.state.pending == Pending::Blockers);
        reject(
            &mut combat,
            Action::Block {
                blocker,
                attacker: source,
            },
        );
    }
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, source), base);
    assert_eq!(g.keywords(source), printed);
}

#[test]
fn self_pumps_apply_the_printed_change_until_cleanup() {
    exercise(
        "Abbey Matron",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Tap,
    );
    exercise(
        "Adarkar Sentinel",
        0,
        [0, 0, 0, 0, 0, 1],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Angelfire Crusader",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Aven Flock",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Azimaet Drake",
        0,
        [0, 1, 0, 0, 0, 0],
        (1, 0),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Beetleform Mage",
        0,
        [0, 1, 0, 0, 1, 0],
        (2, 2),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Once,
    );
    exercise(
        "Bellows Lizard",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Breathstealer",
        0,
        [0, 0, 1, 0, 0, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Capashen Knight",
        0,
        [1, 0, 0, 0, 0, 1],
        (1, 0),
        Keywords::FIRST_STRIKE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Capashen Templar",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Cavern Thoctar",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Crypt Ripper",
        0,
        [0, 0, 1, 0, 0, 0],
        (1, 1),
        Keywords::HASTE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Darklit Gargoyle",
        0,
        [0, 0, 1, 0, 0, 0],
        (2, -1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Dragon Engine",
        0,
        [0, 0, 0, 0, 0, 2],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Drake Hatchling",
        0,
        [0, 1, 0, 0, 0, 0],
        (1, 0),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Drifting Shade",
        0,
        [0, 0, 1, 0, 0, 0],
        (1, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Dross Ripper",
        0,
        [0, 0, 1, 0, 0, 2],
        (1, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Dungeon Shade",
        0,
        [0, 0, 1, 0, 0, 0],
        (1, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Ember-Eye Wolf",
        0,
        [0, 0, 0, 1, 0, 1],
        (2, 0),
        Keywords::HASTE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Fathom Fleet Firebrand",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Feral Ridgewolf",
        0,
        [0, 0, 0, 1, 0, 1],
        (2, 0),
        Keywords::TRAMPLE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Fiery Hellhound",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Fire Drake",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Firehoof Cavalry",
        0,
        [0, 0, 0, 1, 0, 3],
        (2, 0),
        Keywords::NONE,
        Keywords::TRAMPLE,
        Case::Repeat,
    );
    exercise(
        "Firescreamer",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flame Spirit",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flamekin Brawler",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flowstone Crusher",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flowstone Giant",
        0,
        [0, 0, 0, 1, 0, 0],
        (2, -2),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flowstone Shambler",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Flowstone Wall",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, -1),
        Keywords::DEFENDER,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Folk of the Pines",
        0,
        [0, 0, 0, 0, 1, 1],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Furnace Spirit",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::HASTE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Ghostly Changeling",
        0,
        [0, 0, 1, 0, 0, 1],
        (1, 1),
        Keywords::CHANGELING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Glintwing Invoker",
        0,
        [0, 1, 0, 0, 0, 7],
        (3, 3),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Greater Forgeling",
        0,
        [0, 0, 0, 1, 0, 1],
        (3, -3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Grimclaw Bats",
        0,
        [0, 0, 1, 0, 0, 0],
        (1, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Life(1),
    );
    exercise(
        "Honor Guard",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Hyalopterous Lemure",
        0,
        [0, 0, 0, 0, 0, 0],
        (-1, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Kavu Glider",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Kavu Glider",
        1,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Kjeldoran Outrider",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Knight of the Skyward Eye",
        0,
        [0, 0, 0, 0, 1, 3],
        (3, 3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Kranioceros",
        0,
        [1, 0, 0, 0, 0, 1],
        (0, 3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Kraul Warrior",
        0,
        [0, 0, 0, 0, 1, 5],
        (3, 3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Leaping Lizard",
        0,
        [0, 0, 0, 0, 1, 1],
        (0, -1),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Lionheart Maverick",
        0,
        [1, 0, 0, 0, 0, 4],
        (1, 2),
        Keywords::VIGILANCE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Llanowar Vanguard",
        0,
        [0, 0, 0, 0, 0, 0],
        (0, 4),
        Keywords::NONE,
        Keywords::NONE,
        Case::Tap,
    );
    exercise(
        "Marble Gargoyle",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Mesa Falcon",
        0,
        [1, 0, 0, 0, 0, 1],
        (0, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Miner's Bane",
        0,
        [0, 0, 0, 1, 0, 2],
        (1, 0),
        Keywords::NONE,
        Keywords::TRAMPLE,
        Case::Repeat,
    );
    exercise(
        "Minotaur Sureshot",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::REACH,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Molten Ravager",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Moonwing Moth",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Narstad Scrapper",
        0,
        [0, 0, 0, 0, 0, 2],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Oran-Rief Invoker",
        0,
        [0, 0, 0, 0, 0, 8],
        (5, 5),
        Keywords::NONE,
        Keywords::TRAMPLE,
        Case::Repeat,
    );
    exercise(
        "Order of Leitbur",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::PROTECTION_BLACK,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Order of Leitbur",
        1,
        [2, 0, 0, 0, 0, 0],
        (1, 0),
        Keywords::PROTECTION_BLACK,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Order of the Ebon Hand",
        0,
        [0, 0, 1, 0, 0, 0],
        (0, 0),
        Keywords::PROTECTION_WHITE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Order of the Ebon Hand",
        1,
        [0, 0, 2, 0, 0, 0],
        (1, 0),
        Keywords::PROTECTION_WHITE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Perilous Shadow",
        0,
        [0, 0, 1, 0, 0, 1],
        (2, 2),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Plated Rootwalla",
        0,
        [0, 0, 0, 0, 1, 2],
        (3, 3),
        Keywords::NONE,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Pygmy Pyrosaur",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::CANT_BLOCK,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Quilled Wolf",
        0,
        [0, 0, 0, 0, 1, 5],
        (4, 4),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Ridgeline Rager",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Sandstone Warrior",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::FIRST_STRIKE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Setessan Griffin",
        0,
        [0, 0, 0, 0, 2, 2],
        (2, 2),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Shambling Strider",
        0,
        [0, 0, 0, 1, 1, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Stone Kavu",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Stone Kavu",
        1,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Stonewood Invoker",
        0,
        [0, 0, 0, 0, 1, 7],
        (5, 5),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Storm Shaman",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Torch Drake",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Tower Drake",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::FLYING,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Tyrranax",
        0,
        [0, 0, 0, 0, 1, 1],
        (-1, 1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Viashino Slasher",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Viashino Slaughtermaster",
        0,
        [0, 0, 1, 0, 1, 0],
        (1, 1),
        Keywords::DOUBLE_STRIKE,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Wall of Faith",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 1),
        Keywords::DEFENDER,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Wall of Fire",
        0,
        [0, 0, 0, 1, 0, 0],
        (1, 0),
        Keywords::DEFENDER,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Watercourser",
        0,
        [0, 1, 0, 0, 0, 0],
        (1, -1),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Wild Aesthir",
        0,
        [2, 0, 0, 0, 0, 0],
        (2, 0),
        Keywords::FLYING.union(Keywords::FIRST_STRIKE),
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Wildfire Emissary",
        0,
        [0, 0, 0, 1, 0, 1],
        (1, 0),
        Keywords::PROTECTION_WHITE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Wolfsbane, Highland Hero",
        0,
        [0, 0, 0, 0, 1, 2],
        (2, 2),
        Keywords::TRAMPLE,
        Keywords::NONE,
        Case::Once,
    );
    exercise(
        "Yavimaya Ancients",
        0,
        [0, 0, 0, 0, 1, 0],
        (1, -2),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
    exercise(
        "Zof Shade",
        0,
        [0, 0, 1, 0, 0, 2],
        (2, 2),
        Keywords::NONE,
        Keywords::NONE,
        Case::Repeat,
    );
}

#[test]
fn creatures_gain_their_own_keyword_until_cleanup() {
    exercise(
        "Bastion Mastodon",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::VIGILANCE,
        Case::Repeat,
    );
    exercise(
        "Bladed Sentinel",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::VIGILANCE,
        Case::Repeat,
    );
    exercise(
        "Cobalt Golem",
        0,
        [0, 1, 0, 0, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Death-Hood Cobra",
        0,
        [0, 0, 0, 0, 1, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::REACH,
        Case::Repeat,
    );
    exercise(
        "Death-Hood Cobra",
        1,
        [0, 0, 0, 0, 1, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::DEATHTOUCH,
        Case::Repeat,
    );
    exercise(
        "Disciple of the Old Ways",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Dukhara Peafowl",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Emerald Dragonfly",
        0,
        [0, 0, 0, 0, 2, 0],
        (0, 0),
        Keywords::FLYING,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Goblin Balloon Brigade",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Gruul Nodorog",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::MENACE,
        Case::Repeat,
    );
    exercise(
        "Gust-Skimmer",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Horror of the Dim",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::HEXPROOF,
        Case::Repeat,
    );
    exercise(
        "Keeper of Kookus",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::PROTECTION_RED,
        Case::Repeat,
    );
    exercise(
        "Kessig Wolf",
        0,
        [0, 0, 0, 1, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Killer Whale",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Kor Sky Climber",
        0,
        [1, 0, 0, 0, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Leaping Master",
        0,
        [1, 0, 0, 0, 0, 2],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Llanowar Cavalry",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::VIGILANCE,
        Case::Repeat,
    );
    exercise(
        "Malachite Golem",
        0,
        [0, 0, 0, 0, 1, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::TRAMPLE,
        Case::Repeat,
    );
    exercise(
        "Manta Riders",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Moonglove Changeling",
        0,
        [0, 0, 1, 0, 0, 0],
        (0, 0),
        Keywords::CHANGELING,
        Keywords::DEATHTOUCH,
        Case::Repeat,
    );
    exercise(
        "Narnam Cobra",
        0,
        [0, 0, 0, 0, 1, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::DEATHTOUCH,
        Case::Repeat,
    );
    exercise(
        "Pestilent Kathari",
        0,
        [0, 0, 0, 1, 0, 2],
        (0, 0),
        Keywords::FLYING.union(Keywords::DEATHTOUCH),
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Prakhata Pillar-Bug",
        0,
        [0, 0, 1, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::LIFELINK,
        Case::Repeat,
    );
    exercise(
        "Roofstalker Wight",
        0,
        [0, 1, 0, 0, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Saberclaw Golem",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Searchlight Geist",
        0,
        [0, 0, 1, 0, 0, 3],
        (0, 0),
        Keywords::FLYING,
        Keywords::DEATHTOUCH,
        Case::Repeat,
    );
    exercise(
        "Serpentine Kavu",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::HASTE,
        Case::Repeat,
    );
    exercise(
        "Shadowcloak Vampire",
        0,
        [0, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Life(2),
    );
    exercise(
        "Stonefare Crocodile",
        0,
        [0, 0, 1, 0, 0, 2],
        (0, 0),
        Keywords::NONE,
        Keywords::LIFELINK,
        Case::Repeat,
    );
    exercise(
        "Titanium Golem",
        0,
        [1, 0, 0, 0, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Towering Thunderfist",
        0,
        [1, 0, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::VIGILANCE,
        Case::Repeat,
    );
    exercise(
        "Unyielding Krumar",
        0,
        [1, 0, 0, 0, 0, 1],
        (0, 0),
        Keywords::NONE,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Vectis Silencers",
        0,
        [0, 0, 1, 0, 0, 2],
        (0, 0),
        Keywords::NONE,
        Keywords::DEATHTOUCH,
        Case::Repeat,
    );
    exercise(
        "Viashino Grappler",
        0,
        [0, 0, 0, 0, 1, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::TRAMPLE,
        Case::Repeat,
    );
    exercise(
        "Volcano Imp",
        0,
        [0, 0, 0, 1, 0, 1],
        (0, 0),
        Keywords::FLYING,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Wall of Tanglecord",
        0,
        [0, 0, 0, 0, 1, 0],
        (0, 0),
        Keywords::DEFENDER,
        Keywords::REACH,
        Case::Repeat,
    );
    exercise(
        "War-Spike Changeling",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::CHANGELING,
        Keywords::FIRST_STRIKE,
        Case::Repeat,
    );
    exercise(
        "Weldfast Monitor",
        0,
        [0, 0, 0, 1, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::MENACE,
        Case::Repeat,
    );
    exercise(
        "Whiptongue Frog",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::FLYING,
        Case::Repeat,
    );
    exercise(
        "Wily Bandar",
        0,
        [0, 0, 0, 0, 1, 2],
        (0, 0),
        Keywords::NONE,
        Keywords::INDESTRUCTIBLE,
        Case::Repeat,
    );
}

#[test]
fn unblockability_prevents_a_real_block() {
    exercise(
        "Agent of Horizons",
        0,
        [0, 1, 0, 0, 0, 2],
        (0, 0),
        Keywords::NONE,
        Keywords::CANT_BE_BLOCKED,
        Case::Evade,
    );
    exercise(
        "Blockade Runner",
        0,
        [0, 1, 0, 0, 0, 0],
        (0, 0),
        Keywords::NONE,
        Keywords::CANT_BE_BLOCKED,
        Case::Evade,
    );
    exercise(
        "Vectis Agents",
        0,
        [0, 1, 1, 0, 0, 0],
        (-2, 0),
        Keywords::NONE,
        Keywords::CANT_BE_BLOCKED,
        Case::Evade,
    );
}
