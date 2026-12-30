//! Rules outcomes in complete constructed games with Oath of the Gatewatch cards only.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const OGW: &str = include_str!("../data/sets/ogw.json");
const DECKS: &str = include_str!("../data/decks/ogw-set.json");
const OGW_MEMBERS: usize = 183;

const COLORLESS: &str = "A spell with a printed colorless symbol consumed colorless mana";
const DEVOID: &str = "A colored payment cast a devoid creature that entered colorless";
const SURGE: &str = "A later spell used its printed surge price";
const REWARD: &str = "A surged Reckless Bushwhacker gave another creature power and haste";
const SUPPORT: &str = "Support put counters on multiple distinct targets";
const COHORT: &str = "A cohort activation tapped its source and another Ally and resolved";
const SCIONS: &str = "A devoid entrant created its printed number of colorless Eldrazi Scions";

#[derive(Default)]
struct Gatewatch {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    bushwhackers: BTreeMap<ObjectRef, (u64, CastInfo)>,
    cohort_helpers: BTreeMap<u64, ObjectRef>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn permanent(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| {
        row.zone == Zone::Battlefield && !row.phased_out && row.reference == reference
    })
}

fn resolved<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = before.resolving.as_ref().or_else(|| {
        if matches!(action, Action::Pass) {
            before.stack.last()
        } else {
            None
        }
    })?;
    (!packet.is_copy
        && after.resolving.as_ref().is_none_or(|p| p.id != packet.id)
        && after.stack.iter().all(|p| p.id != packet.id))
    .then_some(packet)
}

fn surge_price(name: &str) -> Option<ManaCost> {
    Some(match name {
        "Reckless Bushwhacker" | "Goblin Freerunner" | "Boulder Salvo" => {
            ManaCost::with_symbols(1, &[ChoiceColor::Red])
        }
        "Jwar Isle Avenger" | "Comparative Analysis" => {
            ManaCost::with_symbols(2, &[ChoiceColor::Blue])
        }
        "Grip of the Roil" => ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
        "Containment Membrane" => ManaCost::BLUE,
        "Tyrant of Valakut" => ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]),
        "Overwhelming Denial" => ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        "Crush of Tentacles" => ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
        _ => return None,
    })
}

fn support(name: &str) -> Option<usize> {
    Some(match name {
        "Relief Captain" => 3,
        "Gladehart Cavalry" => 6,
        "Saddleback Lagac"
        | "Expedition Raptor"
        | "Joraga Auxiliary"
        | "Lead by Example"
        | "Shoulder to Shoulder"
        | "Nissa's Judgment"
        | "Press into Service"
        | "Unity of Purpose" => 2,
        _ => return None,
    })
}

fn cohort(name: &str) -> bool {
    matches!(
        name,
        "Ondu War Cleric"
            | "Zada's Commando"
            | "Zulaport Chainmage"
            | "Drana's Chosen"
            | "Malakir Soothsayer"
            | "Munda's Vanguard"
    )
}

