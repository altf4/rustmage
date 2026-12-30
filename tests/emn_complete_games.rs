//! Causal receipts from complete Eldritch Moon constructed games.
use rustmage::*;
use rustmage_core::cards::{Effect, Instruction, ManaCost, StaticAbilityFragment, TargetPlan};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const EMN: &str = include_str!("../data/sets/emn.json");
const KLD: &str = include_str!("../data/sets/kld.json");
const DECKS: &str = include_str!("../data/decks/emn-set-with-basics.json");
const EMN_IDENTITIES: usize = 208;
const EMN_PHYSICAL_CARDS: usize = 205;
const BASIC_LANDS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
const MELD_FACES: [&str; 3] = [
    "Brisela, Voice of Nightmares",
    "Chittering Host",
    "Hanweir, the Writhing Township",
];

const EMERGE: &str = "Emerge sacrificed the declared creature and reduced the actual payment";
const ESCALATE: &str = "Escalate paid for multiple distinct target groups on a committed spell";
const MADNESS: &str = "An exact discarded card was cast from exile for its Madness cost";
const TRANSFORM: &str = "A resolving spell or ability changed an exact permanent to its back face";
const MELD: &str = "Two owned and controlled physical permanents became the recorded meld result";
const DELIRIUM: &str = "Four graveyard card types enabled a visible Delirium bonus";

struct EmergeDeclaration {
    spell: ObjectRef,
    donor: ObjectRef,
    donor_token: bool,
    caster: Player,
    mana_value: u64,
    printed: ManaCost,
}

struct MadnessDiscard {
    hand: ObjectRef,
    exile: ObjectRef,
    card: Card,
    player: Player,
    accepted_price: Option<ManaCost>,
}

#[derive(Default)]
struct EldritchMoonMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    emerge: Option<EmergeDeclaration>,
    madness: BTreeMap<CardId, MadnessDiscard>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn mana_total(mana: Mana) -> u64 {
    mana.into_iter().map(u64::from).sum()
}

fn paid_cost(cast: CastInfo, colored: Mana, generic: u32) -> bool {
    mana_total(cast.payment) == mana_total(colored) + u64::from(generic)
        && cast
            .payment
            .iter()
            .zip(colored)
            .all(|(&paid, need)| paid >= need)
}

fn emerge_cost(card: Card) -> Option<ManaCost> {
    card.static_fragments()
        .find_map(|fragment| match *fragment {
            StaticAbilityFragment::Emerge(mana) => Some(mana),
            _ => None,
        })
}

fn escalate_cost(name: &str) -> Option<u32> {
    match name {
        "Blessed Alliance" => Some(2),
        "Borrowed Hostility" => Some(3),
        "Collective Defiance" => Some(1),
        "Collective Brutality" => Some(0),
        _ => None,
    }
}

fn target_groups(card: Card, mode: u16) -> usize {
    let Effect::Modal(modes) = card.effect() else {
        return 0;
    };
    modes
        .get(usize::from(mode))
        .map_or(0, |choice| match choice.targets {
            TargetPlan::Groups(groups) => groups.iter().filter(|rule| rule.max != 0).count(),
            TargetPlan::Single(group) => usize::from(group.max != 0),
        })
}

fn madness_mana(name: &str) -> Option<u32> {
    match name {
        "Alchemist's Greeting" | "Stromkirk Occultist" => Some(2),
        "Insatiable Gorgers" => Some(4),
        _ => None,
    }
}

fn graveyard_types(view: &Observation, player: Player) -> u16 {
    view.objects
        .iter()
        .filter(|row| row.zone == Zone::Graveyard && row.owner == player)
        .fold(0, |types, row| types | row.card.kind_mask())
}

fn meld_partner(name: &str) -> Option<&'static str> {
    match name {
        "Graf Rats" => Some("Midnight Scavengers"),
        "Midnight Scavengers" => Some("Graf Rats"),
        "Hanweir Garrison" => Some("Hanweir Battlements"),
        "Hanweir Battlements" => Some("Hanweir Garrison"),
        "Gisela, the Broken Blade" => Some("Bruna, the Fading Light"),
        "Bruna, the Fading Light" => Some("Gisela, the Broken Blade"),
        _ => None,
    }
}

