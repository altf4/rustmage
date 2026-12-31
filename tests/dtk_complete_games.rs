//! Complete constructed games using only Dragons of Tarkir cards.
use rustmage::*;
use rustmage_core::cards::{
    ActivationGuard, CREATURE_KIND, EffectChoiceKind, Instruction, StatValue, TriggerCondition,
    colors,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/dtk.json");
const DECKS: &str = include_str!("../data/decks/dtk-set.json");
const MEMBERS: usize = 254;

const MORPH: &str = "Morph resolved as an unnamed face-down creature without ward";
const MORPH_HIDDEN: &str = "The opponent saw the face-down spell without its physical identity";
const MEGAMORPH: &str = "Paid Megamorph turned up the same creature and placed a counter";
const DASH: &str = "A dashed creature legally attacked on entry turn and returned to owner's hand";
const BOLSTER: &str = "Bolster placed actual counters on a least-toughness creature";
const BOLSTER_TIE: &str = "Bolster used a choice among tied least-toughness creatures";
const EXPLOIT: &str = "An exact sacrifice caused and settled a distinct exploit payoff";
const REBOUND: &str = "A hand spell was exiled and then resolved from a free upkeep recast";
const FORMIDABLE: &str = "A live Formidable threshold produced its printed boost or haste grant";
const DRAGON_REVEAL: &str = "A paid hand Dragon reveal produced a printed Dragon bonus";
const DRAGON_CONTROL: &str = "A live Dragon at cast independently produced a printed Dragon bonus";
const COMMAND: &str = "Atarka's Command damaged an opponent and boosted an exact creature";
const FACTORY: &str = "A printed ability created an exact DTK factory token";

#[derive(Clone, Copy)]
struct Dashed {
    entrant: ObjectRef,
    owner: Player,
    turn: u32,
    cast: u64,
    attacked: bool,
}

#[derive(Clone, Copy)]
struct Rebounded {
    exiled: ObjectRef,
    cast: u64,
    turn: u32,
    controller: Player,
    accepted: bool,
}

#[derive(Clone, Copy)]
struct DragonCast {
    spell: &'static str,
    cast: u64,
    caster: Player,
    revealed: Option<ObjectRef>,
    controlled: bool,
}

#[derive(Clone, Copy)]
struct Exploited {
    source: ObjectRef,
    victim: ObjectRef,
    trigger: u64,
}

#[derive(Default)]
struct Tarkir {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    attempts: BTreeSet<(&'static str, u32, usize)>,
    dashed: BTreeMap<CardId, Dashed>,
    rebounded: BTreeMap<CardId, Rebounded>,
    exploited: BTreeMap<CardId, Exploited>,
    formidable: BTreeMap<CardId, (ObjectRef, i128)>,
    dragon_reveals: BTreeMap<u64, ObjectRef>,
    orators: BTreeMap<CardId, (ObjectRef, DragonCast)>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn creatures(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects.iter().filter(move |row| {
        row.zone == Zone::Battlefield && row.controller == player && row.kinds & CREATURE_KIND != 0
    })
}

fn active_packet<'a>(view: &'a Observation, action: &Action) -> Option<&'a SpellView> {
    view.resolving.as_ref().or_else(|| {
        matches!(action, Action::Pass)
            .then(|| view.stack.last())
            .flatten()
    })
}

fn finished_packet<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = active_packet(before, action)?;
    (!packet.is_copy
        && after
            .resolving
            .as_ref()
            .is_none_or(|item| item.id != packet.id)
        && after.stack.iter().all(|item| item.id != packet.id))
    .then_some(packet)
}

fn is_exploit_packet(packet: &SpellView) -> bool {
    let StackKind::TriggeredAbility { ability } = packet.kind else {
        return false;
    };
    packet.source_identity().is_some_and(|(_, card)| {
        card.triggers()
            .get(usize::from(ability))
            .is_some_and(|trigger| trigger.program.contains(&Instruction::Exploit))
    })
}

