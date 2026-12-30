//! The shared runner checks privacy, raw and indexed branches, rollback and replay.
use rustmage::*;
use serde_json::json;
use std::collections::BTreeMap;

#[allow(dead_code)] // No separate set manifest for this cross-set pairing.
#[path = "../support/complete_games.rs"]
mod complete_games;
use complete_games::*;

#[derive(Default)]
struct Pauper;

impl Mechanics for Pauper {
    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::Attack { card } = action {
            let attacker = before.objects.iter().find(|o| o.id == *card).unwrap();
            if attacker.entered_this_turn {
                assert!(attacker.keywords.contains(Keywords::HASTE));
                coverage.note("attacked on entry");
            }
        }

        // Krenko's Command is the only token source in either deck.
        let goblins = |view: &Observation| {
            view.objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield && o.is_token() && o.has_subtype("Goblin"))
                .count()
        };
        let prior = goblins(before);
        let current = goblins(after);
        if current > prior {
            assert_eq!(current - prior, 2);
            coverage.note("created two Goblins");
        }
    }
}

#[test]
fn pauper_haste_and_elves_play_to_completion_from_both_starts() {
    let mut pool = BTreeMap::new();
    let red = deck(
        &mut pool,
        "Haste",
        [
            "Mountain",
            "Boros Recruit",
            "Rakdos Shred-Freak",
            "Raging Goblin",
            "Nest Robber",
            "Goblin Chariot",
            "Mountain Bandit",
            "Fire Nation Soldier",
            "Goblin Striker",
            "Krenko's Command",
        ],
    );
    let green = deck(
        &mut pool,
        "Elves",
        [
            "Forest",
            "Slippery Bogle",
            "Balduvian Bears",
            "Elvish Mystic",
            "Fyndhorn Elves",
            "Deadly Recluse",
            "Pygmy Razorback",
            "Talarian Hook Spider",
            "Ambush Viper",
            "Elvish Visionary",
        ],
    );
    let workload: Workload = serde_json::from_value(json!({
        "decks": [red, green],
        "pairings": [{"p0": "Haste", "p1": "Elves", "runs": [
            {"seed": 1089, "starting_player": 0},
            {"seed": 1089, "starting_player": 1},
            {"seed": 1390, "starting_player": 0},
            {"seed": 1390, "starting_player": 1}
        ]}]
    }))
    .unwrap();
    let mut coverage = WorkloadCoverage::default();
    run_pair::<Pauper>("pauper", &workload, &pool, 0, &mut coverage);
    assert_eq!(coverage.games, 4);
    // Only Mountains and Forests. All other colors require casting the hybrids.
    assert_eq!(coverage.cast_colors, 31);
    for event in ["attacked on entry", "created two Goblins"] {
        assert!(coverage.events.contains_key(event), "missing {event}");
    }
}

fn deck(pool: &mut BTreeMap<String, String>, id: &str, names: [&str; 10]) -> serde_json::Value {
    let cards = names.map(|name| {
        let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
        let oracle = card.info().oracle_id.unwrap();
        pool.insert(name.to_owned(), oracle.to_owned());
        let count = if card.is_basic_land() { 24 } else { 4 };
        json!({ "count": count, "name": name, "oracle_id": oracle })
    });
    json!({ "id": id, "name": id, "cards": cards })
}

#[derive(Default)]
struct Commons;

