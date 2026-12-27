//! Constructed Ravnica Allegiance games with exact, observed mechanic receipts.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/rna.json");
const DECKS: &str = include_str!("../data/decks/rna-set-only.json");
const MEMBER_COUNT: usize = 268;

const ADDENDUM: &str = "Sphinx's Insight drew two cards and gained two life after Addendum";
const AFTERLIFE: &str = "Afterlife created the exact white and black flying Spirit";
const KNIGHT: &str = "Knight of Sorrows dealt blocking damage to two distinct attackers";
const EYES: &str = "Eyes Everywhere and another nonland permanent exchanged controllers";
const SPHINX: &str = "Sphinx of Foresight was publicly revealed from the opening hand";
const PRIVATE_LIBRARY: &str = "An RNA spell or trigger offered a private library decision";
const ADAPT: &str = "Adapt put counters on its exact creature";
const RIOT: &str = "Riot made its exact creature enter with a counter or haste";
const SPECTACLE: &str = "A spell was cast and paid using its Spectacle cost";

#[derive(Default)]
struct RnaMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    knight_damage: Option<(ObjectRef, [ObjectRef; 2], [u128; 2], Step)>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn permanent(view: &Observation, exact: ObjectRef) -> Option<&ObjectView> {
    object(view, exact.card)
        .filter(|object| object.reference == exact && object.zone == Zone::Battlefield)
}

fn named(view: &Observation, id: CardId, name: &str) -> bool {
    object(view, id).is_some_and(|object| object.card.name() == name)
}

fn cast_card(action: &Action) -> Option<CardId> {
    match action {
        Action::Cast { card, .. }
        | Action::AnnounceCast { card }
        | Action::BeginCast { card, .. } => Some(*card),
        _ => None,
    }
}

fn attacking_knight(view: &Observation, action: &Action) -> bool {
    match action {
        Action::Attack { card }
        | Action::AttackPlaneswalker { card, .. }
        | Action::AttackBattle { card, .. } => named(view, *card, "Knight of Sorrows"),
        _ => false,
    }
}

fn opposing_permanent(view: &Observation, id: CardId) -> bool {
    object(view, id)
        .is_some_and(|object| object.zone == Zone::Battlefield && object.controller != view.viewer)
}

fn damage_amount(view: &Observation, source: ObjectRef, recipient: ObjectRef) -> u128 {
    view.permanent_damage_history
        .iter()
        .filter(|row| row.source == source && row.recipient == recipient)
        .map(|row| row.amount)
        .sum()
}

fn resolving<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let top = before.stack.last()?;
        (matches!(action, Action::Pass) && after.stack.iter().all(|item| item.id != top.id))
            .then_some(top)
    })
}

fn is_adapt(card: Card) -> bool {
    matches!(
        card.name(),
        "Aeromunculus"
            | "Benthic Biomancer"
            | "Growth-Chamber Guardian"
            | "Incubation Druid"
            | "Pteramander"
            | "Sauroform Hybrid"
            | "Sharktocrab"
            | "Skitter Eel"
            | "Zegana, Utopian Speaker"
    )
}

impl RnaMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        self.events.insert(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
        coverage.note(event);
    }

    fn choose_knight_block(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if self.events.contains(KNIGHT) {
            return None;
        }
        actions.iter().position(|action| {
            match action {
            Action::Block { blocker, .. } if named(view, *blocker, "Knight of Sorrows") => {
                view.blocks.iter().any(|(current, _)| current == blocker)
                    || actions.iter().filter(|other| {
                        matches!(other, Action::Block { blocker: other, .. } if other == blocker)
                    }).take(2).count() == 2
            }
            _ => false,
        }
        })
    }
}

