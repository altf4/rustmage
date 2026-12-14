//! Complete deterministic games with audited Kaldheim cards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const FORETELL: &str = "A card was foretold";
const FORETOLD_CAST: &str = "A foretold card was cast";
const SNOW_CAST: &str = "Snow-source mana paid for a spell";
const SNOW_PAYOFF: &str = "Snow mana produced a card-specific effect";
const BOAST: &str = "An attacker boasted";
const SAGA: &str = "A Saga received lore";
const BACK_SPELL: &str = "A modal back-face spell was cast";
const BACK_LAND: &str = "A modal back-face land entered";
const EQUIPMENT: &str = "Equipment attached to a bearer";
const RUNE: &str = "A Rune enchanted a permanent";
const RUNE_GRANT: &str = "A Rune gave a creature its keyword";
const CHANGELING: &str = "A changeling entered with multiple creature types";
const TREASURE: &str = "Treasure mana paid for a spell";

#[derive(Default)]
struct KaldheimMechanics {
    receipts: Vec<Value>,
    seen: BTreeSet<&'static str>,
    graven_payments: BTreeMap<u64, u64>,
    boreal_entries: BTreeMap<CardId, CastPaymentEvent>,
    valki_activations: BTreeSet<(u32, ObjectRef)>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn has_boast(name: &str) -> bool {
    matches!(
        name,
        "Dragonkin Berserker" | "Draugr Recruiter" | "Eradicator Valkyrie"
    )
}

fn valki_activation(view: &Observation, action: &Action) -> Option<ObjectRef> {
    let (card, ability) = match action {
        Action::Activate { card, ability, .. }
        | Action::BeginActivate { card, ability, .. }
        | Action::AnnounceActivate { card, ability, .. } => (*card, *ability),
        _ => return None,
    };
    let source = object(view, card)?;
    (ability == 0 && source.name == "Valki, God of Lies").then_some(source.reference)
}

fn battlefield(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card)
        .filter(|item| item.reference == reference && item.zone == Zone::Battlefield)
}

fn rune_keyword(name: &str) -> Option<(Keywords, &'static str)> {
    match name {
        "Rune of Might" => Some((Keywords::TRAMPLE, "trample")),
        "Rune of Sustenance" => Some((Keywords::LIFELINK, "lifelink")),
        _ => None,
    }
}

fn rune_beneficiary<'a>(
    view: &'a Observation,
    enchanted: &'a ObjectView,
) -> Option<&'a ObjectView> {
    if enchanted.has_subtype("Equipment")
        && let Some(wearer) = enchanted
            .attached_to
            .and_then(|reference| battlefield(view, reference))
        && wearer.kinds & 1 != 0
    {
        return Some(wearer);
    }
    (enchanted.kinds & 1 != 0).then_some(enchanted)
}

fn useful_rune_target(view: &Observation, enchanted: &ObjectView, keyword: Keywords) -> bool {
    enchanted.zone == Zone::Battlefield
        && enchanted.controller == view.viewer
        && rune_beneficiary(view, enchanted).is_some_and(|creature| {
            creature.controller == view.viewer && !creature.keywords.contains(keyword)
        })
}

fn preferred_rune_target(view: &Observation, actions: &[Action]) -> Option<usize> {
    let announced = view
        .announcing
        .as_ref()
        .filter(|s| s.kind == StackKind::Spell)
        .and_then(SpellView::source_identity)
        .and_then(|(_, card)| rune_keyword(card.name()));
    actions
        .iter()
        .enumerate()
        .filter_map(|(index, action)| {
            let ((keyword, _), id) = match action {
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => (announced?, *id),
                Action::Cast {
                    card,
                    target: Some(Target::Card(id)),
                    ..
                } => (rune_keyword(object(view, *card)?.name)?, *id),
                _ => return None,
            };
            let enchanted = object(view, id)?;
            useful_rune_target(view, enchanted, keyword)
                .then_some((enchanted.has_subtype("Equipment"), index))
        })
        .max_by_key(|(equipment, _)| *equipment)
        .map(|(_, index)| index)
}

