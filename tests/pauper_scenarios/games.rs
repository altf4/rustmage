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
    let mut deck = |id: &str, names: [&str; 10]| {
        let cards = names.map(|name| {
            let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
            let oracle = card.info().oracle_id.unwrap();
            pool.insert(name.to_owned(), oracle.to_owned());
            let count = if card.is_basic_land() { 24 } else { 4 };
            json!({ "count": count, "name": name, "oracle_id": oracle })
        });
        json!({ "id": id, "name": id, "cards": cards })
    };
    let red = deck(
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