impl Mechanics for RnaMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        if let Some(index) = self.choose_knight_block(before, actions) {
            return Some(index);
        }
        if let Some(range) = before.damage_assignment
            && named(before, range.source.card, "Knight of Sorrows")
            && !self.events.contains(KNIGHT)
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::AssignDamage { amount, .. } if *amount > 0 && *amount < range.maximum)
            })
        {
            return Some(index);
        }

        if !self.events.contains(KNIGHT)
            && before.step == Step::Attackers
            && actions
                .iter()
                .any(|action| attacking_knight(before, action))
        {
            let (indices, choices): (Vec<_>, Vec<_>) = actions
                .iter()
                .enumerate()
                .filter(|(_, action)| !attacking_knight(before, action))
                .map(|(index, action)| (index, action.clone()))
                .unzip();
            return indices
                .get(policy::smoke_index_from_observation(before, &choices))
                .copied();
        }

        let main =
            before.active == before.viewer && matches!(before.step, Step::Main1 | Step::Main2);
        let announcing_eyes = before.announcing.as_ref().is_some_and(|item| {
            matches!(item.kind, StackKind::ActivatedAbility { .. })
                && item
                    .source_identity()
                    .is_some_and(|(_, card)| card.name() == "Eyes Everywhere")
        });
        actions.iter().position(|action| match action {
            Action::RevealOpeningHand { .. } => true,
            Action::ChooseSpellCost { cost } => before
                .cost_choices
                .iter()
                .any(|choice| choice.index == *cost && choice.spectacle),
            Action::ChooseTarget {
                target: Target::Card(id),
            } => announcing_eyes && !self.events.contains(EYES) && opposing_permanent(before, *id),
            Action::Activate {
                card,
                target: Some(Target::Card(id)),
                ..
            } => {
                !self.events.contains(EYES)
                    && named(before, *card, "Eyes Everywhere")
                    && opposing_permanent(before, *id)
            }
            Action::AnnounceActivate { card, ability, .. }
            | Action::BeginActivate { card, ability, .. } => {
                object(before, *card).is_some_and(|source| {
                    let eyes = source.card.name() == "Eyes Everywhere"
                        && !self.events.contains(EYES)
                        && before.objects.iter().any(|other| {
                            other.zone == Zone::Battlefield
                                && other.controller != before.viewer
                                && other.kinds & 2 == 0
                        });
                    let adapt = !self.events.contains(ADAPT)
                        && source.counters.plus_one == 0
                        && is_adapt(source.card)
                        && *ability == u16::from(source.card.name() == "Incubation Druid");
                    eyes || adapt
                })
            }
            _ => cast_card(action).is_some_and(|id| {
                (!self.events.contains(EYES) && named(before, id, "Eyes Everywhere"))
                    || (main
                        && !self.events.contains(ADDENDUM)
                        && named(before, id, "Sphinx's Insight"))
                    || (main
                        && !self.events.contains(KNIGHT)
                        && named(before, id, "Knight of Sorrows"))
            }),
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::RevealOpeningHand { object: revealed } = action {
            assert!(named(before, revealed.card, "Sphinx of Foresight"));
            assert!(after.known_hand.contains(revealed));
            self.note(
                coverage,
                SPHINX,
                json!({ "player": before.viewer, "revealed": revealed }),
            );
        }
        if let Action::ChooseEntryRiot { counter } = action
            && let Some(choice) = before.entry_riot
            && let Some(entrant) = object(after, choice.entrant.card).filter(|entrant| {
                entrant.zone == Zone::Battlefield && entrant.reference != choice.entrant
            })
            && (if *counter {
                entrant.counters.plus_one > 0
            } else {
                entrant.keywords.contains(Keywords::HASTE)
            })
        {
            self.note(
                coverage,
                RIOT,
                json!({ "object": entrant.reference, "counter": counter }),
            );
        }
        if let Action::AssignDamage { amount, .. } = action
            && let Some(range) = before.damage_assignment
            && named(before, range.source.card, "Knight of Sorrows")
            && *amount > 0
            && *amount < range.maximum
        {
            let recipients: Vec<_> = before
                .blocks
                .iter()
                .filter(|(blocker, _)| *blocker == range.source.card)
                .filter_map(|(_, attacker)| {
                    object(before, *attacker).map(|object| object.reference)
                })
                .collect();
            if let [first, second] = recipients.as_slice() {
                let targets = [*first, *second];
                self.knight_damage = Some((
                    range.source,
                    targets,
                    targets.map(|target| damage_amount(before, range.source, target)),
                    before.step,
                ));
            }
        }
        if let Some((knight, attackers, previous, step)) = self.knight_damage {
            let damage = attackers.map(|attacker| damage_amount(after, knight, attacker));
            if damage.iter().zip(previous).all(|(new, old)| *new > old) {
                self.note(
                    coverage,
                    KNIGHT,
                    json!({
                        "knight": knight, "attackers": attackers,
                        "damage": [damage[0] - previous[0], damage[1] - previous[1]],
                    }),
                );
                self.knight_damage = None;
            } else if after.step != step {
                self.knight_damage = None;
            }
        }

        for spell in &after.stack {
            if let Some(cast) = spell.cast
                && cast.spectacle
                && !spell.is_copy
                && !before.stack.iter().any(|earlier| earlier.id == spell.id)
            {
                assert!(before.players[cast.caster.other().index()].life_lost_this_turn > 0);
                assert!(cast.payment.iter().any(|amount| *amount != 0));
                self.note(
                    coverage,
                    SPECTACLE,
                    json!({ "packet": spell.id, "caster": cast.caster }),
                );
            }
        }

        let Some(packet) = resolving(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let player = packet.controller;
        if matches!(
            card.name(),
            "Shimmer of Possibility" | "Sphinx of Foresight"
        ) && (before.library_choice.is_some()
            || before
                .library_selection
                .as_ref()
                .is_some_and(|choice| !choice.public))
            && !self.events.contains(PRIVATE_LIBRARY)
        {
            assert_eq!(before.viewer, player);
            self.note(
                coverage,
                PRIVATE_LIBRARY,
                json!({ "packet": packet.id, "player": player }),
            );
        }

        if card.name() == "Sphinx's Insight"
            && packet
                .cast
                .is_some_and(|cast| cast.cast_during_casters_main_phase)
            && after.players[player.index()].life >= before.players[player.index()].life + 2
            && after.players[player.index()].hand_count
                == before.players[player.index()].hand_count + 2
        {
            self.note(
                coverage,
                ADDENDUM,
                json!({ "packet": packet.id, "player": player }),
            );
        }

        if matches!(packet.kind, StackKind::TriggeredAbility { .. })
            && matches!(
                card.name(),
                "Imperious Oligarch"
                    | "Knight of Sorrows"
                    | "Ministrant of Obligation"
                    | "Orzhov Enforcer"
                    | "Tithe Taker"
            )
        {
            for spirit in after.objects.iter().filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.card == Card::from_catalogue_id(5477)
                    && permanent(before, object.reference).is_none()
            }) {
                assert_eq!(spirit.colors, 5);
                assert!(spirit.keywords.contains(Keywords::FLYING));
                self.note(
                    coverage,
                    AFTERLIFE,
                    json!({
                        "packet": packet.id, "source": source, "spirit": spirit.reference
                    }),
                );
            }
        }

        if let StackKind::ActivatedAbility { ability } = packet.kind {
            if is_adapt(card)
                && ability == u16::from(card.name() == "Incubation Druid")
                && let (Some(old), Some(new)) =
                    (permanent(before, source), permanent(after, source))
                && old.counters.plus_one == 0
                && new.counters.plus_one > 0
            {
                self.note(
                    coverage,
                    ADAPT,
                    json!({ "packet": packet.id, "creature": source }),
                );
            }
            if card.name() == "Eyes Everywhere"
                && let Some(bound) = packet.targets.first()
                && let Target::Card(id) = bound.target
                && let Some(old_source) = permanent(before, source)
                && let Some(new_source) = permanent(after, source)
                && let Some(old_target) = object(before, id)
                && let Some(new_target) = permanent(after, old_target.reference)
                && old_source.controller != old_target.controller
                && old_source.controller == new_target.controller
                && old_target.controller == new_source.controller
            {
                self.note(
                    coverage,
                    EYES,
                    json!({
                        "packet": packet.id, "source": source, "target": new_target.reference
                    }),
                );
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn ravnica_allegiance_complete_games_exercise_five_guilds_and_set_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<RnaMechanics>("rna", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        ADDENDUM,
        AFTERLIFE,
        KNIGHT,
        EYES,
        SPHINX,
        PRIVATE_LIBRARY,
        ADAPT,
        RIOT,
        SPECTACLE,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "RNA games did not exercise {event}"
        );
    }
}

#[test]
fn every_ravnica_allegiance_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