fn snow_mana(view: &Observation, player: Player) -> u64 {
    view.mana_lots
        .iter()
        .filter(|lot| lot.player == player && lot.snow_source)
        .flat_map(|lot| lot.amounts)
        .map(u64::from)
        .sum()
}

impl KaldheimMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, evidence: Value) {
        coverage.note(event);
        self.seen.insert(event);
        self.receipts
            .push(json!({"event": event, "result": evidence}));
    }

    fn needs_cast(&self, view: &Observation, card: CardId) -> bool {
        let Some(source) = object(view, card) else {
            return false;
        };
        match source.name {
            "Guardian Gladewalker" => !self.seen.contains(CHANGELING),
            "Graven Lore" | "Boreal Outrider" => !self.seen.contains(SNOW_PAYOFF),
            name => {
                !self.seen.contains(RUNE_GRANT)
                    && rune_keyword(name).is_some_and(|(keyword, _)| {
                        view.objects
                            .iter()
                            .any(|target| useful_rune_target(view, target, keyword))
                    })
            }
        }
    }

    fn record_rune_grant(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        rune: &ObjectView,
    ) {
        let Some((keyword, label)) = rune_keyword(rune.name) else {
            return;
        };
        let Some(enchanted) = rune
            .attached_to
            .and_then(|reference| battlefield(after, reference))
        else {
            return;
        };
        let Some(creature) = rune_beneficiary(after, enchanted) else {
            return;
        };
        if !creature.keywords.contains(keyword)
            || !battlefield(before, creature.reference)
                .is_some_and(|old| !old.keywords.contains(keyword))
        {
            return;
        }
        let old_beneficiary = battlefield(before, rune.reference)
            .and_then(|old| old.attached_to)
            .and_then(|reference| battlefield(before, reference))
            .and_then(|old| rune_beneficiary(before, old));
        if old_beneficiary.is_none_or(|old| old.reference != creature.reference) {
            self.note(coverage, RUNE_GRANT, json!({
                "rune": rune.name, "object": rune.reference, "enchanted": enchanted.reference,
                "creature": creature.reference, "via_equipment": enchanted.reference != creature.reference,
                "keyword": label
            }));
        }
    }
}

