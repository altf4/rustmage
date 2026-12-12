//! Constructed games using the pinned Streets of New Capenna pool.
use rustmage::ChoiceColor::{Black, Blue, Green, Red, White};
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const CASUALTY: &str = "Resolved a casualty spell copy";
const CONNIVE: &str = "Discarded a nonland card and placed a connive counter";
const BLITZ: &str = "Sacrificed a blitzed creature";
const SHIELD: &str = "A shield counter protected its permanent";
const ALLIANCE: &str = "Resolved an alliance trigger with its payoff";
const TREASURE: &str = "Spent a Treasure to produce mana";
const HIDEAWAY: &str = "Cast a card linked to Fight Rigging from exile";

#[derive(Default)]
struct SncMechanics {
    blitzed: BTreeSet<CardId>,
    hideaway_cast: Option<ObjectRef>,
    receipts: Vec<Value>,
}

impl SncMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }
}

fn battlefield(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|object| object.reference == reference && object.zone == Zone::Battlefield)
}

impl Mechanics for SncMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if view
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
            .is_some_and(|(_, card)| card.name() == "Fight Rigging")
            && let Some((index, _)) = actions
                .iter()
                .enumerate()
                .filter_map(|(index, action)| {
                    let Action::ChooseTarget {
                        target: Target::Card(card),
                    } = action
                    else {
                        return None;
                    };
                    view.objects
                        .iter()
                        .find(|object| object.id == *card)
                        .map(|object| (index, object.power))
                })
                .max_by_key(|(_, power)| *power)
        {
            return Some(index);
        }
        if view.connive_choice.is_some() {
            return actions.iter().position(|action| {
                matches!(action, Action::Discard { card } if view.objects.iter().any(|object| {
                    object.id == *card && object.zone == Zone::Hand && object.kinds & 2 == 0
                }))
            });
        }
        if let Some(look) = &view.library_selection
            && look.destination == "hideaway"
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::SelectLibrary { card } if look.remaining.iter().any(
                    |object| object.id == *card && object.kinds & 1 != 0,
                ))
            })
        {
            return Some(index);
        }
        actions.iter().position(|action| {
            matches!(
                action,
                Action::AnnounceBlitz { .. }
                    | Action::ChooseCasualty { pay: true }
                    | Action::CastExiledDuringResolution { .. }
            )
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::CastExiledDuringResolution { object, .. } = action
            && before.linked_exile.iter().any(|link| {
                link.exiled == *object
                    && battlefield(before, link.source)
                        .is_some_and(|provider| provider.name == "Fight Rigging")
            })
        {
            self.hideaway_cast = Some(*object);
        }
        for spell in &after.stack {
            if spell.kind != StackKind::Spell || before.stack.iter().any(|old| old.id == spell.id) {
                continue;
            }
            let Some((object, card)) = spell.source_identity() else {
                continue;
            };
            if spell.is_copy
                && before
                    .stack
                    .iter()
                    .any(|old| old.kind == StackKind::CasualtyCopy)
            {
                self.note(
                    coverage,
                    CASUALTY,
                    json!({"spell": spell.id, "card": card.name()}),
                );
            }
            if let Some(cast) = spell.cast {
                if cast.method == CastMethod::Blitz {
                    self.blitzed.insert(object.card);
                }
                if cast.origin == Zone::Exile
                    && let Some(link) = self.hideaway_cast.filter(|link| link.card == object.card)
                {
                    self.hideaway_cast = None;
                    self.note(coverage, HIDEAWAY, json!({"spell": spell.id, "link": link}));
                }
            }
        }

        if let Action::Discard { card } = action
            && before
                .objects
                .iter()
                .any(|object| object.id == *card && object.kinds & 2 == 0)
            && let Some(creature) = before
                .connive_choice
                .as_ref()
                .and_then(|choice| choice.current)
            && let (Some(prior), Some(current)) = (
                battlefield(before, creature.object),
                battlefield(after, creature.object),
            )
            && current.counters.plus_one > prior.counters.plus_one
        {
            self.note(
                coverage,
                CONNIVE,
                json!({"creature": creature.object, "discard": card}),
            );
        }

        if let Some(item) = before.stack.last()
            && let Some((source, definition)) = item.source_identity()
            && matches!(definition.name(), "Attended Socialite" | "Celebrity Fencer")
            && matches!(item.kind, StackKind::TriggeredAbility { .. })
            && !after.stack.iter().any(|spell| spell.id == item.id)
            && let (Some(prior), Some(current)) =
                (battlefield(before, source), battlefield(after, source))
            && current.power > prior.power
        {
            self.note(
                coverage,
                ALLIANCE,
                json!({"source": source, "trigger": item.id}),
            );
        }

        for prior in before
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            let current = battlefield(after, prior.reference);
            if current.is_some_and(|current| {
                current.counters.get(CounterKind::Shield) < prior.counters.get(CounterKind::Shield)
            }) {
                self.note(coverage, SHIELD, json!({"permanent": prior.reference}));
            }
            if current.is_some() {
                continue;
            }
            if before.step == Step::End
                && self.blitzed.contains(&prior.id)
                && before.stack.last().is_some_and(|item| {
                    item.kind == StackKind::DelayedSacrifice
                        && item
                            .delayed_sacrifice
                            .as_ref()
                            .is_some_and(|effect| effect.tokens.contains(&prior.reference))
                })
                && after
                    .objects
                    .iter()
                    .any(|object| object.id == prior.id && object.zone == Zone::Graveyard)
                && after.stack.iter().any(|item| {
                    matches!(item.kind, StackKind::TriggeredAbility { .. })
                        && item
                            .source_identity()
                            .is_some_and(|(source, _)| source == prior.reference)
                })
            {
                self.note(coverage, BLITZ, json!({"creature": prior.reference}));
            }
        }
        if let Action::ActivateMana {
            card, production, ..
        } = action
            && production.iter().any(|&amount| amount != 0)
            && let Some(treasure) = before.objects.iter().find(|object| {
                object.id == *card
                    && object.zone == Zone::Battlefield
                    && object.has_subtype("Treasure")
            })
            && battlefield(after, treasure.reference).is_none()
        {
            let treasure_mana = |view: &Observation| {
                view.mana_lots
                    .iter()
                    .filter(|lot| lot.player == before.viewer && lot.treasure_source)
                    .flat_map(|lot| lot.amounts)
                    .map(u64::from)
                    .sum::<u64>()
            };
            if treasure_mana(after) > treasure_mana(before) {
                self.note(
                    coverage,
                    TREASURE,
                    json!({"treasure": treasure.reference, "mana": production}),
                );
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn verify_matchup(pair: usize, family_colors: [ChoiceColor; 3], required_events: &[&str]) {
    let set = members(include_str!("../data/sets/snc.json"), 266);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/snc-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 5);
    let mut coverage = WorkloadCoverage::default();
    run_pair::<SncMechanics>("snc", &workload, &set, pair, &mut coverage);
    assert_eq!(coverage.games, 4);
    assert!(coverage.private_branches > 0);
    for color in family_colors {
        assert_ne!(
            coverage.cast_colors & (1 << color as u8),
            0,
            "missing {color:?} cast"
        );
    }
    for &event in required_events {
        assert!(coverage.events.contains_key(event), "missing {event}");
    }
}

#[test]
fn brokers_and_maestros_games() {
    verify_matchup(0, [Green, White, Blue], &[SHIELD]);
}

#[test]
fn obscura_and_riveteers_games() {
    verify_matchup(1, [White, Blue, Black], &[CONNIVE]);
}

#[test]
fn cabaretti_and_brokers_games() {
    verify_matchup(2, [Red, Green, White], &[ALLIANCE, HIDEAWAY]);
}

#[test]
fn maestros_and_obscura_games() {
    verify_matchup(3, [Blue, Black, Red], &[CASUALTY]);
}

#[test]
fn riveteers_and_cabaretti_games() {
    verify_matchup(4, [Black, Red, Green], &[BLITZ, TREASURE]);
}

#[test]
fn the_whole_set_resolves_to_its_supported_physical_identities() {
    for (name, oracle_id) in members(include_str!("../data/sets/snc.json"), 266) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(oracle_id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
