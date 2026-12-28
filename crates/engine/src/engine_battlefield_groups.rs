//! Non-targeted battlefield sets, frozen before simultaneous movement or damage.
use super::*;
use crate::cards::CreaturePowerQualification;
use crate::cards::{
    AnimationSpec, ControlledPermanentCounterClause, ControlledPermanentFilter,
    PermanentGroupCounters,
};
use ability_world::CharacteristicWorld;

enum HandReturnCount {
    OpposingControllers(Player),
    ControlledNontokens(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn remove_abilities_exact(
        &mut self,
        recipients: &[ObjectRef],
        source: ObjectRef,
        controller: Player,
        duration: crate::cards::AnimationDuration,
    ) {
        let objects = &self.state.objects;
        let mut live = recipients
            .iter()
            .copied()
            .filter(|object| {
                objects.get(object.card as usize).is_some_and(|recipient| {
                    recipient.zone == Zone::Battlefield && recipient.generation == object.generation
                })
            })
            .peekable();
        if live.peek().is_none() {
            return;
        }
        let roles = self.state.roles.get_or_insert_with(Default::default);
        let timestamp = roles.next_timestamp();
        for recipient in live {
            match duration {
                crate::cards::AnimationDuration::Permanent => roles
                    .resolved_ability_modifications
                    .push(ResolvedAbilityModificationView {
                        recipient,
                        source,
                        keywords: Keywords::NONE,
                        timestamp,
                    }),
                crate::cards::AnimationDuration::EndOfTurn => {
                    roles.source_linked_effects.push(SourceLinkedEffectView {
                        recipient,
                        source,
                        controller,
                        kind: SourceLinkedEffectKind::RemoveAbilitiesUntilEndOfTurn,
                        timestamp,
                    })
                }
            }
        }
        self.refresh_copy_grant_availability();
    }
    pub(super) fn grant_chosen_creature_type_keywords(
        &mut self,
        item: &SpellView,
        other: bool,
        keywords: Keywords,
    ) {
        let Some(source) = item.source else { return };
        let typ = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .chosen_creature_type
            .or_rollback("preceding creature-type choice");
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && (!other || self.object_ref(*id as CardId) != source.object)
                    && self.has_subtype(*id as CardId, typ.name())
            })
            .map(|(id, _)| id as CardId)
            .collect();
        self.grant_keyword_effects(&recipients, source.object, keywords);
    }
    pub(super) fn set_player_creature_characteristics(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        types: &'static [&'static str],
        power: i32,
        toughness: i32,
        remove: bool,
    ) {
        let Some(source) = item.source else { return };
        let recipients: Vec<_> = self
            .player_creature_recipients(players, item)
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect();
        if remove {
            self.remove_abilities_exact(
                &recipients,
                source.object,
                item.controller,
                crate::cards::AnimationDuration::Permanent,
            );
        }
        for recipient in recipients {
            self.change_object_form(
                recipient,
                AnimationSpec {
                    artifact: false,
                    creature_types: crate::cards::AnimationCreatureTypes::Additional(types),
                    base: Some((i128::from(power), i128::from(toughness))),
                    keywords: Keywords::NONE,
                    duration: crate::cards::AnimationDuration::Permanent,
                },
                characteristic_layers::AnimationTypeMode::PreserveCardTypes,
            );
        }
    }
    pub(super) fn grant_permanent_group_keywords(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        keywords: Keywords,
        exclude_source: bool,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let mut recipients = self.battlefield_group(item, filters);
        if exclude_source {
            recipients.retain(|&id| self.object_ref(id) != source.object);
        }
        self.grant_keyword_effects(&recipients, source.object, keywords);
    }
    pub(super) fn remove_permanent_group_keywords(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        keywords: Keywords,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let recipients = self.battlefield_group(item, filters);
        self.remove_group_keywords(source.object, recipients, keywords, None);
    }

    pub(super) fn remove_group_keywords(
        &mut self,
        source: ObjectRef,
        recipients: Vec<CardId>,
        keywords: Keywords,
        until_next_turn_of: Option<Player>,
    ) {
        let (origin, expires_turn) = until_next_turn_of.map_or(
            (
                KeywordEffectOrigin::ResolutionRemoval { source },
                Some(self.state.turn),
            ),
            |controller| {
                (
                    KeywordEffectOrigin::ResolutionRemovalUntilNextTurn { source, controller },
                    None,
                )
            },
        );
        self.remove_keywords_with_expiration(recipients, keywords, origin, expires_turn);
    }

    pub(super) fn remove_keywords_with_expiration(
        &mut self,
        recipients: Vec<CardId>,
        keywords: Keywords,
        origin: KeywordEffectOrigin,
        expires_turn: Option<u32>,
    ) {
        let keywords = keywords.without(keywords.resolution_rules());
        if recipients.is_empty() || keywords == Keywords::NONE {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for id in recipients {
            let recipient = self.object_ref(id);
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .keyword_effects
                .push(KeywordEffectView {
                    recipient,
                    origin,
                    keywords,
                    rules: Keywords::NONE,
                    timestamp,
                    expires_turn,
                });
        }
    }
    pub(super) fn boost_controlled_permanents(
        &mut self,
        item: &SpellView,
        filter: ControlledPermanentFilter,
        power: Option<CreaturePowerQualification>,
        stats: Stats,
        keywords: Keywords,
        trigger: Option<u16>,
    ) {
        let Some(source) = item.source else { return };
        let threshold = power.map(|power| match power {
            CreaturePowerQualification::AtLeast(minimum) => (i128::from(minimum), true),
            CreaturePowerQualification::LessThanSource => (self.signed_source_power(item), false),
        });
        let query = threshold.map(|_| self.characteristic_query());
        let recipients: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.controlled_permanent_matches(id, item.controller, filter)
                    && threshold
                        .zip(query.as_ref())
                        .is_none_or(|((power, at_least), query)| {
                            let qualifies = query.stats(id).power >= power;
                            qualifies == at_least
                        })
            })
            .collect();
        self.grant_keyword_effects(&recipients, source.object, keywords);
        if let Some(trigger) = trigger
            && !recipients.is_empty()
        {
            self.grant_temporary_ability_to(item, trigger, &recipients);
        }
        for id in recipients {
            self.state.objects[id as usize].growth += stats;
        }
    }
    pub(super) fn grow_permanent_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        colors: Option<u8>,
        keywords: Keywords,
        power: i32,
        toughness: i32,
    ) {
        let mut recipients = self.battlefield_group(item, filters);
        if keywords != Keywords::NONE {
            let query = self.characteristic_query();
            recipients.retain(|&id| query.keywords(id).intersects(keywords));
        }
        if let Some(colors) = colors {
            let query = self.characteristic_query();
            recipients
                .retain(|&id| ability_world::CharacteristicWorld::colors(&query, id) & colors != 0);
        }
        for id in recipients {
            self.state.objects[id as usize].growth += Stats {
                power: i128::from(power),
                toughness: i128::from(toughness),
            };
        }
    }
    pub(super) fn grow_named_controlled_creatures(
        &mut self,
        player: Player,
        name: &'static str,
        power: i32,
        toughness: i32,
    ) {
        use ability_world::CharacteristicWorld;
        let query = self.characteristic_query();
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == player
                    && query.kinds(id) & 1 != 0
                    && crate::card_names::same_name(query.name(id), name))
                .then_some(id)
            })
            .collect();
        let growth = Stats {
            power: i128::from(power),
            toughness: i128::from(toughness),
        };
        for id in recipients {
            self.state.objects[id as usize].growth += growth;
        }
    }

    pub(super) fn grow_permanent_group_scaled(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        exclude_source: bool,
        amount: AmountValue,
    ) {
        let amount = i128::try_from(self.item_amount(amount, item))
            .capacity("permanent growth quantity exhausted");
        let affected: Vec<_> = self
            .battlefield_group(item, filters)
            .into_iter()
            .filter(|&id| {
                !exclude_source
                    || item
                        .source
                        .is_none_or(|source| self.object_ref(id) != source.object)
            })
            .collect();
        for id in affected {
            self.state.objects[id as usize].growth += Stats {
                power: amount,
                toughness: amount,
            };
        }
    }
    pub(super) fn grow_filtered_scaled(
        &mut self,
        item: &SpellView,
        filter: CountFilter,
        amount: AmountValue,
        power: i32,
        toughness: i32,
    ) {
        assert!(
            filter.zone == CountZone::Battlefield,
            "growth recipients are battlefield permanents"
        );
        let Some(source) = item.source else { return };
        let amount = i128::try_from(self.item_amount(amount, item))
            .capacity("filtered growth quantity exhausted");
        let delta = Stats {
            power: i128::from(power)
                .checked_mul(amount)
                .capacity("filtered power growth exhausted"),
            toughness: i128::from(toughness)
                .checked_mul(amount)
                .capacity("filtered toughness growth exhausted"),
        };
        let affected: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                Self::count_object_matches(
                    filter,
                    source.object,
                    item.controller,
                    *id as CardId,
                    object,
                    &|id| self.granted_subtypes(id),
                    &|id, object| self.object_kinds(id, object),
                )
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        for recipient in affected {
            self.state.objects[recipient.card as usize].growth += delta;
        }
    }
    pub(super) fn put_permanent_counters_scaled(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        kind: CounterKind,
        amount: AmountValue,
        qualifies: impl Fn(&Self, CardId) -> bool,
    ) {
        let count = u64::try_from(self.item_amount(amount, item))
            .capacity("group counter quantity exhausted");
        if count == 0 {
            return;
        }
        let affected = self
            .battlefield_group(item, filters)
            .into_iter()
            .filter(|&id| qualifies(self, id))
            .map(|id| (self.object_ref(id), Counters::of(kind, count)))
            .collect();
        self.effect_counters(affected, replacements::ResumeMode::Program);
    }

    pub(super) fn change_controlled_permanent_group_counters(
        &mut self,
        controller: Player,
        filters: &[ControlledPermanentFilter],
        effect: PermanentGroupCounters,
        entered_this_turn: bool,
    ) {
        let changes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, _)| {
                let id = id as CardId;
                if (entered_this_turn && !self.entered_this_turn(self.object_ref(id)))
                    || !filters
                        .iter()
                        .any(|&filter| self.controlled_permanent_matches(id, controller, filter))
                {
                    return None;
                }
                let counters = match effect {
                    PermanentGroupCounters::Add { kind, amount } => {
                        Counters::of(kind, u64::from(amount))
                    }
                    PermanentGroupCounters::DoubleEachKind => self.counter_amounts(id).to_owned(),
                    PermanentGroupCounters::DoubleKind(kind) => {
                        Counters::of(kind, self.counter_count(id, kind))
                    }
                };
                Some((self.object_ref(id), counters))
            })
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }

    pub(super) fn put_controlled_permanent_counter_batch(
        &mut self,
        controller: Player,
        clauses: &[ControlledPermanentCounterClause],
        other_clauses: &[ControlledPermanentCounterClause],
        excluded: Option<ObjectRef>,
    ) {
        let changes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.zone == Zone::Battlefield && object.controller == controller
            })
            .filter_map(|(id, _)| {
                let id = id as CardId;
                let object = self.object_ref(id);
                let other = if excluded == Some(object) {
                    &[]
                } else {
                    other_clauses
                };
                let mut counters = Counters::default();
                for &(filter, kind, amount) in clauses.iter().chain(other) {
                    if amount != 0 && self.controlled_permanent_matches(id, controller, filter) {
                        counters.add(kind, u64::from(amount));
                    }
                }
                counters.has_any().then_some((object, counters))
            })
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }

    pub(super) fn battlefield_filter_matches(
        &self,
        filter: BattlefieldFilter,
        actor: Player,
        id: CardId,
    ) -> bool {
        filter_matches_in_world(self, filter, actor, id)
    }
    pub(super) fn creature_group_by_color(
        &self,
        item: &SpellView,
        filter: CreatureFilter,
        color: crate::cards::ChoiceColor,
        required: bool,
    ) -> Vec<CardId> {
        let source = item
            .source
            .or_rollback("creature group has a source")
            .object;
        let color_mask = 1 << color.index();
        let query = self.characteristic_query();
        (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                query.creature_matches(filter, item.controller, source, id)
                    && (CharacteristicWorld::colors(&query, id) & color_mask != 0) == required
            })
            .collect()
    }
    pub(super) fn battlefield_group(
        &self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
    ) -> Vec<CardId> {
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        (0..self.state.objects.len())
            .filter_map(|id| {
                let id = id as CardId;
                filters
                    .iter()
                    .any(|&filter| {
                        if filter.without == Keywords::NONE {
                            self.battlefield_filter_matches(filter, item.controller, id)
                        } else {
                            filter_matches_in_world(&*query, filter, item.controller, id)
                        }
                    })
                    .then_some(id)
            })
            .collect()
    }
    pub(super) fn exile_battlefield_until_source_leaves(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
    ) {
        let Some(source) = item.source else {
            return;
        };
        let objects = self
            .battlefield_group(item, filters)
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect::<Vec<_>>();
        self.exile_objects_until_source_leaves_origin(
            source.object,
            &objects,
            item.source_ability_origin,
        );
    }

    pub(super) fn move_battlefield_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        exile: bool,
    ) {
        let ids = self.battlefield_group(item, filters);
        self.move_battlefield_ids(ids, exile);
    }

    pub(super) fn exile_multicolored_permanents(&mut self) {
        let query = self.characteristic_query();
        let ids = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.on_battlefield(id) && CharacteristicWorld::colors(&query, id).count_ones() >= 2
            })
            .collect();
        self.move_battlefield_ids(ids, true);
    }

    pub(super) fn exile_nonlegendary_nonlands(&mut self) {
        let query = self.characteristic_query();
        let ids = (0..self.state.objects.len())
            .map(|index| index as CardId)
            .filter(|&id| {
                self.on_battlefield(id) && query.kinds(id) & 2 == 0 && !query.legendary(id)
            })
            .collect();
        self.move_battlefield_ids(ids, true);
    }

    pub(super) fn exile_source_and_battlefield_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
    ) {
        let mut ids = self.battlefield_group(item, filters);
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
            && let Err(index) = ids.binary_search(&source.id)
        {
            ids.insert(index, source.id);
        }
        self.move_battlefield_ids(ids, true);
    }

    pub(super) fn destroy_other_permanents_except(
        &mut self,
        item: &SpellView,
        kinds: u16,
        subtype: &'static str,
    ) {
        let source = item.source.map(|source| source.object);
        let query = self.characteristic_query();
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && Some(query.object_ref(id)) != source
                    && query.current_kinds(id) & kinds == 0
                    && !query.granted_subtypes(id).has(object.card, subtype))
                .then_some(id)
            })
            .collect();
        self.move_battlefield_ids(ids, false);
    }

    pub(super) fn exile_other_nonlands_at_most(&mut self, item: &SpellView, maximum: u64) {
        let source = item
            .source
            .or_rollback("counter removal has a source")
            .object;
        let world = self.characteristic_query();
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && world.reference(id) != source
                    && world.kinds(id) & 2 == 0
                    && world.mana_value(id) <= maximum)
                    .then_some(id)
            })
            .collect();
        self.move_battlefield_ids(ids, true);
    }

    pub(super) fn destroy_battlefield_mana_value(
        &mut self,
        kinds: u16,
        excluded: u16,
        amount: u128,
    ) {
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                let eligible = || {
                    let types = self.current_kinds(id);
                    types & kinds != 0 && types & excluded == 0
                };
                (object.zone == Zone::Battlefield
                    && eligible()
                    && u128::from(self.object_mana_value(id)) == amount)
                    .then_some(id)
            })
            .collect();
        self.move_battlefield_ids(ids, false);
    }

    fn move_battlefield_ids(&mut self, ids: Vec<CardId>, exile: bool) {
        let (events, sources) = if exile {
            (self.move_objects_raw(&ids, Zone::Exile), Vec::new())
        } else {
            self.destroy_ids_batch(ids)
        };
        self.state.active_resolution_mut().moved_count = Some(
            u64::try_from(
                events
                    .iter()
                    .filter(|e| e.moved && e.sacrificed_by.is_none())
                    .count(),
            )
            .capacity("group result count exhausted"),
        );
        // Returns caused by the frozen departure event may suspend for entry
        // choices. The result count survives that pause before later instructions.
        self.finish_zone_events(&events, &sources);
    }
    pub(super) fn return_permanents_without_kinds(
        &mut self,
        excluded: u16,
        count_for: Option<Player>,
    ) {
        let cards = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield && self.current_kinds(id) & excluded == 0)
                    .then_some(id)
            })
            .collect::<Vec<_>>();
        self.return_battlefield_ids(&cards, count_for.map(HandReturnCount::ControlledNontokens));
    }

    pub(super) fn return_battlefield_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        attacking: bool,
        players: Option<PlayerSet>,
        count_opposing_controllers: bool,
    ) {
        // Resolve the player target first, but do not target any group member:
        // hexproof, ward and shroud on those permanents do not apply.
        let controllers = players.map(|set| {
            let mut selected = [false; 2];
            for player in self.program_players(set, item) {
                selected[player.index()] = true;
            }
            selected
        });
        let ids: Vec<_> = self
            .battlefield_group(item, filters)
            .into_iter()
            .filter(|&id| {
                (!attacking || self.state.attackers.iter().any(|a| a.card == id))
                    && controllers.is_none_or(|selected| {
                        selected[self.state.objects[id as usize].controller.index()]
                    })
            })
            .collect();
        // One frozen group preserves simultaneous departure/LKI. The existing
        // zone mover returns stolen objects to their owners and handles tokens.
        self.return_battlefield_ids(
            &ids,
            count_opposing_controllers
                .then_some(HandReturnCount::OpposingControllers(item.controller)),
        );
    }

    fn return_battlefield_ids(&mut self, ids: &[CardId], count: Option<HandReturnCount>) {
        let events = self.move_objects_raw(ids, Zone::Hand);
        if let Some(count) = count {
            let moved = match count {
                HandReturnCount::OpposingControllers(controller) => {
                    let controllers = events
                        .iter()
                        .filter(|event| {
                            event.moved
                                && event.destination == Zone::Hand
                                && event.before.controller != controller
                        })
                        .fold(0u8, |mask, event| {
                            mask | (1 << event.before.controller.index())
                        });
                    u64::from(controllers.count_ones())
                }
                HandReturnCount::ControlledNontokens(controller) => u64::try_from(
                    events
                        .iter()
                        .filter(|event| {
                            event.moved
                                && event.before.controller == controller
                                && !event.before.is_token()
                        })
                        .count(),
                )
                .capacity("return result count exhausted"),
            };
            self.state.active_resolution_mut().moved_count = Some(moved);
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn program_damage_source(&self, item: &SpellView) -> DamageSource {
        let source = item
            .source
            .or_rollback("damage instruction requires a source");
        let mut facts = source.facts;
        let exile_damaged_creatures_only = item.program().is_some_and(|(_, program)| {
            program.contains(&Instruction::ExileDamagedCreatureIfDiesThisTurn)
        });
        let exile_damaged_if_dies_this_turn = exile_damaged_creatures_only
            || item.program().is_some_and(|(_, program)| {
                program.contains(&Instruction::ExileDamagedIfDiesThisTurn)
            });
        if self.object_ref(source.id) == source.object
            && self.state.objects[source.id as usize].zone != Zone::PhasedOut
        {
            let mut dealer = self.damage_source(source.id);
            dealer.exile_damaged_if_dies_this_turn = exile_damaged_if_dies_this_turn;
            dealer.exile_damaged_creatures_only = exile_damaged_creatures_only;
            if item.kind == StackKind::Spell {
                dealer.facts.source_mana_value = item.mana_value();
                dealer.facts.odd_mana_value = ManaValueParity::Odd.matches(item.mana_value());
            }
            return dealer;
        }
        if let Some(last) = source.target_lki {
            facts.colors = last.colors;
            facts.controller = last.controller;
        }
        if let Some(last) = item.source_details_lki() {
            facts.name = last.name;
            facts.source_mana_value = last.mana_value;
            facts.odd_mana_value = ManaValueParity::Odd.matches(last.mana_value);
        }
        DamageSource {
            exile_damaged_if_dies_this_turn,
            exile_damaged_creatures_only,
            facts,
            object: source.id,
            reference: source.object,
            controller: facts.controller,
            keywords: item.source_keywords,
        }
    }
    pub(super) fn damage_with_target_controller(
        &mut self,
        item: &SpellView,
        damage: i128,
        controller_damage: i128,
    ) {
        let source = self.program_damage_source(item);
        let hit = |target, amount| DamageEvent {
            preventable: true,
            source,
            target,
            amount,
            combat: false,
        };
        let mut events = Vec::new();
        for &bound in &item.targets {
            if self.same_target_object(bound)
                && let Target::Card(id) = bound.target
                && self.on_battlefield(id)
            {
                let controller = self.state.objects[id as usize].controller;
                events.extend([
                    hit(bound.target, damage),
                    hit(Target::Player(controller), controller_damage),
                ]);
            }
        }
        self.apply_damage_batch(&events);
    }
    pub(super) fn damage_players_and_protected_battles(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
        amount: i32,
    ) {
        let players: Vec<_> = self.program_players(players, item).collect();
        let source = self.program_damage_source(item);
        let battle_targets = self
            .state
            .battle_protectors
            .iter()
            .flat_map(|rows| rows.iter())
            .filter_map(|&(object, protector)| {
                (players.contains(&protector)
                    && self.on_battlefield(object.card)
                    && self.object_ref(object.card) == object
                    && self.current_kinds(object.card) & crate::cards::BATTLE_KIND != 0)
                    .then_some(Target::Card(object.card))
            });
        let events: Vec<_> = players
            .iter()
            .copied()
            .map(Target::Player)
            .chain(battle_targets)
            .map(|target| DamageEvent {
                preventable: true,
                source,
                target,
                amount: i128::from(amount),
                combat: false,
            })
            .collect();
        self.apply_damage_batch(&events);
    }

    pub(super) fn affect_battlefield_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        predicate: &'static crate::cards::TargetPredicate,
        effect: crate::cards::BattlefieldGroupEffect,
    ) {
        use crate::cards::BattlefieldGroupEffect::*;
        let mut ids = self.battlefield_group(item, filters);
        self.filter_permanent_group(item, &mut ids, predicate);
        match effect {
            Grow { power, toughness } => {
                let stats = Stats {
                    power: power.into(),
                    toughness: toughness.into(),
                };
                for id in ids {
                    self.state.objects[id as usize].growth += stats;
                }
            }
            Grant(keywords) => self.grant_keyword_effects(
                &ids,
                item.source.or_rollback("group source").object,
                keywords,
            ),
            Tap => self.tap_objects_as(item.controller, &ids),
            Damage(amount) | DamageAndPlayers { amount, .. } => {
                let players = match effect {
                    DamageAndPlayers { players, .. } => Some(players),
                    _ => None,
                };
                let group = ids.into_iter().map(Target::Card).chain(
                    players
                        .into_iter()
                        .flat_map(|set| self.program_players(set, item).map(Target::Player)),
                );
                let events = Self::group_damage_events(
                    self.program_damage_source(item),
                    group,
                    i128::from(amount),
                    std::iter::empty(),
                    0,
                );
                self.apply_damage_batch(&events);
            }
            AddCounter(kind) => {
                let changes = ids
                    .into_iter()
                    .map(|id| (self.object_ref(id), Counters::of(kind, 1)))
                    .collect();
                self.effect_counters(changes, replacements::ResumeMode::Program);
            }
            Destroy => self.move_battlefield_ids(ids, false),
        }
    }

    pub(super) fn damage_battlefield_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        players: Option<PlayerSet>,
        amount: i128,
        excluded_subtype: Option<&str>,
        target_amount: Option<i32>,
    ) {
        let group = self
            .battlefield_group(item, filters)
            .into_iter()
            .filter(|&id| excluded_subtype.is_none_or(|subtype| !self.has_subtype(id, subtype)))
            .map(Target::Card)
            .chain(
                players
                    .into_iter()
                    .flat_map(|set| self.program_players(set, item).map(Target::Player)),
            );
        let targets = item
            .targets
            .iter()
            .filter(|&&bound| self.same_target_object(bound))
            .map(|bound| bound.target)
            .filter(|target| matches!(target, Target::Card(_) | Target::Player(_)));
        let events = Self::group_damage_events(
            self.program_damage_source(item),
            group,
            amount,
            targets,
            target_amount.unwrap_or(0),
        );
        self.apply_damage_batch(&events);
    }

    pub(super) fn damage_creatures_with_keyword(
        &mut self,
        item: &SpellView,
        affected: [bool; 2],
        keyword: Keywords,
        amount: i128,
    ) {
        if amount <= 0 {
            return;
        }
        let query = self.characteristic_query();
        let recipients = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && affected[object.controller.index()]
                    && query.kinds(id) & 1 != 0
                    && query.keywords(id).contains(keyword))
                .then_some(Target::Card(id))
            });
        let events = Self::group_damage_events(
            self.program_damage_source(item),
            recipients,
            amount,
            std::iter::empty(),
            0,
        );
        self.apply_damage_batch(&events);
    }

    pub(super) fn damage_other_creatures_of_target_controller(
        &mut self,
        item: &SpellView,
        group: u16,
        amount: i32,
    ) {
        let Some(facts) = self.state.resolving.as_ref().and_then(|resolution| {
            resolution
                .target_card_facts()
                .iter()
                .find(|facts| facts.group == group)
        }) else {
            return;
        };
        let target = facts.object;
        let controller = if self.object_ref(target.card) == target {
            self.state.objects[target.card as usize].controller
        } else {
            facts.controller
        };
        self.damage_permanents_matching(item, i128::from(amount), |game, id, object| {
            object.controller == controller && game.object_ref(id) != target && game.is_creature(id)
        });
    }

    pub(super) fn damage_target_and_take_its_power_damage(
        &mut self,
        item: &SpellView,
        amount: u16,
    ) {
        let Some(target) = item.targets.iter().find_map(|&bound| {
            if self.same_target_object(bound)
                && let Target::Card(id) = bound.target
                && self.is_creature(id)
            {
                Some(id)
            } else {
                None
            }
        }) else {
            return;
        };
        let opposing_power = self.stats(target).power.max(0);
        self.apply_damage_batch(&[
            DamageEvent {
                preventable: true,
                source: self.program_damage_source(item),
                target: Target::Card(target),
                amount: i128::from(amount),
                combat: false,
            },
            DamageEvent {
                preventable: true,
                source: self.damage_source(target),
                target: Target::Player(item.controller),
                amount: opposing_power,
                combat: false,
            },
        ]);
    }

    pub(super) fn damage_target_and_target_players_permanents(
        &mut self,
        item: &SpellView,
        target_group: u16,
        player_group: u16,
        target_amount: i32,
        permanent_amount: i32,
        kinds_filter: (u16, u16),
    ) {
        let (required_kinds, excluded_kinds) = kinds_filter;
        let controller = item.targets.iter().find_map(|&bound| {
            if bound.group != player_group || !self.same_target_object(bound) {
                return None;
            }
            match bound.target {
                Target::Player(player) => Some(player),
                Target::Card(id)
                    if self.current_kinds(id) & crate::cards::PLANESWALKER_KIND != 0 =>
                {
                    Some(self.state.objects[id as usize].controller)
                }
                _ => None,
            }
        });
        let query = self.characteristic_query();
        let permanents = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                if object.zone != Zone::Battlefield || Some(object.controller) != controller {
                    return None;
                }
                let kinds = query.kinds(id);
                (kinds & required_kinds != 0 && kinds & excluded_kinds == 0)
                    .then_some(Target::Card(id))
            });
        let target = item
            .targets
            .iter()
            .filter(|&&bound| bound.group == target_group && self.same_target_object(bound))
            .map(|bound| bound.target);
        let events = Self::group_damage_events(
            self.program_damage_source(item),
            permanents,
            i128::from(permanent_amount),
            target,
            target_amount,
        );
        self.apply_damage_batch(&events);
    }

    fn group_damage_events(
        source: DamageSource,
        group: impl Iterator<Item = Target>,
        amount: i128,
        targets: impl Iterator<Item = Target>,
        target_amount: i32,
    ) -> Vec<DamageEvent> {
        let hit = |target, amount| DamageEvent {
            preventable: true,
            source,
            target,
            amount,
            combat: false,
        };
        let mut events: Vec<_> = group.map(|target| hit(target, amount)).collect();
        if target_amount > 0 {
            let mut first = linear::IdIndex::default();
            for (i, event) in events.iter().enumerate() {
                first.insert(linear::target(event.target), i);
            }
            for target in targets {
                if let Some(i) = first.insert(linear::target(target), events.len()) {
                    let event = &mut events[i];
                    event.amount = event
                        .amount
                        .checked_add(i128::from(target_amount))
                        .capacity("simultaneous damage quantity exhausted");
                } else {
                    events.push(hit(target, i128::from(target_amount)));
                }
            }
        }
        events
    }

    pub(super) fn damage_each_creature_by_departure_mana_value(&mut self, item: &SpellView) {
        let Some(amount) = item
            .event_object
            .as_ref()
            .and_then(|event| event.facts.departure_mana_value())
        else {
            unreachable!("departure damage requires the saved battlefield mana value");
        };
        if amount == 0 {
            return;
        }
        self.damage_battlefield_group(
            item,
            &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            None,
            i128::from(amount),
            None,
            None,
        );
    }
    pub(super) fn damage_creatures_except_controlled_tokens(
        &mut self,
        item: &SpellView,
        amount: i32,
    ) {
        self.damage_permanents_matching(item, amount, |game, id, object| {
            game.is_creature(id) && !(object.is_token() && object.controller == item.controller)
        });
    }

    pub(super) fn damage_nontoken_creatures(&mut self, item: &SpellView, amount: i32) {
        self.damage_permanents_matching(item, amount, |game, id, object| {
            game.is_creature(id) && !object.is_token()
        });
    }

    pub(super) fn damage_creatures_without_subtype_and_planeswalkers(
        &mut self,
        item: &SpellView,
        subtype: &'static str,
        amount: i32,
    ) {
        self.damage_permanents_matching(item, amount, |game, id, _| {
            let kinds = game.current_kinds(id);
            kinds & 64 != 0 || (kinds & 1 != 0 && !game.has_subtype(id, subtype))
        });
    }

    pub(super) fn damage_creatures_by_outlaw(
        &mut self,
        item: &SpellView,
        outlaw: bool,
        amount: i32,
    ) {
        self.damage_permanents_matching(item, amount, |game, id, _| {
            game.is_creature(id)
                && crate::cards::OUTLAW_SUBTYPES
                    .iter()
                    .any(|subtype| game.has_subtype(id, subtype))
                    == outlaw
        });
    }

    /// Freeze the complete recipients before the simultaneous damage event.
    pub(super) fn damage_permanents_matching(
        &mut self,
        item: &SpellView,
        amount: impl Into<i128>,
        matches: impl Fn(&Self, CardId, &Object) -> bool,
    ) {
        let amount = amount.into();
        if amount <= 0 {
            return;
        }
        let source = self.program_damage_source(item);
        let events: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                (o.zone == Zone::Battlefield && matches(self, id as CardId, o)).then_some(
                    DamageEvent {
                        source,
                        target: Target::Card(id as CardId),
                        amount,
                        combat: false,
                        preventable: true,
                    },
                )
            })
            .collect();
        self.apply_damage_batch(&events);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn animate_permanent_group(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        spec: AnimationSpec,
        until_next_turn: bool,
    ) {
        let recipients: Vec<_> = self
            .battlefield_group(item, filters)
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect();
        for recipient in recipients {
            if until_next_turn {
                self.animate_object_until_next_turn(recipient, spec, item.controller);
            } else {
                self.change_object_form(
                    recipient,
                    spec,
                    characteristic_layers::AnimationTypeMode::AddCreature,
                );
            }
        }
    }
    pub(super) fn return_graveyard_with_delayed_sacrifice(
        &mut self,
        item: &SpellView,
        filter: crate::SearchFilter,
    ) {
        let moves = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Graveyard
                    && object.owner == item.controller
                    && object.is_card()
                    && self.object_search_filter_matches(filter, *id as CardId)
            })
            .map(|(id, _)| {
                let mut movement = self.entry_move(id as CardId, Zone::Battlefield, false);
                movement.controller = item.controller;
                movement
            })
            .collect();
        self.stage_entries_with_delayed_sacrifice(moves, item);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn filter_matches_in_world<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    filter: BattlefieldFilter,
    actor: Player,
    id: CardId,
) -> bool {
    let object = world.object(id);
    object.zone == Zone::Battlefield
        && (filter.kinds == 0 || world.kinds(id) & filter.kinds != 0)
        && (filter.relation == -1 || (object.controller == actor) == (filter.relation == 0))
        && (!filter.nonland || world.kinds(id) & 2 == 0)
        && filter.tapped.is_none_or(|tapped| object.tapped == tapped)
        && (filter.without == Keywords::NONE
            || !world.effective_keywords(id).intersects(filter.without))
        && filter
            .subtype
            .is_none_or(|subtype| world.subtypes(id).has(world.definition(id), subtype))
        && (filter.max_mana == u32::MAX || world.mana_value(id) <= u64::from(filter.max_mana))
}
