//! Played Core Set 2019 decks with exact receipts from ordinary constructed games.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/m19.json");
const DECKS: &str = include_str!("../data/decks/m19-set-only.json");
const MEMBER_COUNT: usize = 299;

const BUGLER: &str = "Militia Bugler selected a qualifying creature from its private look";
const PRIDEMATE: &str = "Ajani's Pridemate gained a counter from a real life gain";
const THOPTER: &str = "Sai created a flying Thopter in response to a cast artifact";
const GOLD: &str = "Dragon's Hoard gained a gold counter from a Dragon entering";
const GORECLAW: &str = "Goreclaw strengthened an attacking creature with power four or greater";
const SLEEP: &str = "Sleep tapped an exact creature and locked its next relevant untap";
const CLEANSE: &str = "Suncleanser removed counters and kept its exact recipient protected";
const WAND: &str = "Chaos Wand actually cast a revealed opponent-owned card";

#[derive(Default)]
struct M19Mechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    wand_offer: Option<(u64, ObjectRef, Player)>,
    dragon_triggers: BTreeMap<u64, ObjectRef>,
    artifact_triggers: BTreeMap<u64, u64>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|candidate| candidate.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn source_named(packet: &SpellView, name: &str) -> bool {
    packet
        .source_identity()
        .is_some_and(|(_, card)| card.name() == name)
}

fn next_incarnation(before: ObjectRef, after: ObjectRef) -> bool {
    before.card == after.card && before.generation.checked_add(1) == Some(after.generation)
}

fn finishing<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let item = before.stack.last()?;
        (matches!(action, Action::Pass) && after.stack.iter().all(|next| next.id != item.id))
            .then_some(item)
    })
}

impl M19Mechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        self.events.insert(event);
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }
}

