//! Cause-specific simultaneous discards and snapshot-owned trigger quantities.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CyclingHistoryView {
    pub player: Player,
    pub name: &'static str,
    pub count: u64,
    pub last_turn: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DiscardTriggerView {
    pub player: Player,
    pub amount: u32,
    pub cycling: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum DiscardAfter {
    Recruit(Player, Card),
    LoseLife(Player, i128),
    LoseLifeForDeclinedDiscard {
        players: [bool; 2],
        paid: [bool; 2],
        amount: u16,
    },
    LoseLifeForMissingOpponentDiscard {
        controller: Player,
        amount: u16,
    },
    DrawActual {
        players: [bool; 2],
        bonus: u16,
    },
    /// A chosen-card condition, independent of whether the discard was replaced.
    DrawFixed(Player, u16),
    DrawCardTypes(Player),
    RememberActual,
    RememberActualCards,
    RememberActualControllers,
    RememberKinds,
    RememberPaidManaValue,
    RememberSharedKinds,
    RememberOne(Player),
    ReflexiveManaValue {
        controller: Player,
        required_kinds: u16,
        excluded_kinds: u16,
        amount: u16,
        ability: u16,
    },
    DrawUnlessOpponentDiscardedTwoNonland(Player),
    DrawUnlessDiscardedManaValue {
        controller: Player,
        affected: [bool; 2],
        minimum: u64,
    },
    ReflexiveCount {
        controller: Player,
        ability: u16,
        nonland_only: bool,
    },
    ConniveCounters(ObjectRef, u64, Player),
    ChooseLand {
        player: Player,
        tapped: bool,
    },
    ReturnLandFromGraveyard {
        player: Player,
        tapped: bool,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiscardContext {
    cause: Option<Player>,
    sources: legality_work::Rows<ObjectView>,
    cycled: Option<ObjectRef>,
    cycling_x: Option<u32>,
    shuffles: legality_work::Rows<ObjectRef>,
    /// Exact pre-event incarnations, ordered from highest to lowest.
    library_top_order: legality_work::Rows<ObjectRef>,
    pub after: Option<DiscardAfter>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DiscardContext {
    /// Heap-owned initialized elements; the entry batch owns the inline context.
    pub fn owned_bytes(&self) -> usize {
        self.sources.len() * std::mem::size_of::<ObjectView>()
            + self
                .sources
                .iter()
                .map(ObjectView::owned_bytes)
                .sum::<usize>()
            + (self.shuffles.len() + self.library_top_order.len())
                * std::mem::size_of::<ObjectRef>()
    }
}

pub(super) fn is_discard_or_sacrifice(kind: EffectChoiceKind) -> bool {
    matches!(
        kind.payment_kind(),
        EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary
            | EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeGreatestManaValue
            | EffectChoiceKind::SacrificeDifferentNames(_)
            | EffectChoiceKind::SacrificeOrDiscard { .. }
            | EffectChoiceKind::SacrificePermanents(_)
            | EffectChoiceKind::SacrificeRange { .. }
    )
}

pub(super) fn discard_or_sacrifice_prohibited<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    cause: Option<Player>,
) -> bool {
    cause.is_some_and(|controller| controller != player)
        && cast_origins::has_fragment(world, player, |fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited
            )
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolution_discard_or_sacrifice_prohibited(&self, player: Player) -> bool {
        discard_or_sacrifice_prohibited(
            self,
            player,
            self.state
                .resolving
                .as_ref()
                .map(|resolution| resolution.item.controller),
        )
    }

    pub(super) fn select_random_hand_cards(
        &mut self,
        player: Player,
        amount: u16,
        selected: &mut Vec<CardId>,
    ) {
        let mut hand: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                (object.zone == Zone::Hand && object.owner == player && object.is_card())
                    .then_some(id as CardId)
            })
            .collect();
        for _ in 0..usize::from(amount).min(hand.len()) {
            let index = if hand.len() == 1 {
                0
            } else {
                self.state.rng.below(hand.len() as u64) as usize
            };
            selected.push(hand.swap_remove(index));
        }
    }

    pub(super) fn any_player_discarded_this_turn(&self) -> bool {
        self.state
            .players
            .iter()
            .any(|player| player.cards_discarded_this_turn != 0)
    }

    pub(super) fn discard_batch(&mut self, cards: &[CardId], cycled: Option<ObjectRef>) {
        self.discard_batch_caused(cards, cycled, None);
    }
    pub(super) fn discard_batch_caused(
        &mut self,
        cards: &[CardId],
        cycled: Option<ObjectRef>,
        cause: Option<Player>,
    ) {
        self.discard_batch_with_after(cards, cycled, cause, None);
    }
    pub(super) fn discard_batch_with_after(
        &mut self,
        cards: &[CardId],
        cycled: Option<ObjectRef>,
        cause: Option<Player>,
        after: Option<DiscardAfter>,
    ) {
        self.discard_batch_with_cycle_x(cards, cycled, cause, after, None);
    }
    pub(super) fn discard_cost_batch(
        &mut self,
        cards: &[CardId],
        record_mana_value: bool,
        record_creature_types: bool,
    ) -> PaidAdditionalCostView {
        let events = self.discard_batch_with_cycle_x(cards, None, None, None, None);
        // Movement freezes each exact card before it leaves the hand. Apply
        // the same known-characteristics rule as discard type receipts.
        let mut discarded_kinds = None;
        let mut discarded_mana_value = None;
        let mut discarded_creature_types: Option<subtypes::CreatureTypeSet> = None;
        for event in legality_work::rows(&events) {
            let Some(kinds) = self.discarded_card_kinds(event) else {
                continue;
            };
            discarded_kinds = Some(discarded_kinds.unwrap_or(0) | kinds);
            if record_creature_types {
                let types = event
                    .before
                    .granted_subtypes
                    .creature_type_set(event.before.card);
                discarded_creature_types
                    .get_or_insert_default()
                    .union(types);
            }
            if record_mana_value {
                discarded_mana_value = Some(
                    discarded_mana_value
                        .unwrap_or(0u64)
                        .checked_add(event.before.source_mana_value)
                        .capacity("discarded mana value exhausted"),
                );
            }
        }
        PaidAdditionalCostView {
            count: events.iter().filter(|event| event.moved).count() as u64,
            selected: cards.len() as u64,
            total_mana_value: None,
            sacrificed_creatures: None,
            sacrificed_vehicle: false,
            sacrificed_outlaw: false,
            sacrificed_suspected: false,
            sacrificed_klingon: false,
            sacrificed_legendary: false,
            sacrificed_characteristics: None,
            sacrificed_creature_types: None,
            discarded_kinds,
            discarded_creature_types,
            discarded_mana_value,
        }
    }

    pub(super) fn discard_source_movement(
        &mut self,
        source: ObjectRef,
    ) -> Option<TriggerSourceMoveView> {
        self.discard_batch_with_cycle_x(&[source.card], None, None, None, None)
            .into_iter()
            .find(|event| {
                event.moved
                    && event.before.reference == source
                    && event.destination == Zone::Graveyard
            })
            .map(|event| event.source_movement())
    }

    pub(super) fn discarded_card_kinds(&self, event: &ZoneChange) -> Option<u16> {
        // CR 701.9c: characteristics are undefined when a discard replacement
        // moves the card to a hidden zone without revealing it.
        let known = event.revealed_by_move
            || match event.destination {
                Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Command => true,
                Zone::Exile => !self.exiled_face_down(event.after),
                Zone::Library | Zone::Hand | Zone::PhasedOut | Zone::Outside => false,
            };
        (event.moved && known).then_some(event.before.kinds)
    }

    pub(super) fn cycling_cards_in_graveyard(&self, player: Player) -> u128 {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, card)| {
                card.owner == player
                    && card.zone == Zone::Graveyard
                    && card.is_card()
                    && card.card.has_cycling()
                    && ability_world::CharacteristicWorld::printed_abilities_available(
                        self,
                        id as CardId,
                    )
            })
            .count() as u128
    }

    // Called only from the committed cycling cost. Neither a normal
    // discard nor copying the stack ability is another activation.
    fn record_cycle(&mut self, player: Player, name: &'static str) -> bool {
        let turn = self.state.turn;
        let rows = self
            .state
            .cycling_history
            .get_or_insert_with(Default::default);
        let first = !rows
            .iter()
            .any(|row| row.player == player && row.last_turn == turn);
        if let Some(row) = rows
            .iter_mut()
            .find(|row| row.player == player && crate::card_names::same_name(row.name, name))
        {
            row.count = row.count.checked_add(1).capacity("cycling count exhausted");
            row.last_turn = turn;
        } else {
            rows.push(CyclingHistoryView {
                player,
                name,
                count: 1,
                last_turn: turn,
            });
        }
        first
    }

    pub(super) fn shuffle_cycled_source_or_enter(
        &mut self,
        item: &SpellView,
        name: &str,
        minimum: u16,
    ) {
        let enters = self.state.cycling_history.as_ref().is_some_and(|rows| {
            rows.iter().any(|row| {
                row.player == item.controller
                    && crate::card_names::same_name(row.name, name)
                    && row.count >= u64::from(minimum)
            })
        });
        // SelfCycled is dispatched with the arriving object as its source,
        // never a later incarnation of the physical card.
        let discarded = item.source_move.as_deref().and_then(|movement| {
            let object = movement.after;
            let card = &self.state.objects[object.card as usize];
            (movement.origin == Zone::Hand
                && movement.destination == Zone::Graveyard
                && item.source.is_some_and(|source| source.object == object)
                && self.object_ref(object.card) == object
                && card.zone == Zone::Graveyard
                && card.owner == item.controller)
                .then_some(object.card)
        });
        if !enters {
            self.shuffle_cards_into_library(item.controller, discarded.as_slice());
        } else if let Some(id) = discarded {
            self.stage_entries(vec![self.entry_move(id, Zone::Battlefield, false)], None);
        }
    }

    pub(super) fn discard_cycling(&mut self, card: ObjectRef, x: Option<u32>) {
        self.discard_batch_with_cycle_x(&[card.card], Some(card), None, None, x);
    }
    fn discard_batch_with_cycle_x(
        &mut self,
        cards: &[CardId],
        cycled: Option<ObjectRef>,
        cause: Option<Player>,
        after: Option<DiscardAfter>,
        cycling_x: Option<u32>,
    ) -> Vec<ZoneChange> {
        // Discard moves cards from hand; transient copies in the hand are not
        // eligible even when an effect supplies a broad object list.
        let mut prohibited = [None; 2];
        let cards: Vec<_> = cards
            .iter()
            .copied()
            .filter(|&id| {
                let card = &self.state.objects[id as usize];
                card.is_card()
                    && !*prohibited[card.owner.index()].get_or_insert_with(|| {
                        discard_or_sacrifice_prohibited(self, card.owner, cause)
                    })
            })
            .collect();
        if cards.is_empty() {
            self.finish_discard_after(after, [0; 2], &[]);
            return Vec::new();
        }
        assert!(
            cards
                .iter()
                .all(|&id| self.state.objects[id as usize].zone == Zone::Hand)
        );
        let sources: Vec<_> = self
            .state
            .discard_sources
            .as_slice()
            .iter()
            .map(|&id| self.object_view(id))
            .collect();
        let context = DiscardContext {
            cause,
            sources: sources.into(),
            cycled,
            cycling_x,
            shuffles: Default::default(),
            library_top_order: Default::default(),
            after,
        };
        let redirected_entry = cards.iter().any(|&id| {
            let o = &self.state.objects[id as usize];
            o.card.zone_replacement()
                == Some(crate::cards::ZoneReplacementRule::OpponentDiscardToBattlefield)
                && cause.is_some_and(|source| source != o.owner)
        });
        let library_top_player = cause.map(Player::other).filter(|&owner| {
            cards.iter().any(|&id| self.state.objects[id as usize].owner == owner)
                && cast_origins::has_fragment(self, owner, |fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::OpponentCausedDiscardMayRevealToLibraryTop
                    )
                })
        });
        if redirected_entry || library_top_player.is_some() {
            let frozen = ability_evaluation::during_visit(self, || {
                let providers = zone_replacements::hand_graveyard_providers(self);
                cards
                    .iter()
                    .map(|&id| {
                        let before = self.object_view(id);
                        let mut rules = self.freeze_discard_rules(
                            &before,
                            cause,
                            cycled == Some(before.reference),
                            &providers,
                        );
                        rules.reveal_discard_to_library_top =
                            library_top_player == Some(before.owner);
                        (before, Zone::Graveyard, rules, ())
                    })
                    .collect()
            });
            let mut moves = Vec::new();
            let mut context = context;
            let planned = self.plan_zone_batch(frozen);
            if let Some(owner) = library_top_player {
                let top = planned
                    .iter()
                    .filter(|(_, plan, ())| {
                        plan.completion
                            == Some(
                                zone_replacements::ZoneMoveCompletion::RevealDiscardToLibraryTop,
                            )
                    })
                    .map(|(before, _, ())| before.reference)
                    .collect::<Vec<_>>();
                // Choices about the final order remain private even though
                // the moved cards themselves are revealed.
                self.remember_public_hand_batch(&top);
                context.library_top_order = self.order_discarded_library_top(owner, top).into();
            }
            for (before, mut plan, ()) in planned {
                let mut movement = self.entry_move(before.id, plan.destination, false);
                if plan.shuffle == Some(zone_replacements::ZoneShuffle::Reveal) {
                    context.shuffles.push(before.reference);
                    plan.shuffle = None;
                }
                // The batch already chose all zone replacements before entry.
                movement.zone_plan = Some(plan);
                movement.controller = before.owner;
                movement.before = before;
                moves.push(movement);
            }
            self.stage_discard_entries(moves, context);
            return Vec::new();
        }
        let events = self.move_discard_batch_raw(&cards, cause, cycled);
        self.finish_discard_events(&events, context);
        events
    }
    pub(super) fn finish_discard_events(&mut self, events: &[ZoneChange], context: DiscardContext) {
        let DiscardContext {
            cause,
            sources,
            cycled,
            cycling_x,
            shuffles,
            library_top_order,
            after,
        } = context;
        for event in events {
            if event.destination == Zone::Library && shuffles.contains(&event.before.reference) {
                self.shuffle_zone_card(&event.before, zone_replacements::ZoneShuffle::Reveal);
            }
        }
        if !library_top_order.is_empty() {
            let owner = cause.or_rollback("opposing discard effect").other();
            self.finish_ordered_discard_library_top(owner, &library_top_order, events);
        }
        let mut counts = [0u32; 2];
        for event in events.iter().filter(|event| event.moved) {
            let player = event.before.owner;
            counts[player.index()] = counts[player.index()]
                .checked_add(1)
                .capacity("discard count exhausted");
        }
        let first_discards = self
            .state
            .players
            .each_ref()
            .map(|p| p.cards_discarded_this_turn == 0);
        let first_cycle = cycled.is_some_and(|cycled| {
            events
                .iter()
                .find(|event| event.before.reference == cycled)
                .is_some_and(|event| self.record_cycle(event.before.owner, event.before.name()))
        });
        // Commit the entire simultaneous batch before any discard/zone observer.
        for (p, count) in self.state.players.iter_mut().zip(counts) {
            p.cards_discarded_this_turn = p
                .cards_discarded_this_turn
                .checked_add(u64::from(count))
                .capacity("cards discarded this turn representation exhausted");
        }
        self.capture_reflexive_zone_action(events, roles::ReflexiveAction::Discard);
        self.record_mayhem_discards(events);
        self.finish_zone_events(events, &[]);
        for event in events.iter().filter(|event| event.moved) {
            let player = event.before.owner;
            let cycling = cycled == Some(event.before.reference);
            // Self-discard/cycle triggers use the card in its destination zone.
            let source = self.object_view(event.after.card);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfDiscarded
                    || ability.condition.event() == TriggerCondition::SelfDiscardedByOpponentEffect
                        && cause == Some(player.other())
                        && self.discarded_card_kinds(event).is_some()
                    || cycling && ability.condition.event() == TriggerCondition::SelfCycled
                {
                    let before = self.state.pending_triggers.len();
                    self.queue_discard_trigger(
                        &source,
                        index,
                        DiscardTriggerView {
                            player,
                            amount: 1,
                            cycling,
                        },
                    );
                    if self.state.pending_triggers.len() > before {
                        let packet = self.state.pending_trigger_mut();
                        packet.refer_objects([event.before.reference]);
                        packet.refer_zone_event(event);
                    }
                    if cycling
                        && ability.condition.event() == TriggerCondition::SelfCycled
                        && self.state.pending_triggers.len() > before
                    {
                        let packet = self.state.pending_trigger_mut();
                        packet.x = cycling_x;
                        if ability
                            .program
                            .iter()
                            .any(|op| matches!(op, Instruction::ShuffleCycledSourceOrEnter { .. }))
                        {
                            packet.source_move = Some(Box::new(event.source_movement()));
                        }
                    }
                }
            }
        }
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let condition = ability.condition.event();
                let (relation, one_or_more, kinds) = match condition {
                    TriggerCondition::Cycled { first_each_turn }
                        if cycled.is_some() && (!first_each_turn || first_cycle) =>
                    {
                        (CastRelation::You, false, 0)
                    }
                    TriggerCondition::FirstDiscardEachTurn
                        if first_discards[source.controller.index()] =>
                    {
                        (CastRelation::You, true, 0)
                    }
                    TriggerCondition::DiscardedSubtypeOrDisturb(_) => (CastRelation::You, false, 0),
                    TriggerCondition::Discarded {
                        relation,
                        one_or_more,
                    } => (relation, one_or_more, 0),
                    TriggerCondition::DiscardedKinds { relation, kinds } => {
                        (relation, false, kinds)
                    }
                    TriggerCondition::NontokenSacrificedOrPermanentDiscarded(relation) => {
                        (relation, false, crate::cards::PERMANENT_KINDS)
                    }
                    TriggerCondition::DiscardedKindsOneOrMore { relation, kinds } => {
                        (relation, true, kinds)
                    }
                    TriggerCondition::DiscardedExcludingKinds { relation, .. } => {
                        (relation, false, 0)
                    }
                    TriggerCondition::DiscardedOneOrMoreExcludingKinds { relation, .. } => {
                        (relation, true, 0)
                    }
                    _ => continue,
                };
                for player in [self.state.active, self.state.active.other()] {
                    let count = counts[player.index()];
                    if count == 0 || !relation.matches(source.controller, player) {
                        continue;
                    }
                    let cycling = cycled.is_some_and(|reference| {
                        self.state.objects[reference.card as usize].owner == player
                    });
                    let matching: Vec<_> = events
                        .iter()
                        .filter(|event| {
                            event.moved
                                && event.before.owner == player
                                && match condition {
                                    TriggerCondition::Cycled { .. } => {
                                        cycled == Some(event.before.reference)
                                    }
                                    TriggerCondition::DiscardedExcludingKinds {
                                        excluded, ..
                                    }
                                    | TriggerCondition::DiscardedOneOrMoreExcludingKinds {
                                        excluded,
                                        ..
                                    } => self
                                        .discarded_card_kinds(event)
                                        .is_some_and(|known| known & excluded == 0),
                                    TriggerCondition::DiscardedSubtypeOrDisturb(subtype) => {
                                        self.discarded_card_kinds(event).is_some()
                                            && (event
                                                .before
                                                .granted_subtypes
                                                .has(event.before.card, subtype)
                                                || event.before.card.disturb_cost().is_some())
                                    }
                                    _ => true,
                                }
                                && (kinds == 0
                                    || self
                                        .discarded_card_kinds(event)
                                        .is_some_and(|known| known & kinds != 0))
                        })
                        .collect();
                    let count = u32::try_from(matching.len()).capacity("discard count exhausted");
                    if count == 0 {
                        continue;
                    }
                    if ability.program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::ExileDiscardedWithStash
                                | Instruction::MayExileDiscardedPlay { .. }
                        )
                    }) {
                        for discarded in matching {
                            let prior = self.state.pending_triggers.len();
                            self.queue_discard_trigger(
                                &source,
                                index,
                                DiscardTriggerView {
                                    player,
                                    amount: 1,
                                    cycling,
                                },
                            );
                            if self.state.pending_triggers.len() > prior {
                                let packet = self.state.pending_trigger_mut();
                                packet.refer_objects([discarded.before.reference]);
                                packet.refer_zone_event(discarded);
                                self.state.pending_trigger_mut().reflexive_subject =
                                    Some(Box::new(ReflexiveSubjectView {
                                        object: discarded.after,
                                        action: false,
                                        additional_objects: Vec::new(),
                                    }));
                            }
                        }
                        continue;
                    }
                    for position in 0..if one_or_more { 1 } else { count } {
                        let prior = self.state.pending_triggers.len();
                        self.queue_discard_trigger(
                            &source,
                            index,
                            DiscardTriggerView {
                                player,
                                amount: if one_or_more { count } else { 1 },
                                cycling,
                            },
                        );
                        if self.state.pending_triggers.len() > prior {
                            let packet = self.state.pending_trigger_mut();
                            let group = if one_or_more {
                                matching.as_slice()
                            } else {
                                &matching[position as usize..position as usize + 1]
                            };
                            for event in group {
                                packet.refer_objects([event.before.reference]);
                                packet.refer_zone_event(event);
                            }
                            if let [event] = group {
                                packet.capture_event_return(event, ability.program);
                            }
                            if ability.program.iter().any(|instruction| {
                                matches!(
                                    instruction,
                                    Instruction::ExileGraveyardArrival {
                                        from: crate::cards::TriggerObject::Event,
                                        ..
                                    } | Instruction::ChooseObjects {
                                        kind: EffectChoiceKind::ExileDiscardBatchForCast,
                                        ..
                                    }
                                )
                            }) {
                                let arrivals = group
                                    .iter()
                                    .filter(|event| event.destination == Zone::Graveyard)
                                    .flat_map(|event| event.objects_after())
                                    .collect();
                                packet
                                    .event_object
                                    .as_mut()
                                    .or_rollback("event object")
                                    .facts = EventObjectFacts::DiscardGraveyardArrivals(arrivals);
                            }
                        }
                    }
                }
            }
        }
        self.finish_discard_after(after, counts, events);
    }
    fn finish_ordered_discard_library_top(
        &mut self,
        owner: Player,
        order: &[ObjectRef],
        events: &[ZoneChange],
    ) {
        let mut arrivals = linear::IdIndex::default();
        for (index, event) in events.iter().enumerate() {
            if event.moved && event.destination == Zone::Library && event.before.owner == owner {
                arrivals.insert(linear::identity(Some(event.before.reference)), index);
            }
        }
        let ordered = order
            .iter()
            .rev()
            .filter_map(|&before| {
                let object = events[arrivals.get(linear::identity(Some(before)))?].after;
                (self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Library)
                    .then_some(object)
            })
            .collect::<Vec<_>>();
        let Some(&top) = ordered.last() else {
            return;
        };
        if ordered.len() > 1 || self.top_library_card(owner) != Some(top.card) {
            let mut selected = linear::IdSet::default();
            for object in &ordered {
                selected.insert(object.card);
            }
            self.forget_library_top(owner);
            let library = &mut self.state.players[owner.index()].library;
            let tail = library.len().saturating_sub(ordered.len());
            if library[tail..].iter().all(|&card| selected.contains(card)) {
                library.truncate(tail);
            } else {
                // A competing simultaneous discard replacement may have shuffled.
                library.retain(|card| !selected.contains(*card));
            }
            library.extend(ordered.iter().map(|object| object.card));
        }
        if ordered.len() == 1 {
            self.remember_library_top(owner, top);
        } else {
            self.remember_private_library_top(owner, owner, top);
        }
    }

    fn finish_discard_after(
        &mut self,
        after: Option<DiscardAfter>,
        counts: [u32; 2],
        events: &[ZoneChange],
    ) {
        match after {
            Some(DiscardAfter::RememberPaidManaValue) => {
                let mana_value = legality_work::rows(events)
                    .iter()
                    .filter(|event| self.discarded_card_kinds(event).is_some())
                    .fold(0u64, |total, event| {
                        total
                            .checked_add(event.before.source_mana_value)
                            .capacity("discarded mana value exhausted")
                    });
                self.state
                    .active_resolution_mut()
                    .facts
                    .get_or_insert_with(Default::default)
                    .resolution_discard_mana_value = Some(mana_value);
            }
            Some(DiscardAfter::RememberKinds) => {
                let kinds = events
                    .iter()
                    .filter_map(|event| self.discarded_card_kinds(event))
                    .fold(0, |all, kinds| all | kinds);
                self.state.active_resolution_mut().discarded_kinds = kinds;
            }
            Some(DiscardAfter::RememberSharedKinds) => {
                let mut seen = 0;
                let mut shared = 0;
                for kinds in events
                    .iter()
                    .filter_map(|event| self.discarded_card_kinds(event))
                {
                    shared |= seen & kinds;
                    seen |= kinds;
                }
                self.state.active_resolution_mut().discarded_kinds = shared;
            }
            Some(DiscardAfter::RememberOne(player)) => {
                self.state.active_resolution_mut().discarded_card = events
                    .iter()
                    .find(|event| {
                        event.moved
                            && event.before.owner == player
                            && matches!(
                                event.destination,
                                Zone::Graveyard | Zone::Exile | Zone::Command
                            )
                    })
                    .map(|event| event.after);
            }
            Some(DiscardAfter::ReflexiveManaValue {
                controller,
                required_kinds,
                excluded_kinds,
                amount,
                ability,
            }) => {
                let discarded = counts[controller.index()];
                self.state.active_resolution_mut().moved_count = Some(u64::from(discarded));
                if amount == 0 || discarded != u32::from(amount) {
                    return;
                }
                let item = self.state.active_resolution().item.clone();
                let Some(source) = item.source else {
                    return;
                };
                let known: Vec<_> = events
                    .iter()
                    .filter(|event| {
                        event.before.owner == controller
                            && self.discarded_card_kinds(event).is_some()
                    })
                    .collect();
                if (required_kinds != 0 || excluded_kinds != 0)
                    && !known.iter().any(|event| {
                        let kinds = event.before.kinds;
                        (required_kinds == 0 || kinds & required_kinds != 0)
                            && kinds & excluded_kinds == 0
                    })
                {
                    return;
                }
                let (object, mana_value) = known
                    .iter()
                    .map(|event| (event.before.reference, event.before.card.fixed_mana_value()))
                    .max_by_key(|&(_, mana_value)| mana_value)
                    .unwrap_or((source.object, 0));
                let before = self.state.pending_triggers.len();
                self.queue_reflexive_objects(
                    &item,
                    ability,
                    known.iter().map(|event| event.before.reference),
                );
                if let Some(packet) = self.state.pending_triggers.get_mut(before) {
                    packet.refer_zone_events(known);
                    packet.set_event_object(EventObjectView {
                        object,
                        facts: EventObjectFacts::DiscardedManaValue(mana_value),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
            }
            Some(DiscardAfter::ReflexiveCount {
                controller,
                ability,
                nonland_only,
            }) => {
                let relevant = |event: &&ZoneChange| {
                    event.moved
                        && event.before.owner == controller
                        && (!nonland_only || event.before.kinds & 2 == 0)
                };
                let count = events.iter().filter(relevant).count();
                if count > 0 {
                    let item = self.state.active_resolution().item.clone();
                    let before = self.state.pending_triggers.len();
                    let objects = events.iter().filter(relevant).flat_map(|e| {
                        std::iter::once(e.before.reference).chain(
                            matches!(
                                e.destination,
                                Zone::Battlefield
                                    | Zone::Stack
                                    | Zone::Graveyard
                                    | Zone::Exile
                                    | Zone::Command
                            )
                            .then_some(e.after),
                        )
                    });
                    self.queue_reflexive_objects(&item, ability, objects);
                    if self.state.pending_triggers.len() > before {
                        let trigger = self.state.pending_trigger_mut();
                        trigger.reflexive_target_limit =
                            Some(u32::try_from(count).capacity("discard count exceeds u32"));
                    }
                }
            }
            Some(DiscardAfter::DrawUnlessOpponentDiscardedTwoNonland(controller)) => {
                let nonland = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && event.before.owner == controller.other()
                            && event.before.kinds & 2 == 0
                    })
                    .count();
                if nonland < 2 {
                    self.draw_many(controller, 1);
                }
            }
            Some(DiscardAfter::DrawUnlessDiscardedManaValue {
                controller,
                mut affected,
                minimum,
            }) => {
                for event in events
                    .iter()
                    .filter(|event| event.moved && event.before.card.fixed_mana_value() >= minimum)
                {
                    affected[event.before.owner.index()] = false;
                }
                let draws = affected.into_iter().filter(|&qualifies| qualifies).count();
                self.draw_many(controller, draws as u128);
            }
            Some(DiscardAfter::DrawCardTypes(player)) => {
                let types = events
                    .iter()
                    .filter(|event| event.moved)
                    .fold(0u16, |types, event| types | event.before.kinds);
                self.draw_many(player, types.count_ones() as u128);
            }
            Some(DiscardAfter::RememberActualControllers) => {
                self.remember_controller_counts(counts.map(u64::from));
            }
            Some(DiscardAfter::RememberActual | DiscardAfter::RememberActualCards) => {
                if matches!(after, Some(DiscardAfter::RememberActualCards)) {
                    let public_cards: Vec<_> = events
                        .iter()
                        .filter(|event| {
                            event.moved
                                && event.was_card
                                && matches!(
                                    event.destination,
                                    Zone::Graveyard | Zone::Exile | Zone::Command
                                )
                                && !self.exiled_face_down(event.after)
                        })
                        .map(|event| event.after)
                        .collect();
                    self.state.active_resolution_mut().remembered_objects =
                        (!public_cards.is_empty()).then(|| public_cards.into());
                }
                self.state.active_resolution_mut().moved_count =
                    Some(counts.into_iter().map(u64::from).sum());
            }
            Some(DiscardAfter::Recruit(player, token)) => {
                // Discard replacement destinations do not change the frozen card type.
                if events.iter().any(|event| {
                    event.moved && event.before.owner == player && event.before.kinds & 2 == 0
                }) {
                    self.create_tokens(player, token, 1, false);
                }
            }
            Some(DiscardAfter::ReturnLandFromGraveyard { player, tapped }) => {
                // The printed restriction is FROM YOUR GRAVEYARD, not merely
                // a discarded card tracked into any public replacement zone.
                let moves = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && event.before.owner == player
                            && event.before.kinds & 2 != 0
                            && event.destination == Zone::Graveyard
                            && self.object_ref(event.after.card) == event.after
                            && self.state.objects[event.after.card as usize].zone == Zone::Graveyard
                            && event.was_card
                    })
                    .map(|event| {
                        let mut movement =
                            self.entry_move(event.after.card, Zone::Battlefield, tapped);
                        movement.controller = player;
                        movement
                    })
                    .collect::<Vec<_>>();
                if !moves.is_empty() {
                    self.stage_entries(moves, None);
                }
            }
            Some(DiscardAfter::ChooseLand { player, tapped }) => {
                // CR400.7j: follow only this effect's first move to a public zone.
                // Hidden replacement destinations cannot be recovered by identity.
                let objects = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && matches!(
                                event.destination,
                                Zone::Graveyard
                                    | Zone::Exile
                                    | Zone::Battlefield
                                    | Zone::Stack
                                    | Zone::Command
                            )
                    })
                    .map(|event| event.after)
                    .filter(|reference| {
                        self.object_ref(reference.card) == *reference
                            && self.current_kinds(reference.card) & 2 != 0
                            && !self.state.objects[reference.card as usize].is_token()
                    })
                    .collect();
                self.start_discarded_land_choice(player, tapped, objects);
            }
            Some(DiscardAfter::DrawActual { players, bonus }) => {
                for player in [self.state.active, self.state.active.other()] {
                    if players[player.index()] {
                        self.draw_many(
                            player,
                            u128::from(counts[player.index()]) + u128::from(bonus),
                        );
                    }
                }
            }
            Some(DiscardAfter::DrawFixed(player, amount)) => {
                self.draw_many(player, u128::from(amount))
            }
            Some(DiscardAfter::LoseLife(player, amount)) => self.lose_life(player, amount),
            Some(DiscardAfter::LoseLifeForDeclinedDiscard {
                players,
                paid,
                amount,
            }) => {
                self.lose_life_simultaneously(std::array::from_fn(|i| {
                    if players[i] && !paid[i] {
                        i128::from(amount)
                    } else {
                        0
                    }
                }));
            }
            Some(DiscardAfter::LoseLifeForMissingOpponentDiscard { controller, amount }) => {
                let opponent = controller.other();
                if counts[opponent.index()] == 0 {
                    self.lose_life(opponent, i128::from(amount));
                }
            }
            Some(DiscardAfter::ConniveCounters(object, amount, placed_by))
                if self.on_battlefield(object.card) && self.object_ref(object.card) == object =>
            {
                self.effect_counter_by(
                    object.card,
                    CounterKind::PlusOne,
                    amount,
                    placed_by,
                    replacements::ResumeMode::Program,
                );
            }
            _ => {}
        }
    }
    pub(super) fn optional_effect_discards(&self) -> Option<[Option<bool>; 2]> {
        if !matches!(self.state.pending, Pending::EffectDiscard { .. }) {
            return None;
        }
        let r = self.state.resolving.as_ref()?;
        let Some(DiscardAfter::LoseLifeForDeclinedDiscard { players, paid, .. }) = &r.discard_after
        else {
            return None;
        };
        Some(std::array::from_fn(|i| {
            (players[i] && r.discards[i] == 0).then_some(paid[i])
        }))
    }

    pub(super) fn queue_madness_trigger(&mut self, exiled: ObjectRef) {
        let source = self.object_view(exiled.card);
        for (index, ability) in source.trigger_templates() {
            if ability.condition.event() == TriggerCondition::Madness {
                self.queue_trigger(&source, index);
            }
        }
    }

    pub(super) fn queue_granted_madness_trigger(
        &mut self,
        owner: Player,
        exiled: ObjectRef,
        definition: Card,
    ) {
        let mut trigger = self.activation_packet(owner, exiled.card, 0);
        let source = trigger.source.as_mut().or_rollback("discarded card source");
        debug_assert_eq!(source.object, exiled);
        source.card = definition;
        source.facts.card = definition;
        trigger.id = self.next_stack_id();
        trigger.kind = StackKind::GrantedMadness;
        self.state.pending_triggers.push(trigger);
    }

    fn queue_discard_trigger(
        &mut self,
        source: &ObjectView,
        index: usize,
        event: DiscardTriggerView,
    ) {
        if !self.queue_trigger(source, index) {
            return;
        }
        self.state.pending_trigger_mut().discard_event = Some(event);
    }
}