fn owned_permanent(view: &Observation, player: Player, name: &str) -> Option<ObjectRef> {
    view.objects
        .iter()
        .find(|row| {
            row.zone == Zone::Battlefield
                && row.owner == player
                && row.controller == player
                && row.name() == name
        })
        .map(|row| row.reference)
}

fn discard_card(before: &Observation, action: &Action) -> Option<Card> {
    let candidate = match *action {
        Action::ChooseAdditionalCost { object } | Action::ChooseEffectObject { object } => {
            exact(before, object)
        }
        Action::Discard { card } => object(before, card),
        _ => None,
    };
    candidate
        .filter(|row| row.zone == Zone::Hand)
        .map(|row| row.card)
}

fn madness_affordable(before: &Observation, card: Card) -> bool {
    let Some(needed) = madness_mana(card.name()) else {
        return false;
    };
    let lands = before.objects.iter().filter(|row| {
        row.zone == Zone::Battlefield
            && row.controller == before.viewer
            && row.card.is_land()
            && !row.tapped
    });
    let mana = before.players[before.viewer.index()].mana;
    let red = mana[3] != 0 || lands.clone().any(|land| land.name() == "Mountain");
    red && mana_total(mana) + lands.count() as u64 >= u64::from(needed)
}

impl EldritchMoonMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_emerge(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::AnnounceEmerge {
            object, sacrifice, ..
        } = *action
            && let Some(spell) = exact(before, object)
            && let Some(donor) = exact(before, sacrifice)
            && donor.zone == Zone::Battlefield
            && donor.controller == before.viewer
            && donor.is_creature()
            && let Some(printed) = emerge_cost(spell.card)
        {
            self.emerge = Some(EmergeDeclaration {
                spell: object,
                donor: sacrifice,
                donor_token: donor.is_token(),
                caster: before.viewer,
                mana_value: after
                    .cast_costs
                    .as_ref()
                    .and_then(|costs| costs.emerge_mana_value)
                    .unwrap_or_else(|| donor.card.fixed_mana_value()),
                printed,
            });
        }
        let Some(declared) = &self.emerge else {
            return;
        };
        let Some((packet, source, definition, cast)) = after.stack.iter().find_map(|packet| {
            let cast = packet.cast?;
            let (source, definition) = packet.source_identity()?;
            (packet.kind == StackKind::Spell
                && !packet.is_copy
                && source.card == declared.spell.card
                && source != declared.spell
                && cast.caster == declared.caster
                && cast.printed_mana_alternative == Some(declared.printed))
            .then_some((packet, source, definition, cast))
        }) else {
            return;
        };
        let donor_left = object(after, declared.donor.card).map_or(declared.donor_token, |row| {
            row.reference != declared.donor
                && matches!(row.zone, Zone::Graveyard | Zone::Exile | Zone::Outside)
        });
        let reduction = declared.mana_value.min(u64::from(declared.printed.generic)) as u32;
        if donor_left
            && reduction != 0
            && paid_cost(
                cast,
                declared.printed.colored,
                declared.printed.generic - reduction,
            )
            && packet.mana_value() == definition.fixed_mana_value()
        {
            let details = json!({
                "packet": packet.id, "name": definition.name(), "origin": declared.spell,
                "spell": source, "donor": declared.donor, "donor_mana_value": declared.mana_value,
                "printed_alternative": declared.printed, "payment": cast.payment,
                "spell_mana_value": packet.mana_value(),
            });
            self.note(coverage, EMERGE, details);
        }
        self.emerge = None;
    }

    fn record_escalate(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let Some((proposal, definition, selected)) = before
            .announcing
            .as_ref()
            .and_then(|packet| Some((packet.id, packet.source_identity()?.1, packet.mode?)))
        else {
            return;
        };
        let Some(per_additional_mode) = escalate_cost(definition.name()) else {
            return;
        };
        let Some(packet) = after.stack.iter().find(|packet| packet.id == proposal) else {
            return;
        };
        let groups: BTreeSet<_> = packet.targets.iter().map(|target| target.group).collect();
        let modes = target_groups(definition, selected);
        if packet.mode != Some(selected) || modes < 2 || groups.len() < 2 {
            return;
        }
        let Some(cast) = packet.cast else {
            return;
        };
        let scaled = per_additional_mode * (modes as u32 - 1);
        let cost_verified = if per_additional_mode == 0 {
            packet.paid_additional_cost.as_ref().is_some_and(|payment| {
                payment.selected == modes as u64 - 1
                    && payment.count == payment.selected
                    && payment.discarded_kinds.is_some()
            })
        } else {
            let generic_paid = definition.tiered_costs().and_then(|costs| {
                let base = costs.iter().map(|cost| cost.generic).min()?;
                Some(costs.get(usize::from(selected))?.generic == base + scaled)
            });
            generic_paid == Some(true)
                && mana_total(cast.payment) == definition.fixed_mana_value() + u64::from(scaled)
        };
        if cost_verified {
            self.note(coverage, ESCALATE, json!({
                "packet": proposal, "name": definition.name(), "mode": selected, "targets": packet.targets,
                "mana_paid": cast.payment, "additional_cost": packet.paid_additional_cost,
            }));
        }
    }

    fn record_madness(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        for prior in before
            .objects
            .iter()
            .filter(|row| row.zone == Zone::Hand && madness_mana(row.name()).is_some())
        {
            if let Some(row) = object(after, prior.id).filter(|row| {
                row.zone == Zone::Exile
                    && row.reference != prior.reference
                    && row.card == prior.card
            }) {
                self.madness.insert(
                    row.id,
                    MadnessDiscard {
                        hand: prior.reference,
                        exile: row.reference,
                        card: prior.card,
                        player: prior.owner,
                        accepted_price: None,
                    },
                );
            }
        }
        if let Action::CastExiledDuringResolution { object, .. } = *action
            && let Some(discard) = self.madness.get_mut(&object.card)
            && object == discard.exile
            && before.viewer == discard.player
            && let Some(offer) = &before.resolution_free_casts
            && offer.origin == Zone::Exile
            && offer.remaining.contains(&object)
        {
            discard.accepted_price = offer.alternative_cost;
        }
        for packet in &after.stack {
            let (Some(cast), Some((source, card))) = (packet.cast, packet.source_identity()) else {
                continue;
            };
            let Some(discard) = self.madness.get(&source.card) else {
                continue;
            };
            let Some(price) = discard.accepted_price else {
                continue;
            };
            if packet.kind == StackKind::Spell
                && !packet.is_copy
                && cast.method == CastMethod::Madness
                && cast.origin == Zone::Exile
                && cast.caster == discard.player
                && source != discard.exile
                && card == discard.card
                && paid_cost(cast, price.colored, price.generic)
            {
                let details = json!({
                    "packet": packet.id, "name": card.name(), "hand": discard.hand,
                    "exile": discard.exile, "spell": source, "price": price, "paid": cast.payment,
                });
                self.madness.remove(&source.card);
                self.note(coverage, MADNESS, details);
            }
        }
    }

    fn record_transform(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let Some(packet) = before.resolving.as_ref().or_else(|| before.stack.last()) else {
            return;
        };
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        for front in before
            .objects
            .iter()
            .filter(|row| row.zone == Zone::Battlefield)
        {
            if let Some(back) = exact(after, front.reference)
                && back.zone == Zone::Battlefield
                && front.card.back_face() == Some(back.card)
                && (source == front.reference
                    || definition.name() == "Waxing Moon"
                        && packet
                            .targets
                            .iter()
                            .any(|target| target.object == Some(front.reference)))
            {
                self.note(coverage, TRANSFORM, json!({
                    "packet": packet.id, "source": definition.name(), "permanent": front.reference,
                    "before_face": front.name(), "after_face": back.name(),
                }));
                break;
            }
        }
    }

    fn record_meld(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        for meld in &after.melded_permanents {
            if before
                .melded_permanents
                .iter()
                .any(|old| old.object == meld.object)
            {
                continue;
            }
            let Some(result) =
                exact(after, meld.object).filter(|row| MELD_FACES.contains(&row.name()))
            else {
                continue;
            };
            let first = object(before, meld.object.card).filter(|row| {
                row.zone == Zone::Battlefield
                    && row.card == meld.front_cards[0]
                    && row.owner == result.controller
                    && row.controller == result.controller
                    && row.reference != meld.object
            });
            let second = before.objects.iter().find(|row| {
                row.zone == Zone::Battlefield
                    && row.card == meld.front_cards[1]
                    && row.owner == result.controller
                    && row.controller == result.controller
                    && exact(after, row.reference)
                        .is_none_or(|later| later.zone != Zone::Battlefield)
            });
            if let (Some(first), Some(second)) = (first, second) {
                self.note(coverage, MELD, json!({
                    "first": first.reference, "second": second.reference,
                    "front_cards": meld.front_cards, "result": result.reference, "result_name": result.name(),
                }));
                break;
            }
        }
    }

    fn record_delirium(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for player in [Player::P0, Player::P1] {
            let lower = graveyard_types(before, player);
            let upper = graveyard_types(after, player);
            if upper.count_ones() < 4 {
                continue;
            }
            let resolving = before.resolving.as_ref().or_else(|| before.stack.last());
            if let Some(packet) = resolving
                && let Some((source, definition)) = packet.source_identity()
                && definition.name() == "Mournwillow"
                && matches!(packet.kind, StackKind::TriggeredAbility { .. })
                && packet.controller == player
                && before.blocker_power_ceiling_by_controller_this_turn != Some([Some(2); 2])
                && after.blocker_power_ceiling_by_controller_this_turn == Some([Some(2); 2])
            {
                self.note(coverage, DELIRIUM, json!({
                    "source": source, "name": definition.name(), "packet": packet.id,
                    "player": player, "graveyard_types": upper,
                    "resulting_blocker_ceilings": after.blocker_power_ceiling_by_controller_this_turn,
                }));
                return;
            }
            for dryad in after.objects.iter().filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == player
                    && row.name() == "Gnarlwood Dryad"
            }) {
                let crossing = lower.count_ones() < 4
                    && exact(before, dryad.reference).is_some_and(|prior| {
                        prior.zone == Zone::Battlefield
                            && prior.controller == player
                            && prior.counters == dryad.counters
                            && prior.power + 2 == dryad.power
                            && prior.toughness + 2 == dryad.toughness
                    });
                let entering = resolving.is_some_and(|packet| {
                    packet.kind == StackKind::Spell
                        && packet.source_identity().is_some_and(|(source, card)| {
                            source.card == dryad.id
                                && source != dryad.reference
                                && card == dryad.card
                        })
                        && dryad.power == 3
                        && dryad.toughness == 3
                        && dryad.counters.is_empty()
                });
                if crossing || entering {
                    self.note(coverage, DELIRIUM, json!({
                        "source": dryad.reference, "name": dryad.name(), "player": player,
                        "prior_graveyard_types": lower, "graveyard_types": upper,
                        "crossed_threshold": crossing, "power": dryad.power, "toughness": dryad.toughness,
                    }));
                    return;
                }
            }
        }
    }
}