impl Gatewatch {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_cast(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let (Some((source, card)), Some(cast)) = (packet.source_identity(), packet.cast) else {
            return;
        };
        let (symbols, generic) = card.cost();
        let paid = cast.payment.into_iter().sum::<u32>();
        let required = card.info().mana_cost.matches("{C}").count() as u32;
        if required > 0 && cast.printed_mana_alternative.is_none() && cast.origin == Zone::Hand {
            assert_eq!(symbols[5], required);
            assert!(
                cast.payment[5] >= symbols[5],
                "unpaid colorless symbol on {}",
                card.name()
            );
            assert_eq!(paid, generic + symbols.into_iter().sum::<u32>());
            self.note(
                coverage,
                COLORLESS,
                json!({
                    "name": card.name(), "packet": packet.id, "caster": cast.caster,
                    "spell": source, "symbols": symbols, "payment": cast.payment,
                }),
            );
        }
        if let Some(price) = surge_price(card.name())
            && cast.printed_mana_alternative == Some(price)
        {
            assert!(cast.cast_ordinal >= 2);
            assert_eq!(paid, price.generic + price.colored.into_iter().sum::<u32>());
            assert!(
                cast.payment
                    .iter()
                    .zip(price.colored)
                    .all(|(&paid, need)| paid >= need)
            );
            self.note(coverage, SURGE, json!({
                "name": card.name(), "packet": packet.id, "spell": source, "caster": cast.caster,
                "ordinal": cast.cast_ordinal, "surge_cost": price, "payment": cast.payment,
            }));
        }
        let Some(entrant) = object(after, source.card).filter(|row| {
            row.reference != source
                && row.zone == Zone::Battlefield
                && row.entered_from_cast_spell
                && row.card == card
                && row.controller == cast.caster
        }) else {
            return;
        };
        if card.name() == "Reckless Bushwhacker"
            && cast.printed_mana_alternative == surge_price(card.name())
        {
            self.bushwhackers
                .insert(entrant.reference, (packet.id, cast));
        }
        if card.has_devoid()
            && card.is_creature()
            && cast.origin == Zone::Hand
            && symbols[..5].iter().any(|&n| n > 0)
            && let Some(spell) = object(before, source.card)
                .filter(|row| row.reference == source && row.zone == Zone::Stack)
        {
            assert_eq!((spell.colors, entrant.colors), (0, 0));
            assert!(
                cast.payment
                    .iter()
                    .zip(symbols)
                    .all(|(&paid, need)| paid >= need)
            );
            self.note(coverage, DEVOID, json!({
                "name": card.name(), "packet": packet.id, "caster": cast.caster, "spell": source,
                "payment": cast.payment, "symbols": symbols, "entrant": entrant.reference,
                "colors": [spell.colors, entrant.colors],
            }));
        }
    }

