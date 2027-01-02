//! Shared live predicates, beginning-of-step events and intervening-if checks.
use super::*;

impl Step {
    pub(super) fn is_combat(self) -> bool {
        matches!(
            self,
            Self::BeginCombat
                | Self::Attackers
                | Self::Blockers
                | Self::FirstStrikeDamage
                | Self::CombatDamage
                | Self::EndCombat
        )
    }
}
use crate::cards::ARTIFACT_KIND;
use ability_world::CharacteristicWorld;

#[derive(Default)]
pub(super) struct StepTriggerFacts {
    active_hand_empty: Option<bool>,
    greatest_artifact_mana_values: Option<[Option<u64>; 2]>,
    equipped_creatures: Option<linear::IdSet>,
}

pub(super) enum TriggerGuardBatch<'a> {
    Entries(&'a ObjectView, &'a mut EntrySubtypeCounts),
    Step(&'a mut StepTriggerFacts),
    Targets(&'a copy_grant_origins::BatchProviders),
}

fn greatest_artifact_mana_values(world: &(impl CharacteristicWorld + ?Sized)) -> [Option<u64>; 2] {
    ability_evaluation::during_visit(world, || {
        let len = world.game().state.objects.len();
        legality_work::relation_reads(len);
        let mut greatest: [Option<u64>; 2] = [None; 2];
        for id in 0..len {
            let id = id as CardId;
            let object = world.object(id);
            if object.zone == Zone::Battlefield && world.kinds(id) & ARTIFACT_KIND != 0 {
                let value = world.mana_value(id);
                let best = &mut greatest[object.controller.index()];
                *best = Some(best.map_or(value, |previous| previous.max(value)));
            }
        }
        greatest
    })
}

fn controls_greatest_artifact(greatest: [Option<u64>; 2], player: Player) -> bool {
    let own = greatest[player.index()];
    own.is_some() && own >= greatest[player.other().index()]
}

/// Temporary facts of a pure battlefield-entry batch, after all arrivals.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct EntrySubtypeCounts {
    controlled: [std::collections::HashMap<&'static str, i128>; 2],
}

impl EntrySubtypeCounts {
    fn guard(&mut self, game: &Game, entrant: &ObjectView, guard: StepGuard) -> Option<bool> {
        let StepGuard::Expression {
            value:
                StatValue::Count(
                    filter @ CountFilter {
                        zone: CountZone::Battlefield,
                        relation: crate::cards::CastRelation::You,
                        kind: 0,
                        exclude: 0,
                        subtype: Some(subtype),
                        basic: false,
                        other: true,
                        cards_only: false,
                    },
                ),
            minimum,
            maximum,
        } = guard
        else {
            return None;
        };
        let controller = entrant.controller;
        let total = *self.controlled[controller.index()]
            .entry(subtype)
            .or_insert_with(|| {
                game.stat_value(
                    StatValue::Count(CountFilter {
                        other: false,
                        ..filter
                    }),
                    entrant.reference,
                    controller,
                )
            });
        // This is the frozen view of the exact entrant. Only its own membership
        // is excluded; another incarnation would count as another permanent.
        let value = total - i128::from(entrant.has_subtype(subtype));
        Some(minimum.is_none_or(|min| value >= min) && maximum.is_none_or(|max| value <= max))
    }
}

/// Check the current controller of the exact permanent carrying this attachment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn attached_to_player_permanent<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    player: Player,
) -> bool {
    let attachment = world.object(source.card);
    if attachment.zone != Zone::Battlefield || world.reference(source.card) != source {
        return false;
    }
    let Some(recipient) = attachment.attached_to else {
        return false;
    };
    let object = world.object(recipient.card);
    object.zone == Zone::Battlefield
        && world.reference(recipient.card) == recipient
        && object.controller == player
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn attached_creature<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    attachment_lki: Option<ObjectRef>,
) -> Option<CardId> {
    let attachment = world.object(source.card);
    let recipient =
        if attachment.zone == Zone::Battlefield && world.reference(source.card) == source {
            attachment.attached_to
        } else {
            attachment_lki
        };
    recipient
        .filter(|recipient| {
            world.reference(recipient.card) == *recipient
                && world.object(recipient.card).zone == Zone::Battlefield
                && world.kinds(recipient.card) & 1 != 0
        })
        .map(|recipient| recipient.card)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn attached_creature_dealt_no_combat_damage_to_creature<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    attachment_lki: Option<ObjectRef>,
) -> bool {
    attached_creature(world, source, attachment_lki).is_some_and(|id| {
        !world
            .object(id)
            .turn_history
            .dealt_combat_damage_to_creature()
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn attached_creature_has_toxic<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    attachment_lki: Option<ObjectRef>,
) -> bool {
    attached_creature(world, source, attachment_lki).is_some_and(|id| {
        characteristic_query::CharacteristicQuery::in_world(world).toxic_value(id) != 0
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn attached_creature_has_greatest_power<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    attachment_lki: Option<ObjectRef>,
) -> bool {
    let Some(creature) = attached_creature(world, source, attachment_lki) else {
        return false;
    };
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let power = query.stats(creature).power;
    !(0..world.game().state.objects.len())
        .map(|index| index as CardId)
        .any(|id| {
            id != creature
                && world.object(id).zone == Zone::Battlefield
                && world.kinds(id) & 1 != 0
                && query.stats(id).power > power
        })
}

/// Use the attacker's controller and exact attachment recipients. A grantor's
/// controller need not be the controller of the creature it equips.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn other_controlled_creature_with_attached_subtype<
    W: ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    source: ObjectRef,
    controller: Player,
    subtype: &str,
) -> bool {
    if world.object(source.card).zone != Zone::Battlefield
        || world.reference(source.card) != source
        || world.kinds(source.card) & 1 == 0
    {
        return false;
    }
    world.attachment_sources().iter().copied().any(|id| {
        let attachment = world.object(id);
        if attachment.zone != Zone::Battlefield {
            return false;
        }
        let Some(recipient) = attachment.attached_to else {
            return false;
        };
        if recipient == source || world.reference(recipient.card) != recipient {
            return false;
        }
        let creature = world.object(recipient.card);
        creature.zone == Zone::Battlefield
            && creature.controller == controller
            && world.kinds(recipient.card) & 1 != 0
            && world.subtypes(id).has(attachment.card, subtype)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn second_main_phase(&self) -> bool {
        matches!(self.state.step, Step::Main1 | Step::Main2)
            && self.state.players[self.state.active.index()]
                .turn_facts
                .main_phases_started
                == 2
    }

    pub(super) fn begin_step(&mut self, step: Step) {
        self.state.step = step;
        if step == Step::BeginCombat || !step.is_combat() {
            self.state.combat_graveyard_entries = None;
        }
        if step == Step::BeginCombat {
            self.begin_player_control_combat();
            self.begin_combat_attack_requirements();
        }
        if step == Step::End {
            self.expire_next_end_step_copies();
            self.queue_extra_turn_end_trigger();
        }
        self.queue_delayed_steps(step);
        if step == Step::Upkeep {
            self.queue_suspend_upkeep();
            if self.initiative_holder() == Some(self.state.active) {
                self.queue_inherent_trigger(SourceLessRule::InitiativeUpkeep, self.state.active);
            }
            self.queue_countered_exile_upkeep();
            self.queue_delayed_token_cleanup(Step::Upkeep);
        }
        if matches!(step, Step::Main1 | Step::Main2) {
            let phases = &mut self.state.players[self.state.active.index()]
                .turn_facts
                .main_phases_started;
            *phases = (*phases + 1).min(3);
        }
        if step == Step::BeginCombat {
            let phases = &mut self.state.players[self.state.active.index()]
                .turn_facts
                .combat_phases_started;
            *phases = (*phases + 1).min(2);
            self.queue_begin_combat_this_turn();
        }
        if step == Step::Upkeep
            && let Some(rows) = self.state.delayed_upkeep_tokens.take()
        {
            self.state.pending_triggers.extend(*rows);
        }
        if step == Step::Draw {
            self.state.players[self.state.active.index()].drew_in_own_draw_step = false;
        }
        if matches!(step, Step::Main1 | Step::Main2)
            && let Some(rows) = self.state.delayed_main_mana.take()
        {
            let (ready, remaining): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|row| row.controller == self.state.active);
            self.state.pending_triggers.extend(ready);
            if !remaining.is_empty() {
                self.state.delayed_main_mana = Some(Box::new(remaining.into()));
            }
        }
        if step == Step::Main1 {
            self.queue_radiation_trigger();
            self.queue_paradigm_triggers();
            self.precombat_lore_counters();
        }
        if step == Step::EndCombat {
            self.queue_delayed_sacrifices(true);
        }
        if step == Step::End {
            self.expire_exile_allowances_at_end_step();
            self.state
                .exile_permissions
                .retain(|row| row.expiry != ExilePlayExpiry::StartOfNextEndStep(self.state.active));
            self.queue_copy_end_step_abilities();
            self.queue_delayed_sacrifices(false);
            if let Some(items) = self.state.delayed_artifact_copies.take() {
                self.state.pending_triggers.extend(*items);
            }
            self.queue_delayed_returns();
            self.queue_warp_exiles();
        }
        let sources = self.indexed_trigger_sources(&self.state.step_sources);
        let mut facts = StepTriggerFacts::default();
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if self.step_event_matches(ability.condition, step, source.controller) {
                    let queued = self.queue_trigger_with_batch_guards(
                        &source,
                        index,
                        grant.map(Box::new),
                        None,
                        Some(TriggerGuardBatch::Step(&mut facts)),
                    );
                    if queued
                        && matches!(
                            ability.condition,
                            TriggerCondition::When {
                                guard: StepGuard::EnchantedPlayerTurn,
                                ..
                            }
                        )
                    {
                        self.state.pending_trigger_mut().event_player = Some(self.state.active);
                    }
                }
            }
        }
        self.temporary_step_triggers(step);
    }

    pub(super) fn step_event_matches(
        &self,
        condition: TriggerCondition,
        step: Step,
        controller: Player,
    ) -> bool {
        let (wanted, relation) = match condition.event() {
            TriggerCondition::AtStep { step, relation }
            | TriggerCondition::AtStepWithLinkedExile { step, relation } => (step, relation),
            _ => return false,
        };
        let matches_step = match wanted {
            TriggerStep::Upkeep => step == Step::Upkeep,
            TriggerStep::Draw => step == Step::Draw,
            TriggerStep::Main1 => step == Step::Main1,
            TriggerStep::Main2 => step == Step::Main2,
            TriggerStep::MainPhases => matches!(step, Step::Main1 | Step::Main2),
            TriggerStep::BeginCombat => step == Step::BeginCombat,
            TriggerStep::EndCombat => step == Step::EndCombat,
            TriggerStep::End => step == Step::End,
        };
        let related = relation.matches(controller, self.state.active);
        matches_step && related
    }

    fn queue_radiation_trigger(&mut self) {
        let player = self.state.active;
        if self.state.players[player.index()].player_counter(crate::cards::PlayerCounterKind::Rad)
            == 0
        {
            return;
        }
        self.queue_inherent_trigger(SourceLessRule::Radiation, player);
    }

    pub(super) fn queue_inherent_trigger(&mut self, rule: SourceLessRule, player: Player) {
        self.queue_inherent_trigger_for(rule, player, player);
    }

    pub(super) fn queue_inherent_trigger_for(
        &mut self,
        rule: SourceLessRule,
        controller: Player,
        affected_player: Player,
    ) {
        let id = self.next_stack_id();
        self.state.pending_triggers.push(SpellView {
            source: None,
            source_less_rule: Some(rule),
            target_type_slots: None,
            additional_triggers: 0,
            loyalty_counters_paid: 0,
            loyalty_x: None,
            modal_choice_limit: None,
            reflexive_target_limit: None,
            mana_tap_bonus: None,
            event_player: None,
            counter_placement: None,
            source_move: None,
            borrowed_slot: None,
            acquired_link_cohort: None,
            self_granted_activation: None,
            target_controller_lki: None,
            targeting_lki: None,
            gift: None,
            reflexive_subject: None,
            delayed_warp_exile: None,
            return_link: None,
            crew: None,
            cast_event: None,
            cast_creature_subjects: None,
            copy_event: None,
            captured_artifact_copy: None,
            source_copy_recipe: None,
            source_ability_origin: None,
            backup: None,
            target_allocations: None,
            announced_division: None,
            mana_copy_sources: None,
            mana_provenance: None,
            activation_mana_payment: Default::default(),
            activation_began_as_artifact: false,
            is_copy: false,
            ninjutsu_defender: None,
            delayed_sacrifice: None,
            x: None,
            acquired_trigger_definition: None,
            attachment_trigger: None,
            cast: None,
            entering_object: None,
            entry_kicker_count: None,
            entry_spectacle: false,
            entering_explorer: None,
            evidence_collected: false,
            id,
            kind: StackKind::InherentRule {
                rule,
                affected_player,
            },

            split_second: false,
            source_keywords: Keywords::NONE,
            source_tapped: false,
            source_attachment: None,
            source_attached_player: None,
            source_transform: None,

            related_stack: None,
            damage_event: None,
            damage_received: None,
            creature_combat_event: None,
            discard_event: None,
            draw_event: None,
            life_event: None,
            dice_event: None,
            scried_to_bottom: None,
            source_counter_payment: None,
            mana_activation_life_increase: 0,
            exiled_symbol_cards: None,
            craft_materials: None,
            paid_additional_cost: None,
            exiled_trigger_cards: None,
            proposed_play_links: None,
            source_counter_lki: None,
            source_quantity_lki: None,
            event_object: None,
            manifest_event: None,
            sacrificed_toughness: None,
            sacrificed_mana_value: None,
            sacrificed_power: None,

            targets: Vec::new(),
            mode: None,
            controller,
        });
    }

    pub(super) fn trigger_time_guards_hold(
        &self,
        condition: TriggerCondition,
        source: &ObjectView,
    ) -> bool {
        for clause in condition.clauses() {
            match clause {
                TriggerCondition::When { guard, .. } => {
                    let qualified = match guard {
                        StepGuard::ClassLevelAtLeast(level) => {
                            source.class_level.is_some_and(|current| current >= level)
                        }
                        StepGuard::SourceEnchantedOrEquipped => source.enchanted_or_equipped,
                        _ => self.step_guard(
                            guard,
                            source.controller,
                            source.reference,
                            source.tapped,
                        ),
                    };
                    if !qualified {
                        return false;
                    }
                }
                TriggerCondition::CastFromHand(_)
                | TriggerCondition::CastFromExile(_)
                | TriggerCondition::CastFromOwnGraveyard(_)
                | TriggerCondition::CastFromOwnLibrary(_)
                | TriggerCondition::PlayFromOutsideOwnHand(_) => break,
                _ => (),
            }
        }
        true
    }
    pub(super) fn trigger_guards_hold(
        &self,
        condition: TriggerCondition,
        player: Player,
        source: ObjectRef,
        tapped: bool,
        attachment_lki: Option<ObjectRef>,
        enchanted_or_equipped_lki: bool,
    ) -> bool {
        self.trigger_guards_hold_with(
            condition,
            player,
            source,
            tapped,
            (attachment_lki, enchanted_or_equipped_lki),
            None,
        )
    }

    pub(super) fn trigger_guards_hold_with(
        &self,
        condition: TriggerCondition,
        player: Player,
        source: ObjectRef,
        tapped: bool,
        (attachment_lki, enchanted_or_equipped_lki): (Option<ObjectRef>, bool),
        mut batch: Option<TriggerGuardBatch<'_>>,
    ) -> bool {
        let mut guard_holds = |guard| match guard {
            StepGuard::SourceEnchantedOrEquipped
                if !self.on_battlefield(source.card) || self.object_ref(source.card) != source =>
            {
                enchanted_or_equipped_lki
            }
            StepGuard::AttachedCreatureDealtNoCombatDamageToCreatureThisTurn => {
                attached_creature_dealt_no_combat_damage_to_creature(self, source, attachment_lki)
            }
            StepGuard::AttachedCreatureHasToxic => {
                attached_creature_has_toxic(self, source, attachment_lki)
            }
            StepGuard::AttachedCreaturePowerAtLeast(minimum) => {
                attached_creature(self, source, attachment_lki)
                    .is_some_and(|id| self.stats(id).power >= i128::from(minimum))
            }
            StepGuard::EnchantedEquipmentHasCreature => {
                let enchanted = equipment::current_or_last_attachment(
                    &self.state.objects,
                    source,
                    attachment_lki,
                );
                equipment::enchanted_equipment_bearer(self, enchanted).is_some()
            }
            StepGuard::AttachedCreatureHasGreatestPower => {
                attached_creature_has_greatest_power(self, source, attachment_lki)
            }
            StepGuard::Expression {
                value: StatValue::AttachedPermanentHasColor(color),
                minimum,
                maximum,
            } => {
                let attachment = equipment::current_or_last_attachment(
                    &self.state.objects,
                    source,
                    attachment_lki,
                );
                let value = i128::from(attachment.is_some_and(|recipient| {
                    self.on_battlefield(recipient.card)
                        && self.object_ref(recipient.card) == recipient
                        && self.colors(recipient.card) & (1 << color.index()) != 0
                }));
                minimum.is_none_or(|min| value >= min) && maximum.is_none_or(|max| value <= max)
            }
            _ => {
                let shared = match (&mut batch, guard) {
                    (Some(TriggerGuardBatch::Entries(entrant, counts)), _) => {
                        counts.guard(self, entrant, guard)
                    }
                    (
                        Some(TriggerGuardBatch::Step(facts)),
                        StepGuard::SourceEquippedOnBattlefield,
                    ) => {
                        let equipped = facts.equipped_creatures.get_or_insert_with(|| {
                            ability_evaluation::during_visit(self, || {
                                let mut equipped = linear::IdSet::default();
                                for (recipient, _) in self.live_equipment_links() {
                                    if self.is_creature(recipient.card) {
                                        equipped.insert(linear::identity(Some(recipient)));
                                    }
                                }
                                equipped
                            })
                        });
                        Some(equipped.contains(linear::identity(Some(source))))
                    }
                    (Some(TriggerGuardBatch::Step(facts)), StepGuard::ActiveHandEmpty) => Some(
                        *facts
                            .active_hand_empty
                            .get_or_insert_with(|| self.hand_count(self.state.active) == 0),
                    ),
                    (
                        Some(TriggerGuardBatch::Step(facts)),
                        StepGuard::ControlsGreatestArtifactManaValue,
                    ) => {
                        let greatest = *facts
                            .greatest_artifact_mana_values
                            .get_or_insert_with(|| greatest_artifact_mana_values(self));
                        Some(controls_greatest_artifact(greatest, player))
                    }
                    _ => None,
                };
                shared.unwrap_or_else(|| self.step_guard(guard, player, source, tapped))
            }
        };
        for clause in condition.clauses() {
            match clause {
                TriggerCondition::InterveningIf { guard, .. } => {
                    if !guard_holds(guard) {
                        return false;
                    }
                }
                TriggerCondition::CastFromHand(_)
                | TriggerCondition::CastFromExile(_)
                | TriggerCondition::CastFromOwnGraveyard(_)
                | TriggerCondition::CastFromOwnLibrary(_)
                | TriggerCondition::PlayFromOutsideOwnHand(_) => break,
                _ => (),
            }
        }
        true
    }

    /// The historic entrant is excluded by exact incarnation, even after it leaves or reenters.
    pub(super) fn other_controlled_subtypes_at_least(
        &self,
        player: Player,
        entering: ObjectRef,
        subtype: &str,
        minimum: u16,
    ) -> bool {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == player
                    && self.object_ref(*id as CardId) != entering
                    && self.has_subtype(*id as CardId, subtype)
            })
            .take(usize::from(minimum))
            .count()
            >= usize::from(minimum)
    }
    pub(super) fn trigger_item_guards_hold(
        &self,
        item: &SpellView,
        condition: TriggerCondition,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        if matches!(
            condition.event(),
            TriggerCondition::AtStepWithLinkedExile { .. }
        ) && !self.has_linked_exile_for_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
        ) {
            return false;
        }
        if matches!(
            condition.event(),
            TriggerCondition::OtherControlledCreatureTurnedFaceUp
                | TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature
        ) && !item.event_object.as_ref().is_some_and(|event| {
            let object = event.object;
            self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && self.is_creature(object.card)
        }) {
            return false;
        }
        if condition.event() == TriggerCondition::CreatureDiesWithPowerGreaterThanSource
            && self.item_amount(AmountValue::DeathPowerAboveSource, item) == 0
        {
            return false;
        }
        if matches!(
            condition.event(),
            TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(_)
        ) {
            let Some(event) = item.event_object.as_ref() else {
                return false;
            };
            let kinds = if self.object_ref(event.object.card) == event.object {
                self.current_kinds(event.object.card)
            } else {
                event.subtype_lki.map_or(0, |facts| facts.kinds)
            };
            if kinds
                & self.linked_exile_card_types(
                    self,
                    source.object,
                    item.source_ability_origin,
                    item.linked_activation_cohort(),
                )
                == 0
            {
                return false;
            }
        }
        if let TriggerCondition::PlayerDamaged {
            subject: DamageSubject::SourceWithTurnDamageToPlayerAtLeast(minimum),
            ..
        } = condition.event()
            && item.damage_event.is_none_or(|event| {
                self.damage_to_player_this_turn(source.object, event.player) < minimum
            })
        {
            return false;
        }
        if let TriggerCondition::SelfEntersIfCastOrdinal(ordinal) = condition.event()
            && !item.cast_event.as_ref().is_some_and(|cast| {
                cast.controller == item.controller && cast.cast_ordinal == ordinal
            })
        {
            return false;
        }
        if condition.event() == TriggerCondition::OpponentLandEntersAfterAnother
            && !item
                .event_player
                .is_some_and(|player| self.land_entered_after_another_this_turn(player))
        {
            return false;
        }
        if condition.event() == TriggerCondition::SelfEntersIfCastFromOwnHand
            && !item
                .cast_event
                .as_ref()
                .is_some_and(|cast| cast.controller == item.controller && cast.cast_from_own_hand)
        {
            return false;
        }
        if condition.event() == TriggerCondition::SelfEntersIfCastDuringOwnMainPhase
            && !item.cast_event.as_ref().is_some_and(|cast| {
                cast.controller == item.controller && cast.cast_during_casters_main_phase
            })
        {
            return false;
        }
        if let TriggerCondition::SelfAttacksUnlessDefenderControlsSubtypes(subtypes) =
            condition.event()
            && item
                .event_player
                .is_none_or(|player| ability_evaluation::controls_subtype(self, player, subtypes))
        {
            return false;
        }
        if let TriggerCondition::SelfAttacksUnlessDefenderControlsCreatureSubtype(subtype) =
            condition.event()
            && item
                .event_player
                .is_none_or(|player| self.controls_creature_subtype(player, subtype))
        {
            return false;
        }
        if matches!(
            condition.event(),
            TriggerCondition::SelfEntersIfCastByController
                | TriggerCondition::ControlledSubtypeEntersIfCastByController(_)
        ) && !item
            .cast_event
            .as_ref()
            .is_some_and(|cast| cast.controller == item.controller)
        {
            return false;
        }
        if let TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(minimum) =
            condition.event()
            && !item.event_object.as_ref().is_some_and(|event| {
                let minimum = usize::from(minimum);
                let live = self
                    .state
                    .attackers
                    .iter()
                    .filter(|attack| {
                        event.refers_to_object(self.object_ref(attack.card))
                            && self.attack_threatens_player_or_planeswalker(attack, item.controller)
                    })
                    .take(minimum)
                    .count();
                live >= minimum
                    || matches!(
                        &event.facts,
                        EventObjectFacts::DefenderAttackDepartures(departures)
                            if departures.iter().filter(|&&(attacker, defender, controller_lki)| {
                                !self.has_not_left_battlefield(attacker)
                                    && match defender {
                                        CombatDefender::Player(player) => player == item.controller,
                                        // Recheck the attacked incarnation until it changes zones.
                                        CombatDefender::Planeswalker(object)
                                            if self.has_not_left_battlefield(object) =>
                                        {
                                            self.player_or_planeswalker_defender(defender)
                                                == Some(item.controller)
                                                && self.current_kinds(object.card)
                                                    & crate::cards::PLANESWALKER_KIND != 0
                                        }
                                        CombatDefender::Planeswalker(_) => {
                                            controller_lki == Some(item.controller)
                                        }
                                        CombatDefender::Battle(_) => false,
                                    }
                            }).take(minimum - live).count() >= minimum - live
                    )
            })
        {
            return false;
        }
        if condition.event() == TriggerCondition::DelayedTargetControlLostWhileAttached {
            return item.event_object.as_ref().is_some_and(|event| {
                self.attached_to_controlled_creature(event.object, item.controller)
            });
        }
        if let TriggerCondition::SubtypeEntersYouWithOthers { subtype, minimum } = condition.event()
        {
            let Some(entering) = item.entering_object else {
                return false;
            };
            return self.other_controlled_subtypes_at_least(
                item.controller,
                entering,
                item.words().subtype(subtype),
                minimum,
            ) && self.trigger_guards_hold(
                condition,
                item.controller,
                source.object,
                item.source_tapped,
                item.source_attachment,
                source.facts.enchanted_or_equipped,
            );
        }
        if let TriggerCondition::InterveningIf {
            guard:
                StepGuard::Expression {
                    value: StatValue::SourceCounters(kind),
                    minimum,
                    maximum,
                },
            event,
        } = condition.without_incarnation_limit()
            && !(self.on_battlefield(source.object.card)
                && self.object_ref(source.object.card) == source.object)
        {
            let value = i128::from(
                item.source_counter_lki
                    .as_ref()
                    .and_then(|rows| rows.iter().find(|row| row.kind == kind))
                    .map_or(0, |row| row.count),
            );
            return minimum.is_none_or(|min| value >= min)
                && maximum.is_none_or(|max| value <= max)
                && self.trigger_guards_hold(
                    *event,
                    item.controller,
                    source.object,
                    item.source_tapped,
                    item.source_attachment,
                    source.facts.enchanted_or_equipped,
                );
        }
        self.trigger_guards_hold(
            condition,
            item.controller,
            source.object,
            item.source_tapped,
            item.source_attachment,
            source.facts.enchanted_or_equipped,
        )
    }

    pub(super) fn controls_creature_subtype(&self, player: Player, subtype: &str) -> bool {
        let query = self.characteristic_query();
        self.state.objects.iter().enumerate().any(|(id, object)| {
            let id = id as CardId;
            object.zone == Zone::Battlefield
                && object.controller == player
                && query.kinds(id) & 1 != 0
                && query.subtypes(id).has(object.card, subtype)
        })
    }

    pub(super) fn first_combat_phase(&self) -> bool {
        matches!(
            self.state.step,
            Step::BeginCombat
                | Step::Attackers
                | Step::Blockers
                | Step::FirstStrikeDamage
                | Step::CombatDamage
                | Step::EndCombat
        ) && self.state.players[self.state.active.index()]
            .turn_facts
            .combat_phases_started
            == 1
    }
    pub(super) fn step_guard(
        &self,
        guard: StepGuard,
        player: Player,
        source: ObjectRef,
        source_tapped: bool,
    ) -> bool {
        self.step_guard_in_world(self, guard, player, source, source_tapped)
    }
    pub(super) fn step_guard_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        mut guard: StepGuard,
        player: Player,
        source: ObjectRef,
        source_tapped: bool,
    ) -> bool {
        if matches!(guard, StepGuard::SourceUnsolved(_)) {
            if !case::is_live(world, source) || case::is_solved(world, source) {
                return false;
            }
            while let StepGuard::SourceUnsolved(condition) = guard {
                guard = *condition;
            }
        }
        let p = &self.state.players[player.index()];
        let hand_count = |owner: Player| world.hand_card_counts()[owner.index()];
        let stats = |id| characteristic_query::CharacteristicQuery::in_world(world).stats(id);
        match guard {
            StepGuard::ControlsCreatureWithStats { power, toughness } => {
                let wanted = Stats {
                    power: i128::from(power),
                    toughness: i128::from(toughness),
                };
                let query = characteristic_query::CharacteristicQuery::in_world(world);
                (0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller == player
                        && world.kinds(id) & 1 != 0
                        && query.stats(id) == wanted
                })
            }
            StepGuard::ControlsOtherCreatureWithoutSubtype(subtype) => {
                (0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller == player
                        && world.reference(id) != source
                        && world.kinds(id) & 1 != 0
                        && !world.subtypes(id).has(world.definition(id), subtype)
                })
            }
            StepGuard::ControlsCreaturesWithAndWithoutSubtype(subtype) => {
                let mut found = [false; 2];
                for id in 0..self.state.objects.len() {
                    let id = id as CardId;
                    let object = world.object(id);
                    if object.zone == Zone::Battlefield
                        && object.controller == player
                        && world.kinds(id) & 1 != 0
                    {
                        let matches = world.subtypes(id).has(world.definition(id), subtype);
                        found[usize::from(matches)] = true;
                        if found == [true; 2] {
                            return true;
                        }
                    }
                }
                false
            }
            StepGuard::ControlsPermanentSubtypeAny(subtypes) => {
                (0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield && object.controller == player && {
                        let current = world.subtypes(id);
                        let definition = world.definition(id);
                        subtypes
                            .iter()
                            .any(|subtype| current.has(definition, subtype))
                    }
                })
            }
            StepGuard::OpponentCastSpellWithAnyColorThisTurn(colors) => {
                self.opponent_cast_spell_with_any_color(player, colors)
            }
            StepGuard::SourceUnprepared => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && !self.is_prepared(source)
            }
            StepGuard::ClassLevelAtLeast(level) => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && self.state.objects[source.card as usize].class_level >= level
            }
            StepGuard::UnsolvedLifeGainedAtLeast(n) => {
                !self.case_solved(source) && p.life_gained_this_turn >= n
            }
            StepGuard::SourceUnsolved(_) => unreachable!(),
            StepGuard::SourceSolved => case::is_solved(world, source),
            StepGuard::AnyPlayerCombatDamageAtLeast(minimum) => {
                self.any_player_combat_damage_at_least(minimum)
            }
            StepGuard::AnyPlayerLifeLostAtLeast(minimum) => [Player::P0, Player::P1]
                .into_iter()
                .any(|player| world.life_lost_amount(player) >= minimum),
            StepGuard::OpponentPermanentDealtExcessDamageThisTurn => {
                self.opponent_permanent_dealt_excess_damage(player)
            }
            StepGuard::SourceDeclaredAttackThisCombat => self.declared_attack_this_combat(source),
            StepGuard::SourceDeclaredAttackWithOthersThisCombat(minimum) => {
                self.declared_attack_with_others_this_combat(source, minimum)
            }
            StepGuard::SourceAttackedThisTurn => self.state.attacked_this_turn.contains(&source),
            StepGuard::SourceAttackedOrBlockedThisTurn => {
                self.permanent_attacked_or_blocked_this_turn(source)
            }
            StepGuard::SourceDeclaredAttackOrBlockThisCombat => {
                self.declared_attack_this_combat(source) || self.declared_block_this_combat(source)
            }
            StepGuard::DeclaredAttackSubtypesAll(subtypes) => {
                self.declared_attack_subtypes_all(player, subtypes)
            }
            StepGuard::Always => true,
            StepGuard::FirstCombatPhase => self.first_combat_phase(),
            StepGuard::NoExtraTurnBegunThisGame => !p.has_begun_extra_turn_this_game,
            StepGuard::SecondMainPhase => self.second_main_phase(),
            StepGuard::SourceSneakedThisTurn => self.source_sneaked_this_turn(source),
            StepGuard::OwnedPermanentTypePutIntoGraveyardThisTurn(kinds) => {
                world
                    .zone_change_turn_history()
                    .owned_permanent_graveyard_types[player.index()]
                    & kinds
                    != 0
            }
            StepGuard::PermanentPutIntoGraveyardThisTurn => {
                world
                    .zone_change_turn_history()
                    .permanent_put_into_graveyard
            }
            StepGuard::PermanentLeftBattlefieldThisTurn => p.turn_facts.permanent_left_battlefield,
            StepGuard::PermanentReturnedToYourHandThisTurn => {
                p.turn_facts.permanent_returned_to_your_hand
            }
            StepGuard::VoidActive => world.void_active_this_turn(),
            StepGuard::ArtifactEnteredThisTurn => p.turn_facts.artifact_entered,
            StepGuard::PlaneswalkerEnteredThisTurn => {
                world.zone_change_turn_history().planeswalker_entered[player.index()]
            }
            StepGuard::EquipmentOrSpacecraftEnteredThisTurn => {
                self.state.entered_this_turn.as_ref().is_some_and(|rows| {
                    rows.iter()
                        .any(|entry| entry.controller == player && entry.equipment_or_spacecraft)
                })
            }
            StepGuard::HeroEnteredOrAttackedThisTurn => {
                p.turn_facts.hero_entered || p.turn_facts.hero_attacked
            }
            StepGuard::PlayedFromOutsideOwnHandThisTurn => {
                p.turn_facts.played_from_outside_own_hand
            }
            StepGuard::NoCardPlayedFromExileThisTurn => !p.turn_facts.played_card_from_exile,
            StepGuard::CastNoncreatureSpellThisTurn => p.turn_facts.noncreature_spell_kinds != 0,
            StepGuard::NoSpellCastFromOwnHandThisTurn => !p.turn_facts.cast_spell_from_own_hand,
            StepGuard::CastManaValueAtLeastFourThisTurn => {
                p.turn_facts.cast_mana_value_at_least_four
            }
            StepGuard::EnchantedPlayerTurn => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && self.state.objects[source.card as usize].attached_to_player
                        == Some(self.state.active)
            }
            StepGuard::AttachedControllerTurn => {
                attached_to_player_permanent(world, source, self.state.active)
            }
            StepGuard::AttachedCreatureHasToxic => attached_creature_has_toxic(world, source, None),
            StepGuard::AttachedCreatureDealtNoCombatDamageToCreatureThisTurn => {
                attached_creature_dealt_no_combat_damage_to_creature(world, source, None)
            }
            StepGuard::AttachedCreaturePowerAtLeast(minimum) => {
                attached_creature(world, source, None)
                    .is_some_and(|id| stats(id).power >= i128::from(minimum))
            }
            StepGuard::EnchantedEquipmentHasCreature => {
                let aura = world.object(source.card);
                aura.zone == Zone::Battlefield
                    && world.reference(source.card) == source
                    && equipment::enchanted_equipment_bearer(world, aura.attached_to).is_some()
            }
            StepGuard::AttachedCreatureHasGreatestPower => {
                attached_creature_has_greatest_power(world, source, None)
            }
            StepGuard::OtherControlledCreatureWithAttachedSubtype(subtype) => {
                other_controlled_creature_with_attached_subtype(world, source, player, subtype)
            }
            StepGuard::CardExiledThisTurn => self.state.cards_exiled_this_turn,
            StepGuard::FaceDownCreatureEnteredThisTurn => p.turn_facts.face_down_creature_entered,
            StepGuard::ControlsGreatestCreaturePower => {
                world.controls_greatest_creature_stat(player, |stats| stats.power, true)
            }
            StepGuard::ControlsAllGreatestPowerCreatures => {
                world.controls_greatest_creature_stat(player, |stats| stats.power, false)
            }
            StepGuard::ControlsGreatestCreatureToughness => {
                world.controls_greatest_creature_stat(player, |stats| stats.toughness, true)
            }
            StepGuard::ControlsCreatureWithPowerAboveBase => {
                let query = characteristic_query::CharacteristicQuery::in_world(world);
                (0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    if object.zone != Zone::Battlefield
                        || object.controller != player
                        || world.kinds(id) & 1 == 0
                    {
                        return false;
                    }
                    let (base, current) = query.layered_stats(id);
                    current.power > base.power
                })
            }
            StepGuard::OwnSourceAndNamedCreature(partner) => meld::owns_source_and_named_partner(
                world,
                source,
                player,
                partner.name(),
                crate::cards::MeldCondition::OwnedPair(PermanentType::Creature),
            ),
            StepGuard::OwnSourceAndNamedPermanent { partner, kind } => {
                meld::owns_source_and_named_partner(
                    world,
                    source,
                    player,
                    partner.name(),
                    crate::cards::MeldCondition::OwnedPair(kind),
                )
            }
            StepGuard::AnyPlayerControlsNoCreatures => {
                let mut controls_creature = [false; 2];
                for id in 0..self.state.objects.len() {
                    let id = id as CardId;
                    let object = world.object(id);
                    let has_creature = &mut controls_creature[object.controller.index()];
                    if object.zone == Zone::Battlefield
                        && !*has_creature
                        && world.kinds(id) & 1 != 0
                    {
                        *has_creature = true;
                        if controls_creature == [true; 2] {
                            return false;
                        }
                    }
                }
                true
            }
            StepGuard::OpponentControlsMoreCreatures => {
                let count = |controller| {
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, o)| {
                            o.zone == Zone::Battlefield
                                && o.controller == controller
                                && world.kinds(*id as CardId) & 1 != 0
                        })
                        .count()
                };
                count(player.other()) > count(player)
            }
            StepGuard::ActiveHandEmpty => hand_count(self.state.active) == 0,
            StepGuard::EitherHandEmpty => world.hand_card_counts().contains(&0),
            StepGuard::EachPlayerLifeAtMost(maximum) => [Player::P0, Player::P1]
                .into_iter()
                .all(|player| world.life(player) <= i128::from(maximum)),
            StepGuard::ControlsGreatestArtifactManaValue => {
                controls_greatest_artifact(greatest_artifact_mana_values(world), player)
            }
            StepGuard::OpponentHasMoreCardsInHand => {
                hand_count(player.other()) > hand_count(player)
            }
            StepGuard::SourceEnteredThisTurn(entered) => world.entered_this_turn(source) == entered,
            StepGuard::SourceEnteredKicked(expected) => {
                world.reference(source.card) == source
                    && world.object(source.card).zone == Zone::Battlefield
                    && world.object(source.card).entered_kicked == expected
            }
            StepGuard::SourceHasCounters => {
                world.reference(source.card) == source
                    && world.object(source.card).zone == Zone::Battlefield
                    && world.counter_amounts(source.card).has_any()
            }
            StepGuard::SourceKeyword { keyword, present } => {
                world.reference(source.card) == source
                    && world.object(source.card).zone == Zone::Battlefield
                    && characteristic_query::CharacteristicQuery::in_world(world)
                        .keywords(source.card)
                        .contains(keyword)
                        == present
            }
            StepGuard::OpponentControlsNoCounter(kind) => {
                !(0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller != player
                        && world.counter_count(id, kind) != 0
                })
            }
            StepGuard::SourceReceivedCounterThisTurn => {
                self.put_counter_on_source_this_turn(source, player)
            }
            StepGuard::ReceivedPlusOneCounterOnPermanentThisTurn => {
                self.plus_one_counter_recipients()[player.index()]
            }
            StepGuard::PutCounterOnCreatureThisTurn => {
                counter_placement_history::placed_on_creature(
                    &self.state.counter_placement_history,
                    player,
                )
            }
            StepGuard::YourTurn => self.state.active == player,
            StepGuard::SourceInYourGraveyard => {
                let object = world.object(source.card);
                world.reference(source.card) == source
                    && object.zone == Zone::Graveyard
                    && object.owner == player
                    && object.is_card()
            }
            StepGuard::ColorlessCreatureCardInYourGraveyard => {
                (0..self.state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Graveyard
                        && object.owner == player
                        && object.is_card()
                        && characteristic_layers::creature_kind(world, id)
                        && world.colors(id) == 0
                })
            }
            StepGuard::YourMainPhase => {
                self.state.active == player && matches!(self.state.step, Step::Main1 | Step::Main2)
            }
            StepGuard::YourCombatPhase => self.attacking_return_combat(player),
            // The same physical card remains a nontoken if it leaves or changes its
            // blueprint. The source copy itself follows its exact incarnation and LKI.
            StepGuard::SourceNontoken => !world.is_token(source.card),
            StepGuard::SourceCreature | StepGuard::SourceNoncreature => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && (world.kinds(source.card) & 1 != 0) == (guard == StepGuard::SourceCreature)
            }
            StepGuard::SourcePowerAtLeast(minimum) => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && stats(source.card).power >= i128::from(minimum)
            }
            StepGuard::SourceToughnessAtMost(maximum) => {
                self.on_battlefield(source.card)
                    && self.object_ref(source.card) == source
                    && stats(source.card).toughness <= i128::from(maximum)
            }
            StepGuard::Outlaw => self.state.objects.iter().enumerate().any(|(id, o)| {
                o.controller == player
                    && o.zone == Zone::Battlefield
                    && crate::cards::OUTLAW_SUBTYPES
                        .iter()
                        .any(|s| world.subtypes(id as CardId).has(o.card, s))
            }),
            StepGuard::Expression {
                value,
                minimum,
                maximum,
            } => {
                let value = self.stat_value_in_world(world, value, source, player);
                minimum.is_none_or(|min| value >= min) && maximum.is_none_or(|max| value <= max)
            }
            StepGuard::LandEnteredAndPrimeLandCount => {
                if world.lands_entered_this_turn(player) == 0 {
                    return false;
                }
                let lands =
                    self.stat_value_in_world(world, StatValue::CONTROLLER_LANDS, source, player);
                lands >= 2
                    && (2..)
                        .take_while(|&divisor| divisor <= lands / divisor)
                        .all(|divisor| lands % divisor != 0)
            }
            StepGuard::GainedLife => p.life_gained_this_turn > 0,
            StepGuard::LostLifeLastTurn => p.lost_life_last_turn,
            StepGuard::AnotherCreatureEnteredLastTurn => {
                self.previous_creature_entries()[player.index()].includes_another(source)
            }
            StepGuard::OpponentLostLifeLastTurn => {
                self.state.players[player.other().index()].lost_life_last_turn
            }
            StepGuard::NoSpellsCastLastTurn => {
                self.state.previous_turn_casts == turn_facts::PreviousTurnCasts::NeitherPlayerCast
            }
            StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn => {
                self.state.previous_turn_casts
                    == turn_facts::PreviousTurnCasts::APlayerCastAtLeastTwo
            }
            StepGuard::ScriedOrSurveilledThisTurn => p.scried_or_surveilled_this_turn,
            StepGuard::LoyaltyAbilityActivatedThisTurn => p.loyalty_ability_activated_this_turn,
            StepGuard::NoPlaneswalkerLoyaltyActivatedThisTurn => {
                !p.planeswalker_loyalty_activated_this_turn
            }
            StepGuard::OpponentNoncombatDamageLastTurn => {
                self.state.players[player.other().index()].noncombat_damage_last_turn
            }
            StepGuard::NoCombatDamageSinceLastOwnTurn => !p.combat_damage_since_last_own_turn,
            StepGuard::GainedOrLostLife => world.gained_life(player) || world.lost_life(player),
            StepGuard::GainedAndLostLife => {
                p.life_gained_this_turn > 0 && p.life_lost_this_turn > 0
            }
            StepGuard::Attacked => p.attacked_this_turn,
            StepGuard::DidNotAttackThisTurn => !p.attacked_this_turn,
            StepGuard::CreatureDied => self.state.creatures_died_this_turn > 0,
            StepGuard::AnyPlayerDiscardedThisTurn => self.any_player_discarded_this_turn(),
            StepGuard::OpponentControlledCreatureDied => {
                self.state.players[player.other().index()].controlled_creature_died_this_turn
            }
            StepGuard::OpponentLifeLostLessThan(threshold) => {
                self.state.players[player.other().index()].life_lost_this_turn
                    < u128::from(threshold)
            }
            StepGuard::OpponentLostLife => {
                self.state.players[player.other().index()].life_lost_this_turn > 0
            }
            StepGuard::CommittedCrimeThisTurn => p.committed_crime_this_turn,
            StepGuard::SourceSaddled => self.source_saddled(source),
            StepGuard::SourceEnchantedOrEquipped => world.attachment_status(source).0,
            StepGuard::SourceEquippedOnBattlefield => {
                world.object(source.card).zone == Zone::Battlefield
                    && world.reference(source.card) == source
                    && world.kinds(source.card) & crate::cards::CREATURE_KIND != 0
                    && world.equipped(source.card)
            }
            StepGuard::ImpendingHasTimeCounters => {
                let object = world.object(source.card);
                object.zone == Zone::Battlefield
                    && world.reference(source.card) == source
                    && object.cast_marker == Some(CastMarker::Impending)
                    && world.counter_count(source.card, CounterKind::Time) != 0
            }
            StepGuard::SourceTapped | StepGuard::SourceUntapped => {
                let object = world.object(source.card);
                let tapped = if matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
                    && world.reference(source.card) == source
                {
                    // Phasing preserves the exact object's tapped status.
                    object.tapped
                } else {
                    // CR 113.7a: an ability uses last-known information about
                    // its exact source after that object leaves the battlefield.
                    source_tapped
                };
                tapped == matches!(guard, StepGuard::SourceTapped)
            }
        }
    }
}