impl Mechanics for EldritchMoonMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        if missing(MADNESS) {
            if let Some(index) = actions.iter().position(|action| {
                matches!(*action, Action::CastExiledDuringResolution { object, .. }
                    if self.madness.get(&object.card).is_some_and(|record| record.exile == object))
            }) {
                return Some(index);
            }
            if let Some(index) = actions.iter().position(|action| {
                discard_card(before, action).is_some_and(|card| madness_affordable(before, card))
            }) {
                return Some(index);
            }
        }

        if let Some((_, definition)) = before
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
        {
            if missing(ESCALATE) && escalate_cost(definition.name()).is_some() {
                // Use the legal printed mode's group structure rather than assuming
                // particular ordinals for the two- and three-mode combinations.
                if let Some((index, _)) = actions
                    .iter()
                    .enumerate()
                    .filter_map(|(index, action)| {
                        let Action::ChooseMode { mode } = *action else {
                            return None;
                        };
                        let groups = target_groups(definition, mode);
                        (groups > 1).then_some((index, groups))
                    })
                    .max_by_key(|&(index, groups)| (groups, std::cmp::Reverse(index)))
                {
                    return Some(index);
                }
            }
            let aim = |target| match (definition.name(), target) {
                ("Waxing Moon", Target::Card(id)) => object(before, id).is_some_and(|row| {
                    row.controller == before.viewer && row.card.back_face().is_some()
                }),
                ("Borrowed Hostility", Target::Card(id)) => object(before, id)
                    .is_some_and(|row| row.controller == before.viewer && row.is_creature()),
                ("Alchemist's Greeting", Target::Card(id)) => object(before, id)
                    .is_some_and(|row| row.controller != before.viewer && row.is_creature()),
                ("Collective Defiance", Target::Card(id)) => {
                    object(before, id).is_some_and(|row| row.controller != before.viewer)
                }
                _ => false,
            };
            if let Some(index) = actions.iter().position(
                |action| matches!(*action, Action::ChooseTarget { target } if aim(target)),
            ) {
                return Some(index);
            }
        }

        if missing(EMERGE)
            && let Some((index, _, _)) = actions
                .iter()
                .enumerate()
                .filter_map(|(index, action)| {
                    let Action::AnnounceEmerge { sacrifice, .. } = *action else {
                        return None;
                    };
                    let donor = exact(before, sacrifice)?;
                    Some((
                        index,
                        donor.name() == "Foul Emissary",
                        donor.card.fixed_mana_value(),
                    ))
                })
                .max_by_key(|&(index, emissary, value)| (emissary, value, std::cmp::Reverse(index)))
        {
            return Some(index);
        }

        if before.stack.is_empty() {
            if let Some(index) = actions.iter().position(|action| {
                let Action::AnnounceActivate { card, ability, .. } = *action else {
                    return false;
                };
                let Some(source) = object(before, card) else {
                    return false;
                };
                let program = source.card.activation(ability).program;
                if missing(MELD)
                    && program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::Meld(_) | Instruction::MeldIfOwned(..)
                        )
                    })
                {
                    return meld_partner(source.name()).is_some_and(|partner| {
                        owned_permanent(before, before.viewer, partner).is_some()
                    });
                }
                if missing(TRANSFORM)
                    && source.card.back_face().is_some()
                    && program.contains(&Instruction::TransformSource)
                {
                    return true;
                }
                missing(MADNESS)
                    && matches!(source.name(), "Olivia's Dragoon" | "Stromkirk Condemned")
                    && before.objects.iter().any(|candidate| {
                        candidate.zone == Zone::Hand
                            && candidate.owner == before.viewer
                            && madness_affordable(before, candidate.card)
                    })
            }) {
                return Some(index);
            }

            if let Some(index) = actions.iter().position(|action| {
                let (Action::AnnounceCast { card } | Action::Cast { card, .. }) = *action else {
                    return false;
                };
                object(before, card).is_some_and(|row| match row.name() {
                    "Graf Rats"
                    | "Midnight Scavengers"
                    | "Hanweir Garrison"
                    | "Gisela, the Broken Blade"
                    | "Bruna, the Fading Light" => {
                        missing(MELD)
                            && (owned_permanent(before, before.viewer, row.name()).is_none())
                    }
                    "Foul Emissary" | "Primal Druid" | "Exultant Cultist" => missing(EMERGE),
                    "Gnarlwood Dryad"
                    | "Mournwillow"
                    | "Grapple with the Past"
                    | "Wailing Ghoul" => missing(DELIRIUM),
                    "Olivia's Dragoon" | "Furyblade Vampire" | "Stromkirk Condemned" => {
                        missing(MADNESS)
                    }
                    "Waxing Moon" => {
                        missing(TRANSFORM)
                            && before.objects.iter().any(|candidate| {
                                candidate.zone == Zone::Battlefield
                                    && candidate.controller == before.viewer
                                    && candidate.card.back_face().is_some()
                            })
                    }
                    name => missing(ESCALATE) && escalate_cost(name).is_some(),
                })
            }) {
                return Some(index);
            }
        }

        // Give a lone Graf Rats or Midnight Scavengers a chance to meet its
        // counterpart during ordinary play. Other attackers use the stock policy.
        if missing(MELD) && before.step == Step::Attackers {
            let preferred: Vec<_> = actions.iter().enumerate().filter(|&(_, action)| {
                !matches!(*action, Action::Attack { card } if object(before, card).is_some_and(|row| {
                    matches!(row.name(), "Graf Rats" | "Midnight Scavengers")
                        && meld_partner(row.name()).is_some_and(|partner| {
                            owned_permanent(before, before.viewer, partner).is_none()
                        })
                }))
            }).collect();
            if !preferred.is_empty() && preferred.len() != actions.len() {
                let subset: Vec<_> = preferred
                    .iter()
                    .map(|&(_, action)| action.clone())
                    .collect();
                return Some(preferred[policy::smoke_index_from_observation(before, &subset)].0);
            }
        }
        None
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if !self.events.contains(EMERGE) {
            self.record_emerge(coverage, before, after, action);
        }
        if !self.events.contains(ESCALATE) {
            self.record_escalate(coverage, before, after);
        }
        if !self.events.contains(MADNESS) {
            self.record_madness(coverage, before, after, action);
        }
        if !self.events.contains(TRANSFORM) {
            self.record_transform(coverage, before, after);
        }
        if !self.events.contains(MELD) {
            self.record_meld(coverage, before, after);
        }
        if !self.events.contains(DELIRIUM) {
            self.record_delirium(coverage, before, after);
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[derive(Deserialize)]
struct DeckSupply {
    basic_land_supply: BasicLandSupply,
}

#[derive(Deserialize)]
struct BasicLandSupply {
    manifest: String,
    cards: Vec<BasicLandIdentity>,
}

#[derive(Deserialize)]
struct BasicLandIdentity {
    name: String,
    oracle_id: String,
}

fn legal_deck_members() -> BTreeMap<String, String> {
    let mut allowed = members(EMN, EMN_IDENTITIES);
    for name in MELD_FACES {
        assert!(allowed.remove(name).is_some(), "missing meld result {name}");
        assert!(Card::from_name(name).unwrap().is_meld_face());
    }
    assert_eq!(allowed.len(), EMN_PHYSICAL_CARDS);

    let kld = members(KLD, 264);
    let supply = serde_json::from_str::<DeckSupply>(DECKS)
        .unwrap()
        .basic_land_supply;
    assert_eq!(supply.manifest, "data/sets/kld.json");
    assert_eq!(supply.cards.len(), BASIC_LANDS.len());
    assert_eq!(
        supply
            .cards
            .iter()
            .map(|row| row.name.as_str())
            .collect::<BTreeSet<_>>(),
        BASIC_LANDS.into_iter().collect::<BTreeSet<_>>(),
    );
    for row in supply.cards {
        assert_eq!(kld.get(&row.name), Some(&row.oracle_id));
        assert!(Card::from_name(&row.name).unwrap().is_basic_land());
        assert!(allowed.insert(row.name, row.oracle_id).is_none());
    }
    allowed
}

#[test]
fn eldritch_moon_complete_games_exercise_exact_rules_interactions() {
    let allowed = legal_deck_members();
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<EldritchMoonMechanics>("emn", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [EMERGE, ESCALATE, MADNESS, TRANSFORM, MELD, DELIRIUM] {
        assert!(
            coverage.events.contains_key(event),
            "EMN games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_eldritch_moon_identity_is_supported() {
    for (name, oracle) in members(EMN, EMN_IDENTITIES) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert_eq!(card.is_meld_face(), MELD_FACES.contains(&name.as_str()));
    }
}