    fn record_entry(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if let Some((spell, cast)) = self.bushwhackers.remove(&source) {
            assert_eq!(card.name(), "Reckless Bushwhacker");
            assert_eq!(cast.caster, packet.controller);
            for old in before.objects.iter().filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == packet.controller
                    && row.is_creature()
                    && !row.phased_out
                    && row.reference != source
                    && !row.keywords.contains(Keywords::HASTE)
            }) {
                if let Some(new) = permanent(after, old.reference)
                    && new.power == old.power + 1
                    && new.toughness == old.toughness
                    && new.keywords.contains(Keywords::HASTE)
                {
                    self.note(coverage, REWARD, json!({
                        "spell": spell, "entrant": source, "trigger": packet.id, "caster": cast.caster,
                        "ordinal": cast.cast_ordinal, "price": cast.printed_mana_alternative, "payment": cast.payment,
                        "recipient": old.reference, "power": [old.power, new.power], "haste": [false, true],
                    }));
                    break;
                }
            }
        }
        let count = match card.name() {
            "Scion Summoner" => 1,
            "Birthing Hulk" => 2,
            _ => return,
        };
        let created: Vec<_> = after
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == packet.controller
                    && row.is_token()
                    && row.has_subtype("Eldrazi")
                    && row.has_subtype("Scion")
                    && permanent(before, row.reference).is_none()
            })
            .map(|row| {
                assert_eq!(row.colors, 0);
                json!({"token": row.reference, "power": row.power, "toughness": row.toughness, "colors": row.colors})
            })
            .collect();
        assert!(card.has_devoid());
        assert_eq!(created.len(), count);
        self.note(
            coverage,
            SCIONS,
            json!({
                "source": source, "name": card.name(), "trigger": packet.id,
                "controller": packet.controller, "scions": created,
            }),
        );
    }

    fn record_support(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let Some(maximum) = support(card.name()) else {
            return;
        };
        let mut distinct = BTreeSet::new();
        let mut counters = Vec::new();
        for target in packet.targets.iter().filter(|bound| bound.group == 0) {
            let recipient = target.object.expect("support targets a creature");
            assert!(distinct.insert(recipient) && distinct.len() <= maximum);
            assert_ne!(source, recipient);
            if let (Some(old), Some(new)) =
                (permanent(before, recipient), permanent(after, recipient))
            {
                let start = old.counters.get(CounterKind::PlusOne);
                let end = new.counters.get(CounterKind::PlusOne);
                if end == start + 1 {
                    counters.push(json!({"target": recipient, "plus_one": [start, end]}));
                }
            }
        }
        if counters.len() >= 2 {
            self.note(
                coverage,
                SUPPORT,
                json!({
                    "source": source, "name": card.name(), "packet": packet.id,
                    "controller": packet.controller, "counters": counters,
                }),
            );
        }
    }

    fn record_taps(&mut self, before: &Observation, after: &Observation, action: &Action) {
        if self.seen.contains(COHORT) {
            return;
        }
        for packet in after.stack.iter().filter(|p| {
            !p.is_copy
                && matches!(p.kind, StackKind::ActivatedAbility { .. })
                && before.stack.iter().all(|earlier| earlier.id != p.id)
        }) {
            let Some((source, card)) = packet.source_identity() else {
                continue;
            };
            if !cohort(card.name()) {
                continue;
            }
            let tapped = |row: &ObjectView| {
                row.zone == Zone::Battlefield
                    && !row.phased_out
                    && row.controller == packet.controller
                    && !row.tapped
                    && permanent(after, row.reference).is_some_and(|new| new.tapped)
            };
            let Some(activator) = permanent(before, source).filter(|old| tapped(old)) else {
                continue;
            };
            let Some(helper) = before
                .objects
                .iter()
                .find(|old| old.reference != source && old.has_subtype("Ally") && tapped(old))
            else {
                continue;
            };
            if let Some(selected) = match action {
                Action::ChooseAdditionalCost { object } => Some(*object),
                _ => before
                    .additional_cost
                    .as_ref()
                    .and_then(|cost| cost.selected_group.first().copied().or(cost.selected)),
            } {
                assert_eq!(helper.reference, selected);
            }
            assert!(activator.has_subtype("Ally"));
            self.cohort_helpers.insert(packet.id, helper.reference);
        }
    }

    fn record_cohort(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let Some(helper) = self.cohort_helpers.remove(&packet.id) else {
            return;
        };
        let (source, card) = packet.source_identity().unwrap();
        let player = packet.controller;
        let old = &before.players[player.index()];
        let new = &after.players[player.index()];
        let result = match card.name() {
            "Ondu War Cleric" if new.life == old.life + 2 => {
                json!({"player": player, "life": [old.life, new.life]})
            }
            "Zada's Commando" | "Zulaport Chainmage" => {
                let opponent = player.other();
                if !packet
                    .targets
                    .iter()
                    .any(|t| t.target == Target::Player(opponent))
                {
                    return;
                }
                let old = &before.players[opponent.index()];
                let new = &after.players[opponent.index()];
                let damage = old.damage_received_this_turn;
                let received = new.damage_received_this_turn;
                if card.name() == "Zada's Commando" {
                    if new.life != old.life - 1 || received != damage + 1 {
                        return;
                    }
                } else if new.life != old.life - 2 || received != damage {
                    return;
                }
                json!({"opponent": opponent, "life": [old.life, new.life], "damage_this_turn": [damage, received]})
            }
            "Drana's Chosen" => {
                let Some(zombie) = after.objects.iter().find(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == player
                        && row.is_token()
                        && row.has_subtype("Zombie")
                        && row.tapped
                        && (row.power, row.toughness, row.colors) == (2, 2, 4)
                        && permanent(before, row.reference).is_none()
                }) else {
                    return;
                };
                json!({"tapped_zombie": zombie.reference})
            }
            "Malakir Soothsayer"
                if new.cards_drawn_this_turn == old.cards_drawn_this_turn + 1
                    && new.life == old.life - 1 =>
            {
                json!({"life": [old.life, new.life], "draws": [old.cards_drawn_this_turn, new.cards_drawn_this_turn]})
            }
            "Munda's Vanguard" => {
                let mut recipients = Vec::new();
                for old in before.objects.iter().filter(|row| {
                    row.zone == Zone::Battlefield
                        && !row.phased_out
                        && row.is_creature()
                        && row.controller == player
                }) {
                    let Some(new) = permanent(after, old.reference) else {
                        return;
                    };
                    let start = old.counters.get(CounterKind::PlusOne);
                    let end = new.counters.get(CounterKind::PlusOne);
                    if end != start + 1 {
                        return;
                    }
                    recipients.push(json!({"recipient": old.reference, "plus_one": [start, end]}));
                }
                if recipients.is_empty() {
                    return;
                }
                json!({"recipients": recipients})
            }
            _ => return,
        };
        self.note(coverage, COHORT, json!({
            "source": source, "name": card.name(), "activation": packet.id, "controller": player,
            "newly_tapped": [source, helper], "result": result,
        }));
    }
}