fn is_exploit_payoff(packet: &SpellView, card: Card) -> bool {
    let StackKind::TriggeredAbility { ability } = packet.kind else {
        return false;
    };
    card.triggers()
        .get(usize::from(ability))
        .is_some_and(|trigger| trigger.condition.event() == TriggerCondition::SelfExploits)
}

fn formidable_source(view: &Observation, action: &Action) -> Option<ObjectRef> {
    let (card, ability) = match *action {
        Action::AnnounceActivate { card, ability, .. }
        | Action::BeginActivate { card, ability, .. }
        | Action::Activate { card, ability, .. } => (card, ability),
        _ => return None,
    };
    let source = object(view, card)?;
    // This representative activation is the printed +4/+4 outcome, without
    // also crediting any unrelated use of the signed power guard.
    (source.name == "Atarka Beastbreaker"
        && ability == 0
        && source.card.activation(ability).guard
            == ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8))
    .then_some(source.reference)
}

fn bolster_amount(packet: &SpellView, before: &Observation) -> Option<u64> {
    let (_, card) = packet.source_identity()?;
    Some(match card.name() {
        "Anafenza, Kin-Tree Spirit" | "Sandcrafter Mage" => 1,
        "Dromoka's Gift" => 4,
        "Sunbringer's Touch" => before.players[packet.controller.index()].hand_count as u64,
        _ => return None,
    })
}

fn new_tokens<'a>(
    before: &Observation,
    after: &'a Observation,
    player: Player,
    subtype: &str,
) -> Vec<&'a ObjectView> {
    creatures(after, player)
        .filter(|row| {
            row.is_token() && row.has_subtype(subtype) && exact(before, row.reference).is_none()
        })
        .collect()
}

fn rebound_effect(
    before: &Observation,
    after: &Observation,
    packet: &SpellView,
    name: &str,
) -> Option<Value> {
    if name == "Ojutai's Summons" {
        let monks = new_tokens(before, after, packet.controller, "Djinn");
        let [monk] = monks.as_slice() else {
            return None;
        };
        return Some(json!({"created": monk.reference}));
    }
    if name == "Great Teacher's Decree" {
        return creatures(before, packet.controller).find_map(|old| {
            let new = exact(after, old.reference)?;
            (new.power == old.power + 2 && new.toughness == old.toughness + 1)
                .then_some(json!({"boosted": old.reference}))
        });
    }
    let target = packet.targets.first()?.object?;
    let old = exact(before, target)?;
    let new = exact(after, target)?;
    match name {
        "Artful Maneuver" if new.power == old.power + 2 && new.toughness == old.toughness + 2 => {
            Some(json!({"boosted": target}))
        }
        "Center Soul"
            if (new.keywords.protection_colors() & !old.keywords.protection_colors()) != 0 =>
        {
            Some(json!({"protected": target}))
        }
        "Ojutai's Breath" if !old.tapped && new.tapped => Some(json!({"tapped": target})),
        _ => None,
    }
}

impl Tarkir {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn dragon_result(&mut self, coverage: &mut Coverage, cast: DragonCast, result: Value) {
        let event = match (cast.revealed, cast.controlled) {
            (Some(_), false) => DRAGON_REVEAL,
            (None, true) => DRAGON_CONTROL,
            // A cast with both witnesses cannot prove either independent route.
            _ => return,
        };
        self.note(
            coverage,
            event,
            json!({
                "spell": cast.spell, "cast": cast.cast, "caster": cast.caster,
                "revealed": cast.revealed, "controlled_at_cast": cast.controlled,
                "result": result,
            }),
        );
    }