impl Mechanics for M19Mechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        actions.iter().position(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => {
                !self.events.contains(THOPTER)
                    && object(before, *card).is_some_and(|card| {
                        card.card.name() == "Sai, Master Thopterist"
                            || (card.kinds & 16 != 0
                                && before.objects.iter().any(|source| {
                                    source.zone == Zone::Battlefield
                                        && source.controller == before.viewer
                                        && source.card.name() == "Sai, Master Thopterist"
                                }))
                    })
            }
            Action::CastExiledDuringResolution { .. } => {
                !self.events.contains(WAND)
                    && before
                        .resolving
                        .as_ref()
                        .is_some_and(|packet| source_named(packet, "Chaos Wand"))
            }
            Action::SelectLibrary { .. } => {
                !self.events.contains(BUGLER)
                    && before
                        .resolving
                        .as_ref()
                        .is_some_and(|packet| source_named(packet, "Militia Bugler"))
            }
            Action::Activate { card, .. }
            | Action::BeginActivate { card, .. }
            | Action::AnnounceActivate { card, .. } => {
                object(before, *card).is_some_and(|source| {
                    source.card.name() == "Chaos Wand" && !self.events.contains(WAND)
                })
            }
            Action::ChooseMode { mode: 0 } => {
                !self.events.contains(CLEANSE)
                    && before
                        .announcing
                        .as_ref()
                        .is_some_and(|packet| source_named(packet, "Suncleanser"))
                    && before.objects.iter().any(|row| {
                        row.zone == Zone::Battlefield
                            && row.kinds & 1 != 0
                            && row.counters.has_any()
                    })
            }
            Action::ChooseTarget {
                target: Target::Card(card),
            } => {
                !self.events.contains(CLEANSE)
                    && before
                        .announcing
                        .as_ref()
                        .is_some_and(|packet| source_named(packet, "Suncleanser"))
                    && object(before, *card).is_some_and(|row| row.counters.has_any())
            }
            _ => false,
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
            && let Some(card) = exact(before, *object)
            && card.owner != before.viewer
            && let Some(wand) = before
                .resolving
                .as_ref()
                .filter(|packet| source_named(packet, "Chaos Wand"))
        {
            assert_eq!(card.zone, Zone::Exile);
            self.wand_offer = Some((wand.id, *object, before.viewer));
        }
        if let Some((wand, exiled, controller)) = self.wand_offer {
            if let Some(packet) = after.stack.iter().find(|packet| {
                packet.kind == StackKind::Spell
                    && !packet.is_copy
                    && packet.cast.is_some_and(|cast| {
                        cast.origin == Zone::Exile
                            && cast.method == CastMethod::Free
                            && cast.caster == controller
                    })
                    && packet
                        .source_identity()
                        .is_some_and(|(source, _)| next_incarnation(exiled, source))
            }) {
                self.wand_offer = None;
                self.note(
                    coverage,
                    WAND,
                    json!({ "wand": wand, "exiled": exiled, "caster": controller, "packet": packet.id }),
                );
            } else if after
                .resolving
                .as_ref()
                .is_none_or(|packet| packet.id != wand)
            {
                self.wand_offer = None;
            }
        }

        for trigger in after.stack.iter().chain(&after.waiting_triggers) {
            if !matches!(trigger.kind, StackKind::TriggeredAbility { ability: 0 })
                || before
                    .stack
                    .iter()
                    .chain(&before.waiting_triggers)
                    .any(|old| old.id == trigger.id)
            {
                continue;
            }
            if source_named(trigger, "Dragon's Hoard")
                && let Some(dragon) = trigger.entering_object
                && exact(after, dragon).is_some_and(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == trigger.controller
                        && object.has_subtype("Dragon")
                })
                && exact(before, dragon).is_none()
            {
                self.dragon_triggers.insert(trigger.id, dragon);
            }
            if source_named(trigger, "Sai, Master Thopterist")
                && let Some(spell) = after.stack.iter().find(|spell| {
                    spell.kind == StackKind::Spell
                        && !spell.is_copy
                        && spell
                            .cast
                            .is_some_and(|cast| cast.caster == trigger.controller)
                        && before.stack.iter().all(|old| old.id != spell.id)
                        && spell.source_identity().is_some_and(|(source, _)| {
                            exact(after, source).is_some_and(|card| card.kinds & 16 != 0)
                        })
                })
            {
                self.artifact_triggers.insert(trigger.id, spell.id);
            }
        }

        let Some(packet) = finishing(before, after, action) else {
            return;
        };
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        match definition.name() {
            "Militia Bugler"
                if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 }) =>
            {
                if matches!(action, Action::FinishLibrarySelection)
                    && let Some(look) = before
                        .library_selection
                        .as_ref()
                        .filter(|look| !look.public && look.reveal)
                    && let Some(chosen) = look.selected.first()
                    && chosen.kinds & 1 != 0
                    && chosen.power <= 2
                    && let Some(revealed) = object(after, chosen.id).filter(|row| {
                        row.zone == Zone::Hand
                            && next_incarnation(chosen.reference, row.reference)
                            && after.known_hand.contains(&row.reference)
                    })
                {
                    self.note(
                        coverage,
                        BUGLER,
                        json!({ "source": source, "card": revealed.reference }),
                    );
                }
            }
            "Sleep" if packet.kind == StackKind::Spell => {
                for target in &packet.targets {
                    let Target::Player(player) = target.target else {
                        continue;
                    };
                    let Some(locks) = &after.next_players_untap_locks else {
                        continue;
                    };
                    let seat = player.index();
                    for &reference in &locks[seat] {
                        if before
                            .next_players_untap_locks
                            .as_ref()
                            .is_none_or(|old| !old[seat].contains(&reference))
                            && exact(before, reference).is_some_and(|row| {
                                row.zone == Zone::Battlefield
                                    && row.controller == player
                                    && row.kinds & 1 != 0
                                    && !row.tapped
                            })
                            && exact(after, reference)
                                .is_some_and(|row| row.zone == Zone::Battlefield && row.tapped)
                        {
                            self.note(
                                coverage,
                                SLEEP,
                                json!({ "creature": reference, "player": seat }),
                            );
                        }
                    }
                }
            }
            "Suncleanser" if packet.mode == Some(0) => {
                for linked in after.source_linked_effects.iter().flatten() {
                    if linked.kind == SourceLinkedEffectKind::PreventPermanentCounters
                        && linked.source == source
                        && packet
                            .targets
                            .iter()
                            .any(|target| target.object == Some(linked.recipient))
                        && before
                            .source_linked_effects
                            .as_ref()
                            .is_none_or(|old| !old.contains(linked))
                        && exact(before, linked.recipient).is_some_and(|row| row.counters.has_any())
                        && exact(after, linked.recipient).is_some_and(|row| !row.counters.has_any())
                    {
                        self.note(
                            coverage,
                            CLEANSE,
                            json!({ "source": source, "protected": linked.recipient }),
                        );
                    }
                }
            }
            "Ajani's Pridemate"
                if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 }) =>
            {
                let kind = CounterKind::PlusOne;
                if let Some(life) = packet.life_event
                    && life.player == packet.controller
                    && life.amount > 0
                    && let (Some(old), Some(new)) = (exact(before, source), exact(after, source))
                    && new.counters.get(kind) == old.counters.get(kind) + 1
                {
                    self.note(
                        coverage,
                        PRIDEMATE,
                        json!({ "source": source, "stack_id": packet.id, "gained": life.amount }),
                    );
                }
            }
            "Dragon's Hoard"
                if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 }) =>
            {
                let kind = CounterKind::Gold;
                if let Some(dragon) = self.dragon_triggers.remove(&packet.id)
                    && let (Some(old), Some(new)) = (exact(before, source), exact(after, source))
                    && new.counters.get(kind) == old.counters.get(kind) + 1
                {
                    self.note(
                        coverage,
                        GOLD,
                        json!({ "source": source, "stack_id": packet.id, "dragon": dragon }),
                    );
                }
            }
            "Sai, Master Thopterist"
                if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 }) =>
            {
                let Some(artifact_spell) = self.artifact_triggers.remove(&packet.id) else {
                    return;
                };
                for token in &after.objects {
                    if token.zone == Zone::Battlefield
                        && token.controller == packet.controller
                        && token.is_token()
                        && token.card == Card::from_catalogue_id(5266)
                        && token.kinds & 17 == 17
                        && token.keywords.contains(Keywords::FLYING)
                        && exact(before, token.reference).is_none()
                    {
                        self.note(
                            coverage,
                            THOPTER,
                            json!({ "source": source, "thopter": token.reference, "spell": artifact_spell }),
                        );
                    }
                }
            }
            "Goreclaw, Terror of Qal Sisma"
                if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 }) =>
            {
                for &id in &before.attackers {
                    if let Some(old) = object(before, id)
                        .filter(|row| row.controller == packet.controller && row.power >= 4)
                        && let Some(new) = exact(after, old.reference)
                        && new.power == old.power + 1
                        && new.toughness == old.toughness + 1
                        && new.keywords.contains(Keywords::TRAMPLE)
                    {
                        self.note(
                            coverage,
                            GORECLAW,
                            json!({ "source": source, "attacker": old.reference }),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn core_set_2019_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<M19Mechanics>("m19", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        BUGLER, PRIDEMATE, THOPTER, GOLD, GORECLAW, SLEEP, CLEANSE, WAND,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "M19 games did not exercise {event}"
        );
    }
}

#[test]
fn every_core_set_2019_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
