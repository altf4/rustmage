//! Constructed games using the physical Brothers' War card pool.
use rustmage::*;
use serde_json::{Value, json};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const PROTOTYPE: &str = "Cast a prototype";
const UNEARTH: &str = "Returned with unearth";
const POWERSTONE: &str = "Created a tapped Powerstone";
const RESTRICTED_MANA: &str = "Produced Powerstone mana";
const MELD: &str = "Melded two cards";
const MELD_RESULTS: [&str; 3] = [
    "Mishra, Lost to Phyrexia",
    "Titania, Gaea Incarnate",
    "Urza, Planeswalker",
];

#[derive(Default)]
struct BroMechanics {
    receipts: Vec<Value>,
}

impl BroMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }
}

impl Mechanics for BroMechanics {
    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        _: &Action,
    ) {
        for spell in &after.stack {
            if spell.is_copy
                || spell.kind != StackKind::Spell
                || before.stack.iter().any(|old| old.id == spell.id)
            {
                continue;
            }
            if let Some(cast) = spell.cast
                && cast.face == CastFace::Prototype
                && let Some((_, inset)) = spell.source_identity()
            {
                let card = cast
                    .physical_card
                    .expect("prototype retains physical identity");
                assert_ne!(inset, card);
                assert_eq!(inset.name(), card.name());
                self.note(
                    coverage,
                    PROTOTYPE,
                    json!({"card":card.name(), "inset":inset, "paid":cast.payment}),
                );
            }
        }
        for object in after.objects.iter().filter(|o| o.zone == Zone::Battlefield) {
            if before
                .objects
                .iter()
                .any(|old| old.reference == object.reference && old.zone == Zone::Battlefield)
            {
                continue;
            }
            if object.is_token() && object.has_subtype("Powerstone") && object.tapped {
                self.note(
                    coverage,
                    POWERSTONE,
                    json!({"object":object.reference,"controller":object.controller}),
                );
            }
            if object.exile_on_exit
                && object.keywords.contains(Keywords::HASTE)
                && before
                    .objects
                    .iter()
                    .any(|old| old.id == object.id && old.zone == Zone::Graveyard)
            {
                self.note(
                    coverage,
                    UNEARTH,
                    json!({"card":object.name,"object":object.reference}),
                );
            }
        }
        for source in before.objects.iter().filter(|o| {
            o.zone == Zone::Battlefield && o.is_token() && o.has_subtype("Powerstone") && !o.tapped
        }) {
            if !after
                .objects
                .iter()
                .any(|o| o.reference == source.reference && o.tapped)
            {
                continue;
            }
            let restricted = |view: &Observation| -> u128 {
                view.mana_lots
                    .iter()
                    .filter(|lot| {
                        lot.player == source.controller
                            && lot.restriction == ManaRestrictionView::ExceptNonArtifactSpells
                    })
                    .map(|lot| u128::from(lot.amounts[5]))
                    .sum()
            };
            let (old, new) = (restricted(before), restricted(after));
            if new > old {
                self.note(coverage, RESTRICTED_MANA, json!({"source":source.reference,"player":source.controller,"before":old,"after":new}));
            }
        }
        for meld in &after.melded_permanents {
            if !before
                .melded_permanents
                .iter()
                .any(|m| m.object == meld.object)
            {
                let combined = after
                    .objects
                    .iter()
                    .find(|o| o.reference == meld.object && o.zone == Zone::Battlefield)
                    .unwrap();
                let result = MELD_RESULTS
                    .iter()
                    .copied()
                    .find(|&name| name == combined.name)
                    .unwrap();
                coverage.note(result);
                self.note(
                    coverage,
                    MELD,
                    json!({"result":combined.name,"fronts":meld.front_cards, "object":meld.object}),
                );
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn bro_constructed_games_exercise_five_colors_and_set_mechanics() {
    let members = members(include_str!("../data/sets/bro.json"), 280);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/bro-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 5);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<BroMechanics>("bro", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 20);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [PROTOTYPE, UNEARTH, POWERSTONE, RESTRICTED_MANA, MELD]
        .into_iter()
        .chain(MELD_RESULTS)
    {
        assert!(
            coverage.events.contains_key(event),
            "BRO games did not exercise {event}"
        );
    }
}

#[test]
fn bro_all_members_have_verified_rules_and_the_meld_results_are_not_deckable() {
    let members = members(include_str!("../data/sets/bro.json"), 280);
    for (name, identity) in members {
        let card = Card::from_name(&name).unwrap();
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(identity.as_str()));
        if [
            "Mishra, Lost to Phyrexia",
            "Titania, Gaea Incarnate",
            "Urza, Planeswalker",
        ]
        .contains(&name.as_str())
        {
            let deck = vec![card; 60];
            assert!(
                Game::new(Config {
                    decks: [deck.clone(), deck],
                    seed: 1,
                    starting_player: Player::P0,
                    deck_rules: DeckRules::Freeform
                })
                .is_err(),
                "meld result admitted to a deck: {name}"
            );
        }
    }
}