impl Mechanics for KaldheimMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        if before
            .zone_search
            .as_ref()
            .is_some_and(|search| search.selected.is_some())
            && let Some(index) = actions
                .iter()
                .position(|action| *action == Action::FinishSearch)
        {
            return Some(index);
        }
        if before.outside_choice.is_some() {
            return actions
                .iter()
                .position(|action| matches!(action, Action::ChooseOutsideCard { .. }));
        }
        if !self.seen.contains(RUNE_GRANT)
            && let Some(index) = preferred_rune_target(before, actions)
        {
            return Some(index);
        }
        if let Some(choice) = actions.iter().position(|action| {
            let (card, ability) = match action {
                Action::Activate { card, ability, .. }
                | Action::AnnounceActivate { card, ability, .. }
                | Action::BeginActivate { card, ability, .. } => (*card, *ability),
                _ => return false,
            };
            ability == 0 && object(before, card).is_some_and(|source| has_boast(source.name))
        }) {
            return Some(choice);
        }
        if matches!(before.step, Step::Main1 | Step::Main2) {
            for predicate in [
                (|a: &Action| matches!(a, Action::PlayLandBack { .. })) as fn(&Action) -> bool,
                |a| matches!(a, Action::AnnounceForetold { .. }),
                |a| matches!(a, Action::AnnounceBack { .. }),
                |a| matches!(a, Action::AnnounceForetell { .. }),
            ] {
                if let Some(choice) = actions.iter().position(predicate) {
                    return Some(choice);
                }
            }
            if let Some(index) = actions.iter().position(|action| match action {
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast { card, .. } => self.needs_cast(before, *card),
                _ => false,
            }) {
                return Some(index);
            }
        }
        let can_use = |action: &Action| {
            valki_activation(before, action).is_none_or(|source| {
                !self.valki_activations.contains(&(before.turn, source))
                    && before.exile_links.iter().any(|link| link.source == source)
            })
        };
        if actions.iter().all(can_use) {
            return None;
        }
        // Valki can legally announce X = 0 repeatedly with no matching card.
        // Exercise a linked copy once per Valki per turn and allow priority to advance.
        let (indexes, options): (Vec<_>, Vec<_>) = actions
            .iter()
            .enumerate()
            .filter(|(_, action)| can_use(action))
            .map(|(index, action)| (index, action.clone()))
            .unzip();
        Some(indexes[policy::smoke_index_from_observation(before, &options)])
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Some(source) = valki_activation(before, action) {
            self.valki_activations.insert((before.turn, source));
        }
        for view in [before, after] {
            assert!(view.foretold_cards.iter().all(|marker| {
                marker.object.is_some() == (view.outcome.is_some() || marker.owner == view.viewer)
            }));
        }
        for foretold in &after.foretold_cards {
            if before
                .foretold_cards
                .iter()
                .all(|old| old.serial != foretold.serial)
            {
                self.note(coverage, FORETELL, json!({"serial": foretold.serial, "owner": foretold.owner, "turn": foretold.foretold_turn}));
            }
        }
        for packet in after
            .stack
            .iter()
            .filter(|item| before.stack.iter().all(|old| old.id != item.id))
        {
            let Some((source, card)) = packet.source_identity() else {
                continue;
            };
            if let Some(cast) = packet
                .cast
                .filter(|_| packet.kind == StackKind::Spell && !packet.is_copy)
            {
                if cast.was_foretold {
                    self.note(
                        coverage,
                        FORETOLD_CAST,
                        json!({"card": card.name(), "spell": packet.id}),
                    );
                }
                let paid =
                    snow_mana(before, cast.caster).saturating_sub(snow_mana(after, cast.caster));
                if paid > 0 && cast.payment.iter().any(|amount| *amount > 0) {
                    self.note(
                        coverage,
                        SNOW_CAST,
                        json!({"card": card.name(), "spell": packet.id, "snow": paid}),
                    );
                    if card.name() == "Graven Lore" {
                        self.graven_payments.insert(packet.id, paid);
                    }
                }
                if cast.treasure_mana_units > 0 {
                    self.note(coverage, TREASURE, json!({"card": card.name(), "spell": packet.id, "mana": cast.treasure_mana_units}));
                }
                if cast.face == CastFace::Back {
                    let front = cast
                        .physical_card
                        .expect("a back-face cast identifies its front");
                    assert_eq!(front.back_face(), Some(card));
                    self.note(
                        coverage,
                        BACK_SPELL,
                        json!({"face": card.name(), "physical": front.name(), "spell": packet.id}),
                    );
                }
            } else if matches!(packet.kind, StackKind::ActivatedAbility { ability: 0 })
                && !packet.is_copy
                && has_boast(card.name())
            {
                self.note(
                    coverage,
                    BOAST,
                    json!({"card": card.name(), "source": source, "ability": packet.id}),
                );
            } else if matches!(packet.kind, StackKind::TriggeredAbility { .. })
                && !packet.is_copy
                && card.name() == "Boreal Outrider"
                && let Some(event) = packet.cast_event.as_deref()
                && event.kinds & 1 != 0
                && event.snow_mana_spent > 0
                && event.snow_colors & event.colors != 0
            {
                self.boreal_entries.insert(event.object.card, *event);
            }
        }
        if let Some(resolving) = &after.resolving
            && let Some(choice) = &after.library_choice
            && !choice.surveil
            && choice.top.is_empty()
            && choice.bottom.is_empty()
            && let Some(paid) = self.graven_payments.remove(&resolving.id)
        {
            let expected = usize::try_from(paid)
                .unwrap()
                .min(after.players[resolving.controller.index()].library_count);
            assert_eq!(
                choice.remaining.len(),
                expected,
                "Graven Lore scry from snow actually spent"
            );
            if expected > 0 {
                self.note(
                    coverage,
                    SNOW_PAYOFF,
                    json!({
                        "card": "Graven Lore", "spell": resolving.id, "snow": paid,
                        "scry": choice.remaining.len()
                    }),
                );
            }
        }
        if let Action::PlayLandBack { card } = action
            && let Some(land) =
                object(after, *card).filter(|object| object.zone == Zone::Battlefield)
        {
            let face = land
                .face
                .as_ref()
                .expect("a back-face land retains its physical identity");
            assert!(face.back && land.kinds & 2 != 0);
            assert_eq!(face.physical_card.back_face(), Some(land.card));
            self.note(
                coverage,
                BACK_LAND,
                json!({"face": land.name, "physical": face.physical_card.name(), "object": land.reference}),
            );
        }
        for item in after
            .objects
            .iter()
            .filter(|item| item.zone == Zone::Battlefield)
        {
            let previous = object(before, item.id).filter(|old| old.reference == item.reference);
            if previous.is_none_or(|old| old.zone != Zone::Battlefield) {
                if matches!(item.name, "Guardian Gladewalker" | "Moritte of the Frost")
                    && item.kinds & 1 != 0
                    && item.keywords.contains(Keywords::CHANGELING)
                    && item.has_subtype("Giant")
                    && item.has_subtype("Angel")
                {
                    self.note(
                        coverage,
                        CHANGELING,
                        json!({"card": item.name, "object": item.reference,
                        "creature_types": ["Giant", "Angel"]}),
                    );
                }
                if let Some(event) = self.boreal_entries.get(&item.id).copied()
                    && let Some(grant) = before.cast_entry_counters.iter().find(|row| {
                        row.spell == event.object
                            && row.kind == CounterKind::PlusOne
                            && row.amount > 0
                    })
                    && before
                        .stack
                        .iter()
                        .chain(before.resolving.as_ref())
                        .any(|spell| {
                            spell.id == event.stack_id
                                && spell
                                    .source_identity()
                                    .is_some_and(|(source, _)| source == event.object)
                        })
                    && item.counters.plus_one > 0
                {
                    self.note(coverage, SNOW_PAYOFF, json!({
                        "card":"Boreal Outrider", "spell":event.stack_id, "subject":event.object,
                        "entered":item.reference, "snow":event.snow_mana_spent,
                        "matching_colors":event.snow_colors & event.colors,
                        "granted_counters":grant.amount, "plus_one":item.counters.plus_one
                    }));
                }
            }
            let lore = item.counters.get(CounterKind::Lore);
            if item.has_subtype("Saga")
                && lore > previous.map_or(0, |old| old.counters.get(CounterKind::Lore))
            {
                self.note(
                    coverage,
                    SAGA,
                    json!({"card": item.name, "object": item.reference, "lore": lore}),
                );
            }
            if let Some(bearer) = item.attached_to
                && previous.and_then(|old| old.attached_to) != Some(bearer)
            {
                let attachment = if item.has_subtype("Equipment") {
                    Some(EQUIPMENT)
                } else if item.has_subtype("Rune") {
                    Some(RUNE)
                } else {
                    None
                };
                if let Some(event) = attachment {
                    self.note(
                        coverage,
                        event,
                        json!({"card": item.name, "object": item.reference, "bearer": bearer}),
                    );
                }
            }
            if item.has_subtype("Rune") {
                self.record_rune_grant(coverage, before, after, item);
            }
        }
        self.boreal_entries.retain(|_, event| {
            after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .any(|spell| spell.id == event.stack_id)
        });
        self.graven_payments.retain(|id, _| {
            after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .any(|spell| spell.id == *id)
        });
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn kaldheim_complete_games() {
    let set = members(include_str!("../data/sets/khm.json"), 305);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/khm-set-only.json")).unwrap();
    let decks: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!((decks.len(), workload.pairings.len()), (6, 6));
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<KaldheimMechanics>("khm", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 24);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        FORETELL,
        FORETOLD_CAST,
        SNOW_CAST,
        SNOW_PAYOFF,
        BOAST,
        SAGA,
        BACK_SPELL,
        BACK_LAND,
        EQUIPMENT,
        RUNE,
        RUNE_GRANT,
        CHANGELING,
        TREASURE,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "Kaldheim games did not exercise {event}"
        );
    }
}

#[test]
fn every_kaldheim_identity_is_playable() {
    for (name, oracle) in members(include_str!("../data/sets/khm.json"), 305) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