    fn record_actions(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let attempt = match *action {
            Action::AnnounceMorph { .. } => Some(MORPH),
            Action::BeginMorphFaceUp { .. } => Some(MEGAMORPH),
            Action::AnnounceDash { .. } => Some(DASH),
            _ => None,
        };
        if let Some(event) = attempt {
            self.attempts
                .insert((event, before.turn, before.viewer.index()));
        }
        if let Some(reference) = formidable_source(before, action) {
            let power: i128 = creatures(before, before.viewer).map(|row| row.power).sum();
            assert!(power >= 8, "offered Formidable at signed power {power}");
            self.formidable.insert(reference.card, (reference, power));
            self.attempts
                .insert((FORMIDABLE, before.turn, before.viewer.index()));
        }
        if let Action::ChooseBeholdCost { object: dragon } = *action
            && before.behold_cost.as_ref().is_some_and(|offer| {
                offer.subtype == "Dragon" && offer.candidates.contains(&dragon)
            })
            && let Some(proposal) = &before.announcing
        {
            let chosen = exact(before, dragon).expect("the selecting actor sees the reveal cost");
            assert!(chosen.has_subtype("Dragon"));
            assert_eq!(chosen.zone, Zone::Hand);
            assert_eq!(chosen.owner, before.viewer);
            assert!(after.known_hand.contains(&dragon));
            self.dragon_reveals.insert(proposal.id, dragon);
        }
        if let Action::CastExiledDuringResolution { object, .. } = *action
            && let Some(witness) = self.rebounded.get_mut(&object.card)
            && witness.exiled == object
        {
            assert_eq!(before.step, Step::Upkeep);
            assert_eq!(before.active, witness.controller);
            assert!(before.turn > witness.turn);
            witness.accepted = true;
        }
        if matches!(action, Action::FinishAttackers) {
            for id in &after.attackers {
                if let Some(witness) = self.dashed.get_mut(id)
                    && witness.turn == before.turn
                    && exact(before, witness.entrant)
                        .is_some_and(|row| row.keywords.contains(Keywords::HASTE))
                {
                    witness.attacked = true;
                }
            }
        }
        if matches!(action, Action::PayFaceUp { .. })
            && let Some(payment) = &before.face_up_payment
            && let Some(old) = exact(before, payment.object)
            && let Some(new) = exact(after, payment.object)
            && let Some(hidden) = before
                .face_down_permanents
                .iter()
                .find(|row| row.object == payment.object)
            && hidden.cause == FaceDownCause::Morph
            && hidden.underlying == Some(new.card)
            && new.card.morph_spec().is_some_and(|spec| spec.megamorph)
            && new.counters.plus_one > old.counters.plus_one
            && after
                .face_down_permanents
                .iter()
                .all(|row| row.object != payment.object)
        {
            assert_eq!(new.zone, Zone::Battlefield);
            self.note(coverage, MEGAMORPH, json!({
                "creature": new.name, "incarnation": payment.object,
                "payment": payment.cost, "counters": [old.counters.plus_one, new.counters.plus_one],
            }));
        }
        if let Action::Sacrifice { object: victim } = *action
            && let Some(packet) = before
                .resolving
                .as_ref()
                .filter(|packet| is_exploit_packet(packet))
            && let Some((source, _)) = packet.source_identity()
            && exact(before, victim).is_some_and(|row| row.zone == Zone::Battlefield)
            && object(after, victim.card)
                .is_some_and(|row| row.zone == Zone::Graveyard && row.reference != victim)
        {
            self.exploited.insert(
                source.card,
                Exploited {
                    source,
                    victim,
                    trigger: packet.id,
                },
            );
        }
    }