fn ordinary_cast(action: &Action) -> Option<CardId> {
    match *action {
        Action::AnnounceCast { card }
        | Action::Cast { card, .. }
        | Action::BeginCast { card, .. } => Some(card),
        _ => None,
    }
}

impl Mechanics for Gatewatch {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let player = before.viewer;
        let missing = |event| !self.seen.contains(event);
        if let Some((_, card)) = before
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
        {
            if support(card.name()).is_some() && before.targeting_group.unwrap_or(0) == 0 {
                return actions
                    .iter()
                    .position(|action| match *action {
                        Action::ChooseTarget {
                            target: Target::Card(id),
                        } => object(before, id).is_some_and(|row| row.controller == player),
                        _ => false,
                    })
                    .or_else(|| {
                        actions
                            .iter()
                            .position(|action| *action == Action::FinishTargets)
                    });
            }
            if cohort(card.name()) {
                return actions.iter().position(|action| {
                    *action
                        == Action::ChooseTarget {
                            target: Target::Player(player.other()),
                        }
                });
            }
        }
        if before.decision != "priority" {
            return None;
        }
        // Keep land animation costs available for spells in the main phase.
        if player == before.active && matches!(before.step, Step::Upkeep | Step::Draw) {
            return actions.iter().position(|a| *a == Action::Pass);
        }
        // The free switch can be activated again in response to itself.
        // Let the first switch resolve and keep the higher-power form.
        let switch = actions.iter().enumerate().find_map(|(i, action)| {
            let Action::AnnounceSelfGrantedAbility { source, .. } = *action else {
                return None;
            };
            permanent(before, source)
                .filter(|row| row.name() == "Wandering Fumarole")
                .map(|row| (i, row.power < row.toughness))
        });
        if !before.stack.is_empty() {
            return switch.and_then(|_| actions.iter().position(|a| *a == Action::Pass));
        }
        if missing(COHORT)
            && let Some(index) = actions.iter().position(|action| match *action {
                Action::AnnounceActivate {
                    card, ability: 0, ..
                } => object(before, card).is_some_and(|row| cohort(row.name())),
                _ => false,
            })
        {
            return Some(index);
        }
        let switch_or_pass = || {
            switch.and_then(|(i, increase)| {
                if increase {
                    Some(i)
                } else {
                    actions.iter().position(|a| *a == Action::Pass)
                }
            })
        };
        if player != before.active || !matches!(before.step, Step::Main1 | Step::Main2) {
            return switch_or_pass();
        }
        // Play tapped sources early, before Wastes can enter ready to use.
        if let Some((index, _)) = actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| {
                let Action::PlayLand { card } = *action else {
                    return None;
                };
                Some((index, object(before, card)?.name() == "Wastes"))
            })
            .min_by_key(|(_, wastes)| *wastes)
        {
            return Some(index);
        }
        let creatures = before.objects.iter().filter(|row| {
            row.zone == Zone::Battlefield
                && row.controller == player
                && !row.phased_out
                && row.is_creature()
        });
        let recipient = creatures
            .clone()
            .any(|row| !row.keywords.contains(Keywords::HASTE));
        let pair = creatures.count() >= 2;
        if recipient
            && let Some(index) = actions.iter().position(|action| match *action {
                Action::AnnouncePrintedManaAlternative { object: source, .. } => {
                    object(before, source.card)
                        .is_some_and(|row| row.name() == "Reckless Bushwhacker")
                }
                _ => false,
            })
        {
            return Some(index);
        }
        // Reserve a free first spell for surge only during early turns.
        // Let the shared policy handle all payment, combat, and late-game choices.
        let reserve = before.turn <= 16 && missing(REWARD);
        let bushwhacker = reserve
            && before.objects.iter().any(|row| {
                row.zone == Zone::Hand
                    && row.owner == player
                    && row.name() == "Reckless Bushwhacker"
            });
        let ready = bushwhacker
            && recipient
            && before.players[player.index()].spells_cast_this_turn == 0
            && before
                .objects
                .iter()
                .filter(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == player
                        && !row.tapped
                        && row.card.is_land()
                })
                .count()
                >= 2;
        let mut hold = false;
        let preferred = actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| {
                if let Action::AnnouncePrintedManaAlternative { object: source, .. } = action {
                    let name = object(before, source.card)?.name();
                    return (missing(SURGE)
                        && name != "Reckless Bushwhacker"
                        && surge_price(name).is_some())
                    .then_some((index, 1, 0));
                }
                let row = object(before, ordinary_cast(action)?)?;
                let card = row.card;
                let score = match card.name() {
                    "Bone Saw" if ready => 0,
                    "Bone Saw" | "Reckless Bushwhacker" if reserve => {
                        hold = true;
                        return None;
                    }
                    _ if bushwhacker && card.is_creature() => 2,
                    "Scion Summoner" | "Birthing Hulk" if missing(SCIONS) => 3,
                    name if pair && missing(SUPPORT) && support(name).is_some() => 4,
                    _ if missing(COHORT) && card.has_subtype("Ally") => 5,
                    _ if missing(COLORLESS) && card.cost().0[5] > 0 => 6,
                    _ if missing(DEVOID) && card.is_creature() && card.has_devoid() => 7,
                    _ if reserve => 8,
                    _ => return None,
                };
                Some((index, score, card.fixed_mana_value()))
            })
            .min_by_key(|&(_, score, price)| (score, price));
        if let Some((index, ..)) = preferred {
            return Some(index);
        }
        if hold {
            return actions.iter().position(|action| *action == Action::Pass);
        }
        switch_or_pass()
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_taps(before, after, action);
        let Some(packet) = resolved(before, after, action) else {
            return;
        };
        match packet.kind {
            StackKind::Spell => self.record_cast(coverage, packet, before, after),
            StackKind::TriggeredAbility { .. } => {
                self.record_entry(coverage, packet, before, after)
            }
            StackKind::ActivatedAbility { .. } => {
                self.record_cohort(coverage, packet, before, after)
            }
            _ => {}
        }
        self.record_support(coverage, packet, before, after);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn oath_of_the_gatewatch_complete_games_exercise_exact_rules_interactions() {
    let allowed = members(OGW, OGW_MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<Gatewatch>("ogw", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [COLORLESS, DEVOID, SURGE, REWARD, SUPPORT, COHORT, SCIONS] {
        assert!(
            coverage.events.contains_key(event),
            "OGW games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_oath_of_the_gatewatch_identity_is_supported() {
    let mut ids = BTreeSet::new();
    for (name, oracle) in members(OGW, OGW_MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert_eq!(card.name(), name);
        assert!(card.back_face().is_none(), "unexpected back of {name}");
        assert!(ids.insert(oracle), "duplicate OGW identity for {name}");
    }
}
