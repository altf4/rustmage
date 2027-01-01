//! Fixed indefinite and sparse temporary control, and frozen non-targeted zone sets.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum ControlTurnDuration {
    Current,
    Next,
    NextWithGreaterVillain,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TemporaryControlView {
    pub object: ObjectRef,
    pub controller: Player,
    pub previous_controller: Player,
    pub expires_turn: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_after_next_turn: Option<NextTurnControlExpiry>,
}
/// A duration tied to an actual future turn, including extra or skipped turns.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NextTurnControlExpiry {
    pub player: Player,
    pub created_turn: u32,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn remove_from_combat(&mut self, id: CardId, reference: ObjectRef) {
        self.state.attackers.retain(|a| a.card != id);
        self.state.blocking.retain(|&b| b != id);
        self.state.blocks.retain(|&(b, a)| b != id && a != id);
        self.state.selected_attackers.retain(|a| a.card != id);
        self.state
            .selected_blocks
            .retain(|&(b, a)| b != id && a != id);
        self.state.first_strikers.retain(|&c| c != id);
        for attack in self
            .state
            .attackers
            .iter_mut()
            .chain(&mut self.state.selected_attackers)
        {
            if matches!(attack.defender, Some(CombatDefender::Planeswalker(r) | CombatDefender::Battle(r)) if r == reference)
            {
                attack.defender = None;
            }
        }
        // Surviving attackers remain blocked after their blockers leave combat.
    }
    // These consequences apply to both a spell and the permanent it becomes.
    // Knowledge of the face survives later changes (CR 708.5), while the
    // haste from suspend ends on the first loss of control.
    pub(super) fn begin_control_transfer(&mut self, object: ObjectRef, next: Player) {
        let previous = self.state.objects[object.card as usize].controller;
        self.end_suspend_haste(object);
        self.remember_face_down_identity(object, previous);
        self.remember_face_down_identity(object, next);
    }

    pub(super) fn change_controller(&mut self, object: ObjectRef, controller: Player) {
        if !matches!(
            self.state.objects[object.card as usize].zone,
            Zone::Battlefield | Zone::Stack
        ) || self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].controller == controller
        {
            return;
        }
        self.begin_control_transfer(object, controller);
        if self.state.objects[object.card as usize].zone == Zone::Stack {
            self.state.objects[object.card as usize].controller = controller;
            for spell in &mut self.state.stack {
                if spell.source.is_some_and(|source| source.object == object) {
                    spell.controller = controller;
                }
            }
            return;
        }
        self.end_source_bound_exile_permissions(object);
        self.end_control_linked_effects(object);
        self.expire_source_control_grants(&[object]);
        self.end_waiting_source_control(&[object], Some(controller));
        self.end_linked_hand_size_effects(&[object]);
        self.remember_hideaway_controller(object, controller);
        self.remove_from_combat(object.card, object);
        let target = &mut self.state.objects[object.card as usize];
        target.controller = controller;
        target.summoning_sick = true;
    }
    pub(super) fn take_opposing_artifacts(&mut self, item: &SpellView) {
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller != item.controller
                    && self.current_kinds(*id as CardId) & 16 != 0
            })
            .map(|(id, _)| id as CardId)
            .collect();
        self.take_and_ready_until_end_turn(item, &ids);
    }
    pub(super) fn take_creatures(
        &mut self,
        item: &SpellView,
        powers: Option<std::ops::RangeInclusive<i128>>,
    ) {
        use super::ability_world::CharacteristicWorld;
        let world = self.characteristic_query();
        let ids: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.on_battlefield(id)
                    && world.kinds(id) & 1 != 0
                    && powers
                        .as_ref()
                        .is_none_or(|bounds| bounds.contains(&world.stats(id).power))
            })
            .collect();
        self.take_and_ready_until_end_turn(item, &ids);
    }
    pub(super) fn take_and_ready_until_end_turn(&mut self, item: &SpellView, ids: &[CardId]) {
        if ids.is_empty() {
            return;
        }
        let timestamp = self.next_role_timestamp();
        let objects: Vec<_> = ids.iter().map(|&id| self.object_ref(id)).collect();
        self.ensure_control_bases(objects.iter().copied());
        for object in objects {
            let id = object.card;
            let expires_turn = Some(self.state.turn);
            self.state
                .temporary_controls
                .get_or_insert_with(Default::default)
                .push(TemporaryControlView {
                    object,
                    controller: item.controller,
                    previous_controller: self.state.objects[id as usize].controller,
                    expires_turn,
                    expires_after_next_turn: None,
                });
            self.state
                .controls
                .as_mut()
                .or_rollback("controls")
                .effects
                .push(continuous_control::ControlEffect {
                    object,
                    controller: item.controller,
                    timestamp,
                    expires_turn,
                    expires_after_next_turn: None,
                    attachment: None,
                });
        }
        self.refresh_controllers();
        self.untap_objects(ids, untap_rules::UntapCause::Effect);
        self.grant_keyword_effects(
            ids,
            item.source.or_rollback("spell has a source").object,
            Keywords::HASTE,
        );
    }
    pub(super) fn gain_control_for_turns(
        &mut self,
        item: &SpellView,
        duration: ControlTurnDuration,
    ) {
        for bound in &item.targets {
            if !self.same_target_object(*bound) {
                continue;
            }
            let Target::Card(id) = bound.target else {
                continue;
            };
            if !self.on_battlefield(id) {
                continue;
            }
            let longer = match duration {
                ControlTurnDuration::Current => false,
                ControlTurnDuration::Next => true,
                ControlTurnDuration::NextWithGreaterVillain => {
                    self.state.objects.iter().enumerate().any(|(other, o)| {
                        o.zone == Zone::Battlefield
                            && o.controller == item.controller
                            && self.has_subtype(other as CardId, "Villain")
                            && self.object_mana_value(other as CardId) > self.object_mana_value(id)
                    })
                }
            };
            let effect = TemporaryControlView {
                object: self.object_ref(id),
                controller: item.controller,
                previous_controller: self.state.objects[id as usize].controller,
                expires_turn: (!longer).then_some(self.state.turn),
                expires_after_next_turn: longer.then_some(NextTurnControlExpiry {
                    player: item.controller,
                    created_turn: self.state.turn,
                }),
            };
            self.state
                .temporary_controls
                .get_or_insert_default()
                .push(effect);
            self.record_control_expiring(
                effect.object,
                effect.controller,
                effect.expires_turn,
                effect.expires_after_next_turn,
            );
        }
    }
    pub(super) fn gain_control(
        &mut self,
        item: &SpellView,
        subject: Subject,
        controller: PlayerSet,
    ) -> u64 {
        // Targeted players here are the already revalidated resolution targets.
        // Opponent uses the captured ability controller, not the live source's.
        let Some(controller) = self.program_players(controller, item).next() else {
            return 0;
        };
        let mut recipients = Vec::new();
        for id in self.permanent_subjects(item, subject) {
            if self.on_battlefield(id) {
                let entry = (
                    self.object_ref(id),
                    self.state.objects[id as usize].controller,
                );
                if !recipients.contains(&entry) {
                    recipients.push(entry);
                }
            }
        }
        self.record_fixed_control_batch(recipients.iter().map(|&(object, _)| (object, controller)));
        let gained = recipients
            .into_iter()
            .filter(|(object, previous)| {
                *previous != controller
                    && self.object_ref(object.card) == *object
                    && self.on_battlefield(object.card)
                    && self.state.objects[object.card as usize].controller == controller
            })
            .count();
        u64::try_from(gained).capacity("control gain count exhausted")
    }
    pub(super) fn forget_temporary_control(&mut self, object: ObjectRef) {
        self.forget_temporary_controls(|candidate| candidate == object);
    }
    pub(super) fn forget_temporary_controls(&mut self, mut changed: impl FnMut(ObjectRef) -> bool) {
        if let Some(effects) = &mut self.state.temporary_controls {
            effects.retain(|effect| !changed(effect.object));
            if effects.is_empty() {
                self.state.temporary_controls = None;
            }
        }
    }
    pub(super) fn expire_temporary_controls(&mut self) -> bool {
        let turn = self.state.turn;
        let active = self.state.active;
        let expired = |eot: Option<u32>, next: Option<NextTurnControlExpiry>| {
            eot.is_some_and(|end| end <= turn)
                || next.is_some_and(|end| end.player == active && turn > end.created_turn)
        };
        if let Some(rows) = &mut self.state.temporary_controls {
            rows.retain(|row| !expired(row.expires_turn, row.expires_after_next_turn));
            if rows.is_empty() {
                self.state.temporary_controls = None;
            }
        }
        self.state.controls.as_mut().is_some_and(|state| {
            let count = state.effects.len();
            state
                .effects
                .retain(|row| !expired(row.expires_turn, row.expires_after_next_turn));
            state.effects.len() != count
        })
    }
    pub(super) fn temporary_control_bytes(&self) -> usize {
        self.state.temporary_controls.as_ref().map_or(0, |v| {
            std::mem::size_of::<Vec<TemporaryControlView>>()
                + v.len() * std::mem::size_of::<TemporaryControlView>()
        })
    }
    pub(super) fn distinct_battlefield_targets(&self, item: &SpellView) -> Vec<CardId> {
        let mut seen = linear::IdSet::default();
        self.target_batch_cards(&item.targets)
            .filter(|&id| self.on_battlefield(id) && seen.insert(id))
            .collect()
    }

    pub(super) fn move_targets_and_attached_auras(&mut self, item: &SpellView, zone: Zone) {
        let mut cards = self.distinct_battlefield_targets(item);
        if cards.is_empty() {
            return;
        }
        // Freeze the original recipients. Exclude Equipment and any Aura
        // attached to an Aura instead of one of the targeted creatures.
        let targets = linear::IdSet::cards(&cards);
        let query = self.characteristic_query();
        for &id in legality_work::rows(&self.state.attachment_sources) {
            let attachment = &self.state.objects[id as usize];
            if attachment.zone == Zone::Battlefield
                && let Some(recipient) = attachment.attached_to
                && targets.contains(recipient.card)
                && self.object_ref(recipient.card) == recipient
                && !targets.contains(id)
                && ability_world::CharacteristicWorld::is_aura(&query, id)
            {
                cards.push(id);
            }
        }
        let events = self.move_objects_raw(&cards, zone);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn return_graveyard_mana_value(
        &mut self,
        item: &SpellView,
        kinds: u16,
        value: AmountValue,
    ) {
        let value = self.item_amount(value, item);
        let moves = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Graveyard
                    && o.owner == item.controller
                    && o.is_card()
                    && self.object_kinds(*id as CardId, o) & kinds != 0
                    && u128::from(o.card.fixed_mana_value()) == value
            })
            .map(|(id, _)| self.entry_move(id as CardId, Zone::Battlefield, false))
            .collect();
        self.stage_entries(moves, None);
    }
    pub(super) fn return_owned_graveyard_permanents(
        &mut self,
        item: &SpellView,
        required_kinds: u16,
        excluded_kinds: u16,
        tapped: bool,
        maximum_mana_value: Option<u64>,
        legendary_only: bool,
    ) {
        let moves = self.owned_graveyard_entries(
            item,
            required_kinds,
            excluded_kinds,
            tapped,
            maximum_mana_value,
            legendary_only,
        );
        self.stage_entries(moves, None);
    }
    pub(super) fn owned_graveyard_entries(
        &self,
        item: &SpellView,
        required_kinds: u16,
        excluded_kinds: u16,
        tapped: bool,
        maximum_mana_value: Option<u64>,
        legendary_only: bool,
    ) -> Vec<entries::EntryMove> {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Graveyard
                    && object.owner == item.controller
                    && object.is_card()
                    && {
                        let kinds = self.object_kinds(*id as CardId, object);
                        kinds & required_kinds != 0 && kinds & excluded_kinds == 0
                    }
                    && maximum_mana_value
                        .is_none_or(|maximum| object.card.fixed_mana_value() <= maximum)
                    && (!legendary_only
                        || ability_world::CharacteristicWorld::legendary(self, *id as CardId))
            })
            .map(|(id, _)| {
                let mut movement = self.entry_move(id as CardId, Zone::Battlefield, tapped);
                movement.controller = item.controller;
                movement
            })
            .collect()
    }
    pub(super) fn live_remembered_permanents(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .resolving
            .as_ref()
            .and_then(|resolution| resolution.remembered_objects.as_ref())
            .into_iter()
            .flat_map(|objects| objects.iter().copied())
            .filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
    }

    pub(super) fn put_remembered_counters(&mut self, kind: CounterKind, count: u64) {
        let changes = self
            .live_remembered_permanents()
            .map(|object| (object, Counters::of(kind, count)))
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }

    pub(super) fn sacrifice_targets_then_reveal_top_permanent(&mut self, item: &SpellView) {
        let sacrifices: Vec<_> = self
            .target_batch_cards(&item.targets)
            .filter(|&id| self.on_battlefield(id))
            .map(|id| (self.state.objects[id as usize].controller, id))
            .collect();
        let mut sacrificed = [false; 2];
        for event in self.sacrifice_effect_batch_outcome(&sacrifices) {
            if let Some(player) = event.sacrificed_by {
                sacrificed[player.index()] = true;
            }
        }

        let mut moves = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            if !sacrificed[player.index()] {
                continue;
            }
            let Some(id) = self.top_library_card(player) else {
                continue;
            };
            self.remember_library_top(player, self.object_ref(id));
            self.record_zone_reveal(self.state.objects[id as usize].card, player, Zone::Library);
            if self.current_kinds(id) & crate::cards::PERMANENT_KINDS != 0 {
                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                movement.public_origin = true;
                moves.push(movement);
            }
        }
        if !moves.is_empty() {
            self.stage_entries(moves, None);
        }
    }

    pub(super) fn sacrifice_other_creatures_remember_graveyard(&mut self, item: &SpellView) {
        let source = item.source.or_rollback("sacrifice effect source").object;
        let creatures: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && self.object_ref(id) != source
                    && self.is_creature(id))
                .then_some((object.controller, id))
            })
            .collect();
        let events = self.sacrifice_effect_batch_outcome(&creatures);
        let graveyard_cards: SharedVec<_> = events
            .iter()
            .filter(|event| {
                event.sacrificed_by.is_some()
                    && event.was_card
                    && event.destination == Zone::Graveyard
            })
            .flat_map(ZoneChange::objects_after)
            .collect();
        self.state.active_resolution_mut().remembered_objects =
            (!graveyard_cards.is_empty()).then_some(graveyard_cards);
    }

    pub(super) fn return_graveyard_creatures_to_owners_except_remembered(&mut self) {
        let excluded = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .remembered_objects
            .take();
        let moves = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                if object.zone != Zone::Graveyard || !object.is_card() || !object.card.is_creature()
                {
                    return None;
                }
                let reference = self.object_ref(id);
                if excluded
                    .as_ref()
                    .is_some_and(|objects| objects.contains(&reference))
                {
                    return None;
                }
                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                movement.controller = object.owner;
                Some(movement)
            })
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn return_graveyard_creatures(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        maximum_mana_value: u64,
    ) {
        let mut owners = [false; 2];
        for p in self.program_players(players, item) {
            owners[p.index()] = true;
        }
        let moves = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                if o.zone == Zone::Graveyard
                    && owners[o.owner.index()]
                    && o.card.is_creature()
                    && o.is_card()
                    && o.card.fixed_mana_value() <= maximum_mana_value
                {
                    let mut movement = self.entry_move(id as CardId, Zone::Battlefield, false);
                    movement.controller = item.controller;
                    Some(movement)
                } else {
                    None
                }
            })
            .collect();
        self.stage_entries(moves, None);
    }
    fn target_name_group(
        &self,
        item: &SpellView,
        include: impl Fn(
            &characteristic_query::CharacteristicQuery<'_>,
            CardId,
            &Object,
            Player,
        ) -> bool,
    ) -> Option<(&'static str, Player, Vec<CardId>)> {
        let target = item.targets.iter().find_map(|bound| {
            bound.object.filter(|object| {
                self.same_target_object(*bound) && self.on_battlefield(object.card)
            })
        })?;
        use ability_world::CharacteristicWorld;
        let query = self.characteristic_query();
        let name = query.name(target.card);
        let controller = self.state.objects[target.card as usize].controller;
        if name.is_empty() {
            return Some((name, controller, vec![target.card]));
        }
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && (id == target.card
                        || (include(&query, id, object, controller)
                            && crate::card_names::same_name(query.name(id), name))))
                .then_some(id)
            })
            .collect();
        Some((name, controller, ids))
    }
    pub(super) fn exile_target_and_matching_nonlands_until_source_leaves(
        &mut self,
        item: &SpellView,
    ) {
        use ability_world::CharacteristicWorld;
        let Some(source) = item
            .source
            .filter(|source| self.has_not_left_battlefield(source.object))
        else {
            return;
        };
        let Some((_, _, ids)) = self.target_name_group(item, |query, id, object, controller| {
            object.controller == controller && query.kinds(id) & 2 == 0
        }) else {
            return;
        };
        let objects = ids
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect::<Vec<_>>();
        self.exile_objects_until_source_leaves_origin(
            source.object,
            &objects,
            item.source_ability_origin,
        );
    }

    pub(super) fn exile_target_and_matching_tokens(&mut self, item: &SpellView) {
        let Some((_, _, ids)) = self.target_name_group(item, |_, _, object, controller| {
            object.is_token() && object.controller == controller
        }) else {
            return;
        };
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
    }
    fn target_creature_name_group(
        &self,
        item: &SpellView,
    ) -> Option<(&'static str, Player, Vec<CardId>)> {
        use ability_world::CharacteristicWorld;
        self.target_name_group(item, |query, id, object, controller| {
            object.controller == controller && query.kinds(id) & crate::cards::CREATURE_KIND != 0
        })
    }

    pub(super) fn exile_same_named_creatures_remember_nontokens(&mut self, item: &SpellView) {
        self.state.active_resolution_mut().moved_count = Some(0);
        let Some((_, controller, group)) = self.target_creature_name_group(item) else {
            self.remember_controller_counts([0; 2]);
            return;
        };
        let events = self.move_objects_raw(&group, Zone::Exile);
        // Each event represents an original permanent, even if meld or
        // merge causes several physical cards to arrive in exile.
        let count = events
            .iter()
            .filter(|event| {
                event.moved && event.destination == Zone::Exile && !event.before.is_token()
            })
            .count();
        self.state.active_resolution_mut().moved_count = Some(count as u64);
        // Removing a member of this batch can end a control effect on a
        // surviving target. “That player” is the controller of the group.
        let mut counts = [0; 2];
        counts[controller.index()] = count as u64;
        self.remember_controller_counts(counts);
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn exile_target_creature_and_matching_cards(&mut self, item: &SpellView) {
        use ability_world::CharacteristicWorld;
        let Some((name, controller, ids)) = self.target_creature_name_group(item) else {
            return;
        };
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
        self.reveal_and_exile_matching_hand_and_graveyard(controller, |query, id| {
            crate::card_names::same_name(query.name(id), name)
        });
    }
    pub(super) fn grow_target_creature_name_group(
        &mut self,
        item: &SpellView,
        power: i32,
        toughness: i32,
    ) {
        use ability_world::CharacteristicWorld;
        let Some((_, _, ids)) = self.target_name_group(item, |query, id, _, _| {
            query.kinds(id) & crate::cards::CREATURE_KIND != 0
        }) else {
            return;
        };
        let stats = Stats {
            power: power.into(),
            toughness: toughness.into(),
        };
        for id in ids {
            self.state.objects[id as usize].growth += stats;
        }
    }
    pub(super) fn destroy_target_name_group(&mut self, item: &SpellView) {
        let Some((_, _, ids)) = self.target_name_group(item, |_, _, _, _| true) else {
            return;
        };
        let (events, sources) = self.destroy_ids_batch(ids);
        self.finish_zone_events(&events, &sources);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exchange_control_source_and_target(&mut self, item: &SpellView) {
        let Some((source, _)) = item.source_identity().filter(|(source, _)| {
            self.on_battlefield(source.card) && self.object_ref(source.card) == *source
        }) else {
            return;
        };
        let [bound] = item.targets.as_slice() else {
            return;
        };
        let (Target::Card(id), Some(target)) = (bound.target, bound.object) else {
            return;
        };
        if self.on_battlefield(id) && self.same_target_object(*bound) {
            self.record_control_exchange(source, target);
        }
    }

    pub(super) fn exchange_control_targets(&mut self, item: &SpellView, group: Option<u16>) {
        let targets: Vec<_> = item
            .targets
            .iter()
            .filter(|bound| group.is_none_or(|group| bound.group == group))
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                if self.same_target_object(*bound) && self.on_battlefield(id) {
                    Some(self.object_ref(id))
                } else {
                    None
                }
            })
            .collect();
        if let [first, second] = targets.as_slice() {
            self.record_control_exchange(*first, *second);
        }
    }
}