    fn record_bolster(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Some(packet) = active_packet(before, action) else {
            return;
        };
        let Some(amount) = bolster_amount(packet, before) else {
            return;
        };
        let Some(minimum) = creatures(before, packet.controller)
            .map(|row| row.toughness)
            .min()
        else {
            return;
        };
        let tied: Vec<_> = creatures(before, packet.controller)
            .filter(|row| row.toughness == minimum)
            .collect();
        let (selected, amount) = match (action, before.effect_choice.as_ref()) {
            (Action::ChooseEffectObject { object }, Some(choice))
                if matches!(
                    choice.kind,
                    EffectChoiceKind::CountersOnChosenPermanent { .. }
                ) =>
            {
                assert_eq!(
                    choice.candidates,
                    tied.iter().map(|row| row.reference).collect::<Vec<_>>(),
                );
                let EffectChoiceKind::CountersOnChosenPermanent { amount, .. } = choice.kind else {
                    unreachable!()
                };
                (*object, amount)
            }
            (_, _) if tied.len() == 1 && finished_packet(before, after, action).is_some() => {
                (tied[0].reference, amount)
            }
            _ => return,
        };
        let Some(old) = exact(before, selected) else {
            return;
        };
        let Some(new) = exact(after, selected) else {
            return;
        };
        if amount > 0 && new.counters.plus_one >= old.counters.plus_one + amount {
            assert_eq!(old.toughness, minimum);
            for other in tied.iter().filter(|row| row.reference != selected) {
                assert_eq!(
                    exact(after, other.reference).unwrap().counters.plus_one,
                    other.counters.plus_one
                );
            }
            let details = json!({
                "packet": packet.id, "controller": packet.controller, "recipient": selected,
                "amount": amount, "least_toughness": minimum, "eligible": tied.len(),
            });
            self.note(coverage, BOLSTER, details.clone());
            if tied.len() > 1 {
                self.note(coverage, BOLSTER_TIE, details);
            }
        }
    }