impl Mechanics for Commons {
    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        _: &Action,
    ) {
        if after.objects.iter().any(|o| {
            o.zone == Zone::Battlefield
                && o.is_token()
                && o.has_subtype("Eldrazi")
                && o.has_subtype("Spawn")
        }) {
            coverage.note("Eldrazi Spawn");
        }
        for item in after
            .stack
            .iter()
            .filter(|item| item.kind == StackKind::Spell)
        {
            if before.stack.iter().any(|prior| prior.id == item.id) {
                continue;
            }
            if let Some((_, card)) = item.source_identity() {
                match card.name() {
                    "Pillar of Flame" | "Lava Spike" | "Make Mischief" | "Spawning Breath" => {
                        coverage.note("burn spell")
                    }
                    "Doomed Traveler"
                    | "Squadron Hawk"
                    | "Seeker of the Way"
                    | "Icatian Javelineers"
                    | "Kor Skyfisher"
                    | "Soul Warden" => coverage.note("white creature"),
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn pauper_burn_and_white_creatures_play_from_both_starts() {
    let mut pool = BTreeMap::new();
    let burn = deck(
        &mut pool,
        "Burn",
        [
            "Mountain",
            "Pillar of Flame",
            "Lava Spike",
            "Make Mischief",
            "Spawning Breath",
            "Mogg Fanatic",
            "Goblin Bushwhacker",
            "Molten Gatekeeper",
            "Wild Cantor",
            "Vulshok Sorcerer",
        ],
    );
    let white = deck(
        &mut pool,
        "White",
        [
            "Plains",
            "Icatian Javelineers",
            "Doomed Traveler",
            "Soul Warden",
            "Squadron Hawk",
            "Seeker of the Way",
            "Kor Skyfisher",
            "Journey to Nowhere",
            "Zealous Guardian",
            "Mourning Thrull",
        ],
    );
    let workload: Workload = serde_json::from_value(json!({
        "decks":[burn,white],
        "pairings":[{"p0":"Burn","p1":"White","runs":[
            {"seed":9031,"starting_player":0},{"seed":9031,"starting_player":1},
            {"seed":6397,"starting_player":0},{"seed":6397,"starting_player":1}
        ]}]
    }))
    .unwrap();
    let mut coverage = WorkloadCoverage::default();
    run_pair::<Commons>("pauper", &workload, &pool, 0, &mut coverage);
    assert_eq!(coverage.games, 4);
    assert_eq!(coverage.cast_colors & 9, 9);
    for event in ["white creature", "burn spell", "Eldrazi Spawn"] {
        assert!(coverage.events.contains_key(event), "missing {event}");
    }
}

// The eight 60-card maindecks from Spellbench at
// https://github.com/jackmaiorino/spellbench/blob/51b826a4f9489cbc2b74911fc92da51ba7e74de2/python/spellbench/human/manabrew/pauper_decks.json
// Keep the two unaccented input names to check lookup against the original lists.
// Two legacy cards have no Oracle ID, so exercise the public name and deck
// APIs directly, as the benchmark does.
#[test]
fn spellbench_maindecks_play_from_both_starts() {
    for (input, printed) in [
        ("Lorien Revealed", "Lórien Revealed"),
        ("Troll of Khazad-dum", "Troll of Khazad-dûm"),
    ] {
        assert_eq!(Card::from_name(input).unwrap().name(), printed);
    }
    let mut pool = std::collections::BTreeSet::new();
    let decks = include_str!("spellbench.txt")
        .trim()
        .split("\n\n")
        .map(|block| {
            let mut lines = block.lines();
            let deck = lines.next().unwrap();
            let mut cards = Vec::new();
            for line in lines {
                let (count, name) = line.split_once(' ').unwrap();
                let card = Card::from_name(name).unwrap_or_else(|| panic!("{deck} missing {name}"));
                assert!(card.is_supported(), "{deck} gated {name}");
                pool.insert(card.identity());
                cards.extend(std::iter::repeat_n(card, count.parse().unwrap()));
            }
            assert_eq!(cards.len(), 60, "{deck}");
            (deck, cards)
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(decks.len(), 8);
    assert_eq!(pool.len(), 112);

    for (left, right, seed) in [
        ("Affinity", "Faeries", 1201),
        ("Burn", "Elves", 1202),
        ("Spy", "Rally", 1203),
        ("Wildfire", "CawGates", 1204),
    ] {
        for starting_player in [Player::P0, Player::P1] {
            let config = Config {
                decks: [decks[left].clone(), decks[right].clone()],
                seed,
                starting_player,
                deck_rules: DeckRules::Constructed,
            };
            let mut game = Game::new(config.clone()).unwrap();
            let mut replay = Game::new(config).unwrap();
            let mut attacks = policy::AttackAttempts::default();
            let mut steps = 0;
            while let Some(actor) = game.actor() {
                let view = game.observe(actor);
                let actions = &view.actions;
                let index = attacks.smoke_index_from_observation(&view, actions);
                let action = &actions[index];
                assert_ne!(*action, Action::Concede);
                attacks.record(action, actions);
                game.apply_index(actor, view.revision, index).unwrap();
                replay.apply(actor, action.clone()).unwrap();
                steps += 1;
                assert!(
                    steps < 4096,
                    "{left} vs {right} starting {starting_player:?}"
                );
            }
            assert!(game.outcome().is_some());
            assert_eq!(game.snapshot(), replay.snapshot());
            eprintln!(
                "{left} vs {right} starting {starting_player:?} finished in {steps} decisions"
            );
        }
    }
}