    fn record_spell(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
    ) {
        let Some(cast) = packet.cast else { return };
        let arrival = object(after, source.card);
        let name = card.name();
        if cast.method == CastMethod::Morph
            && let Some(stack_face) = before
                .face_down_spells
                .iter()
                .find(|row| row.object == source && row.cause == FaceDownCause::Morph)
            && let Some(entrant) =
                arrival.filter(|row| row.zone == Zone::Battlefield && row.reference != source)
            && let Some(face) = after
                .face_down_permanents
                .iter()
                .find(|row| row.object == entrant.reference)
        {
            assert_eq!(face.cause, FaceDownCause::Morph);
            assert_eq!((entrant.power, entrant.toughness), (2, 2));
            assert_eq!((entrant.kinds, entrant.colors), (CREATURE_KIND, 0));
            assert!(entrant.name.is_empty());
            assert!(
                entrant
                    .card
                    .triggers()
                    .iter()
                    .all(|trigger| trigger.condition.event() != TriggerCondition::Ward)
            );
            if after.viewer == packet.controller {
                assert!(face.underlying.is_some());
            }
            if before.viewer != packet.controller && stack_face.underlying.is_none() {
                self.note(
                    coverage,
                    MORPH_HIDDEN,
                    json!({
                        "cast": packet.id, "stack": source, "viewer": before.viewer,
                    }),
                );
            }
            self.note(
                coverage,
                MORPH,
                json!({
                    "cast": packet.id, "stack": source, "arrival": entrant.reference,
                    "payment": cast.payment, "stack_viewer": before.viewer,
                    "hidden_from_opponent_on_stack": before.viewer != packet.controller && stack_face.underlying.is_none(),
                    "battlefield_viewer": after.viewer, "battlefield_viewer_knows_card": face.underlying.is_some(),
                }),
            );
        }
        if cast.method == CastMethod::Dash
            && let Some(entrant) =
                arrival.filter(|row| row.zone == Zone::Battlefield && row.reference != source)
            && entrant.keywords.contains(Keywords::HASTE)
        {
            assert!(after.delayed_returns.iter().any(|row| {
                row.returning.object == entrant.reference && row.returning.to_owner_hand
            }));
            self.dashed.insert(
                entrant.id,
                Dashed {
                    entrant: entrant.reference,
                    owner: entrant.owner,
                    turn: after.turn,
                    cast: packet.id,
                    attacked: false,
                },
            );
        }
        if cast.origin == Zone::Hand
            && (card.keywords().contains(Keywords::REBOUND)
                || packet.source_keywords.contains(Keywords::REBOUND))
            && let Some(exile) =
                arrival.filter(|row| row.zone == Zone::Exile && row.reference != source)
        {
            self.rebounded.insert(
                exile.id,
                Rebounded {
                    exiled: exile.reference,
                    cast: packet.id,
                    turn: after.turn,
                    controller: cast.caster,
                    accepted: false,
                },
            );
        }
        if cast.origin == Zone::Exile
            && cast.method == CastMethod::Free
            && cast.payment.iter().all(|&mana| mana == 0)
            && let Some(witness) = self.rebounded.remove(&source.card)
            && witness.accepted
            && witness.exiled != source
            && let Some(row) =
                arrival.filter(|row| row.zone == Zone::Graveyard && row.reference != source)
            && let Some(effect) = rebound_effect(before, after, packet, name)
        {
            self.note(
                coverage,
                REBOUND,
                json!({
                    "spell": name, "hand_cast": witness.cast, "exile": witness.exiled,
                    "free_cast": packet.id, "second_resolution": row.reference,
                    "first_turn": witness.turn, "recast_turn": after.turn, "effect": effect,
                }),
            );
        }
        if cast.beheld == Some(true) || cast.controlled_subtype_at_cast {
            let paid_reveal = self.dragon_reveals.remove(&packet.id);
            if cast.beheld != Some(true) || paid_reveal.is_some() {
                let witness = DragonCast {
                    spell: name,
                    cast: packet.id,
                    caster: cast.caster,
                    revealed: paid_reveal,
                    controlled: cast.controlled_subtype_at_cast,
                };
                if name == "Orator of Ojutai"
                    && let Some(entrant) = arrival
                        .filter(|row| row.zone == Zone::Battlefield && row.reference != source)
                {
                    self.orators
                        .insert(entrant.id, (entrant.reference, witness));
                }
                if name == "Draconic Roar"
                    && let Some(target) = packet.targets.first().and_then(|target| target.object)
                    && let Some(recipient) = exact(before, target)
                {
                    let player = recipient.controller;
                    let old = before.players[player.index()].life;
                    let new = after.players[player.index()].life;
                    if old.checked_sub(new) == Some(3) {
                        self.dragon_result(coverage, witness, json!({"creature": target, "damaged_player": player, "life": [old, new]}));
                    }
                }
            }
        }
        if name == "Atarka's Command" {
            let player = packet.controller.other();
            let lost = before.players[player.index()]
                .life
                .checked_sub(after.players[player.index()].life);
            if lost == Some(3)
                && let Some((old, new)) = creatures(before, packet.controller).find_map(|old| {
                    let new = exact(after, old.reference)?;
                    (new.power == old.power + 1
                        && new.toughness == old.toughness + 1
                        && new.keywords.contains(Keywords::REACH))
                    .then_some((old, new))
                })
            {
                self.note(
                    coverage,
                    COMMAND,
                    json!({
                        "cast": packet.id, "damaged_player": player, "damage": 3,
                        "creature": old.reference, "power": [old.power, new.power],
                        "toughness": [old.toughness, new.toughness],
                    }),
                );
            }
        }
        if name == "Ojutai's Summons" {
            let monks = new_tokens(before, after, packet.controller, "Djinn");
            if let [monk] = monks.as_slice() {
                assert!(monk.has_subtype("Monk"));
                assert_eq!(
                    (monk.power, monk.toughness, monk.colors),
                    (2, 2, colors::BLUE)
                );
                assert!(monk.keywords.contains(Keywords::FLYING));
                self.note(
                    coverage,
                    FACTORY,
                    json!({"spell": name, "cast": packet.id, "token": monk.reference}),
                );
            }
        }
    }

    fn record_ability(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
    ) {
        if packet.kind == StackKind::DelayedReturn
            && let Some(link) = packet
                .return_link
                .as_ref()
                .filter(|link| link.to_owner_hand)
            && let Some(witness) = self.dashed.remove(&link.object.card)
            && witness.entrant == link.object
            && witness.attacked
            && exact(before, witness.entrant).is_some_and(|row| row.zone == Zone::Battlefield)
            && after.players[witness.owner.index()].hand_count
                == before.players[witness.owner.index()].hand_count + 1
        {
            assert_eq!(before.step, Step::End);
            if let Some(returned) = object(after, link.object.card) {
                assert_eq!((returned.zone, returned.owner), (Zone::Hand, witness.owner));
                assert_ne!(returned.reference, witness.entrant);
            }
            self.note(coverage, DASH, json!({
                "cast": witness.cast, "creature": witness.entrant, "return": packet.id,
                "owner": witness.owner, "attack_turn": witness.turn, "end_step_turn": before.turn,
            }));
        }
        if matches!(packet.kind, StackKind::ActivatedAbility { ability: 0 })
            && card.name() == "Atarka Beastbreaker"
            && let Some((start, signed_power)) = self.formidable.remove(&source.card)
            && source == start
            && let (Some(old), Some(new)) = (exact(before, source), exact(after, source))
            && new.power == old.power + 4
            && new.toughness == old.toughness + 4
        {
            self.note(coverage, FORMIDABLE, json!({
                "ability": packet.id, "source": source, "signed_power_on_activation": signed_power,
                "power": [old.power, new.power], "toughness": [old.toughness, new.toughness],
            }));
        }
        if card.name() == "Surrak, the Hunt Caller"
            && matches!(packet.kind, StackKind::TriggeredAbility { .. })
            && let Some(target) = packet.targets.first().and_then(|bound| bound.object)
            && let (Some(old), Some(new)) = (exact(before, target), exact(after, target))
            && old.summoning_sick
            && !old.keywords.contains(Keywords::HASTE)
            && new.keywords.contains(Keywords::HASTE)
        {
            let power: i128 = creatures(before, packet.controller)
                .map(|row| row.power)
                .sum();
            assert!(power >= 8);
            self.note(
                coverage,
                FORMIDABLE,
                json!({
                    "ability": packet.id, "source": source, "signed_power_at_resolution": power,
                    "haste_recipient": target,
                }),
            );
        }
        if card.name() == "Orator of Ojutai"
            && matches!(packet.kind, StackKind::TriggeredAbility { .. })
            && let Some((entrant, cast)) = self.orators.remove(&source.card)
            && entrant == source
        {
            let player = packet.controller.index();
            if after.players[player].cards_drawn_this_turn
                == before.players[player].cards_drawn_this_turn + 1
            {
                self.dragon_result(
                    coverage,
                    cast,
                    json!({"entrant": entrant, "draw_ability": packet.id}),
                );
            }
        }
        if is_exploit_payoff(packet, card)
            && let Some(witness) = self.exploited.remove(&source.card)
            && witness.source == source
        {
            let player = packet.controller.index();
            let opponent = packet.controller.other().index();
            let zombies = (card.name() == "Rakshasa Gravecaller")
                .then(|| new_tokens(before, after, packet.controller, "Zombie"));
            let outcome = match card.name() {
                "Qarsi Sadist"
                    if before.players[opponent]
                        .life
                        .checked_sub(after.players[opponent].life)
                        == Some(2)
                        && after.players[player]
                            .life
                            .checked_sub(before.players[player].life)
                            == Some(2) =>
                {
                    Some(json!({"life_drained": 2}))
                }
                "Vulturous Aven"
                    if after.players[player].cards_drawn_this_turn
                        == before.players[player].cards_drawn_this_turn + 2 =>
                {
                    Some(json!({"cards_drawn": 2}))
                }
                "Rakshasa Gravecaller" if zombies.as_ref().is_some_and(|rows| rows.len() == 2) => {
                    let rows = zombies.unwrap();
                    for row in &rows {
                        assert_eq!(
                            (row.power, row.toughness, row.colors),
                            (2, 2, colors::BLACK)
                        );
                    }
                    let ids = rows.iter().map(|row| row.reference).collect::<Vec<_>>();
                    self.note(
                        coverage,
                        FACTORY,
                        json!({"ability": packet.id, "tokens": ids}),
                    );
                    Some(json!({"zombies": ids}))
                }
                _ => None,
            };
            if let Some(outcome) = outcome {
                self.note(
                    coverage,
                    EXPLOIT,
                    json!({
                        "name": card.name(), "source": source, "sacrifice": witness.victim,
                        "exploit_trigger": witness.trigger, "payoff": packet.id, "outcome": outcome,
                    }),
                );
            }
        }
    }
}

impl Mechanics for Tarkir {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.seen.contains(event);
        let fresh = |event| {
            missing(event)
                && !self
                    .attempts
                    .contains(&(event, before.turn, before.viewer.index()))
        };
        if let Some(proposal) = &before.announcing
            && let Some((_, card)) = proposal.source_identity()
        {
            if card.name() == "Surrak, the Hunt Caller"
                && missing(FORMIDABLE)
                && let Some(index) = actions.iter().position(|action| {
                    matches!(action, Action::ChooseTarget { target: Target::Card(id) }
                        if object(before, *id).is_some_and(|row| row.summoning_sick && !row.keywords.contains(Keywords::HASTE)))
                })
            {
                return Some(index);
            }
            if card.name() == "Atarka's Command"
                && missing(COMMAND)
                && creatures(before, before.viewer).next().is_some()
            {
                if let Some(mode) = actions
                    .iter()
                    .position(|action| matches!(action, Action::ChooseMode { mode: 4 }))
                {
                    return Some(mode);
                }
            }
            if card
                .reveal_hand_subtype_or_pay()
                .is_some_and(|cost| cost.subtype == "Dragon")
            {
                let controls_dragon = before.objects.iter().any(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == before.viewer
                        && row.has_subtype("Dragon")
                });
                let proposed = if !controls_dragon && missing(DRAGON_REVEAL) {
                    Some(true)
                } else if controls_dragon && missing(DRAGON_CONTROL) {
                    Some(false)
                } else {
                    None
                };
                if let Some(pay) = proposed
                    && let Some(index) = actions
                        .iter()
                        .position(|action| *action == (Action::ChooseCastBehold { pay }))
                {
                    return Some(index);
                }
            }
        }
        if fresh(MEGAMORPH)
            && let Some(index) = actions
                .iter()
                .position(|action| matches!(action, Action::BeginMorphFaceUp { .. }))
        {
            return Some(index);
        }
        actions.iter().position(|action| match *action {
            Action::AnnounceMorph { .. } => {
                fresh(MORPH)
                    || missing(MEGAMORPH)
                        && !self
                            .attempts
                            .contains(&(MORPH, before.turn, before.viewer.index()))
            }
            Action::AnnounceDash { .. } => fresh(DASH),
            Action::CastExiledDuringResolution { object, .. } => {
                missing(REBOUND)
                    && self
                        .rebounded
                        .get(&object.card)
                        .is_some_and(|row| row.exiled == object)
            }
            Action::Sacrifice { object }
                if missing(EXPLOIT) && before.resolving.as_ref().is_some_and(is_exploit_packet) =>
            {
                exact(before, object)
                    .is_some_and(|row| row.power <= 1 || row.name == "Palace Familiar")
            }
            _ => fresh(FORMIDABLE) && formidable_source(before, action).is_some(),
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_actions(coverage, before, after, action);
        self.record_bolster(coverage, before, after, action);
        let Some(packet) = finished_packet(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if packet.kind == StackKind::Spell {
            self.record_spell(coverage, before, after, packet, source, card);
        } else {
            self.record_ability(coverage, before, after, packet, source, card);
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn dragons_of_tarkir_complete_games_exercise_its_mechanics() {
    let allowed = members(SET, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<Tarkir>("dtk", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        MORPH,
        MORPH_HIDDEN,
        MEGAMORPH,
        DASH,
        BOLSTER,
        EXPLOIT,
        REBOUND,
        FORMIDABLE,
        DRAGON_REVEAL,
        DRAGON_CONTROL,
        COMMAND,
        FACTORY,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_dragons_of_tarkir_identity_is_supported() {
    for (name, oracle) in members(SET, MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
