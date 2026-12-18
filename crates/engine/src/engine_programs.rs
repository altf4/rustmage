//! Typed immutable programs and owned, snapshot-safe execution continuations.
use super::ability_world::CharacteristicWorld as _;
use super::*;
use crate::cards::CapturedSpellModification;
use crate::cards::{
    CastFilter, CastTarget, CreatureCastQualifier, ExileCastColor, SearchFilter,
    StaticAbilityFragment, TriggerLimit, TurnCallbackEvent,
};

/// Effective characteristics of the committed spell face at the cast event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) struct SpellCastTraits {
    source: Option<CardId>,
    kinds: u16,
    subtypes: GrantedSubtypes,
    keywords: Keywords,
    convoke: bool,
    kicked: bool,
    no_mana_spent: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellCastTraits {
    pub(super) fn matches_qualifier(self, qualifier: CreatureCastQualifier, card: Card) -> bool {
        qualifier.matches(
            card,
            || self.keywords,
            |subtype| self.subtypes.has(card, subtype),
        )
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TargetCardFacts {
    pub object: ObjectRef,
    pub group: u16,
    pub controller: Player,
    pub mana_value: u64,
    pub attacking: bool,
    pub damaged: bool,
    pub legendary: bool,
    pub kinds: u16,
    pub power: i128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OptionalWheel {
    pub first: Player,
    pub choices: [Option<bool>; 2],
    pub amount: u16,
    pub next: u8,
    pub running: bool,
    pub shuffle: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RememberedDamage {
    pub permanents: Option<Vec<ObjectRef>>,
    pub creatures_only: bool,
    pub players: u8,
    pub amount: u128,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ResolutionFacts {
    pub card_type: Option<crate::cards::CardTypeChoice>,
    pub targets: Vec<TargetCardFacts>,
    pub copy_targets: Vec<(ObjectRef, Option<CopyRecipe>)>,
    pub damage: Option<RememberedDamage>,
    pub revealed_library_batch: Option<SharedVec<ObjectRef>>,
    pub remembered_controller_counts: [u64; 2],
    pub sacrificed_card_types: Option<u16>,
    pub remembered_counter_distribution:
        Option<super::color_sequences::RememberedCounterDistribution>,
    /// X paid by a variable mana payment within this program.
    pub resolution_x: Option<u32>,
    /// Instruction to resume on “roll again” and its retained maximum result.
    pub die_roll: Option<(usize, i64)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Resolution {
    /// A battlefield assimilation's type effect follows its counter event.
    pub pending_assimilated_form: Option<ObjectRef>,
    pub power_difference: Option<Box<effect_choices::PowerDifferenceView>>,
    pub chosen_color: Option<crate::cards::ChoiceColor>,
    pub chosen_card_name: Option<crate::CardName>,
    pub chosen_creature_type: Option<crate::cards::CreatureType>,
    pub target_counter_removal: Option<Box<TargetCounterRemovalView>>,
    pub linked_copy: Option<Box<linked_copies::LinkedCopyCapture>>,
    pub blight_copy: Option<Box<CopyRecipe>>,
    pub cascade: Option<Box<cascade::CascadeState>>,
    /// Captured facts used only by programs that read targets, damage or revealed cards.
    pub facts: Option<Box<ResolutionFacts>>,
    pub exile_continuation: Option<Box<return_links::ExileContinuation>>,
    pub exiled_type_replacements: Option<Box<exiled_type_replacements::Replacements>>,
    /// A count owned by the current repeating instruction until it advances.
    pub repeated_instruction_remaining: Option<u32>,
    pub connive: Option<Box<super::connive::ConniveSequence>>,
    pub proliferate: Option<Box<super::proliferate::ProliferateSequence>>,
    pub explore: Option<Box<explore::ExploreSequence>>,
    pub manifest_sequence: Option<Box<manifest::ManifestSequence>>,
    pub evidence: Option<Box<evidence::EvidenceSelection>>,
    pub item: SpellView,
    pub mana_payment: Option<Box<resolution_mana::ResolutionPayment>>,
    pub forage: Option<Box<forage::ForageSelection>>,
    pub repeated_life_choice: Option<Box<effect_choices::RepeatedLifeChoice>>,
    pub target_library: Option<Box<target_library::TargetLibraryChoice>>,
    pub program: &'static [Instruction],
    pub pc: usize,
    pub target_group: u16,
    /// The instant or sorcery's original target bindings all named one exact card.
    /// Resolution may discard illegal bindings, which cannot qualify a multi-target spell.
    pub original_single_spell_card_target: bool,
    pub moved_count: Option<u64>,
    exiled_library_land: bool,
    exiled_library_nonland: bool,
    pub remembered_draws: Option<u64>,
    pub remembered_objects: Option<SharedVec<ObjectRef>>,
    pub remembered_copy_recipes: Option<SharedVec<CopyRecipe>>,
    pub sacrificed_power: Option<Box<i128>>,
    pub sacrificed_mana_value: Option<u64>,
    pub discard_after: Option<discard_events::DiscardAfter>,
    pub optional_wheel: Option<OptionalWheel>,
    pub color_sequence: Option<Box<super::color_sequences::ColorCounterSequence>>,
    pub discards: [usize; 2],
    pub selected_discards: [Vec<CardId>; 2],
    pub milled: Vec<ObjectRef>,
    pub(super) discarded_card: Option<ObjectRef>,
    pub(super) discarded_kinds: u16,
    pub milled_selection: Option<Box<super::milled_selection::MilledSelection>>,
    pub library: Option<Box<LibraryChoice>>,
    pub selection: Option<Box<super::library_selection::LibrarySelection>>,
    pub return_attachment: Option<Box<super::return_attachment::ReturnAttachment>>,
    pub search: Option<Box<super::search::SearchChoice>>,
    pub deferred_search_shuffle: bool,
    pub search_result: Option<Box<super::search::SearchResult>>,
    /// The target's controller and name before exile, awaiting any linked entries.
    pub exile_name_search: Option<Box<(Player, &'static str, bool)>>,
    pub optional_searches: Option<Box<super::search::OptionalSearchSequence>>,
    pub choice: Option<Box<super::effect_choices::EffectChoice>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Resolution {
    pub(super) fn target_card_facts(&self) -> &[TargetCardFacts] {
        self.facts
            .as_ref()
            .map_or(&[], |facts| facts.targets.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LibraryChoice {
    pub surveil: bool,
    remember_top: bool,
    pub return_within_life_gained: bool,
    pub return_noncreature_nonland: bool,
    pub remaining: Vec<CardId>,
    pub top: Vec<CardId>,
    pub bottom: Vec<CardId>,
    pub graveyard: Vec<CardId>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn departed_source_in_graveyard<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> impl Iterator<Item = CardId> + 'a {
        item.source_move
            .iter()
            .filter(|event| event.destination == Zone::Graveyard)
            .flat_map(|event| event.objects_after())
            .filter(|&object| {
                self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Graveyard
                    && self.state.objects[object.card as usize].is_card()
            })
            .map(|object| object.card)
    }
    fn exile_departed_source(&mut self, item: &SpellView, remember: bool) -> bool {
        let ids = self.departed_source_in_graveyard(item).collect::<Vec<_>>();
        if remember {
            self.state.resolving.as_mut().unwrap().milled.clear();
        }
        if ids.is_empty() {
            return false;
        }
        let events = self.move_objects_raw(&ids, Zone::Exile);
        if remember {
            self.state.resolving.as_mut().unwrap().milled.extend(
                events
                    .iter()
                    .filter(|e| e.moved && e.destination == Zone::Exile)
                    .flat_map(|e| e.objects_after()),
            );
        }
        let moved = events
            .iter()
            .any(|event| event.moved && event.destination == Zone::Exile);
        self.finish_zone_events(&events, &[]);
        moved
    }

    pub(super) fn entering_subject(&self, item: &SpellView) -> Option<CardId> {
        item.entering_object
            .filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            })
            .map(|object| object.card)
    }

    fn subject_condition(
        &self,
        item: &SpellView,
        subject: Subject,
        filter: crate::cards::CreatureFilter,
    ) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let id = match subject {
            Subject::Entering => self.entering_subject(item),
            Subject::Source => self
                .on_battlefield(source.id)
                .then_some(source.id)
                .filter(|&id| self.object_ref(id) == source.object),
            Subject::Attached => self.attached_subject(item),
            Subject::Targets => match item.targets.as_slice() {
                [bound] if self.same_target_object(*bound) => match bound.target {
                    Target::Card(id) => Some(id),
                    _ => None,
                },
                _ => None,
            },
        };
        id.is_some_and(|id| self.creature_matches(filter, item.controller, source.object, id))
    }

    fn subject_has_subtype(&self, item: &SpellView, subject: Subject, subtype: &str) -> bool {
        let id = match subject {
            Subject::Entering => self.entering_subject(item),
            Subject::Source => item.source.and_then(|source| {
                (self.on_battlefield(source.id) && self.object_ref(source.id) == source.object)
                    .then_some(source.id)
            }),
            Subject::Attached => {
                if let Some(event) = &item.attachment_trigger {
                    (self.on_battlefield(event.recipient.card)
                        && self.object_ref(event.recipient.card) == event.recipient)
                        .then_some(event.recipient.card)
                } else {
                    self.attached_permanent(item)
                }
            }
            Subject::Targets => match item.targets.as_slice() {
                [bound] if self.same_target_object(*bound) => match bound.target {
                    Target::Card(id) => Some(id),
                    _ => None,
                },
                _ => None,
            },
        };
        id.is_some_and(|id| self.on_battlefield(id) && self.has_subtype(id, subtype))
    }

    pub(super) fn start_library_arrangement(
        &mut self,
        player: Player,
        amount: usize,
        surveil: bool,
    ) -> bool {
        let remaining: Vec<_> = self.state.players[player.index()]
            .library
            .iter()
            .rev()
            .filter(|&&id| self.state.objects[id as usize].is_card())
            .take(amount)
            .copied()
            .collect();
        if remaining.is_empty() {
            if amount != 0 {
                self.scry_or_surveil_event(player, 0);
            }
            return false;
        }
        self.state.resolving.as_mut().unwrap().library = Some(Box::new(LibraryChoice {
            surveil,
            remember_top: false,
            return_within_life_gained: false,
            return_noncreature_nonland: false,
            remaining,
            top: Vec::new(),
            bottom: Vec::new(),
            graveyard: Vec::new(),
        }));
        self.state.pending = Pending::EffectLibrary { player };
        true
    }

    pub(super) fn arrange_library(
        &mut self,
        player: Player,
        card: CardId,
        destination: LibraryDestination,
    ) {
        let choice = self
            .state
            .resolving
            .as_mut()
            .unwrap()
            .library
            .as_mut()
            .unwrap();
        let index = choice.remaining.iter().position(|&id| id == card).unwrap();
        choice.remaining.remove(index);
        match destination {
            LibraryDestination::Top => choice.top.push(card),
            LibraryDestination::Bottom => choice.bottom.push(card),
            LibraryDestination::Graveyard => choice.graveyard.push(card),
            LibraryDestination::Shuffle
            | LibraryDestination::SecondFromTop
            | LibraryDestination::NthFromTop(_) => {
                unreachable!("destination is not an arrangement action")
            }
        }
        if !choice.remaining.is_empty() {
            return;
        }
        let choice = self
            .state
            .resolving
            .as_mut()
            .unwrap()
            .library
            .take()
            .unwrap();
        let prior_top = self.top_library_card(player);
        let inspected = choice.top.len() + choice.bottom.len() + choice.graveyard.len();
        // No zone changes or observable partial rearrangement occur while choosing.
        // Surveilled cards enter the graveyard as one simultaneous event.
        // Freeze replacement plans while retained cards are still visible, then
        // reserve their specified positions before committing any shuffles.
        let events = self.move_objects_raw_with_library_positions(
            &choice.graveyard,
            Zone::Graveyard,
            Some((player, &choice.top, &choice.bottom)),
        );
        let mut return_cards = Vec::new();
        for event in &events {
            let card = event.before.reference.card;
            if event.moved
                && event.destination == Zone::Graveyard
                && self.object_ref(card) == event.after
                && self.state.objects[card as usize].zone == Zone::Graveyard
                && ((choice.return_within_life_gained
                    && u128::from(self.state.objects[card as usize].card.fixed_mana_value())
                        <= self.state.players[player.index()].life_gained_this_turn)
                    || (choice.return_noncreature_nonland
                        && self.current_kinds(card) & (1 | 2) == 0))
            {
                return_cards.push(event.after);
            }
        }
        let library = &mut self.state.players[player.index()].library;
        library.splice(0..0, choice.bottom.iter().rev().copied());
        library.extend(choice.top.iter().rev().copied());
        let top = self.top_library_card(player);
        if top != prior_top {
            self.forget_library_top(player);
        } else if inspected > 1 {
            let mut departures = events
                .iter()
                .filter(|event| event.moved && event.destination != Zone::Library);
            // If exactly one inspected card remains and every departure is
            // public, existing witnesses can deduce whether their top stayed.
            let survivor_is_inferable = choice.surveil
                && choice.bottom.is_empty()
                && departures.clone().count() + 1 == inspected
                && departures.all(|event| self.public_library_entry_redirect(event.after));
            if !survivor_is_inferable {
                // Private choices can change what witnesses know even when the
                // continuous reveal of the actual top card never stopped.
                self.forget_library_top_witnesses(player);
            }
        }
        let observed_top = choice.top.first().copied().or_else(|| {
            choice
                .bottom
                .first()
                .copied()
                .filter(|&card| top == Some(card))
        });
        if let Some(card) = observed_top {
            self.remember_private_library_top(player, player, self.object_ref(card));
        }
        if choice.remember_top {
            self.state.resolving.as_mut().unwrap().moved_count =
                Some(u64::try_from(choice.top.len()).capacity("surveil kept count exhausted"));
        }
        self.refresh_controllers();
        self.finish_zone_events(&events, &[]);
        let bottom = if choice.surveil {
            0
        } else {
            choice.bottom.len()
        };
        self.scry_or_surveil_event(player, bottom);
        for reference in return_cards {
            if self.object_ref(reference.card) == reference
                && self.state.objects[reference.card as usize].zone == Zone::Graveyard
            {
                self.move_object(reference.card, Zone::Hand);
            }
        }
        self.run_program();
    }

    fn scry_or_surveil_event(&mut self, player: Player, bottom: usize) {
        let bottom =
            std::num::NonZeroU32::new(u32::try_from(bottom).capacity("scry count exhausted"));
        self.state.players[player.index()].scried_or_surveilled_this_turn = true;
        let sources = self.indexed_trigger_sources(&self.state.scry_sources);
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let event = ability.condition.event();
                let records_bottom = event == TriggerCondition::ScryToBottom && bottom.is_some();
                if (records_bottom || event == TriggerCondition::ScryOrSurveil)
                    && source.controller == player
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                    && records_bottom
                {
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .scried_to_bottom = bottom;
                }
            }
        }
    }

    pub(super) fn next_stack_id(&mut self) -> u64 {
        let id = self.state.next_stack_id;
        self.state.next_stack_id = id.checked_add(1).capacity("stack identity exhausted");
        id
    }

    pub(super) fn lose_life(&mut self, player: Player, amount: i128) {
        let plan = self.plan_life_loss(player, amount, 0);
        self.apply_single_loss_plan(player, plan);
    }

    pub(super) fn lose_life_simultaneously(&mut self, amounts: [i128; 2]) {
        let mut plans = [
            life_loss::LossPlan::default(),
            life_loss::LossPlan::default(),
        ];
        let order = [self.state.active, self.state.active.other()];
        for player in order {
            plans[player.index()] = self.plan_life_loss(player, amounts[player.index()], 0);
        }
        for player in order {
            self.commit_loss_plan(player, &plans[player.index()]);
        }
        self.observe_loss_plans(&plans);
    }

    /// Pay a life cost, as distinct from an instruction that causes life loss.
    pub(super) fn pay_life(&mut self, player: Player, amount: i128) {
        if amount <= 0 {
            return;
        }
        let frozen = self.take_frozen_mana_life_payment();
        if let Some(None) = frozen {
            return;
        }
        if let Some(Some(receipt)) = &frozen {
            if receipt.player != player || receipt.amount != amount {
                self.fail_frozen_mana_replay();
                return;
            }
            if receipt.exiled.is_none() {
                if !self.retained_loss_possible(&receipt.loss) {
                    self.fail_frozen_mana_replay();
                    return;
                }
                self.apply_single_loss_plan(player, receipt.loss.clone());
                return;
            }
        }
        let applies = self.state.static_sources.iter().copied().any(|id| {
            let source = &self.state.objects[id as usize];
            source.zone == Zone::Battlefield
                && source.controller == player
                && self.printed_abilities_available(id)
                && source.card.static_ability_groups().iter().any(|group| {
                    group.fragments.iter().any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                        )
                    })
                })
        });
        if applies || frozen.is_some() {
            let entering = self
                .state
                .entry_batch
                .as_ref()
                .map_or(&[][..], |batch| batch.moves.as_slice());
            let count = usize::try_from(amount).unwrap_or(usize::MAX);
            let library = self.state.players[player.index()]
                .library
                .iter()
                .rev()
                .copied()
                .filter(|&id| self.state.objects[id as usize].is_card())
                .map(|id| self.object_ref(id));
            let cards = entries::life_replacement_exile_cards(library, count, entering);
            if let Some(Some(receipt)) = &frozen
                && receipt.exiled.as_ref() != cards.as_ref()
            {
                self.fail_frozen_mana_replay();
                return;
            }
            if let Some(cards) = cards {
                let ids: Vec<_> = cards.iter().map(|object| object.card).collect();
                self.record_cast_mana_life_payment(
                    player,
                    amount,
                    life_loss::LossPlan::default(),
                    Some(cards),
                );
                if !ids.is_empty() {
                    let events = self.move_objects_raw(&ids, Zone::Exile);
                    self.finish_zone_events(&events, &[]);
                }
                return;
            }
        }
        let plan = self.plan_life_loss(player, amount, 0);
        self.record_cast_mana_life_payment(player, amount, plan.clone(), None);
        self.apply_single_loss_plan(player, plan);
    }

    pub(super) fn lose_life_unobserved(&mut self, player: Player, amount: i128) {
        if amount <= 0 {
            return;
        }
        let state = &mut self.state.players[player.index()];
        state.life = state
            .life
            .checked_sub(amount)
            .capacity("life representation exhausted");
        state.life_lost_this_turn = state
            .life_lost_this_turn
            .checked_add(amount as u128)
            .capacity("life lost this turn representation exhausted");
    }

    pub(super) fn life_lost_event(&mut self, player: Player, amount: i128) {
        if amount <= 0 {
            return;
        }
        let active = self.state.active;
        let designation = &mut self.state.players[active.index()];
        if player != active
            && designation.speed > 0
            && designation.speed < 4
            && !designation.speed_triggered_this_turn
        {
            designation.speed_triggered_this_turn = true;
            self.queue_inherent_trigger(SourceLessRule::Speed, active);
        }
        let sources: Vec<_> = self
            .state
            .life_sources
            .iter()
            .filter(|&&id| {
                self.has_trigger(id, |a| {
                    matches!(
                        a.condition.event(),
                        TriggerCondition::LifeLost { .. }
                            | TriggerCondition::LifeLostExactly { .. }
                            | TriggerCondition::LifeGainedOrLostOwnTurn
                    )
                })
            })
            .map(|&id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let matched = match ability.condition.event() {
                    TriggerCondition::LifeLost { relation } => {
                        relation.matches(source.controller, player)
                    }
                    TriggerCondition::LifeLostExactly {
                        relation,
                        amount: expected,
                    } => {
                        amount == i128::from(expected)
                            && relation.matches(source.controller, player)
                    }
                    TriggerCondition::LifeGainedOrLostOwnTurn => {
                        source.controller == player && active == player
                    }
                    _ => false,
                };
                if matched && self.queue_trigger(&source, index) {
                    self.state.pending_triggers.last_mut().unwrap().life_event =
                        Some(LifeTriggerView { player, amount });
                }
            }
        }
    }

    pub(super) fn has_counter_batch_observers(&self) -> bool {
        self.state.counter_sources.iter().any(|&id| {
            self.has_trigger(id, |a| {
                matches!(
                    a.condition.event(),
                    TriggerCondition::CounterBatchOnControlledSubtype { .. }
                        | TriggerCondition::CounterBatchPlacedByYou { .. }
                        | TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                        | TriggerCondition::CountersPlacedOnRecipientByYou
                        | TriggerCondition::CreatureCountersPutByYou
                )
            })
        })
    }

    /// Dispatch once per observing ability after every recipient of a simultaneous
    /// placement has committed. The iterator borrows transient amounts; no event
    /// identity or latch is retained in owned game state.
    pub(super) fn counter_batch_added<'a>(
        &mut self,
        placements: impl Iterator<Item = (ObjectRef, &'a Counters, Player)> + Clone,
        player_placements: [Option<CounterPlacementView>; 2],
    ) {
        let sources: Vec<_> = self
            .state
            .counter_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.has_trigger(id, |a| {
                    matches!(
                        a.condition.event(),
                        TriggerCondition::CounterBatchOnControlledSubtype { .. }
                            | TriggerCondition::CounterBatchPlacedByYou { .. }
                            | TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                            | TriggerCondition::CountersPlacedOnRecipientByYou
                            | TriggerCondition::CreatureCountersPutByYou
                    )
                })
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let condition = ability.condition.event();
                match condition {
                    TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                    | TriggerCondition::CreatureCountersPutByYou => {
                        let positive = placements.clone().filter(|(_, amount, _)| amount.has_any());
                        for (position, (object, _, placed_by)) in positive.clone().enumerate() {
                            if !positive
                                .clone()
                                .take(position)
                                .any(|(previous, _, player)| {
                                    previous == object && player == placed_by
                                })
                                && placed_by == source.controller
                                && self.on_battlefield(object.card)
                                && self.object_ref(object.card) == object
                                && self.state.objects[object.card as usize].controller
                                    == source.controller
                                && match condition {
                                    TriggerCondition::CounterPlacedByYouOnControlledSubtypes {
                                        subtypes,
                                    } => subtypes
                                        .iter()
                                        .any(|subtype| self.has_subtype(object.card, subtype)),
                                    TriggerCondition::CreatureCountersPutByYou => {
                                        self.is_creature(object.card)
                                    }
                                    _ => unreachable!(),
                                }
                                && self.queue_trigger(&source, index)
                            {
                                self.state
                                    .pending_triggers
                                    .last_mut()
                                    .unwrap()
                                    .refer_objects([object]);
                            }
                        }
                    }
                    TriggerCondition::CounterBatchOnControlledSubtype { kind, subtype } => {
                        if placements.clone().any(|(object, amount, _)| {
                            amount.get(kind) != 0
                                && self.on_battlefield(object.card)
                                && self.object_ref(object.card) == object
                                && self.state.objects[object.card as usize].controller
                                    == source.controller
                                && self.has_subtype(object.card, subtype)
                        }) {
                            self.queue_trigger(&source, index);
                        }
                    }
                    TriggerCondition::CountersPlacedOnRecipientByYou => {
                        let mut recipients = std::collections::BTreeMap::<ObjectRef, u128>::new();
                        for (object, counters, placed_by) in placements.clone() {
                            if placed_by == source.controller
                                && counters.has_any()
                                && self.on_battlefield(object.card)
                                && self.object_ref(object.card) == object
                            {
                                let amount = recipients.entry(object).or_default();
                                *amount = amount
                                    .checked_add(counters.total())
                                    .capacity("counter placement total exhausted");
                            }
                        }
                        let permanent_placements =
                            recipients
                                .into_iter()
                                .map(|(object, amount)| CounterPlacementView {
                                    recipient: CounterRecipient::Permanent(object),
                                    placed_by: source.controller,
                                    amount,
                                });
                        for placement in
                            permanent_placements.chain(player_placements.into_iter().flatten())
                        {
                            if placement.placed_by == source.controller
                                && self.queue_trigger(&source, index)
                            {
                                let packet = self.state.pending_triggers.last_mut().unwrap();
                                packet.counter_placement = Some(Box::new(placement));
                                match placement.recipient {
                                    CounterRecipient::Permanent(object) => {
                                        packet.refer_objects([object])
                                    }
                                    CounterRecipient::Player(player) => {
                                        packet.event_player = Some(player)
                                    }
                                }
                            }
                        }
                    }
                    TriggerCondition::CounterBatchPlacedByYou { kind, filter } => {
                        let matching: Vec<_> = placements
                            .clone()
                            .filter(|&(object, amount, placed_by)| {
                                amount.get(kind) > 0
                                    && placed_by == source.controller
                                    && self.on_battlefield(object.card)
                                    && self.object_ref(object.card) == object
                                    && Self::count_object_matches(
                                        filter,
                                        source.reference,
                                        source.controller,
                                        object.card,
                                        &self.state.objects[object.card as usize],
                                        &|id| self.granted_subtypes(id),
                                        &|id, o| self.object_kinds(id, o),
                                    )
                            })
                            .map(|(object, _, _)| object)
                            .collect();
                        if !matching.is_empty() && self.queue_trigger(&source, index) {
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .refer_objects(matching);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    pub(super) fn self_counters_added(
        &mut self,
        object: ObjectRef,
        kind: CounterKind,
        amount: u64,
        placed_by: Player,
    ) {
        if amount == 0
            || !self.on_battlefield(object.card)
            || self.object_ref(object.card) != object
        {
            return;
        }
        let first_kind_this_turn = self.record_counter_kind_placement(object, kind);
        self.record_committed_counter_placement(
            object,
            placed_by,
            if kind == CounterKind::PlusOne {
                amount
            } else {
                0
            },
            kind == CounterKind::Lore,
        );
        if self.has_trigger(object.card, |a| {
            matches!(a.condition.event(), TriggerCondition::CounterThresholdCrossed { kind: expected, .. } if expected == kind)
        }) {
            let after = self.counter_count(object.card, kind);
            let before = after.checked_sub(amount).expect("committed placement amount");
            let source = self.object_view(object.card);
            for (index, ability) in source.trigger_templates() {
                if let TriggerCondition::CounterThresholdCrossed {
                    kind: expected,
                    threshold,
                } = ability.condition.event()
                    && kind == expected
                    && before < threshold
                    && threshold <= after
                {
                    self.queue_trigger(&source, index);
                }
            }
        }
        self.queue_state_triggers();
        if !self.state.counter_sources.is_empty() {
            let recipient = self.object_view(object.card);
            let observers: Vec<_> = self
                .state
                .counter_sources
                .iter()
                .copied()
                .map(|id| self.object_view(id))
                .collect();
            for source in observers {
                for (index, ability) in source.trigger_templates() {
                    let qualifies = match ability.condition.event() {
                        TriggerCondition::OtherCreatureCountersAdded {
                            kind: expected,
                            excluded_subtype,
                        } => {
                            expected == kind
                                && source.reference != object
                                && recipient.controller == source.controller
                                && recipient.is_creature()
                                && !recipient.has_subtype(excluded_subtype)
                        }
                        TriggerCondition::OtherCreatureCounterPlacedByYou { kind: expected } => {
                            expected == kind
                                && source.reference != object
                                && placed_by == source.controller
                                && recipient.is_creature()
                        }
                        TriggerCondition::FirstOtherControlledPermanentCountersAddedThisTurn {
                            kind: expected,
                        } => {
                            first_kind_this_turn
                                && kind == expected
                                && source.reference != object
                                && recipient.controller == source.controller
                        }
                        TriggerCondition::CounterPlacedByYou {
                            kind: expected,
                            filter,
                        } => {
                            expected == kind
                                && placed_by == source.controller
                                && Self::count_object_matches(
                                    filter,
                                    source.reference,
                                    source.controller,
                                    object.card,
                                    &self.state.objects[object.card as usize],
                                    &|id| self.granted_subtypes(id),
                                    &|id, o| self.object_kinds(id, o),
                                )
                        }
                        _ => false,
                    };
                    if qualifies && self.queue_trigger(&source, index) {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .set_event_object(EventObjectView {
                                object,
                                facts: EventObjectFacts::CountersPlaced { amount },
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                    }
                }
            }
        }
        if !self.has_trigger(object.card, |a| {
            matches!(a.condition.event(),
            TriggerCondition::SelfCountersAdded { kind: expected, .. }
            | TriggerCondition::FirstSelfCountersAddedThisTurn { kind: expected }
                if expected == kind)
        }) {
            return;
        }
        let source = self.object_view(object.card);
        for (index, ability) in source.trigger_templates() {
            let qualifies = match ability.condition.event() {
                TriggerCondition::SelfCountersAdded {
                    kind: expected,
                    controller_only,
                } => kind == expected && (!controller_only || source.controller == placed_by),
                TriggerCondition::FirstSelfCountersAddedThisTurn { kind: expected } => {
                    kind == expected && first_kind_this_turn
                }
                _ => false,
            };
            if qualifies {
                self.queue_trigger(&source, index);
            }
        }
    }

    pub(super) fn commit_life_gain(&mut self, player: Player, amount: i128) {
        if amount <= 0 {
            return;
        }
        let state = &mut self.state.players[player.index()];
        state.life = state
            .life
            .checked_add(amount)
            .capacity("life total exhausted");
        state.life_gained_this_turn = state
            .life_gained_this_turn
            .checked_add(amount as u128)
            .capacity("life gained this turn representation exhausted");
        state.life_gain_events_this_turn = state
            .life_gain_events_this_turn
            .checked_add(1)
            .capacity("life gain event count exhausted");
        let first = state.life_gain_events_this_turn == 1;
        let sources = self.indexed_trigger_sources(&self.state.life_sources);
        for (source, grant) in sources {
            if source.controller != player {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let matched = match ability.condition.event() {
                    TriggerCondition::LifeGained {
                        first_only,
                        own_turn,
                    } => (!first_only || first) && (!own_turn || self.state.active == player),
                    TriggerCondition::LifeGainedOrLostOwnTurn => self.state.active == player,
                    _ => false,
                };
                if matched && self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                    self.state.pending_triggers.last_mut().unwrap().life_event =
                        Some(LifeTriggerView { player, amount });
                    let extra = trigger_multiplicity::additional_life_gain_triggers(
                        &self.characteristic_query(),
                        source.id,
                        player,
                    );
                    self.add_event_trigger_multiplicity(extra);
                }
            }
        }
    }

    pub(super) fn death_trigger_sources(&self) -> Vec<ObjectView> {
        self.state
            .death_sources
            .iter()
            .map(|&id| self.object_view(id))
            .collect()
    }

    fn exact_source_in_zone(&self, item: &SpellView, zone: TargetZone) -> Option<CardId> {
        let source = item.source?;
        let zone = match zone {
            TargetZone::Battlefield => Zone::Battlefield,
            TargetZone::Graveyard => Zone::Graveyard,
        };
        (self.object_ref(source.id) == source.object
            && self.state.objects[source.id as usize].zone == zone)
            .then_some(source.id)
    }

    pub(super) fn zone_triggers(
        &mut self,
        event: &ZoneChange,
        death_sources: &[ObjectView],
        sources: &[ObjectView],
        entry_rules: entry_batch_triggers::EntryTriggerRules,
    ) {
        if !event.moved {
            return;
        }
        self.delayed_target_departure(event);
        self.temporary_departure_triggers(event);
        self.conditional_self_death_triggers(event);
        self.controlled_creature_death_triggers(event, death_sources);
        self.forget_self_grants(event);
        if event.before.zone == Zone::Battlefield {
            self.battlefield_departure_triggers(event);
            // A self-departure trigger needs only its frozen pre-event source.
            // This also covers exile/bounce paths which do not collect death observers.
            let source = &event.before;
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfLeaves
                    && self.queue_zone_trigger(source, index, event)
                {
                    self.capture_token_entry_departure_facts(event, ability.program);
                }
            }
        }
        if event.before.zone == Zone::Battlefield {
            // Departure triggers look back at the entire pre-event battlefield;
            // simultaneous departures still see each other exactly once.
            for source in death_sources {
                for (index, ability) in source.trigger_templates() {
                    if event.destination != Zone::Graveyard
                        && !matches!(
                            ability.condition.event(),
                            TriggerCondition::Sacrificed { .. }
                                | TriggerCondition::SacrificedByOpponent { .. }
                                | TriggerCondition::SacrificedByAny { .. }
                                | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
                        )
                    {
                        continue;
                    }
                    let matched = match ability.condition.event() {
                        TriggerCondition::AttachedCreatureDies => {
                            event.before.is_creature()
                                && source.attached_to == Some(event.before.reference)
                        }
                        TriggerCondition::DamagedCreatureDies => {
                            event.before.is_creature()
                                && self.state.permanent_damage_history.as_ref().is_some_and(
                                    |rows| {
                                        rows.iter().any(|row| {
                                            row.view.source == source.reference
                                                && row.view.recipient == event.before.reference
                                        })
                                    },
                                )
                        }
                        TriggerCondition::ReturnDeath(filter) => {
                            self.return_death_matches(filter, source, event)
                        }
                        TriggerCondition::SelfCreatureDies => {
                            source.reference == event.before.reference && event.before.is_creature()
                        }
                        TriggerCondition::SelfNontokenDies => {
                            source.reference == event.before.reference && !event.before.is_token()
                        }
                        TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary => event.before.is_creature(),
                        TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies(subtype) => {
                            source.reference != event.before.reference
                                && source.controller == event.before.controller
                                && !event.before.is_token()
                                && event.before.has_subtype(subtype)
                        }
                        TriggerCondition::SelfDies | TriggerCondition::SelfEntersOrDies => {
                            source.reference == event.before.reference
                        }
                        TriggerCondition::SelfDiesWithPowerAtLeast(minimum) => {
                            source.reference == event.before.reference
                                && event.before.is_creature()
                                && event.before.power >= minimum
                        }
                        condition @ (TriggerCondition::CreatureDiesWithCounters { relation }
                        | TriggerCondition::CreatureDiesWithCounter {
                            relation, ..
                        }) => {
                            let counters = &event.before.counters;
                            let matches_counters = match condition {
                                TriggerCondition::CreatureDiesWithCounter { kind, .. } => {
                                    counters.get(kind) > 0
                                }
                                _ => counters.has_any(),
                            };
                            event.before.is_creature()
                                && matches_counters
                                && match relation {
                                    CastRelation::You => {
                                        source.controller == event.before.controller
                                    }
                                    CastRelation::Opponent => {
                                        source.controller != event.before.controller
                                    }
                                    CastRelation::Any => true,
                                }
                        }
                        TriggerCondition::CreatureDiesWithPowerGreaterThanSource => {
                            event.before.is_creature() && event.before.power > source.power
                        }
                        condition @ TriggerCondition::CreatureDies { .. } => {
                            condition.matches_creature_death(source, &event.before)
                        }
                        condition @ (TriggerCondition::OtherControlledPermanentWithSubtypeDies { subtypes }
                        | TriggerCondition::OtherControlledNontokenPermanentWithSubtypeDies(subtypes)
                        | TriggerCondition::ControlledPermanentWithSubtypeDiesAny(subtypes)) => {
                            source.controller == event.before.controller
                                && (matches!(condition, TriggerCondition::ControlledPermanentWithSubtypeDiesAny(_))
                                    || source.reference != event.before.reference)
                                && (!matches!(condition, TriggerCondition::OtherControlledNontokenPermanentWithSubtypeDies(_))
                                    || !event.before.is_token())
                                && subtypes.iter().any(|subtype| event.before.has_subtype(subtype))
                        }
                        condition @ (TriggerCondition::ControlledLegendaryCreatureDies
                        | TriggerCondition::OtherControlledLegendaryCreatureDies) => {
                            source.controller == event.before.controller
                                && event.before.is_creature()
                                && event.before.is_legendary()
                                && (condition == TriggerCondition::ControlledLegendaryCreatureDies
                                    || source.reference != event.before.reference)
                        }
                        TriggerCondition::ControlledPermanentWithSubtypeDies(subtype) => {
                            source.controller == event.before.controller
                                && event.before.has_subtype(subtype)
                        }
                        TriggerCondition::SelfOrOtherControlledSubtypesDie(subtypes) => {
                            source.reference == event.before.reference
                                || source.controller == event.before.controller
                                    && subtypes.iter().any(|subtype| event.before.has_subtype(subtype))
                        }
                        condition @ (TriggerCondition::SelfOrOtherControlledNontokenSubtypeDies(subtype)
                        | TriggerCondition::SelfOrOtherControlledSubtypeDies(subtype)) => {
                            source.reference == event.before.reference
                                || (source.controller == event.before.controller
                                    && (matches!(condition, TriggerCondition::SelfOrOtherControlledSubtypeDies(_))
                                        || !event.before.is_token())
                                    && event.before.has_subtype(subtype))
                        }
                        TriggerCondition::NontokenSacrificedOrPermanentDiscarded(relation) => {
                            !event.before.is_token()
                                && event.sacrificed_by.is_some_and(|actor| relation.matches(source.controller, actor))
                        }
                        TriggerCondition::Sacrificed { filter: f, .. }
                        | TriggerCondition::SacrificedByOpponent { filter: f }
                        | TriggerCondition::SacrificedByAny { filter: f } => {
                            let (player, own_turn) = match ability.condition.event() {
                                TriggerCondition::Sacrificed { own_turn, .. } => {
                                    (Some(source.controller), own_turn)
                                }
                                TriggerCondition::SacrificedByOpponent { .. } => {
                                    (Some(source.controller.other()), false)
                                }
                                TriggerCondition::SacrificedByAny { .. } => (None, false),
                                _ => unreachable!(),
                            };
                            event
                                .sacrificed_by
                                .is_some_and(|actor| player.is_none_or(|p| p == actor))
                                && (!own_turn || self.state.active == source.controller)
                                && (!f.source_only || source.reference == event.before.reference)
                                && (!f.other || source.reference != event.before.reference)
                                && (f.kinds == 0 || event.before.kinds & u16::from(f.kinds) != 0)
                                && (!f.nonland || event.before.kinds & 2 == 0)
                                && event.before.keywords.contains(f.keywords)
                                && f.tokens
                                    .is_none_or(|token| event.before.is_token() == token)
                                && f.subtype
                                    .is_none_or(|subtype| event.before.has_subtype(subtype))
                        }
                        condition @ (TriggerCondition::CreatureDiesWithMaximumStat { relation, maximum }
                        | TriggerCondition::CreatureDiesWithMaximumToughness { relation, maximum }) => {
                            event.before.is_creature()
                                && (event.before.toughness <= i128::from(maximum)
                                    || (matches!(condition, TriggerCondition::CreatureDiesWithMaximumStat { .. })
                                        && event.before.power <= i128::from(maximum)))
                                && match relation {
                                    CastRelation::You => {
                                        source.controller == event.before.controller
                                    }
                                    CastRelation::Opponent => {
                                        source.controller != event.before.controller
                                    }
                                    CastRelation::Any => true,
                                }
                        }
                        TriggerCondition::CreatureDiesFiltered { filter }
                        | TriggerCondition::CreatureDiesAttackState { filter, .. } => {
                            event.before.is_creature()
                                && match ability.condition.event() {
                                    TriggerCondition::CreatureDiesAttackState {
                                        attacking, ..
                                    } => event.before.attacking == attacking,
                                    _ => true,
                                }
                                && filter.matches_characteristics(
                                    event.before.card,
                                    event.before.is_token(),
                                    event.before.kinds,
                                    event.before.granted_subtypes,
                                    event.before.controller == source.controller,
                                    event.before.reference == source.reference,
                                    event.before.attacking,
                                )
                                && event.before.keywords.contains(filter.keyword)
                        }
                        TriggerCondition::PermanentToGraveyard {
                            kinds,
                            relation,
                            exclude_source_kinds,
                        } => {
                            let related = match relation {
                                CastRelation::You => source.controller == event.before.controller,
                                CastRelation::Opponent => {
                                    source.controller != event.before.controller
                                }
                                CastRelation::Any => true,
                            };
                            let allowed_kinds = if source.reference == event.before.reference {
                                kinds & !exclude_source_kinds
                            } else {
                                kinds
                            };
                            related && event.before.kinds & allowed_kinds != 0
                        }
                        _ => false,
                    };
                    if matched && self.queue_zone_trigger(source, index, event) {
                        self.capture_battlefield_departure_facts(event, ability.program);
                        if let TriggerCondition::ReturnDeath(filter) = ability.condition.event() {
                            self.capture_return_death(event, filter);
                        }
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .capture_event_return(event, ability.program);
                        if ability.program.iter().any(|i| {
                            matches!(i, Instruction::ScheduleSacrificedArtifactCopy { .. })
                        }) {
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .captured_artifact_copy = Some(Box::new(
                                event
                                    .before
                                    .copy_recipe
                                    .unwrap_or_else(|| CopyRecipe::new(event.before.card)),
                            ));
                        }
                    }
                }
            }
        }
        if event.destination != Zone::Battlefield {
            return;
        }
        // All entries in a simultaneous batch see the same post-event sources.
        let entered = self.object_view(event.after.card);
        if event.token_created {
            // A token's creator is its owner. An entry replacement can give a different
            // player control, and a permanent spell copy becoming a token wasn't created.
            for source in sources
                .iter()
                .filter(|s| s.zone == Zone::Battlefield && s.controller == event.before.owner)
            {
                for (index, ability) in source.trigger_templates() {
                    if let TriggerCondition::YouCreateTokenWithSubtype(subtype) =
                        ability.condition.event()
                        && self.has_subtype(entered.id, subtype)
                        && self.queue_trigger(source, index)
                    {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .entering_object = Some(entered.reference);
                    }
                }
            }
        }
        if entry_rules.suppresses_entrant(&entered) {
            return;
        }
        self.queue_exile_landfall_returns(&entered);
        let first_entry_trigger = self.state.pending_triggers.len();
        self.temporary_land_entry_triggers(event, &entered, entry_rules);
        for provider in sources {
            for (index, ability) in provider.trigger_templates() {
                let granted = if ability.condition.is_granted() {
                    if ability.condition.event() != TriggerCondition::CreatureEntersYou {
                        continue;
                    }
                    let Some(grant) = self.attachment_trigger_source(provider, index) else {
                        continue;
                    };
                    Some(grant)
                } else {
                    None
                };
                let (recipient, grants) = granted.unzip();
                let source = recipient.as_ref().unwrap_or(provider);
                if entry_rules.suppresses_source(source) {
                    continue;
                }
                let same = source.reference == event.after;
                let yours = source.controller == entered.controller;
                let matched = match ability.condition.event() {
                    TriggerCondition::SelfDiesWithCounters
                    | TriggerCondition::SelfDiesWithCounterAtLeast { .. }
                    | TriggerCondition::InZone { .. }
                    | TriggerCondition::ManaSpentAboveSourcePower(_)
                    | TriggerCondition::ManaSpentBelowValue(_)
                    | TriggerCondition::ManaSpent { .. }
                    | TriggerCondition::CreatureManaSpent { .. }
                    | TriggerCondition::TreasureManaSpent(_)
                    | TriggerCondition::SnowManaMatchingSpellColor(_)
                    | TriggerCondition::Granted(_)
                    | TriggerCondition::CopiedTemplate(_)
                    | TriggerCondition::OncePerTurn(_)
                    | TriggerCondition::OncePerIncarnation(_)
                    | TriggerCondition::DuringOpponentsTurn(_)
                    | TriggerCondition::When { .. }
                    | TriggerCondition::SpellCastMatchingSourceCounters { .. }
                    | TriggerCondition::InterveningIf { .. } => {
                        unreachable!("unwrapped event")
                    }
                    TriggerCondition::CastFromHand(_)
                    | TriggerCondition::CastFromExile(_)
                    | TriggerCondition::CastFromOwnGraveyard(_)
                    | TriggerCondition::PlayFromOutsideOwnHand(_) => {
                        unreachable!("unwrapped event")
                    }
                    TriggerCondition::SelfEntersIfCast => same && event.was_cast,
                    TriggerCondition::SelfEntersEscaped => {
                        same && event.cast_event.as_ref().is_some_and(|cast| cast.escaped)
                    }
                    TriggerCondition::SelfEntersIfCastByController => {
                        same && event.was_cast
                            && event
                                .cast_event
                                .as_ref()
                                .is_some_and(|cast| cast.controller == source.controller)
                    }
                    TriggerCondition::SelfEntersIfCastOrdinal(ordinal) => {
                        same && event.was_cast
                            && event.cast_event.as_ref().is_some_and(|cast| {
                                cast.controller == source.controller && cast.cast_ordinal == ordinal
                            })
                    }
                    TriggerCondition::SelfEntersIfCastFromOwnHand => {
                        same && event.was_cast
                            && event.cast_event.as_ref().is_some_and(|cast| {
                                cast.controller == source.controller && cast.cast_from_own_hand
                            })
                    }
                    TriggerCondition::ControlledSubtypeEntersIfCastByController(subtype) => {
                        yours
                            && entered.has_subtype(subtype)
                            && event.was_cast
                            && event
                                .cast_event
                                .as_ref()
                                .is_some_and(|cast| cast.controller == source.controller)
                    }
                    TriggerCondition::ControlledPermanentEntersFrom(zone) => {
                        yours && event.before.zone == zone
                    }
                    TriggerCondition::ControlledPermanentTransformsOrEntersTransformed => {
                        yours
                            && source.zone == Zone::Battlefield
                            && ability_world::CharacteristicWorld::is_transformed(
                                self,
                                entered.reference.card,
                            )
                    }
                    TriggerCondition::CreatureEntersFromYourGraveyard => {
                        event.before.zone == Zone::Graveyard
                            && event.before.owner == source.controller
                            && entered.is_creature()
                    }
                    TriggerCondition::SelfEntersFromYourHand => {
                        same && event.before.zone == Zone::Hand
                            && event.before.owner == source.controller
                    }
                    TriggerCondition::SelfEntersFromGraveyard => {
                        same && event.before.zone == Zone::Graveyard
                    }
                    TriggerCondition::SelfEntersFromYourGraveyard => {
                        same && event.before.zone == Zone::Graveyard
                            && event.before.owner == entered.controller
                    }
                    condition @ (TriggerCondition::SelfEntersIfCastFromYourGraveyard
                    | TriggerCondition::SelfEntersFromOrCastFromYourGraveyard) => {
                        same && event.before.owner == source.controller
                            && ((condition
                                == TriggerCondition::SelfEntersFromOrCastFromYourGraveyard
                                && event.before.zone == Zone::Graveyard)
                                || (event.was_cast
                                    && event.cast_origin == Some(Zone::Graveyard)
                                    && event
                                        .cast_event
                                        .as_ref()
                                        .is_some_and(|cast| cast.controller == source.controller)))
                    }
                    TriggerCondition::SelfEntersWithWebSlinging => {
                        same && event
                            .cast_event
                            .as_ref()
                            .is_some_and(|cast| cast.web_slinging_return_mana_value.is_some())
                    }
                    TriggerCondition::SelfEvokedEnters => same && event.evoked,
                    TriggerCondition::SelfEntersManaSpent { color, minimum } => {
                        same && event.cast_event.as_ref().is_some_and(|e| {
                            e.payment
                                .get(usize::from(color))
                                .is_some_and(|n| *n >= minimum)
                        })
                    }
                    TriggerCondition::SelfNontokenEnters => same && !entered.is_token(),
                    TriggerCondition::SelfEntersUntapped => same && !entered.tapped,
                    TriggerCondition::SelfOffspring => same && event.offspring_paid,
                    TriggerCondition::SelfKicked => same && event.kicked,
                    TriggerCondition::SelfKickedAtLeast(minimum) => {
                        same && event.kicker_count >= minimum
                    }
                    TriggerCondition::SelfGiftEnters => same && event.gift.is_some(),
                    TriggerCondition::SelfBargained => same && event.bargained,
                    TriggerCondition::SelfEvidence => same && event.evidence_collected,
                    TriggerCondition::EvidenceCollected
                    | TriggerCondition::YouRolledDice
                    | TriggerCondition::YouRolledNatural(_)
                    | TriggerCondition::ScryOrSurveil
                    | TriggerCondition::ScryToBottom
                    | TriggerCondition::DiscoveredYou
                    | TriggerCondition::Proliferated(_)
                    | TriggerCondition::Chapter { .. } => false,
                    TriggerCondition::SelfEnters
                    | TriggerCondition::Backup
                    | TriggerCondition::SelfEntersOrBecomesTapped
                    | TriggerCondition::SelfEntersOrTargetedByAuraSpell { .. }
                    | TriggerCondition::SelfEntersOrTransforms
                    | TriggerCondition::SelfEntersOrTurnsFaceUp
                    | TriggerCondition::SelfEntersOrAttacks
                    | TriggerCondition::SelfEntersOrAttacksWhileSaddled
                    | TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies(_)
                    | TriggerCondition::SelfEntersOrDies => same,
                    TriggerCondition::CreaturesFromGraveyardEnterYou { .. }
                    | TriggerCondition::CreaturesEnterYouWithoutManaSpent
                    | TriggerCondition::NontokenCreaturesEnterFromExile
                    | TriggerCondition::SelfBecomesPlotted
                    | TriggerCondition::SelfTransforms
                    | TriggerCondition::ControlledPermanentTransforms { .. }
                    | TriggerCondition::OtherControlledNonlandReturnedToOwnersHand
                    | TriggerCondition::NoncreaturePermanentsReturnedToHand
                    | TriggerCondition::OpponentTargetsControlledCreatureOrSpell
                    | TriggerCondition::OpponentTargetsControlledCreature
                    | TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(_)
                    | TriggerCondition::OpponentTargetsControlledPermanent
                    | TriggerCondition::OpponentTargetsControllerOrOtherPermanent
                    | TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent
                    | TriggerCondition::ControlledCreatureTargetedByBackup
                    | TriggerCondition::ControlledCreatureTargetedBySpell
                    | TriggerCondition::CommittedCrime
                    | TriggerCondition::YouCreateTokenWithSubtype(_)
                    | TriggerCondition::TokensEnterYou
                    | TriggerCondition::FilteredEntersBatchYou { .. }
                    | TriggerCondition::TokensEnterOpponent
                    | TriggerCondition::CreatureAbilityActivated
                    | TriggerCondition::AbilityActivatedTargetingCreatureOrPlayer
                    | TriggerCondition::NinjutsuActivated
                    | TriggerCondition::BoastActivatedBy(_)
                    | TriggerCondition::NonmanaAbilityActivated
                    | TriggerCondition::NonmanaAbilityActivatedBy(_)
                    | TriggerCondition::ManaAbilityResolved
                    | TriggerCondition::EnchantedPlayerCastsChosenName
                    | TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell
                    | TriggerCondition::InstantSorceryCastOrCopied(_)
                    | TriggerCondition::OpponentCastsOrActivatesChosenName
                    | TriggerCondition::OpponentCastsChosenName
                    | TriggerCondition::ExhaustAbilityActivated
                    | TriggerCondition::DelayedExhaustAbilityActivated
                    | TriggerCondition::DelayedTargetEvent
                    | TriggerCondition::DelayedTargetControlLostWhileAttached
                    | TriggerCondition::OpponentTakesPermanent
                    | TriggerCondition::ControlledAuraAttachesToOpponentNonland
                    | TriggerCondition::ControlledAuraAttachesToControlledCreature
                    | TriggerCondition::SelfBecomesAttachedToCreature
                    | TriggerCondition::LoyaltyAbilityActivated
                    | TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype(_)
                    | TriggerCondition::LoyaltyAbilityActivatedRemoving(_)
                    | TriggerCondition::OpponentLoyaltyAbilityActivated
                    | TriggerCondition::CardsLeaveGraveyard
                    | TriggerCondition::CardsLeaveGraveyardKinds(_)
                    | TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                    | TriggerCondition::CardsPutIntoExile
                    | TriggerCondition::CreatureCardLeavesYourGraveyard
                    | TriggerCondition::PermanentCardsEnterYourGraveyard
                    | TriggerCondition::CreatureCardsEnterYourGraveyard
                    | TriggerCondition::CreatureCardsEnterAnyGraveyard
                    | TriggerCondition::LandCardEntersYourGraveyard
                    | TriggerCondition::CreatureCardEntersYourGraveyard
                    | TriggerCondition::LandCardsEnterYourGraveyard
                    | TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary
                    | TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary
                    | TriggerCondition::CardsEnterYourGraveyardFromLibrary
                    | TriggerCondition::LandCardsEnterYourGraveyardFromLibrary
                    | TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                    | TriggerCondition::SelfExiledWhileCrafting
                    | TriggerCondition::CreatureExploresYou
                    | TriggerCondition::SelfTurnedFaceUp
                    | TriggerCondition::PermanentYouControlTurnedFaceUp
                    | TriggerCondition::SelfOrControlledCreatureTurnedFaceUp
                    | TriggerCondition::YouTurnPermanentFaceUp
                    | TriggerCondition::YouManifestDread
                    | TriggerCondition::YouForetell
                    | TriggerCondition::CreatureExploresCardYou { .. }
                    | TriggerCondition::SelfExploits
                    | TriggerCondition::ControlledCreatureExploitsNontoken
                    | TriggerCondition::Foraged
                    | TriggerCondition::GiftGiven
                    | TriggerCondition::BendsYou
                    | TriggerCondition::OwnAttackerAbilityTriggered
                    | TriggerCondition::PermanentEntryCausedAbilityToTrigger
                    | TriggerCondition::FoodsSacrificed
                    | TriggerCondition::Reflexive
                    | TriggerCondition::DelayedSpellCastAny
                    | TriggerCondition::DelayedSpellCastSubtype(_)
                    | TriggerCondition::DelayedSpellCastCreature
                    | TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { .. }
                    | TriggerCondition::DelayedSpellCastSourcePower
                    | TriggerCondition::Ward
                    | TriggerCondition::SelfTargeted { .. }
                    | TriggerCondition::FirstTargetedByController
                    | TriggerCondition::CardDrawn { .. }
                    | TriggerCondition::FirstCardDrawnInOwnDrawStep
                    | TriggerCondition::CaseSolved(_)
                    | TriggerCondition::LibrarySearched { .. }
                    | TriggerCondition::SpellCastUsingSourceMana(_)
                    | TriggerCondition::FirstSpellKindOrOtherCreatureType { .. }
                    | TriggerCondition::BecomesClassLevel(_)
                    | TriggerCondition::SelfDiscarded
                    | TriggerCondition::SelfDiscardedByOpponentEffect
                    | TriggerCondition::Madness
                    | TriggerCondition::SelfCycled
                    | TriggerCondition::Discarded { .. }
                    | TriggerCondition::Cycled { .. }
                    | TriggerCondition::FirstDiscardEachTurn
                    | TriggerCondition::DiscardedKinds { .. }
                    | TriggerCondition::DiscardedSubtypeOrDisturb(_)
                    | TriggerCondition::DiscardedKindsOneOrMore { .. }
                    | TriggerCondition::DiscardedOneOrMoreExcludingKinds { .. }
                    | TriggerCondition::ControlledCreatureCombatDamageOwnTurn
                    | TriggerCondition::SourceDealtDamage
                    | TriggerCondition::SourceDealtDamageAtLeast(_)
                    | TriggerCondition::SourceDealtDamageToCreatureSubtype(_)
                    | TriggerCondition::SourceDealtCombatDamage
                    | TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker
                    | TriggerCondition::SourceCombatDamagePlayerOrBattle
                    | TriggerCondition::ControlledCombatDamageCohort(_)
                    | TriggerCondition::ControlledCreatureCombatDamagePlayerCohort
                    | TriggerCondition::ControlledCreatureCombatDamageOpponentCohort
                    | TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(_)
                    | TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(_)
                    | TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker
                    | TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker
                    | TriggerCondition::AttachedDealtCombatDamage
                    | TriggerCondition::AttachedDealtCombatDamageToPlayer
                    | TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle
                    | TriggerCondition::DamagedCreatureDies
                    | TriggerCondition::StateControllerLacksLegendarySubtype(_)
                    | TriggerCondition::StateCounterAtLeast { .. }
                    | TriggerCondition::OwnUntapStepUntaps
                    | TriggerCondition::CounterThresholdCrossed { .. }
                    | TriggerCondition::PlayerDamaged { .. }
                    | TriggerCondition::AttachedPlayerDamaged
                    | TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer
                    | TriggerCondition::CombatDamageToController
                    | TriggerCondition::CreatureDamaged { .. }
                    | TriggerCondition::PermanentDamaged { .. }
                    | TriggerCondition::ExcessNoncombatDamageToCreatures { .. }
                    | TriggerCondition::ExcessDamageToCreatureOrPlaneswalker { .. }
                    | TriggerCondition::SelfDamaged
                    | TriggerCondition::SelfDamagedAtLeast(_)
                    | TriggerCondition::SelfDamagedBySource
                    | TriggerCondition::SelfDamagedBySourceTrackController
                    | TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent
                    | TriggerCondition::AttachedCreatureDamaged
                    | TriggerCondition::ControlledSpellDamagesSoleCreatureTarget
                    | TriggerCondition::ControlledSpellDealsDamage
                    | TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle
                    | TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness
                    | TriggerCondition::SelfDies
                    | TriggerCondition::SelfDiesWithPowerAtLeast(_)
                    | TriggerCondition::SelfNontokenDies
                    | TriggerCondition::SelfCreatureDies
                    | TriggerCondition::SelfLeaves
                    | TriggerCondition::PermanentLeaves(_)
                    | TriggerCondition::BattlefieldDeparture(_)
                    | TriggerCondition::BattlefieldDepartureBatch(_)
                    | TriggerCondition::SelfOrControlledPermanentDies(_)
                    | TriggerCondition::CreatureBlockingSourceDies
                    | TriggerCondition::OpponentHighestPowerCreatureDies
                    | TriggerCondition::ChosenCreatureLeaves
                    | TriggerCondition::ChosenPlayerLosesGame
                    | TriggerCondition::ReturnDeath(_)
                    | TriggerCondition::CreatureDies { .. }
                    | TriggerCondition::CreatureDiesWithCounters { .. }
                    | TriggerCondition::CreatureDiesWithCounter { .. }
                    | TriggerCondition::OtherControlledPermanentWithSubtypeDies { .. }
                    | TriggerCondition::OtherControlledNontokenPermanentWithSubtypeDies(_)
                    | TriggerCondition::ControlledPermanentWithSubtypeDies(_)
                    | TriggerCondition::ControlledPermanentWithSubtypeDiesAny(_)
                    | TriggerCondition::SelfOrOtherControlledSubtypesDie(_)
                    | TriggerCondition::SelfOrOtherControlledSubtypeDies(_)
                    | TriggerCondition::SelfOrOtherControlledNontokenSubtypeDies(_)
                    | TriggerCondition::ControlledLegendaryCreatureDies
                    | TriggerCondition::OtherControlledLegendaryCreatureDies
                    | TriggerCondition::AttachedCreatureDies
                    | TriggerCondition::PermanentToGraveyard { .. }
                    | TriggerCondition::CreatureDiesWithPowerGreaterThanSource
                    | TriggerCondition::CreatureDiesWithMaximumStat { .. }
                    | TriggerCondition::CreatureDiesWithMaximumToughness { .. }
                    | TriggerCondition::CreatureDiesBatch { .. }
                    | TriggerCondition::PermanentDiesBatch { .. }
                    | TriggerCondition::CreatureDiesFiltered { .. }
                    | TriggerCondition::CreatureDiesAttackState { .. }
                    | TriggerCondition::Sacrificed { .. }
                    | TriggerCondition::SacrificedByOpponent { .. }
                    | TriggerCondition::SacrificedByAny { .. }
                    | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
                    | TriggerCondition::LifeGained { .. }
                    | TriggerCondition::LifeLost { .. }
                    | TriggerCondition::LifeLostExactly { .. }
                    | TriggerCondition::LifeGainedOrLostOwnTurn
                    | TriggerCondition::SelfCountersAdded { .. }
                    | TriggerCondition::FirstSelfCountersAddedThisTurn { .. }
                    | TriggerCondition::FirstOtherControlledPermanentCountersAddedThisTurn {
                        ..
                    }
                    | TriggerCondition::CreatureAttacksYou { .. }
                    | TriggerCondition::CreaturesAttackYou
                    | TriggerCondition::OpponentAttacksYourPlaneswalkers
                    | TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(_)
                    | TriggerCondition::PlayerAttacksWithAtLeast(_)
                    | TriggerCondition::OpponentAttacked
                    | TriggerCondition::OtherCreatureCountersAdded { .. }
                    | TriggerCondition::OtherCreatureCounterPlacedByYou { .. }
                    | TriggerCondition::CounterPlacedByYou { .. }
                    | TriggerCondition::ControlledCreatureCountersPlaced { .. }
                    | TriggerCondition::ControlledCreatureCounterPlaced(_)
                    | TriggerCondition::CounterBatchPlacedByYou { .. }
                    | TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                    | TriggerCondition::CountersPlacedOnRecipientByYou
                    | TriggerCondition::CreatureCountersPutByYou
                    | TriggerCondition::AttackDeclared { .. }
                    | TriggerCondition::CreaturesAttackDeclared { .. }
                    | TriggerCondition::FirstAttackWithTotalPowerAtLeast(_)
                    | TriggerCondition::AttackPlayer(_)
                    | TriggerCondition::AttackPlayerExcludingSubtype(_)
                    | TriggerCondition::AttackPlayerWithPowerAtLeast(_)
                    | TriggerCondition::AttackPlayerWithEquippedCreatures
                    | TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(_)
                    | TriggerCondition::ControlledCounteredCreaturesAttackDeclaration
                    | TriggerCondition::SelfMutates
                    | TriggerCondition::ControlledCreatureMutates
                    | TriggerCondition::SelfAttacks
                    | TriggerCondition::EnlistBonus
                    | TriggerCondition::SelfEnlists
                    | TriggerCondition::SelfAttacksBattle
                    | TriggerCondition::SelfAttacksDefendingPlayer
                    | TriggerCondition::SelfAttacksUnlessDefenderControlsCreatureSubtype(_)
                    | TriggerCondition::SelfAttacksPlayerWithMostLife
                    | TriggerCondition::SelfAttacksIfEquipped
                    | TriggerCondition::SelfFirstAttack
                    | TriggerCondition::SelfAttacksAlone
                    | TriggerCondition::SelfAttacksWithOthers
                    | TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(_)
                    | TriggerCondition::SelfAttacksWithOtherSubtype(_)
                    | TriggerCondition::SelfAttacksWithGreaterPower
                    | TriggerCondition::SelfAttacksWithTotalPowerAtLeast(_)
                    | TriggerCondition::CounterBatchOnControlledSubtype { .. }
                    | TriggerCondition::SelfTrains
                    | TriggerCondition::SelfAttacksWithCreatureToken
                    | TriggerCondition::ControlledCreatureAttacksAlone
                    | TriggerCondition::ControlledAttackWithExactly(_)
                    | TriggerCondition::SelfAttacksWithOneCompanion
                    | TriggerCondition::ControlledSubtypeAttacksAlone(_)
                    | TriggerCondition::ControlledCreatureAttacksOrBlocks
                    | TriggerCondition::DelayedCreatureAttacksAlone
                    | TriggerCondition::DelayedCreatureAttacksSubtypeAny(_)
                    | TriggerCondition::DelayedControlledCreatureAttacksSubtypeAny(_)
                    | TriggerCondition::SelfAttacksOrBlocks
                    | TriggerCondition::SelfBlocksCreatureWithKeyword(_)
                    | TriggerCondition::SelfBlocksCreature
                    | TriggerCondition::SelfBlocksOrBecomesBlockedByCreature
                    | TriggerCondition::SelfBecomesBlockedByCreature
                    | TriggerCondition::SelfBecomesBlocked
                    | TriggerCondition::SourceOrEquippedCreatureBecomesBlocked
                    | TriggerCondition::EquippedCreatureBecomesBlocked
                    | TriggerCondition::ControlledSubtypeBecomesBlocked(_)
                    | TriggerCondition::ControlledCreatureBecomesBlocked
                    | TriggerCondition::ControlledKeywordCreatureBecomesBlocked(_)
                    | TriggerCondition::ControlledCreatureAttacks
                    | TriggerCondition::OtherControlledToxicCreatureAttacks
                    | TriggerCondition::OtherControlledCreatureAttacks
                    | TriggerCondition::ControlledSuspectedCreaturesAttack
                    | TriggerCondition::CrewedVehicleAttacks
                    | TriggerCondition::ControlledSubtypeAttackDeclaration(_)
                    | TriggerCondition::ControlledSubtypeAttacks { .. }
                    | TriggerCondition::ControlledSubtypeAttacksAny(_)
                    | TriggerCondition::ControlledSubtypeAttackAtLeast { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithKeyword(_)
                    | TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness
                    | TriggerCondition::ControlledCreatureWithKeywordAttackDeclaration(_)
                    | TriggerCondition::ControlledCreatureWithKeywordAttackDeclarationAtLeast {
                        ..
                    }
                    | TriggerCondition::ControlledCreatureAttacksWithCounter(_)
                    | TriggerCondition::ControlledCreatureAttacksPlayerAlone
                    | TriggerCondition::OpponentCreatureBlocksSmall
                    | TriggerCondition::ControlledEquippedCreatureAttacks
                    | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                    | TriggerCondition::SelfAttacksWhileSaddled
                    | TriggerCondition::SelfSaddledFirst
                    | TriggerCondition::SelfBecomesCrewed { .. }
                    | TriggerCondition::SelfCrewsOrSaddles
                    | TriggerCondition::SelfPaysTeamwork
                    | TriggerCondition::EquippedAttacks
                    | TriggerCondition::EquippedAttacksAlone
                    | TriggerCondition::GrantedAttacks
                    | TriggerCondition::AttachedAttacks
                    | TriggerCondition::AttachedAttacksOrBlocks
                    | TriggerCondition::AttachedCreatureBecomesTapped
                    | TriggerCondition::AttachedBecomesUntapped
                    | TriggerCondition::SelfBecomesTapped
                    | TriggerCondition::SelfBecomesUntapped
                    | TriggerCondition::ControlledCreaturesBecomeTapped
                    | TriggerCondition::ControlledPermanentBecomesTapped { .. }
                    | TriggerCondition::ControlledPermanentsOfSubtypeTapped { .. }
                    | TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped(_)
                    | TriggerCondition::ControlledCreatureFirstTapOwnTurn
                    | TriggerCondition::OpponentCreatureTappedByYou { .. }
                    | TriggerCondition::SelfCast
                    | TriggerCondition::SelfCastKicked
                    | TriggerCondition::SelfCastAfterRangedSacrifice
                    | TriggerCondition::SelfCastOrAttacks
                    | TriggerCondition::SpellCast { .. }
                    | TriggerCondition::SpellCastOrLandPlayed
                    | TriggerCondition::SpellCastOrLandPlayedBy(_)
                    | TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(_)
                    | TriggerCondition::PlayCardExiledWithSource
                    | TriggerCondition::ModalSpellCastByYou
                    | TriggerCondition::FaceDilemma(_)
                    | TriggerCondition::ManaSpentForSpell
                    | TriggerCondition::Expend(_)
                    | TriggerCondition::DungeonRoom
                    | TriggerCondition::DungeonCompleted
                    | TriggerCondition::DayNightChanged
                    | TriggerCondition::AtStep { .. }
                    | TriggerCondition::AtStepWithLinkedExile { .. } => false,
                    TriggerCondition::PermanentEntersYou {
                        kinds,
                        nontoken,
                        subtype,
                        include_source,
                    } => {
                        yours
                            && if same {
                                include_source
                            } else {
                                (kinds == 0 || entered.kinds & kinds != 0)
                                    && (!nontoken || entered.token.is_none())
                                    && subtype.is_none_or(|t| entered.has_subtype(t))
                            }
                    }
                    TriggerCondition::FilteredEntersAny(predicate) => {
                        self.entry_predicate_matches(predicate, source, &entered)
                    }
                    TriggerCondition::FilteredEntersOpponent(predicate) => {
                        !yours && self.entry_predicate_matches(predicate, source, &entered)
                    }
                    TriggerCondition::OtherFilteredEntersYou(predicate)
                    | TriggerCondition::FilteredEntersYou(predicate) => {
                        yours
                            && (!same
                                || matches!(
                                    ability.condition.event(),
                                    TriggerCondition::FilteredEntersYou(_)
                                ))
                            && self.entry_predicate_matches(predicate, source, &entered)
                    }
                    TriggerCondition::FilteredEntersOrTurnsFaceUpYou {
                        entry,
                        other_on_entry,
                        ..
                    } => {
                        yours
                            && (!other_on_entry || !same)
                            && self.entry_predicate_matches(entry, source, &entered)
                    }
                    TriggerCondition::OtherCreatureEntersYouIfGreaterStats => {
                        yours
                            && !same
                            && CreatureComparisonFacts::from_view(&entered)
                                .greater_than(CreatureComparisonFacts::from_view(source))
                    }
                    TriggerCondition::OtherCreatureEntersYou => {
                        yours && !same && entered.is_creature()
                    }
                    TriggerCondition::CreatureEnters { relation, other } => {
                        entered.is_creature()
                            && (!other || !same)
                            && match relation {
                                CastRelation::You => yours,
                                CastRelation::Opponent => !yours,
                                CastRelation::Any => true,
                            }
                    }
                    TriggerCondition::OtherSubtypeEntersYou(subtype) => {
                        yours && !same && entered.has_subtype(subtype)
                    }
                    TriggerCondition::SelfOrOtherSubtypeEntersYou(subtype) => {
                        same || yours && entered.has_subtype(subtype)
                    }
                    TriggerCondition::SubtypeEntersYou(subtype) => {
                        yours && entered.has_subtype(subtype)
                    }
                    TriggerCondition::SubtypeEntersYouWithOthers { subtype, minimum } => {
                        yours
                            && entered.has_subtype(subtype)
                            && self.other_controlled_subtypes_at_least(
                                source.controller,
                                event.after,
                                subtype,
                                minimum,
                            )
                    }
                    TriggerCondition::ArtifactEntersYou => yours && entered.kinds & 16 != 0,
                    TriggerCondition::EnchantmentEntersYou | TriggerCondition::Eerie => {
                        yours && entered.kinds & 32 != 0
                    }
                    TriggerCondition::FaceDownPermanentEntersOrTurnsUpYou => {
                        yours && self.is_face_down(event.after)
                    }
                    TriggerCondition::SelfDoorUnlocked(_) => false,
                    TriggerCondition::CreatureEntersYouIfCast => {
                        yours
                            && entered.is_creature()
                            && event.was_cast
                            && event
                                .cast_event
                                .as_ref()
                                .is_some_and(|cast| cast.controller == source.controller)
                    }
                    TriggerCondition::CreatureEntersYou => yours && entered.is_creature(),
                    TriggerCondition::ControlledCreatureAttacksOrEntersAttacking => {
                        yours && entered.is_creature() && entered.attacking
                    }
                    TriggerCondition::LandEntersYou => yours && entered.kinds & 2 != 0,
                    TriggerCondition::OpponentLandEntersAfterAnother => {
                        !yours
                            && entered.kinds & 2 != 0
                            && self.land_entered_after_another_this_turn(entered.controller)
                    }
                    TriggerCondition::OtherArtifactEntersYou => {
                        yours && !same && entered.kinds & 16 != 0
                    }
                };
                if !matched
                    || (ability.condition.requires_treasure_mana()
                        && !event
                            .cast_event
                            .as_ref()
                            .is_some_and(|cast| cast.treasure_mana_spent))
                {
                    continue;
                }
                let printed = grants.is_none().then_some(None);
                for grant in grants
                    .into_iter()
                    .flatten()
                    .map(|grant| Some(Box::new(grant)))
                    .chain(printed)
                {
                    if !self.queue_zone_trigger_from(source, index, event, grant) {
                        continue;
                    }
                    self.add_entry_trigger_multiplicity(
                        source,
                        std::slice::from_ref(&entered.reference),
                    );
                    if ability.condition.event() == TriggerCondition::OpponentLandEntersAfterAnother
                        || ability.program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::DamagePlayers(PlayerSet::EventPlayer, _)
                            )
                        })
                    {
                        self.state.pending_triggers.last_mut().unwrap().event_player =
                            Some(entered.controller);
                    }
                    if ability.condition.event()
                        == TriggerCondition::OtherCreatureEntersYouIfGreaterStats
                    {
                        self.bind_creature_comparison(source, &entered);
                    }
                    if same
                        || ability.condition.requires_treasure_mana()
                        || matches!(
                            ability.condition.event(),
                            TriggerCondition::ControlledSubtypeEntersIfCastByController(_)
                        )
                    {
                        self.state.pending_triggers.last_mut().unwrap().cast_event =
                            event.cast_event.clone();
                    }
                    if same && let Some(convokers) = &event.convokers {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .record_convokers(convokers.clone());
                    }
                    self.bind_stat_subject(event.after, ability.program);
                    self.bind_entering_conniver(&entered, ability.program);
                    self.bind_entering_copy(&entered, ability.program);
                    self.bind_event_subtype_lki(&entered, None, ability.program);
                    if same
                        && (source.card.x_symbols() > 0
                            || event.kicked && source.card.kicker_x_minimum().is_some())
                    {
                        self.state.pending_triggers.last_mut().unwrap().x = Some(event.x);
                    }
                    let packet = self.state.pending_triggers.last_mut().unwrap();
                    packet.entering_object = Some(event.after);
                    if packet.event_object.as_ref().is_none_or(|event| event.facts == EventObjectFacts::Identity)
                        && ability.program.iter().any(|instruction| matches!(instruction,
                            Instruction::GainLifeScaled(_, amount)
                                if amount.any_leaf(|value| value == AmountValue::EnteringCreatureToughness)
                        ))
                    {
                        packet.set_event_object(EventObjectView {
                            object: entered.reference,
                            facts: EventObjectFacts::CreatureComparison(
                                CreatureComparisonFacts::from_view(&entered),
                            ),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                    }
                    if ability.program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::Explore(Subject::Entering)
                                | Instruction::ExploreRepeated {
                                    subject: Subject::Entering,
                                    ..
                                }
                        )
                    }) {
                        packet.entering_explorer =
                            Some(Box::new(ExplorerView::from_view(&entered)));
                    }
                    packet.evidence_collected = event.evidence_collected;
                    if same {
                        packet.entry_kicker_count = std::num::NonZeroU8::new(event.kicker_count);
                    }
                    if matches!(
                        ability.condition.event(),
                        TriggerCondition::FilteredEntersOrTurnsFaceUpYou { .. }
                            | TriggerCondition::ControlledPermanentTransformsOrEntersTransformed
                    ) && packet.event_object.is_none()
                    {
                        packet.set_event_object(EventObjectView {
                            object: event.after,
                            facts: EventObjectFacts::Controller(entered.controller),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                    }
                }
            }
        }
        self.observe_entry_triggers(first_entry_trigger, sources);
    }

    pub(super) fn queue_zone_trigger(
        &mut self,
        source: &ObjectView,
        index: usize,
        event: &ZoneChange,
    ) -> bool {
        self.queue_zone_trigger_from(source, index, event, None)
    }

    pub(super) fn craft_exile_triggers(&mut self, event: &ZoneChange, actor: Player) {
        if !event.moved
            || event.before.zone != Zone::Battlefield
            || event.destination != Zone::Exile
            || event.before.controller != actor
        {
            return;
        }
        for (index, ability) in event.before.trigger_templates() {
            if ability.condition.event() == TriggerCondition::SelfExiledWhileCrafting {
                self.queue_zone_trigger(&event.before, index, event);
            }
        }
    }

    pub(super) fn queue_zone_trigger_from(
        &mut self,
        source: &ObjectView,
        index: usize,
        event: &ZoneChange,
        grant: Option<Box<AttachmentTriggerView>>,
    ) -> bool {
        if !self.queue_trigger_from(source, index, grant) {
            return false;
        }
        if source.additional_creature_death_triggers != 0 && event.is_creature_death() {
            let packet = self.state.pending_triggers.last().unwrap();
            let cause = packet.triggered_ability().condition.event();
            if !matches!(
                cause,
                TriggerCondition::Sacrificed { .. }
                    | TriggerCondition::SacrificedByOpponent { .. }
                    | TriggerCondition::SacrificedByAny { .. }
                    | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
            ) {
                self.add_event_trigger_multiplicity(source.additional_creature_death_triggers);
            }
        }
        if event.moved
            && event.destination == Zone::Battlefield
            && source.reference == event.after
            && let Some(context) = &event.gift
            && context.source == event.before.reference
        {
            let mut captured = **context;
            captured.entry = Some(event.after);
            self.state.pending_triggers.last_mut().unwrap().gift = Some(Box::new(captured));
        }
        if event.destination == Zone::Battlefield
            && event.after == source.reference
            && let Some(recipient) = source.attached_to
            && self
                .state
                .pending_triggers
                .last()
                .unwrap()
                .program()
                .is_some_and(|(_, program)| {
                    program.iter().any(|instruction| {
                        matches!(
                            instruction,
                            Instruction::AttachedCreaturePowerDamage
                                | Instruction::AttachedCreaturePowerDamagePlayers(_)
                        )
                    })
                })
        {
            self.bind_trigger_damage_actor(recipient);
        }
        let ability = self
            .state
            .pending_triggers
            .last()
            .unwrap()
            .triggered_ability();
        if ability.targets.reads_event_mana_value()
            || ability
                .program
                .contains(&Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue)
            || ability.condition.event()
                == TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
        {
            self.bind_zone_event_mana_value(event);
        }
        // The event condition names its matched object independently of any
        // effect-specific payload. Public zone moves may also find the new
        // object (CR400.7e); hidden pre-event hand/library identities are not
        // retained merely because they occurred in the implementation event.
        let packet = self.state.pending_triggers.last_mut().unwrap();
        let ability = packet.triggered_ability();
        let departure_observer =
            ability.condition.event() == TriggerCondition::CreatureCardLeavesYourGraveyard;
        if event.before.zone == Zone::Battlefield
            && matches!(event.destination, Zone::Graveyard | Zone::Exile)
        {
            packet.capture_event_return(event, ability.program);
        }
        let death = event.before.zone == Zone::Battlefield && event.destination == Zone::Graveyard;
        if event.is_creature_death()
            && ability.program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::LoseLife(PlayerSet::EventPlayer, _)
                )
            })
        {
            packet.event_player = Some(event.before.controller);
        }
        let copies_death = death
            && ability.program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::MayPayLifeExileDeathAndCopy { .. }
                        | Instruction::ExileDeathAndCopyWithLinkedTrigger { .. }
                        | Instruction::CopyCreatureFromDeathEvent(_)
                        | Instruction::ScheduleDeathCopyWithCountersAtNextEnd { .. }
                )
            });
        if death
            && (copies_death
                || matches!(
                    ability.targets,
                    TargetPlan::Single(TargetSpec {
                        rule: TargetRule::OtherThanEventObject { .. },
                        ..
                    })
                )
                || ability.program.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::ExileEventGraveyardCard
                            | Instruction::ScheduleNextEndStepWithDeathCards { .. }
                            | Instruction::ExileEventGraveyardCardLinked
                    )
                }))
        {
            let companion = event.objects_after().find(|&object| object != event.after);
            let facts = if copies_death {
                EventObjectFacts::DeathCopy(Box::new(event_objects::DeathCopyFacts {
                    entry_counters: ability.program.iter().find_map(
                        |instruction| match instruction {
                            Instruction::ScheduleDeathCopyWithCountersAtNextEnd {
                                kind,
                                divisor,
                                ..
                            } => Some((
                                *kind,
                                event.before.counters.get(*kind) / u64::from(divisor.get()),
                            )),
                            _ => None,
                        },
                    ),
                    recipe: event
                        .before
                        .copy_recipe
                        .unwrap_or_else(|| CopyRecipe::new(event.before.card)),
                    companion,
                    merged_arrivals: event.merged_after.as_deref().cloned().unwrap_or_default(),
                }))
            } else if let Some(cards) = &event.merged_after {
                EventObjectFacts::MergedGraveyardArrivals(cards.as_ref().clone())
            } else {
                companion.map_or(
                    EventObjectFacts::Identity,
                    EventObjectFacts::GraveyardCompanion,
                )
            };
            packet.set_event_object(EventObjectView {
                object: event.after,
                facts,
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        if (event.destination != Zone::Battlefield || departure_observer)
            && matches!(
                event.before.zone,
                Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
            )
        {
            packet.refer_objects([event.before.reference]);
        }
        if matches!(
            event.destination,
            Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
        ) {
            packet.refer_objects(event.objects_after());
        }
        // Only the movement which actually triggered this ability may bind its
        // new source. Unrelated simultaneous observer deaths do not qualify.
        if event.moved
            && event.before.reference == source.reference
            && matches!(
                event.destination,
                Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command
            )
        {
            self.state.pending_triggers.last_mut().unwrap().source_move =
                Some(Box::new(event.source_movement()));
        }
        true
    }

    pub(super) fn queue_trigger(&mut self, source: &ObjectView, index: usize) -> bool {
        self.queue_trigger_from(source, index, None)
    }

    pub(super) fn queue_trigger_from(
        &mut self,
        source: &ObjectView,
        index: usize,
        event: Option<Box<AttachmentTriggerView>>,
    ) -> bool {
        let copied = index >= granted_abilities::COPIED_TRIGGER_INDEX;
        let Some((mut definition, ability, acquired_link_cohort)) =
            source.trigger_template_identity(index)
        else {
            return false;
        };
        let index = usize::from(ability);
        let from_donor = acquired_link_cohort.is_some();
        let grant_context = event.as_deref().filter(|grant| grant.granted);
        if let Some(grant) = grant_context {
            if from_donor
                || !source.grant_available(grant.grantor, grant.granting_card, ability, None)
            {
                return false;
            }
            definition = grant.granting_card;
        } else if !source.printed_abilities_available() {
            return false;
        }
        let Some(trigger) = definition.triggers().get(index) else {
            return false;
        };
        let condition = trigger.condition;
        if matches!(condition, TriggerCondition::CopiedTemplate(_)) && !copied {
            return false;
        }
        let ability_origin = Self::trigger_link_origin(source, event.as_deref());
        if !from_donor
            && grant_context.is_none()
            && (!entry_modes::trigger_available(source, definition, index)
                || !rooms::printed_trigger_available(source, definition, index))
        {
            return false;
        }
        if matches!(
            condition.event(),
            TriggerCondition::AtStepWithLinkedExile { .. }
        ) && !self.has_linked_exile_for_cohort(
            source.reference,
            ability_origin,
            acquired_link_cohort,
        ) {
            return false;
        }
        if condition.event() == TriggerCondition::SelfAttacksIfEquipped
            && self.source_equipment_count(source.reference).unwrap_or(0) == 0
        {
            return false;
        }
        if let TriggerCondition::SelfDiesWithCounterAtLeast { kind, minimum } =
            condition.without_incarnation_limit()
            && source.counters.get(kind) < minimum
        {
            return false;
        }
        if condition.without_incarnation_limit() == TriggerCondition::SelfDiesWithCounters
            && !source.counters.has_any()
        {
            return false;
        }
        // Graveyard observers must not enable unqualified battlefield abilities.
        // Self-discard/cycling dispatch deliberately uses the destination object,
        // so those events remain valid there. An explicit origin always wins.
        let destination_event = matches!(
            condition.event(),
            TriggerCondition::SelfDiscarded
                | TriggerCondition::SelfDiscardedByOpponentEffect
                | TriggerCondition::SelfCycled
        );
        let origin_matches = condition.origin().map_or(
            source.zone != Zone::Graveyard || destination_event,
            |origin| {
                source.zone
                    == match origin {
                        TargetZone::Battlefield => Zone::Battlefield,
                        TargetZone::Graveyard => Zone::Graveyard,
                    }
            },
        );
        if !origin_matches {
            return false;
        }
        if condition.is_granted() {
            if grant_context.is_none() {
                return false;
            }
        } else if let Some(grant) = grant_context
            && !self.has_temporary_trigger(grant, index as u16)
        {
            // An ordinary printed template may also be present as an exact
            // temporary ability. Attachment/static placeholders remain separate.
            return false;
        }

        if !self.trigger_time_guards_hold(condition, source)
            || !self.trigger_guards_hold(
                condition,
                source.controller,
                source.reference,
                source.tapped,
                source.attached_to,
                source.enchanted_or_equipped,
            )
        {
            return false;
        }
        let grantor = grant_context.map(|grant| grant.grantor);
        let static_origin = grant_context.and_then(|grant| grant.static_origin);
        if let Some(origin) = static_origin {
            self.remember_static_trigger_provider(origin.provider);
        }
        let opening = definition.triggers()[index].program.first();
        let optional_use_controller = Self::optional_use_controller(opening, source.controller);
        if matches!(
            opening,
            Some(
                Instruction::IfOptionalAbilityUnused { .. }
                    | Instruction::MayOncePerTurn { .. }
                    | Instruction::MayOncePerAbilityEachTurn { .. }
                    | Instruction::MayCopyOncePerTurn { .. }
                    | Instruction::MayCopyNonlegendaryPermanentOncePerTurn { .. }
                    | Instruction::LookLibraryTopMayCastFreeOncePerTurn
            )
        ) && self.state.triggered_this_turn.contains(&TriggerUse {
            source: source.reference,
            ability: u16::try_from(index).expect("ability index"),
            origin: ability_origin,
            acquired_link_cohort,
            grantor,
            static_origin,
            controller: optional_use_controller,
            per_ability_optional: optional_use_controller.is_none(),
        }) {
            return false;
        }
        let trigger_limit = condition.trigger_limit();
        // An occurrence counts even if its announcement has no legal targets
        // or it is subsequently countered or fails to resolve.
        match trigger_limit {
            Some(TriggerLimit::Turn) => {
                let used = TriggerUse {
                    source: source.reference,
                    ability: u16::try_from(index).expect("ability index"),
                    origin: ability_origin,
                    acquired_link_cohort,
                    grantor,
                    static_origin,
                    controller: None,
                    per_ability_optional: false,
                };
                if self.state.triggered_this_turn.contains(&used) {
                    return false;
                }
                self.state.triggered_this_turn.push(used);
            }
            Some(TriggerLimit::Incarnation) => {
                let used = IncarnationTriggerUse {
                    source: source.reference,
                    definition,
                    ability: u16::try_from(index).expect("ability index"),
                    origin: ability_origin,
                    acquired_link_cohort,
                    static_origin,
                };
                if !self.record_incarnation_trigger_use(used) {
                    return false;
                }
            }
            None => {}
        }
        let modal_x = match definition.triggers()[index].program.first() {
            Some(Instruction::ModalUpToStat { maximum, .. }) => Some(
                u32::try_from(
                    self.stat_value(*maximum, source.reference, source.controller)
                        .max(0),
                )
                .unwrap_or(u32::MAX),
            ),
            _ => None,
        };
        let id = self.next_stack_id();
        self.state.pending_triggers.push(SpellView {
            source: Some(StackSourceView {
                id: source.id,
                object: source.reference,
                card: source.card,
                facts: DamageFacts::from_view(source),
                target_lki: None,
            }),
            source_less_rule: None,
            // Explicit limits and state-trigger latching also cap extra instances.
            additional_triggers: if trigger_limit.is_some()
                || matches!(
                    condition.event(),
                    TriggerCondition::StateCounterAtLeast { .. }
                        | TriggerCondition::StateControllerLacksLegendarySubtype(_)
                ) {
                0
            } else {
                source.additional_triggers
            },
            gift: None,
            source_move: None,
            borrowed_slot: None,
            acquired_link_cohort,
            self_granted_activation: None,
            target_controller_lki: None,
            targeting_lki: None,
            target_type_slots: None,
            reflexive_subject: None,
            crew: None,
            cast_event: None,
            cast_creature_subjects: None,
            copy_event: None,
            target_allocations: None,
            announced_division: None,
            captured_artifact_copy: None,
            source_copy_recipe: source
                .copy_recipe
                .filter(|r| r.needs_source_snapshot())
                .map(Box::new),
            source_ability_origin: ability_origin,
            backup: (condition.event() == TriggerCondition::Backup).then(|| {
                Box::new(backup::BackupSnapshot::new(
                    source,
                    !from_donor && grant_context.is_none(),
                ))
            }),
            mana_copy_sources: None,
            mana_provenance: None,
            activation_mana_payment: Default::default(),
            activation_began_as_artifact: false,
            is_copy: false,
            ninjutsu_defender: None,
            delayed_sacrifice: None,
            delayed_warp_exile: None,
            return_link: None,
            x: modal_x,
            loyalty_x: None,
            modal_choice_limit: modal_x.map(|limit| u8::try_from(limit).unwrap_or(u8::MAX)),
            reflexive_target_limit: None,
            attachment_trigger: event,
            acquired_trigger_definition: from_donor.then_some(definition),
            cast: None,
            id,
            kind: StackKind::TriggeredAbility {
                ability: u16::try_from(index).expect("ability index"),
            },
            source_transform: None,

            split_second: false,
            source_keywords: source.keywords,
            source_tapped: source.tapped,
            mana_tap_bonus: None,
            related_stack: None,
            entering_object: None,
            entry_kicker_count: None,
            entering_explorer: None,
            evidence_collected: false,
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
            loyalty_counters_paid: 0,
            exiled_symbol_cards: None,
            craft_materials: None,
            paid_additional_cost: None,
            exiled_trigger_cards: None,
            proposed_play_links: None,
            source_counter_lki: {
                let mut facts = card_quantities::counter_quantity_facts(
                    definition.triggers()[index].program,
                    definition.triggers()[index].targets,
                    |kind| source.counters.get(kind),
                );
                // An intervening-if may read a counter even when its program
                // does not. Track that kind on the ordinary trigger packet so
                // a departure freezes the exact source's last known value.
                let guard_counter = if let TriggerCondition::InterveningIf {
                    guard:
                        StepGuard::Expression {
                            value: StatValue::SourceCounters(kind),
                            ..
                        },
                    ..
                } = condition.without_incarnation_limit()
                {
                    Some(kind)
                } else {
                    None
                };
                let cast_counter = condition
                    .cast_mana_value_source_counter()
                    .map(|(kind, _)| kind);
                for kind in guard_counter.into_iter().chain(cast_counter) {
                    let rows = facts.get_or_insert_with(Default::default);
                    if !rows.iter().any(|row| row.kind == kind) {
                        rows.push(card_quantities::SourceCounterQuantityView {
                            kind,
                            count: source.counters.get(kind),
                        });
                    }
                }
                facts
            },
            event_player: None,
            counter_placement: None,
            event_object: None,
            manifest_event: None,
            source_quantity_lki: self.source_quantity_facts(
                definition.triggers()[index].program,
                definition.triggers()[index].targets,
                source,
                condition.requires_mana_spent_above_source_power(),
            ),
            sacrificed_toughness: None,
            sacrificed_mana_value: None,
            sacrificed_power: None,
            source_attachment: source.attached_to,
            source_attached_player: source.attached_to_player,

            controller: source.controller,
            targets: Vec::new(),
            mode: None,
        });
        if source_prevention::condition_refers_to_attachment(condition) {
            self.state
                .pending_triggers
                .last_mut()
                .unwrap()
                .refer_objects(source.attached_to);
        }
        if definition == source.card
            && let Some(EntryChoiceValue::Object(object)) = source.entry_choice
            && definition.triggers()[index]
                .program
                .contains(&Instruction::SacrificeEntryChosenPermanent)
        {
            self.state
                .pending_triggers
                .last_mut()
                .unwrap()
                .set_event_object(EventObjectView {
                    object,
                    facts: EventObjectFacts::EntryChosenPermanent,
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
        }
        true
    }

    /// Put a direct activated ability on the stack before paying its costs.
    pub(super) fn begin_direct_activation_on_stack(&mut self, item: &mut SpellView) {
        self.reveal_hand_activation_source(item);
        self.capture_transform_stack_serial(item);
        self.state.stack.push(item.clone());
    }

    /// Complete an already-announced direct activation without inserting it twice.
    pub(super) fn finish_direct_activation_on_stack(&mut self, item: SpellView) {
        if let StackKind::ActivatedAbility { ability } = item.kind
            && !item.is_copy
            && item
                .source
                .is_some_and(|source| source.card.activation(ability).is_equip())
        {
            self.state.players[item.controller.index()].equip_activated_this_turn = true;
        }
        let source_still_exact = item.source.is_some_and(|source| {
            self.state
                .objects
                .get(source.id as usize)
                .is_some_and(|object| object.generation == source.object.generation)
        });
        let slot = self
            .state
            .stack
            .iter_mut()
            .find(|entry| entry.id == item.id)
            .expect("announced activation remains on the stack while costs are paid");
        assert_eq!(
            slot.source.map(|source| source.object),
            item.source.map(|source| source.object)
        );
        // Departure and event walkers update the on-stack packet while the
        // cost executor temporarily owns a local packet. Keep those facts and
        // copy back only the fields that payment itself owns.
        slot.loyalty_counters_paid = item.loyalty_counters_paid;
        slot.activation_mana_payment = item.activation_mana_payment;
        slot.source_counter_payment = item.source_counter_payment;
        slot.mana_tap_bonus = item.mana_tap_bonus;
        slot.source_move = item.source_move;
        slot.paid_additional_cost = item.paid_additional_cost;
        if source_still_exact {
            slot.source_counter_lki = item.source_counter_lki;
        }
        let completed = slot.clone();
        self.record_activation_ordinal(&completed);
        self.record_committed_crime(&completed);
        self.committed_activation_observers(&completed);
    }

    /// A spell becomes cast only after every declaration and cost is complete.
    /// Completed insertion paths share this hook; abilities never count as casts.
    pub(super) fn push_stack_item(&mut self, mut item: SpellView) {
        self.capture_transform_stack_serial(&mut item);
        if !item.is_copy
            && let StackKind::ActivatedAbility { ability } = item.kind
            && item
                .source
                .is_some_and(|source| source.card.activation(ability).is_equip())
        {
            self.state.players[item.controller.index()].equip_activated_this_turn = true;
        }
        let cast = (item.kind == StackKind::Spell && item.cast.is_some() && !item.is_copy)
            .then(|| {
                item.source
                    .map(|source| (item.controller, source.card, source.object))
            })
            .flatten();
        if let Some((_, _, object)) = cast {
            self.complete_prepared_cast(object);
            if let Some(event) = &item.event_object
                && matches!(event.facts, EventObjectFacts::RevealedCostCreature { .. })
                && self.object_ref(event.object.card) == event.object
                && self.state.objects[event.object.card as usize].zone == Zone::Hand
            {
                self.remember_public_hand(event.object);
            }
        }
        self.register_stack_zone_replacements(&item);
        self.record_activation_ordinal(&item);
        self.record_committed_crime(&item);
        self.committed_activation_observers(&item);
        self.state.stack.push(item);
        let Some((caster, card, _)) = cast else {
            return;
        };
        self.record_cast(caster, card, Some(self.state.stack.len() - 1));
    }

    /// CR 115.9c compares target identities independently of their target groups.
    fn only_distinct_target(targets: &[BoundTarget]) -> Option<&BoundTarget> {
        let (first, rest) = targets.split_first()?;
        rest.iter()
            .all(|bound| bound.target == first.target && bound.object == first.object)
            .then_some(first)
    }

    /// CR115.9b: inspect the current expected zone/incarnation; never use target LKI.
    #[allow(
        clippy::too_many_arguments,
        reason = "Cast filters need distinct spell owner, caster, value, source and exact target context"
    )]
    pub(super) fn cast_filter_matches_value(
        &self,
        spell_owner: Option<Player>,
        filter: CastFilter,
        card: Card,
        mana_value: u64,
        caster: Player,
        source: &ObjectView,
        targets: &[BoundTarget],
        spell_traits: SpellCastTraits,
    ) -> bool {
        match filter {
            CastFilter::SubtypeNamedByTemporaryExile(subtype) => {
                if !spell_traits.subtypes.has(card, subtype) {
                    return false;
                }
                let name = spell_traits
                    .source
                    .and_then(|id| self.copy_recipe(self.object_ref(id)))
                    .and_then(|recipe| recipe.overrides?.name)
                    .unwrap_or_else(|| card.name());
                let origin = source
                    .temporary_copy
                    .as_ref()
                    .map(|copy| copy.active_origin);
                self.state.exile_links.iter().any(|link| {
                    let object = &self.state.objects[link.exiled.card as usize];
                    link.source == source.reference
                        && link.ability_origin == origin
                        && self.object_ref(link.exiled.card) == link.exiled
                        && object.zone == Zone::Exile
                        && object.is_card()
                        && !self.exiled_face_down(link.exiled)
                        && outside_names::names(object.card).map_or_else(
                            || crate::card_names::same_name(name, object.card.name()),
                            |names| {
                                names
                                    .iter()
                                    .any(|other| crate::card_names::same_name(name, other))
                            },
                        )
                })
            }
            CastFilter::Convoke => spell_traits.convoke,
            CastFilter::NoManaSpent => spell_traits.no_mana_spent,
            CastFilter::Kicked => spell_traits.kicked,
            CastFilter::FirstKicked => {
                spell_traits.kicked
                    && self.state.players[caster.index()].turn_facts.kicked_casts == 1
            }
            CastFilter::ColorCount(count) => count.matches(spell_traits.source.map_or_else(
                || card.colors(),
                |id| ability_world::CharacteristicWorld::colors(self, id),
            )),
            CastFilter::HasAnyKeyword(keywords) => spell_traits
                .source
                .map_or_else(|| card.keywords(), |id| self.keywords(id))
                .intersects(keywords),
            CastFilter::CreatureWithKeyword(keywords) => {
                spell_traits.kinds & 1 != 0 && spell_traits.keywords.intersects(keywords)
            }
            CastFilter::SourceChosenCreatureType => {
                matches!(source.entry_choice, Some(EntryChoiceValue::CreatureType(typ)) if spell_traits.subtypes.has(card, typ.name()))
            }
            CastFilter::SourceChosenCardType => source
                .entry_choice
                .is_some_and(|choice| choice.chosen_spell_type_matches(spell_traits.kinds, card)),
            CastFilter::CreaturePowerAtLeast(minimum) => {
                spell_traits.kinds & 1 != 0
                    && spell_traits
                        .source
                        .is_some_and(|id| self.stats(id).power >= i128::from(minimum))
            }
            CastFilter::CreatureTypeUnsharedWithBattlefieldAndGraveyard => {
                let types = spell_traits.subtypes.creature_type_set(card);
                spell_traits.kinds & 1 != 0
                    && !self.state.objects.iter().enumerate().any(|(id, object)| {
                        let id = id as CardId;
                        let in_pool = (self.on_battlefield(id) && object.controller == caster)
                            || (object.zone == Zone::Graveyard
                                && object.owner == caster
                                && object.is_card());
                        in_pool
                            && self.current_kinds(id) & 1 != 0
                            && types.intersects(
                                self.granted_subtypes(id).creature_type_set(object.card),
                            )
                    })
            }
            CastFilter::CreatureManaValueEqualsSourcePower => {
                card.is_creature() && i128::from(mana_value) == source.power
            }
            CastFilter::NotOwnedByCaster => spell_owner.is_some_and(|owner| owner != caster),
            CastFilter::CasterOffTurn { filter } => {
                self.state.active != caster
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::NotOwnedByYou => {
                spell_owner.is_some_and(|owner| owner != source.controller)
            }
            CastFilter::SourceChosenManaValueParity => {
                matches!(source.entry_choice, Some(EntryChoiceValue::ManaValueParity(parity))
                    if parity.matches(mana_value))
            }
            CastFilter::SourceChosenColor => {
                matches!(source.entry_choice, Some(EntryChoiceValue::Color(color)) if card.colors() & (1 << color.index()) != 0)
            }
            CastFilter::FirstMulticolored => {
                let colors = spell_traits.source.map_or_else(
                    || card.colors(),
                    |id| ability_world::CharacteristicWorld::colors(self, id),
                );
                colors.count_ones() >= 2
                    && self.state.players[caster.index()].multicolored_cast_count == 1
            }
            CastFilter::NonCreatureOrdinal(wanted) => {
                let player = &self.state.players[caster.index()];
                CastFilter::Noncreature.matches(card)
                    && player
                        .spells_cast_this_turn
                        .checked_sub(player.creature_spells_cast_this_turn)
                        .is_some_and(|count| count == wanted)
            }
            CastFilter::FirstQualifiedCreature(qualifier) => {
                spell_traits.matches_qualifier(qualifier, card)
                    && self.state.players[caster.index()]
                        .turn_facts
                        .qualified_creature_cast_count(qualifier)
                        == 1
            }
            CastFilter::InstantSorceryOrdinal(wanted) => {
                spell_traits.kinds & (4 | 8) != 0
                    && self.state.players[caster.index()].instant_sorcery_cast_this_turn == wanted
            }
            CastFilter::Colors { filter, mask } => {
                card.colors() & mask != 0
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::ManaSymbols { filter, color } => {
                card.mana_symbols_of_color(color) > 0
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::AnyOf(filters) => filters.iter().any(|f| {
                self.cast_filter_matches_value(
                    spell_owner,
                    *f,
                    card,
                    mana_value,
                    caster,
                    source,
                    targets,
                    spell_traits,
                )
            }),
            CastFilter::ManaValueMaximum { filter, maximum } => {
                mana_value <= maximum
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::ManaValueMinimum { filter, minimum } => {
                mana_value >= minimum
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::TargetCount { filter, count } => {
                targets.len() == usize::from(count)
                    && self.cast_filter_matches_value(
                        spell_owner,
                        *filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    )
            }
            CastFilter::Targeted {
                filter: inner,
                target,
            }
            | CastFilter::OnlyTargeted {
                filter: inner,
                target,
            } => {
                if matches!(filter, CastFilter::OnlyTargeted { .. })
                    && Self::only_distinct_target(targets).is_none()
                {
                    return false;
                }
                self.cast_filter_matches_value(
                    spell_owner,
                    *inner,
                    card,
                    mana_value,
                    caster,
                    source,
                    targets,
                    spell_traits,
                ) && targets.iter().any(|bound| {
                    if let Target::Player(player) = bound.target {
                        return target == CastTarget::OpponentOrCreature
                            && player != source.controller;
                    }
                    let (Target::Card(id), Some(reference)) = (bound.target, bound.object) else {
                        return false;
                    };
                    if id != reference.card
                        || !self.on_battlefield(id)
                        || self.object_ref(id) != reference
                    {
                        return false;
                    }
                    let object = &self.state.objects[id as usize];
                    match target {
                        CastTarget::Source => reference == source.reference,
                        CastTarget::PermanentKinds(kinds) => self.current_kinds(id) & kinds != 0,
                        CastTarget::Permanent {
                            kinds,
                            relation,
                            other,
                        } => {
                            (!other || reference != source.reference)
                                && relation.matches(source.controller, object.controller)
                                && (kinds == 0 || self.current_kinds(id) & kinds != 0)
                        }
                        CastTarget::OpponentOrCreature => {
                            self.is_creature(id) && object.controller != source.controller
                        }
                        CastTarget::Creature(relation) => {
                            self.is_creature(id)
                                && match relation {
                                    CastRelation::You => object.controller == source.controller,
                                    CastRelation::Opponent => {
                                        object.controller != source.controller
                                    }
                                    CastRelation::Any => true,
                                }
                        }
                    }
                })
            }
            _ => filter.matches_characteristics(
                card,
                card.fixed_mana_value(),
                spell_traits.kinds,
                |subtype| spell_traits.subtypes.has(card, subtype),
                |wanted| card.keywords().intersects(wanted),
            ),
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Semantic cast references use the same exact event and observer context as qualification"
    )]
    pub(super) fn cast_semantic_targets(
        &self,
        owner: Option<Player>,
        filter: CastFilter,
        card: Card,
        mana_value: u64,
        caster: Player,
        source: &ObjectView,
        targets: &[BoundTarget],
        spell_traits: SpellCastTraits,
    ) -> Vec<ObjectRef> {
        if !self.cast_filter_matches_value(
            owner,
            filter,
            card,
            mana_value,
            caster,
            source,
            targets,
            spell_traits,
        ) {
            return Vec::new();
        }
        let mut objects = Vec::new();
        match filter {
            CastFilter::Targeted { filter: inner, .. }
            | CastFilter::OnlyTargeted { filter: inner, .. } => {
                objects.extend(self.cast_semantic_targets(
                    owner,
                    *inner,
                    card,
                    mana_value,
                    caster,
                    source,
                    targets,
                    spell_traits,
                ));
                for bound in targets {
                    if self.cast_filter_matches_value(
                        owner,
                        filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        std::slice::from_ref(bound),
                        spell_traits,
                    ) && let Some(object) = bound.object
                    {
                        objects.push(object);
                    }
                }
            }
            CastFilter::CasterOffTurn { filter }
            | CastFilter::TargetCount { filter, .. }
            | CastFilter::Colors { filter, .. }
            | CastFilter::ManaSymbols { filter, .. }
            | CastFilter::ManaValueMaximum { filter, .. }
            | CastFilter::ManaValueMinimum { filter, .. } => {
                objects.extend(self.cast_semantic_targets(
                    owner,
                    *filter,
                    card,
                    mana_value,
                    caster,
                    source,
                    targets,
                    spell_traits,
                ));
            }
            CastFilter::AnyOf(filters) => {
                for &filter in filters {
                    objects.extend(self.cast_semantic_targets(
                        owner,
                        filter,
                        card,
                        mana_value,
                        caster,
                        source,
                        targets,
                        spell_traits,
                    ));
                }
            }
            _ => {}
        }
        objects.sort_unstable();
        objects.dedup();
        objects
    }

    fn trigger_link_origin(
        source: &ObjectView,
        grant: Option<&AttachmentTriggerView>,
    ) -> Option<u64> {
        grant.filter(|grant| grant.granted).map_or_else(
            || {
                source
                    .temporary_copy
                    .as_ref()
                    .map(|copy| copy.active_origin)
            },
            |grant| grant.origin,
        )
    }

    fn play_shares_linked_type(
        &self,
        source: &ObjectView,
        index: usize,
        grant: Option<&AttachmentTriggerView>,
        kinds: u16,
    ) -> bool {
        let cohort = source.trigger_link_cohort(index);
        kinds
            & self.linked_exile_card_types(
                self,
                source.reference,
                Self::trigger_link_origin(source, grant),
                cohort,
            )
            != 0
    }

    fn capture_linked_play(&mut self, player: Player, object: ObjectRef) {
        let facts = self.damage_facts(object.card);
        let packet = self.state.pending_triggers.last_mut().unwrap();
        packet.event_player = Some(player);
        packet.refer_objects([object]);
        packet.event_object.as_mut().unwrap().subtype_lki = Some(facts);
    }

    pub(super) fn land_play_triggers(
        &mut self,
        player: Player,
        land: ObjectRef,
        zone: Zone,
        owner: Player,
    ) {
        let origin = (zone, owner == player);
        self.state.players[player.index()]
            .turn_facts
            .played_card_from_exile |=
            zone == Zone::Exile && self.state.objects[land.card as usize].is_card();
        self.state.players[player.index()]
            .turn_facts
            .played_from_outside_own_hand |= origin != (Zone::Hand, true);
        for (source, grant) in self.indexed_trigger_sources(&self.state.cast_sources) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let relation = match ability.condition.event() {
                    TriggerCondition::SpellCastOrLandPlayed => CastRelation::You,
                    TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(relation) => {
                        if relation.matches(source.controller, player)
                            && self.play_shares_linked_type(
                                &source,
                                index,
                                grant.as_ref(),
                                self.current_kinds(land.card),
                            )
                            && ability.condition.matches_play_origin(Some(origin))
                            && self.queue_trigger_from(&source, index, grant.map(Box::new))
                        {
                            self.capture_linked_play(player, land);
                        }
                        continue;
                    }
                    TriggerCondition::SpellCastOrLandPlayedBy(relation) => relation,
                    _ => continue,
                };
                if relation.matches(source.controller, player)
                    && ability.condition.matches_play_origin(Some(origin))
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .refer_objects([land]);
                }
            }
        }
    }

    fn cast_matches_entry_number(&self, source: &ObjectView, event: &CastPaymentEvent) -> bool {
        let Some(EntryChoiceValue::Number(number)) = source.entry_choice else {
            return false;
        };
        if event.mana_value == u64::from(number) {
            return true;
        }
        if !event.card.is_creature() {
            return false;
        }
        let stats = self.stats(event.object.card);
        let number = i128::from(number);
        stats.power == number || stats.toughness == number
    }

    pub(super) fn record_cast(&mut self, caster: Player, card: Card, stack: Option<usize>) {
        // CR 601.2i: only a completed cast changes the game's historical fact.
        // Store it on the exact spell before later casts or resolution can occur.
        let first = !self.state.players[caster.index()].has_cast_spell_this_game;
        self.state.players[caster.index()].has_cast_spell_this_game = true;
        if let Some(index) = stack {
            let cast = self.state.stack[index]
                .cast
                .as_mut()
                .expect("committed spell has a cast record");
            cast.first_spell_cast_this_game = first;
            cast.cast_during_casters_main_phase =
                self.state.active == caster && matches!(self.state.step, Step::Main1 | Step::Main2);
            if cast.method.is_escape() && cast.origin == Zone::Graveyard {
                let source = self.state.stack[index].source.expect("escape spell");
                self.state.objects[source.id as usize].escaped = true;
            }
        }
        // Every committed path classifies the selected spell face, including
        // manual direct-payment insertion. The physical front may differ.
        let card = stack
            .and_then(|i| self.state.stack[i].source.map(|source| source.card))
            .unwrap_or(card);
        if let Some(index) = stack {
            if card.records_modified_creatures_at_cast() {
                let source = self.state.stack[index]
                    .source
                    .expect("committed spell source");
                let count = self.stat_value(
                    crate::cards::StatValue::ControlledModifiedCreatures,
                    source.object,
                    caster,
                );
                self.state.stack[index]
                    .cast
                    .as_mut()
                    .expect("committed spell has a cast record")
                    .modified_creatures_at_cast =
                    u32::try_from(count).expect("creature count fits object arena");
            }
            if let Some(subtype) = card.cast_controlled_subtype() {
                let controlled = self.state.objects.iter().enumerate().any(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == caster
                        && self.has_subtype(id as CardId, subtype)
                });
                self.state.stack[index]
                    .cast
                    .as_mut()
                    .expect("committed spell has a cast record")
                    .controlled_subtype_at_cast = controlled;
            }
            if let Some(links) = self.state.stack[index].proposed_play_links.take() {
                let played = self.state.stack[index]
                    .source
                    .expect("committed spell")
                    .object;
                self.linked_card_play_triggers(caster, played, &links);
            }
            let item = self.state.stack[index].clone();
            self.state.void_active_this_turn |= item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Warp);
            self.expire_land_mana_on_exile_cast(&item);
            self.commit_linked_exile_cast(&item);
            self.commit_linked_free_cast(&item);
            self.commit_exile_zero_cast(item.id);
            self.commit_library_entry_counter(&item);
        }
        self.commit_suspend_cast(stack);
        self.consume_resolution_cast_quota(caster, stack);
        self.consume_next_spell_uncounterable(caster, stack);
        let first_trigger = self.state.pending_triggers.len();
        let spell_owner = stack.and_then(|i| {
            self.state.stack[i]
                .source
                .and_then(|source| self.state.objects.get(source.id as usize))
                .map(|object| object.owner)
        });
        let origin = stack
            .and_then(|i| self.state.stack[i].cast)
            .map(|cast| (cast.origin, spell_owner == Some(caster)));
        let spell_source = stack.and_then(|i| self.state.stack[i].source.map(|source| source.id));
        let cast_kinds = spell_source.map_or_else(
            || {
                characteristic_layers::add_nonland_permanent_artifact(
                    self,
                    caster,
                    card.kind_mask(),
                )
            },
            |id| self.current_kinds(id),
        );
        let spell_subtypes =
            spell_source.map_or_else(GrantedSubtypes::default, |id| self.granted_subtypes(id));
        self.consume_turn_cast_grants(caster, card, cast_kinds, spell_subtypes);
        let payment = stack.and_then(|index| self.state.stack[index].cast);
        let spell_traits = SpellCastTraits {
            source: spell_source,
            kinds: cast_kinds,
            subtypes: spell_subtypes,
            kicked: payment.is_some_and(|cast| cast.kicker_count() > 0),
            no_mana_spent: payment.is_some_and(|cast| cast.payment == [0; 6]),
            convoke: stack.map_or_else(
                || card.has_convoke(),
                |index| self.item_convoke(&self.state.stack[index]),
            ),
            keywords: if cast_kinds & 1 != 0 {
                stack.map_or_else(
                    || card.keywords(),
                    |i| {
                        let item = &self.state.stack[i];
                        let source = item.source.expect("committed creature spell");
                        if self.state.objects[source.id as usize].card == card {
                            self.keywords(source.id)
                        } else {
                            item.source_keywords
                        }
                    },
                )
            } else {
                card.keywords()
            },
        };
        let mana_value = stack.map_or_else(
            || card.fixed_mana_value(),
            |i| self.state.stack[i].mana_value(),
        );
        let colors = spell_source.map_or_else(
            || card.colors(),
            |id| ability_world::CharacteristicWorld::colors(self, id),
        );
        if let Some(index) = stack
            && let Some(source) = self.state.stack[index].source.as_mut()
        {
            source.facts.kinds = cast_kinds;
            source.facts.colors = colors;
        }
        let player = &mut self.state.players[caster.index()];
        let first_kinds = cast_kinds & !player.turn_facts.cast_card_kinds;
        player.turn_facts.cast_card_kinds |= cast_kinds;
        if cast_kinds & 1 == 0 {
            player.turn_facts.noncreature_spell_kinds |= cast_kinds;
        }
        player.turn_facts.cast_spell_colors |= colors;
        if spell_traits.kicked {
            player.turn_facts.kicked_casts = (player.turn_facts.kicked_casts + 1).min(2);
        }
        if colors.count_ones() >= 2 {
            // Only the first occurrence is observed. Two denotes every later one.
            player.multicolored_cast_count = (player.multicolored_cast_count + 1).min(2);
        }
        player.turn_facts.played_from_outside_own_hand |=
            origin.is_some_and(|origin| origin != (Zone::Hand, true));
        player.turn_facts.cast_spell_from_own_hand |= origin == Some((Zone::Hand, true));
        player.turn_facts.played_card_from_exile |= origin
            .is_some_and(|(zone, _)| zone == Zone::Exile)
            && spell_source.is_some_and(|id| self.state.objects[id as usize].is_card());
        player.turn_facts.cast_mana_value_at_least_four |= mana_value >= 4;
        let count = &mut player.spells_cast_this_turn;
        *count = count.checked_add(1).capacity("spell count exhausted");
        let ordinal = *count;
        if let Some(index) = stack {
            let cast = self.state.stack[index]
                .cast
                .as_mut()
                .expect("committed spell");
            cast.cast_ordinal = ordinal;
            cast.cast_from_own_hand = origin == Some((Zone::Hand, true));
        }
        if cast_kinds & (4 | 8) != 0 {
            let count = &mut player.instant_sorcery_cast_this_turn;
            *count = count
                .checked_add(1)
                .capacity("qualifying spell count exhausted");
        }
        if CastFilter::Creature.matches(card) {
            player
                .turn_facts
                .record_qualified_creature_cast(card, spell_traits);
            let count = &mut player.creature_spells_cast_this_turn;
            *count = count
                .checked_add(1)
                .capacity("creature spell count exhausted");
        }
        let cast_event = stack.and_then(|i| self.state.stack[i].actual_cast_event());
        for (source, grant, exact_ability) in self.spell_trigger_sources(caster, false) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if exact_ability.is_some_and(|exact| index != exact) {
                    continue;
                }
                let condition = ability.condition.event();
                if let TriggerCondition::InstantSorceryCastOrCopied(relation) = condition {
                    if cast_kinds & (4 | 8) != 0
                        && relation.matches(source.controller, caster)
                        && let Some(position) = stack
                    {
                        self.queue_instant_sorcery_trigger(&source, index, grant, position);
                    }
                    continue;
                }
                if let TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(relation) =
                    condition
                {
                    if relation.matches(source.controller, caster)
                        && ability.condition.matches_play_origin(origin)
                        && let Some(event) = cast_event
                        && self.play_shares_linked_type(&source, index, grant.as_ref(), cast_kinds)
                        && self.queue_trigger_from(&source, index, grant.map(Box::new))
                    {
                        self.capture_linked_play(caster, event.object);
                    }
                    continue;
                }
                if condition == TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell {
                    if ordinal > 1
                        && source.attached_to_player == Some(caster)
                        && self.queue_trigger_from(&source, index, grant.map(Box::new))
                    {
                        self.state.pending_triggers.last_mut().unwrap().event_player = Some(caster);
                    }
                    continue;
                }
                if matches!(
                    condition,
                    TriggerCondition::OpponentCastsOrActivatesChosenName
                        | TriggerCondition::OpponentCastsChosenName
                        | TriggerCondition::EnchantedPlayerCastsChosenName
                ) {
                    let spell_name = stack
                        .and_then(|position| self.state.stack[position].source)
                        .and_then(|spell| self.copy_recipe(spell.object))
                        .and_then(|recipe| recipe.overrides?.name)
                        .unwrap_or_else(|| card.name());
                    let related = if condition == TriggerCondition::EnchantedPlayerCastsChosenName {
                        source.attached_to_player == Some(caster)
                    } else {
                        source.controller != caster
                    };
                    if related
                        && matches!(source.entry_choice,
                            Some(EntryChoiceValue::CardName(name)) if name.matches(spell_name))
                        && self.queue_trigger_from(&source, index, grant.map(Box::new))
                    {
                        self.state.pending_triggers.last_mut().unwrap().event_player = Some(caster);
                    }
                    continue;
                }
                let mode_count = if condition == TriggerCondition::ModalSpellCastByYou {
                    let Some(count) = stack
                        .and_then(|i| self.state.stack[i].mode)
                        .and_then(|mode| card.selected_mode_count(mode))
                    else {
                        continue;
                    };
                    Some(u32::from(count))
                } else {
                    None
                };
                let event = match condition {
                    TriggerCondition::FirstSpellKindOrOtherCreatureType { kinds, subtype } => {
                        if first_kinds & kinds == 0
                            && !self.is_first_other_creature_type_cast(
                                caster,
                                source.reference,
                                subtype,
                                card,
                                spell_subtypes,
                            )
                        {
                            continue;
                        }
                        TriggerCondition::SpellCast {
                            relation: CastRelation::You,
                            filter: CastFilter::Any,
                            ordinal: None,
                        }
                    }
                    TriggerCondition::SpellCastUsingSourceMana(filter) => {
                        TriggerCondition::SpellCast {
                            relation: CastRelation::You,
                            filter,
                            ordinal: None,
                        }
                    }
                    TriggerCondition::SpellCastOrLandPlayed
                    | TriggerCondition::ModalSpellCastByYou => TriggerCondition::SpellCast {
                        relation: CastRelation::You,
                        filter: CastFilter::Any,
                        ordinal: None,
                    },
                    TriggerCondition::SpellCastOrLandPlayedBy(relation) => {
                        TriggerCondition::SpellCast {
                            relation,
                            filter: CastFilter::Any,
                            ordinal: None,
                        }
                    }
                    event => event,
                };
                if let TriggerCondition::SpellCast {
                    relation,
                    filter,
                    ordinal: wanted,
                } = event
                    && relation.matches(source.controller, caster)
                    && (!matches!(
                        ability.condition.event(),
                        TriggerCondition::SpellCastUsingSourceMana(_)
                    ) || stack.is_some_and(|index| {
                        self.state.stack[index].paid_mana_from(source.reference)
                    }))
                    && ability.condition.matches_play_origin(origin)
                    && self.cast_payment_condition(
                        ability.condition,
                        source.reference,
                        cast_event.as_ref(),
                        None,
                        None,
                    )
                    && (!ability.condition.requires_opponents_turn()
                        || self.state.active != source.controller)
                    && (if filter == CastFilter::PreparedSpell {
                        stack.is_some_and(|i| {
                            let spell = &self.state.stack[i];
                            spell
                                .source
                                .is_some_and(|source| source.card.is_prepared_face())
                                && spell.source.is_some_and(|source| {
                                    self.state.objects[source.id as usize].is_spell_copy()
                                })
                        })
                    } else if filter == CastFilter::SourceChosenNumberMatchesSpell {
                        cast_event
                            .as_ref()
                            .is_some_and(|event| self.cast_matches_entry_number(&source, event))
                    } else if filter == CastFilter::MulticoloredInstantSorcery {
                        CastFilter::InstantSorcery.matches(card)
                            && stack
                                .and_then(|i| self.state.stack[i].source)
                                .map_or(card.colors(), |source| source.facts.colors)
                                .count_ones()
                                >= 2
                    } else if filter == CastFilter::Colorless {
                        stack
                            .and_then(|i| self.state.stack[i].source)
                            .map_or(card.colors() == 0, |source| source.facts.colors == 0)
                    } else {
                        self.cast_filter_matches_value(
                            spell_owner,
                            filter,
                            card,
                            mana_value,
                            caster,
                            &source,
                            stack
                                .map(|i| self.state.stack[i].targets.as_slice())
                                .unwrap_or(&[]),
                            spell_traits,
                        )
                    })
                    && wanted.is_none_or(|wanted| wanted == ordinal)
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    if let Some(event) = cast_event.as_ref() {
                        let targets = stack
                            .map(|i| self.state.stack[i].targets.as_slice())
                            .unwrap_or(&[]);
                        let objects = self.cast_semantic_targets(
                            spell_owner,
                            filter,
                            card,
                            event.mana_value,
                            caster,
                            &source,
                            targets,
                            spell_traits,
                        );
                        let damage = ability
                            .program
                            .iter()
                            .any(|op| matches!(op, Instruction::CastSpellDamagePlayersScaled(..)))
                            .then(|| self.damage_source(event.object.card));
                        let packet = self.state.pending_triggers.last_mut().unwrap();
                        packet.refer_objects(std::iter::once(event.object).chain(objects));
                        if let Some(source) = damage {
                            packet.set_event_object(EventObjectView {
                                object: event.object,
                                facts: EventObjectFacts::DamageActor(source),
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                        }
                        if ability.program.contains(&Instruction::CounterRelated) {
                            packet.related_stack = Some(StackLink {
                                id: event.stack_id,
                                controller: event.controller,
                            });
                        }
                        if ability.program.iter().any(|instruction| {
                            matches!(instruction, Instruction::CreateCopyOfCastTarget(_))
                        }) && let Some(target) = Self::only_distinct_target(targets)
                            .and_then(|bound| bound.object)
                            .filter(|object| {
                                self.on_battlefield(object.card)
                                    && self.object_ref(object.card) == *object
                            })
                        {
                            self.bind_permanent_copy_event(target);
                        }
                    }
                    if ability
                        .program
                        .contains(&Instruction::CopyTargetsFromCastSpell)
                        && let Some(event) = cast_event.as_ref()
                    {
                        let recipe = self
                            .copy_recipe(event.object)
                            .unwrap_or_else(|| CopyRecipe::new(event.card));
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .captured_artifact_copy = Some(Box::new(recipe));
                    }
                    // A cast trigger owns the triggering spell's chosen X even after that
                    // spell is countered or leaves the stack. ChosenX reads this packet.
                    let chosen_x = mode_count.or_else(|| stack.and_then(|i| self.state.stack[i].x));
                    self.state.pending_triggers.last_mut().unwrap().x = chosen_x;
                    if ability.condition.mana_spent_rule().is_some()
                            || ability.condition.requires_mana_spent_above_source_power()
                            || ability.condition.requires_mana_spent_below_value()
                            || ability.condition.requires_treasure_mana()
                            || ability.condition.requires_snow_mana_matching_spell_color()
                            || ability.condition.creature_mana_spent_minimum().is_some()
                            || ability.condition.cast_mana_value_source_counter().is_some()
                            || cast_symbol_quantities::selected(ability.program)
                            || ability.program.iter().any(|instruction| {
                                matches!(
                                    instruction,
                                    Instruction::ChangeCastSpellTargets
                                        | Instruction::CastHandFreeSharingCastType
                                        | Instruction::ExileUntilLesserLegendaryCastFree
                                        | Instruction::MarkCastDreamExile
                                        | Instruction::FlipCoinForCapturedSpell { .. }
                                        | Instruction::DamageScaled(
                                            AmountValue::CastSpellManaValue
                                        )
                                        | Instruction::DamageAllTargetsScaled(
                                            AmountValue::CastSpellManaValue
                                        )
                                        | Instruction::DamageRememberPlayersScaled(
                                            AmountValue::CastSpellManaValue
                                        )
                                        | Instruction::CreateTokensWithTemporaryKeywords { .. }
                                        | Instruction::DamagePlayers(PlayerSet::CastingPlayer, _)
                                        | Instruction::DamagePlayersScaled(PlayerSet::CastingPlayer, _)
                                        | Instruction::LoseLife(PlayerSet::CastingPlayer, _)
                                        | Instruction::Draw(PlayerSet::OtherThanCastingPlayer, _)
                                        | Instruction::MayPayCostsFor {
                                            players: PlayerSet::CastingPlayer
                                                | PlayerSet::OtherThanCastingPlayer,
                                            ..
                                        }
                                        | Instruction::ProhibitAttacksOnControllerOrPlaneswalkersThisTurn(
                                            PlayerSet::CastingPlayer
                                        )
                                        | Instruction::CreateTokensFor {
                                            players: PlayerSet::CastingPlayer,
                                            ..
                                        }
                                        | Instruction::CreateTokensForScaled {
                                            players: PlayerSet::CastingPlayer,
                                            ..
                                        }
                                        | Instruction::PutCountersScaled {
                                            amount: AmountValue::CastSpellManaValue,
                                            ..
                                        }
                                )
                            })
                        {
                            self.state.pending_triggers.last_mut().unwrap().cast_event =
                                cast_event.map(Box::new);
                        }
                }
            }
        }
        if let Some(event) = cast_event.as_ref() {
            self.record_creature_type_cast(event, cast_kinds, spell_subtypes);
        }
        // Source-cast abilities live on the actual stack spell, outside the
        // battlefield observer index. Capture copies below before any priority.
        if let Some(index) = stack {
            let item = &self.state.stack[index];
            if !item.is_copy {
                let chosen_x = item.x;
                let sacrificed = item.cast.is_some_and(|cast| cast.ranged_sacrifices > 0);
                let source = self.object_view(item.source.expect("cast spell has source").id);
                for (ability, trigger) in source.trigger_templates() {
                    let matched = match trigger.condition.event() {
                        TriggerCondition::SelfCast | TriggerCondition::SelfCastOrAttacks => true,
                        TriggerCondition::SelfCastKicked => spell_traits.kicked,
                        TriggerCondition::SelfCastAfterRangedSacrifice => sacrificed,
                        _ => false,
                    };
                    if matched && self.queue_trigger(&source, ability) {
                        let pending = self.state.pending_triggers.last_mut().unwrap();
                        pending.cast_event = cast_event.map(Box::new);
                        pending.x = chosen_x;
                    }
                }
            }
        }
        if let Some(index) = stack {
            self.queue_hand_cascade(index);
            self.queue_instant_sorcery_storm(index);
        }
        self.queue_cast_turn_callbacks(caster, cast_event.as_ref(), card.kind_mask() & 1 == 0);
        self.temporary_cast_triggers(caster, card, stack, spell_traits);
        self.capture_cast_creature_subjects(stack, first_trigger);
        self.capture_cast_callbacks(stack, first_trigger, cast_event, spell_subtypes);
        if let Some(index) = stack {
            self.capture_mana_copies(index);
        }
    }

    /// Apply one simultaneous tap event, then collect source-owned triggers.
    /// Entry status and virtual mana funding never use this transition.
    pub(super) fn tap_objects_as(&mut self, actor: Player, ids: &[CardId]) {
        // Keep the ordinary single-source mana tap allocation-free.
        if let &[id] = ids {
            if self.tap_permanent(id) {
                self.finish_tap_event(&[(actor, id)]);
            }
        } else {
            self.tap_objects_by(ids.iter().map(|&id| (actor, id)));
        }
    }

    /// Setup taps in fixture tests use the active player.
    #[cfg(feature = "test-support")]
    pub(super) fn tap_objects(&mut self, ids: &[CardId]) {
        self.tap_objects_as(self.state.active, ids);
    }

    /// Each player can be instructed to tap their own chosen part of the event.
    pub(super) fn tap_objects_by(
        &mut self,
        assignments: impl IntoIterator<Item = (Player, CardId)>,
    ) -> usize {
        let changed: Vec<_> = assignments
            .into_iter()
            .filter(|&(_, id)| self.tap_permanent(id))
            .collect();
        self.finish_tap_event(&changed);
        changed.len()
    }

    fn tap_permanent(&mut self, id: CardId) -> bool {
        let object = &mut self.state.objects[id as usize];
        if object.zone != Zone::Battlefield || object.tapped {
            return false;
        }
        object.tapped = true;
        true
    }

    fn finish_tap_event(&mut self, changed: &[(Player, CardId)]) {
        // Every observer sees the complete simultaneous tapped result. No queued
        // effect resolves until the surrounding action or instruction completes.
        for &(_, id) in changed {
            self.record_tap(self.object_ref(id));
        }
        for &(_, id) in changed {
            self.tapped_triggers(id);
            self.temporary_self_tap_triggers(self.object_ref(id));
        }
        self.tapped_batch_triggers(changed);
    }

    fn tapped_batch_triggers(&mut self, changed: &[(Player, CardId)]) {
        if changed.is_empty() || self.state.tap_sources.is_empty() {
            return;
        }
        self.queue_controlled_creature_tap_grants(changed);
        self.attached_tap_triggers(changed);
        let sources: Vec<_> = self
            .state
            .tap_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id) || {
                    let object = &self.state.objects[id as usize];
                    object.zone == Zone::Command && object.card.is_emblem()
                }
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                match ability.condition.event() {
                    condition @ (TriggerCondition::ControlledPermanentBecomesTapped { .. }
                    | TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped(_)) => {
                        for &(_, id) in changed {
                            if self.state.objects[id as usize].controller != source.controller {
                                continue;
                            }
                            let matches = match condition {
                                TriggerCondition::ControlledPermanentBecomesTapped { kinds } => {
                                    kinds == 0 || self.current_kinds(id) & kinds != 0
                                }
                                TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped(
                                    subtype,
                                ) => self.has_subtype(id, subtype),
                                _ => unreachable!(),
                            };
                            if matches && self.queue_trigger(&source, index) {
                                let object = self.object_ref(id);
                                self.state
                                    .pending_triggers
                                    .last_mut()
                                    .unwrap()
                                    .refer_objects([object]);
                            }
                        }
                    }
                    condition @ (TriggerCondition::ControlledCreaturesBecomeTapped
                    | TriggerCondition::ControlledPermanentsOfSubtypeTapped {
                        ..
                    }) => {
                        let matching: Vec<_> = changed
                            .iter()
                            .filter(|&&(_, id)| {
                                let object = &self.state.objects[id as usize];
                                object.controller == source.controller
                                    && if let TriggerCondition::ControlledPermanentsOfSubtypeTapped {
                                        subtype,
                                        nontoken,
                                    } = condition
                                    {
                                        (!nontoken || !object.is_token())
                                            && self.has_subtype(id, subtype)
                                    } else {
                                        self.is_creature(id)
                                    }
                            })
                            .map(|&(_, id)| self.object_ref(id))
                            .collect();
                        self.queue_tapped_objects(&source, index, matching);
                    }
                    TriggerCondition::ControlledCreatureFirstTapOwnTurn
                        if self.state.active == source.controller =>
                    {
                        for &(_, id) in changed {
                            let object = &self.state.objects[id as usize];
                            let reference = self.object_ref(id);
                            if object.controller == source.controller
                                && self.is_creature(id)
                                && self.first_tap(reference)
                                && self.queue_trigger(&source, index)
                            {
                                self.state
                                    .pending_triggers
                                    .last_mut()
                                    .unwrap()
                                    .entering_object = Some(reference);
                            }
                        }
                    }
                    TriggerCondition::OpponentCreatureTappedByYou { one_or_more } => {
                        let matching: Vec<_> = changed
                            .iter()
                            .filter(|&&(actor, id)| {
                                actor == source.controller
                                    && self.state.objects[id as usize].controller != actor
                                    && self.is_creature(id)
                            })
                            .map(|&(_, id)| self.object_ref(id))
                            .collect();
                        if one_or_more {
                            self.queue_tapped_objects(&source, index, matching);
                        } else {
                            for reference in matching {
                                if self.queue_trigger(&source, index) {
                                    self.state
                                        .pending_triggers
                                        .last_mut()
                                        .unwrap()
                                        .refer_objects([reference]);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn queue_tapped_objects(
        &mut self,
        source: &ObjectView,
        index: usize,
        matching: Vec<ObjectRef>,
    ) {
        if !matching.is_empty() && self.queue_trigger(source, index) {
            self.state
                .pending_triggers
                .last_mut()
                .unwrap()
                .refer_objects(matching);
        }
    }

    fn tapped_triggers(&mut self, id: CardId) {
        if !self.has_trigger(id, |ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::SelfBecomesTapped | TriggerCondition::SelfEntersOrBecomesTapped
            )
        }) {
            return;
        }
        let source = self.object_view(id);
        for (index, ability) in source.trigger_templates() {
            if matches!(
                ability.condition.event(),
                TriggerCondition::SelfBecomesTapped | TriggerCondition::SelfEntersOrBecomesTapped
            ) {
                self.queue_trigger(&source, index);
            }
        }
    }

    /// One event per completed declaration, irrespective of whether its observer attacked.
    pub(super) fn declaration_triggers(
        &mut self,
        actor: Player,
        alone: Option<ObjectRef>,
        declared: &[AttackDeclaration],
        power_event: turn_facts::AttackPowerEvent,
    ) {
        self.attachment_combat_triggers(actor, alone, Some(declared));
        self.temporary_attack_triggers(actor, declared);
        self.defender_attack_group_triggers(actor, declared);
        self.crewed_vehicle_attack_triggers(declared);
        let delayed = self
            .state
            .delayed_opponent_attack_until_next_turn
            .as_deref()
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        for mut packet in delayed {
            let StackKind::TriggeredAbility { ability } = packet.kind else {
                continue;
            };
            let Some(trigger) = packet
                .trigger_definition()
                .triggers()
                .get(usize::from(ability))
            else {
                continue;
            };
            let each_defender = matches!(
                trigger.program.first(),
                Some(Instruction::WeakenDeclaredAttacker(_))
            );
            if each_defender {
                if actor == packet.controller {
                    continue;
                }
                for attack in declared {
                    let defended = match attack.defender {
                        Some(CombatDefender::Player(player)) => player == packet.controller,
                        Some(CombatDefender::Planeswalker(object)) => {
                            self.on_battlefield(object.card)
                                && self.object_ref(object.card) == object
                                && self.state.objects[object.card as usize].controller
                                    == packet.controller
                        }
                        _ => false,
                    };
                    if defended {
                        let mut trigger = packet.clone();
                        trigger.id = self.next_stack_id();
                        trigger.reflexive_subject = Some(Box::new(ReflexiveSubjectView {
                            object: self.object_ref(attack.card),
                            action: false,
                            additional_objects: Vec::new(),
                        }));
                        self.state.pending_triggers.push(trigger);
                    }
                }
            } else if packet.controller == actor {
                let attackers = declared
                    .iter()
                    .filter(|attack| attack.defender == Some(CombatDefender::Player(actor.other())))
                    .map(|attack| self.object_ref(attack.card))
                    .collect::<Vec<_>>();
                if let Some((&first, rest)) = attackers.split_first() {
                    packet.id = self.next_stack_id();
                    packet.reflexive_subject = Some(Box::new(ReflexiveSubjectView {
                        object: first,
                        action: false,
                        additional_objects: rest.to_vec(),
                    }));
                    self.state.pending_triggers.push(packet);
                }
            }
        }
        if !declared.is_empty() {
            self.declared_attack_turn_callbacks(actor, declared);
            let packets: Vec<_> = self
                .state
                .delayed_attack_this_turn
                .as_deref()
                .into_iter()
                .flatten()
                .filter_map(|item| {
                    let StackKind::TriggeredAbility { ability } = item.kind else {
                        return None;
                    };
                    let event = item.trigger_definition().triggers()[usize::from(ability)]
                        .condition
                        .event();
                    (item.controller == actor
                        || matches!(event, TriggerCondition::DelayedCreatureAttacksSubtypeAny(_)))
                    .then(|| (item.clone(), event))
                })
                .collect();
            for (mut packet, event) in packets {
                if let TriggerCondition::DelayedCreatureAttacksSubtypeAny(subtypes)
                | TriggerCondition::DelayedControlledCreatureAttacksSubtypeAny(subtypes) = event
                {
                    for attack in declared {
                        let controlled = self.state.objects[attack.card as usize].controller
                            == packet.controller;
                        if (controlled
                            || matches!(
                                event,
                                TriggerCondition::DelayedCreatureAttacksSubtypeAny(_)
                            ))
                            && subtypes
                                .iter()
                                .any(|name| self.has_subtype(attack.card, name))
                        {
                            let mut trigger = packet.clone();
                            trigger.id = self.next_stack_id();
                            trigger.entering_object = Some(self.object_ref(attack.card));
                            self.state.pending_triggers.push(trigger);
                        }
                    }
                    continue;
                }
                if event == TriggerCondition::DelayedCreatureAttacksAlone {
                    let Some(attacker) = alone else { continue };
                    packet.entering_object = Some(attacker);
                }
                packet.id = self.next_stack_id();
                self.state.pending_triggers.push(packet);
            }
        }
        let sources: Vec<_> = self
            .state
            .attack_sources
            .iter()
            .copied()
            .filter(|&id| {
                let object = &self.state.objects[id as usize];
                match object.zone {
                    Zone::Battlefield => object.controller == actor,
                    Zone::Graveyard => object.owner == actor && object.is_card(),
                    _ => false,
                }
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                if source.zone == Zone::Graveyard
                    && ability.condition.origin() != Some(TargetZone::Graveyard)
                {
                    continue;
                }
                if let TriggerCondition::FirstAttackWithTotalPowerAtLeast(minimum) =
                    ability.condition.event()
                    && power_event
                        .previous_maximum
                        .is_none_or(|prior| prior < i128::from(minimum))
                    && power_event.total >= i128::from(minimum)
                    && self.queue_attack_trigger(&source, index)
                {
                    let objects: Vec<_> =
                        declared.iter().map(|a| self.object_ref(a.card)).collect();
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .refer_objects(objects);
                }
                let condition = ability.condition.event();
                if let TriggerCondition::ControlledAttackWithExactly(count) = condition
                    && !declared.is_empty()
                    && declared.len() == usize::from(count)
                    && self.queue_attack_trigger(&source, index)
                {
                    let attackers: Vec<_> = declared
                        .iter()
                        .map(|attack| self.object_ref(attack.card))
                        .collect();
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .refer_objects(attackers);
                }
                let event_subject = match condition {
                    TriggerCondition::SelfAttacksWithOneCompanion => match declared {
                        [a, b] if a.card == source.id => Some(self.object_ref(b.card)),
                        [a, b] if b.card == source.id => Some(self.object_ref(a.card)),
                        _ => None,
                    },
                    TriggerCondition::ControlledCreatureAttacksAlone => alone,
                    TriggerCondition::ControlledSubtypeAttacksAlone(subtypes) => {
                        alone.filter(|attacker| {
                            subtypes
                                .iter()
                                .any(|name| self.has_subtype(attacker.card, name))
                        })
                    }
                    _ => None,
                };
                if let Some(attacker) = event_subject
                    && self.queue_attack_trigger(&source, index)
                {
                    // This existing field holds a generic exact event object.
                    // Capture the declared attacker, not a target or later combat count.
                    let counters = ability
                        .program
                        .iter()
                        .any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::SurveilScaled(AmountValue::EventObjectTotalCounters)
                            ) || instruction.reads_token_entry_counter_amount(|amount| {
                                amount == AmountValue::EventObjectTotalCounters
                            })
                        })
                        .then(|| self.counter_amounts(attacker.card).total());
                    let item = self.state.pending_triggers.last_mut().unwrap();
                    item.entering_object = Some(attacker);
                    if let Some(counters) = counters {
                        item.set_event_object(EventObjectView {
                            object: attacker,
                            facts: EventObjectFacts::CounterTotal(counters),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                    }
                }
                if condition == TriggerCondition::ControlledSuspectedCreaturesAttack {
                    let attackers: Vec<_> = declared
                        .iter()
                        .filter(|attack| self.is_suspected(attack.card))
                        .map(|attack| self.object_ref(attack.card))
                        .collect();
                    if !attackers.is_empty() && self.queue_attack_trigger(&source, index) {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .refer_objects(attackers);
                    }
                }
                enum AttackRequirement {
                    Any,
                    Other {
                        toxic: bool,
                    },
                    EqualPowerToughness,
                    Keyword(Keywords),
                    Counter(CounterKind),
                    Subtype {
                        subtype: &'static str,
                        exclude: bool,
                    },
                    AnySubtype(&'static [&'static str]),
                }
                let each_attacker = match condition {
                    TriggerCondition::ControlledCreatureAttacks
                    | TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
                    | TriggerCondition::ControlledCreatureAttacksOrBlocks => {
                        Some(AttackRequirement::Any)
                    }
                    TriggerCondition::OtherControlledCreatureAttacks
                    | TriggerCondition::OtherControlledToxicCreatureAttacks => {
                        Some(AttackRequirement::Other {
                            toxic: condition
                                == TriggerCondition::OtherControlledToxicCreatureAttacks,
                        })
                    }
                    TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness => {
                        Some(AttackRequirement::EqualPowerToughness)
                    }
                    TriggerCondition::ControlledCreatureAttacksWithKeyword(keyword) => {
                        Some(AttackRequirement::Keyword(keyword))
                    }
                    TriggerCondition::ControlledCreatureAttacksWithCounter(kind) => {
                        Some(AttackRequirement::Counter(kind))
                    }
                    TriggerCondition::ControlledSubtypeAttacks {
                        subtype,
                        exclude,
                        one_or_more: false,
                    } => Some(AttackRequirement::Subtype { subtype, exclude }),
                    TriggerCondition::ControlledSubtypeAttacksAny(subtypes) => {
                        Some(AttackRequirement::AnySubtype(subtypes))
                    }
                    _ => None,
                };
                if let Some(requirement) = each_attacker {
                    for attacker in declared {
                        let qualifies = match requirement {
                            AttackRequirement::Any => true,
                            AttackRequirement::Other { toxic } => {
                                self.object_ref(attacker.card) != source.reference
                                    && self.state.objects[attacker.card as usize].controller
                                        == source.controller
                                    && (!toxic
                                        || self.characteristic_query().toxic_value(attacker.card)
                                            != 0)
                            }
                            AttackRequirement::EqualPowerToughness => {
                                let stats = self.stats(attacker.card);
                                stats.power == stats.toughness
                            }
                            AttackRequirement::Keyword(keyword) => {
                                keyword == Keywords::NONE
                                    || self.keywords(attacker.card).contains(keyword)
                            }
                            AttackRequirement::Counter(kind) => {
                                self.counter_count(attacker.card, kind) > 0
                            }
                            AttackRequirement::Subtype { subtype, exclude } => {
                                self.has_subtype(attacker.card, subtype) != exclude
                            }
                            AttackRequirement::AnySubtype(subtypes) => subtypes
                                .iter()
                                .any(|subtype| self.has_subtype(attacker.card, subtype)),
                        };
                        if !qualifies {
                            continue;
                        }
                        let object = self.object_ref(attacker.card);
                        let facts = if condition
                            == TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
                        {
                            EventObjectFacts::BattlefieldManaValue(
                                self.object_mana_value(attacker.card),
                            )
                        } else {
                            EventObjectFacts::DamageActor(self.damage_source(attacker.card))
                        };
                        if self.queue_attack_trigger(&source, index) {
                            let trigger = self.state.pending_triggers.last_mut().unwrap();
                            if matches!(
                                condition,
                                TriggerCondition::ControlledSubtypeAttacksAny(_)
                                    | TriggerCondition::ControlledCreatureAttacksWithCounter(_)
                                    | TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness
                                    | TriggerCondition::OtherControlledToxicCreatureAttacks
                                    | TriggerCondition::OtherControlledCreatureAttacks
                            ) {
                                trigger.entering_object = Some(object);
                            }
                            trigger.set_event_object(EventObjectView {
                                object,
                                facts,
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                        }
                    }
                }
                if ability.condition.event()
                    == TriggerCondition::ControlledCreatureAttacksPlayerAlone
                    && let Some(attacker) = alone
                    && matches!(declared[0].defender, Some(CombatDefender::Player(_)))
                    && self.queue_attack_trigger(&source, index)
                {
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .entering_object = Some(attacker);
                }
                if matches!(
                    condition,
                    TriggerCondition::ControlledEquippedCreatureAttacks
                        | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                ) {
                    let reads_equipment =
                        condition == TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies;
                    for attacker in declared {
                        let event = self.object_view(attacker.card);
                        if reads_equipment
                            && (source.reference == event.reference
                                || source.controller != event.controller)
                        {
                            continue;
                        }
                        if self.source_equipment_refs(event.reference).next().is_some()
                            && self.queue_attack_trigger(&source, index)
                        {
                            let packet = self.state.pending_triggers.last_mut().unwrap();
                            if reads_equipment {
                                packet.set_event_object(EventObjectView::with_attached_equipment(
                                    event.reference,
                                    Vec::new(),
                                ));
                            } else {
                                packet.entering_object = Some(event.reference);
                                self.bind_entering_conniver(&event, ability.program);
                            }
                        }
                    }
                }
                if let TriggerCondition::CreatureAttacksYou { colors } = ability.condition.event() {
                    for attacker in declared {
                        if self.state.objects[attacker.card as usize].controller == actor
                            && ability_world::CharacteristicWorld::colors(self, attacker.card)
                                & colors
                                != 0
                            && self.queue_attack_trigger(&source, index)
                        {
                            let object = self.object_ref(attacker.card);
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .refer_objects([object]);
                        }
                    }
                }
                if matches!(
                    condition,
                    TriggerCondition::AttackPlayer(_)
                        | TriggerCondition::AttackPlayerExcludingSubtype(_)
                        | TriggerCondition::AttackPlayerWithPowerAtLeast(_)
                        | TriggerCondition::AttackPlayerWithEquippedCreatures
                ) {
                    // Qualification belongs to this declaration, not all live attackers.
                    // A creature put onto the battlefield attacking did not attack.
                    for player in [Player::P0, Player::P1] {
                        let matching: Vec<_> = declared
                            .iter()
                            .filter(|attack| {
                                attack.defender == Some(CombatDefender::Player(player))
                                    && match condition {
                                        TriggerCondition::AttackPlayer(filter) => self
                                            .creature_matches(
                                                filter,
                                                actor,
                                                source.reference,
                                                attack.card,
                                            ),
                                        TriggerCondition::AttackPlayerExcludingSubtype(subtype) => {
                                            !self.has_subtype(attack.card, subtype)
                                        }
                                        TriggerCondition::AttackPlayerWithPowerAtLeast(power) => {
                                            self.object_view(attack.card).power >= i128::from(power)
                                        }
                                        TriggerCondition::AttackPlayerWithEquippedCreatures => self
                                            .source_equipment_refs(self.object_ref(attack.card))
                                            .next()
                                            .is_some(),
                                        _ => unreachable!(),
                                    }
                            })
                            .map(|attack| self.object_ref(attack.card))
                            .collect();
                        if !matching.is_empty() && self.queue_attack_trigger(&source, index) {
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .refer_objects(matching);
                        }
                    }
                }
                if let TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(maximum) =
                    condition
                {
                    self.small_creature_defender_group_triggers(&source, index, declared, maximum);
                }
                let cohort_filter = match condition {
                    TriggerCondition::ControlledCreatureWithKeywordAttackDeclaration(keyword) => {
                        Some((Some(keyword), 1))
                    }
                    TriggerCondition::ControlledCreatureWithKeywordAttackDeclarationAtLeast {
                        keyword,
                        minimum,
                    } => Some((Some(keyword), usize::from(minimum))),
                    TriggerCondition::ControlledCounteredCreaturesAttackDeclaration => {
                        Some((None, 1))
                    }
                    _ => None,
                };
                if let Some((keyword, minimum)) = cohort_filter {
                    let matching: Vec<_> = declared
                        .iter()
                        .filter(|attack| {
                            keyword.map_or_else(
                                || self.counter_amounts(attack.card).has_any(),
                                |keyword| self.keywords(attack.card).contains(keyword),
                            )
                        })
                        .map(|attack| self.object_ref(attack.card))
                        .collect();
                    if !matching.is_empty()
                        && matching.len() >= minimum
                        && self.queue_attack_trigger(&source, index)
                    {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .refer_objects(matching);
                    }
                }
                let subtype_attack = match ability.condition.event() {
                    TriggerCondition::ControlledSubtypeAttacks {
                        subtype,
                        exclude,
                        one_or_more: true,
                    } => Some((subtype, exclude, 1)),
                    TriggerCondition::ControlledSubtypeAttackDeclaration(subtype) => {
                        Some((subtype, false, 1))
                    }
                    TriggerCondition::ControlledSubtypeAttackAtLeast { subtype, minimum } => {
                        Some((subtype, false, usize::from(minimum)))
                    }
                    _ => None,
                };
                if let Some((subtype, exclude, minimum)) = subtype_attack {
                    let matching: Vec<_> = declared
                        .iter()
                        .filter(|attack| self.has_subtype(attack.card, subtype) != exclude)
                        .map(|attack| self.object_ref(attack.card))
                        .collect();
                    if matching.len() >= minimum
                        && let Some((&object, rest)) = matching.split_first()
                        && self.queue_attack_trigger(&source, index)
                    {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .reflexive_subject = Some(Box::new(ReflexiveSubjectView {
                            object,
                            action: false,
                            additional_objects: rest.to_vec(),
                        }));
                    }
                }
                if let TriggerCondition::AttackDeclared {
                    minimum,
                    power_min,
                    guard,
                }
                | TriggerCondition::CreaturesAttackDeclared {
                    minimum,
                    power_min,
                    guard,
                } = ability.condition.event()
                {
                    let explicit_creatures = matches!(
                        ability.condition.event(),
                        TriggerCondition::CreaturesAttackDeclared { .. }
                    );
                    let mut count = 0usize;
                    let mut objects = Vec::new();
                    for attack in declared {
                        let object = &self.state.objects[attack.card as usize];
                        if object.controller == actor
                            && object.zone == Zone::Battlefield
                            && self.is_creature(attack.card)
                            && power_min.is_none_or(|power| {
                                self.object_view(attack.card).power >= i128::from(power)
                            })
                        {
                            count += 1;
                            if explicit_creatures {
                                objects.push(self.object_ref(attack.card));
                            }
                        }
                    }
                    // This is an event qualification, never an intervening-if recheck.
                    // Player-only clauses do not allocate or retain a creature roster.
                    if count >= usize::from(minimum)
                        && self.step_guard(guard, actor, source.reference, source.tapped)
                        && self.queue_attack_trigger(&source, index)
                    {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .refer_objects(objects);
                    }
                }
            }
        }
    }

    fn small_creature_defender_group_triggers(
        &mut self,
        source: &ObjectView,
        index: usize,
        declared: &[AttackDeclaration],
        maximum: i32,
    ) {
        let mut groups = Vec::<(CombatDefender, Vec<ObjectRef>)>::new();
        for attack in declared {
            let Some(defender @ (CombatDefender::Player(_) | CombatDefender::Planeswalker(_))) =
                attack.defender
            else {
                continue;
            };
            if self.stats(attack.card).power > i128::from(maximum) {
                continue;
            }
            let attacker = self.object_ref(attack.card);
            if let Some((_, objects)) = groups
                .iter_mut()
                .find(|(existing, _)| *existing == defender)
            {
                objects.push(attacker);
            } else {
                groups.push((defender, vec![attacker]));
            }
        }
        for (_, objects) in groups {
            if self.queue_attack_trigger(source, index) {
                self.state
                    .pending_triggers
                    .last_mut()
                    .unwrap()
                    .refer_objects(objects);
            }
        }
    }

    /// One event per defender player in this declaration, with exact non-targeted subjects.
    fn defender_attack_group_triggers(&mut self, actor: Player, declared: &[AttackDeclaration]) {
        let sources: Vec<_> = self
            .state
            .attack_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.has_trigger(id, |ability| {
                        matches!(
                            ability.condition.event(),
                            TriggerCondition::CreaturesAttackYou
                                | TriggerCondition::OpponentAttacksYourPlaneswalkers
                                | TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(_)
                                | TriggerCondition::PlayerAttacksWithAtLeast(_)
                                | TriggerCondition::OpponentAttacked
                        )
                    })
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            let attackers: Vec<_> = declared
                .iter()
                .filter(|row| row.defender == Some(CombatDefender::Player(source.controller)))
                .map(|row| self.object_ref(row.card))
                .collect();
            let opponent_attacked = declared
                .iter()
                .any(|row| row.defender == Some(CombatDefender::Player(source.controller.other())));
            for (index, ability) in source.trigger_templates() {
                match ability.condition.event() {
                    TriggerCondition::OpponentAttacked if opponent_attacked => {
                        self.queue_attack_trigger(&source, index);
                    }
                    TriggerCondition::PlayerAttacksWithAtLeast(minimum)
                        if declared.len() >= usize::from(minimum)
                            && self.queue_attack_trigger(&source, index) =>
                    {
                        let cohort: Vec<_> = declared
                            .iter()
                            .map(|row| self.object_ref(row.card))
                            .collect();
                        let packet = self.state.pending_triggers.last_mut().unwrap();
                        packet.event_player = Some(actor);
                        packet.refer_objects(cohort);
                    }
                    TriggerCondition::OpponentAttacksYourPlaneswalkers
                        if source.controller != actor =>
                    {
                        let cohort: Vec<_> = declared
                            .iter()
                            .filter(|attack| {
                                matches!(attack.defender, Some(CombatDefender::Planeswalker(_)))
                                    && self.attack_threatens_player_or_planeswalker(
                                        attack,
                                        source.controller,
                                    )
                            })
                            .map(|attack| self.object_ref(attack.card))
                            .collect();
                        if !cohort.is_empty() && self.queue_attack_trigger(&source, index) {
                            let packet = self.state.pending_triggers.last_mut().unwrap();
                            packet.event_player = Some(actor);
                            packet.refer_objects(cohort);
                        }
                    }
                    TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(minimum)
                        if source.controller != actor
                            && declared
                                .iter()
                                .filter(|attack| {
                                    self.attack_threatens_player_or_planeswalker(
                                        attack,
                                        source.controller,
                                    )
                                })
                                .take(usize::from(minimum))
                                .count()
                                >= usize::from(minimum)
                            && self.queue_attack_trigger(&source, index) =>
                    {
                        let cohort: Vec<_> = declared
                            .iter()
                            .map(|row| self.object_ref(row.card))
                            .collect();
                        let packet = self.state.pending_triggers.last_mut().unwrap();
                        packet.event_player = Some(actor);
                        packet.refer_objects(cohort);
                        if let Some(event) = &mut packet.event_object {
                            event.facts = EventObjectFacts::DefenderAttackDepartures(Vec::new());
                        }
                    }
                    TriggerCondition::CreaturesAttackYou => {
                        if let Some((&first, rest)) = attackers.split_first()
                            && self.queue_attack_trigger(&source, index)
                        {
                            self.state
                                .pending_triggers
                                .last_mut()
                                .unwrap()
                                .reflexive_subject = Some(Box::new(ReflexiveSubjectView {
                                object: first,
                                action: false,
                                additional_objects: rest.to_vec(),
                            }));
                        }
                    }
                    _ => (),
                }
            }
        }
    }

    pub(super) fn self_block_triggers(&mut self, declared: &[CardId], first_new_block: usize) {
        let observers: Vec<_> = self
            .state
            .attack_sources
            .iter()
            .copied()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_view(id))
            .collect();
        for source in observers {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() != TriggerCondition::ControlledCreatureAttacksOrBlocks
                {
                    continue;
                }
                for (position, &id) in declared.iter().enumerate() {
                    if !declared[..position].contains(&id)
                        && self.on_battlefield(id)
                        && self.state.objects[id as usize].controller == source.controller
                        && self.queue_trigger(&source, index)
                    {
                        let object = self.object_ref(id);
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .entering_object = Some(object);
                    }
                }
            }
        }
        for (index, &id) in declared.iter().enumerate() {
            if declared[..index].contains(&id)
                || !self.has_trigger(id, |ability| {
                    matches!(
                        ability.condition.event(),
                        TriggerCondition::SelfAttacksOrBlocks
                            | TriggerCondition::SelfBlocksCreatureWithKeyword(_)
                    )
                })
            {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                match ability.condition.event() {
                    TriggerCondition::SelfAttacksOrBlocks => {
                        self.queue_trigger(&source, index);
                    }
                    TriggerCondition::SelfBlocksCreatureWithKeyword(keyword) => {
                        for pair in first_new_block..self.state.blocks.len() {
                            let (blocker, attacker) = self.state.blocks[pair];
                            if blocker == id
                                && self.keywords(attacker).contains(keyword)
                                && self.queue_trigger(&source, index)
                            {
                                let object = self.object_ref(attacker);
                                self.state
                                    .pending_triggers
                                    .last_mut()
                                    .unwrap()
                                    .refer_objects([object]);
                            }
                        }
                    }
                    _ => (),
                }
            }
        }
    }

    /// A creature becoming blocked and a pair of creatures meeting in combat
    /// are different events. Multiple blockers share only the former.
    pub(super) fn block_relationship_triggers(
        &mut self,
        first_new_block: usize,
        newly_blocked: &[CardId],
    ) {
        for pair in first_new_block..self.state.blocks.len() {
            let (blocker, attacker) = self.state.blocks[pair];
            self.block_subject_triggers(blocker, attacker, TriggerCondition::SelfBlocksCreature);
            self.block_subject_triggers(
                attacker,
                blocker,
                TriggerCondition::SelfBecomesBlockedByCreature,
            );
            for (id, other) in [(blocker, attacker), (attacker, blocker)] {
                self.block_subject_triggers(
                    id,
                    other,
                    TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
                );
            }
        }
        if newly_blocked.is_empty() {
            return;
        }
        for &id in newly_blocked {
            self.block_subject_triggers(id, id, TriggerCondition::SelfBecomesBlocked);
        }
        let sources: Vec<_> = self
            .state
            .attack_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id)
                    && self.has_trigger(id, |ability| {
                        matches!(
                            ability.condition.event(),
                            TriggerCondition::SourceOrEquippedCreatureBecomesBlocked
                                | TriggerCondition::EquippedCreatureBecomesBlocked
                                | TriggerCondition::ControlledSubtypeBecomesBlocked(_)
                                | TriggerCondition::ControlledCreatureBecomesBlocked
                                | TriggerCondition::ControlledKeywordCreatureBecomesBlocked(_)
                        )
                    })
            })
            .map(|id| self.object_view(id))
            .collect();
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                let event = ability.condition.event();
                if matches!(
                    event,
                    TriggerCondition::SourceOrEquippedCreatureBecomesBlocked
                        | TriggerCondition::EquippedCreatureBecomesBlocked
                ) {
                    for &id in newly_blocked {
                        let object = self.object_ref(id);
                        let matches = match event {
                            TriggerCondition::EquippedCreatureBecomesBlocked => {
                                ability_world::CharacteristicWorld::equipment_attached_to(
                                    self, source.id, object,
                                )
                            }
                            _ => object == source.reference || source.attached_to == Some(object),
                        };
                        if matches && self.queue_trigger(&source, index) {
                            self.bind_trigger_damage_actor(object);
                            let trigger = self.state.pending_triggers.last_mut().unwrap();
                            // The opponent of the attacking player defends players, planeswalkers, and battles.
                            trigger.event_player = Some(self.state.active.other());
                            trigger.refer_objects([object]);
                        }
                    }
                    continue;
                }
                let (subtype, keyword) = match ability.condition.event() {
                    TriggerCondition::ControlledSubtypeBecomesBlocked(subtype) => {
                        (Some(subtype), None)
                    }
                    TriggerCondition::ControlledCreatureBecomesBlocked => (None, None),
                    TriggerCondition::ControlledKeywordCreatureBecomesBlocked(keyword) => {
                        (None, Some(keyword))
                    }
                    _ => continue,
                };
                for &id in newly_blocked {
                    if self.state.objects[id as usize].controller == source.controller
                        && self.is_creature(id)
                        && keyword.is_none_or(|keyword| self.keywords(id).contains(keyword))
                        && subtype.is_none_or(|subtype| self.has_subtype(id, subtype))
                    {
                        self.queue_block_subject(&source, index, id, ability.program);
                    }
                }
            }
        }
    }

    fn block_subject_triggers(&mut self, source: CardId, other: CardId, event: TriggerCondition) {
        let observes =
            |ability: &crate::cards::TriggeredAbility| ability.condition.event() == event;
        if !self.has_trigger(source, observes) {
            return;
        }
        let source = self.object_view(source);
        for (index, ability) in source.trigger_templates() {
            if observes(ability) {
                self.queue_block_subject(&source, index, other, ability.program);
            }
        }
    }

    fn queue_block_subject(
        &mut self,
        source: &ObjectView,
        index: usize,
        id: CardId,
        program: &[Instruction],
    ) {
        if self.queue_trigger(source, index) {
            let object = self.object_ref(id);
            let controller = program
                .iter()
                .any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::LoseLife(PlayerSet::EventObjectController, _)
                    )
                })
                .then(|| self.state.objects[id as usize].controller);
            let packet = self.state.pending_triggers.last_mut().unwrap();
            if program.iter().any(|op| {
                matches!(
                    op,
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::SacrificeBlockingEventAttacker,
                        ..
                    }
                )
            }) {
                packet.event_player = Some(self.state.active.other());
            }
            packet.entering_object = Some(object);
            packet.refer_objects([object]);
            if let Some(controller) = controller {
                packet.event_object.as_mut().unwrap().facts =
                    EventObjectFacts::Controller(controller);
            }
        }
    }

    /// Completed declaration; one historical event per distinct blocking creature.
    pub(super) fn opponent_blocker_triggers(&mut self, actor: Player, declared: &[CardId]) {
        let sources: Vec<_> = self
            .state
            .attack_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id) && self.state.objects[id as usize].controller != actor
            })
            .map(|id| self.object_view(id))
            .collect();
        let mut seen = Vec::new();
        for &blocker in declared {
            if seen.contains(&blocker) {
                continue;
            }
            seen.push(blocker);
            if !self.on_battlefield(blocker)
                || !self.is_creature(blocker)
                || self.state.objects[blocker as usize].controller != actor
            {
                continue;
            }
            let stats = self.stats(blocker);
            if stats.power > 1 && stats.toughness > 1 {
                continue;
            }
            let object = self.object_ref(blocker);
            for source in &sources {
                for (index, ability) in source.trigger_templates() {
                    if ability.condition.event() == TriggerCondition::OpponentCreatureBlocksSmall
                        && self.queue_trigger(source, index)
                    {
                        self.state
                            .pending_triggers
                            .last_mut()
                            .unwrap()
                            .set_event_object(EventObjectView {
                                object,
                                facts: EventObjectFacts::Controller(actor),
                                semantic_objects: None,
                                conniver_creature: None,
                                subtype_lki: None,
                            });
                    }
                }
            }
        }
    }

    /// Reuse the live attachment index once per completed declaration. No arena scan
    /// or mutable granted-ability graph; every queued packet owns its provenance.
    pub(super) fn attachment_block_triggers(&mut self, actor: Player) {
        self.attachment_combat_triggers(actor, None, None);
    }
    fn attachment_combat_triggers(
        &mut self,
        actor: Player,
        alone: Option<ObjectRef>,
        declared_attacks: Option<&[AttackDeclaration]>,
    ) {
        let blocking = declared_attacks.is_none();
        let grants: Vec<_> = self
            .state
            .attachment_sources
            .iter()
            .filter_map(|&id| {
                let grantor = &self.state.objects[id as usize];
                let recipient = grantor.attached_to?;
                if !self.on_battlefield(id)
                    || !self.on_battlefield(recipient.card)
                    || self.object_ref(recipient.card) != recipient
                    || self.state.objects[recipient.card as usize].controller != actor
                    || if let Some(declared) = declared_attacks {
                        !declared.iter().any(|attack| attack.card == recipient.card)
                    } else {
                        !self.state.blocking.contains(&recipient.card)
                    }
                {
                    return None;
                }
                Some((id, recipient))
            })
            .collect();
        for (id, recipient) in grants {
            let giver = self.object_view(id);
            for (index, ability) in giver.trigger_templates() {
                let granted = match ability.condition.event() {
                    TriggerCondition::AttachedAttacksOrBlocks => false,
                    TriggerCondition::AttachedAttacks if !blocking => false,
                    TriggerCondition::EquippedAttacks if !blocking => false,
                    TriggerCondition::EquippedAttacksAlone
                        if !blocking && alone == Some(recipient) =>
                    {
                        false
                    }
                    TriggerCondition::GrantedAttacks if !blocking => true,
                    TriggerCondition::SelfAttacks
                        if !blocking && ability.condition.is_granted() =>
                    {
                        true
                    }
                    _ => continue,
                };
                // In two-player combat the attacked player, planeswalker's
                // controller or battle's protector is the opponent of the attacker.
                let static_grants = if granted {
                    let Some(grants) = self.attachment_trigger_source(&giver, index) else {
                        continue;
                    };
                    Some(grants)
                } else {
                    None
                };
                let source = static_grants.as_ref().map_or(&giver, |(source, _)| source);
                let printed = (!granted).then(|| AttachmentTriggerView {
                    grantor: giver.reference,
                    granting_card: giver.card,
                    recipient,
                    defender: None,
                    static_origin: None,
                    granted: false,
                    origin: giver.copied_grant_origin(),
                });
                for mut event in static_grants
                    .as_ref()
                    .into_iter()
                    .flat_map(|(_, grants)| grants.iter().copied())
                    .chain(printed)
                {
                    event.defender = (!blocking).then_some(actor.other());
                    let event = Some(Box::new(event));
                    if blocking {
                        self.queue_trigger_from(source, index, event);
                    } else if self.queue_attack_trigger_from(source, index, event)
                        && ability.program.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::PutCountersOnAttackBearerAndSharedCreatureTypes { .. }
                            )
                        })
                    {
                        self.bind_trigger_damage_actor(recipient);
                    }
                }
            }
        }
    }

    /// Attack-event multiplicity is separate from ordinary permanent trigger
    /// multipliers so shared ETB/attack conditions and delayed packets stay exact.
    fn queue_attack_trigger(&mut self, source: &ObjectView, index: usize) -> bool {
        self.queue_attack_trigger_from(source, index, None)
    }
    pub(super) fn queue_attack_trigger_from(
        &mut self,
        source: &ObjectView,
        index: usize,
        grant: Option<Box<AttachmentTriggerView>>,
    ) -> bool {
        if !self.queue_trigger_from(source, index, grant) {
            return false;
        }
        // A printed trigger limit caps all additional instances too.
        let queued = self.state.pending_triggers.last().unwrap();
        if queued
            .triggered_ability()
            .condition
            .trigger_limit()
            .is_some()
        {
            return true;
        }
        let extra = trigger_multiplicity::additional_attack_triggers(
            &self.characteristic_query(),
            source.id,
        );
        let item = self.state.pending_triggers.last_mut().unwrap();
        item.additional_triggers = item
            .additional_triggers
            .checked_add(extra)
            .capacity("attack trigger multiplicity exhausted");
        true
    }

    pub(super) fn attack_triggers_for_declaration(
        &mut self,
        source: &ObjectView,
        defender: Option<CombatDefender>,
        declared_count: usize,
        declared_creature_tokens: usize,
        power_event: turn_facts::AttackPowerEvent,
        first_attack: bool,
    ) {
        let borrowed_decayed = source
            .acquired_triggers
            .as_ref()
            .is_some_and(|grant| grant.definition.keywords().contains(Keywords::DECAYED));
        let copied_decayed = source
            .copied_triggers
            .as_ref()
            .filter(|_| source.printed_abilities_available())
            .map_or(0, |view| {
                view.templates()
                    .iter()
                    .filter(|template| template.kind == CopiedTriggerKind::DecayedAttack)
                    .count()
            });
        if source.keywords.contains(Keywords::DECAYED) || borrowed_decayed || copied_decayed > 0 {
            let printed_instances = if source.keywords.contains(Keywords::DECAYED) {
                self.characteristic_query().decayed_instances(source.id)
            } else {
                0
            };
            let instances = printed_instances + usize::from(borrowed_decayed) + copied_decayed;
            for _ in 0..instances {
                let mut item = self.activation_item(source.controller, source.id, 0);
                item.kind = StackKind::DecayedAttack;
                item.attachment_trigger = None;
                item.source_counter_lki = None;
                item.source_quantity_lki = None;
                item.additional_triggers = source
                    .additional_triggers
                    .checked_add(trigger_multiplicity::additional_attack_triggers(
                        &self.characteristic_query(),
                        source.id,
                    ))
                    .capacity("attack trigger multiplicity exhausted");
                self.state.pending_triggers.push(item);
            }
        }
        self.conditional_self_attack_triggers(source);
        let defending_player = self.defending_player_for_attack(defender);
        for (index, ability) in source.trigger_templates() {
            let condition = ability.condition.event();
            let matches = match condition {
                TriggerCondition::SelfAttacks
                | TriggerCondition::SelfAttacksDefendingPlayer
                | TriggerCondition::SelfAttacksIfEquipped
                | TriggerCondition::SelfAttacksOrBlocks
                | TriggerCondition::SelfCastOrAttacks
                | TriggerCondition::SelfEntersOrAttacks => true,
                TriggerCondition::SelfAttacksBattle => self.is_battle_defender(defender),
                TriggerCondition::SelfAttacksUnlessDefenderControlsCreatureSubtype(subtype) => {
                    !self.controls_creature_subtype(defending_player, subtype)
                }
                TriggerCondition::SelfFirstAttack => first_attack,
                TriggerCondition::SelfAttacksPlayerWithMostLife => {
                    matches!(defender, Some(CombatDefender::Player(player))
                        if self.state.players[player.index()].life
                            >= self.state.players[player.other().index()].life)
                }
                TriggerCondition::SelfAttacksAlone => declared_count == 1,
                TriggerCondition::SelfAttacksWithOthers => declared_count > 1,
                TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(minimum) => {
                    declared_count > usize::from(minimum)
                }
                TriggerCondition::SelfAttacksWithOtherSubtype(subtype) => self
                    .state
                    .attackers
                    .iter()
                    .rev()
                    .take(declared_count)
                    .any(|attack| {
                        attack.card != source.id && self.has_subtype(attack.card, subtype)
                    }),
                TriggerCondition::SelfAttacksWithGreaterPower => power_event
                    .greatest_attacker
                    .is_some_and(|power| power > source.power),
                TriggerCondition::SelfAttacksWithTotalPowerAtLeast(minimum) => {
                    power_event.total >= i128::from(minimum)
                }
                TriggerCondition::SelfAttacksWithCreatureToken => {
                    declared_creature_tokens > usize::from(source.is_token())
                }
                TriggerCondition::SelfAttacksWhileSaddled
                | TriggerCondition::SelfEntersOrAttacksWhileSaddled => source.saddled,
                _ => false,
            };
            let event_player = matches!(
                condition,
                TriggerCondition::SelfAttacksDefendingPlayer
                    | TriggerCondition::SelfAttacksPlayerWithMostLife
                    | TriggerCondition::SelfAttacksUnlessDefenderControlsCreatureSubtype(_)
            )
            .then_some(defending_player);
            if matches
                && self.queue_attack_trigger(source, index)
                && let Some(player) = event_player
            {
                self.state.pending_triggers.last_mut().unwrap().event_player = Some(player);
            }
        }
    }

    pub(super) fn prepare_triggers(&mut self) {
        if self.state.transform_choices.is_some() {
            return;
        }
        if self.state.pending == Pending::Priority
            && self.state.entry_batch.is_none()
            && self.state.resolving.is_none()
            && self.state.outcome.is_none()
        {
            self.queue_state_triggers();
        }
        if self.state.pending != Pending::Priority
            || self.state.entry_batch.is_some()
            || self.state.resolving.is_some()
            || self.state.outcome.is_some()
            || self.state.pending_triggers.is_empty()
        {
            return;
        }
        assert!(self.state.ordering_triggers.is_empty());
        self.expand_trigger_multiplicity();
        self.state.ordering_triggers = std::mem::take(&mut self.state.pending_triggers);
        self.continue_trigger_order();
    }

    pub(super) fn continue_trigger_order(&mut self) {
        // CR603.3b places ordinary triggers in APNAP order before abilities
        // that triggered from another ability triggering. Each pass retains
        // independent controller choices within that player's own batch.
        for observers in [false, true] {
            for player in [self.state.active, self.state.active.other()] {
                loop {
                    let mut indices = self
                        .state
                        .ordering_triggers
                        .iter()
                        .enumerate()
                        .filter(|(_, item)| {
                            item.controller == player && item.observes_trigger() == observers
                        })
                        .map(|(i, _)| i);
                    let Some(index) = indices.next() else {
                        break;
                    };
                    if indices.next().is_some() {
                        self.state.pending = Pending::OrderTriggers { player };
                        return;
                    }
                    let item = self.state.ordering_triggers.remove(index);
                    if self.start_announcement(item, true) {
                        return;
                    }
                }
            }
        }
        self.state.pending = Pending::Priority;
        self.state.passes = 0;
    }

    pub(super) fn resolve_top(&mut self) {
        let mut item = self.state.stack.pop().unwrap();
        self.retain_departing_stack_for_triggers(&item);
        // Radiation has an intervening-if condition at trigger and resolution.
        if let StackKind::InherentRule {
            rule: SourceLessRule::Radiation,
            affected_player,
        } = item.kind
            && self.state.players[affected_player.index()]
                .player_counter(crate::cards::PlayerCounterKind::Rad)
                == 0
        {
            self.give_priority();
            return;
        }
        if let StackKind::TriggeredAbility { ability } = item.kind
            && (!self.cast_payment_condition(
                item.trigger_definition().triggers()[ability as usize].condition,
                item.source.expect("triggered ability has source").object,
                item.cast_event.as_deref(),
                item.source_quantity_lki
                    .as_ref()
                    .and_then(|facts| facts.power),
                item.source_counter_lki.as_deref().map(Vec::as_slice),
            ) || !self.trigger_item_guards_hold(
                &item,
                item.trigger_definition().triggers()[ability as usize].condition,
            ) || !self.tap_event_guard(&item)
                || !self.source_quantity_guard(&item)
                || !self.event_object_guard(&item))
        {
            self.give_priority();
            return;
        }
        let was_targeted = !item.targets.is_empty();
        let original_single_spell_card_target = item.kind == StackKind::Spell
            && Self::only_distinct_target(&item.targets).is_some_and(|first| {
                matches!(first.target, Target::Card(_))
                    && first.object.is_some()
                    && item
                        .source
                        .is_some_and(|source| source.card.kind_mask() & (4 | 8) != 0)
            });
        let spec = self.target_spec(&item);
        // Preserve the whole original target set for relational legality. A departed
        // target still contributes its last controller, even though it cannot move.
        // A target defined by an attachment to an earlier target also depends
        // on that earlier target remaining legal. The empty case allocates nothing.
        let relation_illegal: Vec<_> = item
            .targets
            .iter()
            .copied()
            .filter(|bound| !self.resolution_target_relations_hold(&item, *bound, spec, true))
            .collect();
        // Keep explicit slots paired with their targets when some targets go illegal.
        let type_bindings = item.target_type_slots.as_ref().map(|slots| {
            item.targets
                .iter()
                .copied()
                .zip(slots.iter().copied())
                .collect::<Vec<_>>()
        });
        // Retain the existing allocation while borrowing the packet's source facts.
        let mut targets = std::mem::take(&mut item.targets);
        targets.retain(|bound| {
            !relation_illegal.contains(bound)
                && self.same_target_object(*bound)
                && spec
                    .group(bound.group)
                    .is_some_and(|group| self.item_target_matches(&item, group.rule, bound.target))
        });
        item.targets = targets;
        if let Some(bindings) = type_bindings {
            item.target_type_slots = Some(Box::new(
                item.targets
                    .iter()
                    .map(|target| {
                        bindings
                            .iter()
                            .find(|(bound, _)| bound == target)
                            .expect("retained target slot")
                            .1
                    })
                    .collect(),
            ));
        }
        self.retain_resolution_target_budgets(&mut item, spec);
        // CR 702.140b–c replaces both the usual illegal-target rule
        // and the normal entry of a resolving creature spell.
        if item.kind == StackKind::Spell
            && item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Mutate)
        {
            if let Some(target) = item.targets.first().and_then(|target| target.object) {
                self.record_resolved_spell_name(&item);
                self.state.pending = Pending::MutationPlacement {
                    choice: Box::new(MutationPlacement {
                        spell: item.source.expect("mutating creature spell").object,
                        target,
                        player: item.controller,
                    }),
                };
                return;
            }
            item.cast.as_mut().unwrap().method = CastMethod::Normal;
        } else if was_targeted && item.targets.is_empty() {
            if item.kind == StackKind::Spell {
                if item.cast.is_some_and(|c| {
                    matches!(
                        c.face,
                        CastFace::Adventure | CastFace::Omen | CastFace::Back
                    )
                }) {
                    self.move_adventure_spell(&item, Zone::Graveyard);
                } else {
                    self.move_object(item.source.expect("spell has source").id, Zone::Graveyard);
                }
            }
            self.give_priority();
            return;
        }
        let program = match item.kind {
            StackKind::TriggeredAbility { .. }
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedSacrifice
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. }
            | StackKind::DelayedManifestDread
            | StackKind::DelayedWarpExile
            | StackKind::SiegeDefeat
            | StackKind::InherentRule { .. }
            | StackKind::ActivatedAbility { .. } => {
                item.program().expect("selected ability program").1
            }
            StackKind::Spell => {
                let source = item.source.expect("spell has source");
                let enters_tapped =
                    !item.is_copy && item.cast.is_some_and(|cast| cast.permission_enters_tapped);
                match source.card.effect() {
                    Effect::Aura(_) => {
                        if source.card.other_face().is_some() {
                            self.state.objects[source.id as usize].card = source.card;
                        }
                        self.record_resolved_spell_name(&item);
                        let target = item.targets[0];
                        let mut movement =
                            self.entry_move(source.id, Zone::Battlefield, enters_tapped);
                        match target.target {
                            Target::Player(player) => movement.player_attachment = Some(player),
                            _ => movement.attachment = target.object,
                        }
                        movement.cast_event = item.actual_cast_event().map(Box::new);
                        movement.x = item.x.unwrap_or(0);
                        movement.kicker_count =
                            item.cast.as_ref().map_or(0, CastInfo::kicker_count);
                        movement.convokers = item.convokers().cloned();
                        movement.cast_payment =
                            item.cast.filter(|_| !item.is_copy).map(|c| c.payment);
                        movement.cast_origin =
                            item.cast.filter(|_| !item.is_copy).map(|c| c.origin);
                        movement.gift = item.gift_context().map(Box::new);
                        movement.warp_controller = item.delayed_warp_controller();
                        movement.apply_impending_cost(item.cast);
                        self.stage_entries(vec![movement], None);
                        self.give_priority();
                        return;
                    }
                    Effect::Creature(..) | Effect::Permanent => {
                        let linked_cast_exile = if item.is_copy {
                            Vec::new()
                        } else if let Some(EventObjectFacts::LinkedExileCost(cards)) =
                            item.event_object.as_deref().map(|event| &event.facts)
                        {
                            cards.clone()
                        } else {
                            item.cast
                                .and_then(|cast| cast.behold_exiled)
                                .into_iter()
                                .collect()
                        };
                        if source.card.other_face().is_some() {
                            self.state.objects[source.id as usize].card = source.card;
                        }
                        self.record_resolved_spell_name(&item);
                        if let Some((room, _)) = source.card.room_half() {
                            let before = self.chosen_spell_before(&item);
                            let door_colors = before.colors;
                            let mut movement = entries::EntryMove::from_view(
                                before,
                                Zone::Battlefield,
                                enters_tapped,
                            );
                            movement.project_printed_face(room);
                            movement.before.name = source.card.name();
                            movement.before.colors = door_colors;
                            // If a replacement suspends this entry, its public stack
                            // object still has the selected half until the move.
                            self.state.objects[source.id as usize].card = source.card;
                            movement.cast_event = item.actual_cast_event().map(Box::new);
                            movement.kicker_count =
                                item.cast.as_ref().map_or(0, CastInfo::kicker_count);
                            movement.convokers = item.convokers().cloned();
                            movement.cast_payment =
                                item.cast.filter(|_| !item.is_copy).map(|c| c.payment);
                            movement.cast_origin =
                                item.cast.filter(|_| !item.is_copy).map(|c| c.origin);
                            movement.warp_controller = item.delayed_warp_controller();
                            if let Some(mut recipe) = self.copy_recipe(source.object) {
                                recipe.definition = room;
                                self.set_copy_recipe(source.object, recipe);
                                movement.before.copy_recipe = Some(recipe);
                            }
                            self.stage_entries(vec![movement], None);
                        } else if item.cast.is_some_and(|c| {
                            c.offspring == Some(true)
                                || c.kicker == Some(true)
                                || c.bargain == Some(true)
                                || c.evidence == Some(true)
                                || c.impending
                                || c.phyrexian_life != 0
                                || matches!(c.gift, Some(GiftDeclaration::Promised { .. }))
                                || matches!(
                                    c.method,
                                    CastMethod::Warp
                                        | CastMethod::Sneak
                                        | CastMethod::Disguise
                                        | CastMethod::Blitz
                                        | CastMethod::Escape
                                        | CastMethod::GrantedEscape(_)
                                )
                                || source.card.entry_counter_rules().iter().any(|r| {
                                    matches!(
                                        r.amount,
                                        EntryCounterAmount::ColorsSpent
                                            | EntryCounterAmount::ColorsSpentKind(_)
                                            | EntryCounterAmount::CastPayment(_)
                                            | EntryCounterAmount::ManaSpent
                                            | EntryCounterAmount::PerConvokingCreature(_)
                                            | EntryCounterAmount::IfNotCastOrZero(_)
                                            | EntryCounterAmount::IfEscaped { .. }
                                            | EntryCounterAmount::WebSlingingReturnedManaValue
                                    )
                                })
                        }) || item.x.is_some()
                            || enters_tapped
                            || self.has_cast_entry_counters(source.object)
                            || !source.card.graveyard_cast_entry_counters().is_empty()
                            || !source.card.hand_cast_entry_counters().is_empty()
                            || !source.card.cast_entry_counters().is_empty()
                            || !source.card.evoke_costs().is_empty()
                            || !linked_cast_exile.is_empty()
                            || self.state.day_night == Some(crate::cards::DayNight::Night)
                                && source.card.bound_face() == Some(crate::cards::DayNight::Day)
                            || source.card.entry_choice().is_some()
                            || source.card.entry_copy().is_some()
                            || !next_entry_copies::rows(self).is_empty()
                            || source.card.entry_exile_counters().is_some()
                            || source.card.devour().is_some()
                            || ability_world::CharacteristicWorld::exiles_uncast_creature_entries(
                                self,
                            )
                            || self.has_entry_counter_replacements(source.card)
                            || self.may_enter_with_riot(source.card)
                            || source.card.kind_mask() & crate::cards::BATTLE_KIND != 0
                        {
                            let mut movement = self.entry_move(
                                source.id,
                                Zone::Battlefield,
                                enters_tapped
                                    || item.cast.is_some_and(|c| c.method == CastMethod::Sneak),
                            );
                            movement.attacking = item.cast.and_then(|c| c.sneak_defender);
                            movement.sneak_paid =
                                item.cast.is_some_and(|c| c.method == CastMethod::Sneak);
                            movement.warp_controller = item.delayed_warp_controller();
                            movement.cast_event = item.actual_cast_event().map(Box::new);
                            movement.kicker_count =
                                item.cast.as_ref().map_or(0, CastInfo::kicker_count);
                            movement.convokers = item.convokers().cloned();
                            movement.cast_payment =
                                item.cast.filter(|_| !item.is_copy).map(|c| c.payment);
                            movement.phyrexian_life = item
                                .cast
                                .filter(|_| !item.is_copy)
                                .map_or(0, |cast| cast.phyrexian_life);
                            movement.cast_origin =
                                item.cast.filter(|_| !item.is_copy).map(|c| c.origin);
                            movement.evoked = item.cast.is_some_and(|c| c.evoked);
                            movement.apply_impending_cost(item.cast);
                            movement.linked_cast_exile = linked_cast_exile;
                            movement.offspring_paid =
                                item.cast.is_some_and(|c| c.offspring == Some(true));
                            movement.gift = item.gift_context().map(Box::new);
                            movement.bargained = item.cast.is_some_and(|c| c.bargain == Some(true));
                            movement.x = item.x.unwrap_or(0);
                            movement.evidence_collected =
                                item.cast.is_some_and(|c| c.evidence == Some(true));
                            movement.blitz_paid = item
                                .cast
                                .is_some_and(|cast| cast.method == CastMethod::Blitz);
                            if movement.blitz_paid {
                                self.stage_entries_with_delayed_sacrifice(vec![movement], &item);
                            } else {
                                self.stage_entries(vec![movement], None);
                            }
                        } else {
                            let mut event = self.move_object_raw(source.id, Zone::Battlefield);
                            event.cast_event = item.actual_cast_event().map(Box::new);
                            event.convokers = item.convokers().cloned();
                            event.was_cast = item.cast.is_some() && !item.is_copy;
                            if event.moved && event.destination == Zone::Battlefield {
                                self.state.objects[event.after.card as usize]
                                    .entered_from_cast_spell = event.was_cast;
                            }
                            event.cast_origin =
                                item.cast.filter(|_| !item.is_copy).map(|cast| cast.origin);
                            self.finish_zone_events(std::slice::from_ref(&event), &[]);
                        }
                        self.give_priority();
                        return;
                    }
                    Effect::Spell(..) | Effect::Modal(_) => {
                        item.program().expect("selected spell program").1
                    }
                    Effect::Land | Effect::Emblem | Effect::Dungeon | Effect::Unsupported => {
                        unreachable!("unsupported spell admitted")
                    }
                }
            }
        };
        if program
            .iter()
            .any(|i| matches!(i, Instruction::IfThisAbilityResolutionNumber { .. }))
        {
            self.record_ability_resolution(&item);
        }
        assert!(self.state.resolving.is_none());
        let reads_target_power = program.iter().any(|instruction| {
            let target_power = |amount| amount == AmountValue::TargetCreaturePower;
            match instruction {
                Instruction::DamageByTargetPower { .. } => true,
                Instruction::AmassGoblinsScaled { amount, .. }
                | Instruction::DamageScaled(amount)
                | Instruction::DamageAllTargetsScaled(amount)
                | Instruction::DamageToEventObjectScaled(amount)
                | Instruction::DamagePlayersAndPermanents { amount, .. }
                | Instruction::GainLifeScaled(_, amount)
                | Instruction::DamagePlayersScaled(_, amount)
                | Instruction::LoseLifeScaled(_, amount)
                | Instruction::IfAmountAtLeast { value: amount, .. } => {
                    amount.any_leaf(target_power)
                }
                _ => instruction.reads_token_entry_counter_amount(target_power),
            }
        });
        let reads_target_attacking = program.iter().any(|instruction| {
            matches!(instruction, Instruction::DrawTargetControllerIfNotAttacking)
        });
        let reads_target_damage = program.iter().any(|instruction| {
            matches!(instruction, Instruction::DrawTargetControllerIfUndamaged(_))
        });
        let reads_target_legendary_kind = program
            .iter()
            .any(|instruction| matches!(instruction, Instruction::DrawIfTargetLegendaryKind(_)));
        let reads_target_card = program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::EnsureGoblinArmyFor(PlayerSet::TargetController)
                    | Instruction::AmassGoblinsScaled {
                        player: PlayerSet::TargetController,
                        ..
                    }
                    | Instruction::DrawIfTargetController
                    | Instruction::GainLife(PlayerSet::TargetController, _)
                    | Instruction::GainLifeScaled(PlayerSet::TargetController, _)
                    | Instruction::LoseLife(PlayerSet::TargetController, _)
                    | Instruction::LoseLifeScaled(PlayerSet::TargetController, _)
                    | Instruction::DamagePlayers(PlayerSet::TargetController, _)
                    | Instruction::DamagePlayersScaled(PlayerSet::TargetController, _)
                    | Instruction::Draw(PlayerSet::TargetController, _)
                    | Instruction::DrawScaled(PlayerSet::TargetController, _)
                    | Instruction::DrawHalfLibraryRoundedUp(PlayerSet::TargetController)
                    | Instruction::Mill(PlayerSet::TargetController, _)
                    | Instruction::DrawPowerOfTwoChosenX(PlayerSet::TargetController)
                    | Instruction::DrawToHandSize {
                        players: PlayerSet::TargetController,
                        ..
                    }
                    | Instruction::CreateTokensFor {
                        players: PlayerSet::TargetController,
                        ..
                    }
                    | Instruction::CreateTokensForScaled {
                        players: PlayerSet::TargetController,
                        ..
                    }
                    | Instruction::ChooseObjects {
                        players: PlayerSet::TargetController,
                        ..
                    }
                    | Instruction::DrawTargetControllerIfNotAttacking
                    | Instruction::ManifestDreadForTargetController
                    | Instruction::DrawIfTargetLegendaryKind(_)
                    | Instruction::LoseLifeTargetCardManaValue(_)
                    | Instruction::MayTargetController { .. }
                    | Instruction::SearchTargetController(_)
                    | Instruction::SearchTargetControllerWithEntryCounters { .. }
                    | Instruction::DeployFirstCreatureFromTargetControllersLibrary
                    | Instruction::LoseLifeTargetController(_)
                    | Instruction::DamageTargetController(_)
                    | Instruction::DecreaseLeadingSpeed {
                        players: PlayerSet::TargetController,
                        ..
                    }
            )
        });
        let reads_target_copy = program.contains(&Instruction::CreateCopyTokenFromTargetWithLki);
        let facts = (reads_target_power
            || reads_target_card
            || reads_target_damage
            || reads_target_copy)
            .then(|| {
                Box::new(ResolutionFacts {
                    targets: item
                        .targets
                        .iter()
                        .filter(|_| reads_target_power || reads_target_card || reads_target_damage)
                        .filter_map(|bound| match bound.target {
                            Target::Card(card) => Some(TargetCardFacts {
                                object: self.object_ref(card),
                                group: bound.group,
                                power: if reads_target_power && self.is_creature(card) {
                                    self.stats(card).power
                                } else {
                                    0
                                },
                                controller: self.state.objects[card as usize].controller,
                                legendary: reads_target_legendary_kind
                                    && ability_world::CharacteristicWorld::legendary(self, card),
                                kinds: if reads_target_legendary_kind {
                                    self.object_kinds(card, &self.state.objects[card as usize])
                                } else {
                                    0
                                },
                                mana_value: self.object_mana_value(card),
                                damaged: reads_target_damage
                                    && self.state.objects[card as usize].damaged_this_turn,
                                attacking: reads_target_attacking
                                    && self.state.attackers.iter().any(|a| a.card == card),
                            }),
                            _ => None,
                        })
                        .collect(),
                    copy_targets: if reads_target_copy {
                        item.targets
                            .iter()
                            .filter_map(|bound| bound.object)
                            .filter(|object| self.on_battlefield(object.card))
                            .map(|object| (object, None))
                            .collect()
                    } else {
                        Vec::new()
                    },
                    ..ResolutionFacts::default()
                })
            });
        self.state.resolving = Some(Resolution {
            pending_assimilated_form: None,
            power_difference: None,
            chosen_color: None,
            chosen_card_name: None,
            chosen_creature_type: None,
            target_counter_removal: None,
            linked_copy: None,
            blight_copy: None,
            cascade: None,
            facts,
            sacrificed_power: None,
            sacrificed_mana_value: None,
            exile_continuation: None,
            exiled_type_replacements: None,
            repeated_instruction_remaining: None,
            explore: None,
            manifest_sequence: None,
            evidence: None,
            connive: None,
            proliferate: None,
            item,
            program,
            pc: 0,
            target_group: 0,
            original_single_spell_card_target,
            moved_count: None,
            exiled_library_land: false,
            exiled_library_nonland: false,
            remembered_draws: None,
            remembered_objects: None,
            remembered_copy_recipes: None,
            discard_after: None,
            optional_wheel: None,
            color_sequence: None,
            discards: [0; 2],
            mana_payment: None,
            forage: None,
            repeated_life_choice: None,
            selected_discards: [Vec::new(), Vec::new()],
            milled: Vec::new(),
            discarded_card: None,
            discarded_kinds: 0,
            milled_selection: None,
            library: None,
            selection: None,
            return_attachment: None,
            target_library: None,
            search: None,
            deferred_search_shuffle: false,
            search_result: None,
            exile_name_search: None,
            optional_searches: None,
            choice: None,
        });
        self.run_program();
    }

    pub(super) fn program_players(
        &self,
        set: PlayerSet,
        item: &SpellView,
    ) -> impl Iterator<Item = Player> + use<> {
        let controller = item.controller;
        let players = match set {
            PlayerSet::SourceOwner => [
                item.source().and_then(|source| {
                    self.state
                        .objects
                        .get(source.id as usize)
                        .map(|object| object.owner)
                }),
                None,
            ],
            PlayerSet::EnchantedPlayer => [
                item.source.and_then(|source| {
                    if self.object_ref(source.id) == source.object && self.on_battlefield(source.id)
                    {
                        self.state.objects[source.id as usize].attached_to_player
                    } else {
                        item.source_attached_player
                    }
                }),
                None,
            ],
            PlayerSet::TargetController => [
                self.state.resolving.as_ref().and_then(|r| {
                    r.target_card_facts()
                        .iter()
                        .find(|f| f.group == r.target_group)
                        .map(|f| {
                            if self.object_ref(f.object.card) == f.object {
                                self.state.objects[f.object.card as usize].controller
                            } else {
                                f.controller
                            }
                        })
                }),
                None,
            ],
            PlayerSet::EventPlayer => [
                Some(
                    item.event_player
                        .or_else(|| item.attachment_trigger.as_ref()?.defender)
                        .expect("event player must be captured"),
                ),
                None,
            ],
            PlayerSet::EventObjectController => [self.event_object_controller(item), None],
            PlayerSet::CastingPlayer | PlayerSet::OtherThanCastingPlayer => {
                let caster = item
                    .cast_event
                    .as_ref()
                    .expect("casting player requires cast event")
                    .controller;
                let player = if set == PlayerSet::CastingPlayer {
                    caster
                } else {
                    caster.other()
                };
                [Some(player), None]
            }
            PlayerSet::DamagedPlayer => [
                Some(
                    item.damage_event
                        .expect("damaged player requires a damage event")
                        .player,
                ),
                None,
            ],
            PlayerSet::DrawingPlayer => [
                Some(
                    item.draw_event
                        .expect("drawing player requires draw event")
                        .player,
                ),
                None,
            ],
            PlayerSet::Active => [Some(self.state.active), None],
            PlayerSet::Controller => [Some(controller), None],
            PlayerSet::Opponent => [Some(controller.other()), None],
            PlayerSet::OpponentPoisonAtLeast(minimum) => {
                let opponent = controller.other();
                [
                    (self.state.players[opponent.index()].poison_counters >= minimum)
                        .then_some(opponent),
                    None,
                ]
            }
            PlayerSet::Each => [Some(self.state.active), Some(self.state.active.other())],
            PlayerSet::PlayersAttackedBySource => {
                let attacked = item
                    .source
                    .map_or(0, |source| self.players_attacked_by_source(source.object));
                [self.state.active, self.state.active.other()]
                    .map(|player| (attacked & (1 << player.index()) != 0).then_some(player))
            }
            PlayerSet::ControllingAnyKind(_) | PlayerSet::ControllingMulticoloredCreature => {
                let (kinds, multicolored) = match set {
                    PlayerSet::ControllingAnyKind(kinds) => (kinds, false),
                    _ => (1, true),
                };
                let mut eligible = [false; 2];
                let query = self.characteristic_query();
                for (index, object) in self.state.objects.iter().enumerate() {
                    if object.zone == Zone::Battlefield
                        && !eligible[object.controller.index()]
                        && ability_world::CharacteristicWorld::kinds(&query, index as CardId)
                            & kinds
                            != 0
                        && (!multicolored
                            || ability_world::CharacteristicWorld::colors(&query, index as CardId)
                                .count_ones()
                                >= 2)
                    {
                        eligible[object.controller.index()] = true;
                    }
                }
                [self.state.active, self.state.active.other()]
                    .map(|player| eligible[player.index()].then_some(player))
            }
            PlayerSet::ControllingCreaturePowerAtLeast(minimum) => {
                let mut eligible = [false; 2];
                let query = self.characteristic_query();
                for (index, object) in self.state.objects.iter().enumerate() {
                    let id = index as CardId;
                    if object.zone == Zone::Battlefield
                        && !eligible[object.controller.index()]
                        && ability_world::CharacteristicWorld::kinds(&query, id) & 1 != 0
                        && query.stats(id).power >= i128::from(minimum)
                    {
                        eligible[object.controller.index()] = true;
                    }
                }
                [self.state.active, self.state.active.other()]
                    .map(|player| eligible[player.index()].then_some(player))
            }
            PlayerSet::MostCreatures => {
                let mut counts = [0; 2];
                for (id, object) in self.state.objects.iter().enumerate() {
                    if object.zone == Zone::Battlefield && self.is_creature(id as CardId) {
                        counts[object.controller.index()] += 1;
                    }
                }
                let first = self.state.active;
                [first, first.other()].map(|player| {
                    (counts[player.index()] >= counts[player.other().index()]).then_some(player)
                })
            }
            PlayerSet::SpeedBelow(threshold) => {
                let first = self.state.active;
                [first, first.other()].map(|player| {
                    (self.state.players[player.index()].speed < threshold).then_some(player)
                })
            }
            PlayerSet::Targeted => {
                let first = self.state.active;
                let selected = |player| {
                    item.targets
                        .iter()
                        .any(|bound| bound.target == Target::Player(player))
                };
                [
                    selected(first).then_some(first),
                    selected(first.other()).then_some(first.other()),
                ]
            }
        };
        players.into_iter().flatten()
    }

    /// Selected players own a resolution-time recipient set; creatures are not targets.
    pub(super) fn player_creature_recipients(
        &self,
        players: PlayerSet,
        item: &SpellView,
    ) -> Vec<CardId> {
        let controllers: Vec<_> = self.program_players(players, item).collect();
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                self.on_battlefield(*id as CardId)
                    && self.is_creature(*id as CardId)
                    && controllers.contains(&object.controller)
            })
            .map(|(id, _)| id as CardId)
            .collect()
    }

    /// Move chosen hands together, then draw in APNAP order.
    /// Entry replacements and interrupted draws suspend between stages.
    fn advance_optional_wheel(&mut self) -> bool {
        let Some(wheel) = self.state.resolving.as_ref().and_then(|r| r.optional_wheel) else {
            return false;
        };
        if !wheel.running {
            return false;
        }
        if wheel.next >= 3 {
            self.state.resolving.as_mut().unwrap().optional_wheel = None;
            return false;
        }
        self.state
            .resolving
            .as_mut()
            .unwrap()
            .optional_wheel
            .as_mut()
            .unwrap()
            .next += 1;
        if wheel.next == 0 {
            let cause = self.state.resolving.as_ref().unwrap().item.controller;
            let cards: Vec<_> = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    ((object.zone == Zone::Hand
                        || (wheel.shuffle && object.zone == Zone::Graveyard))
                        && object.is_card()
                        && wheel.choices[object.owner.index()] == Some(true))
                    .then_some(id as CardId)
                })
                .collect();
            if wheel.shuffle {
                let events = self.move_objects_raw(&cards, Zone::Library);
                for player in [wheel.first, wheel.first.other()] {
                    if wheel.choices[player.index()] == Some(true) {
                        self.shuffle_library_cards(player);
                    }
                }
                self.finish_zone_events(&events, &[]);
            } else {
                self.discard_batch_with_after(&cards, None, Some(cause), None);
            }
        } else {
            let player = if wheel.next == 1 {
                wheel.first
            } else {
                wheel.first.other()
            };
            if wheel.choices[player.index()] == Some(true) {
                self.draw_many(player, u128::from(wheel.amount));
            }
        }
        true
    }
    pub(super) fn run_program(&mut self) {
        if self.miracle_choice_pending() {
            return;
        }
        // Casting during an effect suspends its owned program, including through
        // additional-cost entry and replacement continuations.
        if let Some(free) = &self.state.resolution_free_casts {
            if self.state.announcing.is_none() && self.state.entry_batch.is_none() {
                self.state.pending = Pending::ResolutionCasts {
                    player: free.player,
                };
            }
            return;
        }
        loop {
            if self.state.outcome.is_some() {
                self.state.resolving = None;
                self.state.pending = Pending::Terminal;
                return;
            }
            self.sync_bound_faces();
            if let Some(batch) = &mut self.state.transform_choices {
                if batch.resume == faces::TransformResume::Caller {
                    batch.resume = faces::TransformResume::Program;
                }
                return;
            }
            // Type transitions remove combatants before the next instruction.
            self.refresh_combat_battle_types();
            // A transient threshold between instructions grants the designation
            // immediately, before a later instruction can remove a permanent.
            self.refresh_enduring_stories();
            self.refresh_graveyard_borrowing();
            self.remember_opposing_face_down_creatures();
            self.queue_state_triggers();
            if self.miracle_choice_pending() {
                return;
            }
            self.finish_power_difference_boost();
            if self.finish_cascade() || self.resume_cycling_draws() {
                return;
            }
            if self.advance_replacements(false) {
                return;
            }
            self.finish_pending_assimilated_form();
            if self.finish_blight_copy() {
                // The creation continuation owns program resumption, including
                // when all entries and their replacements complete immediately.
                self.advance_replacements(true);
                return;
            }
            if self.advance_color_counter_sequence() {
                return;
            }
            if self.advance_remembered_counter_distribution() {
                return;
            }
            if self.advance_proliferate() {
                return;
            }
            if self.state.entry_batch.is_some()
                || self
                    .state
                    .resolving
                    .as_ref()
                    .unwrap()
                    .mana_payment
                    .is_some()
            {
                return;
            }
            if self.advance_exiled_type_replacements() {
                if self.advance_entries_with_resume(false)
                    || self.state.replacements.is_some()
                    || self.state.resolving.as_ref().unwrap().choice.is_some()
                {
                    return;
                }
                continue;
            }
            if self.finish_revealed_library_batch() {
                continue;
            }
            self.refresh_inherited_link_continuity();
            if self.advance_manifest_dread() {
                return;
            }
            if self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .choice
                .as_ref()
                .is_some_and(|choice| matches!(choice.kind, EffectChoiceKind::DiscardedLand { .. }))
                && self.advance_effect_choice()
            {
                return;
            }
            if self.advance_repeated_life_choice() {
                return;
            }
            if self.state.resolving.as_ref().unwrap().explore.is_some() {
                // A new placement batch must advance to an actual choice here.
                // A previous explore may have resumed this same program from
                // inside the action boundary's replacement settlement.
                if self.advance_explore() && self.state.replacements.is_none() {
                    return;
                }
                continue;
            }
            if self.advance_optional_wheel() {
                continue;
            }
            if self.resume_exile_continuation() {
                continue;
            }
            if self.advance_legendary_split_search() {
                return;
            }
            if self.advance_optional_searches() {
                return;
            }
            if self.advance_return_attachment() {
                return;
            }
            if self.finish_entered_library_selection() {
                return;
            }
            if self.resume_exile_name_search() {
                return;
            }
            if self.state.resolving.as_ref().unwrap().connive.is_some() && self.advance_connive() {
                return;
            }
            // Each player chooses their discards privately in APNAP order.
            // Hand exhaustion completes that player's choices.
            for player in [self.state.active, self.state.active.other()] {
                let remaining = self.state.resolving.as_ref().unwrap().discards[player.index()];
                if remaining > 0 {
                    if self.hand_count(player)
                        > self.state.resolving.as_ref().unwrap().selected_discards[player.index()]
                            .len()
                    {
                        self.state.pending = Pending::EffectDiscard { player, remaining };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().discards[player.index()] = 0;
                }
            }
            // All choices precede the simultaneous discard event. Later players
            // must not see earlier players' selected hand identities.
            let selected =
                std::mem::take(&mut self.state.resolving.as_mut().unwrap().selected_discards);
            let discarded: Vec<_> = [self.state.active, self.state.active.other()]
                .into_iter()
                .flat_map(|player| selected[player.index()].iter().copied())
                .collect();
            let after = self.state.resolving.as_mut().unwrap().discard_after.take();
            if !discarded.is_empty() || after.is_some() {
                let cause = self.state.resolving.as_ref().unwrap().item.controller;
                self.discard_batch_with_after(&discarded, None, Some(cause), after);
                if self.state.entry_batch.is_some()
                    || self.state.resolving.as_ref().unwrap().choice.is_some()
                    || self.miracle_choice_pending()
                {
                    return;
                }
            }
            let resolution = self.state.resolving.as_mut().unwrap();
            let Some(instruction) = resolution.program.get(resolution.pc).copied() else {
                self.abandon_linked_choices();
                let item = self.state.resolving.take().unwrap().item;
                self.record_resolved_spell_name(&item);
                if item.kind == StackKind::Spell
                    && self.state.objects[item
                        .source
                        .expect("instruction requires an object source")
                        .id as usize]
                        .zone
                        == Zone::Stack
                {
                    if self.finish_spell_with_resolution_exile(&item) {
                        // The selected resolution replacement already completed its exact move.
                    } else if item.cast.is_some_and(|c| c.face == CastFace::Adventure) {
                        self.finish_adventure(&item);
                    } else if item.cast.is_some_and(|c| c.face == CastFace::Omen) {
                        self.finish_omen(&item);
                    } else {
                        self.move_adventure_spell(&item, Zone::Graveyard);
                    }
                }
                self.prune_linked_exiles();
                if item.is_original_state_trigger() {
                    self.queue_state_triggers();
                }
                self.give_priority();
                return;
            };
            resolution.pc += 1;
            let mut item = resolution.item.clone();
            if !matches!(
                instruction,
                Instruction::Fight { .. }
                    | Instruction::ExileTargetUntilSecondTargetLeaves
                    | Instruction::IfTargetEnteredThisTurn { .. }
                    | Instruction::IfTargetCardKinds { .. }
                    | Instruction::FightForExcess { .. }
                    | Instruction::GroupPowerDamage { .. }
                    | Instruction::GroupPowerDamageAny { .. }
                    | Instruction::GroupsPowerDamage { .. }
                    | Instruction::RevealTargetHandExileUntilSourceLeaves
                    | Instruction::MayAttachControlledEquipment { .. }
                    | Instruction::MayAttachAnyControlledEquipment { .. }
                    | Instruction::MayAttachControlledEquipmentUntilNextEndStep { .. }
                    | Instruction::MayDestroyAttachedEquipment { .. }
                    | Instruction::MayIfTargetIsEquipped { .. }
                    | Instruction::DestroyAllEquipmentAttachedToTarget { .. }
                    | Instruction::AttachTargetEquipmentToEntering
                    | Instruction::MayAttachSource { .. }
                    | Instruction::MayMoveAttachmentByGroups { .. }
                    | Instruction::RequireTargetBlock { .. }
                    | Instruction::RequireTargetsBlocked { .. }
                    | Instruction::RequireAllBlockersForTargets { .. }
                    | Instruction::ProhibitBlockerPowerAtMost { .. }
                    | Instruction::RestrictBlockerPower { .. }
                    | Instruction::AttachPriorSourceEquipment { .. }
                    | Instruction::AttachEquipmentByGroups { .. }
                    | Instruction::AttachEquipmentGroupsReflexive { .. }
                    | Instruction::ReturnAllTargetsToHand
                    | Instruction::ReturnAllTargetsToBattlefield
                    | Instruction::UntapOwnAndTapOtherTargets
                    | Instruction::DestroyAllTargets
                    | Instruction::DestroyTargetsRememberCopies { .. }
                    | Instruction::ReturnGraveyardTargetsToHandOrBattlefield { .. }
                    | Instruction::ReturnGraveyardTargetsAnimated { .. }
                    | Instruction::ExileAllTargetsLinkedToSource
                    | Instruction::ExileAllTargets
                    | Instruction::ExileTargetsReplaceWithSharedTypes
                    | Instruction::ExileTargetsRememberControllers
                    // These aggregate operations consume every independently
                    // revalidated target role, regardless of SelectGroup.
                    | Instruction::MayIfTargetGroupsPresent { .. }
                    | Instruction::ExchangeControlTargets
                    | Instruction::ExchangeControlTargetGroup(_)
                    | Instruction::MakeTargetsTreasureWhileSourceRemains
                    | Instruction::MakeTargetsTreasure
                    | Instruction::BlinkFollowingPublicMove { all_groups: true }
                    | Instruction::DestroyTargetsThenSourceCountersIfOwnCreature { .. }
                    | Instruction::CopyTargetSpell { .. }
                    | Instruction::CopyTargetAbility { .. }
                    | Instruction::CopyTargetSpellOrAbility { .. }
                    | Instruction::CopyTargetAbilityX { .. }
                    | Instruction::GrowTargetGroup { .. }
                    | Instruction::DamageByGroup { .. }
                    | Instruction::DamageAllTargetsScaled(_)
                    | Instruction::DamageTargetAndTargetPlayersCreatures { .. }
                    | Instruction::GrantKeywordsToUnchosenTargets { .. }
                    | Instruction::LoyaltyDamage { .. }
                    | Instruction::PowerDamage { .. }
                    | Instruction::PowerDamageWithTrample { .. }
                    | Instruction::CreaturePowerDamageAny { .. }
                    | Instruction::CreaturePowerDamageBatch { .. }
                    | Instruction::SacrificeTarget { .. }
                    | Instruction::ScaledPowerDamage { .. }
                    | Instruction::CreateCopyTokenForPlayer { .. }
                    | Instruction::BecomeCopy(..)
                    | Instruction::CopyTargetOntoSourceUntilEnd(_)
                    | Instruction::CopyTargetGroupsForIncarnation { .. }
                    | Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary { .. }
                    | Instruction::ShuffleGraveyardTargetsIntoControllerLibrary { .. }
                    | Instruction::ShuffleGraveyardTargetsIntoOwnersLibraries { .. }
                    | Instruction::GainControl {
                        controller: PlayerSet::Targeted,
                        ..
                    }
                    | Instruction::GainControlRememberCount {
                        controller: PlayerSet::Targeted,
                        ..
                    }
            ) {
                item.targets
                    .retain(|bound| bound.group == resolution.target_group);
            }
            match instruction {
                Instruction::OfferMadnessCast(cost) => {
                    if self.offer_madness_cast(&item, cost) {
                        return;
                    }
                }
                Instruction::OfferMiracleCast(cost) => {
                    if self.offer_miracle_cast(&item, cost) {
                        return;
                    }
                }
                Instruction::Cascade => {
                    if self.start_cascade(&item) {
                        return;
                    }
                }
                Instruction::ExileUntilLesserInstantSorceryCastFreeThisTurn => {
                    self.exile_until_lesser_instant_sorcery(&item);
                }
                Instruction::ExileUntilLesserLegendaryCastFree => {
                    if self.exile_until_lesser_legendary_cast_free(&item) {
                        return;
                    }
                }
                Instruction::Discover(amount) => {
                    if self.start_discover(item.controller, u64::from(amount)) {
                        return;
                    }
                }
                Instruction::DiscoverScaled(amount) => {
                    let amount = u64::try_from(self.item_amount(amount, &item))
                        .capacity("discover value exhausted");
                    if self.start_discover(item.controller, amount) {
                        return;
                    }
                }
                Instruction::CounterTargetThenDiscover => {
                    if self.counter_target_then_discover(&item) {
                        return;
                    }
                }
                Instruction::CounterTargetThenMillAndCastDifferentName => {
                    if self.counter_target_then_mill_and_cast_different_name(&item) {
                        return;
                    }
                }
                Instruction::ShuffleTargetThenDiscover => {
                    if self.shuffle_target_then_discover(&item) {
                        return;
                    }
                }
                Instruction::PrepareSource => self.prepare_permanent(
                    item.source
                        .expect("instruction requires an object source")
                        .object,
                ),
                Instruction::PrepareControlledCreatures => {
                    let creatures: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.is_creature(id as CardId))
                            .then_some(self.object_ref(id as CardId))
                        })
                        .collect();
                    for creature in creatures {
                        self.prepare_permanent(creature);
                    }
                }
                Instruction::ChooseCardName { .. } | Instruction::ChooseNonbasicCardName => {
                    let kind = match instruction {
                        Instruction::ChooseCardName { nonland: false } => EntryChoiceKind::CardName,
                        Instruction::ChooseCardName { nonland: true } => {
                            EntryChoiceKind::NonlandCardName
                        }
                        _ => EntryChoiceKind::NonbasicCardName,
                    };
                    self.state.pending = Pending::CardName {
                        player: item.controller,
                        kind,
                    };
                    return;
                }
                Instruction::ExileTargetNamedCards { .. }
                | Instruction::ExileTargetNamedCardsAndReplaceHand { .. }
                | Instruction::ExileTargetNamedCardsCreateHandExileTokens(_) => {
                    let (maximum, draw_for_hand, hand_exile_token) = match instruction {
                        Instruction::ExileTargetNamedCards { maximum } => {
                            (Some(maximum), false, None)
                        }
                        Instruction::ExileTargetNamedCardsAndReplaceHand { maximum } => {
                            (Some(maximum), true, None)
                        }
                        Instruction::ExileTargetNamedCardsCreateHandExileTokens(token) => {
                            (None, false, Some(token))
                        }
                        _ => unreachable!(),
                    };
                    if self.start_named_card_search(&item, maximum, draw_for_hand, hand_exile_token)
                    {
                        return;
                    }
                }
                Instruction::CounterSpellThenSearchItsController => {
                    self.counter_then_search_spell_controller(&item);
                }
                Instruction::ExileTargetAndSearchItsController
                | Instruction::ExileGraveTargetAndRememberSameNameSearch => {
                    self.exile_then_search_same_name(
                        &item,
                        matches!(
                            instruction,
                            Instruction::ExileGraveTargetAndRememberSameNameSearch
                        ),
                    );
                }
                Instruction::ChooseLandCardName => {
                    self.state.pending = Pending::LandCardName {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::Prepare { subject } => {
                    for id in self.keyword_subjects(&item, subject) {
                        self.prepare_permanent(self.object_ref(id));
                    }
                }
                Instruction::Unprepare { subject } => {
                    // The Aura's last attached permanent can stop being a creature
                    // before this ability resolves; it is still the same object.
                    let recipients = if subject == Subject::Attached {
                        self.attached_permanent(&item).into_iter().collect()
                    } else {
                        self.keyword_subjects(&item, subject)
                    };
                    for id in recipients {
                        self.forget_prepared(self.object_ref(id));
                    }
                }
                Instruction::ExileTopInTwoPiles(size) => {
                    self.start_exiled_piles(item.controller, size);
                    return;
                }
                Instruction::PartitionLibraryPiles(maximum)
                | Instruction::PartitionRevealedLibraryPiles(maximum) => {
                    let partition = if matches!(instruction, Instruction::PartitionLibraryPiles(_))
                    {
                        linked_choices::PilePartition::Hidden
                    } else {
                        linked_choices::PilePartition::Revealed
                    };
                    if self.start_library_piles(item.controller, u128::from(maximum), partition) {
                        return;
                    }
                }
                Instruction::OpponentPartitionsHiddenLibraryPiles(maximum) => {
                    if self
                        .program_players(PlayerSet::Targeted, &item)
                        .any(|p| p == item.controller.other())
                        && self.start_library_piles(
                            item.controller,
                            u128::from(maximum),
                            linked_choices::PilePartition::HiddenByOpponent,
                        )
                    {
                        return;
                    }
                }
                Instruction::OpponentPartitionsRevealedLibraryPiles(amount) => {
                    let amount = self.item_amount(amount, &item);
                    if self.start_library_piles(
                        item.controller,
                        amount,
                        linked_choices::PilePartition::RevealedByOpponent,
                    ) {
                        return;
                    }
                }
                Instruction::PartitionTargetPlayersPermanents => {
                    if let Some(target) = self.program_players(PlayerSet::Targeted, &item).next() {
                        self.start_battlefield_piles(item.controller, target);
                        return;
                    }
                }
                Instruction::KeepSharedCreatureTypes => {
                    if self.start_keep_shared_types(&item) {
                        return;
                    }
                }
                Instruction::KeepOneOfEachPermanentType => {
                    if self.start_keep_types(item.controller.other()) {
                        return;
                    }
                }
                Instruction::RememberOwnSacrifice => self.remember_own_sacrifice(),
                Instruction::RecoverAnotherPermanent => {
                    if self.recover_another_permanent(item.controller) {
                        return;
                    }
                }
                Instruction::ReturnLinkedExileToHand
                | Instruction::ReturnLinkedExileToHandRememberCount => self.return_linked_exile(
                    &item,
                    Zone::Hand,
                    instruction == Instruction::ReturnLinkedExileToHandRememberCount,
                    None,
                ),
                Instruction::ReturnPaidExiledPermanentsTapped => {
                    self.return_paid_exiled_permanents(&item)
                }
                Instruction::DelayRememberedEntrantsLeaving { ability } => {
                    self.delay_entrants_leaving(&item, ability)
                }
                Instruction::ReturnLinkedExileToGraveyard
                | Instruction::ReturnLinkedExileToGraveyardRememberCount => self
                    .return_linked_exile(
                        &item,
                        Zone::Graveyard,
                        instruction == Instruction::ReturnLinkedExileToGraveyardRememberCount,
                        None,
                    ),
                Instruction::ReturnLinkedExileToBattlefield
                | Instruction::ReturnLinkedExileUnderControl => {
                    let controller = (instruction == Instruction::ReturnLinkedExileUnderControl)
                        .then_some(item.controller);
                    self.return_linked_exile(&item, Zone::Battlefield, false, controller);
                }
                Instruction::IfLinkedExileSharesCardType { skip } => {
                    if !self.linked_exiles_share_card_type(&item) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::ExileLibraryBottomForScryLinked => {
                    if let Some(bottom) = item.scried_to_bottom {
                        let ids = self.state.players[item.controller.index()]
                            .library
                            .iter()
                            .copied()
                            .filter(|&id| self.state.objects[id as usize].is_card())
                            .take(bottom.get() as usize)
                            .collect::<Vec<_>>();
                        self.exile_objects_linked(&item, &ids);
                    }
                }
                Instruction::ExileTargetLibraryLinked(amount) => {
                    self.exile_target_library_linked(&item, amount)
                }
                Instruction::ExileTargetsLinkedToSource
                | Instruction::ExileAllTargetsLinkedToSource => {
                    self.exile_targets_linked(&item, false);
                }
                Instruction::ExileTargetsLinkedRememberGreatestManaValue => {
                    self.exile_targets_linked_remember_greatest_mana_value(&item);
                }
                Instruction::ExileControllerLibraryTopLinked(amount)
                | Instruction::ExileControllerLibraryTopLinkedFaceDown(amount)
                | Instruction::ExileControllerLibraryTopLinkedFaceDownLook(amount) => {
                    let viewers = match instruction {
                        Instruction::ExileControllerLibraryTopLinkedFaceDown(_) => Some(0),
                        Instruction::ExileControllerLibraryTopLinkedFaceDownLook(_) => {
                            Some(1 << item.controller.index())
                        }
                        _ => None,
                    };
                    let ids = exile::top_library_cards(self, item.controller, u128::from(amount));
                    self.exile_objects_linked_with_visibility(&item, &ids, viewers);
                }
                Instruction::ExileLibraryTopLinkedFaceDownLook { player, amount } => {
                    let ids = self
                        .program_players(player, &item)
                        .flat_map(|owner| exile::top_library_cards(self, owner, u128::from(amount)))
                        .collect::<Vec<_>>();
                    self.exile_objects_linked_with_visibility(
                        &item,
                        &ids,
                        Some(1 << item.controller.index()),
                    );
                }
                Instruction::GrantLinkedExilePlay => self.grant_linked_exile_play(&item),
                Instruction::GrantExiledTargetFreeCastWithBottomReplacement => {
                    self.grant_exiled_target_free_cast_with_bottom_replacement(&item);
                }
                Instruction::ExileGraveyardCaptureMutantCopy => {
                    self.exile_targets_linked(&item, true)
                }
                Instruction::ChooseLinkedCreatureReturn
                | Instruction::ChooseLinkedCreatureReturnWithCounters(_)
                | Instruction::ChooseLinkedCreatureAbilities
                | Instruction::CopyUntilDetachedFromLinkedExile
                | Instruction::CopyLinkedExiledAsMutant => {
                    use linked_exile_effects::LinkedExileMode;
                    let mode = match instruction {
                        Instruction::ChooseLinkedCreatureReturn => {
                            LinkedExileMode::ReturnCreature { plus_one: 0 }
                        }
                        Instruction::ChooseLinkedCreatureReturnWithCounters(plus_one) => {
                            LinkedExileMode::ReturnCreature { plus_one }
                        }
                        Instruction::ChooseLinkedCreatureAbilities => {
                            LinkedExileMode::BorrowCreatureAbilities
                        }
                        Instruction::CopyUntilDetachedFromLinkedExile => {
                            LinkedExileMode::CopyWhileAttached
                        }
                        _ => LinkedExileMode::CopyMutant,
                    };
                    if self.start_linked_exile_effect(&item, mode) {
                        return;
                    }
                }
                Instruction::ReturnOtherLinkedExileToHand => self.return_other_linked_exile(&item),
                Instruction::ExileOpponentUntilNonlandLinked => {
                    self.exile_opponent_until_nonland_linked(&item)
                }
                Instruction::CastOneLinkedDuringResolution
                | Instruction::CastOneOwnedLinkedPaid(_) => {
                    let owned_paid = matches!(instruction, Instruction::CastOneOwnedLinkedPaid(_));
                    if self.start_linked_exile_cast(&item, owned_paid) {
                        return;
                    }
                }
                Instruction::ReturnGraveyardNameTapped => self.return_graveyard_name_tapped(&item),
                Instruction::ReturnOneLinkedExileToHand => {
                    if !self.linked_exile_for_item(&item).is_empty() {
                        self.state.pending = Pending::LinkedExile {
                            player: item.controller,
                        };
                        return;
                    }
                }
                Instruction::ScheduleOpponentAttackUntilNextTurn { ability } => {
                    let mut delayed = item.clone();
                    delayed.id = self.next_stack_id();
                    delayed.kind = StackKind::TriggeredAbility { ability };
                    delayed.targets.clear();
                    delayed.clear_initiating_event_references();
                    delayed.target_type_slots = None;
                    delayed.mode = None;
                    delayed.cast = None;
                    delayed.is_copy = false;
                    delayed.related_stack = None;
                    delayed.additional_triggers = 0;
                    self.state
                        .delayed_opponent_attack_until_next_turn
                        .get_or_insert_default()
                        .push(delayed);
                }
                Instruction::GrowCreaturesBlockingSource { power, toughness } => {
                    let source = item.source.expect("blocked ability has a source").object;
                    if self.object_ref(source.card) == source && self.on_battlefield(source.card) {
                        let blockers = self.live_blockers_of(source.card);
                        for id in blockers {
                            self.state.objects[id as usize].growth += Stats {
                                power: i128::from(power),
                                toughness: i128::from(toughness),
                            };
                        }
                    }
                }
                Instruction::GrowDeclaredAttackers {
                    power,
                    toughness,
                    keywords,
                } => {
                    let ids: Vec<_> = item
                        .reflexive_subject
                        .as_ref()
                        .into_iter()
                        .flat_map(|subject| {
                            std::iter::once(subject.object)
                                .chain(subject.additional_objects.iter().copied())
                        })
                        .filter(|reference| {
                            self.on_battlefield(reference.card)
                                && self.object_ref(reference.card) == *reference
                        })
                        .map(|reference| reference.card)
                        .collect();
                    for &id in &ids {
                        self.state.objects[id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                    }
                    self.grant_keyword_effects(
                        &ids,
                        item.source.expect("object-backed packet").object,
                        keywords,
                    );
                }
                Instruction::WeakenDeclaredAttacker(power) => {
                    if let Some(subject) = &item.reflexive_subject
                        && self.on_battlefield(subject.object.card)
                        && self.object_ref(subject.object.card) == subject.object
                    {
                        self.state.objects[subject.object.card as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: 0,
                        };
                    }
                }
                Instruction::ExileOpponentLibrariesExceptBottom => {
                    let library = &self.state.players[item.controller.other().index()].library;
                    let ids = library.iter().skip(1).copied().collect::<Vec<_>>();
                    let before = self.death_trigger_sources();
                    let events = self.move_objects_raw(&ids, Zone::Exile);
                    self.finish_zone_events(&events, &before);
                }
                Instruction::DelayTargetEvent { event, ability } => {
                    self.delay_target_event(&item, event, ability);
                }
                Instruction::Meld(pair) => {
                    if self.begin_meld(&item, pair, None) {
                        return;
                    }
                }
                Instruction::MeldIfOwned(pair, condition) => {
                    if self.begin_meld(&item, pair, Some(condition)) {
                        return;
                    }
                }
                Instruction::ScheduleTurnTrigger {
                    event,
                    ability,
                    once,
                } => {
                    let expiry = matches!(
                        event,
                        TurnCallbackEvent::AnyCreatureBlocks
                            | TurnCallbackEvent::NontokenAttackDeclaration
                            | TurnCallbackEvent::AnyCreatureAttacks
                            | TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(_)
                            | TurnCallbackEvent::OpponentCreatureDealtDamage
                            | TurnCallbackEvent::SpellCastManaValueAtLeast(_)
                    )
                    .then_some(TurnCallbackExpiry::EndOfTurn(self.state.turn));
                    self.schedule_turn_callback(&item, event, ability, once, expiry);
                }
                Instruction::ScheduleCastTriggerUntilEndOfNextTurn { ability } => {
                    self.schedule_turn_callback(
                        &item,
                        TurnCallbackEvent::SpellCast,
                        ability,
                        false,
                        Some(TurnCallbackExpiry::EndOfNextTurn),
                    );
                }
                Instruction::ScheduleNamedCombatDamageTrigger { ability } => {
                    if let Some(name) = resolution.chosen_card_name {
                        self.schedule_turn_callback(
                            &item,
                            TurnCallbackEvent::NamedCreatureCombatDamagePlayer(name),
                            ability,
                            false,
                            None,
                        );
                    }
                }
                Instruction::ScheduleTargetPlayerCombatDamageTrigger { ability } => {
                    if let Some(player) = self.program_players(PlayerSet::Targeted, &item).next() {
                        self.schedule_turn_callback(
                            &item,
                            TurnCallbackEvent::ControlledCreatureCombatDamagePlayer(player),
                            ability,
                            false,
                            None,
                        );
                    }
                }
                Instruction::AttackWithoutDefenderThisTurn => {
                    if let Some(source) = item.source {
                        self.allow_attack_without_defender(source.object);
                    }
                }
                Instruction::TargetsAttackWithoutDefenderThisTurn => {
                    for recipient in self.keyword_subjects(&item, Subject::Targets) {
                        self.allow_attack_without_defender(self.object_ref(recipient));
                    }
                }
                Instruction::TargetsAssignCombatDamageByToughness => {
                    let targets = self.keyword_subjects(&item, Subject::Targets);
                    self.use_toughness_for_combat_assignment(&targets, item.target_source());
                }
                Instruction::CombatAndMainAfterCurrentMain(count) => {
                    self.add_combat_main_pairs(count)
                }
                Instruction::ScheduleAttackTriggerWithTargetThisTurn { ability } => {
                    if let Some(target) = item.targets.iter().find_map(|bound| bound.object) {
                        self.schedule_turn_callback_referencing(
                            &item,
                            TurnCallbackEvent::Attack,
                            ability,
                            false,
                            None,
                            Some(target),
                        );
                    }
                }
                Instruction::ScheduleAttackTriggerThisTurn { ability }
                | Instruction::DelayCreatureAttacksAlone { ability } => {
                    let mut delayed = item.clone();
                    delayed.id = self.next_stack_id();
                    delayed.kind = StackKind::TriggeredAbility { ability };
                    delayed.targets.clear();
                    delayed.clear_initiating_event_references();
                    delayed.target_type_slots = None;
                    delayed.mode = None;
                    delayed.cast = None;
                    delayed.is_copy = false;
                    delayed.related_stack = None;
                    delayed.additional_triggers = 0;
                    self.state
                        .delayed_attack_this_turn
                        .get_or_insert_default()
                        .push(delayed);
                }
                Instruction::ScheduleSacrificedArtifactCopy { ability } => {
                    let mut delayed = item.clone();
                    delayed.id = self.next_stack_id();
                    delayed.kind = StackKind::TriggeredAbility { ability };
                    delayed.targets.clear();
                    delayed.target_type_slots = None;
                    self.state
                        .delayed_artifact_copies
                        .get_or_insert_default()
                        .push(delayed);
                }
                Instruction::GrantEmbalmTargets => self.grant_embalm_targets(&item),
                Instruction::CreateEmbalmedSourceCopy => self.create_embalmed_source_copy(&item),
                Instruction::CopySourceFromLinkedExile { base } => {
                    self.copy_source_from_linked_exile(&item, base)
                }
                Instruction::CopySourceFromGraveyardRetainingActivation {
                    blueprint_group,
                    keywords,
                } => self.copy_source_from_graveyard_retaining_activation(
                    &item,
                    blueprint_group,
                    keywords,
                ),
                Instruction::CopyEnteringOnSourceUntilEndKeepingName => {
                    self.copy_entering_on_source_until_end_keeping_name(&item);
                }
                Instruction::RevealTopCopyCreatureOnSourceUntilEnd(keywords) => {
                    self.reveal_top_copy_creature_on_source_until_end(&item, keywords);
                }
                Instruction::CopyEnteringPermanentThenAnimate(spec) => {
                    self.copy_entering_then_animate(&item, spec);
                }
                Instruction::CopyEnteringWithEquipDiscount(generic) => {
                    self.copy_entering_with_equip_discount(&item, generic);
                }
                Instruction::CreateCapturedArtifactCopy | Instruction::CreateCapturedCopy => {
                    if let Some(recipe) = item.captured_artifact_copy.as_deref() {
                        self.stage_copy_creation(item.controller, *recipe, 1);
                    }
                }
                Instruction::CopyNextSpell { ability }
                | Instruction::CopyNextInstantSorcery { ability }
                | Instruction::CopyNextExhaustAbility { ability }
                | Instruction::CopySpellsThisTurn { ability }
                | Instruction::DelayNextCreatureSpell { ability } => {
                    self.register_delayed_stack_trigger(&item, ability)
                }
                Instruction::ExileTargetsCopyFreeWithBudget { mana_value } => {
                    if self.exile_targets_copy_free_with_budget(&item, mana_value) {
                        return;
                    }
                }
                Instruction::CopyPaidExiledCardsFree { maximum_casts } => {
                    if self.copy_paid_exiled_cards_free(&item, maximum_casts) {
                        return;
                    }
                }
                Instruction::CopyPreparedCastSpell => {
                    if self.copy_captured_prepared_spell(&item) {
                        return;
                    }
                }
                Instruction::SuspendCapturedSpell { time } => {
                    self.suspend_captured_spell(&item, time)
                }
                Instruction::MayExileHandCardWithCountdown {
                    kinds,
                    counter,
                    amount,
                    generic_reduction,
                } => {
                    self.start_exile_hand_countdown(
                        &item,
                        kinds,
                        counter,
                        amount,
                        generic_reduction,
                    );
                    return;
                }
                Instruction::ResolveExileCounterTick => self.resolve_exile_counter_tick(&item),
                Instruction::ExileSourceWithLandfallReturn(counter) => {
                    self.exile_source_with_landfall_return(&item, counter);
                }
                Instruction::OfferExileLandfallCounter => {
                    if self.offer_exile_landfall_counter(&item) {
                        return;
                    }
                }
                Instruction::ApplyExileLandfallCounter { return_source } => {
                    self.apply_exile_landfall_counter(&item, return_source);
                }
                Instruction::ResolveExileCounterCast => {
                    if self.resolve_exile_counter_cast(&item) {
                        return;
                    }
                }
                Instruction::ResolveSuspendTick => self.resolve_suspend_tick(&item),
                Instruction::GrantCastRebound => self.grant_cast_rebound(&item),
                Instruction::GrantCastPlotOnResolution => self.grant_cast_plot_on_resolution(&item),
                Instruction::ExileTargetSpellPlotted => self.exile_target_spell_plotted(&item),
                Instruction::MayTargetSpellControllerExile => {
                    self.offer_target_spell_controller_exile(&item);
                    if matches!(self.state.pending, Pending::EffectOptional { .. }) {
                        return;
                    }
                }
                Instruction::ResolveReboundCast => {
                    if self.resolve_rebound_cast(&item) {
                        return;
                    }
                }
                Instruction::ResolveSuspendCast => {
                    if self.resolve_suspend_cast(&item) {
                        return;
                    }
                }
                Instruction::CopyCapturedSpell { retarget, .. } => {
                    if self.copy_captured_spell_with_targets(&item, retarget) {
                        return;
                    }
                }
                Instruction::CopyCapturedSpellModified {
                    retarget,
                    modification,
                } => {
                    if self.copy_captured_spell_modified(&item, retarget, modification) {
                        return;
                    }
                }
                Instruction::CopyCasualtySpell => {
                    let modification = item.x.map_or(CapturedSpellModification::None, |x| {
                        CapturedSpellModification::NonlegendaryWithStartingLoyalty(u64::from(x))
                    });
                    if self.copy_captured_spell_modified(&item, true, modification) {
                        return;
                    }
                }
                Instruction::CopyCastSpell { .. }
                | Instruction::CopyCastSpellChosenX
                | Instruction::CopyCastSpellForRangedSacrifices
                | Instruction::CopyStormSpell => {
                    if self.copy_captured_spell(&item) {
                        return;
                    }
                }
                Instruction::CopyCastSpellForOtherInstantsSorceriesThisTurn => {
                    if self.copy_for_other_instants_sorceries(&item) {
                        return;
                    }
                }
                Instruction::MayCopyCastSpellTargetingSource => {
                    if self.cast_spell_copy_to_source_available(&item) {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to: self.state.resolving.as_ref().unwrap().pc,
                        };
                        return;
                    }
                }
                Instruction::CopyOneOtherControlledCastTarget => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::CopyOtherControlledCastTarget,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::CreateCopyOfCastTarget(exceptions) => {
                    self.create_event_permanent_copy(&item, exceptions);
                }
                Instruction::MayCopyCastSpellWithKeywords(_) => {
                    if item
                        .copy_event
                        .as_ref()
                        .is_some_and(|event| event.amount > 0)
                    {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to: self.state.resolving.as_ref().unwrap().pc,
                        };
                        return;
                    }
                }
                Instruction::ChangeCastSpellTargets => {
                    if self.change_cast_spell_targets(&item) {
                        return;
                    }
                }
                Instruction::CopyRelatedTriggeredAbility => {
                    if self.copy_related_triggered_ability(&item) {
                        return;
                    }
                }
                Instruction::ChangeSingleStackTarget => {
                    if self.change_single_stack_target(&item) {
                        return;
                    }
                }
                Instruction::IfThisAbilityResolutionNumber { number, skip } => {
                    if self.ability_resolution_number(&item) != number {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfActivationOrdinalAtLeast { minimum, skip } => {
                    if self
                        .activation_ordinal(&item)
                        .is_none_or(|ordinal| ordinal < minimum)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::GiveGift => self.give_gift(&item),
                Instruction::ReturnSpellToHand => self.return_targeted_spells_to_hand(&item),
                Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn => {
                    if let Some(name) = resolution.chosen_card_name {
                        self.prohibit_opponents_casting_name(item.controller, name);
                    }
                }
                Instruction::ProhibitOpponentCastEventManaValueUntilNextTurn => {
                    if let Some(event) = &item.cast_event {
                        self.prohibit_opponent_cast_value(item.controller, event.mana_value);
                    }
                }
                Instruction::ProhibitCastingThisTurn => self.state.casting_prohibited = true,
                Instruction::ProhibitPlayersCastingThisTurn(players)
                | Instruction::ProhibitPlaneswalkerLoyaltyThisTurn(players) => {
                    for player in self.program_players(players, &item).collect::<Vec<_>>() {
                        if matches!(instruction, Instruction::ProhibitPlayersCastingThisTurn(_)) {
                            self.state.player_casting_prohibited[player.index()] = true;
                        } else {
                            self.state.players[player.index()].planeswalker_loyalty_prohibited =
                                true;
                        }
                    }
                }
                Instruction::ProhibitNoncreatureCastingThisTurn => {
                    self.state.noncreature_casting_prohibited = true;
                }
                Instruction::ProhibitControllerCastingThisTurn => {
                    self.state.player_casting_prohibited[item.controller.index()] = true;
                }
                Instruction::HarnessSource => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        let rows = &mut self
                            .state
                            .roles
                            .get_or_insert_with(Default::default)
                            .harnessed;
                        if !rows.contains(
                            &item
                                .source
                                .expect("instruction requires an object source")
                                .object,
                        ) {
                            rows.push(
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                            );
                        }
                    }
                }
                Instruction::PlayerHexproofThisTurn => {
                    self.state.players[item.controller.index()].hexproof_until_end_turn = true;
                }
                Instruction::GrantPermanentsThisTurn(keywords)
                | Instruction::GrantControlledTransformedPermanentsThisTurn(keywords) => {
                    let transformed = matches!(
                        instruction,
                        Instruction::GrantControlledTransformedPermanentsThisTurn(_)
                    );
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            let id = id as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && (!transformed
                                    || ability_world::CharacteristicWorld::is_transformed(
                                        self, id,
                                    )))
                            .then_some(id)
                        })
                        .collect();
                    self.grant_keyword_effects(
                        &ids,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        keywords,
                    );
                }
                Instruction::GrantControlledCreaturesThisTurn(keywords) => {
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.current_kinds(id as CardId) & 1 != 0)
                                .then_some(id as CardId)
                        })
                        .collect();
                    self.grant_keyword_effects(
                        &ids,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        keywords,
                    );
                }
                Instruction::DamageTargetAndController {
                    damage,
                    controller_damage,
                } => {
                    let source = self.program_damage_source(&item);
                    let mut events: Vec<_> = item
                        .targets
                        .iter()
                        .filter(|&&bound| self.same_target_object(bound))
                        .map(|bound| DamageEvent {
                            preventable: true,
                            source,
                            target: bound.target,
                            amount: i128::from(damage),
                            combat: false,
                        })
                        .collect();
                    events.push(DamageEvent {
                        preventable: true,
                        source,
                        target: Target::Player(item.controller),
                        amount: i128::from(controller_damage),
                        combat: false,
                    });
                    self.apply_damage_batch(&events);
                }
                Instruction::DamageWithController {
                    damage,
                    controller_damage,
                } => self.damage_with_target_controller(
                    &item,
                    i128::from(damage),
                    i128::from(controller_damage),
                ),
                Instruction::DamageWithControllerScaled {
                    damage,
                    controller_damage,
                } => {
                    let amount = i128::try_from(self.item_amount(controller_damage, &item))
                        .capacity("damage amount exhausted");
                    self.damage_with_target_controller(&item, i128::from(damage), amount);
                }
                Instruction::IfGift { promised, skip } => {
                    if item.gift_context().is_some() != promised {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfAnotherInstantSorceryCast { skip } => {
                    let own_cast = !item.is_copy
                        && item.cast.is_some_and(|cast| cast.caster == item.controller);
                    if self.state.players[item.controller.index()].instant_sorcery_cast_this_turn
                        <= u64::from(own_cast)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::DrawChosenCreatureToxic => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::DrawChosenCreatureToxic,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::IfAnotherSpellCast { skip } => {
                    if self.item_amount(AmountValue::OtherSpellsCastThisTurn, &item) == 0 {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfManaSpent {
                    minimum,
                    maximum,
                    skip,
                } => {
                    let amount = self
                        .item_cast_payment(&item)
                        .into_iter()
                        .map(u64::from)
                        .sum::<u64>();
                    if !minimum.is_none_or(|v| amount >= v) || !maximum.is_none_or(|v| amount <= v)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfActivationManaSpent { condition, skip } => {
                    if !matches!(item.kind, StackKind::ActivatedAbility { .. })
                        || !item.activation_mana_payment.satisfies(condition)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::FightSource => self.source_fight(&item),
                Instruction::FightAttached => self.attached_fight(&item),
                Instruction::IfTargetPlayerLife { life, skip } => {
                    let holds = item.targets.iter().any(|bound| {
                        matches!(bound.target, Target::Player(player)
                            if self.state.players[player.index()].life == life)
                    });
                    if !holds {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::CounterOpponentsCounted => {
                    self.counter_opponents_counted(item.controller, &[])
                }
                Instruction::CounterOpponentsUnlessPayEach(generic) => {
                    if self.start_stack_payment(item.controller.other(), generic) {
                        return;
                    }
                }
                Instruction::CounterAndDrawForController { amount } => {
                    for bound in &item.targets {
                        if let Some((id, controller)) = self
                            .bound_stack_item(bound)
                            .map(|victim| (victim.id, victim.controller))
                        {
                            self.counter_stack_item(id, false);
                            self.draw_many(controller, u128::from(amount));
                        }
                    }
                }
                Instruction::DrawChosenCreatureType => {
                    let typ = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .chosen_creature_type
                        .expect("preceding creature-type choice");
                    let count = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.has_subtype(*id as CardId, typ.name())
                        })
                        .count();
                    self.draw_many(item.controller, count as u128);
                }
                Instruction::CounterAndCreateForController { token, amount } => {
                    for bound in &item.targets {
                        if let Some((id, controller)) =
                            self.bound_stack_item(bound).map(|v| (v.id, v.controller))
                        {
                            self.counter_stack_item(id, false);
                            self.create_tokens(controller, token, u128::from(amount), false);
                        }
                    }
                }
                Instruction::CounterAndDelayManaIfSubtype { subtype, ability } => {
                    for bound in &item.targets {
                        let Some((id, event)) = self
                            .bound_stack_item(bound)
                            .map(|victim| (victim.id, victim.actual_cast_event()))
                        else {
                            continue;
                        };
                        // The payment belongs to the legal target even when countering is prohibited.
                        self.counter_stack_item(id, false);
                        if self.state.objects.iter().enumerate().any(|(id, o)| {
                            o.zone == Zone::Battlefield
                                && o.controller == item.controller
                                && self.has_subtype(id as CardId, subtype)
                        }) {
                            let mut delayed = item.clone();
                            delayed.id = self.next_stack_id();
                            delayed.kind = StackKind::TriggeredAbility { ability };
                            delayed.targets.clear();
                            delayed.clear_initiating_event_references();
                            delayed.target_type_slots = None;
                            delayed.mode = None;
                            delayed.cast = None;
                            delayed.is_copy = false;
                            delayed.cast_event = event.map(Box::new);
                            delayed.related_stack = None;
                            self.state
                                .delayed_main_mana
                                .get_or_insert_default()
                                .push(delayed);
                        }
                    }
                }
                Instruction::IfTargetSpellManaValueAtMost { maximum, skip } => {
                    let qualifies = item.targets.iter().any(|bound| {
                        self.bound_stack_item(bound).is_some_and(|spell| {
                            spell.kind == StackKind::Spell && spell.mana_value() <= maximum
                        })
                    });
                    if !qualifies {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::CounterThenDrawIfDiscounted => {
                    for bound in &item.targets {
                        if let Some(victim) = self.bound_stack_item(bound) {
                            let draw =
                                victim.cast.map_or(0, CastInfo::mana_spent) < victim.mana_value();
                            let id = victim.id;
                            self.counter_stack_item(id, false);
                            if draw {
                                self.draw_many(item.controller, 1);
                            }
                        }
                    }
                }
                Instruction::Mobilize { token, amount } => {
                    let count = self.amount_value(
                        amount,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        item.controller,
                    );
                    if self.start_mobilize(token, count, &item) {
                        return;
                    }
                }
                Instruction::SacrificeDelayedTokens => self.sacrifice_delayed_tokens(&item),
                Instruction::SacrificeTargetsAtNextEndStep => {
                    let mut recipients = Vec::new();
                    for object in item.targets.iter().filter_map(|bound| bound.object) {
                        if self.on_battlefield(object.card)
                            && self.object_ref(object.card) == object
                            && !recipients.contains(&object)
                        {
                            recipients.push(object);
                        }
                    }
                    self.register_delayed_sacrifice(&item, recipients);
                }
                Instruction::SacrificeSourceAtEndCombat => {
                    if let Some(source) = item.source {
                        self.register_delayed_token_cleanup(
                            &item,
                            vec![source.object],
                            temporary_tokens::TokenCleanup::EndCombatSacrifice,
                        );
                    }
                }
                Instruction::ExileWarpedPermanent => self.exile_warped_permanent(&item),
                Instruction::ResolveSiegeDefeat => {
                    if self.resolve_siege_defeat(&item) {
                        return;
                    }
                }
                Instruction::Crew { .. } => self.resolve_crew(&item),
                Instruction::BecomeSaddled { .. } => self.resolve_saddle(&item),
                Instruction::MarkSaddled(subject) => self.mark_saddled_subject(&item, subject),
                Instruction::ChooseSaddleRiders(effect) => {
                    if self.start_saddle_rider_choice(&item, effect) {
                        return;
                    }
                }
                Instruction::AdditionalLandPlays(_) | Instruction::AdditionalLandPlaysScaled(_) => {
                    let amount = match instruction {
                        Instruction::AdditionalLandPlays(amount) => amount,
                        Instruction::AdditionalLandPlaysScaled(value) => {
                            u64::try_from(self.item_amount(value, &item))
                                .capacity("land allowance exhausted")
                        }
                        _ => unreachable!(),
                    };
                    let player = &mut self.state.players[item.controller.index()];
                    player.extra_land_plays_granted = player
                        .extra_land_plays_granted
                        .checked_add(amount)
                        .capacity("land allowance exhausted");
                    player.extra_land_plays_remaining = player
                        .extra_land_plays_remaining
                        .checked_add(amount)
                        .capacity("land allowance exhausted");
                }
                Instruction::ControlledLandsEnterTappedUntilCleanup => {
                    let source = item.source.expect("entry replacement source").object;
                    self.state
                        .roles
                        .get_or_insert_default()
                        .land_entry_tap_sources
                        .get_or_insert_default()
                        .push((item.controller, source));
                }
                Instruction::SacrificeAndCount { filter, amount } => {
                    if self.start_scaled_sacrifice(
                        &item,
                        PlayerSet::Controller,
                        filter,
                        amount,
                        true,
                    ) {
                        return;
                    }
                }
                Instruction::TopLibrary | Instruction::BottomLibrary => {
                    for bound in &item.targets {
                        if self.valid_library_target(&item, *bound) {
                            self.move_target_to_library(
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                bound.object.unwrap(),
                                if instruction == Instruction::TopLibrary {
                                    LibraryDestination::Top
                                } else {
                                    LibraryDestination::Bottom
                                },
                            );
                        }
                    }
                }
                Instruction::PreventNextChosenSourceDamage { ability } => {
                    self.choose_source_prevention(ability);
                    return;
                }
                Instruction::PreventNextTargetCombatDamageToPlayersForTokens(token) => {
                    self.shield_target_combat_damage_for_tokens(&item, token);
                }
                Instruction::CopyEntryBatchCreature => {
                    if !self.entry_batch_copy_options().is_empty() {
                        self.state.pending = Pending::EntryBatchCopy {
                            player: item.controller,
                        };
                        return;
                    }
                }
                Instruction::CreateTappedCopiesOfEntryBatch => {
                    let recipes = self
                        .entry_batch_copy_options()
                        .into_iter()
                        .map(|row| row.recipe)
                        .collect();
                    self.stage_copy_recipes(item.controller, recipes, 1, true);
                }
                Instruction::CopyControlledNonlandsFromTarget => {
                    self.copy_target_to_controlled_cohort(
                        &item,
                        temporary_copy::ControlledCopyCohort::Nonlands,
                    );
                }
                Instruction::CopyTargetToOtherControlledCreatures
                | Instruction::CopyTargetToOtherControlledCreaturesNonlegendary => {
                    let nonlegendary = matches!(
                        instruction,
                        Instruction::CopyTargetToOtherControlledCreaturesNonlegendary
                    );
                    self.copy_target_to_controlled_cohort(
                        &item,
                        temporary_copy::ControlledCopyCohort::OtherCreatures { nonlegendary },
                    );
                }
                Instruction::CopyControlledEquipmentTokensFromTargetUntilEndOfTurn => {
                    self.copy_controlled_equipment_tokens_from_target(&item);
                }
                Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
                    player_group,
                    cards_group,
                } => {
                    self.shuffle_graveyard_targets_into_player_library(
                        &item,
                        player_group,
                        cards_group,
                    );
                }
                Instruction::ShuffleGraveyardTargetsIntoControllerLibrary { cards_group } => {
                    self.shuffle_graveyard_targets_into_library(
                        &item,
                        item.controller,
                        cards_group,
                    );
                }
                Instruction::ShuffleGraveyardTargetsIntoOwnersLibraries { cards_group } => {
                    self.shuffle_graveyard_targets_into_owners_libraries(&item, cards_group);
                }
                Instruction::ShuffleGraveyardIntoLibraryCount { excluded_kinds } => {
                    self.shuffle_graveyard_into_library_count(item.controller, excluded_kinds);
                }
                Instruction::ShuffleControlledNonlandsIntoOwnersLibraries(players) => {
                    let players = self.program_players(players, &item).collect::<Vec<_>>();
                    let query = self.characteristic_query();
                    let ids = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            (object.zone == Zone::Battlefield
                                && players.contains(&object.controller)
                                && ability_world::CharacteristicWorld::kinds(&query, id) & 2 == 0)
                                .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    self.shuffle_into_owners_libraries(&ids);
                }
                Instruction::ExchangeHandAndLibrary => {
                    self.exchange_hand_with(item.controller, Zone::Library)
                }
                Instruction::ExchangeHandAndGraveyard => {
                    self.exchange_hand_with(item.controller, Zone::Graveyard)
                }
                Instruction::ShuffleYourLibrary => {
                    self.shuffle_library_cards(item.controller);
                }
                Instruction::ShuffleGraveyardIntoLibrary => {
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| {
                            o.zone == Zone::Graveyard && o.owner == item.controller && o.is_card()
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    for id in ids {
                        self.move_object(id, Zone::Library);
                    }
                    self.shuffle_library_cards(item.controller);
                }
                Instruction::DoubleTargetPowerTimes(count) => {
                    let times = self.item_amount(count, &item);
                    for id in self.keyword_subjects(&item, Subject::Targets) {
                        if !self.is_creature(id) {
                            continue;
                        }
                        for _ in 0..times {
                            let power = self.stats(id).power;
                            if power == 0 {
                                break;
                            }
                            let growth = &mut self.state.objects[id as usize].growth;
                            growth.power = growth
                                .power
                                .checked_add(power)
                                .capacity("power representation exhausted");
                        }
                    }
                }
                Instruction::DoubleTargetPower
                | Instruction::DoubleSourcePower
                | Instruction::DoublePowerAndToughness(_) => {
                    let subject = match instruction {
                        Instruction::DoublePowerAndToughness(subject) => subject,
                        Instruction::DoubleSourcePower => Subject::Source,
                        _ => Subject::Targets,
                    };
                    let affected: Vec<_> = self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .filter(|&id| self.is_creature(id))
                        .map(|id| {
                            let mut bonus = self.stats(id);
                            if !matches!(instruction, Instruction::DoublePowerAndToughness(_)) {
                                bonus.toughness = 0;
                            }
                            (id, bonus)
                        })
                        .collect();
                    for (id, bonus) in affected {
                        self.state.objects[id as usize].growth += bonus;
                    }
                }
                Instruction::DrawAndProtectCounterCreatures => {
                    // Freeze exact recipients before drawing, then grant to those incarnations.
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, o)| {
                            o.zone == Zone::Battlefield
                                && o.controller == item.controller
                                && o.counters.plus_one > 0
                                && self.is_creature(*id as CardId)
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    self.draw_many(item.controller, ids.len() as u128);
                    if !self.defer_draw_protection(
                        ids.clone(),
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                    ) {
                        self.grant_keyword_effects(
                            &ids,
                            item.source
                                .expect("instruction requires an object source")
                                .object,
                            Keywords::INDESTRUCTIBLE,
                        );
                    }
                }
                Instruction::ShuffleTargetIntoLibrary => self.shuffle_target_into_library(&item),
                Instruction::ShuffleSourceAndTargetIntoLibraries => {
                    self.shuffle_source_and_target_into_libraries(&item)
                }
                Instruction::MultiplyTargetStats { factor } => {
                    self.multiply_target_stats(&item, factor)
                }
                Instruction::OwnerLibrary => {
                    if self.start_target_library(&item, false) {
                        return;
                    }
                }
                Instruction::OwnerLibraryTopOrBottomDamage(amount) => {
                    if self.start_target_library_damage(&item, amount) {
                        return;
                    }
                }
                Instruction::OwnerLibrarySecondFromTop => {
                    if self.start_target_library(&item, true) {
                        return;
                    }
                }
                Instruction::OwnerLibraryNthFromTop(n) => self.put_targets_nth_from_top(&item, n),
                Instruction::PutSourceThirdFromTop => self.put_source_at_library_position(
                    &item,
                    Zone::Battlefield,
                    LibraryDestination::NthFromTop(3),
                ),
                Instruction::PutGraveyardSourceNthFromTop(n) => self
                    .put_source_at_library_position(
                        &item,
                        Zone::Graveyard,
                        LibraryDestination::NthFromTop(n),
                    ),
                Instruction::PutGraveyardSourceSecondFromTop => self
                    .put_source_at_library_position(
                        &item,
                        Zone::Graveyard,
                        LibraryDestination::SecondFromTop,
                    ),
                Instruction::PutSourceOnLibraryBottom => self.put_source_on_library_bottom(&item),
                Instruction::TakeCreaturesUntilEndTurn => self.take_creatures(&item),
                Instruction::ChooseManaValueParityDestroyOthers
                | Instruction::ChooseManaValueParityDestroyCreatures
                | Instruction::ChooseManaValueParityExileCreatures => {
                    self.state.pending = Pending::ManaValueParity {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::Forage { skip } => {
                    self.start_resolution_forage(skip);
                    return;
                }
                Instruction::CreateTokensReflexiveWithSubjects {
                    token,
                    amount,
                    ability,
                } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::ReflexiveCreated {
                            item: Box::new(item.clone()),
                            ability,
                        },
                    );
                }
                Instruction::AttachReflexiveSubjects => {
                    if self.attach_reflexive_subjects(&item) {
                        return;
                    }
                }
                Instruction::GrantEquippedAttackers(keywords) => {
                    let recipients: Vec<_> = self
                        .state
                        .attackers
                        .iter()
                        .filter_map(|a| {
                            let id = a.card;
                            (self.on_battlefield(id)
                                && self.is_creature(id)
                                && self
                                    .source_equipment_count(self.object_ref(id))
                                    .unwrap_or(0)
                                    > 0)
                            .then_some(id)
                        })
                        .collect();
                    self.grant_keyword_effects(
                        &recipients,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        keywords,
                    );
                }
                Instruction::GrantControlledEquippedCreatures(keywords) => {
                    use ability_world::CharacteristicWorld;
                    let creatures = self.player_creature_recipients(PlayerSet::Controller, &item);
                    let recipients: Vec<_> = creatures
                        .into_iter()
                        .filter(|&id| self.equipped(id))
                        .collect();
                    if let Some(source) = item.source {
                        self.grant_keyword_effects(&recipients, source.object, keywords);
                    }
                }
                Instruction::CreateTokensReflexive {
                    token,
                    amount,
                    ability,
                } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::Reflexive {
                            item: Box::new(item.clone()),
                            ability,
                        },
                    );
                }
                Instruction::SacrificeSourceIfAttachedCounters { minimum } => {
                    if self.attached_subject(&item).is_some_and(|id| {
                        self.state.objects[id as usize].counters.plus_one >= minimum
                    }) && self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .controller
                            == item.controller
                    {
                        self.sacrifice_batch(&[(
                            item.controller,
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                        )]);
                    }
                }
                Instruction::Train => self.train(&item),
                Instruction::PutSourceCounterReflexive {
                    kind,
                    amount,
                    ability,
                } => {
                    self.put_source_counter_reflexive(&item, kind, amount, ability);
                }
                Instruction::ReturnTargetAttackingWithCounter(counter) => {
                    if self.start_target_attacking_return(&item, counter) {
                        return;
                    }
                }
                Instruction::MayTapSourceReflexive { .. }
                | Instruction::MaySacrificeSourceReflexive { .. } => {
                    let skip_to = resolution.pc;
                    let can_pay =
                        if matches!(instruction, Instruction::MayTapSourceReflexive { .. }) {
                            self.exact_source_can_tap(&item)
                        } else {
                            self.exact_source_can_sacrifice(&item)
                        };
                    if can_pay {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                }
                Instruction::Reflexive { ability } => {
                    self.queue_reflexive_objects(&item, ability, item.reflexive_action_objects());
                }
                Instruction::ReflexiveForChosenGraveyardExile { ability } => {
                    let exiled = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .remembered_objects
                        .as_ref()
                        .and_then(|objects| objects.first())
                        .copied();
                    if let Some(exiled) = exiled.filter(|object| {
                        self.object_ref(object.card) == *object
                            && self.state.objects[object.card as usize].zone == Zone::Exile
                    }) {
                        let value = u32::try_from(self.object_mana_value(exiled.card))
                            .capacity("exiled card mana value exhausted");
                        let program =
                            item.trigger_definition().triggers()[usize::from(ability)].program;
                        let types = program
                            .iter()
                            .any(|op| {
                                matches!(
                                    op,
                                    Instruction::PutCountersOnOtherCreaturesSharingExiledType { .. }
                                )
                            })
                            .then(|| self.damage_facts(exiled.card));
                        let queued_at = self.state.pending_triggers.len();
                        self.queue_reflexive_objects(&item, ability, [exiled]);
                        if let Some(trigger) = self.state.pending_triggers.get_mut(queued_at) {
                            trigger.reflexive_target_limit = Some(value);
                            if let Some(facts) = types {
                                trigger.set_event_object(EventObjectView {
                                    object: exiled,
                                    facts: EventObjectFacts::Identity,
                                    semantic_objects: None,
                                    conniver_creature: None,
                                    subtype_lki: Some(facts),
                                });
                            }
                        }
                    }
                }
                Instruction::ReflexiveForEntering { ability } => {
                    let queued_at = self.state.pending_triggers.len();
                    self.queue_reflexive(&item, ability, None);
                    if let Some(trigger) = self.state.pending_triggers.get_mut(queued_at) {
                        trigger.entering_object = item.entering_object;
                    }
                }
                Instruction::ReflexiveWithTargetLimit { ability, limit } => {
                    let limit = u32::try_from(self.item_amount(limit, &item))
                        .capacity("reflexive target limit exhausted");
                    let queued_at = self.state.pending_triggers.len();
                    self.queue_reflexive_objects(&item, ability, item.reflexive_action_objects());
                    if let Some(trigger) = self.state.pending_triggers.get_mut(queued_at) {
                        trigger.reflexive_target_limit = Some(limit);
                    }
                }
                Instruction::ReflexiveForExcessDamage { ability } => {
                    if self.take_tracked_excess_damage() != 0 {
                        self.queue_reflexive(&item, ability, None);
                    }
                }
                Instruction::ReflexiveSacrificedPower { ability }
                | Instruction::ReflexiveSacrificedPowerWithSubtypeBonus { ability, .. } => {
                    if item.sacrificed_power.is_some() {
                        self.queue_reflexive_objects(
                            &item,
                            ability,
                            item.reflexive_action_objects(),
                        );
                    }
                }
                Instruction::Modal(_)
                | Instruction::ModalOnce(_)
                | Instruction::ModalOncePerTurn(_)
                | Instruction::ModalUpToX { .. }
                | Instruction::ModalUpToStat { .. } => {
                    unreachable!("unselected modal ability executed")
                }
                Instruction::DestroyOthersIfSourcePowerTwenty => {
                    let power = self.item_amount(AmountValue::SourcePower, &item);
                    if power == 20 {
                        let ids: Vec<_> = (0..self.state.objects.len())
                            .map(|id| id as CardId)
                            .filter(|&id| {
                                self.on_battlefield(id)
                                    && self.is_creature(id)
                                    && self.object_ref(id)
                                        != item
                                            .source
                                            .expect("instruction requires an object source")
                                            .object
                                    && !self.keywords(id).contains(Keywords::INDESTRUCTIBLE)
                            })
                            .collect();
                        let (events, sources) = self.destroy_ids_batch(ids);
                        self.finish_zone_events(&events, &sources);
                    }
                }
                Instruction::Explore(subject) => self.start_explore(&item, subject, 1),
                Instruction::ExploreRepeated { subject, amount } => {
                    let amount = self.item_amount(amount, &item);
                    self.start_explore(&item, subject, amount);
                }
                Instruction::ReturnTargetAndGainToughness => {
                    self.return_target_and_gain_toughness(&item)
                }
                Instruction::ReturnToBattlefieldThenExplore(amount) => {
                    let amount = self.item_amount(amount, &item);
                    self.return_target_then_explore(&item, amount);
                }
                Instruction::ChooseRoomDoor {
                    selection,
                    operation,
                } => {
                    if self.start_room_choice(&item, selection, operation) {
                        return;
                    }
                }
                Instruction::IfRoomDoorAvailable {
                    selection,
                    operation,
                    skip,
                } => {
                    if !self.room_choice_available(&item, selection, operation) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::ManifestDread | Instruction::ManifestDreadRepeated(_) => {
                    let count = match instruction {
                        Instruction::ManifestDreadRepeated(amount) => {
                            self.item_amount(amount, &item)
                        }
                        _ => 1,
                    };
                    self.begin_manifest_dread(item.controller, count);
                }
                Instruction::ManifestDreadForTargetController => {
                    if let Some(player) = self
                        .program_players(PlayerSet::TargetController, &item)
                        .next()
                    {
                        self.begin_manifest_dread(player, 1);
                    }
                }
                Instruction::ManifestDreadForLinkedExileOwners => {
                    self.manifest_dread_for_linked_exile_owners(&item);
                }
                Instruction::CounterAndManifestForController => {
                    if let Some((id, player)) = item.targets.iter().find_map(|bound| {
                        self.bound_stack_item(bound)
                            .map(|spell| (spell.id, spell.controller))
                    }) {
                        self.counter_stack_item(id, false);
                        self.begin_manifest_dread(player, 1);
                    }
                }
                Instruction::AttachSourceToLastManifested => {
                    if let Some(target) = resolution
                        .manifest_sequence
                        .as_ref()
                        .and_then(|sequence| sequence.results.last().copied())
                    {
                        self.attach_equipment(
                            item.source.expect("equipment trigger has a source").object,
                            target,
                        );
                    }
                }
                Instruction::PutCountersOnManifested { kind, amount } => {
                    let amount = u64::try_from(self.item_amount(amount, &item))
                        .capacity("manifest counter amount exhausted");
                    let changes = self
                        .state
                        .resolving
                        .as_ref()
                        .and_then(|resolution| resolution.manifest_sequence.as_ref())
                        .into_iter()
                        .flat_map(|sequence| sequence.results.iter().copied())
                        .filter(|&object| {
                            self.on_battlefield(object.card)
                                && self.object_ref(object.card) == object
                        })
                        .map(|object| (object, Counters::of(kind, amount)))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::TriggerWhenTargetDiesThisTurn(ability) => {
                    self.register_target_death(&item, StackKind::TriggeredAbility { ability });
                }
                Instruction::ManifestDreadWhenTargetDies => {
                    self.register_target_death(&item, StackKind::DelayedManifestDread)
                }
                Instruction::CreateTokenWhenTargetDiesThisTurn(token) => self
                    .register_target_death(
                        &item,
                        StackKind::DelayedTokenCreation { token, amount: 1 },
                    ),
                Instruction::CloakShuffledRememberedExile => {
                    self.cloak_shuffled_remembered_exile(item.controller);
                }
                Instruction::CloakLibraryTop(players) => {
                    if let Some(owner) = self.program_players(players, &item).next() {
                        self.cloak_library_top(item.controller, owner);
                    }
                }
                Instruction::CloakFromHand => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::CloakFromHand,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::AttachSourceToEntryResult => {
                    if let (Some(source), Some(recipient)) =
                        (item.source, self.captured_entry_result())
                    {
                        self.attach_equipment(source.object, recipient);
                    }
                }
                Instruction::RevealFaceDownTargetAndMayTurnUp => {
                    let skip_to = resolution.pc + 1;
                    let can_turn =
                        self.first_bound_face_down_permanent(&item)
                            .is_some_and(|object| {
                                self.reveal_face_down_permanent(object)
                                    .is_some_and(Card::is_creature)
                                    && !manifest::face_up_prohibited(self, object)
                            });
                    if can_turn {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::TurnTargetFaceUp => {
                    if let Some(object) = self.first_bound_face_down_permanent(&item) {
                        self.turn_manifest_face_up(object, item.controller);
                    }
                }
                Instruction::ReturnDepartedPermanentFaceDown => {
                    self.return_departed_permanent_face_down(&item);
                }
                Instruction::MayTurnControlledCreatureFaceUp => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::TurnControlledCreatureFaceUp,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::TurnEntryResultFaceUp => {
                    let mut entries =
                        self.captured_entry_results_by_controller(item.controller, true);
                    entries
                        .extend(self.captured_entry_results_by_controller(item.controller, false));
                    let mut remaining = entries.into_iter().peekable();
                    while let Some(object) = remaining.next() {
                        if !self.is_face_down(object) {
                            continue;
                        }
                        self.turn_manifest_face_up(object, item.controller);
                        if self
                            .state
                            .manifest
                            .as_ref()
                            .is_some_and(|s| s.face_up_completion.is_some())
                        {
                            // Resume after this incarnation has turned face up,
                            // without overwriting its pending counter placement.
                            if remaining.peek().is_some() {
                                self.state.resolving.as_mut().unwrap().pc -= 1;
                            }
                            break;
                        }
                    }
                }
                Instruction::TurnSourceFaceUpOrExile => {
                    let exiled = item.source.and_then(|source| {
                        if !self.on_battlefield(source.id)
                            || self.object_ref(source.id) != source.object
                            || self.turn_manifest_face_up(source.object, item.controller)
                        {
                            return None;
                        }
                        let event = self.move_object(source.id, Zone::Exile);
                        (event.moved && event.destination == Zone::Exile && event.was_card)
                            .then_some(event)
                    });
                    self.state.resolving.as_mut().unwrap().milled =
                        exiled.iter().flat_map(ZoneChange::objects_after).collect();
                }
                Instruction::LookAtOpposingFaceDownCreaturesUntilEndOfTurn => {
                    self.state
                        .manifest
                        .get_or_insert_with(Default::default)
                        .temporary_opposing_look[item.controller.index()] = true;
                }
                Instruction::PutCountersOnEventPermanent { kind, amount } => {
                    if let Some(object) = item.event_object.as_ref().map(|event| event.object)
                        && self.on_battlefield(object.card)
                        && self.object_ref(object.card) == object
                    {
                        self.effect_counters(
                            vec![(object, Counters::of(kind, amount))],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::PutCountersOnAttackBearerAndSharedCreatureTypes { kind, amount } => {
                    self.put_counters_on_attack_bearer_and_shared_creature_types(
                        &item, kind, amount,
                    );
                }
                Instruction::PutCountersOnOtherCreaturesSharingExiledType { kind, amount } => {
                    self.put_counters_on_other_creatures_sharing_exiled_type(&item, kind, amount);
                }
                Instruction::SkipIfFaceDownEntryOrTurnUp(skip) => {
                    if self.state.players[item.controller.index()]
                        .turn_facts
                        .face_down_entry_or_turn_up
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::DestroyAndCreateForController { token, amount } => {
                    let targets = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|b| self.same_target_object(*b))
                        .collect::<Vec<_>>();
                    self.destroy_and_create(targets, token, amount);
                }
                Instruction::DestroyTargetsRememberCreatureCards => {
                    self.destroy_targets_remember_creature_cards(&item);
                }
                Instruction::ReturnRememberedCardsForOwnEndStep => {
                    self.return_remembered_cards_for_own_end_step(&item);
                }
                Instruction::CollectEvidence { threshold, skip } => {
                    if self.start_resolution_evidence(threshold.into(), skip, false) {
                        return;
                    }
                }
                Instruction::CollectEvidenceX => {
                    self.state.pending = Pending::ResolutionX {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::ExileDepartedSourceCollectEvidenceReturnTapped(threshold) => {
                    if self.start_source_evidence_return(threshold.into()) {
                        return;
                    }
                }
                Instruction::CastLinkedEvidenceInstantOrSorcery { activation } => {
                    if self.offer_linked_evidence_cast(&item, activation) {
                        return;
                    }
                }
                Instruction::EvidenceWard(threshold) => {
                    if self.start_resolution_evidence(threshold.into(), 0, true) {
                        return;
                    }
                }
                Instruction::IfEvidence { skip } => {
                    if !(item.evidence_collected
                        || item.cast.is_some_and(|c| c.evidence == Some(true)))
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::SacrificeGreatestPower => {
                    if self.start_greatest_power_choice(&item) {
                        return;
                    }
                }
                Instruction::IfCastWithControlledSubtype { skip } => {
                    if !item
                        .cast
                        .is_some_and(|cast| cast.controlled_subtype_at_cast)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfBargained { skip } => {
                    if !item.cast.is_some_and(|c| c.bargain == Some(true)) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfTeamwork { skip } => {
                    if !item.cast.is_some_and(|c| c.teamwork == Some(true)) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfBlighted { skip } => {
                    if !item.cast.is_some_and(|c| c.blight == Some(true)) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSneakPaid { skip } => {
                    if !item
                        .cast
                        .is_some_and(|cast| cast.method == CastMethod::Sneak)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfKicked { skip } => {
                    if !item.cast.is_some_and(|c| c.kicker == Some(true)) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfWaterbendPaid { skip } => {
                    if !item.cast.is_some_and(|cast| cast.waterbend == Some(true)) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::MayPayWaterbend {
                    amount,
                    unpaid_skip,
                } => {
                    self.start_optional_resolution_payment(
                        item.controller,
                        waterbend::generic_cost(amount),
                        unpaid_skip,
                    );
                    self.enable_resolution_waterbend(amount);
                    return;
                }
                Instruction::CounterRelatedUnlessWaterbend(amount) => {
                    if self.start_resolution_payment(
                        &item,
                        waterbend::generic_cost(amount),
                        CounterSubject::Related,
                        false,
                        0,
                    ) {
                        self.enable_resolution_waterbend(amount);
                        return;
                    }
                }
                Instruction::ExileTargetGraveyardForWaterbend => {
                    let owner = self.program_players(PlayerSet::Targeted, &item).next();
                    if let Some(owner) = owner
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::ExileNoncreatureNonlandFromGraveyard { owner },
                            PlayerSet::Controller,
                            evidence::cost(0).filter,
                            1,
                            Some(0),
                        )
                    {
                        return;
                    }
                }

                Instruction::RememberTargetTapped => {
                    let tapped = item.targets.iter().any(|bound| {
                        self.same_target_object(*bound)
                            && matches!(bound.target, Target::Card(id)
                                if self.on_battlefield(id) && self.state.objects[id as usize].tapped)
                    });
                    self.state.resolving.as_mut().unwrap().moved_count = Some(u64::from(tapped));
                }
                Instruction::IfTargetEnteredThisTurn { group, skip } => {
                    if !item.targets.iter().any(|bound| {
                        bound.group == group
                            && matches!(bound.target, Target::Card(id) if self.on_battlefield(id))
                            && self.same_target_object(*bound)
                            && bound
                                .object
                                .is_some_and(|object| self.entered_this_turn(object))
                    }) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfLiveTarget { predicate, skip } => {
                    let matches = item.targets.iter().any(|bound| {
                        let (Target::Card(id), Some(object)) = (bound.target, bound.object) else {
                            return false;
                        };
                        if !self.on_battlefield(id) || self.object_ref(id) != object {
                            return false;
                        }
                        match predicate {
                            crate::cards::LiveTargetPredicate::EnchantedOrEnchantment => {
                                self.is_enchanted_or_enchantment(id)
                            }
                            crate::cards::LiveTargetPredicate::KindsOrLegendary(kinds) => {
                                self.current_kinds(id) & kinds != 0
                                    || ability_world::CharacteristicWorld::legendary(self, id)
                            }
                            crate::cards::LiveTargetPredicate::ToughnessAtLeast(minimum) => {
                                self.is_creature(id)
                                    && self.stats(id).toughness >= i128::from(minimum)
                            }
                            crate::cards::LiveTargetPredicate::Colors(colors) => {
                                ability_world::CharacteristicWorld::colors(self, id) & colors != 0
                            }
                            crate::cards::LiveTargetPredicate::Blocking => {
                                self.state.blocking.contains(&id)
                            }
                            crate::cards::LiveTargetPredicate::HasCounters => {
                                self.counter_amounts(id).has_any()
                            }
                            crate::cards::LiveTargetPredicate::BattleProtectedByOpponent => {
                                self.current_kinds(id) & crate::cards::BATTLE_KIND != 0
                                    && self.battle_protector(object)
                                        == Some(item.controller.other())
                            }
                        }
                    });
                    if !matches {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfTargetAttackingBattle { skip } => {
                    let attacking_battle = item.targets.iter().any(|&bound| {
                        self.same_target_object(bound)
                            && matches!(bound.target, Target::Card(id) if self.state.attackers
                                .iter()
                                .any(|attack| attack.card == id && self.is_battle_defender(attack.defender)))
                    });
                    if !attacking_battle {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfTargetControllerPoisonAtLeast { minimum, skip } => {
                    let group = resolution.target_group;
                    let eligible = item.targets.iter().any(|&bound| {
                        if bound.group != group || !self.same_target_object(bound) {
                            return false;
                        }
                        let controller = match bound.target {
                            Target::Card(id) => Some(self.state.objects[id as usize].controller),
                            Target::Spell(_) | Target::Stack(_) => self
                                .bound_stack_item(&bound)
                                .map(|target| target.controller),
                            Target::Player(_) => None,
                        };
                        controller.is_some_and(|player| {
                            self.state.players[player.index()].poison_counters >= minimum
                        })
                    });
                    if !eligible {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfTargetManaValueAtMost { .. }
                | Instruction::IfTargetManaValueAtMostAmount { .. } => {
                    let (maximum, skip) = match instruction {
                        Instruction::IfTargetManaValueAtMost { maximum, skip } => {
                            (u128::from(maximum), skip)
                        }
                        Instruction::IfTargetManaValueAtMostAmount { maximum, skip } => {
                            (self.item_amount(maximum, &item), skip)
                        }
                        _ => unreachable!(),
                    };
                    let eligible = item.targets.iter().any(|&bound| {
                        self.same_target_object(bound)
                            && matches!(bound.target, Target::Card(id)
                                if u128::from(self.object_mana_value(id)) <= maximum)
                    });
                    if !eligible {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfTargetCardKinds { group, kinds, skip } => {
                    let matched = item.targets.iter().any(|&bound| {
                        bound.group == group
                            && self.same_target_object(bound)
                            && matches!(bound.target, Target::Card(id)
                                if self.state.objects[id as usize].is_card()
                                    && self.current_kinds(id) & kinds != 0)
                    });
                    if !matched {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfEventObjectSubtype { subtype, skip } => {
                    if !self.event_object_has_subtype(&item, subtype) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSubject {
                    subject,
                    filter,
                    skip,
                } => {
                    if !self.subject_condition(&item, subject, filter) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSubjectSuspected { subject, skip } => {
                    if !self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .any(|id| self.is_suspected(id))
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSubjectHasCounter {
                    subject,
                    kind,
                    skip,
                } => {
                    if !self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .any(|id| self.counter_count(id, kind) != 0)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSubjectSubtypeAny {
                    subject,
                    subtypes,
                    skip,
                } => {
                    if !subtypes
                        .iter()
                        .any(|name| self.subject_has_subtype(&item, subject, name))
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSubjectSubtype {
                    subject,
                    subtype,
                    skip,
                } => {
                    if !self.subject_has_subtype(&item, subject, subtype) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::If { guard, skip } => {
                    let source = item.source.expect("instruction requires an object source");
                    let holds = match guard {
                        StepGuard::Expression {
                            value: StatValue::SourceAttacking,
                            minimum,
                            maximum,
                        } if source.facts.battlefield
                            && (!self.on_battlefield(source.id)
                                || self.object_ref(source.id) != source.object) =>
                        {
                            // A departed source keeps the combat status captured
                            // at its last battlefield incarnation.
                            let attacking = i128::from(source.facts.attacking);
                            minimum.is_none_or(|min| attacking >= min)
                                && maximum.is_none_or(|max| attacking <= max)
                        }
                        _ => self.step_guard(
                            guard,
                            item.controller,
                            source.object,
                            item.source_tapped,
                        ),
                    };
                    if !holds {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfFirstSpellCastThisGame { skip } => {
                    if item.kind != StackKind::Spell
                        || item.is_copy
                        || !item.cast.is_some_and(|cast| {
                            cast.first_spell_cast_this_game && cast.caster == item.controller
                        })
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::Skip(skip) => self.state.resolving.as_mut().unwrap().pc += skip,
                Instruction::AddRetainedManaScaled {
                    color,
                    amount,
                    retention,
                } => {
                    let mut mana = [0; 6];
                    mana[usize::from(color)] = u32::try_from(self.item_amount(amount, &item))
                        .capacity("mana representation exhausted");
                    let quality = self
                        .item_mana_quality(&item, ManaProduction::Fixed(mana))
                        .unwrap_or(mana_lots::Quality::ORDINARY);
                    self.add_quality_mana(
                        item.controller,
                        mana,
                        Some(mana_lots::Quality {
                            retention,
                            ..quality
                        }),
                    );
                }
                Instruction::AddTurnColorlessManaExceptNonArtifactSpells(amount) => {
                    let amount = u32::try_from(self.item_amount(amount, &item))
                        .capacity("mana representation exhausted");
                    let mana = [0, 0, 0, 0, 0, amount];
                    let quality = self
                        .item_mana_quality(&item, ManaProduction::Fixed(mana))
                        .unwrap_or(mana_lots::Quality::ORDINARY);
                    self.add_quality_mana(
                        item.controller,
                        mana,
                        Some(mana_lots::Quality {
                            retention: crate::cards::ManaRetention::Turn,
                            restriction: mana_lots::ManaRestrictionView::ExceptNonArtifactSpells,
                            ..quality
                        }),
                    );
                }
                Instruction::AddCombatRed(amount) => {
                    self.add_combat_red(item.controller, u128::from(amount));
                    self.record_bend(item.controller, bending::BendKind::Fire);
                }
                Instruction::AddCombatRedScaled(value) => {
                    let amount = self.item_amount(value, &item);
                    self.add_combat_red(item.controller, amount);
                    self.record_bend(item.controller, bending::BendKind::Fire);
                }
                Instruction::AddPoison(set, amount) => {
                    let mut poison = [0; 2];
                    for player in self.program_players(set, &item) {
                        poison[player.index()] = u64::from(amount);
                    }
                    self.effect_counters_with_poison(
                        Vec::new(),
                        poison,
                        item.controller,
                        replacements::ResumeMode::Program,
                    );
                }
                Instruction::PutPlayerCountersScaled {
                    players,
                    kind,
                    amount,
                } => {
                    let amount = u64::try_from(self.item_amount(amount, &item))
                        .capacity("player counter quantity exhausted");
                    let mut counters = [[0; 5]; 2];
                    for player in self.program_players(players, &item) {
                        counters[player.index()][kind.index()] = amount;
                    }
                    self.effect_counters_with_players(
                        Vec::new(),
                        counters,
                        item.controller,
                        replacements::ResumeMode::Program,
                    );
                }
                Instruction::ExileAttackingCreatures(players) => {
                    self.exile_attacking_creatures(players, &item)
                }
                Instruction::ShuffleHandAndGraveyardThenDraw(amount) => {
                    let mut choices = [Some(false); 2];
                    choices[item.controller.index()] = Some(true);
                    self.state.resolving.as_mut().unwrap().optional_wheel = Some(OptionalWheel {
                        first: item.controller,
                        choices,
                        amount,
                        next: 0,
                        running: true,
                        shuffle: true,
                    });
                }
                Instruction::BeginOptionalWheel(amount)
                | Instruction::BeginOptionalShuffleWheel(amount) => {
                    self.state.resolving.as_mut().unwrap().optional_wheel = Some(OptionalWheel {
                        first: self.state.active,
                        choices: [None; 2],
                        amount,
                        next: 0,
                        running: false,
                        shuffle: matches!(instruction, Instruction::BeginOptionalShuffleWheel(_)),
                    });
                }
                Instruction::AskOptionalWheel { first, skip } => {
                    let wheel = resolution.optional_wheel.unwrap();
                    let player = if first {
                        wheel.first
                    } else {
                        wheel.first.other()
                    };
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    self.state.pending = Pending::EffectOptional { player, skip_to };
                    return;
                }
                Instruction::RecordOptionalWheel { first, accept } => {
                    let wheel = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .optional_wheel
                        .as_mut()
                        .unwrap();
                    let player = if first {
                        wheel.first
                    } else {
                        wheel.first.other()
                    };
                    wheel.choices[player.index()] = Some(accept);
                }
                Instruction::ExecuteOptionalWheel => {
                    self.state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .optional_wheel
                        .as_mut()
                        .unwrap()
                        .running = true;
                }
                Instruction::MayPayByGainingLife { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if self.can_pay_by_gaining_life(item.controller) {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::MayPlayer { player, skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    let mut players = self.program_players(player, &item);
                    if let Some(player) = players.next() {
                        assert!(players.next().is_none(), "single-player optional effect");
                        self.state.pending = Pending::EffectOptional { player, skip_to };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::MayTargetController { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if let Some(player) = self.resolution_target_controller() {
                        self.state.pending = Pending::EffectOptional { player, skip_to };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::ExileRememberToughness => {
                    let target = item
                        .targets
                        .iter()
                        .filter_map(|bound| bound.object)
                        .find(|r| self.on_battlefield(r.card) && self.object_ref(r.card) == *r);
                    let toughness = target.map_or(0, |r| self.stats(r.card).toughness.max(0));
                    self.state.resolving.as_mut().unwrap().moved_count =
                        Some(u64::try_from(toughness).capacity("target toughness exhausted"));
                    if let Some(target) = target {
                        self.move_object(target.card, Zone::Exile);
                    }
                }
                Instruction::ExileAndGainLifeEqualPower => {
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
                        let controller = self.state.objects[id as usize].controller;
                        let power = self.stats(id).power.max(0);
                        self.move_object(id, Zone::Exile);
                        self.gain_life(controller, power);
                    }
                }
                Instruction::MayPayEnteringPower { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    let amount = self
                        .resolved_stat_value(&item, ResolvedStatValue::EnteringPower)
                        .unwrap_or(0)
                        .max(0);
                    if amount == 0 || self.state.players[item.controller.index()].life >= amount {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::PayEnteringPowerLifeAndCounters => {
                    let amount = self
                        .resolved_stat_value(&item, ResolvedStatValue::EnteringPower)
                        .unwrap_or(0)
                        .max(0);
                    self.lose_life(item.controller, amount);
                    if let Some(id) = self.entering_subject(&item) {
                        let mut counters = Counters::default();
                        counters.add(
                            CounterKind::PlusOne,
                            u64::try_from(amount).capacity("counter amount exhausted"),
                        );
                        self.effect_counters(
                            vec![(self.object_ref(id), counters)],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::MayOpponent { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    self.state.pending = Pending::EffectOptional {
                        player: item.controller.other(),
                        skip_to,
                    };
                    return;
                }
                Instruction::MayPayControllerLifeScaled { amount, skip } => {
                    let cost = i128::try_from(self.item_amount(amount, &item))
                        .capacity("life cost exceeds capacity");
                    if self.start_optional_resolution_life(item.controller, cost, skip) {
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc += skip;
                }
                Instruction::MayPayEventPlayerLife { amount, skip }
                | Instruction::MayPayDamageDealerLife { amount, skip } => {
                    let payer = if matches!(instruction, Instruction::MayPayDamageDealerLife { .. })
                    {
                        let payer = self.event_object_controller(&item);
                        self.state.resolving.as_mut().unwrap().item.event_player = payer;
                        payer
                    } else {
                        item.event_player
                    };
                    if let Some(payer) = payer
                        && self.start_optional_resolution_life(payer, i128::from(amount), skip)
                    {
                        return;
                    }
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    resolution.pc = skip_to;
                }
                Instruction::MayPayOpponentLife { amount, skip }
                | Instruction::MayPayControllerLife { amount, skip } => {
                    let player = if matches!(instruction, Instruction::MayPayControllerLife { .. })
                    {
                        item.controller
                    } else {
                        item.controller.other()
                    };
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if amount != 0 && self.state.players[player.index()].life < i128::from(amount) {
                        self.state.resolving.as_mut().unwrap().pc = skip_to;
                    } else {
                        self.state.pending = Pending::EffectOptional { player, skip_to };
                        return;
                    }
                }
                Instruction::ShuffleSourceIntoOwnerLibrary => {
                    self.shuffle_source_into_owner_library(&item);
                }
                Instruction::ShuffleCycledSourceOrEnter { name, minimum } => {
                    self.shuffle_cycled_source_or_enter(&item, name, minimum);
                }
                Instruction::ShuffleDiscardedSourceIntoLibrary => {
                    self.shuffle_discarded_source_into_library(&item);
                }
                Instruction::ShuffleAttachedIntoOwnerLibrary => {
                    if let Some(id) = self.attached_permanent(&item) {
                        let owner = self.state.objects[id as usize].owner;
                        self.shuffle_cards_into_library(owner, &[id]);
                    }
                }
                Instruction::BlinkAttacking => self.blink_immediately_attacking(&item),
                Instruction::BlinkFollowingPublicMove { .. } => {
                    self.blink_following_public_move(&item)
                }
                Instruction::BlinkImmediately { counter, tapped } => {
                    self.blink_immediately(&item, counter, tapped)
                }
                Instruction::BlinkImmediatelyUnderController { tapped } => {
                    self.blink_immediately_under_controller(&item, tapped)
                }
                Instruction::BlinkCombatDamageDealer => {
                    if let Some(dealer) = self.live_combat_damage_dealer(&item) {
                        self.blink_battlefield_objects_immediately(&[dealer]);
                    }
                }
                Instruction::BlinkControlledCreaturesRepeated => {
                    let remaining = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .repeated_instruction_remaining;
                    self.state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .repeated_instruction_remaining =
                        Some(remaining.unwrap_or_else(|| item.x.unwrap_or(0)));
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::BlinkControlledCreatures,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        0,
                        None,
                    ) {
                        return;
                    }
                    self.state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .repeated_instruction_remaining = None;
                }
                Instruction::IfMayhemPaid { paid, skip } => {
                    if item.cast.is_some_and(|cast| cast.method.is_mayhem()) != paid {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfPrintedManaAlternative { cost, paid, skip } => {
                    let selected = item.cast.and_then(|cast| cast.printed_mana_alternative);
                    if (selected == Some(cost)) != paid {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfCastFromGraveyard { skip } => {
                    if item.is_copy || !item.cast.is_some_and(|cast| cast.origin == Zone::Graveyard)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfNotCastFromHand { skip } => {
                    if !item.is_copy && item.cast.is_some_and(|cast| cast.origin == Zone::Hand) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfCastDuringYourMainPhase { skip } => {
                    if item.is_copy
                        || !item.cast.is_some_and(|cast| {
                            cast.caster == item.controller && cast.cast_during_casters_main_phase
                        })
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSpellWasForetold { skip } => {
                    if !item.cast.is_some_and(|cast| cast.was_foretold) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfCastFromNonHand { skip } => {
                    if item.is_copy || !item.cast.is_some_and(|cast| cast.origin != Zone::Hand) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::ExileSmallReturnUntilEndStep => {
                    self.exile_small_return_until_end_step(&item);
                }
                Instruction::BlinkGroupTappedUntilEndStep => {
                    self.blink_group_until_end_step(&item, true, true, false, None)
                }
                Instruction::BlinkExiledTargetsUntilEndStep => {
                    self.blink_group_until_end_step(&item, true, false, true, None)
                }
                Instruction::ExileTargetAndCopyToSubtypeUntilEndStep { subtype } => {
                    self.exile_target_and_copy_to_subtype_until_end_step(&item, subtype)
                }
                Instruction::ReturnTargetToHandRememberCopy => {
                    let recipe = self.recipe_for_subject(&item, Subject::Targets);
                    self.state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .remembered_copy_recipes = recipe.map(|recipe| vec![recipe].into());
                    self.move_target_batch(&item.targets, Zone::Hand);
                }
                Instruction::CopyReturnedTargetToControlledSubtypeUntilEndOfTurn(subtype) => {
                    // A prevented return uses the still-present target's current values.
                    let recipe = self
                        .recipe_for_subject(&item, Subject::Targets)
                        .or_else(|| {
                            self.state
                                .resolving
                                .as_ref()?
                                .remembered_copy_recipes
                                .as_ref()?
                                .first()
                                .copied()
                        });
                    if let Some(recipe) = recipe {
                        self.copy_to_controlled_subtype(
                            item.controller,
                            subtype,
                            recipe,
                            CopyDeadline::EndOfTurn,
                        );
                    }
                }
                Instruction::PreventPlayerDamageUntilNextTurn => {
                    self.prevent_player_damage_until_next_turn(&item, false)
                }
                Instruction::PlayerProtectionUntilNextTurn => {
                    self.prevent_player_damage_until_next_turn(&item, true)
                }
                Instruction::PreventPlayerDamageThisTurn => {
                    self.prevent_player_damage_this_turn(&item)
                }
                Instruction::PreventCombatDamageFromPowerAtMostThisTurn(maximum) => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::CombatSourcesWithPowerAtMost(maximum),
                    ),
                Instruction::PreventCombatDamageToControlledSubtypeThisTurn(subtype) => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::CombatToControlledSubtype(subtype),
                    ),
                Instruction::PreventControlledCreatureDamageThisTurn => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::ControlledCreatures,
                    ),
                Instruction::PreventControlledCreatureDamageFromColorsThisTurn(colors) => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::ControlledCreaturesFromColors(colors),
                    ),
                Instruction::PreventOpposingCreatureDamageThisTurn => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::OpposingCreatureSources,
                    ),
                Instruction::PreventCreatureDamageToControllerAndCreaturesThisTurn => self
                    .prevent_creature_damage_this_turn(
                        &item,
                        CreatureDamageShieldScope::PlayerAndCreaturesFromCreatures,
                    ),
                Instruction::DoubleControlledTokenCreationThisTurn => {
                    self.double_controlled_token_creation_this_turn(&item)
                }
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn => {
                    self.redirect_damage_to_remembered_permanent(&item);
                }
                Instruction::DoubleDamageToDamagedPlayerUntilNextTurn => {
                    self.double_damage_to_damaged_player_until_next_turn(&item)
                }
                Instruction::IncreaseDamageToPlayersOrBattlesThisTurn(amount) => {
                    self.increase_damage_to_players_or_battles_this_turn(&item, amount)
                }
                Instruction::IncreaseControlledNoncombatDamageThisTurn => {
                    self.increase_controlled_noncombat_damage_this_turn(&item)
                }
                Instruction::IncreaseOwnCreatureCountersThisTurn { kind, amount } => {
                    self.increase_own_creature_counters_this_turn(&item, kind, amount);
                }
                Instruction::IncreaseControlledPermanentCountersThisTurn { amount } => {
                    self.increase_controlled_permanent_counters_this_turn(&item, amount);
                }
                Instruction::BlinkUntilEndStep { under_owner } => {
                    self.blink_group_until_end_step(&item, under_owner, false, false, None)
                }
                Instruction::BlinkSourceUntilEndStep => self.blink_source_until_end_step(&item),
                Instruction::BlinkCrewContributorsUntilEndStep => {
                    self.blink_crew_contributors_until_end_step(&item);
                }
                Instruction::BlinkUntilOwnersEndStep => {
                    self.blink_target_until_owners_end_step(&item)
                }
                Instruction::BlinkUntilEndStepWithCounter {
                    counter,
                    actual_exile_only,
                } => self.blink_group_until_end_step(
                    &item,
                    true,
                    false,
                    actual_exile_only,
                    Some((counter, 1)),
                ),
                Instruction::ReturnDeathCard(kind) => self.return_death_card(&item, kind),
                Instruction::ReturnDeathCardWithCounters {
                    under_controller,
                    tapped,
                    counter,
                    amount,
                } => self.return_death_card_with_counters(
                    &item,
                    under_controller,
                    tapped,
                    (counter, amount),
                ),
                Instruction::ScheduleDelayedDeathReturnWithCounter(_) => {
                    if let Some(link) = &item.return_link {
                        self.register_delayed_return(&item, (**link).clone());
                    }
                }
                Instruction::ReturnEventCardToHand => self.return_event_card_to_hand(&item),
                Instruction::ReturnEventPermanentToHand => {
                    if let Some(id) = self.entering_subject(&item) {
                        self.move_object(id, Zone::Hand);
                    }
                }
                Instruction::ExileEventGraveyardCard
                | Instruction::ExileEventGraveyardCardLinked => {
                    let cards: Vec<_> = item
                        .event_object
                        .iter()
                        .flat_map(|event| event.graveyard_objects())
                        .filter_map(|object| {
                            let card = &self.state.objects[object.card as usize];
                            (card.zone == Zone::Graveyard
                                && card.generation == object.generation
                                && card.is_card())
                            .then_some(object.card)
                        })
                        .collect();
                    if !cards.is_empty() {
                        if matches!(instruction, Instruction::ExileEventGraveyardCardLinked) {
                            self.exile_objects_linked(&item, &cards);
                        } else {
                            let events = self.move_objects_raw(&cards, Zone::Exile);
                            self.finish_zone_events(&events, &[]);
                        }
                    }
                }
                Instruction::ExileEventPermanentPlayThisTurn => {
                    if let Some(id) = self.entering_subject(&item) {
                        let event = self.move_object(id, Zone::Exile);
                        if event.was_card && event.moved && event.destination == Zone::Exile {
                            for exiled in event.objects_after() {
                                self.grant_exile_play_permission(item.controller, exiled, false);
                            }
                        }
                    }
                }
                Instruction::PutDepartedSourceOnLibraryBottom => {
                    self.put_departed_source_on_library_bottom(&item);
                }
                Instruction::BottomDepartedSourceAndReturnLinkedExile => {
                    if self.put_departed_source_on_library_bottom(&item) {
                        self.return_linked_exile(&item, Zone::Hand, false, None);
                    }
                }
                Instruction::ReturnEventCardToBattlefieldTapped
                | Instruction::ResolveDelayedReturn => self.resolve_delayed_return(&item),
                Instruction::ReturnEventCardToBattlefieldTappedUnderControl
                | Instruction::ReturnEventCardToBattlefieldUnderControl => {
                    self.return_event_card_under_control(&item)
                }
                Instruction::ScheduleDeathCopyWithCountersAtNextEnd { ability, .. } => {
                    if let Some(death) = &item.event_object
                        && matches!(death.facts, EventObjectFacts::DeathCopy(_))
                    {
                        self.schedule_delayed_step(
                            &item,
                            TriggerStep::End,
                            CastRelation::Any,
                            ability,
                            [],
                            None,
                        );
                        self.state
                            .linked_choices
                            .as_mut()
                            .unwrap()
                            .delayed_steps
                            .last_mut()
                            .unwrap()
                            .item
                            .set_event_object((**death).clone());
                    }
                }
                Instruction::ScheduleNextEndStepWithDeathCards { ability } => {
                    let objects = item
                        .event_object
                        .iter()
                        .flat_map(|event| event.graveyard_objects());
                    self.schedule_delayed_step(
                        &item,
                        TriggerStep::End,
                        CastRelation::Any,
                        ability,
                        objects,
                        None,
                    );
                }
                Instruction::ReturnDelayedGraveyardObjectsToHand => {
                    self.return_delayed_objects_to_hand(&item, Zone::Graveyard);
                }
                Instruction::ReturnDelayedBattlefieldObjectsToHand => {
                    self.return_delayed_objects_to_hand(&item, Zone::Battlefield);
                }
                Instruction::ReturnDelayedExiledPermanentsToOwners => {
                    self.return_delayed_exiled_permanents_to_owners(&item, &[]);
                }
                Instruction::ReturnDelayedExiledPermanentsToOwnersWithTypeCounters(rules) => {
                    self.return_delayed_exiled_permanents_to_owners(&item, rules);
                }
                Instruction::RemoveDelayedObjectCounters { kind, amount } => {
                    self.remove_delayed_object_counters(&item, kind, u64::from(amount));
                }
                Instruction::CaptureDelayedReturnTarget => {
                    self.capture_delayed_return_target(&item)
                }
                Instruction::ScheduleStep {
                    step,
                    relation,
                    ability,
                }
                | Instruction::ScheduleStepThisTurn {
                    step,
                    relation,
                    ability,
                } => {
                    let expires_turn =
                        matches!(instruction, Instruction::ScheduleStepThisTurn { .. })
                            .then_some(self.state.turn);
                    self.schedule_delayed_step(&item, step, relation, ability, None, expires_turn);
                }
                Instruction::ScheduleNextEndStepWithDepartedSource { ability } => {
                    let objects = item
                        .source_move
                        .as_deref()
                        .filter(|movement| {
                            movement.origin == Zone::Battlefield
                                && matches!(movement.destination, Zone::Graveyard | Zone::Exile)
                                && item
                                    .source
                                    .is_some_and(|source| source.object == movement.before)
                        })
                        .into_iter()
                        .flat_map(TriggerSourceMoveView::objects_after);
                    self.schedule_delayed_step(
                        &item,
                        TriggerStep::End,
                        CastRelation::Any,
                        ability,
                        objects,
                        None,
                    );
                }
                Instruction::ReturnDelayedObjectsTransformed => {
                    self.return_delayed_objects_transformed(&item);
                }
                Instruction::ScheduleStepWithEntryResult {
                    step,
                    relation,
                    ability,
                } => {
                    if let Some(recipient) = self.captured_entry_result() {
                        self.schedule_delayed_step(
                            &item,
                            step,
                            relation,
                            ability,
                            Some(recipient),
                            None,
                        );
                    }
                }
                Instruction::ScheduleStepWithExiledResult {
                    step,
                    relation,
                    ability,
                } => {
                    let objects = self.state.resolving.as_ref().unwrap().milled.clone();
                    self.schedule_delayed_step(&item, step, relation, ability, objects, None);
                }
                Instruction::ScheduleStepWithTargetThisTurn {
                    step,
                    relation,
                    ability,
                } => {
                    let objects = item.targets.iter().filter_map(|bound| bound.object);
                    let turn = self.state.turn;
                    self.schedule_delayed_step(&item, step, relation, ability, objects, Some(turn));
                }
                Instruction::TakeDelayedBattlefieldObjectsUntilEndTurn => {
                    self.take_delayed_battlefield_objects_until_end_turn(&item);
                }
                Instruction::PreventTargetActivationsWhileTapped => {
                    self.prevent_target_activations_until_untapped(&item);
                }
                Instruction::ReturnDepartedSourceTransformedAttachedToTargetPlayer => {
                    self.return_departed_source_transformed_attached(&item, true);
                }
                Instruction::ReturnDepartedSourceTransformedAttachedToTargetPermanent => {
                    self.return_departed_source_transformed_attached(&item, false);
                }
                Instruction::ReturnSourceFromFirstPublicZoneToHand => {
                    self.return_source_from_first_public_zone_to_hand(&item);
                }
                Instruction::ReturnSourceToHand(origin) => {
                    if let Some(source) = self.exact_source_in_zone(&item, origin) {
                        self.move_object(source, Zone::Hand);
                    }
                }
                Instruction::ReturnAttachmentGrantorToHand => {
                    if let Some(grant) = &item.attachment_trigger
                        && grant.granted
                        && self.on_battlefield(grant.grantor.card)
                        && self.object_ref(grant.grantor.card) == grant.grantor
                    {
                        self.move_object(grant.grantor.card, Zone::Hand);
                    }
                }
                Instruction::MaySacrificeAttachmentGrantor { skip_if_unpaid } => {
                    let filter = SacrificeFilter {
                        source_only: true,
                        ..evidence::cost(0).filter
                    };
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::Sacrifice,
                        PlayerSet::Controller,
                        filter,
                        1,
                        Some(skip_if_unpaid),
                    ) {
                        return;
                    }
                }
                Instruction::SacrificeAttachmentGrantor => {
                    if let Some(grant) = &item.attachment_trigger
                        && self.on_battlefield(grant.grantor.card)
                        && self.object_ref(grant.grantor.card) == grant.grantor
                    {
                        let controller = self.state.objects[grant.grantor.card as usize].controller;
                        self.sacrifice_batch(&[(controller, grant.grantor.card)]);
                    }
                }
                Instruction::PutSourceOnLibraryTop { origin } => {
                    let zone = match origin {
                        TargetZone::Battlefield => Zone::Battlefield,
                        TargetZone::Graveyard => Zone::Graveyard,
                    };
                    let source = item.source.expect("instruction requires an object source");
                    if self.object_ref(source.id) == source.object
                        && self.state.objects[source.id as usize].zone == zone
                    {
                        let _ = self.move_object_to_library_position(
                            source.object,
                            LibraryDestination::Top,
                        );
                    }
                }
                Instruction::ReturnSourceBlankWithHaste => {
                    self.return_source_blank_with_haste(&item)
                }
                Instruction::ReturnSourceWithCounterAndEquipment(counter) => {
                    self.return_source_with_equipment(&item, counter);
                }
                Instruction::ReturnSourceAuraAttached => {
                    if self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .zone
                            == Zone::Graveyard
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .owner
                            == item.controller
                        && let Some(target) = item.targets.first().and_then(|bound| bound.object)
                        && self.aura_can_enchant(
                            item.source
                                .expect("instruction requires an object source")
                                .card,
                            item.controller,
                            target,
                        )
                    {
                        let mut movement = self.entry_move(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            Zone::Battlefield,
                            false,
                        );
                        movement.controller = item.controller;
                        movement.attachment = Some(target);
                        self.stage_entries(vec![movement], None);
                    }
                }
                Instruction::ReturnOpponentsBattlefieldGraveyardCardsAsFood => {
                    self.return_opponents_battlefield_graveyard_as_food(&item);
                }
                Instruction::ReturnSourceAsEnchantment
                | Instruction::ReturnSourceAsLandAura(_)
                | Instruction::ReturnSourceAsArtifact => {
                    let controller = (instruction != Instruction::ReturnSourceAsEnchantment)
                        .then_some(item.controller);
                    let moves: Vec<_> = self
                        .departed_source_entries(&item, Zone::Graveyard, false, controller)
                        .map(|mut entry| {
                            if instruction == Instruction::ReturnSourceAsArtifact {
                                entry.artifact_return = true;
                            } else {
                                entry.enchantment_return = true;
                                if let Instruction::ReturnSourceAsLandAura(spec) = instruction {
                                    entry.land_aura = Some((item.trigger_definition(), spec));
                                }
                            }
                            entry
                        })
                        .collect();
                    if !moves.is_empty() {
                        self.stage_entries(moves, None);
                    }
                }
                Instruction::ReturnSourceAndTargetsTapped => {
                    let mut moves: Vec<_> = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => Some(self.entry_move(id, Zone::Battlefield, true)),
                            _ => None,
                        })
                        .collect();
                    if self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .zone
                            == Zone::Graveyard
                    {
                        moves.push(
                            self.entry_move(
                                item.source
                                    .expect("instruction requires an object source")
                                    .id,
                                Zone::Battlefield,
                                true,
                            ),
                        );
                    }
                    self.stage_entries(moves, None);
                }
                Instruction::PutHandSourceAttacking
                | Instruction::PutHandSourceAttackingChosenDefender => {
                    if let Some(source) = item.source
                        && self.object_ref(source.id) == source.object
                        && self.state.objects[source.id as usize].zone == Zone::Hand
                        && self.state.objects[source.id as usize].owner == item.controller
                    {
                        let mut movement = self.entry_move(source.id, Zone::Battlefield, true);
                        movement.controller = item.controller;
                        if instruction == Instruction::PutHandSourceAttackingChosenDefender {
                            movement.choose_attacking_defender = true;
                        } else {
                            movement.attacking = item.ninjutsu_defender;
                        }
                        self.stage_entries(vec![movement], None);
                    }
                }
                Instruction::PutHandSourceOntoBattlefield => {
                    if let Some(source) = item.source
                        && self.object_ref(source.id) == source.object
                        && self.state.objects[source.id as usize].zone == Zone::Hand
                        && self.state.objects[source.id as usize].owner == item.controller
                    {
                        let mut movement = self.entry_move(source.id, Zone::Battlefield, false);
                        movement.controller = item.controller;
                        self.stage_entries(vec![movement], None);
                    }
                }
                Instruction::Unearth => self.unearth_source(&item),
                Instruction::ReturnSourceToBattlefield { tapped } => {
                    if self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .zone
                            == Zone::Graveyard
                    {
                        let movement = self.entry_move(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            Zone::Battlefield,
                            tapped,
                        );
                        self.stage_entries(vec![movement], None);
                    }
                }
                Instruction::ReturnSourceToBattlefieldWithCounter { tapped, counter } => {
                    if self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .id as usize]
                            .zone
                            == Zone::Graveyard
                    {
                        let mut movement = self.entry_move(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            Zone::Battlefield,
                            tapped,
                        );
                        movement.controller = item.controller;
                        movement.effect_counter = Some((counter, 1));
                        self.stage_entries(vec![movement], None);
                    }
                }
                Instruction::MayPayWardPoison { amount: _, skip } => {
                    let link = item.related_stack.expect("triggering stack object");
                    let pc = self.state.resolving.as_ref().unwrap().pc;
                    if self.player_counters_prohibited(
                        link.controller,
                        crate::cards::PlayerCounterKind::Poison,
                    ) {
                        // A prohibition makes the cost impossible before replacements.
                        self.state.resolving.as_mut().unwrap().pc = pc + skip;
                    } else {
                        self.state.pending = Pending::EffectOptional {
                            player: link.controller,
                            skip_to: pc + skip,
                        };
                        return;
                    }
                }
                Instruction::PayWardPoison(amount) => {
                    let payer = item
                        .related_stack
                        .expect("ward stack association")
                        .controller;
                    self.pay_poison_counter_cost(payer, amount);
                }
                Instruction::CounterRelated => {
                    let link = item.related_stack.expect("ward stack association");
                    self.counter_stack_item(link.id, false);
                }
                Instruction::MoveBattlefield { filters, exile } => {
                    self.move_battlefield_group(&item, filters, exile);
                }
                Instruction::DestroyOtherPermanentsExcept { kinds, subtype } => {
                    self.destroy_other_permanents_except(&item, kinds, subtype);
                }
                Instruction::ExchangeControlTargets => self.exchange_control_targets(&item, None),
                Instruction::ExchangeControlTargetGroup(group) => {
                    self.exchange_control_targets(&item, Some(group))
                }
                Instruction::GainControlOfTokensWithSubtype(subtype) => {
                    let recipients: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && object.is_token()
                                && self.has_subtype(*id as CardId, subtype)
                        })
                        .map(|(id, _)| (self.object_ref(id as CardId), item.controller))
                        .collect();
                    self.record_fixed_control_batch(recipients);
                }
                Instruction::TakeOpposingArtifactsUntilEndTurn => {
                    self.take_opposing_artifacts(&item)
                }
                Instruction::ReturnNewNonlandPermanents => {
                    let source = item.source.expect("return trigger has a source").object;
                    let ids: Vec<_> = self
                        .state
                        .entered_this_turn
                        .as_ref()
                        .into_iter()
                        .flat_map(|rows| rows.iter())
                        .map(|entry| entry.object)
                        .filter(|&r| {
                            r != source
                                && self.on_battlefield(r.card)
                                && self.object_ref(r.card) == r
                                && self.current_kinds(r.card) & 2 == 0
                        })
                        .map(|r| r.card)
                        .collect();
                    let events = self.move_objects_raw(&ids, Zone::Hand);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::GainControlUntilEndTurn => {
                    self.gain_control_for_turns(&item, zone_effects::ControlTurnDuration::Current)
                }
                Instruction::GainControlUntilEndOfNextTurn => {
                    self.gain_control_for_turns(&item, zone_effects::ControlTurnDuration::Next)
                }
                Instruction::GainControlOfTargetPlayersCreatures => {
                    let victim = self.program_players(PlayerSet::Targeted, &item).next();
                    if let Some(victim) = victim {
                        let cohort = self
                            .state
                            .objects
                            .iter()
                            .enumerate()
                            .filter(|(id, o)| {
                                o.zone == Zone::Battlefield
                                    && o.controller == victim
                                    && self.is_creature(*id as CardId)
                            })
                            .map(|(id, _)| (self.object_ref(id as CardId), item.controller))
                            .collect::<Vec<_>>();
                        self.record_fixed_control_batch(cohort);
                    }
                }
                Instruction::GainControlConditionalVillainManaValue => self.gain_control_for_turns(
                    &item,
                    zone_effects::ControlTurnDuration::NextWithGreaterVillain,
                ),
                Instruction::GainControl {
                    subject,
                    controller,
                }
                | Instruction::GainControlRememberCount {
                    subject,
                    controller,
                } => {
                    let gained = self.gain_control(&item, subject, controller);
                    if matches!(instruction, Instruction::GainControlRememberCount { .. }) {
                        self.state.resolving.as_mut().unwrap().moved_count = Some(gained);
                    }
                }
                Instruction::Assimilate(subject) => self.assimilate(&item, subject),
                Instruction::AssimilateLinkedExileOrExileTarget => {
                    if self.assimilate_linked_or_exile_target(&item) {
                        return;
                    }
                }
                Instruction::IfSubjectControlledBy {
                    subject,
                    controller,
                    skip,
                } => {
                    let subjects = self.keyword_subjects(&item, subject);
                    let matches = self.program_players(controller, &item).any(|player| {
                        subjects.iter().any(|&id| {
                            self.on_battlefield(id)
                                && self.state.objects[id as usize].controller == player
                        })
                    });
                    if !matches {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::UnattachEventObject => self.unattach_event_object(&item),
                Instruction::ChooseGraveyardReturn {
                    maximum,
                    total_mana_value,
                } => {
                    if self.start_graveyard_return_selection(
                        &item,
                        u32::from(maximum),
                        total_mana_value,
                        true,
                    ) {
                        return;
                    }
                }
                Instruction::MayReturnGraveyardPermanentMatching(filter) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::GraveyardCreatures {
                            kinds: crate::cards::PERMANENT_KINDS,
                            maximum: 1,
                            total_mana_value: u64::MAX,
                            filter: Some(filter),
                        },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        0,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::ChooseGraveyardReturnCount(count) => {
                    // The object pool cannot supply more candidates than this.
                    let maximum = u32::try_from(self.item_amount(count, &item)).unwrap_or(u32::MAX);
                    if self.start_graveyard_return_selection(&item, maximum, u64::MAX, false) {
                        return;
                    }
                }
                Instruction::ChooseGraveyardCreatureReturnTappedAtMost(value) => {
                    let maximum = u64::try_from(self.item_amount(value, &item)).unwrap_or(u64::MAX);
                    if self.start_graveyard_return_selection(&item, 1, maximum, false) {
                        return;
                    }
                }
                Instruction::ChooseGraveyardPermanentReturnAtMost { kinds, amount } => {
                    let maximum =
                        u64::try_from(self.item_amount(amount, &item)).unwrap_or(u64::MAX);
                    if self.start_graveyard_return_for_kinds(&item, kinds, 1, maximum, false) {
                        return;
                    }
                }
                Instruction::ChooseGraveyardCreatureReturnTapped
                | Instruction::ChooseGraveyardReturnWithCounter(_)
                | Instruction::ChooseGraveyardReturnFromEither
                | Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger { .. } => {
                    if self.start_graveyard_return_selection(&item, 1, u64::MAX, false) {
                        return;
                    }
                }
                Instruction::ReturnRandomGraveyardCardToHand => {
                    self.return_random_graveyard_card_to_hand(item.controller)
                }
                Instruction::ChooseNonlegendaryGraveyardReturn {
                    chooser,
                    types,
                    counter,
                } => {
                    if self.program_players(chooser, &item).count() == 1
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::ControllerGraveyardNonlegendaryCreature {
                                types,
                                counter,
                            },
                            chooser,
                            evidence::cost(0).filter,
                            1,
                            None,
                        )
                    {
                        return;
                    }
                }
                Instruction::ReturnGraveyardCreatureBelowDepartureManaValue => {
                    if let Some(maximum) = item
                        .event_object
                        .as_ref()
                        .and_then(|event| event.facts.departure_mana_value())
                        .and_then(|bound| bound.checked_sub(1))
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::ReturnGraveyardToHandMatching(
                                crate::SearchFilter::KindsManaValue {
                                    kinds: 1,
                                    minimum: 0,
                                    maximum,
                                },
                            ),
                            PlayerSet::Controller,
                            evidence::cost(0).filter,
                            1,
                            None,
                        )
                    {
                        return;
                    }
                }
                Instruction::ChooseGraveyardReturnFromEach { kinds } => {
                    if self.start_graveyard_return_from_each(&item, kinds) {
                        return;
                    }
                }
                Instruction::ReturnGraveyardManaValue { kinds, value } => {
                    self.return_graveyard_mana_value(&item, kinds, value);
                }
                Instruction::DestroyManaValue { maximum, .. }
                | Instruction::DestroyNonlandsAtMostManaValue(maximum) => {
                    let (kinds, nonland) = match instruction {
                        Instruction::DestroyManaValue { kinds, .. } => (kinds, false),
                        _ => (0, true),
                    };
                    let maximum =
                        u32::try_from(self.item_amount(maximum, &item)).unwrap_or(u32::MAX);
                    self.move_battlefield_group(
                        &item,
                        &[BattlefieldFilter {
                            kinds,
                            relation: -1,
                            nonland,
                            tapped: None,
                            without: Keywords::NONE,
                            subtype: None,
                            max_mana: maximum,
                        }],
                        false,
                    );
                }
                Instruction::DestroyManaValueExactly {
                    kinds,
                    excluded,
                    amount,
                } => {
                    self.destroy_battlefield_mana_value(
                        kinds,
                        excluded,
                        self.item_amount(amount, &item),
                    );
                }
                Instruction::SacrificeNonlandsExceptTypeChoices { by_controller } => {
                    if self.start_nonland_type_choices(&item, by_controller) {
                        return;
                    }
                }
                Instruction::ReturnNonlandsExceptEachPlayersChoice => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::KeepNonlandThenReturnOthers,
                        PlayerSet::Each,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::DestroyCreaturesExceptChosenByPower(_)
                | Instruction::SacrificeCreaturesExceptOneChosenForEachPlayer => {
                    let choice = match instruction {
                        Instruction::DestroyCreaturesExceptChosenByPower(maximum) => {
                            EffectChoiceKind::KeepCreaturesByPowerForEachPlayer(maximum)
                        }
                        Instruction::SacrificeCreaturesExceptOneChosenForEachPlayer => {
                            EffectChoiceKind::KeepOneCreatureForEachPlayerThenSacrifice
                        }
                        _ => unreachable!(),
                    };
                    if self.start_effect_choice(
                        &item,
                        choice,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::SacrificeCreaturesExceptEachPlayersChoice(_)
                | Instruction::ExileOpposingPermanentsChosenByEachPlayer(_) => {
                    let kind = match instruction {
                        Instruction::SacrificeCreaturesExceptEachPlayersChoice(maximum) => {
                            EffectChoiceKind::KeepCreaturesWithinTotalPower(maximum)
                        }
                        Instruction::ExileOpposingPermanentsChosenByEachPlayer(minimum) => {
                            EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(minimum)
                        }
                        _ => unreachable!(),
                    };
                    if self.start_effect_choice(
                        &item,
                        kind,
                        PlayerSet::Each,
                        evidence::cost(0).filter,
                        0,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::DestroyCreaturesByToughness { maximum, remember } => {
                    let maximum =
                        i128::try_from(self.item_amount(maximum, &item)).unwrap_or(i128::MAX);
                    self.destroy_creatures_recording_graveyard(Some(maximum), remember, None);
                }
                Instruction::DestroyAllCreaturesRememberOwned => {
                    self.destroy_creatures_recording_graveyard(None, true, Some(item.controller));
                }
                Instruction::DestroyCreaturesRememberControllers => {
                    self.destroy_creatures_recording_controllers();
                }
                Instruction::ExileTargetsRememberControllers => {
                    self.exile_targets_remember_controllers(&item);
                }
                Instruction::DestroyTargetsRememberControllers => {
                    self.destroy_targets_remember_controllers(&item);
                }
                Instruction::CreateTokensForDestroyedCreatures(token)
                | Instruction::CreateTokensForRememberedControllers(token) => {
                    self.create_tokens_for_remembered_controllers(token);
                }
                Instruction::DestroyCreaturesWithoutKinds(excluded) => {
                    self.destroy_creatures_without_kinds(excluded);
                }
                Instruction::DestroyCreaturesByLegendaryStatus(legendary) => {
                    self.destroy_creatures_by_legendary_status(legendary);
                }
                Instruction::DestroyOtherDamagedCreatures => {
                    self.destroy_other_damaged_creatures(item.source.map(|source| source.object));
                }
                Instruction::PhaseOutAll(kinds) => self.phase_out_all(kinds),
                Instruction::PhaseOutChosenControlled { kinds, maximum } => {
                    let maximum =
                        u32::try_from(self.item_amount(maximum, &item)).unwrap_or(u32::MAX);
                    if maximum != 0
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::PhaseOutControlledPermanents { kinds, maximum },
                            PlayerSet::Controller,
                            evidence::cost(0).filter,
                            0,
                            None,
                        )
                    {
                        return;
                    }
                }
                Instruction::PhaseOut(subject) => {
                    let direct = self.keyword_subjects(&item, subject);
                    self.phase_out_batch(&direct);
                }
                Instruction::PhaseOutTargetWhileSourceControlled => {
                    self.phase_out_target_while_source_controlled(&item);
                }
                Instruction::PhaseOutTargetPlayerCreaturesUntilNextTurnEnd => {
                    self.phase_out_target_player_creatures_until_next_turn_end(&item);
                }
                Instruction::ReturnOwnGraveyardKindsToHand(kinds) => {
                    let cards = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            let id = id as CardId;
                            (object.zone == Zone::Graveyard
                                && object.owner == item.controller
                                && object.is_card()
                                && self.object_kinds(id, object) & kinds != 0)
                                .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    let events = self.move_objects_raw(&cards, Zone::Hand);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::ReturnOwnedGraveyardPermanentsOfKinds(kinds) => {
                    self.return_owned_graveyard_permanents(
                        &item,
                        kinds & crate::cards::PERMANENT_KINDS,
                        0,
                        false,
                        None,
                    );
                }
                Instruction::ReturnOwnedGraveyardNonlandPermanents
                | Instruction::ReturnOwnedGraveyardNonlandPermanentsAtMost(_) => {
                    let maximum = match instruction {
                        Instruction::ReturnOwnedGraveyardNonlandPermanentsAtMost(maximum) => {
                            Some(maximum)
                        }
                        _ => None,
                    };
                    self.return_owned_graveyard_permanents(
                        &item,
                        crate::cards::PERMANENT_KINDS,
                        2,
                        false,
                        maximum,
                    );
                }
                Instruction::ReturnOwnedGraveyardLandsTapped => {
                    self.return_owned_graveyard_permanents(&item, 2, 0, true, None);
                }
                Instruction::ExileGraveyardArrivalWithCounter(kind) => {
                    self.exile_graveyard_arrival_with_counter(&item, kind)
                }
                Instruction::ReturnGraveyardArrivalBatch { tapped } => {
                    self.return_graveyard_arrival_batch(&item, tapped);
                }
                Instruction::ChooseOwnGraveyardLandReturn { tapped }
                | Instruction::ChooseTargetPlayerGraveyardLandReturn { tapped }
                | Instruction::MayChooseAnyGraveyardLandReturn { tapped } => {
                    if self.start_graveyard_land_return(&item, tapped) {
                        return;
                    }
                }
                Instruction::SacrificeOtherCreaturesRememberGraveyard => {
                    self.sacrifice_other_creatures_remember_graveyard(&item);
                }
                Instruction::ReturnGraveyardCreaturesToOwnersExceptRemembered => {
                    self.return_graveyard_creatures_to_owners_except_remembered();
                }
                Instruction::ReturnGraveyardCreatures {
                    players,
                    maximum_mana_value,
                } => self.return_graveyard_creatures(&item, players, maximum_mana_value),
                Instruction::ExileTargetAndItsControllersSameNameTokens => {
                    self.exile_target_and_matching_tokens(&item)
                }
                Instruction::DestroyTargetNameGroup => self.destroy_target_name_group(&item),
                Instruction::ReturnPermanentsWithoutKinds(excluded) => {
                    self.return_permanents_without_kinds(excluded);
                }
                Instruction::ReturnBattlefield {
                    filters,
                    attacking,
                    players,
                } => self.return_battlefield_group(&item, filters, attacking, players, false),
                Instruction::ReturnBattlefieldCountOpposingControllers(filters) => {
                    self.return_battlefield_group(&item, filters, false, None, true);
                }
                Instruction::DamageBattlefield {
                    filters,
                    players,
                    amount,
                } => self.damage_battlefield_group(
                    &item,
                    filters,
                    players,
                    i128::from(amount),
                    None,
                    None,
                ),
                Instruction::DamageCreaturesWithKeyword { keyword, amount } => {
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount exhausted");
                    self.damage_permanents_matching(&item, amount, |game, id, _| {
                        game.is_creature(id) && game.keywords(id).contains(keyword)
                    });
                }
                Instruction::DamageBattlefieldScaled { filters, amount } => {
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount exhausted");
                    self.damage_battlefield_group(&item, filters, None, amount, None, None);
                }
                Instruction::DamageBattlefieldExceptSubtypeScaled {
                    filters,
                    excluded_subtype,
                    amount,
                } => {
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount exhausted");
                    self.damage_battlefield_group(
                        &item,
                        filters,
                        None,
                        amount,
                        Some(excluded_subtype),
                        None,
                    );
                }
                Instruction::DamageTargetExcessToController(amount) => {
                    self.damage_target_excess_to_controller(&item, amount);
                }
                Instruction::DamageBattlefieldAndTargets {
                    filters,
                    players,
                    amount,
                    target_amount,
                } => self.damage_battlefield_group(
                    &item,
                    filters,
                    players,
                    i128::from(amount),
                    None,
                    Some(target_amount),
                ),
                Instruction::DamageTargetAndTargetPlayersCreatures {
                    target_amount,
                    creature_amount,
                    excluded_kinds,
                } => self.damage_target_and_target_players_creatures(
                    &item,
                    target_amount,
                    creature_amount,
                    excluded_kinds,
                ),
                Instruction::DamagePlayersAndProtectedBattles { players, amount } => {
                    self.damage_players_and_protected_battles(&item, players, amount);
                }
                Instruction::DamageCreaturesExceptControlledTokens(amount) => {
                    self.damage_creatures_except_controlled_tokens(&item, amount);
                }
                Instruction::DamageNontokenCreatures(amount) => {
                    self.damage_nontoken_creatures(&item, amount);
                }
                Instruction::DamageCreaturesWithoutSubtypeAndPlaneswalkers { subtype, amount } => {
                    self.damage_creatures_without_subtype_and_planeswalkers(&item, subtype, amount);
                }
                Instruction::DamageCreaturesByOutlaw { outlaw, amount } => {
                    self.damage_creatures_by_outlaw(&item, outlaw, amount);
                }
                Instruction::DamageEachCreatureByDepartureManaValue => {
                    self.damage_each_creature_by_departure_mana_value(&item);
                }
                Instruction::DamageBattlefieldExceptSubtype {
                    filters,
                    excluded_subtype,
                    players,
                    amount,
                } => self.damage_battlefield_group(
                    &item,
                    filters,
                    players,
                    i128::from(amount),
                    Some(excluded_subtype),
                    None,
                ),
                Instruction::DrawMoved | Instruction::GainLifeMoved => {
                    let count = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .moved_count
                        .expect("result instruction requires a preceding group move");
                    if instruction == Instruction::DrawMoved {
                        self.draw_many(item.controller, u128::from(count));
                    } else {
                        self.gain_life(item.controller, i128::from(count));
                    }
                }
                Instruction::Connive { subject, amount } => {
                    self.start_connive(&item, subject, u32::from(amount))
                }
                Instruction::ConniveScaled { subject, amount } => {
                    let amount = u32::try_from(self.item_amount(amount, &item)).unwrap_or(u32::MAX);
                    self.start_connive(&item, subject, amount)
                }
                Instruction::GrantGraveyardCast(kind) => self.grant_graveyard_cast(&item, kind),
                Instruction::GrantSourceGraveyardCast => self.grant_source_graveyard_cast(&item),
                Instruction::GrantDepartedAdventureUntilNextTurn => {
                    self.grant_departed_adventure_until_next_turn(&item)
                }
                Instruction::GrantCreatureGraveyardCast => {
                    self.grant_creature_graveyard_cast(item.controller)
                }
                Instruction::SolveSource => self.solve_case(
                    item.source
                        .expect("instruction requires an object source")
                        .object,
                    item.controller,
                ),
                Instruction::ReduceSpellCostsOfKindsThisTurn { kinds, amount } => {
                    self.grant_kind_spell_reduction(item.controller, kinds, amount)
                }
                Instruction::ReduceNextSpellCostThisTurn(amount) => {
                    self.reduce_next_spell_cost(item.controller, amount)
                }
                Instruction::ReduceNextSubtypeSpellCostThisTurn { subtype, amount } => {
                    self.reduce_next_subtype_spell_cost(item.controller, subtype, amount);
                }
                Instruction::ReduceNextInstantSorceryCostThisTurn(value) => {
                    self.reduce_next_instant_sorcery_cost(
                        item.controller,
                        self.item_amount(value, &item),
                    );
                }
                Instruction::ReduceArtifactSpellCostsThisTurn(amount) => {
                    self.grant_artifact_spell_reduction(item.controller, amount)
                }
                Instruction::ReduceFaceDownSpellCostsThisTurn(amount) => {
                    self.grant_face_down_spell_reduction(item.controller, amount);
                }
                Instruction::ReduceColoredSpellCostsThisTurn { colors, amount } => {
                    let amount = self.item_amount(amount, &item);
                    self.grant_colored_spell_reduction(item.controller, colors, amount);
                }
                Instruction::NextRedOrGreenCreatureFreeThisTurn => {
                    self.grant_next_creature_free(item.controller)
                }
                Instruction::GrantFreeHandCastThisTurn => {
                    self.grant_free_hand_cast_this_turn(item.controller)
                }
                Instruction::GrantMilledPlay => self.grant_milled_play(item.controller),
                Instruction::ExileDiscardedWithStash => self.exile_discarded_with_stash(&item),
                Instruction::ExileHandDraw => self.exile_hand_draw(&item),
                Instruction::GrantExiledResultPlay { next_turn } => {
                    self.grant_exiled_result_play(item.controller, next_turn, None);
                }
                Instruction::GrantExiledResultLandPlayWhileExiled => {
                    self.grant_remembered_exile_land_play(item.controller);
                }
                Instruction::GrantRememberedExilePlayWhileExiled => {
                    self.grant_remembered_exile_permission(
                        item.controller,
                        ExilePlayExpiry::WhileExiled,
                        false,
                        false,
                        None,
                    );
                }
                Instruction::GrantExiledResultPlayWithFreeSubtype(subtype) => {
                    self.grant_exiled_result_play(item.controller, false, Some(subtype));
                }
                Instruction::GrantExiledResultSpellColorCount(count) => {
                    self.grant_remembered_exile_cast_color(
                        item.controller,
                        ExileCastColor::SpellColorCount(count),
                    );
                }
                Instruction::GrantExiledResultCastColor(condition) => {
                    self.grant_remembered_exile_cast_color(item.controller, condition);
                }
                Instruction::GrantExiledResultAnyColorPlayTo(beneficiary)
                | Instruction::GrantExiledResultAnyColorCastTo(beneficiary) => {
                    if let Some(player) = self.program_players(beneficiary, &item).next() {
                        self.grant_exiled_result_any_color_play(
                            player,
                            matches!(instruction, Instruction::GrantExiledResultAnyColorCastTo(_)),
                        );
                    }
                }
                Instruction::RememberSourceLinkedExiles => {
                    let linked = self.linked_exile_for_item(&item);
                    self.state.resolving.as_mut().unwrap().milled = linked;
                }
                Instruction::GrantExiledResultCastAfterCastingSpell => {
                    self.grant_remembered_exile_permission(
                        item.controller,
                        ExilePlayExpiry::WhileExiledAfterCastingSpell,
                        true,
                        false,
                        None,
                    );
                }
                Instruction::GrantExiledResultFlexiblePlay
                | Instruction::GrantExiledResultFlexibleCast => {
                    self.grant_exiled_result_flexible_play(
                        item.controller,
                        instruction == Instruction::GrantExiledResultFlexibleCast,
                    );
                }
                Instruction::GrantRememberedExileSpellAllowance
                | Instruction::GrantRememberedExilePlayAllowanceUntilNextEndStep => {
                    let play = instruction
                        == Instruction::GrantRememberedExilePlayAllowanceUntilNextEndStep;
                    let expiry = if play {
                        ExilePlayExpiry::StartOfNextEndStep(item.controller)
                    } else {
                        ExilePlayExpiry::EndOfNextTurn
                    };
                    let allowed = if play {
                        exile_allowances::AllowedUse::Play
                    } else {
                        exile_allowances::AllowedUse::InstantSorcery
                    };
                    self.grant_remembered_exile_allowance(&item, allowed, expiry, 1, false);
                }
                Instruction::GrantRememberedExileFreeCreatureAllowance => {
                    self.grant_remembered_exile_allowance(
                        &item,
                        exile_allowances::AllowedUse::FreeCreature,
                        ExilePlayExpiry::Turn(self.state.turn),
                        1,
                        false,
                    );
                }
                Instruction::GrantLinkedExileFreeCreatureAllowance => {
                    self.grant_linked_exile_free_creature_allowance(&item);
                }
                Instruction::GrantRememberedExileCastThenExile => {
                    self.grant_remembered_exile_allowance(
                        &item,
                        exile_allowances::AllowedUse::CastThenExile,
                        ExilePlayExpiry::Turn(self.state.turn),
                        1,
                        false,
                    );
                }
                Instruction::GrantRememberedPlayWhileSourceControlled => {
                    self.grant_remembered_exile_allowance(
                        &item,
                        exile_allowances::AllowedUse::Play,
                        ExilePlayExpiry::WhileSourceControlled,
                        1,
                        false,
                    );
                }
                Instruction::GrantLimitedExilePlays {
                    limit,
                    next_turn,
                    life_instead_of_mana,
                } => {
                    let expiry = if next_turn {
                        ExilePlayExpiry::EndOfNextTurn
                    } else {
                        ExilePlayExpiry::Turn(self.state.turn)
                    };
                    self.grant_remembered_exile_allowance(
                        &item,
                        exile_allowances::AllowedUse::Play,
                        expiry,
                        limit,
                        life_instead_of_mana,
                    );
                }
                Instruction::GrantExiledResultCastUntilEndOfNextTurn
                | Instruction::GrantExiledResultCastThisTurn => {
                    let expiry = if instruction == Instruction::GrantExiledResultCastThisTurn {
                        ExilePlayExpiry::Turn(self.state.turn)
                    } else {
                        ExilePlayExpiry::EndOfNextTurn
                    };
                    self.grant_remembered_exile_permission(
                        item.controller,
                        expiry,
                        true,
                        false,
                        None,
                    );
                }
                Instruction::GrantExiledResultFlexiblePlayUntilNextEndStep
                | Instruction::GrantExiledResultPlayUntilNextEndStep => {
                    self.grant_remembered_exile_permission(
                        item.controller,
                        ExilePlayExpiry::StartOfNextEndStep(item.controller),
                        false,
                        instruction == Instruction::GrantExiledResultFlexiblePlayUntilNextEndStep,
                        None,
                    );
                }
                Instruction::MayExileDiscardedPlay { .. } => {
                    let skip_to = resolution.pc;
                    if self.discarded_play_object(&item).is_some() {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                }
                Instruction::CastGraveyard {
                    kinds,
                    exile_instants_sorceries,
                } => {
                    self.offer_paid_graveyard_cast(&item, kinds, exile_instants_sorceries);
                    return;
                }
                Instruction::CastOwnedCounteredExileFree {
                    counter,
                    spell_kinds,
                } => {
                    self.offer_owned_countered_exile(item.controller, counter, spell_kinds);
                    return;
                }
                Instruction::CastRememberedExileOrHand {
                    spell_kinds,
                    maximum_mana_value,
                } => {
                    self.offer_remembered_exile_or_hand(
                        item.controller,
                        spell_kinds,
                        maximum_mana_value,
                    );
                    return;
                }
                Instruction::CastOwnedHandGraveyardExileFree(_) => {
                    self.offer_owned_hand_graveyard_exile_free(item.controller);
                    return;
                }
                Instruction::CastHandOrGraveyardFree {
                    spell_kinds,
                    maximum_casts,
                    total_mana_value,
                    exile_on_graveyard,
                } => {
                    self.offer_hand_or_graveyard_free_casts(
                        item.controller,
                        spell_kinds,
                        maximum_casts,
                        total_mana_value,
                        exile_on_graveyard,
                    );
                    return;
                }
                Instruction::CastOpponentGraveyardFreeThenExile => {
                    if self.offer_graveyard_free_cast_then_exile(
                        item.controller,
                        [item.controller.other()],
                        0,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::CastOneGraveyardFreeThenExile {
                    players,
                    spell_kinds,
                    maximum_mana_value,
                } => {
                    if self.offer_graveyard_free_cast_then_exile(
                        item.controller,
                        self.program_players(players, &item),
                        spell_kinds,
                        Some(maximum_mana_value),
                    ) {
                        return;
                    }
                }
                Instruction::CastTargetedGraveyardFree
                | Instruction::CastTargetedGraveyardFreeWithoutExile => {
                    let exile = instruction == Instruction::CastTargetedGraveyardFree;
                    if self.offer_targeted_graveyard_cast(&item, None, exile) {
                        return;
                    }
                }
                Instruction::CastTargetedGraveyardPaid {
                    spend_any_mana,
                    exile_on_graveyard,
                } => {
                    let paid = ResolutionPaidCast {
                        generic_reduction: 0,
                        kinds: u8::MAX,
                        exile_instants_sorceries: false,
                        bottom_on_graveyard: false,
                        spend_any_mana,
                    };
                    if self.offer_targeted_graveyard_cast(&item, Some(paid), exile_on_graveyard) {
                        return;
                    }
                }
                Instruction::ExileTargetLibraryTopCastFree {
                    amount,
                    maximum_casts,
                } => {
                    if self.exile_target_top_cast_free(&item, amount, maximum_casts) {
                        return;
                    }
                }
                Instruction::PlayRememberedExilePaid => {
                    let cards = self.state.resolving.as_ref().unwrap().milled.clone();
                    if !cards.is_empty() {
                        self.offer_cards_paid_cast(item.controller, Zone::Exile, cards, None);
                        self.state
                            .resolution_free_casts
                            .as_mut()
                            .unwrap()
                            .allow_lands = true;
                        return;
                    }
                }
                Instruction::ExileTopMayCastPaid | Instruction::ExileTopMayCastPaidFrom(_) => {
                    // The result is set only when a child cast commits.
                    self.state.resolving.as_mut().unwrap().moved_count = Some(0);
                    let library = match instruction {
                        Instruction::ExileTopMayCastPaidFrom(player) => {
                            self.program_players(player, &item).next()
                        }
                        _ => Some(item.controller),
                    };
                    if let Some(library) = library
                        && self.exile_top_offer_paid_cast(item.controller, library)
                    {
                        return;
                    }
                }
                Instruction::ExileTargetCopyCastPaid => {
                    self.state.resolving.as_mut().unwrap().moved_count = Some(0);
                    if self.exile_target_copy_offer_paid_cast(&item) {
                        return;
                    }
                }
                Instruction::ExileTargetCopyCastFree => {
                    if self.exile_target_copy_offer_free_cast(&item) {
                        return;
                    }
                }
                Instruction::ExileRandomGraveyardRemember(amount) => {
                    self.exile_random_graveyard_remember(item.controller, amount, CastFilter::Any);
                }
                Instruction::ExileRandomMatchingGraveyardRemember { filter, amount } => {
                    self.exile_random_graveyard_remember(item.controller, amount, filter);
                }
                Instruction::ExileRandomGraveyardCardLinked(filter) => {
                    self.exile_random_graveyard_card_linked(&item, filter);
                }
                Instruction::ExileTargetForLinkedCopy => self.exile_target_for_linked_copy(&item),
                Instruction::CopyRememberedCardMayCast { alternative } => {
                    if self.copy_remembered_card_may_cast(&item, alternative) {
                        return;
                    }
                }
                Instruction::CopyLinkedExileCardsCastFree => {
                    if self.copy_linked_exile_cards_cast_free(&item) {
                        return;
                    }
                }
                Instruction::CopyRememberedExileCastFree { excluded_kinds } => {
                    if self.choose_remembered_exile_to_copy(&item, excluded_kinds) {
                        return;
                    }
                }
                Instruction::ExileTargetCopyCastFreeRepeated(value) => {
                    if self.exile_target_copy_offer_repeated_free_cast(&item, value) {
                        return;
                    }
                }
                Instruction::ExileTargetsCopyCastFree => {
                    if self.exile_targets_copy_offer_free_cast(&item) {
                        return;
                    }
                }
                Instruction::ExileTargetsCopyCastPaid => {
                    if self.exile_targets_copy_offer_paid_cast(&item, None) {
                        return;
                    }
                }
                Instruction::IfOfferedCastDeclined { skip } => {
                    if self.state.resolving.as_ref().unwrap().moved_count == Some(0) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfOfferedCastCommitted { skip } => {
                    if self.state.resolving.as_ref().unwrap().moved_count == Some(1) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::AllowJaceLoyaltyAnytime => {
                    self.state.players[item.controller.index()].jace_loyalty_anytime = true;
                }
                Instruction::AddMountainManaTrigger => {
                    let bonus =
                        &mut self.state.players[item.controller.index()].mountain_mana_bonus;
                    *bonus = bonus
                        .checked_add(1)
                        .capacity("mountain mana trigger count exhausted");
                }
                Instruction::ExileEachLibraryTopCastFree => {
                    self.exile_each_top_cast_free(item.controller);
                    return;
                }
                Instruction::ExileEachLibraryThroughFirstNonlandCastFree => {
                    if self.offer_each_library_first_nonland_free_cast(item.controller) {
                        return;
                    }
                }
                Instruction::ExileRandomGraveyardPlayThisTurn => {
                    self.exile_random_graveyard_play(item.controller)
                }
                Instruction::ExileRandomHandCardRemember(players) => {
                    self.exile_random_hand_card_remember(players, &item);
                }
                Instruction::MayDeployRememberedExileLandOrCastFree => {
                    if self.offer_remembered_exile_land_or_free_cast(item.controller) {
                        return;
                    }
                }
                Instruction::CopyRandomGraveyardPermanentUntilNonland => {
                    self.stage_random_graveyard_copy(item.controller);
                }
                Instruction::CounterRelatedUnlessPayLife(amount) => {
                    if self.start_resolution_life(&item, i128::from(amount)) {
                        return;
                    }
                }
                Instruction::CounterUnlessPayCosts {
                    subject,
                    costs,
                    exile,
                } => {
                    if self.start_resolution_costs(
                        &item,
                        item.controller,
                        Some(subject),
                        costs,
                        exile,
                        0,
                    ) {
                        return;
                    }
                }
                Instruction::CounterUnlessPayScaled { amount, exile } => {
                    let generic = u32::try_from(self.item_amount(amount, &item))
                        .capacity("counter payment exhausted");
                    if self.start_resolution_payment(
                        &item,
                        ManaCost {
                            colored: [0; 6],
                            generic,
                        },
                        CounterSubject::Targets,
                        exile,
                        0,
                    ) {
                        return;
                    }
                }
                Instruction::CounterUnlessPay {
                    cost,
                    subject,
                    exile,
                    unpaid_skip,
                } => {
                    if self.start_resolution_payment(&item, cost, subject, exile, unpaid_skip) {
                        return;
                    }
                }
                Instruction::DrawDamageAmount => {
                    self.draw_many(
                        item.controller,
                        item.damage_event
                            .expect("damage-sized effect requires event")
                            .amount,
                    );
                }
                Instruction::DiscardThenReturnLand { tapped } => {
                    self.state.resolving.as_mut().unwrap().discards[item.controller.index()] = 1;
                    self.state.resolving.as_mut().unwrap().discard_after =
                        Some(discard_events::DiscardAfter::ReturnLandFromGraveyard {
                            player: item.controller,
                            tapped,
                        });
                }
                Instruction::DiscardThenPutLand {
                    players,
                    amount,
                    tapped,
                } => {
                    for player in self.program_players(players, &item) {
                        self.state.resolving.as_mut().unwrap().discards[player.index()] =
                            usize::from(amount);
                    }
                    self.state.resolving.as_mut().unwrap().discard_after =
                        Some(discard_events::DiscardAfter::ChooseLand {
                            player: item.controller,
                            tapped,
                        });
                }
                Instruction::DiscardHand(players) => {
                    for player in self.program_players(players, &item) {
                        self.state.resolving.as_mut().unwrap().discards[player.index()] =
                            self.hand_count(player);
                    }
                }
                Instruction::ReturnDiscardedByManaValue {
                    kinds,
                    minimum,
                    maximum,
                } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ReturnDiscardedByManaValue {
                            kinds,
                            minimum,
                            maximum,
                        },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        0,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::DiscardHandRememberCount(players)
                | Instruction::DiscardHandRememberCards(players) => {
                    let participants: Vec<_> = self.program_players(players, &item).collect();
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, object)| {
                            object.zone == Zone::Hand
                                && object.is_card()
                                && participants.contains(&object.owner)
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    // Reset before dispatch: a linked entry may pause the batch, and
                    // an empty hand must overwrite any earlier instruction result.
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.moved_count = Some(0);
                    let after = if matches!(instruction, Instruction::DiscardHandRememberCards(_)) {
                        resolution.remembered_objects = None;
                        discard_events::DiscardAfter::RememberActualCards
                    } else {
                        discard_events::DiscardAfter::RememberActual
                    };
                    self.discard_batch_with_after(&ids, None, Some(item.controller), Some(after));
                }
                Instruction::PutPlayerCountersWithSelf {
                    players,
                    kind,
                    amount,
                    effects,
                } => {
                    let players: Vec<_> = self.program_players(players, &item).collect();
                    let mut counters = [[0; 5]; 2];
                    let mut owned = Vec::new();
                    for player in players {
                        counters[player.index()][kind.index()] = amount;
                        for (index, effect) in effects.iter().enumerate() {
                            owned.push(replacements::SelfPlayerCounterReplacement {
                                origin_stack_id: item.id,
                                effect: u16::try_from(index).expect("self replacement index"),
                                player,
                                kind,
                                factor: effect.factor,
                                add: effect.add,
                                redirect_player: effect
                                    .redirect_to_opponent
                                    .then(|| player.other()),
                                redirect_kind: effect.redirect_kind,
                                split: effect.split,
                            });
                        }
                    }
                    self.effect_mixed_player_counters_with_self(
                        counters,
                        item.controller,
                        item.id,
                        owned,
                        replacements::ResumeMode::Program,
                    );
                }
                Instruction::DecreaseLeadingSpeed { players, minimum } => {
                    // Freeze qualifying recipients before changing either player's designation.
                    let players: Vec<_> = self
                        .program_players(players, &item)
                        .filter(|player| {
                            self.state.players[player.index()].speed
                                > self.state.players[player.other().index()].speed
                        })
                        .collect();
                    for player in players {
                        let speed = &mut self.state.players[player.index()].speed;
                        if *speed > minimum {
                            *speed -= 1;
                        }
                    }
                }
                Instruction::IncreaseSpeed => {
                    let StackKind::InherentRule {
                        rule: SourceLessRule::Speed,
                        ..
                    } = item.kind
                    else {
                        unreachable!()
                    };
                    // “Your speed” belongs to this packet's controller, including a copy.
                    let speed = &mut self.state.players[item.controller.index()].speed;
                    if *speed < 4 {
                        *speed += 1;
                    }
                }
                Instruction::ResolveRadiation => {
                    let StackKind::InherentRule {
                        rule: SourceLessRule::Radiation,
                        affected_player: player,
                    } = item.kind
                    else {
                        unreachable!()
                    };
                    let count = self.state.players[player.index()]
                        .player_counter(crate::cards::PlayerCounterKind::Rad);
                    let nonland = self.mill_radiation(player, count);
                    self.lose_life(player, i128::from(nonland));
                    if let Some(counters) = self.state.players[player.index()]
                        .other_player_counters
                        .as_mut()
                    {
                        let rad = &mut counters[crate::cards::PlayerCounterKind::Rad.index() - 1];
                        *rad = rad.saturating_sub(nonland);
                    }
                }
                Instruction::MillLifeEvent => {
                    let player = item.life_event.expect("saved life event").player;
                    self.mill_batch(&[player], MillAmount::LifeEvent, item.controller);
                }
                Instruction::DrawForGraveyardsAtLeast(minimum) => {
                    let count = [Player::P0, Player::P1]
                        .into_iter()
                        .filter(|&player| {
                            self.state
                                .objects
                                .iter()
                                .filter(|object| {
                                    object.owner == player
                                        && object.zone == Zone::Graveyard
                                        && object.is_card()
                                })
                                .count()
                                >= usize::from(minimum)
                        })
                        .count();
                    self.draw_many(item.controller, count as u128);
                }
                Instruction::Mill(players, amount) => {
                    let players: Vec<_> = self.program_players(players, &item).collect();
                    self.mill_batch(&players, amount, item.controller);
                }
                Instruction::DrawAndRepeatMillingIfSharedType => {
                    if self.milled_cards_share_type() {
                        let resolution = self.state.resolving.as_mut().unwrap();
                        let mill = resolution.pc.checked_sub(2).expect("preceding mill");
                        assert!(matches!(resolution.program[mill], Instruction::Mill(..)));
                        // Keep the next mill scheduled through any private draw
                        // or replacement choice. A successful test consumes at
                        // least two exact library cards into public zones.
                        resolution.pc = mill;
                        self.draw_many(item.controller, 1);
                    }
                }
                Instruction::MillThenReflexive { amount, ability } => {
                    let milled = self.mill_batch(
                        &[item.controller],
                        MillAmount::Fixed(amount),
                        item.controller,
                    );
                    if milled >= usize::from(amount) {
                        let item = self.state.resolving.as_ref().unwrap().item.clone();
                        self.queue_reflexive_objects(
                            &item,
                            ability,
                            item.reflexive_action_objects(),
                        );
                    }
                }
                Instruction::MayMill(_) | Instruction::MayMillAmount(_) => {
                    // CR701.17b forbids choosing to mill more than the library.
                    let amount = match instruction {
                        Instruction::MayMill(amount) => u128::from(amount),
                        Instruction::MayMillAmount(value) => self.item_amount(value, &item),
                        _ => unreachable!(),
                    };
                    let enough_cards = self.library_card_count(item.controller) as u128 >= amount;
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if !enough_cards {
                        resolution.pc += 1;
                    } else {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to: resolution.pc + 1,
                        };
                        return;
                    }
                }
                Instruction::SelectMilled(spec) => {
                    if self.start_milled_selection(spec) {
                        return;
                    }
                }
                Instruction::SelectTargetPlayerMilled(spec) => {
                    if let Some(player) = self.program_players(PlayerSet::Targeted, &item).next()
                        && self.start_milled_selection_for(player, spec)
                    {
                        return;
                    }
                }
                Instruction::LookTopLandThenMayGraveyard => {
                    if self.start_top_land_selection(&item, library_selection::TopLandStage::Hand) {
                        return;
                    }
                }
                Instruction::LookTopMayPutLandOntoBattlefieldElseHand => {
                    if self.start_top_land_selection(
                        &item,
                        library_selection::TopLandStage::BattlefieldOrHand,
                    ) {
                        return;
                    }
                }
                Instruction::LookTopOneToHandThenLandsTapped(amount) => {
                    if self.start_top_hand_then_lands(&item, amount) {
                        return;
                    }
                }
                Instruction::RefillEmptyLibraryFromGraveyard(amount) => {
                    if self.refill_empty_library_from_graveyard(&item, amount) {
                        return;
                    }
                }
                Instruction::CollectGraveyard => {
                    self.state.resolving.as_mut().unwrap().milled = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, object)| {
                            object.zone == Zone::Graveyard
                                && object.owner == item.controller
                                && object.is_card()
                        })
                        .map(|(id, object)| ObjectRef {
                            card: id as CardId,
                            generation: object.generation,
                        })
                        .collect();
                }
                Instruction::CastLibraryTopUpToAttackingPower(amount) => {
                    self.cast_library_by_attacking_power(&item, amount);
                    return;
                }
                Instruction::CastLibraryTopUpToSourcePower {
                    amount,
                    spell_kinds,
                } => {
                    self.cast_library_by_source_power(&item, amount, spell_kinds);
                    return;
                }
                Instruction::CastLibraryTopFree(amount) => {
                    if self.cast_library_top_free(item.controller, u128::from(amount), None) {
                        return;
                    }
                }
                Instruction::CastLibraryTopBelowManaValue(amount) => {
                    let amount = self.item_amount(amount, &item);
                    if self.cast_library_top_free(
                        item.controller,
                        amount,
                        u64::try_from(amount).ok(),
                    ) {
                        return;
                    }
                }
                Instruction::LookLibraryTopPlayFreeElseHand(maximum) => {
                    let maximum = self.item_amount(maximum, &item);
                    if self.look_library_top_play_free_else_hand(item.controller, maximum) {
                        return;
                    }
                }
                Instruction::CastFilteredHandFree(_) => {
                    self.offer_hand_free_cast(item.controller, u128::MAX, None, false);
                    return;
                }
                Instruction::CastAnyNumberFromHandFree => {
                    self.offer_any_number_from_hand_free(item.controller);
                    return;
                }
                Instruction::CastHandFreeSharingCastType => {
                    if self.offer_hand_free_cast_sharing_type(&item) {
                        return;
                    }
                }
                Instruction::RevealTopLandOrCastFor(cost) => {
                    if self.reveal_top_land_or_cast(&item, cost) {
                        return;
                    }
                }
                Instruction::RevealLibraryUntilMayCastFree(filter) => {
                    if self.reveal_library_until_cast(&item, filter) {
                        return;
                    }
                }
                Instruction::LookLibraryTopMayCastFreeOncePerTurn => {
                    if self.offer_library_top_free_once_per_turn(&item) {
                        return;
                    }
                }
                Instruction::CastHandFreeUpTo(maximum)
                | Instruction::CastHandPermanentFreeUpTo(maximum)
                | Instruction::CastHandPermanentFreeAtManaValue(maximum) => {
                    let permanent_spell_only =
                        !matches!(instruction, Instruction::CastHandFreeUpTo(_));
                    if permanent_spell_only {
                        self.state.resolving.as_mut().unwrap().moved_count = Some(0);
                    }
                    self.offer_hand_free_cast(
                        item.controller,
                        self.item_amount(maximum, &item),
                        None,
                        permanent_spell_only,
                    );
                    return;
                }
                Instruction::CastHandFreeUpToOfType {
                    maximum,
                    permanent_type,
                } => {
                    self.offer_hand_free_cast(
                        item.controller,
                        self.item_amount(maximum, &item),
                        Some(permanent_type),
                        false,
                    );
                    return;
                }
                Instruction::BottomLookedLibraryRandom => self.finish_library_cast_look(),
                Instruction::ControlTargetPlayerNextTurn
                | Instruction::ControlTargetPlayerNextCombat => {
                    let combat_only = instruction == Instruction::ControlTargetPlayerNextCombat;
                    for player in self
                        .program_players(PlayerSet::Targeted, &item)
                        .collect::<Vec<_>>()
                    {
                        self.schedule_player_control(player, item.controller, combat_only);
                    }
                }
                Instruction::ExileAllCreaturesRemember => self.exile_all_creatures_remember(),
                Instruction::ExileTargetsReplaceWithSharedTypes => {
                    self.start_exiled_type_replacements(&item);
                }
                Instruction::ExileTargetsRemember => {
                    let ids = item
                        .targets
                        .iter()
                        .filter(|bound| self.same_target_object(**bound))
                        .filter_map(|bound| bound.object.map(|object| object.card))
                        .collect::<Vec<_>>();
                    self.exile_cards_remember(&ids);
                }
                Instruction::IfTargetHasUnearth { skip } => {
                    if !item.targets.iter().any(|bound| {
                        self.same_target_object(*bound)
                            && bound
                                .object
                                .is_some_and(|object| self.permanent_has_unearth(object.card))
                    }) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::ExileAllCreaturesCount => self.exile_all_creatures_count(),
                Instruction::ExileColoredPermanentsAtMost(maximum) => {
                    let maximum = self.item_amount(maximum, &item);
                    let moves = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            (object.zone == Zone::Battlefield
                                && self.colors(id) != 0
                                && u128::from(self.object_mana_value(id)) <= maximum)
                                .then(|| self.entry_move(id, Zone::Exile, false))
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::MayDeployFromHandOrGraveyard { .. }
                | Instruction::MayDeployFromHandOrGraveyardAtMost { .. }
                | Instruction::MayDeployAttachmentToSource => {
                    let kind = match instruction {
                        Instruction::MayDeployFromHandOrGraveyard { filter, counter } => {
                            EffectChoiceKind::DeployFromHandOrGraveyard { filter, counter }
                        }
                        Instruction::MayDeployFromHandOrGraveyardAtMost {
                            filter,
                            maximum_mana_value,
                            counters,
                        } => EffectChoiceKind::DeployFromHandOrGraveyardAtMost {
                            filter,
                            maximum_mana_value: u64::try_from(
                                self.item_amount(maximum_mana_value, &item),
                            )
                            .unwrap_or(u64::MAX),
                            counters,
                        },
                        _ => EffectChoiceKind::DeployAttachmentToSource,
                    };
                    if self.start_effect_choice(
                        &item,
                        kind,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::DeployHandPermanents => {
                    self.start_controller_hand_permanent_deployment(&item, None, SearchFilter::Any);
                    return;
                }
                Instruction::DeployFilteredHandPermanents { maximum, filter } => {
                    if maximum != 0 {
                        self.start_controller_hand_permanent_deployment(
                            &item,
                            Some(maximum),
                            filter,
                        );
                        return;
                    }
                }
                Instruction::DeployControllerHandCreatures => {
                    self.start_controller_hand_creature_deployment(&item);
                    return;
                }
                Instruction::DeployHandCreaturesEach => {
                    self.start_hand_deployment();
                    return;
                }
                Instruction::ReturnExiledResultToHands => self.return_exiled_result_to_hands(),
                Instruction::PutRememberedExiledPermanentsOntoBattlefield => {
                    self.put_remembered_exiled_permanents_onto_battlefield()
                }
                Instruction::ExileDamagedLibraryUntilNonland => {
                    self.exile_damaged_library_until_nonland(&item)
                }
                Instruction::MayCounterSourceOtherwiseCast => {
                    if self.offer_source_counter_or_cast(&item) {
                        return;
                    }
                }
                Instruction::LookTargetHandMayDiscardThenDraw
                | Instruction::LookTargetHandMayDiscardNonland => {
                    let nonland_only =
                        matches!(instruction, Instruction::LookTargetHandMayDiscardNonland);
                    if self.start_private_hand_discard(&item, nonland_only) {
                        return;
                    }
                }
                Instruction::LookTargetHand | Instruction::LookEventPlayerHand => {
                    let players = if matches!(instruction, Instruction::LookEventPlayerHand) {
                        PlayerSet::EventPlayer
                    } else {
                        PlayerSet::Targeted
                    };
                    if self.start_private_hand_look(&item, players) {
                        return;
                    }
                }
                Instruction::RevealTargetHandDiscardOrMoveExileToGraveyard => {
                    if self.start_reveal_discard_or_move_exile(&item) {
                        return;
                    }
                }
                Instruction::LookTargetHandMayExileUntilSourceLeaves => {
                    if self.start_private_hand_exile_until_source_leaves(&item) {
                        return;
                    }
                }
                Instruction::TargetPlayerExilesHandCard => {
                    let victim = self.program_players(PlayerSet::Targeted, &item).next();
                    if victim
                        .is_some_and(|victim| self.start_player_exiles_hand_card(&item, victim))
                    {
                        return;
                    }
                }
                Instruction::ReturnToHandThenOwnerExilesCard => {
                    // The owner still makes the choice if this was a token or
                    // a replacement changed the destination of the permanent.
                    if let Some(id) = self
                        .keyword_subjects(&item, Subject::Targets)
                        .first()
                        .copied()
                    {
                        let owner = self.state.objects[id as usize].owner;
                        self.move_target_batch(&item.targets, Zone::Hand);
                        if self.start_player_exiles_hand_card(&item, owner) {
                            return;
                        }
                    }
                }
                Instruction::MayRevealHandSubtype { subtype, .. } => {
                    self.start_optional_hand_reveal(&item, subtype);
                    return;
                }
                Instruction::RevealHandSubtypeThenReflexive { subtype, ability } => {
                    self.start_reflexive_hand_reveal(&item, subtype, ability);
                    return;
                }
                Instruction::RevealTargetHandSubsetDiscard(amount) => {
                    if self.start_hand_subset_discard(&item, amount) {
                        return;
                    }
                }
                Instruction::ExileUntilNonlandCastOrHand { maximum_mana_value } => {
                    if self.start_exile_until_nonland_cast_or_hand(&item, |_| {
                        maximum_mana_value.checked_add(1)
                    }) {
                        return;
                    }
                }
                Instruction::ExileUntilNonlandsCastOneThenHand {
                    count,
                    maximum_mana_value,
                } => {
                    if self.start_exile_nonlands_cast_one_then_hand(
                        item.controller,
                        count,
                        maximum_mana_value,
                    ) {
                        return;
                    }
                }
                Instruction::ExileTargetLibraryUntilNonlandCastFree => {
                    if let Some(library) = self.program_players(PlayerSet::Targeted, &item).next()
                        && self.start_exile_until_nonland_cast(&item, library, |_| None, false)
                    {
                        return;
                    }
                }
                Instruction::ExileUntilNonlandCastBelowOrHand(value) => {
                    if self.start_exile_until_nonland_cast_or_hand(&item, |game| {
                        u64::try_from(game.item_amount(value, &item)).ok()
                    }) {
                        return;
                    }
                }
                Instruction::MayDiscardNonlandReflexive(ability)
                | Instruction::MayDiscardAnyReflexive(ability) => {
                    let any_number = matches!(instruction, Instruction::MayDiscardAnyReflexive(_));
                    self.start_optional_reflexive_discard(&item, ability, any_number, None);
                    return;
                }
                Instruction::MayDiscardOneNonlandReflexive(ability) => {
                    if self.start_optional_reflexive_discard(
                        &item,
                        ability,
                        false,
                        Some(crate::cards::SearchFilter::Nonland),
                    ) {
                        return;
                    }
                }
                Instruction::MayDiscardMatchingReflexive { filter, ability } => {
                    if self.start_optional_reflexive_discard(&item, ability, true, Some(filter)) {
                        return;
                    }
                }
                Instruction::RevealTargetHandMayExileLinked => {
                    if self.start_optional_revealed_hand_link(&item) {
                        return;
                    }
                }
                Instruction::CreateSizedTokensForLinkedExileOwners { token } => {
                    self.create_sized_tokens_for_linked_exile_owners(&item, token);
                }
                Instruction::ExileDamageEventLibraryCastFree => {
                    if self.exile_damage_event_library_cast_free(&item) {
                        return;
                    }
                }
                Instruction::ExileTargetTopPlayFree(amount) => {
                    let amount = self.item_amount(amount, &item);
                    if let Some(player) = self.program_players(PlayerSet::Targeted, &item).next()
                        && self.exile_top_offer_free_cast(item.controller, player, amount, None, 0)
                    {
                        self.state
                            .resolution_free_casts
                            .as_mut()
                            .unwrap()
                            .allow_lands = true;
                        return;
                    }
                }
                Instruction::ExileTopCastFree { amount, kinds } => {
                    let amount = self.item_amount(amount, &item);
                    if self.exile_top_offer_free_cast(
                        item.controller,
                        item.controller,
                        amount,
                        None,
                        kinds,
                    ) {
                        return;
                    }
                }
                Instruction::RevealTargetHandExileLinked => {
                    if self.start_revealed_hand_exile_linked(&item) {
                        return;
                    }
                }
                Instruction::RevealOpponentHandExileUntilSourceLeaves { kinds } => {
                    if self.start_revealed_hand_kind_choice(
                        &item,
                        hand_choices::HandChoiceKind::ExileRevealedKindsUntilSourceLeaves { kinds },
                    ) {
                        return;
                    }
                }
                Instruction::RevealTargetHandExileExceptKindsUntilSourceLeaves { excluded } => {
                    if self.start_revealed_hand_kind_choice(
                        &item,
                        hand_choices::HandChoiceKind::ExileRevealedExceptKindsUntilSourceLeaves {
                            excluded,
                        },
                    ) {
                        return;
                    }
                }
                Instruction::RevealTargetHandExileUntilSourceLeaves => {
                    if self.start_revealed_hand_exile(&item) {
                        return;
                    }
                }
                Instruction::RevealTargetHandChoose { kinds, .. }
                | Instruction::ExileFromRevealedHandAndGraveyard { kinds }
                | Instruction::RevealTargetHandMayDiscard { kinds, .. } => {
                    let kind = match instruction {
                        Instruction::RevealTargetHandChoose { exile: true, .. } => {
                            hand_choices::HandChoiceKind::ExileRevealedKinds { kinds }
                        }
                        Instruction::ExileFromRevealedHandAndGraveyard { .. } => {
                            hand_choices::HandChoiceKind::ExileHandThenGraveyard {
                                kinds,
                                zone: Zone::Hand,
                            }
                        }
                        Instruction::RevealTargetHandMayDiscard { .. } => {
                            hand_choices::HandChoiceKind::MayDiscardRevealedKinds { kinds }
                        }
                        _ => hand_choices::HandChoiceKind::DiscardRevealedKinds { kinds },
                    };
                    if self.start_revealed_hand_kind_choice(&item, kind) {
                        return;
                    }
                }
                Instruction::LookTargetHandMayExileNonlandWithPlaySurcharge(surcharge) => {
                    if self.start_private_hand_exile_nonland_with_play_surcharge(&item, surcharge) {
                        return;
                    }
                }
                Instruction::LookTargetHandMayExileNonlandThenVictimDraw => {
                    if self.start_private_hand_exile_nonland(
                        &item,
                        hand_choices::HandChoiceKind::LookMayExileNonlandThenVictimDraw,
                    ) {
                        return;
                    }
                }
                Instruction::RevealTargetHandExileNonland
                | Instruction::ExileNonlandFromRevealedHandOrGraveyard
                | Instruction::RevealTargetHandExileNonlandRemember
                | Instruction::RevealTargetHandMayDiscardNonland { .. }
                | Instruction::RevealDamagedPlayerHandExileNonland
                | Instruction::RevealTargetHandExileNonlandCastIfGift
                | Instruction::RevealTargetHandExileNonlandReward { .. } => {
                    let kind = match instruction {
                        Instruction::ExileNonlandFromRevealedHandOrGraveyard => {
                            hand_choices::HandChoiceKind::ExileNonlandFromHandOrGraveyard
                        }
                        Instruction::RevealTargetHandExileNonlandRemember => {
                            self.state.resolving.as_mut().unwrap().milled.clear();
                            hand_choices::HandChoiceKind::ExileRevealedNonlandRemember
                        }
                        Instruction::RevealTargetHandExileNonlandReward { maximum, token } => {
                            hand_choices::HandChoiceKind::ExileRevealedNonlandReward {
                                maximum,
                                token,
                            }
                        }
                        Instruction::RevealTargetHandExileNonlandCastIfGift
                            if item.gift_context().is_some() =>
                        {
                            hand_choices::HandChoiceKind::ExileRevealedNonlandCast
                        }
                        Instruction::RevealTargetHandMayDiscardNonland { .. } => {
                            hand_choices::HandChoiceKind::MayDiscardRevealedNonland
                        }
                        _ => hand_choices::HandChoiceKind::ExileRevealedNonland,
                    };
                    let players = if instruction == Instruction::RevealDamagedPlayerHandExileNonland
                    {
                        PlayerSet::DamagedPlayer
                    } else {
                        PlayerSet::Targeted
                    };
                    let victim = self.program_players(players, &item).next();
                    if let Some(victim) = victim
                        && self.start_revealed_hand_nonland_choice(&item, victim, kind)
                    {
                        return;
                    }
                }
                Instruction::RevealHandDiscard { .. }
                | Instruction::RevealHandDiscardAtMost { .. }
                | Instruction::RevealHandDiscardAtLeast { .. } => {
                    let (excluded_kinds, minimum, maximum) = match instruction {
                        Instruction::RevealHandDiscard { excluded_kinds } => {
                            (excluded_kinds, 0, None)
                        }
                        Instruction::RevealHandDiscardAtMost {
                            excluded_kinds,
                            maximum,
                        } => (excluded_kinds, 0, Some(maximum)),
                        Instruction::RevealHandDiscardAtLeast { minimum } => (0, minimum, None),
                        _ => unreachable!(),
                    };
                    let Some(victim) = self.program_players(PlayerSet::Targeted, &item).next()
                    else {
                        continue;
                    };
                    let hand: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, object)| {
                            object.zone == Zone::Hand && object.owner == victim && object.is_card()
                        })
                        .map(|(id, _)| self.object_ref(id as CardId))
                        .collect();
                    for reference in &hand {
                        self.remember_public_hand(*reference);
                    }
                    if hand.iter().any(|reference| {
                        self.revealed_discard_eligible(
                            reference.card,
                            excluded_kinds,
                            minimum,
                            maximum,
                        )
                    }) {
                        self.state.pending = Pending::RevealedDiscard {
                            player: item.controller,
                            victim,
                            excluded_kinds,
                            minimum,
                            maximum,
                        };
                        return;
                    }
                }
                Instruction::DestroyLoseManaValue => {
                    let loss: u64 = item
                        .targets
                        .iter()
                        .filter_map(|bound| {
                            if !self.same_target_object(*bound) {
                                return None;
                            }
                            if let Target::Card(id) = bound.target {
                                Some(self.object_mana_value(id))
                            } else {
                                None
                            }
                        })
                        .sum();
                    self.destroy_targets_outcome(&item.targets);
                    self.lose_life(item.controller, i128::from(loss));
                }
                Instruction::RecoverMilled(filter)
                | Instruction::RecoverMilledOrSkip { filter, .. } => {
                    if self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .milled
                        .iter()
                        .any(|&object| self.can_recover_milled(item.controller, filter, object))
                    {
                        self.state.pending = Pending::RecoverMilled {
                            player: item.controller,
                            filter,
                        };
                        return;
                    }
                }
                Instruction::TapAttachmentEventRecipient => {
                    if let Some(event) = item.attachment_trigger.as_ref()
                        && self.on_battlefield(event.recipient.card)
                        && self.object_ref(event.recipient.card) == event.recipient
                    {
                        self.tap_objects_as(item.controller, &[event.recipient.card]);
                    }
                }
                Instruction::TapAttached | Instruction::UntapAttached => {
                    if let Some(id) = self.attached_permanent(&item) {
                        if instruction == Instruction::UntapAttached {
                            self.untap_objects(&[id], untap_rules::UntapCause::Effect);
                        } else {
                            self.tap_objects_as(item.controller, &[id]);
                        }
                    }
                }
                Instruction::AttachEquipmentToAttached { group } => {
                    if self.attach_selected_equipment_to_attached(&item, group) {
                        return;
                    }
                }
                Instruction::MayAttachControlledEquipment {
                    recipient,
                    required_subtype,
                } => {
                    if self.may_attach_controlled_equipment(
                        &item,
                        recipient,
                        return_attachment::ControlledEquipmentSelection::One(required_subtype),
                    ) {
                        return;
                    }
                }
                Instruction::MayAttachAnyControlledEquipment { recipient } => {
                    if self.may_attach_controlled_equipment(
                        &item,
                        recipient,
                        return_attachment::ControlledEquipmentSelection::Any,
                    ) {
                        return;
                    }
                }
                Instruction::AttachAnyEquipmentToChosenSubtype(subtype) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ControlledAttachmentRecipient(subtype),
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::MayAttachEquipmentToRememberedEntrants => {
                    if self.start_entrant_equipment_choices(&item) {
                        return;
                    }
                }
                Instruction::MayAttachOneEquipmentToRememberedEntrant => {
                    if self.start_single_entrant_equipment_choice(&item) {
                        return;
                    }
                }
                Instruction::MayAttachControlledEquipmentUntilNextEndStep {
                    recipient,
                    ability,
                } => {
                    if self.may_attach_controlled_equipment(
                        &item,
                        recipient,
                        return_attachment::ControlledEquipmentSelection::UntilNextEndStep(ability),
                    ) {
                        return;
                    }
                }
                Instruction::AttachPriorSourceEquipment { recipient } => {
                    if self.attach_prior_source_equipment(&item, recipient) {
                        return;
                    }
                }
                Instruction::AttachEventEquipmentToSource => {
                    if let Some((recipient, equipment)) = self.event_equipment_for_source(&item)
                        && self.order_equipment_attachments(&item, recipient, equipment)
                    {
                        return;
                    }
                }
                Instruction::MayAttachReflexiveEquipment { recipient_subtype } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ReflexiveEquipmentRecipient {
                            subtype: recipient_subtype,
                        },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::AttachEquipmentGroupsReflexive {
                    equipment,
                    recipient,
                    ability,
                } => {
                    if self.attach_groups_reflexive(&item, equipment, recipient, ability) {
                        return;
                    }
                }
                Instruction::MayDestroyAttachedEquipment { recipient } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::AttachedEquipmentToDestroy { recipient },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::MayIfTargetIsEquipped { group, skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if self
                        .equipment_attached_to_target_group(&item, group)
                        .next()
                        .is_some()
                    {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::DestroyAllEquipmentAttachedToTarget { group } => {
                    let equipment: Vec<_> = self
                        .equipment_attached_to_target_group(&item, group)
                        .collect();
                    self.destroy_objects_outcome(equipment);
                }
                Instruction::AttachEquipmentByGroups {
                    equipment,
                    recipient,
                } => {
                    let first = item
                        .targets
                        .iter()
                        .find(|bound| bound.group == equipment)
                        .and_then(|bound| bound.object);
                    let second = item
                        .targets
                        .iter()
                        .find(|bound| bound.group == recipient)
                        .and_then(|bound| bound.object);
                    if let (Some(first), Some(second)) = (first, second) {
                        self.attach_equipment(first, second);
                    }
                }
                Instruction::GainClassLevel(level) => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        let object = &mut self.state.objects[item
                            .source
                            .expect("instruction requires an object source")
                            .object
                            .card
                            as usize];
                        let changed = object.class_level != level;
                        object.class_level = level;
                        if changed {
                            let source = self.object_view(item.source.expect("class source").id);
                            for (index, ability) in source.trigger_templates() {
                                if ability.condition.event()
                                    == TriggerCondition::BecomesClassLevel(level)
                                {
                                    self.queue_trigger(&source, index);
                                }
                            }
                        }
                    }
                }
                Instruction::AttachSourceReflexive { ability } => {
                    if let Some(target) = item.targets.iter().find_map(|bound| bound.object) {
                        let source = item.source.expect("equipment ability has a source").object;
                        if self.equipment_can_attach(source, target)
                            && self.state.objects[source.card as usize].attached_to != Some(target)
                            && self.attach_equipment(source, target)
                        {
                            self.queue_reflexive(&item, ability, Some(target));
                        }
                    }
                }
                Instruction::AttachSourceToEntering => {
                    if let Some(target) = item.entering_object {
                        let source = item.source.expect("equipment ability has a source").object;
                        self.attach_equipment(source, target);
                    }
                }
                Instruction::AttachTargetEquipmentToEntering => {
                    if let Some(recipient) = item.entering_object
                        && let Some(equipment) = item
                            .targets
                            .iter()
                            .filter(|&&bound| self.same_target_object(bound))
                            .find_map(|bound| bound.object)
                    {
                        self.attach_equipment(equipment, recipient);
                    }
                }
                Instruction::ExileAttached => {
                    if let Some(target) = self.attached_permanent(&item) {
                        self.move_object(target, Zone::Exile);
                    }
                }
                Instruction::GrowAttachedByAbilityResolutions => {
                    self.grow_attached_by_ability_resolutions(&item)
                }
                Instruction::UnattachEnchantedEquipment => {
                    if let Some(id) = self.attached_permanent(&item)
                        && ability_world::CharacteristicWorld::is_equipment(self, id)
                        && self.unattach(self.object_ref(id))
                    {
                        self.refresh_controllers();
                    }
                }
                Instruction::UnattachSource => {
                    if let Some(source) = item.source
                        && self.unattach(source.object)
                    {
                        self.refresh_controllers();
                    }
                }
                Instruction::AttachSource
                | Instruction::EquipPlaneswalker
                | Instruction::ReconfigureAttach => {
                    if let Some(target) = item.targets.iter().find_map(|bound| bound.object) {
                        let source = item.source.expect("equip ability source").object;
                        if matches!(instruction, Instruction::EquipPlaneswalker) {
                            self.equip_planeswalker(source, target);
                        } else {
                            self.attach_equipment(source, target);
                        }
                    }
                }
                Instruction::MayAttachSource { recipient, skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if self.new_source_attachment_pair(&item, recipient).is_some() {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::MayMoveAttachmentByGroups {
                    attachment,
                    recipient,
                } => {
                    let skip_to = resolution.pc;
                    if self
                        .attachment_move_pair(&item, attachment, recipient)
                        .is_some()
                    {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                }
                Instruction::AttachSourceToControlledCreature => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::EquipmentRecipient,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::EnsureJaceToken => self.ensure_jace_token(item.controller),
                Instruction::EmpowerJace(amount) => {
                    if self.empower_jace(&item, u64::from(amount)) {
                        return;
                    }
                }
                Instruction::EmpowerJaceScaled(amount) => {
                    let amount = u64::try_from(self.item_amount(amount, &item))
                        .capacity("empower counter amount exhausted");
                    if self.empower_jace(&item, amount) {
                        return;
                    }
                }
                Instruction::EnsureGoblinArmy | Instruction::EnsureGoblinArmyFor(_) => {
                    let players = match instruction {
                        Instruction::EnsureGoblinArmyFor(players) => players,
                        _ => PlayerSet::Controller,
                    };
                    let recipients: Vec<_> = self.program_players(players, &item).collect();
                    assert!(recipients.len() <= 1, "one amassing player per instruction");
                    if let Some(player) = recipients.first().copied() {
                        self.ensure_goblin_army(player);
                    }
                }
                Instruction::AmassGoblins(amount) | Instruction::AmassGoblinsThenAttach(amount) => {
                    if self.amass_goblins_for(&item, item.controller, u64::from(amount)) {
                        return;
                    }
                }
                Instruction::AmassGoblinsScaled { player, amount } => {
                    let amount = u64::try_from(self.item_amount(amount, &item))
                        .capacity("amass counter amount exhausted");
                    let recipients: Vec<_> = self.program_players(player, &item).collect();
                    assert!(recipients.len() <= 1, "one amassing player per instruction");
                    if let Some(player) = recipients.first().copied()
                        && self.amass_goblins_for(&item, player, amount)
                    {
                        return;
                    }
                }
                Instruction::DrawIfTargetLegendaryKind(kinds) => {
                    let matches = self.state.resolving.as_ref().is_some_and(|r| {
                        r.target_card_facts().iter().any(|f| {
                            f.group == r.target_group && f.legendary && f.kinds & kinds != 0
                        })
                    });
                    if matches {
                        self.draw_many(item.controller, 1);
                    }
                }
                Instruction::DrawTargetControllerIfNotAttacking => {
                    let player = self.state.resolving.as_ref().and_then(|r| {
                        r.target_card_facts()
                            .iter()
                            .find(|f| f.group == r.target_group && !f.attacking)
                            .map(|f| f.controller)
                    });
                    if let Some(player) = player {
                        self.draw_many(player, 1);
                    }
                }
                Instruction::DrawTargetControllerIfUndamaged(amount) => {
                    let player = self.state.resolving.as_ref().and_then(|r| {
                        r.target_card_facts()
                            .iter()
                            .find(|f| f.group == r.target_group && !f.damaged)
                            .map(|f| f.controller)
                    });
                    if let Some(player) = player {
                        self.draw_many(player, amount.into());
                    }
                }
                Instruction::DrawIfTargetController => {
                    if self
                        .program_players(PlayerSet::TargetController, &item)
                        .any(|player| player == item.controller)
                    {
                        self.draw_many(item.controller, 1);
                    }
                }
                Instruction::DestroyAllOfChosenPermanentType(types) => {
                    assert!(!types.is_empty(), "empty resolution permanent type choice");
                    self.state.pending = Pending::ResolutionPermanentType {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::ChooseNumberEachPlayerSacrificesCreatures { minimum, maximum } => {
                    assert!(minimum <= maximum, "empty creature sacrifice number range");
                    self.state.pending = Pending::SacrificeNumber {
                        player: item.controller,
                        minimum,
                        maximum,
                    };
                    return;
                }
                Instruction::EachPlayerSacrificesCreatures(amount) => {
                    if self.start_each_player_creature_sacrifice(&item, amount) {
                        return;
                    }
                }
                Instruction::ExileGraveyardCardsThenSkip { amount, skip } => {
                    if self.start_mandatory_graveyard_exile(&item, amount) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                        return;
                    }
                }
                Instruction::ChooseNumberDestroyPowerAtLeast { minimum, maximum } => {
                    assert!(minimum <= maximum, "empty resolution number range");
                    self.state.pending = Pending::PowerThreshold {
                        player: item.controller,
                        minimum,
                        maximum,
                    };
                    return;
                }
                Instruction::DestroyCreaturesWithPowerAtLeast(minimum) => {
                    self.destroy_creatures_by_power(|power| power >= i128::from(minimum));
                }
                Instruction::DestroyCreaturesWithPowerAtMost(maximum) => {
                    self.destroy_creatures_by_power(|power| power <= i128::from(maximum));
                }
                Instruction::ChooseCardType => {
                    if let Some(facts) = self.state.resolving.as_mut().unwrap().facts.as_mut() {
                        facts.card_type = None;
                    }
                    self.state.pending = Pending::ResolutionCardType {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::ChooseColor => {
                    self.state.resolving.as_mut().unwrap().chosen_color = None;
                    self.state.pending = Pending::ResolutionColor {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::ChooseSourceColorAndHexproof => {
                    if item.source.is_some_and(|source| {
                        self.on_battlefield(source.id)
                            && self.object_ref(source.id) == source.object
                    }) {
                        self.state.pending = Pending::ResolutionColor {
                            player: item.controller,
                        };
                        return;
                    }
                }
                Instruction::ChooseGrantKeywords { choices, .. }
                | Instruction::ChooseGrantKeywordsToSourceAndTargets(choices) => {
                    let subject = match instruction {
                        Instruction::ChooseGrantKeywords { subject, .. } => subject,
                        _ => Subject::Targets,
                    };
                    let mut recipients: Vec<_> = self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .map(|id| self.object_ref(id))
                        .collect();
                    if matches!(
                        instruction,
                        Instruction::ChooseGrantKeywordsToSourceAndTargets(_)
                    ) && let Some(id) = self.exact_source_in_zone(&item, TargetZone::Battlefield)
                    {
                        let source = self.object_ref(id);
                        if !recipients.contains(&source) {
                            recipients.push(source);
                        }
                    }
                    if !recipients.is_empty() {
                        assert!(!choices.is_empty() && u16::try_from(choices.len()).is_ok());
                        self.state.pending = Pending::KeywordChoice {
                            player: item.controller,
                            recipients: Box::new(recipients),
                            choices,
                        };
                        return;
                    }
                }
                Instruction::ChooseSourceCounterKind(choices) => {
                    if let Some(source) = item.source.filter(|source| {
                        self.on_battlefield(source.id)
                            && self.object_ref(source.id) == source.object
                    }) {
                        assert!(!choices.is_empty(), "counter kind choice must have options");
                        self.state.pending = Pending::SourceCounterKind {
                            player: item.controller,
                            source: source.object,
                            choices,
                        };
                        return;
                    }
                }
                Instruction::ChooseTargetCounterKindToPut(choice) => {
                    let group = self.state.resolving.as_ref().unwrap().target_group;
                    if let Some(target) = item.targets.iter().find_map(|&bound| {
                        let object = bound.object?;
                        (bound.group == group
                            && self.same_target_object(bound)
                            && self.on_battlefield(object.card))
                        .then_some(object)
                    }) {
                        assert!(
                            !choice.options.is_empty(),
                            "counter kind choice must have options"
                        );
                        self.state.pending = Pending::TargetCounterKindToPut {
                            player: item.controller,
                            target,
                            choice,
                        };
                        return;
                    }
                }
                Instruction::AdjustEachTargetCounterKind => {
                    if self.begin_target_counter_adjustments(&item) {
                        return;
                    }
                }
                Instruction::ChooseTargetExistingCounterKindToPut => {
                    if let Some(target) = item.targets.iter().find_map(|&bound| {
                        let object = bound.object?;
                        (self.same_target_object(bound)
                            && self.on_battlefield(object.card)
                            && CounterKind::ALL
                                .iter()
                                .any(|&kind| self.counter_count(object.card, kind) > 0))
                        .then_some(object)
                    }) {
                        self.state.pending = Pending::TargetExistingCounterKindToPut {
                            player: item.controller,
                            target,
                        };
                        return;
                    }
                }
                Instruction::CreateTokenChoice(tokens) => {
                    self.state.pending = Pending::TokenChoice {
                        player: item.controller,
                        tokens,
                    };
                    return;
                }
                Instruction::ExileHandCardCopy => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::HandExileCopy,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::TargetStatsUntilNextTurn { power, toughness } => {
                    self.target_stats_until_next_turn(
                        &item,
                        i128::from(power),
                        i128::from(toughness),
                    );
                }
                Instruction::TargetStatsScaledUntilNextTurn {
                    amount,
                    power,
                    toughness,
                } => {
                    let value = i128::try_from(self.item_amount(amount, &item))
                        .capacity("temporary stat amount exhausted");
                    self.target_stats_until_next_turn(
                        &item,
                        value
                            .checked_mul(i128::from(power))
                            .capacity("temporary power exhausted"),
                        value
                            .checked_mul(i128::from(toughness))
                            .capacity("temporary toughness exhausted"),
                    );
                }
                Instruction::CreatureStatsUntilNextTurn {
                    filter,
                    power,
                    toughness,
                } => {
                    self.creature_stats_until_next_turn(&item, filter, power, toughness);
                }
                Instruction::CreateTokenIfControllerSacrificed(token) => {
                    if self.state.resolving.as_ref().unwrap().moved_count == Some(1) {
                        self.create_tokens(item.controller, token, 1, false);
                    }
                }
                Instruction::MayBlightCopyAttacking => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::BlightCost(1),
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .choice
                            .as_mut()
                            .unwrap()
                            .blight_copy_attacking = true;
                        return;
                    }
                }
                Instruction::ChooseObjects {
                    kind,
                    players,
                    filter,
                    amount,
                    optional_skip,
                } => {
                    if self.start_effect_choice(&item, kind, players, filter, amount, optional_skip)
                    {
                        return;
                    }
                }
                Instruction::MaySacrificeOrLoseLife {
                    players,
                    filter,
                    life,
                } => {
                    let mut affected = [false; 2];
                    for player in self.program_players(players, &item) {
                        affected[player.index()] = true;
                    }
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::SacrificeUnlessLoseLife { affected, life },
                        players,
                        filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::SacrificeScaled {
                    players,
                    filter,
                    amount,
                } => {
                    if self.start_scaled_sacrifice(&item, players, filter, amount, false) {
                        return;
                    }
                }
                Instruction::Exploit => {
                    if self.start_exploit(&item) {
                        return;
                    }
                }
                Instruction::MaySacrificeForGrantedReflexive { filter, .. } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::Sacrifice,
                        PlayerSet::Controller,
                        filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::MaySacrificeForManaValue { filter, skip } => {
                    self.state.resolving.as_mut().unwrap().sacrificed_mana_value = None;
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::Sacrifice,
                        PlayerSet::Controller,
                        filter,
                        1,
                        Some(skip),
                    ) {
                        return;
                    }
                }
                Instruction::MaySacrificeRememberCardTypes { filter, skip } => {
                    if let Some(facts) = &mut self.state.resolving.as_mut().unwrap().facts {
                        facts.sacrificed_card_types = None;
                    }
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::Sacrifice,
                        PlayerSet::Controller,
                        filter,
                        1,
                        Some(skip),
                    ) {
                        return;
                    }
                }
                Instruction::MaySacrificeMatchingTargetCardType { skip } => {
                    let kinds = item
                        .targets
                        .first()
                        .and_then(|target| target.object)
                        .filter(|object| self.object_ref(object.card) == *object)
                        .map_or(0, |object| self.current_kinds(object.card));
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::SacrificeMatchingCardTypes(kinds),
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(skip),
                    ) {
                        return;
                    }
                }
                Instruction::NextEntryCohortCopiesTarget { kinds } => {
                    if let Some(id) = item.targets.iter().find_map(|bound| match bound.target {
                        Target::Card(id) if self.same_target_object(*bound) => Some(id),
                        _ => None,
                    }) {
                        self.register_next_entry_copy(self.object_ref(id), kinds);
                    }
                }
                Instruction::NextEnchantmentCreatureEntryCounters(amount) => {
                    let counters = &mut self
                        .state
                        .roles
                        .get_or_insert_default()
                        .next_enchantment_creature_entry_counters[item.controller.index()];
                    *counters = counters
                        .checked_add(u64::from(amount))
                        .capacity("next entry counter quantity exhausted");
                }
                Instruction::OpponentMaySacrificeMatchingCardType { .. } => {
                    let card_types = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .facts
                        .as_mut()
                        .and_then(|facts| facts.sacrificed_card_types.take());
                    if let Some(card_types) = card_types
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::SacrificeMatchingCardTypes(card_types),
                            PlayerSet::Opponent,
                            evidence::cost(0).filter,
                            1,
                            Some(0),
                        )
                    {
                        return;
                    }
                }
                Instruction::OpponentsSacrificeMatchingPaidCardTypes => {
                    if let Some((kinds, _)) = item
                        .paid_additional_cost
                        .as_ref()
                        .and_then(|paid| paid.sacrificed_characteristics)
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::SacrificeMatchingCardTypes(kinds),
                            PlayerSet::Opponent,
                            evidence::cost(0).filter,
                            1,
                            None,
                        )
                    {
                        return;
                    }
                }
                Instruction::MaySacrificeAnyNumber(filter)
                | Instruction::MaySacrificeAnyNumberForPower(filter) => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.moved_count = Some(0);
                    let kind =
                        if matches!(instruction, Instruction::MaySacrificeAnyNumberForPower(_)) {
                            resolution.sacrificed_power = None;
                            EffectChoiceKind::SacrificeSelectionForPower
                        } else {
                            EffectChoiceKind::SacrificeSelection
                        };
                    if self.start_effect_choice(&item, kind, PlayerSet::Controller, filter, 0, None)
                    {
                        return;
                    }
                }
                Instruction::ChooseOpposingCreatureForDeparture {
                    other_power,
                    other_toughness,
                } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::LinkedCreature {
                            other_power,
                            other_toughness,
                        },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::CreateNonlegendaryCopyRecordAura(subject) => {
                    self.state.resolving.as_mut().unwrap().moved_count = Some(0);
                    if let Some(mut recipe) = self.recipe_for_subject(&item, subject) {
                        recipe.overrides = Some(CopyOverrides {
                            legendary: Some(false),
                            ..recipe.overrides.unwrap_or(CopyOverrides::NONE)
                        });
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            1,
                            replacements::TokenCompletion::RecordCreatedAura,
                        );
                    }
                }
                Instruction::CreateReflectionCopy(subject) => {
                    if let Some(mut recipe) = self.recipe_for_subject(&item, subject) {
                        // Reflection is a creature subtype (also allowed on Kindred).
                        if recipe.kinds() & (1 | 128) != 0 {
                            recipe = recipe.with_exceptions(CopyExceptions {
                                reflection: true,
                                ..CopyExceptions::NONE
                            });
                        }
                        let original = recipe.overrides.unwrap_or(CopyOverrides::NONE);
                        recipe.overrides = Some(CopyOverrides {
                            legendary: Some(false),
                            keywords: original.keywords.union(Keywords::HASTE),
                            ..original
                        });
                        self.stage_copy_creation(item.controller, recipe, 1);
                    }
                }
                Instruction::SacrificeControlledSubtype(subtype) => {
                    let sacrifices: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.has_subtype(id, subtype))
                            .then_some((item.controller, id))
                        })
                        .collect();
                    self.sacrifice_batch(&sacrifices);
                }
                Instruction::CreateNonlegendaryCopyTokens { subject, amount }
                | Instruction::CreateLegendaryCopyTokens { subject, amount } => {
                    if let Some(mut recipe) = self.recipe_for_subject(&item, subject) {
                        let legendary =
                            matches!(instruction, Instruction::CreateLegendaryCopyTokens { .. });
                        recipe.overrides = Some(CopyOverrides {
                            legendary: Some(legendary),
                            ..recipe.overrides.unwrap_or(CopyOverrides::NONE)
                        });
                        self.stage_copy_creation(item.controller, recipe, u128::from(amount));
                    }
                }
                Instruction::CopyTargetPlayersCreaturesWithConditionalSacrifice => {
                    self.copy_target_players_creatures_with_conditional_sacrifice(&item);
                }
                Instruction::CopyTargetPlayersCreaturesWithExceptions(exceptions) => {
                    self.copy_target_players_creatures_with_exceptions(&item, exceptions);
                }
                Instruction::CopyControlledNontokenCreaturesNonlegendary => {
                    self.copy_controlled_nontoken_creatures_nonlegendary(item.controller);
                }
                Instruction::CopyOtherControlledNonlands => {
                    self.copy_other_controlled_nonlands(&item);
                }
                Instruction::BecomeSourceLandUntilNextTurn => {
                    self.source_land_until_next_turn(&item)
                }
                Instruction::CreateTokenAttackingEachOpponent(token) => {
                    // Rustmage has two opposing seats. Restrict each replacement-produced token's defender.
                    let completion = if self.attacking_return_combat(item.controller) {
                        replacements::TokenCompletion::AttackingOpponentOrPlaneswalker
                    } else {
                        replacements::TokenCompletion::None
                    };
                    self.stage_token_creation(item.controller, token, 1, true, completion);
                }
                Instruction::CreateTokensAttacking { token, .. }
                | Instruction::CreateTokensAttackingScaled { token, .. } => {
                    let amount = match instruction {
                        Instruction::CreateTokensAttacking { amount, .. } => u128::from(amount),
                        Instruction::CreateTokensAttackingScaled { amount, .. } => {
                            self.item_amount(amount, &item)
                        }
                        _ => unreachable!(),
                    };
                    let attacking = self.attacking_return_combat(item.controller);
                    self.stage_token_creation(
                        item.controller,
                        token,
                        amount,
                        true,
                        if attacking {
                            replacements::TokenCompletion::Attacking
                        } else {
                            replacements::TokenCompletion::None
                        },
                    );
                }
                Instruction::CreateSizedAttackingToken { token, size } => {
                    if let Some(size) = self.resolved_stat_value(&item, size) {
                        let recipe = CopyRecipe::new(token)
                            .with_sampled_size(copies::SampledTokenSize::signed(size));
                        self.stage_attacking_token_recipe(item.controller, recipe);
                    }
                }
                Instruction::CreateLinkedExileAttackingCopies => {
                    self.create_linked_exile_attacking_copies(&item)
                }
                Instruction::CreateHastyTokensDestroyedAtEnd { token, amount } => {
                    let count = self.item_amount(amount, &item);
                    self.stage_token_creation(
                        item.controller,
                        token,
                        count,
                        false,
                        replacements::TokenCompletion::TemporaryTokens(Box::new(
                            temporary_tokens::TokenInstructions {
                                item: item.clone(),
                                keywords: Keywords::HASTE,
                                permanent_keywords: false,
                                death_trigger: None,
                                post_entry_counters_from_source: None,
                                attack: temporary_tokens::TokenAttack::None,
                                cleanup: temporary_tokens::TokenCleanup::NextEndStepDestroy,
                            },
                        )),
                    );
                }
                Instruction::CreateTokensThenCleanup {
                    token,
                    amount,
                    attacking,
                    cleanup,
                } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        attacking,
                        replacements::TokenCompletion::TemporaryTokens(Box::new(
                            temporary_tokens::TokenInstructions {
                                item: item.clone(),
                                keywords: Keywords::NONE,
                                permanent_keywords: false,
                                death_trigger: None,
                                post_entry_counters_from_source: None,
                                attack: if attacking
                                    && self.attacking_return_combat(item.controller)
                                {
                                    temporary_tokens::TokenAttack::ChooseDefender
                                } else {
                                    temporary_tokens::TokenAttack::None
                                },
                                cleanup,
                            },
                        )),
                    );
                }
                Instruction::CreateTemporaryTokens {
                    token,
                    amount,
                    keywords,
                }
                | Instruction::CreateTemporaryTokensThenCleanup {
                    token,
                    amount,
                    keywords,
                    ..
                } => {
                    let cleanup = match instruction {
                        Instruction::CreateTemporaryTokensThenCleanup { cleanup, .. } => cleanup,
                        _ => temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                    };
                    self.stage_token_creation(
                        item.controller,
                        token,
                        self.item_amount(amount, &item),
                        false,
                        replacements::TokenCompletion::TemporaryTokens(Box::new(
                            temporary_tokens::TokenInstructions {
                                item: item.clone(),
                                keywords,
                                permanent_keywords: false,
                                death_trigger: None,
                                post_entry_counters_from_source: None,
                                attack: temporary_tokens::TokenAttack::None,
                                cleanup,
                            },
                        )),
                    );
                }
                Instruction::CreateCopyWithDelayedSacrifice => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_temporary_copy_creation(&item, recipe);
                    }
                }
                Instruction::CreateSourceCopyWithDelayedSacrifice => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Source) {
                        self.stage_temporary_copy_creation(&item, recipe);
                    }
                }
                Instruction::CreateSourceCopyWithStartingLoyalty {
                    loyalty,
                    nonlegendary,
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Source) {
                        let mut recipe = recipe.with_exceptions(CopyExceptions {
                            remove_legendary: nonlegendary,
                            ..CopyExceptions::NONE
                        });
                        recipe.starting_loyalty = (recipe.kinds() & 64 != 0).then_some(loyalty);
                        self.stage_copy_creation(item.controller, recipe, 1);
                    }
                }
                Instruction::CreateAttackingSourceCopyWithCounters(kind) => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Source) {
                        self.stage_tapped_attacking_copy(
                            &item,
                            recipe,
                            1,
                            Some(kind),
                            temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                        );
                    }
                }
                Instruction::CreateTokenWithPaidExileTriggers(token) => {
                    self.create_token_with_paid_exile_triggers(&item, token)
                }
                Instruction::CreateTargetCopyWithTrigger {
                    ability,
                    nonlegendary,
                }
                | Instruction::CreateTargetCopyTappedAttackingWithTrigger {
                    ability,
                    nonlegendary,
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        let template = CopiedTriggerTemplate {
                            definition: item.trigger_definition(),
                            ability,
                            kind: CopiedTriggerKind::Program,
                            cohort: self.next_role_timestamp(),
                        };
                        let recipe = recipe.with_exceptions(CopyExceptions {
                            remove_legendary: nonlegendary,
                            ..CopyExceptions::NONE
                        });
                        let recipe = self.recipe_with_triggers(recipe, [template]);
                        if matches!(instruction, Instruction::CreateTargetCopyWithTrigger { .. }) {
                            self.stage_copy_creation(item.controller, recipe, 1);
                        } else {
                            self.stage_tapped_attacking_copy(
                                &item,
                                recipe,
                                1,
                                None,
                                temporary_tokens::TokenCleanup::None,
                            );
                        }
                    }
                }
                Instruction::CreateTargetCopyTappedAttacking
                | Instruction::CreateTargetCopyTappedAttackingDoubleForSubtypes(_) => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_tapped_attacking_copy(
                            &item,
                            recipe,
                            if let Instruction::CreateTargetCopyTappedAttackingDoubleForSubtypes(
                                subtypes,
                            ) = instruction
                                && subtypes.iter().any(|name| {
                                    self.subject_has_subtype(&item, Subject::Targets, name)
                                })
                            {
                                2
                            } else {
                                1
                            },
                            None,
                            temporary_tokens::TokenCleanup::None,
                        );
                    }
                }
                Instruction::CreateCopyWithExceptionsAndDelayedSacrifice(exceptions) => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe.with_exceptions(exceptions),
                            1,
                            replacements::TokenCompletion::TemporaryTokens(Box::new(
                                temporary_tokens::TokenInstructions {
                                    item: item.clone(),
                                    keywords: Keywords::NONE,
                                    permanent_keywords: false,
                                    death_trigger: None,
                                    post_entry_counters_from_source: None,
                                    attack: temporary_tokens::TokenAttack::None,
                                    cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                                },
                            )),
                        );
                    }
                }
                Instruction::CreateCopyOfExileCost {
                    exceptions,
                    temporary_keywords,
                } => {
                    if let Some(event) = &item.event_object
                        && let EventObjectFacts::Copiable(saved) = event.facts
                    {
                        let recipe = if self.object_ref(event.object.card) == event.object
                            && self.state.objects[event.object.card as usize].zone == Zone::Exile
                        {
                            self.copiable_recipe(event.object)
                        } else {
                            saved
                        };
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe.with_exceptions(exceptions),
                            1,
                            replacements::TokenCompletion::TemporaryTokens(Box::new(
                                temporary_tokens::TokenInstructions {
                                    item: item.clone(),
                                    keywords: temporary_keywords,
                                    permanent_keywords: false,
                                    death_trigger: None,
                                    post_entry_counters_from_source: None,
                                    attack: temporary_tokens::TokenAttack::None,
                                    cleanup: temporary_tokens::TokenCleanup::None,
                                },
                            )),
                        );
                    }
                }
                Instruction::CreateCopyWithExceptionsAndTemporaryKeywordsAndDelayedSacrifice {
                    exceptions,
                    keywords,
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe.with_exceptions(exceptions),
                            1,
                            replacements::TokenCompletion::TemporaryTokens(Box::new(
                                temporary_tokens::TokenInstructions {
                                    item: item.clone(),
                                    keywords,
                                    permanent_keywords: false,
                                    death_trigger: None,
                                    post_entry_counters_from_source: None,
                                    attack: temporary_tokens::TokenAttack::None,
                                    cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                                },
                            )),
                        );
                    }
                }
                Instruction::CreateHastyCopyWithDelayedSacrifice => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_temporary_copy_creation(&item, recipe);
                    }
                }
                Instruction::CreateHastyCopiesWithDelayedSacrifice(amount) => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        let count = self.item_amount(amount, &item);
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            count,
                            replacements::TokenCompletion::TemporaryCopy(Box::new(item.clone())),
                        );
                    }
                }
                Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
                    amount,
                    keywords,
                }
                | Instruction::CreateTargetCopiesWithDeathTriggerAndDelayedSacrifice {
                    amount,
                    keywords,
                    ..
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        let death_trigger = match instruction {
                            Instruction::CreateTargetCopiesWithDeathTriggerAndDelayedSacrifice {
                                death_trigger,
                                ..
                            } => Some(death_trigger),
                            _ => None,
                        };
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            u128::from(amount),
                            replacements::TokenCompletion::TemporaryTokens(Box::new(
                                temporary_tokens::TokenInstructions {
                                    item: item.clone(),
                                    keywords,
                                    permanent_keywords: true,
                                    death_trigger,
                                    post_entry_counters_from_source: None,
                                    attack: temporary_tokens::TokenAttack::None,
                                    cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                                },
                            )),
                        );
                    }
                }
                Instruction::CreateHastyCopyWithSagaLore { maximum } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            1,
                            replacements::TokenCompletion::CopiedSagaLore { maximum },
                        );
                    }
                }
                Instruction::CreateTemporaryArtifactCopy => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_temporary_copy_creation(
                            &item,
                            recipe.with_exceptions(CopyExceptions::ARTIFACT),
                        );
                    }
                }
                Instruction::BecomeCopy(spec) => {
                    self.resolve_in_place_copy(&item, spec, CopyExceptions::NONE)
                }
                Instruction::CopyTargetOntoSourceUntilEnd(exceptions) => self
                    .resolve_in_place_copy(
                        &item,
                        crate::cards::InPlaceCopySpec {
                            recipient_group: None,
                            blueprint_group: 0,
                            overrides: CopyOverrides::NONE,
                            add_kinds: 0,
                            base: None,
                            next_turn: false,
                        },
                        *exceptions,
                    ),
                Instruction::CopyTargetGroupsForIncarnation {
                    recipient,
                    blueprint,
                } => {
                    self.copy_target_groups_for_incarnation(&item, recipient, blueprint);
                }
                Instruction::CopyTargetRetainingThisTrigger => {
                    if let StackKind::TriggeredAbility { ability } = item.kind
                        && let Some(source) = item.source
                        && self.on_battlefield(source.id)
                        && self.object_ref(source.id) == source.object
                        && let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets)
                    {
                        // A retained ability may be resolving on a copy of the original
                        // observer. The packet holds the immutable donor's slot.
                        let template = CopiedTriggerTemplate {
                            definition: item.trigger_definition(),
                            ability,
                            kind: CopiedTriggerKind::Program,
                            cohort: self.next_role_timestamp(),
                        };
                        let recipe = self.recipe_with_triggers(recipe, [template]);
                        self.apply_temporary_copy(source.object, recipe, CopyDeadline::Permanent);
                    }
                }
                Instruction::CopyTargetForSourceIncarnation => {
                    if let (Some(source), Some(recipe)) = (
                        item.source,
                        self.recipe_for_subject(&item, Subject::Targets),
                    ) {
                        self.apply_temporary_copy(
                            source.object,
                            recipe,
                            CopyDeadline::WhileSource {
                                source: source.object,
                            },
                        );
                    }
                }
                Instruction::CopySourceFromRememberedPermanent => {
                    let blueprint = self.live_remembered_permanents().next();
                    if let (Some(source), Some(blueprint)) = (item.source, blueprint) {
                        let recipe = self.copiable_recipe(blueprint);
                        self.apply_temporary_copy(source.object, recipe, CopyDeadline::EndOfTurn);
                    }
                }
                Instruction::CreateCopyOfRememberedPermanent => {
                    let recipe = self
                        .live_remembered_permanents()
                        .next()
                        .map(|object| self.copiable_recipe(object));
                    if let Some(recipe) = recipe {
                        self.stage_copy_creation(item.controller, recipe, 1);
                    }
                }
                Instruction::CopyLinkedExiledCreatureAtChosenX => {
                    let value = u64::from(item.x.unwrap_or(0));
                    if self.start_linked_exile_effect(
                        &item,
                        linked_exile_effects::LinkedExileMode::CopyCreatureAtManaValue(value),
                    ) {
                        return;
                    }
                }
                Instruction::MayCopyLinkedExiledCreatureUntilEndOfTurn => {
                    if self.start_linked_exile_effect(
                        &item,
                        linked_exile_effects::LinkedExileMode::CopyCreatureUntilEndOfTurn,
                    ) {
                        return;
                    }
                }
                Instruction::LinkRememberedExiledCards => {
                    if let Some(source) = item.source {
                        let exiled = self
                            .state
                            .resolving
                            .as_ref()
                            .unwrap()
                            .remembered_objects
                            .clone();
                        for card in exiled.iter().flat_map(|objects| objects.iter().copied()) {
                            if self.object_ref(card.card) == card
                                && self.state.objects[card.card as usize].zone == Zone::Exile
                            {
                                self.link_exile_with_cohort(
                                    source.object,
                                    item.source_ability_origin,
                                    item.linked_activation_cohort(),
                                    card,
                                );
                            }
                        }
                    }
                }
                Instruction::CopySourceFromRememberedExiledCreature => {
                    if let Some((source, recipe)) = self.remembered_exiled_creature_copy(&item) {
                        self.apply_temporary_copy(source, recipe, CopyDeadline::EndOfTurn);
                    }
                }
                Instruction::PutRememberedPermanentCounters { kind, amount } => {
                    self.put_remembered_counters(kind, u64::from(amount));
                }
                Instruction::PutRememberedPermanentCountersScaled { kind, amount } => {
                    let count = u64::try_from(self.item_amount(amount, &item))
                        .capacity("counter amount exhausted");
                    self.put_remembered_counters(kind, count);
                }
                Instruction::AnimateRememberedPermanents(animation) => {
                    let objects: Vec<_> = self.live_remembered_permanents().collect();
                    for object in objects {
                        self.change_object_form(
                            object,
                            animation,
                            characteristic_layers::AnimationTypeMode::AddCreature,
                        );
                    }
                }
                Instruction::CopyTargetsFromCastSpell => self.copy_targets_from_cast_spell(&item),
                Instruction::CopyChosenExiledTriggerCreature => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::CopyExiledTriggerCreature,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::IgnoreLegendRuleThisTurn => {
                    self.state.players[item.controller.index()].legend_rule_ignored_this_turn =
                        true;
                }
                Instruction::CreateCopyTokenForPlayer {
                    subject,
                    amount,
                    player,
                } => {
                    if let Some(controller) = self.program_players(player, &item).next()
                        && let Some(recipe) = self.recipe_for_subject(&item, subject)
                    {
                        self.stage_copy_creation(controller, recipe, u128::from(amount));
                    }
                }
                Instruction::PutPermanentCountersScaled {
                    filters,
                    kind,
                    amount,
                }
                | Instruction::PutPermanentCountersWithColors {
                    filters,
                    kind,
                    amount,
                    ..
                }
                | Instruction::PutLegendaryPermanentCountersScaled {
                    filters,
                    kind,
                    amount,
                }
                | Instruction::PutNamedPermanentCountersScaled {
                    filters,
                    kind,
                    amount,
                    ..
                } => {
                    self.put_permanent_counters_scaled(&item, filters, kind, amount, |game, id| {
                        match instruction {
                            Instruction::PutPermanentCountersWithColors { colors, .. } => {
                                ability_world::CharacteristicWorld::colors(game, id) == colors
                            }
                            Instruction::PutLegendaryPermanentCountersScaled { .. } => {
                                ability_world::CharacteristicWorld::legendary(game, id)
                            }
                            Instruction::PutNamedPermanentCountersScaled { name, .. } => {
                                crate::card_names::same_name(game.object_name(id), name)
                            }
                            _ => true,
                        }
                    });
                }
                Instruction::CreateCreatureFormCopyToken {
                    subtype,
                    colors,
                    base,
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets) {
                        self.stage_copy_creation(
                            item.controller,
                            recipe.with_creature_form(subtype, colors, base),
                            1,
                        );
                    }
                }
                Instruction::CreateCopyToken { subject, amount }
                | Instruction::CreateTappedCopyToken { subject, amount }
                | Instruction::CreateCopyTokenWithExceptions {
                    subject, amount, ..
                } => {
                    if let Some(mut recipe) = self.recipe_for_subject(&item, subject) {
                        if let Instruction::CreateCopyTokenWithExceptions { exceptions, .. } =
                            instruction
                        {
                            recipe = recipe.with_exceptions(exceptions);
                        }
                        if matches!(instruction, Instruction::CreateTappedCopyToken { .. }) {
                            self.stage_tapped_copy_creation(
                                item.controller,
                                recipe,
                                u128::from(amount),
                            );
                        } else {
                            self.stage_copy_creation(item.controller, recipe, u128::from(amount));
                        }
                    }
                }
                Instruction::CreateCopyTokenFromTargetWithLki => {
                    if let Some(recipe) = self.copiable_resolution_target(&item) {
                        self.stage_copy_creation(item.controller, recipe, 1);
                    }
                }
                Instruction::CreateCopyTokenUntilNextEndStep {
                    subject,
                    amount,
                    ability,
                } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, subject) {
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            u128::from(amount),
                            replacements::TokenCompletion::TemporaryTokens(Box::new(
                                temporary_tokens::TokenInstructions {
                                    item: item.clone(),
                                    keywords: Keywords::NONE,
                                    permanent_keywords: false,
                                    death_trigger: None,
                                    post_entry_counters_from_source: None,
                                    attack: temporary_tokens::TokenAttack::None,
                                    cleanup: temporary_tokens::TokenCleanup::NextEndStepExile {
                                        ability,
                                    },
                                },
                            )),
                        );
                    }
                }
                Instruction::CreateCopyTokensScaled { subject, amount } => {
                    if let Some(recipe) = self.recipe_for_subject(&item, subject) {
                        let amount = self.item_amount(amount, &item);
                        self.stage_copy_creation(item.controller, recipe, amount);
                    }
                }
                Instruction::CreateCopiesOfEachTarget(value) => {
                    let amount = self.item_amount(value, &item);
                    self.copy_each_target(&item, amount);
                }
                Instruction::CreateTemporaryCopiesOfEachTarget {
                    exceptions,
                    keywords,
                    exile_ability,
                } => {
                    self.copy_each_target_temporary(&item, exceptions, keywords, exile_ability);
                }
                Instruction::CreateCounteredCopyToken {
                    subject,
                    exceptions,
                    kind,
                    amount,
                } => {
                    if let Some(mut recipe) = self.recipe_for_subject(&item, subject) {
                        recipe = recipe.with_exceptions(exceptions);
                        self.stage_copy_creation_inner(
                            item.controller,
                            recipe,
                            1,
                            replacements::TokenCompletion::Counters { kind, amount },
                        );
                    }
                }
                Instruction::SacrificeSourceIfNoPlaneswalker => {
                    if !self.controls_planeswalker(item.controller) {
                        self.sacrifice_exact_source(&item);
                    }
                }
                Instruction::SacrificeSource => self.sacrifice_exact_source(&item),
                Instruction::SacrificeSourceUnlessEscaped => {
                    if item
                        .source
                        .is_some_and(|source| !self.state.objects[source.id as usize].escaped)
                    {
                        self.sacrifice_exact_source(&item);
                    }
                }
                Instruction::SacrificeEntryChosenPermanent => {
                    if let Some(event) = item.event_object.as_ref()
                        && matches!(event.facts, EventObjectFacts::EntryChosenPermanent)
                    {
                        let object = event.object;
                        if self.on_battlefield(object.card)
                            && self.object_ref(object.card) == object
                            && self.state.objects[object.card as usize].controller
                                == item.controller
                        {
                            self.sacrifice_batch(&[(item.controller, object.card)]);
                        }
                    }
                }
                Instruction::SacrificeSourceByController => {
                    if let Some(source) = item.source
                        && self.on_battlefield(source.id)
                        && self.object_ref(source.id) == source.object
                    {
                        let controller = self.state.objects[source.id as usize].controller;
                        self.sacrifice_batch(&[(controller, source.id)]);
                    }
                }
                Instruction::SacrificeSourceOrSkip { skip } => {
                    if !self.try_sacrifice_exact_source(&item) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::SacrificeSourceReflexive { ability } => {
                    self.sacrifice_source_reflexive(&item, ability);
                }
                Instruction::ExileAndCopyGraveyardCard | Instruction::ExileAndCopyNightmare => {
                    let exceptions = if instruction == Instruction::ExileAndCopyNightmare {
                        CopyExceptions::NIGHTMARE
                    } else {
                        CopyExceptions::NONE
                    };
                    self.exile_and_copy_graveyard_card(&item, exceptions, false);
                }
                Instruction::ExileAndCopyGraveyardCardRememberEntrants(exceptions) => {
                    self.exile_and_copy_graveyard_card(&item, *exceptions, true);
                }
                Instruction::ExileGraveyardTargetsCopyUntilOwnEndStep => {
                    self.exile_graveyard_targets_copy_until_own_end_step(&item);
                }
                Instruction::ExileGraveyardTargetCopyWithNextEndStepSacrifice { keywords } => {
                    self.exile_graveyard_target_copy_next_end_step(
                        &item,
                        keywords,
                        temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                    );
                }
                Instruction::ExileGraveyardTargetCopyWithNextEndStepExile { keywords, ability } => {
                    self.exile_graveyard_target_copy_next_end_step(
                        &item,
                        keywords,
                        temporary_tokens::TokenCleanup::NextEndStepExile { ability },
                    );
                }
                Instruction::ExileAndCopyCreatureAs {
                    base,
                    color,
                    subtype,
                } => self.exile_and_copy_creature_as(&item, base, color, subtype),
                Instruction::ExileTargetRememberSpiritCopy => {
                    self.exile_target_remember_spirit_copy(&item);
                }
                Instruction::CopyCreatureFromDeathEvent(exceptions) => {
                    self.copy_creature_from_death_event(&item, *exceptions);
                }
                Instruction::ExileDeathAndCopyWithLinkedTrigger {
                    exceptions,
                    ability,
                } => {
                    self.exile_death_and_copy_with_linked_trigger(&item, *exceptions, ability);
                }
                Instruction::MayPayLifeExileDeathAndCopy { life, .. } => {
                    if self.can_exile_death_copy_cards(&item)
                        && self.start_optional_resolution_life(item.controller, i128::from(life), 0)
                    {
                        return;
                    }
                }
                Instruction::ExileOtherNightmares => self.exile_other_nightmares(item.controller),
                Instruction::DamageDivided { .. } | Instruction::DamageDividedScaled(_) => {
                    self.damage_divided(&item)
                }
                Instruction::DistributeCounters { kind, .. }
                | Instruction::DistributeCountersX { kind }
                | Instruction::DistributeCountersScaled { kind, .. } => {
                    self.distribute_counters(&item, kind)
                }
                Instruction::DistributeCountersAmongPermanents {
                    total,
                    kind,
                    filter,
                } => {
                    if self.start_counter_distribution(
                        &item,
                        u32::from(total),
                        EffectChoiceKind::CounterDistribution { kind, filter },
                        false,
                    ) {
                        return;
                    }
                }
                Instruction::DistributeCountersAmongPermanentsScaled {
                    total,
                    kind,
                    filter,
                    allow_zero,
                } => {
                    let amount = u32::try_from(self.item_amount(total, &item))
                        .capacity("counter distribution quantity exhausted");
                    if self.start_counter_distribution(
                        &item,
                        amount,
                        EffectChoiceKind::CounterDistribution { kind, filter },
                        allow_zero,
                    ) {
                        return;
                    }
                }
                Instruction::DistributeCountersAmongTargetPlayersPermanents {
                    total,
                    kind,
                    filters,
                } => {
                    let target = self.program_players(PlayerSet::Targeted, &item).next();
                    if let Some(player) = target
                        && self.start_counter_distribution(
                            &item,
                            u32::from(total),
                            EffectChoiceKind::CounterDistributionForPlayer {
                                kind,
                                player,
                                filters,
                            },
                            true,
                        )
                    {
                        return;
                    }
                }
                Instruction::DamageByGroup { first, other } => {
                    self.damage_by_group(&item, i128::from(first), i128::from(other))
                }
                Instruction::DamageAllTargetsScaled(amount) => {
                    let damage = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount representation exhausted");
                    self.damage_by_group(&item, damage, damage)
                }
                Instruction::DamageForExcess(amount) => self.damage_for_excess(&item, amount),
                Instruction::RememberExcessDamage => {
                    let excess = self.take_tracked_excess_damage();
                    self.state.resolving.as_mut().unwrap().moved_count = Some(excess);
                }
                Instruction::GainExcessDamageLife => {
                    let amount = self.take_tracked_excess_damage();
                    self.gain_life(item.controller, i128::from(amount));
                }
                Instruction::AddExcessDamageMana(color) => {
                    let amount = self.take_tracked_excess_damage();
                    let mut mana = [0; 6];
                    mana[color.index()] =
                        u32::try_from(amount).capacity("mana representation exhausted");
                    let quality = self.item_mana_quality(&item, ManaProduction::Fixed(mana));
                    self.add_quality_mana(item.controller, mana, quality);
                }
                Instruction::RetainManaColorThisTurn(color) => {
                    self.retain_mana_color_until_cleanup(item.controller, color);
                }
                Instruction::IfNoExcessDamage { skip } => {
                    if self.tracked_excess_damage() == 0 {
                        self.clear_tracked_excess_damage();
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::AmassExcessDamage => {
                    let amount = self.take_tracked_excess_damage();
                    if self.amass_goblins_for(&item, item.controller, amount) {
                        return;
                    }
                }
                Instruction::EmpowerJaceExcessDamage => {
                    let amount = self.take_tracked_excess_damage();
                    if self.empower_jace(&item, amount) {
                        return;
                    }
                }
                Instruction::DamageForSubtypeDestruction { amount, subtype } => {
                    self.damage_for_subtype_destruction(&item, amount, subtype);
                }
                Instruction::DestroyDamagedSubtype => self.destroy_damaged_subtype(&item),
                Instruction::CreateExcessTokens(token)
                | Instruction::CreateTappedExcessTokens(token) => {
                    self.create_excess_tokens(
                        &item,
                        token,
                        matches!(instruction, Instruction::CreateTappedExcessTokens(_)),
                    );
                }
                Instruction::ExileExcessPlay { next_turn } => {
                    self.exile_excess_play(&item, next_turn)
                }
                Instruction::CopyTargetSpell {
                    group,
                    retarget,
                    exceptions,
                } => {
                    if self.copy_target_spell(&item, group, retarget, exceptions) {
                        return;
                    }
                }
                Instruction::CopyTargetAbility { group } => {
                    if self.copy_target_ability(&item, group, 1) {
                        return;
                    }
                }
                Instruction::CopyTargetSpellOrAbility { group } => {
                    if self.copy_target_spell_or_ability(&item, group) {
                        return;
                    }
                }
                Instruction::CopyTargetAbilityX { group } => {
                    if self.copy_target_ability(&item, group, u64::from(item.x.unwrap_or(0))) {
                        return;
                    }
                }
                Instruction::CopyCapturedActivatedAbility => {
                    if self.copy_captured_activated_ability(&item) {
                        return;
                    }
                }
                Instruction::IfCoinFlipWon { skip } => {
                    if self.flip_coins(item.controller, 1) == 0 {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::FlipCoinForCapturedSpell { win, loss } => {
                    self.flip_coin_for_captured_spell(&item, win, loss);
                }
                Instruction::FlipCoinsSkipTurns { coins } => {
                    self.flip_coins_skip_turns(&item, coins)
                }
                Instruction::LoseHalfLife(players) => {
                    for player in self.program_players(players, &item) {
                        // CR107.1b: a negative calculated loss is zero.
                        self.lose_life(player, self.state.players[player.index()].life.max(0) / 2);
                    }
                }
                Instruction::LoseHalfLifeRoundedUp(players) => {
                    for player in self.program_players(players, &item) {
                        // CR107.1b: negative calculated loss is zero. Avoid
                        // overflowing at i128::MAX when rounding an odd half up.
                        let life = self.state.players[player.index()].life.max(0);
                        self.lose_life(player, life / 2 + life % 2);
                    }
                }
                Instruction::ChooseHalf { .. }
                | Instruction::ChooseHalfRoundedDown { .. }
                | Instruction::ChooseHalfRoundedUp { .. } => {
                    let (players, kind, filter, round_up) = match instruction {
                        Instruction::ChooseHalf { kind } => {
                            (PlayerSet::Each, kind, evidence::cost(0).filter, false)
                        }
                        Instruction::ChooseHalfRoundedUp {
                            players,
                            kind,
                            filter,
                        } => (players, kind, filter, true),
                        Instruction::ChooseHalfRoundedDown {
                            players,
                            kind,
                            filter,
                        } => (players, kind, filter, false),
                        _ => unreachable!(),
                    };
                    if self.start_half_choice(&item, players, kind, filter, round_up) {
                        return;
                    }
                }
                Instruction::DiscardUpToDraw { maximum } => {
                    if self.start_discard_any_draw(
                        &item,
                        PlayerSet::Controller,
                        0,
                        false,
                        Some(usize::from(maximum)),
                    ) {
                        return;
                    }
                }
                Instruction::DiscardUpToDrawScaled { players, maximum } => {
                    let maximum =
                        usize::try_from(self.item_amount(maximum, &item)).unwrap_or(usize::MAX);
                    if self.start_discard_any_draw(&item, players, 0, false, Some(maximum)) {
                        return;
                    }
                }
                Instruction::OpponentSacrificeIfAbleElseDiscard { any } => {
                    if self.opponent_sacrifice_else_discard(&item, any) {
                        return;
                    }
                }
                Instruction::DestroyTargetsAtMostManaValue(amount) => {
                    let maximum = self.item_amount(amount, &item);
                    let targets: Vec<_> = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|bound| {
                            self.same_target_object(*bound)
                                && matches!(bound.target, Target::Card(id)
                                if u128::from(self.object_mana_value(id)) <= maximum)
                        })
                        .collect();
                    self.destroy_targets_outcome(&targets);
                }
                Instruction::DestroyTargetsThenSourceCountersIfOwnCreature { kind, amount } => {
                    let events = self.destroy_targets_outcome(&item.targets);
                    if events.iter().any(|event| {
                        event.moved
                            && event.before.zone == Zone::Battlefield
                            && event.before.kinds & 1 != 0
                            && event.before.controller == item.controller
                    }) && let Some(source) = item.source
                        && self.on_battlefield(source.id)
                        && self.object_ref(source.id) == source.object
                    {
                        self.effect_counters(
                            vec![(source.object, Counters::of(kind, u64::from(amount)))],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::DiscardUpToOneDraw => {
                    if self.start_discard_any_draw(&item, PlayerSet::Controller, 0, false, Some(1))
                    {
                        return;
                    }
                }
                Instruction::DiscardAnyDraw {
                    players,
                    bonus,
                    required_all,
                } => {
                    if self.start_discard_any_draw(&item, players, bonus, required_all, None) {
                        return;
                    }
                }
                Instruction::DamageCannotBePreventedThisTurn => {
                    self.state.damage_prevention_prohibited = true;
                }
                Instruction::PlayersCannotGainLifeThisTurn => {
                    self.state.life_gain_prohibited = true;
                }
                Instruction::ProhibitLifeGainThisTurn(set) => {
                    for player in self.program_players(set, &item) {
                        self.state.players[player.index()].cannot_gain_life_until_cleanup = true;
                    }
                }
                Instruction::AdditionalCombat | Instruction::AdditionalLandCreatureCombat => {
                    self.add_combat(instruction == Instruction::AdditionalLandCreatureCombat);
                }
                Instruction::AdditionalUpkeepsAfterCombat(amount) => {
                    self.add_upkeeps_after_combat(item.controller, self.item_amount(amount, &item));
                }
                Instruction::AdditionalEndStepIfFirst => self.add_end_step_if_first(),
                Instruction::AdditionalCombatsAfterCurrentMain(count) => {
                    self.add_combats_after_current_main(count)
                }
                Instruction::AdditionalCombatAfterCurrentMainWithTrigger { ability } => {
                    self.add_combat_after_current_main_with_trigger(&item, ability)
                }
                Instruction::ScheduleBeginCombatThisTurn { ability } => {
                    self.schedule_begin_combat_this_turn(&item, ability)
                }
                Instruction::UntapCreaturesThatAttackedThisTurn => {
                    self.untap_creatures_that_attacked_this_turn()
                }
                Instruction::ExtraTurn {
                    power_up_prohibited,
                } => self.add_extra_turn(item.controller, power_up_prohibited),
                Instruction::VentureIntoDungeon(choices) => {
                    if self.start_venture(item.controller, choices) {
                        return;
                    }
                }
                Instruction::BecomeDayNight(designation) => self.become_day_night(designation),
                Instruction::RollDice(spec) => self.roll_dice(&item, spec),
                Instruction::IfDieResult {
                    minimum,
                    maximum,
                    skip,
                } => {
                    let result = resolution
                        .facts
                        .as_deref()
                        .and_then(|facts| facts.die_roll)
                        .map(|(_, result)| result)
                        .or_else(|| item.dice_event.as_ref().map(|event| event.result));
                    if !result.is_some_and(|n| (minimum..=maximum).contains(&n)) {
                        resolution.pc += skip;
                    }
                }
                Instruction::MayRollAgain => {
                    self.state.pending = Pending::EffectOptional {
                        player: item.controller,
                        skip_to: resolution.pc,
                    };
                    return;
                }
                Instruction::ToggleDayNight => {
                    use crate::cards::DayNight;
                    self.become_day_night(if self.state.day_night == Some(DayNight::Night) {
                        DayNight::Day
                    } else {
                        DayNight::Night
                    });
                }
                Instruction::ExtraTurnWithoutDamagePrevention { end_trigger } => {
                    self.add_unpreventable_damage_turn(&item, end_trigger);
                }
                Instruction::TransformSource => self.transform_source(&item),
                Instruction::TransformTarget => self.transform_target(&item),
                Instruction::TransformChosenControlledSubtypes(subtypes) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::TransformAnyControlledWithSubtypes(subtypes),
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        0,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::ChoosePermanentToTransform(filter)
                | Instruction::ChoosePermanentToAttemptTransform(filter) => {
                    let kind = match instruction {
                        Instruction::ChoosePermanentToAttemptTransform(_) => {
                            EffectChoiceKind::AttemptTransformPermanent(filter)
                        }
                        _ => EffectChoiceKind::TransformPermanent(filter),
                    };
                    if self.start_effect_choice(
                        &item,
                        kind,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::TransformPermanents(filter) => {
                    if self.start_transform_order(&item, filter) {
                        return;
                    }
                }
                Instruction::RequireBlocks(filter) => self.require_blocks(&item, filter),
                Instruction::RequireTargetsAttackPlayerUntilNextTurn => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::AttackPlayerUntilNextTurn,
                    );
                }
                Instruction::RequireSubjectCombat {
                    subject,
                    requirement,
                    duration,
                } => {
                    self.require_subject_combat(&item, subject, requirement, duration);
                }
                Instruction::RequireTargetsAttackNextControllerCombat => {
                    self.require_targets_attack_next_combat(&item);
                }
                Instruction::RequireAllAttacksUntilNextTurn => {
                    self.require_all_attacks_until_next_turn(item.controller);
                }
                Instruction::RequireOpposingAttacksUntilNextTurn => {
                    self.require_opposing_attacks_until_next_turn(item.controller);
                }
                Instruction::ProhibitAttacksOnControllerOrPlaneswalkersThisTurn(players) => {
                    self.prohibit_attacks_on_controller_or_planeswalkers_this_turn(&item, players);
                }
                Instruction::ProhibitAttacksThisTurn(players) => {
                    self.prohibit_attacks_this_turn(&item, players);
                }
                Instruction::ProhibitBlocksThisTurn(players) => {
                    self.prohibit_blocks_this_turn(&item, players);
                }
                Instruction::ProhibitNonflyingBlocksThisTurn => {
                    self.state
                        .combat_rules
                        .get_or_insert_with(Default::default)
                        .nonflying_cannot_block_this_turn = true;
                }
                Instruction::ProhibitBlockerPowerAtMost { subject, maximum } => {
                    self.prohibit_blocker_power_at_most(&item, subject, maximum)
                }
                Instruction::RestrictBlockerPower { group, minimum } => {
                    self.restrict_blocker_power(&item, group, minimum);
                }
                Instruction::RequireTargetBlock { attacker, blocker } => {
                    self.require_target_block(&item, attacker, blocker);
                }
                Instruction::RequireTargetsBlocked { group } => {
                    self.require_targets_blocked(&item, group, false);
                }
                Instruction::RequireAllBlockersForTargets { group } => {
                    self.require_targets_blocked(&item, group, true);
                }
                Instruction::RequireSubjectBlocked { subject } => {
                    self.require_subject_blocked(&item, subject);
                }
                Instruction::ExileDamagedIfDiesThisTurn
                | Instruction::EquipDiscardAlternative
                | Instruction::EquipPayLifeForHand
                | Instruction::ActivationX
                | Instruction::ActivationXWithMinimum { .. }
                | Instruction::ActivationCannotBeCopied
                | Instruction::ActivationNonmanaX
                | Instruction::ActivationLifeX
                | Instruction::TargetsExactlyX
                | Instruction::TargetGroupExactlyX(_)
                | Instruction::SourceCounterCost { .. }
                | Instruction::AllSourceCounterCost { .. }
                | Instruction::WaterbendCost(_)
                | Instruction::PhyrexianActivationCost(_)
                | Instruction::WaterbendXCost { .. }
                | Instruction::TapCreaturesForActivationMana
                | Instruction::ExertCost => (),
                Instruction::RemoveCreatureCounterThenDraw => {
                    if self.start_resolution_counter_payment(
                        &item,
                        EffectChoiceKind::RemoveCreatureCounters(1),
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::MayRemoveCounterFromControlledPermanent { bearer_kinds, skip } => {
                    if self.start_resolution_counter_payment(
                        &item,
                        EffectChoiceKind::RemoveOnePermanentCounter { bearer_kinds },
                        Some(skip),
                    ) {
                        return;
                    }
                }
                Instruction::DestroyCombatDamagedPlayersPermanents => {
                    self.destroy_combat_damaged_players_permanents(&item)
                }
                Instruction::MayRemoveAnySourceCounterReflexive(_) => {
                    if let Some(source) = item.source
                        && self.on_battlefield(source.object.card)
                        && self.object_ref(source.object.card) == source.object
                        && self.counter_amounts(source.object.card).total() > 0
                    {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .target_counter_removal = Some(Box::new(TargetCounterRemovalView {
                            target: source.object,
                            minimum: 0,
                            maximum: Some(1),
                            selected: Counters::default(),
                        }));
                        self.state.pending = Pending::TargetCounterRemoval {
                            player: item.controller,
                        };
                        return;
                    }
                }
                Instruction::RemoveUpToTargetCounters(_)
                | Instruction::RemoveAnyTargetCounters
                | Instruction::RemoveTargetCountersEqualToReflexiveValue
                | Instruction::RemoveTargetCountersForCount(_) => {
                    let maximum = match instruction {
                        Instruction::RemoveUpToTargetCounters(maximum) => Some(u64::from(maximum)),
                        Instruction::RemoveTargetCountersEqualToReflexiveValue => {
                            Some(u64::from(item.reflexive_target_limit.unwrap_or(0)))
                        }
                        Instruction::RemoveTargetCountersForCount(filter) => {
                            let count = self
                                .item_amount(AmountValue::Stat(StatValue::Count(filter)), &item);
                            Some(u64::try_from(count).expect("matching object count fits u64"))
                        }
                        _ => None,
                    };
                    let target = item.targets.iter().copied().find_map(|bound| {
                        if !self.same_target_object(bound) {
                            return None;
                        }
                        match bound.target {
                            Target::Card(id) if self.on_battlefield(id) => {
                                Some(self.object_ref(id))
                            }
                            _ => None,
                        }
                    });
                    if let Some(target) = target
                        && maximum != Some(0)
                        && (maximum.is_none() || self.counter_amounts(target.card).total() != 0)
                    {
                        let minimum = if matches!(
                            instruction,
                            Instruction::RemoveTargetCountersEqualToReflexiveValue
                                | Instruction::RemoveTargetCountersForCount(_)
                        ) {
                            self.counter_amounts(target.card)
                                .total()
                                .min(u128::from(maximum.unwrap()))
                                as u64
                        } else {
                            0
                        };
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .target_counter_removal = Some(Box::new(TargetCounterRemovalView {
                            target,
                            minimum,
                            maximum: if matches!(
                                instruction,
                                Instruction::RemoveTargetCountersForCount(_)
                            ) {
                                Some(minimum)
                            } else {
                                maximum
                            },
                            selected: Counters::default(),
                        }));
                        self.state.pending = Pending::TargetCounterRemoval {
                            player: item.controller,
                        };
                        return;
                    }
                }
                Instruction::DestroyEntering => {
                    if let Some(id) = self.entering_subject(&item) {
                        self.destroy_objects_outcome([self.object_ref(id)]);
                    }
                }
                Instruction::DestroyEventPermanent => {
                    let recipient = item
                        .damage_received
                        .as_ref()
                        .map(|event| event.recipient)
                        .or_else(|| item.event_object.as_ref().map(|event| event.object));
                    if let Some(object) = recipient {
                        self.destroy_objects_outcome([object]);
                    }
                }
                Instruction::PutColorCountersAndWin { subtype } => {
                    self.state.resolving.as_mut().unwrap().color_sequence =
                        Some(Box::new(color_sequences::ColorCounterSequence {
                            player: item.controller,
                            subtype,
                            next: 0,
                            selected: Vec::new(),
                            successful: Vec::new(),
                            placed: false,
                        }));
                }
                Instruction::PutEventCountersOnTargets | Instruction::PutEventCounters { .. } => {
                    let subject = match instruction {
                        Instruction::PutEventCounters { subject } => subject,
                        _ => Subject::Targets,
                    };
                    let event = item.event_object.as_ref().expect("counter event facts");
                    let counters = event
                        .facts
                        .departure_counters()
                        .expect("counter event facts");
                    let changes = self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .map(|id| (self.object_ref(id), counters.clone()))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutSourceCountersOnTargets => {
                    let mut counters = Counters::default();
                    for kind in CounterKind::ALL {
                        counters.add(
                            kind,
                            u64::try_from(
                                self.item_amount(AmountValue::SourceCounterQuantity(kind), &item),
                            )
                            .capacity("counter transfer quantity exhausted"),
                        );
                    }
                    let changes = self
                        .keyword_subjects(&item, Subject::Targets)
                        .into_iter()
                        .map(|id| (self.object_ref(id), counters.clone()))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::CreateTokensWithSourceCounters { token, amount } => {
                    self.create_tokens_with_source_counters(&item, token, amount);
                }
                Instruction::CreateTokensWithCounters {
                    token,
                    amount,
                    kind,
                    counters,
                } => {
                    self.create_tokens_with_counters(&item, token, amount, kind, counters);
                }
                Instruction::CreateTokensEnteringWithCounters {
                    token,
                    amount,
                    kind,
                    counters,
                } => {
                    let counters = u64::try_from(self.item_amount(counters, &item))
                        .capacity("created token entry counter quantity exhausted");
                    let completion = if counters == 0 {
                        replacements::TokenCompletion::None
                    } else {
                        replacements::TokenCompletion::EntryCounters {
                            kind,
                            amount: counters,
                        }
                    };
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        completion,
                    );
                }
                Instruction::CreateTokensThenCounters {
                    token,
                    amount,
                    kind,
                    counters,
                } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::PostEntryCounters {
                            kind,
                            amount: counters,
                        },
                    );
                }
                Instruction::CreateTokensWithGraveyardGroups {
                    token,
                    amount,
                    group,
                } => {
                    let completion = if !item.is_copy
                        && item.cast.is_some_and(|cast| cast.origin == Zone::Graveyard)
                    {
                        replacements::TokenCompletion::GraveyardGroups(group)
                    } else {
                        replacements::TokenCompletion::None
                    };
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        completion,
                    );
                }
                Instruction::SelectGroup(group) => {
                    self.state.resolving.as_mut().unwrap().target_group = group;
                }
                Instruction::CreaturePowerDamageAny { source, recipient } => {
                    let source = item.targets.iter().find_map(|bound| {
                        (bound.group == source && self.same_target_object(*bound))
                            .then_some(bound.target)
                            .and_then(|target| match target {
                                Target::Card(id)
                                    if self.on_battlefield(id) && self.is_creature(id) =>
                                {
                                    Some(id)
                                }
                                _ => None,
                            })
                    });
                    let recipient = item
                        .targets
                        .iter()
                        .find(|bound| bound.group == recipient && self.same_target_object(**bound));
                    if let (Some(source), Some(recipient)) = (source, recipient) {
                        let damage = DamageEvent {
                            preventable: true,
                            source: self.damage_source(source),
                            target: recipient.target,
                            amount: self.stats(source).power.max(0),
                            combat: false,
                        };
                        self.apply_damage_batch(&[damage]);
                    }
                }
                Instruction::CreaturePowerDamageBatch { source, recipients } => {
                    self.creature_power_damage_batch(&item, source, recipients);
                }
                Instruction::PermanentsDealPowerDamage {
                    filters,
                    exclude_source,
                } => self.permanents_deal_damage(&item, filters, exclude_source, None, None, None),
                Instruction::PermanentsDealPowerDamageToPlayers { filters, players } => {
                    self.permanents_deal_damage(&item, filters, false, None, None, Some(players))
                }
                Instruction::PermanentsDealPowerDamageAtLeast {
                    filters,
                    exclude_source,
                    minimum,
                } => self.permanents_deal_damage(
                    &item,
                    filters,
                    exclude_source,
                    None,
                    Some(minimum),
                    None,
                ),
                Instruction::PermanentsDealFixedDamage {
                    filters,
                    exclude_source,
                    amount,
                } => self.permanents_deal_damage(
                    &item,
                    filters,
                    exclude_source,
                    Some(amount),
                    None,
                    None,
                ),
                Instruction::SacrificeTarget { group } => {
                    let id = item.targets.iter().find_map(|bound| {
                        (bound.group == group && self.same_target_object(*bound))
                            .then_some(bound.target)
                            .and_then(|target| match target {
                                Target::Card(id)
                                    if self.on_battlefield(id)
                                        && self.state.objects[id as usize].controller
                                            == item.controller =>
                                {
                                    Some(id)
                                }
                                _ => None,
                            })
                    });
                    if let Some(id) = id {
                        self.sacrifice_batch(&[(item.controller, id)]);
                    }
                }
                Instruction::Fight { source, recipient }
                | Instruction::PowerDamage { source, recipient } => {
                    self.creature_power_damage(
                        &item,
                        source,
                        recipient,
                        matches!(instruction, Instruction::Fight { .. }),
                        1,
                    );
                }
                Instruction::PowerDamageWithTrample { source, recipient } => {
                    self.power_damage_with_trample(&item, source, recipient);
                }
                Instruction::FightForExcess { source, recipient } => {
                    self.fight_for_excess(&item, source, recipient);
                }
                Instruction::GroupPowerDamage { source, recipient } => {
                    self.group_power_damage(&item, std::slice::from_ref(&source), recipient, 1);
                }
                Instruction::GroupPowerDamageAny { source, recipient } => {
                    self.group_power_damage(
                        &item,
                        std::slice::from_ref(&source),
                        recipient,
                        1 | 64 | crate::cards::BATTLE_KIND,
                    );
                }
                Instruction::GroupsPowerDamage { sources, recipient } => {
                    self.group_power_damage(&item, sources, recipient, 1);
                }
                Instruction::LoyaltyDamage { source, recipient } => {
                    self.planeswalker_loyalty_damage(&item, source, recipient);
                }
                Instruction::ScaledPowerDamage {
                    source,
                    recipient,
                    factor,
                } => {
                    self.creature_power_damage(&item, source, recipient, false, factor);
                }
                Instruction::AddColorlessScaled(amount)
                | Instruction::AddColorlessScaledFor(_, amount) => {
                    let players = match instruction {
                        Instruction::AddColorlessScaledFor(players, _) => players,
                        _ => PlayerSet::Controller,
                    };
                    let amount = u32::try_from(self.item_amount(amount, &item))
                        .capacity("mana representation exhausted");
                    let mana = [0, 0, 0, 0, 0, amount];
                    let quality = self.item_mana_quality(&item, ManaProduction::Fixed(mana));
                    for player in self.program_players(players, &item) {
                        if quality.is_some() {
                            self.add_quality_mana(player, mana, quality);
                        } else {
                            self.add_mana(player, mana);
                        }
                    }
                }
                Instruction::AddManaSplitScaled {
                    first,
                    second,
                    amount,
                } => {
                    let total = u64::try_from(self.item_amount(amount, &item))
                        .capacity("split mana quantity exhausted");
                    if total != 0 {
                        let production = ManaProduction::Split(crate::cards::ManaSplit {
                            first,
                            second,
                            total,
                        });
                        let quality = self.item_mana_quality(&item, production);
                        self.offer_effect_mana(
                            item.controller,
                            production,
                            std::array::from_fn(|i| i == item.controller.index()),
                            quality,
                        );
                        return;
                    }
                }
                Instruction::AddManaScaled { color, amount } => {
                    let amount = u32::try_from(self.item_amount(amount, &item))
                        .capacity("mana representation exhausted");
                    let mut mana = [0; 6];
                    mana[color.index()] = amount;
                    let quality = self.item_mana_quality(&item, ManaProduction::Fixed(mana));
                    if quality.is_some() {
                        self.add_quality_mana(item.controller, mana, quality);
                    } else {
                        self.add_mana(item.controller, mana);
                    }
                }
                Instruction::IfSacrificedVehicle { skip }
                | Instruction::IfSacrificedOutlaw { skip }
                | Instruction::IfSacrificedSuspected { skip }
                | Instruction::IfSacrificedKlingon { skip }
                | Instruction::IfSacrificedLegendary { skip } => {
                    let matches =
                        item.paid_additional_cost
                            .as_ref()
                            .is_some_and(|paid| match instruction {
                                Instruction::IfSacrificedVehicle { .. } => paid.sacrificed_vehicle,
                                Instruction::IfSacrificedOutlaw { .. } => paid.sacrificed_outlaw,
                                Instruction::IfSacrificedSuspected { .. } => {
                                    paid.sacrificed_suspected
                                }
                                Instruction::IfSacrificedKlingon { .. } => paid.sacrificed_klingon,
                                Instruction::IfSacrificedLegendary { .. } => {
                                    paid.sacrificed_legendary
                                }
                                _ => unreachable!("sacrifice condition"),
                            });
                    if !matches {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfPaidDiscardWasNonland { skip } => {
                    let nonland = item
                        .paid_additional_cost
                        .as_ref()
                        .and_then(|paid| paid.discarded_kinds)
                        .is_some_and(|kinds| kinds & 2 == 0);
                    if !nonland {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::AddManaChosenScaled { players, amount } => {
                    let amount = u32::try_from(self.item_amount(amount, &item))
                        .capacity("chosen mana amount exhausted");
                    let mut recipients = [false; 2];
                    for player in self.program_players(players, &item) {
                        recipients[player.index()] = true;
                    }
                    if recipients.iter().any(|&recipient| recipient) {
                        let production = ManaProduction::any_color(amount);
                        let quality = self.item_mana_quality(&item, production);
                        self.offer_effect_mana(item.controller, production, recipients, quality);
                        return;
                    }
                }
                Instruction::AddMana(production) => {
                    let quality = self.item_mana_quality(&item, production).map(|quality| {
                        quality.with_definition(
                            item.source
                                .expect("instruction requires an object source")
                                .card,
                        )
                    });
                    match production.base().in_world(
                        self,
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) {
                        ManaProduction::ChosenColor
                        | ManaProduction::ChosenColorAmount(_)
                        | ManaProduction::ColorsAmongControlledPermanents
                        | ManaProduction::TapLegendaryPermanentColor
                        | ManaProduction::AnyColorChangingSource(_)
                        | ManaProduction::ChoiceStat { .. }
                        | ManaProduction::MonocoloredPermanentColors
                        | ManaProduction::CraftMaterialColors
                        | ManaProduction::LinkedExileCardColor
                        | ManaProduction::SourceColorsWithOtherActivation
                        | ManaProduction::SourceColors
                        | ManaProduction::DistinctCreaturePowers
                        | ManaProduction::CountSubtype { .. }
                        | ManaProduction::SourcePower { .. }
                        | ManaProduction::SacrificeManaValue(_)
                        | ManaProduction::SourcePowerSplit { .. }
                        | ManaProduction::TapSourcePowerChoice { .. }
                        | ManaProduction::TapGreatestControlledCreaturePower { .. }
                        | ManaProduction::TapManaAtCreaturePowerThreshold { .. }
                        | ManaProduction::TapChoiceAtCreaturePowerThreshold { .. }
                        | ManaProduction::Devotion
                        | ManaProduction::Tagged { .. } => unreachable!("resolved production"),
                        ManaProduction::Fixed(mana) => {
                            self.add_quality_mana(item.controller, mana, quality)
                        }
                        production @ (ManaProduction::Choice { .. }
                        | ManaProduction::ColorAmounts(_)
                        | ManaProduction::Combination { .. }
                        | ManaProduction::DistinctColorPair { .. }
                        | ManaProduction::Split(_)) => {
                            self.offer_effect_mana(
                                item.controller,
                                production,
                                std::array::from_fn(|i| i == item.controller.index()),
                                quality,
                            );
                            return;
                        }
                    }
                }
                Instruction::EventObjectDamagePlayers(players, amount) => {
                    self.event_object_damage_players(&item, players, i128::from(amount));
                }
                Instruction::CastSpellDamagePlayersScaled(players, value) => {
                    let amount = i128::try_from(self.item_amount(value, &item))
                        .capacity("spell damage amount exhausted");
                    self.event_object_damage_players(&item, players, amount);
                }
                Instruction::EventObjectDamageReceivedPlayers(players) => {
                    let amount =
                        i128::try_from(self.item_amount(AmountValue::DamageReceivedAmount, &item))
                            .capacity("damage received representation exhausted");
                    self.event_object_damage_players(&item, players, amount);
                }
                Instruction::DamageEventObjectController(amount) => {
                    self.damage_event_object_controller(&item, amount);
                }
                Instruction::DamageToEventObject(amount) => {
                    self.damage_to_event_object(&item, i128::from(amount));
                }
                Instruction::DamageToEventObjectScaled(amount) => {
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount representation exhausted");
                    self.damage_to_event_object(&item, amount);
                }
                Instruction::SetColors {
                    subject,
                    colors,
                    duration,
                } => {
                    let colors = match colors {
                        crate::cards::ColorValue::Fixed(mask) => mask,
                        crate::cards::ColorValue::Chosen => {
                            1 << self
                                .resolution_chosen_color()
                                .expect("preceding color choice")
                                .index()
                        }
                    };
                    let mut subjects = self.keyword_subjects(&item, subject);
                    if subject == Subject::Targets {
                        subjects.extend(item.targets.iter().filter_map(|bound| {
                            let spell = self.bound_stack_item(bound)?;
                            (spell.kind == StackKind::Spell)
                                .then(|| spell.source.expect("spell source").id)
                        }));
                    }
                    self.set_color_effects(&subjects, colors, duration);
                }
                Instruction::AnimateSource(spec) => self.animate_source(&item, spec),
                Instruction::AnimateSourceWithoutEquipment(spec) => self.change_source_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::AddCreatureWithoutEquipment,
                ),
                Instruction::BecomeLegendaryEquipment {
                    name,
                    equip,
                    power,
                    toughness,
                } => self.become_legendary_equipment(&item, name, equip, power, toughness),
                Instruction::AnimateSourceColored(spec, colors) => {
                    let _ = self.animate_source_colored(&item, spec, colors);
                }
                Instruction::AnimateSourceColoredWithBase {
                    spec,
                    colors,
                    value,
                } => {
                    let base = i128::try_from(self.item_amount(value, &item))
                        .capacity("animated base power and toughness exhausted");
                    let spec = crate::cards::AnimationSpec {
                        base: Some((base, base)),
                        ..*spec
                    };
                    self.animate_source_colored(&item, spec, colors);
                }
                Instruction::AnimateSourceColoredWithAbility { spec, colors, kind } => {
                    if let Some(form) = self.animate_source_colored(&item, *spec, colors) {
                        self.grant_recipient_ability(
                            form.object,
                            item.trigger_definition(),
                            kind,
                            form.timestamp,
                            form.expires_turn,
                        );
                    }
                }
                Instruction::AnimateSourceWithAbilityIfNoncreature { spec, kind } => {
                    self.animate_source_with_ability_if_noncreature(&item, spec, kind)
                }
                Instruction::AnimateTargetsWithAbility { spec, kind } => {
                    self.animate_targets_with_ability(&item, spec, kind)
                }
                Instruction::AnimateTargetsWithSourceStats(mut spec) => {
                    if let Some(stats) = self.source_base_setting_stats(&item) {
                        spec.base = Some((stats.power, stats.toughness));
                        self.change_targets_form(
                            &item,
                            spec,
                            characteristic_layers::AnimationTypeMode::AddCreature,
                        );
                    }
                }
                Instruction::AnimateTargets(spec) => self.change_targets_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::AddCreature,
                ),
                Instruction::AnimateTargetsWithBaseExceptSubtype { spec, subtype } => self
                    .change_targets_form(
                        &item,
                        spec,
                        characteristic_layers::AnimationTypeMode::AddCreatureWithBaseExceptSubtype(
                            subtype,
                        ),
                    ),
                Instruction::AnimateTargetsWithManaValueBase => self.change_targets_form(
                    &item,
                    crate::cards::AnimationSpec {
                        artifact: false,
                        creature_types: crate::cards::AnimationCreatureTypes::Unchanged,
                        base: None,
                        keywords: Keywords::NONE,
                        duration: crate::cards::AnimationDuration::Permanent,
                    },
                    characteristic_layers::AnimationTypeMode::AddCreatureWithManaValueBase,
                ),
                Instruction::AnimateTargetsWhileSourceRemains { artifact, base } => {
                    self.animate_targets_while_source_remains(&item, artifact, base)
                }
                Instruction::AnimateTargetsUntilNextTurn {
                    creature_types,
                    base,
                    keywords,
                } => self.animate_targets_until_next_turn(&item, creature_types, base, keywords),
                Instruction::AnimateTargetsWhileSourceTapped {
                    creature_types,
                    colors,
                    base,
                    keywords,
                } => self.animate_targets_while_source_tapped(
                    &item,
                    crate::cards::AnimationSpec {
                        artifact: false,
                        creature_types: crate::cards::AnimationCreatureTypes::Additional(
                            creature_types,
                        ),
                        base: Some(base),
                        keywords,
                        duration: crate::cards::AnimationDuration::Permanent,
                    },
                    Some(colors),
                ),
                Instruction::AnimateArtifactTargetsWhileSourceTapped { base } => self
                    .animate_targets_while_source_tapped(
                        &item,
                        crate::cards::AnimationSpec {
                            artifact: true,
                            creature_types: crate::cards::AnimationCreatureTypes::Unchanged,
                            base: Some(base),
                            keywords: Keywords::NONE,
                            duration: crate::cards::AnimationDuration::Permanent,
                        },
                        None,
                    ),
                Instruction::ChangeTargetCreatureForm(spec) => self.change_targets_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::PreserveCardTypes,
                ),
                Instruction::ReplaceTargetCreatureForm(spec) => self.change_targets_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::ReplaceWithCreature,
                ),
                Instruction::ReplaceSourceCreatureForm(spec) => self.change_source_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::ReplaceWithCreature,
                ),
                Instruction::AnimateSubject { subject, spec } => {
                    self.animate_subject(&item, subject, spec)
                }
                Instruction::AnimateNoncreatureTargets(spec) => {
                    self.animate_noncreature_targets(&item, spec)
                }
                Instruction::AddArtifactToTargets => self.add_artifact_to_targets(&item),
                Instruction::AddCharacteristics { subject, addition } => {
                    self.add_characteristics(&item, subject, addition);
                }
                Instruction::ChangeSourceCreatureForm(spec) => self.change_source_form(
                    &item,
                    spec,
                    characteristic_layers::AnimationTypeMode::PreserveCardTypes,
                ),
                Instruction::BecomeNamedLegendaryCreature {
                    name,
                    base,
                    ability,
                } => {
                    self.become_named_legendary_creature(&item, name, base, ability);
                }
                Instruction::SetCreatureForm {
                    types,
                    colors,
                    base,
                } => self.change_target_forms_scaled(
                    &item,
                    crate::cards::AnimationCreatureTypes::Named(types),
                    Some(colors),
                    base,
                    Keywords::NONE,
                    characteristic_layers::AnimationTypeMode::PreserveCardTypes,
                ),
                Instruction::AnimateTargetsScaled {
                    creature_types,
                    colors,
                    size,
                    keywords,
                } => self.change_target_forms_scaled(
                    &item,
                    creature_types,
                    Some(colors),
                    size,
                    keywords,
                    characteristic_layers::AnimationTypeMode::AddCreature,
                ),
                Instruction::AnimateTargetsScaledKeepingColors {
                    creature_types,
                    size,
                    keywords,
                } => self.change_target_forms_scaled(
                    &item,
                    creature_types,
                    None,
                    size,
                    keywords,
                    characteristic_layers::AnimationTypeMode::AddCreature,
                ),
                Instruction::MoveAllCountersFromSource => {
                    self.move_source_counter_inventory(&item);
                }
                Instruction::PutRandomMissingCounter(kinds) => {
                    self.put_random_missing_counter(&item, kinds);
                }
                Instruction::MoveCountersFromSource { kind, amount } => {
                    self.move_counters_from_source(&item, kind, amount)
                }
                Instruction::IfSourceCreatureSubtype { subtype, skip } => {
                    let matches = item.source.is_some_and(|source| {
                        if self.on_battlefield(source.id)
                            && self.object_ref(source.id) == source.object
                        {
                            self.is_creature(source.id) && self.has_subtype(source.id, subtype)
                        } else {
                            source.facts.kinds & 1 != 0
                                && source
                                    .facts
                                    .granted_subtypes
                                    .has(source.facts.card, subtype)
                        }
                    });
                    if !matches {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfSourceCanReceiveCounters { skip }
                | Instruction::IfSubjectCanReceiveCounters { skip, .. } => {
                    let subject = match instruction {
                        Instruction::IfSubjectCanReceiveCounters { subject, .. } => subject,
                        _ => Subject::Source,
                    };
                    let payable = self
                        .resolution_counter_subject(&item, subject)
                        .is_some_and(|object| !replacements::counters_prohibited(self, object));
                    if !payable {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::PaySourceCounterPlacement {
                    player,
                    kind,
                    amount,
                }
                | Instruction::PaySubjectCounterPlacement {
                    player,
                    kind,
                    amount,
                    ..
                } => {
                    let subject = match instruction {
                        Instruction::PaySubjectCounterPlacement { subject, .. } => subject,
                        _ => Subject::Source,
                    };
                    if let Some(object) = self.resolution_counter_subject(&item, subject)
                        && let Some(payer) = self.program_players(player, &item).next()
                    {
                        self.pay_resolution_counter_placement(
                            object,
                            payer,
                            kind,
                            u64::from(amount),
                        );
                    }
                }
                Instruction::AnimateSourceIfNoncreature { spec, ability } => {
                    self.animate_source_if_noncreature(&item, spec, ability)
                }
                Instruction::EachPlayerSearchesForBasicLand => {
                    let active = self.state.active;
                    self.state.resolving.as_mut().unwrap().optional_searches =
                        Some(Box::new(super::search::OptionalSearchSequence {
                            players: [active, active.other()],
                            next: 0,
                            land_controller_only: false,
                            tapped: false,
                            simultaneous: Some([None; 2]),
                            maximum: 1,
                        }));
                }
                Instruction::DestroyLandAndSearch
                | Instruction::DestroyLandThenControllerMaySearch
                | Instruction::DestroyThenControllerMaySearchExtraBasicForLand => self
                    .destroy_land_and_search(
                        &item,
                        instruction != Instruction::DestroyLandAndSearch,
                        instruction == Instruction::DestroyThenControllerMaySearchExtraBasicForLand,
                    ),
                Instruction::SearchLibraryAndGraveyardWithXCounters {
                    filter,
                    counter,
                    haste_at,
                } => {
                    self.start_zone_search(
                        &item,
                        filter,
                        Some(item.x.unwrap_or(0)),
                        Some(counter),
                        haste_at,
                    );
                    return;
                }
                Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(filter)
                | Instruction::SearchLibraryAndOrGraveyardToBattlefield(filter) => {
                    let maximum = matches!(
                        instruction,
                        Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(_)
                    )
                    .then_some(item.x.unwrap_or(0));
                    self.start_zone_search(&item, filter, maximum, None, None);
                    return;
                }
                Instruction::SearchLibraryAndOrGraveyardToHand(filter)
                | Instruction::SearchRequiredLibraryAndOrGraveyardToHand(filter) => {
                    let may_decline = matches!(
                        instruction,
                        Instruction::SearchLibraryAndOrGraveyardToHand(_)
                    );
                    self.start_zone_hand_search(&item, filter, may_decline);
                    return;
                }
                Instruction::SearchLibraryGraveyardOrOutsideToHand(filter) => {
                    self.start_combined_hand_search(&item, filter);
                    return;
                }
                Instruction::SearchHandAndOrLibrary(filter)
                | Instruction::SearchGraveyardHandAndOrLibrary(filter)
                | Instruction::SearchGraveyardHandAndOrLibraryAttachedToSource(filter) => {
                    let include_graveyard =
                        !matches!(instruction, Instruction::SearchHandAndOrLibrary(_));
                    let attach_to = matches!(
                        instruction,
                        Instruction::SearchGraveyardHandAndOrLibraryAttachedToSource(_)
                    )
                    .then(|| {
                        item.source
                            .expect("attachment search requires a source")
                            .object
                    });
                    self.start_hand_library_search(
                        item.controller,
                        filter,
                        include_graveyard,
                        attach_to,
                    );
                    return;
                }
                Instruction::SearchGraveyardHandLibraryForNames(names) => {
                    self.start_named_hand_library_search(item.controller, names);
                    return;
                }
                Instruction::SearchCreatureManaValue { .. }
                | Instruction::SearchCreatureBelowDepartureManaValueTapped
                | Instruction::SearchCreatureBelowCastManaValue
                | Instruction::SearchSharingSourceColor { .. }
                | Instruction::SearchCreatureExactManaValueWithoutShuffle(_)
                | Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue => {
                    let defer_shuffle = matches!(
                        instruction,
                        Instruction::SearchCreatureExactManaValueWithoutShuffle(_)
                    );
                    let (filter, destination, reveal) = match instruction {
                        Instruction::SearchCreatureExactManaValueWithoutShuffle(amount) => {
                            let value =
                                u64::try_from(self.item_amount(amount, &item)).unwrap_or(u64::MAX);
                            (
                                crate::SearchFilter::KindsManaValue {
                                    kinds: 1,
                                    minimum: value,
                                    maximum: value,
                                },
                                crate::SearchDestination::Hand,
                                true,
                            )
                        }
                        Instruction::SearchSharingSourceColor { kinds, destination } => {
                            let source = item.source.expect("source color search");
                            let colors = if self.on_battlefield(source.id)
                                && self.object_ref(source.id) == source.object
                            {
                                self.object_view(source.id).colors
                            } else {
                                item.source_quantity_lki
                                    .as_ref()
                                    .and_then(|facts| facts.colors)
                                    .unwrap_or(source.facts.colors)
                            };
                            (
                                crate::SearchFilter::KindsSharingColors { kinds, colors },
                                destination,
                                false,
                            )
                        }
                        Instruction::SearchCreatureBelowDepartureManaValueTapped
                        | Instruction::SearchCreatureBelowCastManaValue => {
                            let bound =
                                if instruction == Instruction::SearchCreatureBelowCastManaValue {
                                    item.cast_event
                                        .as_ref()
                                        .expect("captured creature spell")
                                        .mana_value
                                } else {
                                    item.event_object
                                        .as_ref()
                                        .and_then(|event| event.target_mana_value(self))
                                        .expect("captured departure mana value")
                                };
                            let filter = match bound.checked_sub(1) {
                                Some(maximum) => crate::SearchFilter::KindsManaValue {
                                    kinds: 1,
                                    minimum: 0,
                                    maximum,
                                },
                                None => crate::SearchFilter::AnyOf(&[]),
                            };
                            (filter, crate::SearchDestination::Battlefield, false)
                        }
                        Instruction::SearchCreatureManaValue {
                            maximum,
                            destination,
                        } => {
                            let maximum =
                                u64::try_from(self.item_amount(maximum, &item)).unwrap_or(u64::MAX);
                            (
                                crate::SearchFilter::KindsManaValue {
                                    kinds: 1,
                                    minimum: 0,
                                    maximum,
                                },
                                destination,
                                true,
                            )
                        }
                        _ => {
                            let maximum = item
                                .event_object
                                .as_ref()
                                .and_then(|event| event.target_mana_value(self))
                                .expect("Aura entry mana value");
                            (
                                crate::SearchFilter::AuraWithoutSharedNameAtMost(maximum),
                                crate::SearchDestination::BattlefieldAttachedToSource,
                                false,
                            )
                        }
                    };
                    self.state.resolving.as_mut().unwrap().search =
                        Some(Box::new(search::SearchChoice {
                            defer_shuffle,
                            spec: SearchSpec {
                                filter,
                                maximum: 1,
                                destination,
                                tapped: instruction
                                    == Instruction::SearchCreatureBelowDepartureManaValueTapped,
                                reveal,
                            },
                            entry_counters: &[],
                            minimum: 0,
                            different_names: false,
                            include_graveyard: false,
                            distinct_colors: 0,
                            distinct_powers: false,
                            paired_qualities: None,
                            selected: Vec::new(),
                            distributed: None,
                            revealed_cohort: None,
                            destination_pending: false,
                        }));
                    self.state.pending = Pending::EffectSearch {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::SearchTwoQualitiesToHand(roles) => {
                    self.state.resolving.as_mut().unwrap().search =
                        Some(Box::new(search::SearchChoice {
                            spec: SearchSpec {
                                filter: crate::SearchFilter::AnyOf(roles),
                                maximum: 2,
                                destination: crate::SearchDestination::Hand,
                                tapped: false,
                                reveal: true,
                            },
                            defer_shuffle: false,
                            entry_counters: &[],
                            minimum: 0,
                            different_names: false,
                            include_graveyard: false,
                            distinct_colors: 0,
                            distinct_powers: false,
                            paired_qualities: Some(roles),
                            selected: Vec::new(),
                            distributed: None,
                            revealed_cohort: None,
                            destination_pending: false,
                        }));
                    self.state.pending = Pending::EffectSearch {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::SearchLibraryAndGraveyardToExile(filter) => {
                    self.state.resolving.as_mut().unwrap().search =
                        Some(Box::new(search::SearchChoice {
                            spec: SearchSpec {
                                filter,
                                maximum: u64::MAX,
                                destination: crate::SearchDestination::ExileAndRemember,
                                tapped: false,
                                reveal: false,
                            },
                            defer_shuffle: false,
                            entry_counters: &[],
                            minimum: 0,
                            different_names: false,
                            include_graveyard: true,
                            distinct_colors: 0,
                            distinct_powers: false,
                            paired_qualities: None,
                            selected: Vec::new(),
                            distributed: None,
                            revealed_cohort: None,
                            destination_pending: false,
                        }));
                    self.state.pending = Pending::EffectSearch {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::SearchFor { spec, .. }
                | Instruction::Search(spec)
                | Instruction::SearchWithoutShuffle(spec)
                | Instruction::SearchDistinctColors { spec, .. }
                | Instruction::SearchDistinctPowers(spec)
                | Instruction::SearchCreaturesUpToChosenX(spec)
                | Instruction::SearchScaled { spec, .. }
                | Instruction::SearchDamageReceived(spec)
                | Instruction::SearchCreatureWithMoreColorsThanSacrificed(spec)
                | Instruction::SearchCreatureWithTargetName(spec)
                | Instruction::SearchTargetController(spec)
                | Instruction::SearchTargetControllerWithEntryCounters { spec, .. }
                | Instruction::SearchWithEntryCounters { spec, .. }
                | Instruction::SearchTargetPlayer(spec)
                | Instruction::SearchTargetPlayerMovedCount(spec)
                | Instruction::SearchRequired(spec)
                | Instruction::SearchDifferentNames(spec)
                | Instruction::SearchDifferentNamesWithoutShuffle(spec)
                | Instruction::SearchDifferentNamesChosenX(spec)
                | Instruction::SearchLibraryGraveyardCreaturesDifferentNamesUpToX(spec) => {
                    let mut spec = spec;
                    let distinct_colors =
                        if let Instruction::SearchDistinctColors { colors, .. } = instruction {
                            assert!(colors & !0x1f == 0, "only WUBRG search roles");
                            spec.filter = crate::SearchFilter::Colors(colors);
                            spec.maximum = spec.maximum.min(u64::from(colors.count_ones()));
                            colors
                        } else {
                            0
                        };
                    let include_graveyard = matches!(
                        instruction,
                        Instruction::SearchLibraryGraveyardCreaturesDifferentNamesUpToX(_)
                    );
                    if include_graveyard
                        || matches!(instruction, Instruction::SearchCreaturesUpToChosenX(_))
                    {
                        assert_eq!(
                            spec.filter,
                            crate::SearchFilter::Creature,
                            "chosen-X creature search requires a creature filter"
                        );
                        spec.filter = crate::SearchFilter::KindsManaValue {
                            kinds: 1,
                            minimum: 0,
                            maximum: u64::from(item.x.unwrap_or(0)),
                        };
                    }
                    if let Instruction::SearchScaled { maximum, .. } = instruction {
                        spec.maximum =
                            u64::try_from(self.item_amount(maximum, &item)).unwrap_or(u64::MAX);
                    }
                    if matches!(instruction, Instruction::SearchDamageReceived(_)) {
                        spec.maximum = u64::try_from(
                            item.damage_received.as_ref().expect("damage event").amount,
                        )
                        .unwrap_or(u64::MAX);
                    }
                    if matches!(
                        instruction,
                        Instruction::SearchCreatureWithMoreColorsThanSacrificed(_)
                    ) {
                        let Some((_, colors)) = item
                            .paid_additional_cost
                            .as_ref()
                            .and_then(|paid| paid.sacrificed_characteristics)
                        else {
                            continue;
                        };
                        spec.filter = crate::SearchFilter::CreatureColorCount(
                            u8::try_from(colors.count_ones() + 1).expect("color count"),
                        );
                    }
                    if matches!(instruction, Instruction::SearchCreatureWithTargetName(_)) {
                        let Some(object) = item
                            .targets
                            .first()
                            .filter(|target| self.same_target_object(**target))
                            .and_then(|target| target.object)
                        else {
                            continue;
                        };
                        spec.filter = crate::SearchFilter::KindsWithName {
                            kinds: 1,
                            name: self.object_name(object.card),
                        };
                    }
                    if matches!(instruction, Instruction::SearchDifferentNamesChosenX(_)) {
                        spec.maximum = u64::from(item.x.unwrap_or(0));
                    }
                    if matches!(instruction, Instruction::SearchTargetPlayerMovedCount(_)) {
                        spec.maximum = self
                            .state
                            .resolving
                            .as_ref()
                            .unwrap()
                            .moved_count
                            .unwrap_or(0);
                    }
                    let player = if let Instruction::SearchFor { player, .. } = instruction {
                        let Some(player) = self.program_players(player, &item).next() else {
                            continue;
                        };
                        player
                    } else if matches!(
                        instruction,
                        Instruction::SearchTargetController(_)
                            | Instruction::SearchTargetControllerWithEntryCounters { .. }
                    ) {
                        let Some(player) = self.resolution_target_controller() else {
                            continue;
                        };
                        player
                    } else if matches!(
                        instruction,
                        Instruction::SearchTargetPlayer(_)
                            | Instruction::SearchTargetPlayerMovedCount(_)
                    ) {
                        let Some(player) = self.program_players(PlayerSet::Targeted, &item).next()
                        else {
                            continue;
                        };
                        player
                    } else {
                        item.controller
                    };
                    let minimum = if matches!(
                        instruction,
                        Instruction::SearchRequired(_)
                            | Instruction::SearchFor { required: true, .. }
                    ) {
                        assert_eq!(
                            spec.filter,
                            crate::SearchFilter::Any,
                            "required searches must not require finding a hidden quality"
                        );
                        spec.maximum.min(
                            u64::try_from(self.library_card_count(player)).expect("library length"),
                        )
                    } else {
                        0
                    };
                    self.state.resolving.as_mut().unwrap().search =
                        Some(Box::new(search::SearchChoice {
                            defer_shuffle: matches!(
                                instruction,
                                Instruction::SearchWithoutShuffle(_)
                                    | Instruction::SearchDifferentNamesWithoutShuffle(_)
                            ),
                            spec,
                            entry_counters: match instruction {
                                Instruction::SearchTargetControllerWithEntryCounters {
                                    amounts,
                                    ..
                                }
                                | Instruction::SearchWithEntryCounters { amounts, .. } => amounts,
                                _ => &[],
                            },
                            minimum,
                            include_graveyard,
                            different_names: include_graveyard
                                || matches!(
                                    instruction,
                                    Instruction::SearchDifferentNames(_)
                                        | Instruction::SearchDifferentNamesWithoutShuffle(_)
                                        | Instruction::SearchDifferentNamesChosenX(_)
                                ),
                            distinct_colors,
                            distinct_powers: matches!(
                                instruction,
                                Instruction::SearchDistinctPowers(_)
                            ),
                            paired_qualities: None,
                            selected: Vec::new(),
                            distributed: None,
                            revealed_cohort: None,
                            destination_pending: false,
                        }));
                    self.state.pending = Pending::EffectSearch { player };
                    return;
                }
                Instruction::PutRemainingRevealedSearchInHand => {
                    self.put_remaining_revealed_search_in_hand()
                }
                Instruction::ShuffleAfterSearches => {
                    if std::mem::take(
                        &mut self
                            .state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .deferred_search_shuffle,
                    ) {
                        self.shuffle_library_cards(item.controller);
                    }
                }
                Instruction::SearchSacrificedManaValue { increment, .. }
                | Instruction::SearchSacrificedCreatureTypeAndManaValue { increment } => {
                    let paid_mana_value = resolution
                        .sacrificed_mana_value
                        .or_else(|| item.sacrificed_mana_value.as_deref().copied());
                    let Some(value) = paid_mana_value else {
                        continue;
                    };
                    let value = value
                        .checked_add(u64::from(increment))
                        .expect("sacrifice search mana value");
                    let filter =
                        if let Instruction::SearchSacrificedManaValue { kinds, .. } = instruction {
                            SearchFilter::KindsManaValue {
                                kinds,
                                minimum: value,
                                maximum: value,
                            }
                        } else {
                            SearchFilter::SharesSacrificedCreatureTypeAtManaValue(value)
                        };
                    self.state.resolving.as_mut().unwrap().search =
                        Some(Box::new(search::SearchChoice {
                            defer_shuffle: false,
                            spec: SearchSpec {
                                filter,
                                maximum: 1,
                                destination: crate::SearchDestination::Battlefield,
                                tapped: false,
                                reveal: false,
                            },
                            entry_counters: &[],
                            minimum: 0,
                            different_names: false,
                            include_graveyard: false,
                            distinct_colors: 0,
                            distinct_powers: false,
                            paired_qualities: None,
                            selected: Vec::new(),
                            distributed: None,
                            revealed_cohort: None,
                            destination_pending: false,
                        }));
                    self.state.pending = Pending::EffectSearch {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::CaptureEntryResult => {
                    self.state.resolving.as_mut().unwrap().search_result =
                        Some(Box::new(search::SearchResult {
                            capture_next_entry: true,
                            ..search::SearchResult::default()
                        }));
                }
                Instruction::ChooseEntryResultCounter(kind) => {
                    self.choose_entry_result_counter(kind);
                }
                Instruction::ReflexiveForEntryResult { ability } => {
                    if let Some(entrant) = self.captured_entry_result() {
                        self.queue_reflexive(&item, ability, Some(entrant));
                    }
                }
                Instruction::AddEntryResultCharacteristics(addition) => {
                    if let Some(recipient) = self.captured_entry_result() {
                        self.add_characteristics_to(&[recipient], addition);
                    }
                }
                Instruction::PutCountersOnOwnEntryResults { kind, amount } => {
                    let recipients =
                        self.captured_entry_results_by_controller(item.controller, true);
                    self.effect_counters(
                        recipients
                            .into_iter()
                            .map(|object| (object, Counters::of(kind, u64::from(amount))))
                            .collect(),
                        replacements::ResumeMode::Program,
                    );
                }
                Instruction::TapOtherEntryResults => {
                    let ids = self
                        .captured_entry_results_by_controller(item.controller, false)
                        .into_iter()
                        .map(|object| object.card)
                        .collect::<Vec<_>>();
                    self.tap_objects_as(item.controller, &ids);
                }
                Instruction::IfEntryResultSubtype { subtypes, skip } => {
                    if !self.captured_entry_result_has_subtype(subtypes) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::CopyNonlegendaryEntryResult { base } => {
                    if let Some(recipient) = self.captured_entry_result()
                        && !self.object_view(recipient.card).is_legendary()
                    {
                        let recipe =
                            self.copiable_recipe(recipient)
                                .with_exceptions(CopyExceptions {
                                    base: Some(base),
                                    ..CopyExceptions::NONE
                                });
                        self.stage_copy_recipes(item.controller, vec![recipe], 1, false);
                    }
                }
                Instruction::AnimateEntryResultIfSubtype { subtype, spec } => {
                    if let Some(recipient) = self.captured_entry_result()
                        && self.has_subtype(recipient.card, subtype)
                    {
                        self.change_object_form(
                            recipient,
                            spec,
                            characteristic_layers::AnimationTypeMode::AddCreature,
                        );
                    }
                }
                Instruction::PutEntryResultCountersIfKinds {
                    kinds,
                    kind,
                    amount,
                } => {
                    if let Some(recipient) = self.captured_entry_result()
                        && self.current_kinds(recipient.card) & kinds != 0
                    {
                        self.effect_counters(
                            vec![(recipient, Counters::of(kind, u64::from(amount)))],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::GrantEntryResultKeywordsUntilNextTurn(keywords) => {
                    if let (Some(recipient), Some(source)) =
                        (self.captured_entry_result(), item.source)
                    {
                        self.grant_keywords_until_next_turn(
                            &[recipient.card],
                            source.object,
                            item.controller,
                            keywords,
                        );
                    }
                }
                Instruction::GrantEntryResultKeywords {
                    keywords,
                    permanent,
                } => {
                    if let (Some(recipient), Some(source)) =
                        (self.captured_entry_result(), item.source)
                    {
                        if permanent {
                            self.grant_keyword_effects_for_incarnation(
                                &[recipient.card],
                                source.object,
                                keywords,
                            );
                        } else {
                            self.grant_keyword_effects(&[recipient.card], source.object, keywords);
                        }
                    }
                }
                Instruction::GrantEntryResultTriggers(abilities) => {
                    if let Some(recipient) = self.captured_entry_result() {
                        let timestamp = self.next_role_timestamp();
                        self.grant_permanent_triggers(&item, recipient, abilities, timestamp);
                    }
                }
                Instruction::GrantEntryResultPermanentAbility(kind) => {
                    if let Some(recipient) = self.captured_entry_result() {
                        let timestamp = self.next_role_timestamp();
                        self.grant_recipient_ability(
                            recipient,
                            item.trigger_definition(),
                            kind,
                            timestamp,
                            None,
                        );
                    }
                }
                Instruction::ScheduleEntryResultExile { own_end_step } => {
                    if item.source.is_some()
                        && let Some(recipient) = self.captured_entry_result()
                    {
                        self.register_delayed_return_exile(&item, recipient);
                        if let Some(rows) = self.state.delayed_returns.as_mut() {
                            rows.last_mut().unwrap().view.own_end_step = own_end_step;
                        }
                    }
                }
                Instruction::ReturnGraveyardWithDelayedSacrifice(filter) => {
                    self.return_graveyard_with_delayed_sacrifice(&item, filter);
                }
                Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(keywords) => {
                    let moves = self.graveyard_target_entries_with_keywords(&item, keywords, false);
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnGraveyardTargetsWithHasteAndDelayedSacrifice {
                    permanent_haste,
                } => {
                    let moves = self.graveyard_target_entries_with_keywords(
                        &item,
                        Keywords::HASTE,
                        permanent_haste,
                    );
                    self.stage_entries_with_delayed_sacrifice(moves, &item);
                }
                Instruction::ReturnGraveyardEquipmentAttachedToSource => {
                    self.return_equipment_targets_attached_to_source(&item);
                }
                Instruction::AnimatePermanentGroup { filters, spec } => {
                    self.animate_permanent_group(&item, filters, spec);
                }
                Instruction::CaptureSearchResult => {
                    self.state.resolving.as_mut().unwrap().search_result =
                        Some(Box::new(search::SearchResult::default()));
                }
                Instruction::CastExiledSearchResultFreeUpTo(maximum) => {
                    if self.offer_exiled_search_result_free_cast(item.controller, maximum) {
                        return;
                    }
                }
                Instruction::CastExiledSearchResultPaid => {
                    if let Some(object) = self.exiled_search_result() {
                        self.offer_cards_paid_cast(
                            item.controller,
                            Zone::Exile,
                            vec![object],
                            Some(1),
                        );
                        return;
                    }
                }
                Instruction::GrantFaceDownSearchResultPlay => {
                    if let Some(object) = self.exiled_search_result()
                        && self.exiled_face_down(object)
                    {
                        self.grant_face_down_exile_play(object, &[item.controller], false);
                    }
                }
                Instruction::PutExiledSearchResultInHand => {
                    if let Some(object) = self.exiled_search_result() {
                        self.move_object(object.card, Zone::Hand);
                    }
                }
                Instruction::IfSearchedCardCheaperThanSacrificed { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let found = resolution
                        .search_result
                        .as_ref()
                        .and_then(|frame| frame.found_mana_value);
                    if !found
                        .zip(item.sacrificed_mana_value.as_deref())
                        .is_some_and(|(found, sacrificed)| found < *sacrificed)
                    {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfSearchedCardLegendary { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if !resolution
                        .search_result
                        .as_ref()
                        .is_some_and(|frame| frame.found_legendary)
                    {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfSearchedCardHasKinds { kinds, skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if !resolution
                        .search_result
                        .as_ref()
                        .is_some_and(|frame| frame.found_kinds & kinds != 0)
                    {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfSearchPutInHand { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if !resolution
                        .search_result
                        .as_ref()
                        .is_some_and(|result| result.put_in_hand)
                    {
                        resolution.pc += skip;
                    }
                }
                Instruction::BeholdToUntapSearchResult(subtype) => {
                    if self.start_behold_search_result(&item, subtype) {
                        return;
                    }
                }
                Instruction::MayBehold { subtype, .. } => {
                    self.start_optional_behold(&item, subtype);
                    return;
                }
                Instruction::IfBeheld { beheld, skip } => {
                    if item.cast.is_some_and(|cast| cast.beheld == Some(true)) != beheld {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::AnimateSearchResultWithCounters {
                    spec,
                    colors,
                    counter,
                    amount,
                } => {
                    self.animate_search_result_with_counters(&item, spec, colors, counter, amount);
                }
                Instruction::UntapSearchResultIfLandsAtLeast(minimum) => {
                    let lands = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.current_kinds(*id as CardId) & 2 != 0
                        })
                        .count();
                    let entered = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .search_result
                        .as_ref()
                        .and_then(|result| result.entered);
                    if lands >= minimum as usize
                        && let Some(land) = entered
                        && self.object_ref(land.card) == land
                        && self.on_battlefield(land.card)
                    {
                        self.untap_objects(&[land.card], untap_rules::UntapCause::Effect);
                    }
                    self.state.resolving.as_mut().unwrap().search_result = None;
                }
                Instruction::RevealTopDrawIfArtifact => {
                    self.reveal_top_draw_if(&item, |game, id, _| game.current_kinds(id) & 16 != 0);
                }
                Instruction::RevealTopTransformSourceIf(filter) => {
                    self.reveal_top_transform_source_if(&item, filter)
                }
                Instruction::RevealTopDrawIf(filter) => {
                    let chosen_type = self.source_chosen_creature_type(&item);
                    self.reveal_top_draw_if(&item, |game, id, _| {
                        game.library_selection_matches(filter, id, chosen_type)
                    });
                }
                Instruction::RevealTopMoveIfPermanent => {
                    self.reveal_top_move_if(&item, |_, reveal| {
                        reveal.card.kind_mask() & (1 | 2 | 16 | 32 | 64 | 128 | 256) != 0
                    });
                }
                Instruction::RevealTopMoveIf(filter)
                | Instruction::RevealTopMoveIfElseMayBottom(filter) => {
                    let chosen_type = self.source_chosen_creature_type(&item);
                    let unmatched = self.reveal_top_move_if(&item, |game, reveal| {
                        game.library_selection_matches(filter, reveal.object.card, chosen_type)
                    });
                    if unmatched
                        && matches!(instruction, Instruction::RevealTopMoveIfElseMayBottom(_))
                        && self.start_optional_bottom_of_top(&item)
                    {
                        return;
                    }
                }
                Instruction::RevealEachTopForNonlandPermanents => {
                    self.reveal_top_for_nonland_permanents()
                }
                Instruction::LookTopMayRevealForManaThenHand {
                    minimum_colored_symbols,
                    amount,
                } => {
                    if self.start_top_mana_offer(item.controller, minimum_colored_symbols, amount) {
                        return;
                    }
                }
                Instruction::RevealTopToHandLoseManaValue => {
                    self.reveal_top_to_hand_lose_mana_value(&item, PlayerSet::Controller)
                }
                Instruction::RevealTopToHandLoseManaValueFor(players) => {
                    self.reveal_top_to_hand_lose_mana_value(&item, players);
                }
                Instruction::RevealTargetTopsToHandLoseOtherManaValue => {
                    self.reveal_target_tops_to_hand_lose_other_mana_value(&item)
                }
                Instruction::ExileSourceReturnTransformed { counter } => {
                    self.exile_source_return_transformed(&item, counter)
                }
                Instruction::ExileBattlefieldSourceReturn {
                    transformed,
                    under_owner,
                } => self.exile_battlefield_source_return(&item, transformed, under_owner),
                Instruction::ExileBattlefieldSourceReturnToOpponent => {
                    self.blink_source_under_opponent(&item);
                }
                Instruction::ReturnGraveyardSourceTransformed => {
                    self.return_graveyard_source_transformed(&item)
                }
                Instruction::ReturnDepartedSourceTransformed => {
                    self.return_departed_source_transformed(&item, false, &[])
                }
                Instruction::ReturnDepartedSourceTransformedTapped { counters } => {
                    self.return_departed_source_transformed(&item, true, counters)
                }
                Instruction::ReturnCraftedSourceTransformed => {
                    self.return_crafted_source_transformed(&item)
                }
                Instruction::ExileOpponentTopFaceDownPlayX => {
                    self.exile_opponent_top_face_down_play_x(&item)
                }
                Instruction::ExileLibraryTopFaceDownPlay {
                    library,
                    beneficiary,
                    amount,
                    spend_any_mana,
                } => {
                    self.exile_library_top_face_down_play(
                        &item,
                        library,
                        beneficiary,
                        amount,
                        spend_any_mana,
                    );
                }
                Instruction::ExileEachLibraryExceptBottomFaceDown(keep) => {
                    self.exile_each_library_except_bottom_face_down(keep);
                }
                Instruction::ExileTopFaceDownPlay { amount, subtype } => {
                    self.exile_top_face_down_play(&item, amount, subtype)
                }
                Instruction::ExileTopPlayBoostSourceIfSubtype {
                    subtype,
                    power,
                    toughness,
                } => {
                    self.exile_top_play_boost_source(&item, subtype, power, toughness);
                }
                Instruction::RevealHandForControlledCast(amount) => {
                    if self.start_hand_subset_controlled_cast(&item, amount) {
                        return;
                    }
                }
                Instruction::MarkCastDreamExile => self.mark_cast_dream_exile(&item),
                Instruction::CastOwnedDreamCard => {
                    self.start_dream_free_cast(item.controller);
                    return;
                }
                Instruction::ExileUntilNonlandCastByDiscarding => {
                    if self.offer_first_exiled_nonland_for_discard(item.controller) {
                        return;
                    }
                }
                Instruction::ExileNonlandLifeFreeCast => {
                    if self.exile_nonland_life_free_cast(item.controller) {
                        return;
                    }
                }
                Instruction::ExileUntilTotalManaValue { players, minimum }
                | Instruction::ExileUntilManaValueFreeCast { players, minimum } => {
                    let permission =
                        matches!(instruction, Instruction::ExileUntilManaValueFreeCast { .. })
                            .then_some(item.controller);
                    for owner in self.program_players(players, &item) {
                        self.exile_until_total_mana_value(owner, minimum, permission);
                    }
                }
                Instruction::ExileTopChoosePlayScaled { amount, next_turn } => {
                    let count = self.item_amount(amount, &item);
                    if self.exile_top_choose_play(item.controller, count, next_turn) {
                        return;
                    }
                }
                Instruction::ExileOpponentTopChooseLandPlayWhileExiled(amount) => {
                    let count = self.item_amount(amount, &item);
                    if self.exile_opponent_top_choose_land_play_while_exiled(item.controller, count)
                    {
                        return;
                    }
                }
                Instruction::ExileDeathCounterTotalUntilNextEnd => {
                    let amount = self.item_amount(AmountValue::DeathEventCounterTotal, &item);
                    self.exile_top_play_until_next_end_step(item.controller, amount);
                }
                Instruction::ExileTopChoosePlay { amount, next_turn } => {
                    if self.exile_top_choose_play(item.controller, u128::from(amount), next_turn) {
                        return;
                    }
                }
                Instruction::RandomLinkedExileToBattlefield => {
                    self.random_linked_exile_to_battlefield(&item)
                }
                Instruction::ExileTopPlayScaled { amount, next_turn } => {
                    let count = self.item_amount(amount, &item);
                    self.exile_top_play(item.controller, count, next_turn);
                }
                Instruction::ExileTopPlayForPlayer {
                    player,
                    amount,
                    next_turn,
                } => {
                    if let Some(player) = self.program_players(player, &item).next() {
                        let count = self.item_amount(amount, &item);
                        self.exile_top_play(player, count, next_turn);
                    }
                }
                Instruction::ReplaceNextDrawWithTopExilePlay(players) => {
                    let source = item.source.expect("draw replacement source").object;
                    for player in self.program_players(players, &item) {
                        self.replace_next_draw_with_top_exile_play(player, source);
                    }
                }
                Instruction::ExileEachTopWithCollectionCounter => {
                    self.exile_each_top_with_collection_counter(item.controller);
                }
                Instruction::ExileTopLibrary { players, amount }
                | Instruction::AppendTopLibraryToRememberedExile { players, amount }
                | Instruction::ExileTopLibraryRemember { players, amount }
                | Instruction::ExileTopLibraryRememberLinked { players, amount } => {
                    let count = self.item_amount(amount, &item);
                    let ids = self
                        .program_players(players, &item)
                        .flat_map(|player| exile::top_library_cards(self, player, count))
                        .collect::<Vec<_>>();
                    let events = self.move_objects_raw(&ids, Zone::Exile);
                    if matches!(
                        instruction,
                        Instruction::ExileTopLibraryRememberLinked { .. }
                    ) {
                        self.remember_linked_exile_events(&item, &events);
                    }
                    if !matches!(instruction, Instruction::ExileTopLibrary { .. }) {
                        let resolution = self.state.resolving.as_mut().unwrap();
                        let actual = events
                            .iter()
                            .filter(|event| event.moved && event.destination == Zone::Exile);
                        resolution.exiled_library_land =
                            actual.clone().any(|event| event.before.kinds & 2 != 0);
                        resolution.exiled_library_nonland =
                            actual.clone().any(|event| event.before.kinds & 2 == 0);
                        if !matches!(
                            instruction,
                            Instruction::AppendTopLibraryToRememberedExile { .. }
                        ) {
                            resolution.milled.clear();
                        }
                        resolution
                            .milled
                            .extend(actual.flat_map(|event| event.objects_after()));
                    }
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::ChooseExileForAnyColorPlayThroughNextTurn { owner } => {
                    if let Some(owner) = self.program_players(owner, &item).next()
                        && self.start_milled_selection_for_chooser(
                            owner,
                            item.controller,
                            MilledSelectionSpec {
                                filter: MilledFilter::Any,
                                count: MilledCount::Range {
                                    minimum: 1,
                                    maximum: 1,
                                },
                                destination: MilledDestination::AnyColorPlayThroughNextTurn,
                            },
                        )
                    {
                        return;
                    }
                }
                Instruction::PutCountersOnRememberedExiles { kind, amount } => {
                    self.put_counters_on_remembered_exiles(kind, amount);
                }
                Instruction::MayReturnOwnedCounteredExileToHand(counter) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ReturnOwnedCounteredExileToHand(counter),
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::IfExiledLibraryCard { land, skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let matched = if land {
                        resolution.exiled_library_land
                    } else {
                        resolution.exiled_library_nonland
                    };
                    if !matched {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfRememberedExileCardKind { kinds, skip } => {
                    if !self.exact_remembered_exile().is_some_and(|object| {
                        ability_world::CharacteristicWorld::kinds(self, object.card) & kinds != 0
                    }) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfRememberedExileMatches { filter, skip } => {
                    let chosen_type = self.source_chosen_creature_type(&item);
                    if !self.exact_remembered_exile().is_some_and(|object| {
                        self.library_selection_matches(filter, object.card, chosen_type)
                    }) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::ExileEachTopPlayOwnAndLesserFree => {
                    self.exile_each_top_play_own_and_lesser_free(item.controller);
                }
                Instruction::ExileEachTopPlayUntilControllersNextEndStep => {
                    self.exile_each_top_play_until_next_end_step(item.controller);
                }
                Instruction::ExileTopPlayUntilNextEndStep(amount) => {
                    self.exile_top_play_until_next_end_step(item.controller, u128::from(amount));
                }
                Instruction::ExileTopPlayOnSourceLoreTurns => {
                    self.exile_top_play_on_source_lore_turns(&item);
                }
                Instruction::ExileTopPlayUntilSourceExilesAnother => {
                    self.exile_top_play_until_source_exiles_another(&item);
                }
                Instruction::ExileTopPlayWhileSourceControlled => {
                    self.exile_top_play_while_source_controlled(&item);
                }
                Instruction::GrantExiledCreatureCastWhileControlPlaneswalker(subtype) => {
                    self.grant_exiled_creature_cast_while_control_planeswalker(
                        item.controller,
                        subtype,
                    );
                }
                Instruction::ExileUntilPermanents { amount, nonland } => {
                    self.exile_until_permanents(
                        item.controller,
                        self.item_amount(amount, &item),
                        nonland,
                    );
                }
                Instruction::ExileTopPlayWhileControlSubtype(subtype) => {
                    self.exile_top_play_while_control_subtype(item.controller, subtype);
                }
                Instruction::ExileUntilNonlandCastThisTurn
                | Instruction::ExileUntilNonlandPlayThisTurn => {
                    self.exile_until_nonland_this_turn(
                        item.controller,
                        matches!(instruction, Instruction::ExileUntilNonlandCastThisTurn),
                    );
                }
                Instruction::ExileEachUntilNonlandCastRemainingFree { maximum_casts } => {
                    if self.start_exile_each_until_nonland_casts(&item, maximum_casts) {
                        return;
                    }
                }
                Instruction::ExileUntilNonlandGrantCopyCast { ability } => {
                    self.exile_until_nonland_grant_copy_cast(&item, ability);
                }
                Instruction::CopyExiledSourceOfferPaidCast => {
                    if self.copy_exiled_source_offer_paid_cast(&item) {
                        return;
                    }
                }
                Instruction::ExileTopPlay { amount, next_turn } => {
                    self.exile_top_play(item.controller, u128::from(amount), next_turn);
                }
                Instruction::GrantTargetOpponentLibraryTopPlayUntilEndTurn => {
                    let opponent = item.controller.other();
                    if item
                        .targets
                        .iter()
                        .any(|bound| bound.target == Target::Player(opponent))
                    {
                        self.state.player_casting_prohibited[opponent.index()] = true;
                        self.state.players[item.controller.index()].opposing_library_top_play =
                            true;
                    }
                }
                Instruction::GrantOutsidePlayUntilEndTurn => {
                    if let Some(outside) = &mut self.state.outside_game {
                        let count = &mut outside.plays_remaining[item.controller.index()];
                        *count = count
                            .checked_add(1)
                            .capacity("outside play allowance exhausted");
                    }
                }
                Instruction::GrantLibraryTopPlayUntilEndTurn => {
                    self.state.players[item.controller.index()].library_top_play = true;
                }
                Instruction::GrantLibraryTopLifePlayUntilEndTurn => {
                    self.state.players[item.controller.index()].library_top_life_play = true;
                }
                Instruction::ExileTargetLibraryPlayLife { amount } => {
                    let count = self.item_amount(amount, &item);
                    for player in self.program_players(PlayerSet::Targeted, &item) {
                        self.exile_top_play_life(player, item.controller, count);
                    }
                }
                Instruction::ExileTargetLibraryPlay { amount } => {
                    for player in self.program_players(PlayerSet::Targeted, &item) {
                        self.exile_top_play_from(
                            player,
                            item.controller,
                            u128::from(amount),
                            false,
                        );
                    }
                }
                Instruction::UpToTargets(_) => (), // Bound before announcing targets.
                Instruction::IfAmountParity { value, odd, skip } => {
                    let is_odd = !self.item_amount(value, &item).is_multiple_of(2);
                    if is_odd != odd {
                        let resolution = self.state.resolving.as_mut().unwrap();
                        let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                        assert!(skip_to <= resolution.program.len());
                        resolution.pc = skip_to;
                    }
                }
                Instruction::RememberCount(value) => {
                    let count = u64::try_from(self.item_amount(value, &item))
                        .capacity("saved resolution count exhausted");
                    self.state.resolving.as_mut().unwrap().moved_count = Some(count);
                }
                Instruction::IfAmountAtLeast {
                    value,
                    minimum,
                    skip,
                } => {
                    if self.item_amount(value, &item) < minimum {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::IfResolvedStatAtLeast {
                    value,
                    minimum,
                    skip,
                } => {
                    if self
                        .resolved_stat_value(&item, value)
                        .is_none_or(|value| value < minimum)
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::UntapLands(maximum)
                | Instruction::UntapControlledLandsUpTo(maximum) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::UntapLands {
                            maximum,
                            controlled_only: matches!(
                                instruction,
                                Instruction::UntapControlledLandsUpTo(_)
                            ),
                        },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        0,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::RevealUntilLandToGraveyard(players) => {
                    for player in self.program_players(players, &item).collect::<Vec<_>>() {
                        let library = &self.state.players[player.index()].library;
                        let cards: Vec<_> = library
                            .iter()
                            .rev()
                            .copied()
                            .filter(|&id| self.state.objects[id as usize].is_card())
                            .collect();
                        let amount = cards
                            .iter()
                            .position(|&id| self.state.objects[id as usize].card.is_land())
                            .map_or(cards.len(), |n| n + 1);
                        let ids = cards.into_iter().take(amount).collect::<Vec<_>>();
                        let events = self.move_objects_raw(&ids, Zone::Graveyard);
                        self.finish_zone_events(&events, &[]);
                    }
                }
                Instruction::ReduceMaximumHandSize(amount) => {
                    self.reduce_maximum_hand_size(item.controller, amount);
                }
                Instruction::NoMaximumHandSize => {
                    self.grant_no_maximum_hand_size(item.controller);
                }
                Instruction::NoMaximumHandSizeUntilNextTurn => {
                    self.grant_no_maximum_hand_size_until_next_turn(item.controller);
                }
                Instruction::NoMaximumHandSizeWhileSourceControlled => {
                    self.grant_no_maximum_hand_size_while_source_controlled(&item);
                }
                Instruction::Paradigm { ability } => self.resolve_paradigm(&item, ability),
                Instruction::ExileUntilManaValueCastFree(minimum) => {
                    self.exile_until_mana_value_cast_free(item.controller, minimum);
                    return;
                }
                Instruction::CastParadigmCopy => {
                    self.cast_paradigm_copy(&item);
                    return;
                }
                Instruction::ExileResolvingSpell | Instruction::ReturnResolvingSpellToHand => {
                    if item.kind == StackKind::Spell
                        && let Some(source) = item.source
                        && self.object_ref(source.id) == source.object
                        && self.state.objects[source.id as usize].zone == Zone::Stack
                    {
                        let destination = if instruction == Instruction::ExileResolvingSpell {
                            Zone::Exile
                        } else {
                            Zone::Hand
                        };
                        self.move_object(source.id, destination);
                    }
                }
                Instruction::PlayHideawayIfCoven | Instruction::PlayHideaway => {
                    let allowed =
                        instruction == Instruction::PlayHideaway || self.has_coven(item.controller);
                    if allowed && self.play_hideaway(&item) {
                        return;
                    }
                }
                Instruction::SelectLibraryThenMayTransform(effect) => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::MayTransform,
                    ) {
                        return;
                    }
                }
                Instruction::OpponentExilesNonlandFromTop(look) => {
                    if self.start_opponent_nonland_exile(&item, look) {
                        return;
                    }
                }
                Instruction::CastOpponentFaceUpExileFree(maximum) => {
                    if maximum > 0 && !self.opponent_face_up_exiles(item.controller).is_empty() {
                        self.offer_bounded_exact_free_casts(
                            item.controller,
                            Vec::new(),
                            Zone::Exile,
                            maximum,
                        );
                        return;
                    }
                }
                Instruction::SelectLibraryToExileRemember(effect) => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::RememberExile,
                    ) {
                        return;
                    }
                }
                // A single exiled permanent may have become multiple cards.
                // Ordinary single-card selections yield one exact offer.
                Instruction::CastRememberedExileFree
                | Instruction::OpponentCastsRememberedExileFree
                | Instruction::CastRememberedExilesFree
                | Instruction::CastRememberedExileFreeUpTo(_) => {
                    let exiled = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled)
                        .into_iter()
                        .filter(|object| {
                            self.object_ref(object.card) == *object
                                && self.state.objects[object.card as usize].zone == Zone::Exile
                        })
                        .collect::<Vec<_>>();
                    if !exiled.is_empty() {
                        let caster = if instruction == Instruction::OpponentCastsRememberedExileFree
                        {
                            item.controller.other()
                        } else {
                            item.controller
                        };
                        self.offer_repeated_exact_free_casts(caster, exiled, Zone::Exile);
                        return;
                    }
                }
                Instruction::CastOneRememberedExileFreeThenRestToHand { minimum } => {
                    if self
                        .cast_one_remembered_exile_free_then_rest_to_hand(item.controller, minimum)
                    {
                        return;
                    }
                }
                Instruction::SelectLibraryThenReflexiveEquipment { effect, ability } => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::ReflexiveEquipment(ability),
                    ) {
                        return;
                    }
                }
                Instruction::AlternateRevealedLibraryPicks(look) => {
                    if self.start_alternating_library_picks(&item, look) {
                        return;
                    }
                }
                Instruction::SelectTargetLibraryFaceDownPlay {
                    look,
                    count,
                    spend_any_mana,
                } => {
                    if self.select_target_library_face_down_play(&item, look, count, spend_any_mana)
                    {
                        return;
                    }
                }
                Instruction::EachRevealLibraryToHand { look, kind_groups } => {
                    if self.start_each_library_hand_reveal(&item, look, kind_groups) {
                        return;
                    }
                }
                Instruction::SelectLibraryTo(effect) => {
                    if self.start_library_selection_to(&item, effect) {
                        return;
                    }
                }
                Instruction::DeployFirstCreatureFromTargetControllersLibrary => {
                    if let Some(player) = self
                        .program_players(PlayerSet::TargetController, &item)
                        .next()
                    {
                        self.reveal_and_deploy_first_library_creature(player);
                    }
                }
                Instruction::SelectLibraryToSacrificeAtNextOwnEndStep(effect) => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::SacrificeEnteredAtNextOwnEndStep,
                    ) {
                        return;
                    }
                }
                Instruction::SelectLibraryToHandGainLifeIfLegendary { effect, life } => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::GainLifeForLegendary(life),
                    ) {
                        return;
                    }
                }
                Instruction::SelectLibraryToHandRememberCount(effect) => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::RememberHandCount,
                    ) {
                        return;
                    }
                }
                Instruction::SelectLibraryToRememberEntryCount { effect, kinds } => {
                    if self.start_library_selection_completion(
                        &item,
                        effect,
                        library_selection::LibrarySelectionCompletion::RememberEnteredCount(kinds),
                    ) {
                        return;
                    }
                }
                Instruction::SelectLibrary(spec) => {
                    if self.start_library_selection(&item, spec) {
                        return;
                    }
                }
                Instruction::ScryTargetPlayer(amount)
                | Instruction::ScryForPlayer { amount, .. } => {
                    let player = match instruction {
                        Instruction::ScryForPlayer { player, .. } => player,
                        _ => PlayerSet::Targeted,
                    };
                    if let Some(player) = self.program_players(player, &item).next()
                        && self.start_library_arrangement(player, usize::from(amount), false)
                    {
                        return;
                    }
                }
                Instruction::Scry(_)
                | Instruction::ScryScaled(_)
                | Instruction::Surveil(_)
                | Instruction::SurveilScaled(_) => {
                    let amount = match instruction {
                        Instruction::Scry(amount) | Instruction::Surveil(amount) => {
                            usize::from(amount)
                        }
                        Instruction::SurveilScaled(value) | Instruction::ScryScaled(value) => {
                            usize::try_from(self.item_amount(value, &item)).unwrap_or(usize::MAX)
                        }
                        _ => unreachable!("scry or surveil amount"),
                    };
                    if self.start_library_arrangement(
                        item.controller,
                        amount,
                        matches!(
                            instruction,
                            Instruction::Surveil(_) | Instruction::SurveilScaled(_)
                        ),
                    ) {
                        return;
                    }
                }
                Instruction::SurveilRememberTop(amount) => {
                    self.state.resolving.as_mut().unwrap().moved_count = Some(0);
                    if self.start_library_arrangement(item.controller, usize::from(amount), true) {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .library
                            .as_mut()
                            .unwrap()
                            .remember_top = true;
                        return;
                    }
                }
                Instruction::SurveilOneReturnByLifeGained
                | Instruction::SurveilOneReturnNoncreatureNonland => {
                    let remaining: Vec<_> = self.state.players[item.controller.index()]
                        .library
                        .iter()
                        .rev()
                        .filter(|&&id| self.state.objects[id as usize].is_card())
                        .take(1)
                        .copied()
                        .collect();
                    if !remaining.is_empty() {
                        self.state.resolving.as_mut().unwrap().library =
                            Some(Box::new(LibraryChoice {
                                surveil: true,
                                remember_top: false,
                                return_within_life_gained: matches!(
                                    instruction,
                                    Instruction::SurveilOneReturnByLifeGained
                                ),
                                return_noncreature_nonland: matches!(
                                    instruction,
                                    Instruction::SurveilOneReturnNoncreatureNonland
                                ),
                                remaining,
                                top: Vec::new(),
                                bottom: Vec::new(),
                                graveyard: Vec::new(),
                            }));
                        self.state.pending = Pending::EffectLibrary {
                            player: item.controller,
                        };
                        return;
                    }
                    self.scry_or_surveil_event(item.controller, 0);
                }
                Instruction::CounterRelatedUnlessSacrifice(_)
                | Instruction::CounterRelatedUnlessSacrificeSubtype(_) => {
                    let (amount, subtype) = match instruction {
                        Instruction::CounterRelatedUnlessSacrifice(amount) => (amount, None),
                        Instruction::CounterRelatedUnlessSacrificeSubtype(subtype) => {
                            (1, Some(subtype))
                        }
                        _ => unreachable!(),
                    };
                    let related = item.related_stack.expect("ward payer and related object");
                    let mut payer_item = item.clone();
                    payer_item.controller = related.controller;
                    let pending = self.start_effect_choice(
                        &payer_item,
                        EffectChoiceKind::Sacrifice,
                        PlayerSet::Controller,
                        SacrificeFilter {
                            subtype,
                            ..evidence::cost(0).filter
                        },
                        amount,
                        Some(0),
                    );
                    if pending {
                        return;
                    }
                    self.counter_stack_item(related.id, false);
                }
                Instruction::CounterRelatedUnlessDiscard => {
                    if self.start_ward_discard_only(&item) {
                        return;
                    }
                }
                Instruction::CounterRelatedUnlessDiscardRandom => {
                    if self.start_ward_random_discard(&item) {
                        return;
                    }
                }
                Instruction::CounterRelatedUnlessDiscardOrPay(cost) => {
                    if self.start_ward_discard_or_mana(&item, cost) {
                        return;
                    }
                }
                Instruction::CounterRelatedUnlessPayManaLife { cost, life } => {
                    if self.start_resolution_payment(&item, cost, CounterSubject::Related, false, 0)
                    {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .mana_payment
                            .as_mut()
                            .unwrap()
                            .life = Some(i128::from(life));
                        return;
                    }
                }
                Instruction::PayXReflexive { .. }
                | Instruction::PayXReflexiveForEntrant { .. }
                | Instruction::PayXReflexiveLimited { .. }
                | Instruction::PayColoredUnitsReflexive { .. }
                | Instruction::MayPayColoredUnitsReflexive { .. }
                | Instruction::PayRepeatedManaReflexive { .. } => {
                    self.state.pending = Pending::ResolutionX {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::MayPayGenericX { .. } => {
                    if let Some(facts) = &mut self.state.resolving.as_mut().unwrap().facts {
                        facts.resolution_x = None;
                    }
                    self.state.pending = Pending::ResolutionX {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::MayPayCosts { costs, skip } => {
                    self.start_resolution_costs(&item, item.controller, None, costs, false, skip);
                    return;
                }
                Instruction::MayPayCostsFor {
                    players,
                    costs,
                    skip,
                } => {
                    if let Some(payer) = self.program_players(players, &item).next() {
                        self.start_resolution_costs(&item, payer, None, costs, false, skip);
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc += skip;
                }
                Instruction::MayPayMana { cost, skip } => {
                    self.start_optional_resolution_payment(item.controller, cost, skip);
                    return;
                }
                Instruction::MayPayManaAlternatives { costs, skip } => {
                    let (&cost, alternatives) =
                        costs.split_first().expect("nonempty payment choices");
                    self.start_optional_resolution_payment(item.controller, cost, skip);
                    self.state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .mana_payment
                        .as_mut()
                        .unwrap()
                        .alternatives = alternatives;
                    return;
                }
                Instruction::CreateSizedToken { token, size } => {
                    let size = self.item_amount(size, &item);
                    self.create_sized_token(item.controller, token, size);
                }
                Instruction::CreateSizedTokenForTargetPlayer { token, size } => {
                    let player = item.targets.iter().find_map(|bound| match bound.target {
                        Target::Player(player) => Some(player),
                        _ => None,
                    });
                    if let Some(player) = player {
                        let size = self.item_amount(size, &item);
                        self.create_sized_token(player, token, size);
                    }
                }
                Instruction::CreateTokenSizedFromSourcePower {
                    token,
                    multiplier,
                    keywords,
                } => {
                    let size = self
                        .signed_source_power(&item)
                        .checked_mul(i128::from(multiplier))
                        .capacity("copiable token size exhausted");
                    let recipe = CopyRecipe::new(token)
                        .with_sampled_size(copies::SampledTokenSize::signed(size));
                    self.stage_copy_creation_inner(
                        item.controller,
                        recipe,
                        1,
                        replacements::TokenCompletion::Keywords {
                            source: item.source.expect("powered token source").object,
                            keywords,
                        },
                    );
                }
                Instruction::CreateSizedTokenThenCleanup {
                    token,
                    power,
                    cleanup,
                    ..
                }
                | Instruction::CreateSquareTokenThenCleanup {
                    token,
                    size: power,
                    cleanup,
                } => {
                    let mut size = copies::SampledTokenSize::new(self.item_amount(power, &item));
                    if let Instruction::CreateSizedTokenThenCleanup { toughness, .. } = instruction
                    {
                        size = size.with_toughness(toughness);
                    }
                    let recipe = CopyRecipe::new(token).with_sampled_size(size);
                    self.stage_copy_creation_inner(
                        item.controller,
                        recipe,
                        1,
                        replacements::TokenCompletion::TemporaryTokens(Box::new(
                            temporary_tokens::TokenInstructions {
                                item: item.clone(),
                                keywords: Keywords::NONE,
                                permanent_keywords: false,
                                death_trigger: None,
                                attack: temporary_tokens::TokenAttack::None,
                                cleanup,
                                post_entry_counters_from_source: None,
                            },
                        )),
                    );
                }
                Instruction::CreateTokenSizedFromSacrificedPower { token } => {
                    let size = item.sacrificed_power.as_deref().copied().unwrap_or(0);
                    self.create_token_with_sampled_base(
                        item.controller,
                        token,
                        copies::SampledTokenSize::signed(size),
                    );
                }
                Instruction::CreateTokenSizedFromSacrificedToughness { token } => {
                    let size = item.sacrificed_toughness.as_deref().copied().unwrap_or(0);
                    self.create_token_with_sampled_base(
                        item.controller,
                        token,
                        copies::SampledTokenSize::signed(size),
                    );
                }
                Instruction::CreateSizedTokenFromDeathBatchPower { token } => {
                    let Some(EventObjectFacts::DeathBatchPower(power)) =
                        item.event_object.as_ref().map(|event| &event.facts)
                    else {
                        unreachable!("sized token requires a death batch power receipt");
                    };
                    self.create_token_with_sampled_base(
                        item.controller,
                        token,
                        copies::SampledTokenSize::signed(*power),
                    );
                }
                Instruction::EndureScaled {
                    recipient,
                    amount,
                    token,
                } => {
                    let amount = self.item_amount(amount, &item);
                    if self.start_scaled_endure(&item, recipient, amount, token) {
                        return;
                    }
                }
                Instruction::Endure { amount, token } => {
                    if self.start_fixed_endure(&item, amount, token) {
                        return;
                    }
                }
                Instruction::CreateTokensWithTemporaryKeywords {
                    token,
                    amount,
                    keywords,
                } => {
                    let amount = self.item_amount(amount, &item);
                    self.stage_token_creation(
                        item.controller,
                        token,
                        amount,
                        false,
                        replacements::TokenCompletion::Keywords {
                            source: item
                                .source
                                .expect("instruction requires an object source")
                                .object,
                            keywords,
                        },
                    );
                }
                Instruction::PutCombatDealerCounters => {
                    if let Some(event) = &item.creature_combat_event
                        && self.on_battlefield(event.dealer.card)
                        && self.object_ref(event.dealer.card) == event.dealer
                    {
                        let n = u64::try_from(event.amount).capacity("counter amount exhausted");
                        self.effect_counters(
                            vec![(event.dealer, Counters::of(CounterKind::PlusOne, n))],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::RemoveGrantorCounterThenDestroyIfEmpty(kind) => {
                    if let Some(grant) = &item.attachment_trigger
                        && self.on_battlefield(grant.grantor.card)
                        && self.object_ref(grant.grantor.card) == grant.grantor
                    {
                        let id = grant.grantor.card;
                        if self.counter_count(id, kind) != 0 {
                            self.pay_counters(id, &Counters::of(kind, 1));
                        }
                        if self.counter_count(id, kind) == 0 {
                            self.destroy_objects_outcome([grant.grantor]);
                        }
                    }
                }
                Instruction::PutGrantorCounter(kind) => {
                    if let Some(grant) = &item.attachment_trigger
                        && self.on_battlefield(grant.grantor.card)
                        && self.object_ref(grant.grantor.card) == grant.grantor
                    {
                        self.effect_counters(
                            vec![(grant.grantor, Counters::of(kind, 1))],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::MayPaySourceCounters { kind, amount, skip } => {
                    assert!(
                        amount != 0,
                        "optional source-counter cost requires a positive amount"
                    );
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if self
                        .source_for_counter_payment(&item, kind, amount)
                        .is_some()
                    {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::MayRemoveSourceCounter { kind, skip } => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.counter_count(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            kind,
                        ) > 0
                    {
                        let resolution = self.state.resolving.as_ref().unwrap();
                        let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                        assert!(skip_to <= resolution.program.len());
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    } else {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::RemoveAllSourceCounters(kind) => {
                    self.remove_all_source_counters(&item, kind);
                }
                Instruction::RemoveAllSourceCountersExileOtherNonlands(kind) => {
                    let removed = self.remove_all_source_counters(&item, kind);
                    if removed != 0 {
                        self.exile_other_nonlands_at_most(&item, removed);
                    }
                }
                Instruction::RemoveSourceCounterIfAny { kind, skip } => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && self.counter_count(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            kind,
                        ) > 0
                    {
                        self.pay_counters(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            &Counters::of(kind, 1),
                        );
                    } else {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::CreateTokensForChosenCreatureType { .. }
                | Instruction::ChooseCreatureType
                | Instruction::ChooseSecretCreatureType(_)
                | Instruction::CreateEmblemForChosenCreatureType(_)
                | Instruction::DestroyCreaturesExceptChosenType => {
                    self.state.pending = Pending::CreatureTypeChoice {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::IfTargetHasRevealedCreatureType { skip } => {
                    let matches = item.event_object.as_ref().is_some_and(|event| {
                        let EventObjectFacts::RevealedCreatureType(kind) = event.facts else {
                            return false;
                        };
                        item.targets.iter().any(|target| {
                            self.same_target_object(*target)
                                && target.object.is_some_and(|object| {
                                    self.has_subtype(object.card, kind.name())
                                })
                        })
                    });
                    if !matches {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::CreateTokensWithSourceDeparture {
                    token,
                    amount,
                    ability,
                } => {
                    let amount = self.item_amount(amount, &item);
                    if amount == 0 {
                        self.register_created_token_departure(&item, ability, Vec::new());
                    } else {
                        self.stage_token_creation(
                            item.controller,
                            token,
                            amount,
                            false,
                            replacements::TokenCompletion::SourceDeparture {
                                item: Box::new(item),
                                ability,
                            },
                        );
                    }
                }
                Instruction::ExileDelayedCreatedTokens => self.exile_delayed_created_tokens(&item),
                Instruction::ExileDelayedBattlefieldObjects => {
                    self.exile_delayed_battlefield_objects(&item)
                }
                Instruction::CreateTokensScaled {
                    token,
                    amount,
                    tapped,
                } => {
                    let amount = self.item_amount(amount, &item);
                    self.create_tokens(item.controller, token, amount, tapped);
                }
                Instruction::CreateTokensScaledRememberEntrants {
                    token,
                    amount,
                    tapped,
                } => {
                    let amount = self.item_amount(amount, &item);
                    self.state.resolving.as_mut().unwrap().remembered_objects = None;
                    self.stage_token_creation(
                        item.controller,
                        token,
                        amount,
                        tapped,
                        replacements::TokenCompletion::RememberEntrants,
                    );
                }
                Instruction::ChooseCounterKindForEachRememberedEntrant(kinds) => {
                    self.choose_counter_kinds_for_entrants(kinds);
                }
                Instruction::DistributeCreatureCounterKindsToRememberedEntrants => {
                    self.start_remembered_counter_distribution(item.controller);
                }
                Instruction::DestroyCreaturesExceptRemembered
                | Instruction::DestroyPermanentsExceptRemembered
                | Instruction::DestroyKindsExceptRemembered(_) => {
                    let kinds = match instruction {
                        Instruction::DestroyCreaturesExceptRemembered => 1,
                        Instruction::DestroyKindsExceptRemembered(kinds) => kinds,
                        _ => 0,
                    };
                    self.destroy_permanents_except_remembered(kinds);
                }
                Instruction::CreateTokensRepeated { token, amount }
                | Instruction::CreateTokensRepeatedEnteringWithCounters { token, amount, .. } => {
                    let remaining = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .repeated_instruction_remaining
                        .take()
                        .unwrap_or_else(|| {
                            u32::try_from(self.item_amount(amount, &item))
                                .capacity("token event count exhausted")
                        });
                    if remaining > 0 {
                        if remaining > 1 {
                            let resolution = self.state.resolving.as_mut().unwrap();
                            resolution.repeated_instruction_remaining = Some(remaining - 1);
                            resolution.pc -= 1;
                        }
                        let completion = match instruction {
                            Instruction::CreateTokensRepeatedEnteringWithCounters {
                                kind,
                                counters,
                                ..
                            } if counters > 0 => replacements::TokenCompletion::EntryCounters {
                                kind,
                                amount: counters,
                            },
                            _ => replacements::TokenCompletion::None,
                        };
                        self.stage_token_creation(item.controller, token, 1, false, completion);
                    }
                }
                Instruction::PutLandCards { maximum, tapped } => {
                    let maximum = u32::try_from(self.item_amount(maximum, &item))
                        .capacity("land selection limit exhausted");
                    if self.start_land_selection(&item, maximum, tapped) {
                        return;
                    }
                }
                Instruction::PutHandLands { maximum, tapped } => {
                    let maximum =
                        u32::try_from(self.item_amount(maximum, &item)).unwrap_or(u32::MAX);
                    if self.start_land_selection(&item, maximum, tapped) {
                        return;
                    }
                }
                Instruction::PutHandCreatures { maximum } => {
                    if self.start_hand_creatures(&item, maximum) {
                        return;
                    }
                }
                Instruction::PutHandCreatureHasteSacrifice {
                    maximum_total_stats,
                } => {
                    if self.start_hand_creature_haste_sacrifice(&item, maximum_total_stats) {
                        return;
                    }
                }
                Instruction::PutHandLand { tapped }
                | Instruction::MayPutHandLand { tapped, .. } => {
                    let skip = match instruction {
                        Instruction::MayPutHandLand { skip, .. } => skip,
                        _ => 0,
                    };
                    if self.start_hand_land(&item, tapped, skip) {
                        return;
                    }
                }
                Instruction::DrawAndRepeatHandLand => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let offer = resolution
                        .pc
                        .checked_sub(2)
                        .expect("preceding optional hand-land action");
                    assert!(matches!(
                        resolution.program[offer],
                        Instruction::MayPutHandLand { skip: 1, .. }
                    ));
                    resolution.pc = offer;
                    self.draw_many(item.controller, 1);
                }
                Instruction::PutHandLandWithLife {
                    tapped,
                    subtype,
                    life,
                } => {
                    if self.start_hand_land(&item, tapped, 0) {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .choice
                            .as_mut()
                            .unwrap()
                            .entry_life_bonus = Some((subtype, life));
                        return;
                    }
                }
                Instruction::PutHandPermanent { maximum, tapped } => {
                    if self.start_hand_permanent(&item, maximum, tapped) {
                        return;
                    }
                }
                Instruction::PutHandPermanentHasteSacrifice(filter) => {
                    if self.start_filtered_hand_entry(&item, filter, u64::MAX, 0, true) {
                        return;
                    }
                }
                Instruction::PutHandAndAttachEquipment { filter } => {
                    if self.start_filtered_hand_entry(&item, filter, u64::MAX, 0, false) {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .choice
                            .as_mut()
                            .unwrap()
                            .equipment_recipient = Some(
                            item.source
                                .expect("instruction requires an object source")
                                .object,
                        );
                        return;
                    }
                }
                Instruction::PutHandFiltered { filter, skip } => {
                    if self.start_filtered_hand_entry(&item, filter, u64::MAX, skip, false) {
                        return;
                    }
                }
                Instruction::PutHandFilteredUpTo { filter, maximum } => {
                    let maximum =
                        u64::try_from(self.item_amount(maximum, &item)).unwrap_or(u64::MAX);
                    if self.start_filtered_hand_entry(&item, filter, maximum, 0, false) {
                        return;
                    }
                }
                Instruction::PutHandCreatureAndLand => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::HandCreatureAndLand,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        2,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::PutHandCreature => {
                    if self.start_hand_creature(&item) {
                        return;
                    }
                }
                Instruction::PutHandCreatureAttacking { maximum } => {
                    let maximum =
                        u32::try_from(self.item_amount(maximum, &item)).unwrap_or(u32::MAX);
                    if self.start_hand_creature_attacking(&item, maximum, None) {
                        return;
                    }
                }
                Instruction::PutHandCreatureAttackingBelowEventManaValue => {
                    if let Some(maximum) = item
                        .event_object
                        .as_ref()
                        .and_then(|event| event.target_mana_value(self))
                        .and_then(|mana_value| mana_value.checked_sub(1))
                        && self.start_hand_creature_attacking(
                            &item,
                            u32::try_from(maximum).unwrap_or(u32::MAX),
                            None,
                        )
                    {
                        return;
                    }
                }
                Instruction::PutHandCreatureSubtypeAttacking(subtype) => {
                    if self.start_hand_creature_attacking(&item, u32::MAX, Some(subtype)) {
                        return;
                    }
                }
                Instruction::DiscardManaValueLifeLoss => {
                    if self.start_discard_mana_value_life(&item) {
                        return;
                    }
                }
                Instruction::ExileIfDiesThisTurn => {
                    self.register_exile_if_dies(&item);
                }
                Instruction::ExileAllCreatureDeathsThisTurn => {
                    for player in &mut self.state.players {
                        player.exile_opposing_creature_deaths = true;
                    }
                }
                Instruction::ExileOpposingCreaturesThatWouldDieThisTurn => {
                    self.state.players[item.controller.index()].exile_opposing_creature_deaths =
                        true;
                }
                Instruction::CreateRoleReflexive { token, ability } => {
                    self.resolve_role_reflexive(&item, token, ability);
                }
                Instruction::EventObjectPowerDamage => self.event_object_power_damage(&item),
                Instruction::EventObjectDamageTargets(amount) => {
                    self.event_object_damage_targets(&item, i128::from(amount));
                }
                Instruction::RememberAttachedController { skip } => {
                    let controller =
                        item.attachment_reference(&self.state.objects)
                            .and_then(|bearer| {
                                self.current_or_phased_controller(bearer)
                                    .or_else(|| item.departed_controller(bearer))
                            });
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.item.event_player = controller;
                    if controller.is_none() {
                        resolution.pc += skip;
                    }
                }
                Instruction::AttachedCreaturePowerDamage => {
                    self.attached_creature_power_damage(&item, None);
                }
                Instruction::AttachedCreaturePowerDamagePlayers(players) => {
                    self.attached_creature_power_damage(&item, Some(players));
                }
                Instruction::ReflexiveFight => {
                    self.reflexive_fight(&item);
                }
                Instruction::CreateRolesMatching { token, filter } => {
                    self.resolve_roles_matching(&item, token, filter);
                }
                Instruction::CreateRole { token, subject } => {
                    self.resolve_role(&item, token, subject);
                }
                Instruction::CreateTokensThenMayAttachSource { token, amount } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::OptionalAttachSource(
                            item.source
                                .expect("attachment requires an object source")
                                .object,
                        ),
                    );
                }
                Instruction::JobSelect { token } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        1,
                        false,
                        replacements::TokenCompletion::JobAttach(
                            item.source
                                .expect("instruction requires an object source")
                                .object,
                        ),
                    );
                }
                Instruction::CreateTokensFor {
                    players,
                    token,
                    tapped,
                    ..
                }
                | Instruction::CreateTokensForScaled {
                    players,
                    token,
                    tapped,
                    ..
                } => {
                    let amount = match instruction {
                        Instruction::CreateTokensFor { amount, .. } => u128::from(amount),
                        Instruction::CreateTokensForScaled {
                            amount, subtract, ..
                        } => self
                            .item_amount(amount, &item)
                            .saturating_sub(u128::from(subtract)),
                        _ => unreachable!(),
                    };
                    let players: Vec<_> = self.program_players(players, &item).collect();
                    if let [player] = players.as_slice() {
                        self.create_tokens(*player, token, amount, tapped);
                    } else {
                        self.stage_simultaneous_token_creation(
                            &players,
                            TokenGroupView {
                                token,
                                amount,
                                tapped,
                            },
                            None,
                        );
                    }
                }
                Instruction::CreateEquipmentForSource { token, amount } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::AttachCreatedTo(
                            item.source
                                .expect("instruction requires an object source")
                                .object,
                        ),
                    );
                }
                Instruction::CreateTokenThenCounterOtherWizards { token } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        1,
                        false,
                        replacements::TokenCompletion::CounterOtherWizards,
                    );
                }
                Instruction::CreateTokensThenSuspect { token, amount } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::Suspect,
                    );
                }
                Instruction::CreateTokensAttackThisCombat { token, amount } => {
                    self.stage_token_creation(
                        item.controller,
                        token,
                        u128::from(amount),
                        false,
                        replacements::TokenCompletion::AttackThisCombat,
                    );
                }
                Instruction::CreateTokenBatch(groups) => {
                    self.stage_fixed_token_batch(item.controller, groups);
                }
                Instruction::CreateTokens {
                    token,
                    amount,
                    tapped,
                } => {
                    self.create_tokens(item.controller, token, u128::from(amount), tapped);
                }
                Instruction::ExileAndBorrowActivatedAbilities => {
                    self.exile_and_borrow_activated_abilities(&item)
                }
                Instruction::MemoryVessel => self.resolve_memory_vessel(&item),
                Instruction::RecordOncePerTurn => self.record_optional_ability_use(&item),
                Instruction::MayCopyNonlegendaryPermanentOncePerTurn { kinds } => {
                    if !self.optional_ability_used(&item)
                        && self.start_effect_choice(
                            &item,
                            EffectChoiceKind::CopyControlledNonlegendaryPermanent { kinds },
                            PlayerSet::Controller,
                            evidence::cost(0).filter,
                            1,
                            Some(0),
                        )
                    {
                        return;
                    }
                }
                Instruction::IfOptionalAbilityUnused { skip }
                | Instruction::MayOncePerTurn { skip }
                | Instruction::MayOncePerAbilityEachTurn { skip }
                | Instruction::MayCopyOncePerTurn { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    let unavailable = matches!(instruction, Instruction::MayCopyOncePerTurn { .. })
                        && self.captured_copy_template(&item).is_none();
                    if unavailable || self.optional_ability_used(&item) {
                        self.state.resolving.as_mut().unwrap().pc = skip_to;
                    } else if !matches!(instruction, Instruction::IfOptionalAbilityUnused { .. }) {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                }
                Instruction::MayForPlayer { player, skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if let Some(player) = self.program_players(player, &item).next() {
                        self.state.pending = Pending::EffectOptional { player, skip_to };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::MayDrawForPlayer { player, skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    if !self.draws_prohibited()
                        && let Some(player) = self.program_players(player, &item).next()
                    {
                        self.state.pending = Pending::EffectOptional { player, skip_to };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::May { skip }
                | Instruction::MayIfLibraryNotEmpty { skip }
                | Instruction::MayIfTargetGroupsPresent { skip, .. }
                | Instruction::MayIfSourceOnBattlefield { skip }
                | Instruction::MayTransformSource { skip }
                | Instruction::MayIfSourceInZone { skip, .. }
                | Instruction::MayIfEventPermanentOnBattlefield { skip }
                | Instruction::MayIfEventCardCanReturnFromGraveyard { skip }
                | Instruction::MayIfEventEquipmentCanAttach { skip }
                | Instruction::MayIfAttachmentEventLive { skip }
                | Instruction::MayIfCombatDamageDealerOnBattlefield { skip }
                | Instruction::MayIfRememberedExiledCreature { skip }
                | Instruction::MayDraw { skip }
                | Instruction::MayCopyRelatedTriggeredAbility { skip }
                | Instruction::MayExileTop { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    assert!(skip_to <= resolution.program.len());
                    let available = match instruction {
                        Instruction::MayIfLibraryNotEmpty { .. } => {
                            self.top_library_card(item.controller).is_some()
                        }
                        Instruction::MayIfTargetGroupsPresent { groups, .. } => groups
                            .iter()
                            .all(|&group| item.targets.iter().any(|bound| bound.group == group)),
                        Instruction::MayIfSourceOnBattlefield { .. } => self
                            .exact_source_in_zone(&item, TargetZone::Battlefield)
                            .is_some(),
                        Instruction::MayTransformSource { .. } => {
                            self.transformable_source(&item).is_some()
                        }
                        Instruction::MayIfSourceInZone { zone, .. } => {
                            self.exact_source_in_zone(&item, zone).is_some()
                        }
                        Instruction::MayIfEventPermanentOnBattlefield { .. } => {
                            self.entering_subject(&item).is_some()
                        }
                        Instruction::MayIfEventCardCanReturnFromGraveyard { .. } => {
                            self.event_card_can_return_from_graveyard(&item)
                        }
                        Instruction::MayIfEventEquipmentCanAttach { .. } => {
                            self.event_equipment_for_source(&item).is_some()
                        }
                        Instruction::MayIfAttachmentEventLive { .. } => item
                            .attachment_trigger
                            .as_deref()
                            .is_some_and(|event| self.exact_attachment_event_is_live(event)),
                        Instruction::MayIfCombatDamageDealerOnBattlefield { .. } => {
                            self.live_combat_damage_dealer(&item).is_some()
                        }
                        Instruction::MayIfRememberedExiledCreature { .. } => {
                            self.remembered_exiled_creature_copy(&item).is_some()
                        }
                        Instruction::MayDraw { .. } => !self.draws_prohibited(),
                        Instruction::MayCopyRelatedTriggeredAbility { .. } => {
                            self.related_triggered_ability(&item).is_some()
                        }
                        Instruction::MayExileTop { .. } => {
                            self.top_library_card(item.controller).is_some()
                        }
                        _ => true,
                    };
                    if !available {
                        self.state.resolving.as_mut().unwrap().pc = skip_to;
                        continue;
                    }
                    self.state.pending = Pending::EffectOptional {
                        player: item.controller,
                        skip_to,
                    };
                    return;
                }
                Instruction::AirbendTargets => self.airbend_targets(&item),
                Instruction::AirbendOtherCreatures => {
                    let exception = item.targets.iter().find_map(|target| {
                        self.same_target_object(*target)
                            .then_some(target.object)
                            .flatten()
                    });
                    self.airbend_other_creatures(item.controller, exception);
                }
                Instruction::ProhibitOpponentNonhandCastsUntilNextTurn => {
                    self.state
                        .roles
                        .get_or_insert_default()
                        .prohibit_opponent_nonhand_casts[item.controller.index()] = true;
                }
                Instruction::ExileTargetsForModifiedCast => {
                    self.exile_targets_for_modified_cast(&item)
                }
                Instruction::ExileTargetsPlay { next_turn } => {
                    let expiry = if next_turn {
                        ExilePlayExpiry::EndOfNextTurn
                    } else {
                        ExilePlayExpiry::Turn(self.state.turn)
                    };
                    self.exile_targets_play(
                        &item,
                        expiry,
                        target_exile_play::Beneficiary::Controller,
                        false,
                    )
                }
                Instruction::ExileTargetsAndTopPlayForOwners => self.exile_targets_play(
                    &item,
                    ExilePlayExpiry::EndOfNextTurn,
                    target_exile_play::Beneficiary::Owner {
                        opponent_surcharge: None,
                    },
                    true,
                ),
                Instruction::ExileTargetsPlayForOwnersWhileExiled => self.exile_targets_play(
                    &item,
                    ExilePlayExpiry::WhileExiled,
                    target_exile_play::Beneficiary::Owner {
                        opponent_surcharge: None,
                    },
                    false,
                ),
                Instruction::ExileTargetsPlayForOwnersWithOpponentSurcharge(surcharge) => self
                    .exile_targets_play(
                        &item,
                        ExilePlayExpiry::WhileExiled,
                        target_exile_play::Beneficiary::Owner {
                            opponent_surcharge: Some(surcharge),
                        },
                        false,
                    ),
                Instruction::ExileDepartedSource => {
                    self.exile_departed_source(&item, false);
                }
                Instruction::ExileDepartedSourceRememberOrSkip(skip) => {
                    if !self.exile_departed_source(&item, true) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::PutExileTargetsIntoGraveyards => {
                    let ids = item
                        .targets
                        .iter()
                        .filter_map(|target| target.object)
                        .filter(|&object| self.is_exact_face_up_exile_card(object))
                        .map(|object| object.card)
                        .collect::<Vec<_>>();
                    let events = self.move_objects_raw(&ids, Zone::Graveyard);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::MayExileDepartedSource { skip } => {
                    let skip_to = resolution.pc.checked_add(skip).expect("program offset");
                    if self.departed_source_in_graveyard(&item).next().is_some() {
                        self.state.pending = Pending::EffectOptional {
                            player: item.controller,
                            skip_to,
                        };
                        return;
                    }
                    self.state.resolving.as_mut().unwrap().pc = skip_to;
                }
                Instruction::ExileDepartedSourceReflexive { ability } => {
                    if self.exile_departed_source(&item, false) {
                        self.queue_reflexive(&item, ability, None);
                    }
                }
                Instruction::ExileTargetUntilSecondTargetLeaves => {
                    let target = |group| {
                        item.targets
                            .iter()
                            .find(|bound| bound.group == group && self.same_target_object(**bound))
                            .and_then(|bound| bound.object)
                    };
                    if let (Some(exiled), Some(anchor)) = (target(0), target(1)) {
                        self.exile_objects_until_source_leaves(anchor, &[exiled]);
                    }
                }
                Instruction::ExileEventPermanentUntilSourceLeaves => {
                    if let (Some(source), Some(id)) = (item.source, self.entering_subject(&item)) {
                        self.exile_objects_until_source_leaves_origin(
                            source.object,
                            &[self.object_ref(id)],
                            item.source_ability_origin,
                        );
                    }
                }
                Instruction::ExileUntilSourceLeaves
                | Instruction::ExileUntilSourceLeavesRememberPowerAtMost(_) => {
                    let events = self.exile_until_source_leaves(&item);
                    if let Instruction::ExileUntilSourceLeavesRememberPowerAtMost(maximum) =
                        instruction
                    {
                        let count = events
                            .iter()
                            .filter(|event| {
                                event.moved
                                    && event.destination == Zone::Exile
                                    && event.before.zone == Zone::Battlefield
                                    && event.before.kinds & 1 != 0
                                    && event.before.power <= i128::from(maximum)
                            })
                            .count();
                        self.state.resolving.as_mut().unwrap().moved_count =
                            Some(count.try_into().capacity("exiled creature count exhausted"));
                    }
                }
                Instruction::ExileUntilSourceLeavesWithReturnTrigger { ability } => {
                    self.exile_until_source_leaves_with_return_trigger(&item, ability);
                }
                Instruction::ExileGraveyardCreaturesUntilSourceLeaves { maximum_mana_value } => {
                    self.exile_graveyard_creatures_until_source_leaves(&item, maximum_mana_value);
                }
                Instruction::ExileUntilSourceLeavesRememberPrior => {
                    self.exile_until_source_leaves_remember_prior(&item);
                }
                Instruction::ExileBattlefieldUntilSourceLeaves { filters } => {
                    self.exile_battlefield_until_source_leaves(&item, filters)
                }
                Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards { kinds, maximum } => {
                    let maximum = self.item_amount(maximum, &item);
                    let source = item.source.map(|source| source.object);
                    let moves = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            let eligible = self.on_battlefield(id)
                                || object.zone == Zone::Graveyard && object.is_card();
                            (eligible
                                && (self.on_battlefield(id) && Some(self.object_ref(id)) == source
                                    || self.current_kinds(id) & kinds != 0
                                        && u128::from(self.object_mana_value(id)) <= maximum))
                                .then(|| self.entry_move(id, Zone::Exile, false))
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::LinkedExileToGraveyardTokens { token } => {
                    self.linked_exile_to_graveyard_tokens(&item, token)
                }
                Instruction::ExileAndCaptureAttachedCopy => {
                    self.exile_and_capture_attached_copy(&item)
                }
                Instruction::ApplyCapturedAttachedCopy => self.apply_captured_attached_copy(),
                Instruction::CopyTargetUntilAttachmentEnds => {
                    if let Some(event) = item.attachment_trigger.as_deref()
                        && let Some(recipe) = self.recipe_for_subject(&item, Subject::Targets)
                    {
                        self.apply_attachment_event_copy(event, recipe);
                    }
                }
                Instruction::ExileGraveyard(set)
                | Instruction::ExileGraveyardRememberCount(set)
                | Instruction::ExileGraveyardRememberCards(set) => {
                    let players: Vec<_> = self.program_players(set, &item).collect();
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, object)| {
                            object.zone == Zone::Graveyard
                                && object.is_card()
                                && players.contains(&object.owner)
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    let events = self.move_objects_raw(&ids, Zone::Exile);
                    let actual = events
                        .iter()
                        .filter(|event| {
                            event.moved && event.destination == Zone::Exile && event.was_card
                        })
                        .flat_map(ZoneChange::objects_after);
                    match instruction {
                        Instruction::ExileGraveyardRememberCount(_) => {
                            self.state.resolving.as_mut().unwrap().moved_count =
                                Some(actual.count() as u64);
                        }
                        Instruction::ExileGraveyardRememberCards(_) => {
                            self.state.resolving.as_mut().unwrap().milled = actual.collect();
                        }
                        _ => {}
                    }
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::AddCastEntryCounters { kind, amount } => {
                    self.add_cast_entry_counters(&item, kind, amount)
                }
                Instruction::AddCastEntryCountersForControlledSubtypes { kind, subtypes } => {
                    self.add_cast_entry_counters_for_subtypes(&item, kind, subtypes)
                }
                Instruction::Recruit { token } => {
                    let player = item.controller;
                    self.draw_many(player, 1);
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards[player.index()] = 1;
                    resolution.discard_after =
                        Some(discard_events::DiscardAfter::Recruit(player, token));
                }
                Instruction::DrawThenDiscardIfDrew { amount, discard } => {
                    self.draw_then_discard_if_drew(
                        item.controller,
                        self.item_amount(amount, &item),
                        item.id,
                        discard,
                    );
                }
                Instruction::DrawRevealAndRemoveSourceLoyalty => {
                    self.draw_reveal_and_remove_source_loyalty(&item);
                }
                Instruction::DrawPowerOfTwoChosenX(set) => {
                    let amount = 1u128.checked_shl(item.x.unwrap_or(0)).unwrap_or(u128::MAX);
                    for player in self.program_players(set, &item) {
                        self.draw_many(player, amount);
                    }
                }
                Instruction::DrawHalfLibraryRoundedUp(set) => {
                    for player in self.program_players(set, &item) {
                        let amount = self.library_card_count(player).div_ceil(2) as u128;
                        self.draw_many(player, amount);
                    }
                }
                Instruction::Draw(set, _) | Instruction::DrawScaled(set, _) => {
                    let amount = match instruction {
                        Instruction::Draw(_, amount) => u128::from(amount),
                        Instruction::DrawScaled(_, value) => self.item_amount(value, &item),
                        _ => unreachable!(),
                    };
                    for player in self.program_players(set, &item) {
                        self.draw_from_program(player, amount, &item);
                        if self.state.resolution_free_casts.is_some() {
                            return;
                        }
                    }
                }
                Instruction::LookAtLibraryTops(set) => {
                    for owner in self.program_players(set, &item) {
                        if let Some(top) = self.top_library_card(owner) {
                            self.remember_private_library_top(
                                owner,
                                item.controller,
                                self.object_ref(top),
                            );
                        }
                    }
                }
                Instruction::LookAtTargetLibraryTopMayPutInGraveyard => {
                    if self.look_at_target_top_for_graveyard(&item) {
                        return;
                    }
                }
                Instruction::DrawToHandSize { players, size } => {
                    for player in self.program_players(players, &item) {
                        let count = usize::from(size).saturating_sub(self.hand_count(player));
                        self.draw_many(player, count as u128);
                    }
                }
                Instruction::DrawAndLoseLife(value) => {
                    let amount = self.item_amount(value, &item);
                    self.draw_then_lose_life(item.controller, amount);
                }
                Instruction::DrawRememberedObjects(amount) => {
                    self.state.resolving.as_mut().unwrap().remembered_objects = None;
                    self.draw_remembering_objects(item.controller, amount, item.id);
                }
                Instruction::RevealRememberedHandMayCastOneFree => {
                    let cards: Vec<_> = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .remembered_objects
                        .take()
                        .into_iter()
                        .flatten()
                        .filter(|object| {
                            self.object_ref(object.card) == *object
                                && self.state.objects[object.card as usize].zone == Zone::Hand
                        })
                        .collect();
                    for &object in &cards {
                        self.remember_public_hand(object);
                    }
                    if !cards.is_empty() {
                        self.offer_exact_free_casts(
                            item.controller,
                            cards,
                            Zone::Hand,
                            None,
                            false,
                        );
                        return;
                    }
                }
                Instruction::DrawRemembered(value) => {
                    let amount = self.item_amount(value, &item);
                    self.state.resolving.as_mut().unwrap().remembered_draws = Some(0);
                    self.draw_many_recording(item.controller, amount, item.id);
                }
                Instruction::IfNoRememberedDraws { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if resolution.remembered_draws.take().unwrap_or(0) > 0 {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfRememberedDrawsBelow { minimum, skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if resolution.remembered_draws.take().unwrap_or(0) < u64::from(minimum) {
                        resolution.pc += skip;
                    }
                }
                Instruction::DrawGreatestCreaturePowerRemember => {
                    let player = item.controller;
                    self.state.resolving.as_mut().unwrap().remembered_draws = Some(0);
                    let greatest = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, o)| {
                            o.zone == Zone::Battlefield
                                && o.controller == player
                                && self.is_creature(*id as CardId)
                        })
                        .map(|(id, _)| self.stats(id as CardId).power)
                        .max()
                        .unwrap_or(0)
                        .max(0);
                    self.draw_many_recording(
                        player,
                        u128::try_from(greatest).expect("nonnegative power"),
                        item.id,
                    );
                }
                Instruction::LoseLifeRememberedDraws => {
                    let player = item.controller;
                    let count = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .remembered_draws
                        .take()
                        .expect("remembered draw must precede its continuation");
                    self.lose_life(player, i128::from(count));
                }
                Instruction::LoseOpponentGainSame(value) => {
                    let amount = i128::try_from(self.item_amount(value, &item))
                        .capacity("life quantity representation exhausted");
                    self.lose_life(item.controller.other(), amount);
                    self.gain_life(item.controller, amount);
                }
                Instruction::DrainLifeScaled(value) => {
                    let amount = i128::try_from(self.item_amount(value, &item))
                        .capacity("life drain amount representation exhausted");
                    let opponent = item.controller.other();
                    let before = self.state.players[opponent.index()].life_lost_this_turn;
                    self.lose_life(opponent, amount);
                    let lost = self.state.players[opponent.index()].life_lost_this_turn - before;
                    self.gain_life(
                        item.controller,
                        i128::try_from(lost).capacity("life drain result exhausted"),
                    );
                }
                Instruction::OpponentSacrificeDiscardOrLoseLife { repetitions, life } => {
                    let count = self.item_amount(repetitions, &item);
                    self.start_repeated_life_choice(item.controller.other(), count, life);
                }
                Instruction::TargetSacrificeDiscardOrLoseLife(life) => {
                    if let Some(player) = self.program_players(PlayerSet::Targeted, &item).next() {
                        self.start_repeated_life_choice(player, 1, life);
                    }
                }
                Instruction::MayDiscardOrLoseLife { players, amount } => {
                    let mut affected = [false; 2];
                    for player in self.program_players(players, &item) {
                        affected[player.index()] = true;
                    }
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards = affected.map(usize::from);
                    resolution.discard_after =
                        Some(discard_events::DiscardAfter::LoseLifeForDeclinedDiscard {
                            players: affected,
                            paid: [false; 2],
                            amount,
                        });
                }
                Instruction::DiscardEachOrOpponentLosesLife(amount) => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards = [1; 2];
                    resolution.discard_after = Some(
                        discard_events::DiscardAfter::LoseLifeForMissingOpponentDiscard {
                            controller: item.controller,
                            amount,
                        },
                    );
                }
                Instruction::DiscardRandom(set, amount)
                | Instruction::DiscardRandomRememberKinds(set, amount) => {
                    let players: Vec<_> = self.program_players(set, &item).collect();
                    let mut selected = Vec::new();
                    for player in players {
                        self.select_random_hand_cards(player, amount, &mut selected);
                    }
                    let remember =
                        matches!(instruction, Instruction::DiscardRandomRememberKinds(..))
                            .then_some(discard_events::DiscardAfter::RememberKinds);
                    self.discard_batch_with_after(&selected, None, Some(item.controller), remember);
                }
                Instruction::UnlessDiscardedNonland { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if resolution.discarded_kinds != 0 && resolution.discarded_kinds & 2 == 0 {
                        resolution.pc += skip;
                    }
                }
                Instruction::IfDiscardedKinds { kinds, skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    if resolution.discarded_kinds & kinds == 0 {
                        resolution.pc += skip;
                    }
                }
                Instruction::DiscardOneRememberCard => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards[item.controller.index()] = 1;
                    resolution.discard_after =
                        Some(discard_events::DiscardAfter::RememberOne(item.controller));
                }
                Instruction::DiscardOneReflexiveManaValue(ability)
                | Instruction::DiscardOneReflexiveNonlandManaValue(ability)
                | Instruction::DiscardOneReflexiveManaValueMatching { ability, .. }
                | Instruction::DiscardExactlyReflexiveManaValue { ability, .. } => {
                    let amount = match instruction {
                        Instruction::DiscardExactlyReflexiveManaValue { amount, .. } => amount,
                        _ => 1,
                    };
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards[item.controller.index()] = usize::from(amount);
                    resolution.discard_after =
                        Some(discard_events::DiscardAfter::ReflexiveManaValue {
                            controller: item.controller,
                            excluded_kinds: match instruction {
                                Instruction::DiscardOneReflexiveNonlandManaValue(_) => 2,
                                _ => 0,
                            },
                            required_kinds: match instruction {
                                Instruction::DiscardOneReflexiveManaValueMatching {
                                    kinds, ..
                                } => kinds,
                                _ => 0,
                            },
                            amount,
                            ability,
                        });
                }
                Instruction::CastRememberedDiscardFree => {
                    let card = self.state.resolving.as_mut().unwrap().discarded_card.take();
                    if let Some(card) = card
                        && self.offer_discard_result_free_cast(item.controller, card)
                    {
                        return;
                    }
                }
                Instruction::DiscardTwoNonlandReflexive(ability)
                | Instruction::DiscardOneNonlandReflexive(ability) => {
                    let amount =
                        if matches!(instruction, Instruction::DiscardTwoNonlandReflexive(_)) {
                            2
                        } else {
                            1
                        };
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards[item.controller.index()] = amount;
                    resolution.discard_after = Some(discard_events::DiscardAfter::ReflexiveCount {
                        controller: item.controller,
                        ability,
                        nonland_only: true,
                    });
                }
                Instruction::SearchLibraryOrOutsideLegendarySplit {
                    maximum,
                    opponent_choices,
                } => {
                    self.start_legendary_split_search(item.controller, maximum, opponent_choices);
                    return;
                }
                Instruction::Learn => {
                    self.start_learn(item.controller, item.id);
                    return;
                }
                Instruction::ChooseOutsideCardToLibraryTop => {
                    self.start_outside_top_choice(item.controller);
                    return;
                }
                Instruction::ChooseOutsideGameCard => {
                    self.start_single_outside_choice(item.controller, item.id);
                    return;
                }
                Instruction::ChooseNamedOutsideGameCard(name) => {
                    let name = crate::CardName::from_name(name).expect("named outside card");
                    self.start_named_outside_choice(item.controller, item.id, name);
                    return;
                }
                Instruction::RevealTwoOutsideCards => {
                    if self.start_outside_choice(item.controller) {
                        return;
                    }
                }
                Instruction::RevealTwoOutsideCardsWithSelf(effects) => {
                    if self.start_outside_choice_with_self(item.controller, item.id, effects) {
                        return;
                    }
                }
                Instruction::OpponentsDiscardTwoDrawUnlessTwoNonland => {
                    self.state.resolving.as_mut().unwrap().discards
                        [item.controller.other().index()] = 2;
                    self.state.resolving.as_mut().unwrap().discard_after = Some(
                        discard_events::DiscardAfter::DrawUnlessOpponentDiscardedTwoNonland(
                            item.controller,
                        ),
                    );
                }
                Instruction::DiscardOneEachDrawUnlessManaValue { players, minimum } => {
                    let mut affected = [false; 2];
                    for player in self.program_players(players, &item) {
                        affected[player.index()] = true;
                    }
                    let resolution = self.state.resolving.as_mut().unwrap();
                    resolution.discards = affected.map(usize::from);
                    resolution.discard_after =
                        Some(discard_events::DiscardAfter::DrawUnlessDiscardedManaValue {
                            controller: item.controller,
                            affected,
                            minimum,
                        });
                }
                Instruction::DiscardThenDrawForTypes { players, amount }
                | Instruction::DiscardThenDrawForOwnCount { players, amount } => {
                    for player in self.program_players(players, &item) {
                        self.state.resolving.as_mut().unwrap().discards[player.index()] =
                            usize::from(amount);
                    }
                    self.state.resolving.as_mut().unwrap().discard_after =
                        Some(match instruction {
                            Instruction::DiscardThenDrawForOwnCount { .. } => {
                                discard_events::DiscardAfter::DrawActual {
                                    players: std::array::from_fn(|index| {
                                        index == item.controller.index()
                                    }),
                                    bonus: 0,
                                }
                            }
                            _ => discard_events::DiscardAfter::DrawCardTypes(item.controller),
                        });
                }
                Instruction::DiscardOneMatchingOr { filter, otherwise } => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::DiscardOneMatchingOr { filter, otherwise },
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::Discard(set, _)
                | Instruction::DiscardRememberKinds(set, _)
                | Instruction::DiscardScaled(set, _)
                | Instruction::DiscardRememberCount { players: set, .. } => {
                    let amount = match instruction {
                        Instruction::Discard(_, n)
                        | Instruction::DiscardRememberKinds(_, n)
                        | Instruction::DiscardRememberCount { amount: n, .. } => usize::from(n),
                        Instruction::DiscardScaled(_, value) => {
                            usize::try_from(self.item_amount(value, &item))
                                .capacity("discard amount exhausted")
                        }
                        _ => unreachable!(),
                    };
                    for player in self.program_players(set, &item) {
                        self.state.resolving.as_mut().unwrap().discards[player.index()] = amount;
                    }
                    if matches!(instruction, Instruction::DiscardRememberCount { .. }) {
                        let resolution = self.state.resolving.as_mut().unwrap();
                        resolution.moved_count = None;
                        resolution.discard_after =
                            Some(discard_events::DiscardAfter::RememberActual);
                    } else if matches!(instruction, Instruction::DiscardRememberKinds(..)) {
                        let resolution = self.state.resolving.as_mut().unwrap();
                        resolution.discarded_kinds = 0;
                        resolution.discard_after =
                            Some(discard_events::DiscardAfter::RememberKinds);
                    }
                }
                Instruction::CreateEmblem(factory) => self.create_emblem(item.controller, factory),
                Instruction::GrantRememberedExilesToEntryEmblem => {
                    self.grant_remembered_exiles_to_entry_emblem(&item)
                }
                Instruction::IncreaseSpellGenericCostThisTurn(players, amount) => {
                    for player in self.program_players(players, &item) {
                        self.increase_spell_generic_cost_this_turn(player, amount);
                    }
                }
                Instruction::GrantNextNoncreatureArtifactAffinity => {
                    self.grant_next_noncreature_artifact_affinity(item.controller);
                }
                Instruction::CreatureFlashAndEntryCounterUntilNextTurn => {
                    let grant = &mut self
                        .state
                        .roles
                        .get_or_insert_with(Default::default)
                        .creature_flash_and_entry_counters[item.controller.index()];
                    *grant = grant
                        .checked_add(1)
                        .capacity("creature entry counter grant exhausted");
                }
                Instruction::GrantSorceryFlashThisTurn => {
                    self.grant_sorcery_flash_this_turn(item.controller);
                }
                Instruction::GrantNextSpellUncounterable => {
                    self.grant_next_spell_uncounterable(item.controller)
                }
                Instruction::GrantGraveyardSpellsAndExileCardsThisTurn => {
                    self.grant_graveyard_spells_and_exile_cards(item.controller)
                }
                Instruction::EndTurn => {
                    self.end_turn_effect();
                    return;
                }
                Instruction::WinGame => {
                    self.try_win_game(item.controller);
                    if self.state.outcome.is_some() {
                        self.state.resolving = None;
                        return;
                    }
                }
                Instruction::WinIfLibraryEmpty | Instruction::WinIfLibraryAtMostRememberedCount => {
                    let threshold = if instruction == Instruction::WinIfLibraryEmpty {
                        0
                    } else {
                        self.item_amount(AmountValue::RememberedCount, &item)
                    };
                    if self.library_card_count(item.controller) as u128 <= threshold {
                        self.try_win_game(item.controller);
                        if self.state.outcome.is_some() {
                            self.state.resolving = None;
                            return;
                        }
                    }
                }
                Instruction::WinIfDistinctSubtypeNames { subtype, minimum } => {
                    if self.distinct_subtype_names(item.controller, subtype) >= usize::from(minimum)
                    {
                        self.try_win_game(item.controller);
                        if self.state.outcome.is_some() {
                            self.state.resolving = None;
                            return;
                        }
                    }
                }
                Instruction::LoseGame(set) => {
                    let mut lost = [false; 2];
                    for player in self.program_players(set, &item) {
                        lost[player.index()] = true;
                    }
                    let lost = self.allowed_game_losses(lost);
                    self.chosen_player_loss_triggers(lost);
                    self.commit_game_losses(lost);
                    if self.state.outcome.is_some() {
                        self.state.resolving = None;
                        self.state.pending = Pending::Terminal;
                        return;
                    }
                }
                Instruction::LoseGainedLife(set) => {
                    let amount = item
                        .life_event
                        .expect("life-event program requires context")
                        .amount;
                    for player in self.program_players(set, &item) {
                        self.lose_life(player, amount);
                    }
                }
                Instruction::ExchangeLifeTotalsWithTarget {
                    draw_controller_loss,
                } => {
                    if let Some(target) = self.program_players(PlayerSet::Targeted, &item).next() {
                        self.exchange_life_totals(item.controller, target, draw_controller_loss);
                    }
                }
                Instruction::SetControllerLifeToHalfStarting
                | Instruction::SetControllerLifeToStarting => {
                    let target = if instruction == Instruction::SetControllerLifeToStarting {
                        STARTING_LIFE
                    } else {
                        STARTING_LIFE / 2 + STARTING_LIFE % 2
                    };
                    let life = self.state.players[item.controller.index()].life;
                    match life.cmp(&target) {
                        std::cmp::Ordering::Less => {
                            let amount = target
                                .checked_sub(life)
                                .capacity("life gain amount exhausted");
                            self.gain_life(item.controller, amount);
                        }
                        std::cmp::Ordering::Greater => {
                            self.lose_life(item.controller, life - target)
                        }
                        std::cmp::Ordering::Equal => {}
                    }
                }
                Instruction::GainLifeIfControlsAny { filters, amount } => {
                    if self.controls_any_permanent_matching(item.controller, filters) {
                        self.gain_life(item.controller, i128::from(amount));
                    }
                }
                Instruction::GainLife(set, _) | Instruction::GainLifeScaled(set, _) => {
                    let amount = match instruction {
                        Instruction::GainLife(_, amount) => i128::from(amount),
                        Instruction::GainLifeScaled(_, value) => {
                            i128::try_from(self.item_amount(value, &item))
                                .capacity("life gain amount representation exhausted")
                        }
                        _ => unreachable!(),
                    };
                    let gains: Vec<_> = self
                        .program_players(set, &item)
                        .map(|player| (player, self.plan_life_gain(player, amount)))
                        .collect();
                    for (player, gain) in gains {
                        self.commit_life_gain(player, gain);
                    }
                }
                Instruction::GainLifeForDamageEventPlayers => {
                    self.gain_life_for_damage_event_players(&item);
                }
                Instruction::DrawIfLifeAtLeastSourceNote => {
                    let noted = item
                        .source
                        .and_then(|source| self.source_life_note(source.object))
                        .or_else(|| {
                            item.source_quantity_lki
                                .as_ref()
                                .and_then(|facts| facts.noted_life)
                        });
                    if self.state.players[item.controller.index()].life >= noted.unwrap_or(0) {
                        self.draw_many(item.controller, 1);
                    }
                }
                Instruction::NoteControllerLife => {
                    if let Some(source) = item.source {
                        self.set_source_life_note(
                            source.object,
                            self.state.players[item.controller.index()].life,
                        );
                    }
                }
                Instruction::DoubleControllerLifeTotal => {
                    let player = item.controller;
                    let life = self.state.players[player.index()].life;
                    if life > 0 {
                        self.gain_life(player, life);
                    } else if life < 0 {
                        self.lose_life(
                            player,
                            life.checked_abs()
                                .capacity("life doubling magnitude exhausted"),
                        );
                    }
                }
                Instruction::LoseLifeTargetController(amount)
                | Instruction::DamageTargetController(amount) => {
                    let resolution = self.state.resolving.as_ref().unwrap();
                    let players: Vec<_> = resolution
                        .target_card_facts()
                        .iter()
                        .filter(|facts| facts.group == resolution.target_group)
                        .map(|facts| facts.controller)
                        .collect();
                    if matches!(instruction, Instruction::LoseLifeTargetController(_)) {
                        for player in players {
                            self.lose_life(player, i128::from(amount));
                        }
                    } else {
                        let source = self.program_damage_source(&item);
                        let events: Vec<_> = players
                            .into_iter()
                            .map(|player| DamageEvent {
                                source,
                                target: Target::Player(player),
                                amount: i128::from(amount),
                                combat: false,
                                preventable: true,
                            })
                            .collect();
                        self.apply_damage_batch(&events);
                    }
                }
                Instruction::LoseLifeTargetCardManaValue(set) => {
                    let resolution = self.state.resolving.as_ref().unwrap();
                    let amount = resolution
                        .target_card_facts()
                        .iter()
                        .filter(|facts| facts.group == resolution.target_group)
                        .map(|facts| i128::from(facts.mana_value))
                        .sum::<i128>();
                    for player in self.program_players(set, &item) {
                        self.lose_life(player, amount);
                    }
                }
                Instruction::LoseLifeScaled(set, value) => {
                    let amount = i128::try_from(self.item_amount(value, &item))
                        .capacity("life loss amount exhausted");
                    for player in self.program_players(set, &item) {
                        self.lose_life(player, amount);
                    }
                }
                Instruction::CombatDamageByGreaterToughnessThisTurn => {
                    self.state
                        .roles
                        .get_or_insert_default()
                        .toughness_combat_damage[item.controller.index()] = true;
                }
                Instruction::DrainOpponents(amount) => {
                    let other = item.controller.other();
                    let before = self.state.players[other.index()].life;
                    self.lose_life(other, i128::from(amount));
                    let lost = before
                        .checked_sub(self.state.players[other.index()].life)
                        .capacity("life drain representation exhausted")
                        .max(0);
                    if lost > 0 {
                        self.gain_life(item.controller, lost);
                    }
                }
                Instruction::LoseLife(set, amount) => {
                    // These paired instructions represent an accepted payment,
                    // while ordinary LoseLife remains an unreplaced loss.
                    let life_payment = resolution.pc >= 2
                        && matches!(
                            resolution.program[resolution.pc - 2],
                            Instruction::MayPayOpponentLife { .. }
                                | Instruction::MayPayControllerLife { .. }
                        );
                    for player in self.program_players(set, &item) {
                        if life_payment {
                            self.pay_life(player, i128::from(amount));
                        } else {
                            self.lose_life(player, i128::from(amount));
                        }
                    }
                }
                Instruction::UntapPlayerCreatures(players) => {
                    let recipients = self.player_creature_recipients(players, &item);
                    self.untap_objects(&recipients, untap_rules::UntapCause::Effect);
                }
                Instruction::PutOtherControlledCreaturesExceptSource { kind, amount } => {
                    let changes = self
                        .player_creature_recipients(PlayerSet::Controller, &item)
                        .into_iter()
                        .filter(|&id| {
                            self.object_ref(id)
                                != item
                                    .source
                                    .expect("instruction requires an object source")
                                    .object
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::GrowOtherThanTargetedControlledCreatures { power, toughness } => {
                    let stats = Stats {
                        power: i128::from(power),
                        toughness: i128::from(toughness),
                    };
                    for id in self.player_creature_recipients(PlayerSet::Controller, &item) {
                        if !item
                            .targets
                            .iter()
                            .any(|target| target.object == Some(self.object_ref(id)))
                        {
                            self.state.objects[id as usize].growth += stats;
                        }
                    }
                }
                Instruction::PutOtherControlledCreatureCounters { kind, amount } => {
                    let changes = self
                        .player_creature_recipients(PlayerSet::Controller, &item)
                        .into_iter()
                        .filter(|&id| {
                            !item
                                .targets
                                .iter()
                                .any(|t| t.object == Some(self.object_ref(id)))
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutPlayerCreatureCounters {
                    players,
                    kind,
                    amount,
                } => {
                    let changes = self
                        .player_creature_recipients(players, &item)
                        .into_iter()
                        .map(|id| {
                            let mut counters = Counters::default();
                            counters.add(kind, u64::from(amount));
                            (self.object_ref(id), counters)
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutControlledCreatureCountersWith {
                    required,
                    kind,
                    amount,
                } => {
                    let changes = self
                        .player_creature_recipients(PlayerSet::Controller, &item)
                        .into_iter()
                        .filter(|&id| self.counter_count(id, required) > 0)
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutControlledCreatureCountersBelowToughness {
                    threshold,
                    kind,
                    amount,
                } => {
                    let threshold = i128::try_from(self.item_amount(threshold, &item)).ok();
                    let query = self.characteristic_query();
                    let changes = self
                        .player_creature_recipients(PlayerSet::Controller, &item)
                        .into_iter()
                        .filter(|&id| {
                            threshold.is_none_or(|limit| query.stats(id).toughness < limit)
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCounterBearingControlledCreatureCounters { kind, amount } => {
                    let changes = self
                        .player_creature_recipients(PlayerSet::Controller, &item)
                        .into_iter()
                        .filter(|&id| self.counter_amounts(id).has_any())
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::GrantLandManaUntilSourceCast => self
                    .grant_land_mana_until_paid_source_cast(
                        &item,
                        SourceLinkedEffectKind::GrantTwoColorlessUntilSourceCast,
                    ),
                Instruction::GrantLandManaChoiceUntilSourceCast { colors } => self
                    .grant_land_mana_until_paid_source_cast(
                        &item,
                        SourceLinkedEffectKind::GrantManaChoiceUntilSourceCast { colors },
                    ),
                Instruction::TapNonlandsAndSkipNextUntap(players) => {
                    let selected = self.program_players(players, &item).collect::<Vec<_>>();
                    let recipients = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, o)| {
                            let id = id as CardId;
                            (o.zone == Zone::Battlefield
                                && selected.contains(&o.controller)
                                && self.current_kinds(id) & 2 == 0)
                                .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    self.tap_objects_as(item.controller, &recipients);
                    self.prevent_next_controller_untaps(recipients);
                }
                Instruction::TapPermanentGroup(filters) => {
                    let recipients = self.battlefield_group(&item, filters);
                    self.tap_objects_as(item.controller, &recipients);
                }
                Instruction::UntapPermanentGroup(filters) => {
                    let recipients = self.battlefield_group(&item, filters);
                    self.untap_objects(&recipients, untap_rules::UntapCause::Effect);
                }
                Instruction::UntapSubtype {
                    players,
                    subtype,
                    other,
                } => {
                    let players: Vec<_> = self.program_players(players, &item).collect();
                    let recipients: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && players.contains(&object.controller)
                                && (!other
                                    || item.source.is_none_or(|source| {
                                        source.object != self.object_ref(*id as CardId)
                                    }))
                                && self.has_subtype(*id as CardId, subtype)
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    self.untap_objects(&recipients, untap_rules::UntapCause::Effect);
                }
                Instruction::GrantCounterBearingCreatures(keywords) => {
                    let recipients: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            let id = id as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.is_creature(id)
                                && self.counter_amounts(id).has_any())
                            .then_some(id)
                        })
                        .collect();
                    if let Some(source) = item.source {
                        self.grant_keyword_effects(&recipients, source.object, keywords);
                    }
                }
                Instruction::RemovePermanentGroupKeywords { filters, keywords } => {
                    self.remove_permanent_group_keywords(&item, filters, keywords);
                }
                Instruction::RemovePlayerCreatureKeywords { players, keywords } => {
                    if let Some(source) = item.source {
                        let recipients = self.player_creature_recipients(players, &item);
                        self.remove_group_keywords(source.object, recipients, keywords, None);
                    }
                }
                Instruction::UntapControlledLands => {
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && self.current_kinds(id as CardId) & 2 != 0)
                                .then_some(id as CardId)
                        })
                        .collect();
                    self.untap_objects(&ids, untap_rules::UntapCause::Effect);
                }
                Instruction::UntapControlledTokens | Instruction::UntapControlledSnowPermanents => {
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, o)| {
                            (o.zone == Zone::Battlefield
                                && o.controller == item.controller
                                && match instruction {
                                    Instruction::UntapControlledTokens => o.is_token(),
                                    _ => {
                                        ability_world::CharacteristicWorld::snow(self, id as CardId)
                                    }
                                })
                            .then_some(id as CardId)
                        })
                        .collect();
                    self.untap_objects(&ids, untap_rules::UntapCause::Effect);
                }
                Instruction::UntapCreatures(filter) | Instruction::TapCreatures(filter) => {
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, _)| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                *id as CardId,
                            )
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    if matches!(instruction, Instruction::TapCreatures(_)) {
                        self.tap_objects_as(item.controller, &ids);
                    } else {
                        self.untap_objects(&ids, untap_rules::UntapCause::Effect);
                    }
                }
                Instruction::UntapColoredCreatures { filter, color } => {
                    let recipients = self.colored_creature_group(&item, filter, color);
                    self.untap_objects(&recipients, untap_rules::UntapCause::Effect);
                }
                Instruction::UntapEventObject => {
                    // An untargeted event object remains identified even if it stops
                    // being a creature, or the Equipment leaves or attaches elsewhere.
                    let recipient = item.entering_object.or_else(|| {
                        item.attachment_trigger
                            .as_ref()
                            .map(|event| event.recipient)
                    });
                    if let Some(id) = recipient
                        .filter(|object| {
                            self.on_battlefield(object.card)
                                && self.object_ref(object.card) == *object
                        })
                        .map(|object| object.card)
                    {
                        self.untap_objects(&[id], untap_rules::UntapCause::Effect);
                    }
                }
                Instruction::RemoveFromCombat(subject) => {
                    for id in self.keyword_subjects(&item, subject) {
                        self.remove_from_combat(id, self.object_ref(id));
                    }
                }
                Instruction::TapSourceAndTargets => {
                    let mut permanents = self.keyword_subjects(&item, Subject::Source);
                    permanents.extend(self.keyword_subjects(&item, Subject::Targets));
                    self.tap_objects_as(item.controller, &permanents);
                }
                Instruction::UntapSource | Instruction::TapSource => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        if instruction == Instruction::TapSource {
                            self.tap_objects_as(
                                item.controller,
                                &[item
                                    .source
                                    .expect("instruction requires an object source")
                                    .id],
                            );
                        } else {
                            self.untap_objects(
                                &[item
                                    .source
                                    .expect("instruction requires an object source")
                                    .id],
                                untap_rules::UntapCause::Effect,
                            );
                        }
                    }
                }
                Instruction::DamageEachPlayerPerNonbasicLand => {
                    let source = self.program_damage_source(&item);
                    let events: Vec<_> = [Player::P0, Player::P1]
                        .into_iter()
                        .map(|player| {
                            let amount = self.nonbasic_land_count(player);
                            DamageEvent {
                                preventable: true,
                                source,
                                target: Target::Player(player),
                                amount: amount as i128,
                                combat: false,
                            }
                        })
                        .collect();
                    self.apply_damage_batch(&events);
                }
                Instruction::DamageByTargetPower { power_group } => {
                    let amount = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .target_card_facts()
                        .iter()
                        .find(|fact| fact.group == power_group)
                        .map_or(0, |fact| fact.power.max(0));
                    let source = self.program_damage_source(&item);
                    let events: Vec<_> = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .map(|bound| DamageEvent {
                            preventable: true,
                            source,
                            target: bound.target,
                            amount,
                            combat: false,
                        })
                        .collect();
                    self.apply_damage_batch(&events);
                }
                Instruction::IfDealtDamageToPlayer { skip } => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let batch = resolution
                        .facts
                        .as_mut()
                        .and_then(|facts| facts.damage.take())
                        .expect("remembered damage must precede its continuation");
                    if batch.players == 0 {
                        resolution.pc += skip;
                    }
                }
                Instruction::DiscardDamagedPlayers(_)
                | Instruction::DamagedPlayersCannotGainLifeForGame => {
                    let resolution = self.state.resolving.as_mut().unwrap();
                    let players = resolution
                        .facts
                        .as_mut()
                        .and_then(|facts| facts.damage.take())
                        .expect("remembered damage must precede its continuation")
                        .players;
                    for player in [Player::P0, Player::P1] {
                        if players & (1 << player.index()) == 0 {
                            continue;
                        }
                        match instruction {
                            Instruction::DiscardDamagedPlayers(amount) => {
                                resolution.discards[player.index()] = usize::from(amount);
                            }
                            Instruction::DamagedPlayersCannotGainLifeForGame => {
                                self.state.players[player.index()].cannot_gain_life_for_game = true;
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                Instruction::ReturnChosenCreatureTypeFromGraveyard => {
                    self.return_resolution_chosen_type(item.controller)
                }
                Instruction::ReturnUpToChosenCreatureTypeFromGraveyard(maximum) => {
                    if self.start_chosen_subtype_graveyard_return(&item, maximum) {
                        return;
                    }
                }
                Instruction::EnteringPowerDamagePlayers(players) => {
                    self.event_object_power_damage_players(&item, players)
                }
                Instruction::DamagePlayersAndTheirCreatures { .. }
                | Instruction::DamagePlayersAndPermanents { .. }
                | Instruction::DamagePlayerCreatures { .. }
                | Instruction::DamagePlayerPermanents { .. } => {
                    let (players, controllers, kinds, amount) = match instruction {
                        Instruction::DamagePlayerCreatures { players, amount } => {
                            (None, players, 1, AmountValue::Fixed(amount))
                        }
                        Instruction::DamagePlayersAndTheirCreatures { players, amount } => {
                            (Some(players), players, 1, amount)
                        }
                        Instruction::DamagePlayersAndPermanents {
                            players,
                            permanent_controllers,
                            kinds,
                            amount,
                        } => (Some(players), permanent_controllers, kinds, amount),
                        Instruction::DamagePlayerPermanents {
                            players,
                            kinds,
                            amount,
                        } => (None, players, kinds, amount),
                        _ => unreachable!(),
                    };
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("damage amount representation exhausted");
                    let source = self.program_damage_source(&item);
                    let mut affected_controllers = [false; 2];
                    for controller in self.program_players(controllers, &item) {
                        affected_controllers[controller.index()] = true;
                    }
                    let targets = players
                        .into_iter()
                        .flat_map(|players| self.program_players(players, &item))
                        .map(Target::Player)
                        .chain(
                            self.state
                                .objects
                                .iter()
                                .enumerate()
                                .filter(|(id, o)| {
                                    o.zone == Zone::Battlefield
                                        && affected_controllers[o.controller.index()]
                                        && self.current_kinds(*id as CardId) & kinds != 0
                                })
                                .map(|(id, _)| Target::Card(id as CardId)),
                        );
                    let events: Vec<_> = targets
                        .map(|target| DamageEvent {
                            preventable: true,
                            source,
                            target,
                            amount,
                            combat: false,
                        })
                        .collect();
                    self.apply_damage_batch(&events);
                }
                Instruction::GrantKeywordsToUnchosenTargets { group, keywords } => {
                    let chosen = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .remembered_objects
                        .as_ref()
                        .and_then(|objects| objects.first())
                        .copied();
                    if let (Some(source), Some(chosen)) = (item.source, chosen) {
                        let recipients = item
                            .targets
                            .iter()
                            .filter_map(|bound| {
                                bound
                                    .object
                                    .filter(|object| {
                                        *object != chosen
                                            && bound.group == group
                                            && self.on_battlefield(object.card)
                                            && self.object_ref(object.card) == *object
                                    })
                                    .map(|object| object.card)
                            })
                            .collect::<Vec<_>>();
                        self.grant_keyword_effects(&recipients, source.object, keywords);
                    }
                }
                Instruction::DamageRandomOpposingCreature(amount) => {
                    let query = self.characteristic_query();
                    let choices: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            let id = id as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller != item.controller
                                && query.kinds(id) & 1 != 0)
                                .then_some(id)
                        })
                        .collect();
                    if !choices.is_empty() {
                        let index = self.state.rng.below(choices.len() as u64) as usize;
                        self.apply_damage_batch(&[DamageEvent {
                            source: self.program_damage_source(&item),
                            target: Target::Card(choices[index]),
                            amount: i128::from(amount),
                            combat: false,
                            preventable: true,
                        }]);
                    }
                }
                Instruction::Damage(_)
                | Instruction::DamageRememberPlayers(_)
                | Instruction::DamageRememberPermanents(_)
                | Instruction::DamageRememberCreatures(_)
                | Instruction::DamageRememberPlayersScaled(_)
                | Instruction::DamageScaled(_)
                | Instruction::DamageByEnteringPower
                | Instruction::DamagePlayers(_, _)
                | Instruction::DamagePlayersScaled(_, _)
                | Instruction::DamageDiscardAmount(_) => {
                    let amount = match instruction {
                        Instruction::Damage(amount)
                        | Instruction::DamageRememberPlayers(amount)
                        | Instruction::DamageRememberPermanents(amount)
                        | Instruction::DamageRememberCreatures(amount)
                        | Instruction::DamagePlayers(_, amount) => i128::from(amount),
                        Instruction::DamageScaled(value)
                        | Instruction::DamageRememberPlayersScaled(value)
                        | Instruction::DamagePlayersScaled(_, value) => {
                            i128::try_from(self.item_amount(value, &item))
                                .capacity("damage amount representation exhausted")
                        }
                        Instruction::DamageByEnteringPower => self
                            .resolved_stat_value(&item, ResolvedStatValue::EnteringPower)
                            .unwrap_or(0)
                            .max(0),
                        Instruction::DamageDiscardAmount(_) => i128::from(
                            item.discard_event
                                .expect("discard-sized effect requires event")
                                .amount,
                        ),
                        _ => unreachable!(),
                    };
                    let source = self.program_damage_source(&item);
                    let event = |target| DamageEvent {
                        preventable: true,
                        source,
                        target,
                        amount,
                        combat: false,
                    };
                    let events: Vec<_> = if let Instruction::DamagePlayers(players, _)
                    | Instruction::DamagePlayersScaled(players, _)
                    | Instruction::DamageDiscardAmount(players) =
                        instruction
                    {
                        self.program_players(players, &item)
                            .map(|player| event(Target::Player(player)))
                            .collect()
                    } else {
                        item.targets
                            .iter()
                            .copied()
                            .filter(|&bound| self.same_target_object(bound))
                            .map(|bound| event(bound.target))
                            .collect()
                    };
                    if matches!(
                        instruction,
                        Instruction::DamageRememberPlayers(_)
                            | Instruction::DamageRememberPermanents(_)
                            | Instruction::DamageRememberCreatures(_)
                            | Instruction::DamageRememberPlayersScaled(_)
                    ) {
                        self.state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .facts
                            .get_or_insert_with(Default::default)
                            .damage = Some(RememberedDamage {
                            permanents: matches!(
                                instruction,
                                Instruction::DamageRememberPermanents(_)
                                    | Instruction::DamageRememberCreatures(_)
                            )
                            .then(Vec::new),
                            creatures_only: matches!(
                                instruction,
                                Instruction::DamageRememberCreatures(_)
                            ),
                            ..RememberedDamage::default()
                        });
                        self.apply_damage_batch_recording(&events, Some(item.id));
                    } else {
                        self.apply_damage_batch(&events);
                    }
                }
                Instruction::GrowRememberedDamagedCreatures { power, toughness } => {
                    let recipients = self
                        .state
                        .resolving
                        .as_mut()
                        .and_then(|resolution| resolution.facts.as_mut())
                        .and_then(|facts| facts.damage.as_mut())
                        .filter(|damage| damage.creatures_only)
                        .and_then(|damage| damage.permanents.take())
                        .unwrap_or_default();
                    let stats = Stats {
                        power: i128::from(power),
                        toughness: i128::from(toughness),
                    };
                    for object in recipients {
                        if self.on_battlefield(object.card)
                            && self.object_ref(object.card) == object
                        {
                            self.state.objects[object.card as usize].growth += stats;
                        }
                    }
                }
                Instruction::SetBaseStats {
                    subject,
                    power,
                    toughness,
                } => self.set_base_stats(&item, subject, power, toughness),
                Instruction::SetTargetCreatureBaseUntilNextTurn { power, toughness } => {
                    self.set_target_creature_base_until_next_turn(&item, power, toughness);
                }
                Instruction::SetBaseStatsPermanent {
                    subject,
                    power,
                    toughness,
                } => self.set_permanent_base_stats(&item, subject, power, toughness),
                Instruction::SetBaseStatsFromSource { subject } => {
                    self.set_base_stats_from_source(&item, subject);
                }
                Instruction::SetPermanentGroupBaseStats {
                    filters,
                    exclude_source,
                    power,
                    toughness,
                } => {
                    self.set_permanent_group_base_stats(
                        &item,
                        filters,
                        exclude_source,
                        power,
                        toughness,
                    );
                }
                Instruction::SetResolvedBaseStats {
                    subject,
                    power,
                    toughness,
                } => {
                    self.set_resolved_base_stats(&item, subject, power, toughness);
                }
                Instruction::Grow {
                    subject,
                    power,
                    toughness,
                }
                | Instruction::GrowScaled {
                    subject,
                    power,
                    toughness,
                    ..
                }
                | Instruction::GrowResolved {
                    subject,
                    power,
                    toughness,
                    ..
                } => {
                    let amount = match instruction {
                        Instruction::GrowScaled { amount, .. } => {
                            i128::try_from(self.item_amount(amount, &item))
                                .capacity("growth amount representation exhausted")
                        }
                        Instruction::GrowResolved { value, .. } => {
                            self.resolved_stat_value(&item, value).unwrap_or(0).max(0)
                        }
                        _ => 1,
                    };
                    let stats = Stats {
                        power: i128::from(power)
                            .checked_mul(amount)
                            .capacity("power representation exhausted"),
                        toughness: i128::from(toughness)
                            .checked_mul(amount)
                            .capacity("toughness representation exhausted"),
                    };
                    match subject {
                        Subject::Source => {
                            if self.on_battlefield(
                                item.source
                                    .expect("instruction requires an object source")
                                    .id,
                            ) && self.object_ref(
                                item.source
                                    .expect("instruction requires an object source")
                                    .id,
                            ) == item
                                .source
                                .expect("instruction requires an object source")
                                .object
                            {
                                self.state.objects[item
                                    .source
                                    .expect("instruction requires an object source")
                                    .id
                                    as usize]
                                    .growth += stats;
                            }
                        }
                        Subject::Attached => {
                            if let Some(id) = self.attached_subject(&item) {
                                self.state.objects[id as usize].growth += stats;
                            }
                        }
                        Subject::Entering => {
                            if let Some(id) = self.entering_subject(&item) {
                                self.state.objects[id as usize].growth += stats;
                            }
                        }
                        Subject::Targets => {
                            for bound in &item.targets {
                                if self.same_target_object(*bound)
                                    && let Target::Card(id) = bound.target
                                {
                                    self.state.objects[id as usize].growth += stats;
                                }
                            }
                        }
                    }
                }
                Instruction::GrowSourceWithPowerReflexive {
                    power,
                    toughness,
                    threshold,
                    ability,
                } => {
                    if let Some(source) = item.source.filter(|source| {
                        self.on_battlefield(source.id)
                            && self.object_ref(source.id) == source.object
                    }) {
                        let was_at_threshold = self.is_creature(source.id)
                            && self.stats(source.id).power == i128::from(threshold);
                        self.state.objects[source.id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                        if !was_at_threshold
                            && self.is_creature(source.id)
                            && self.stats(source.id).power == i128::from(threshold)
                        {
                            self.queue_reflexive(&item, ability, None);
                        }
                    }
                }
                Instruction::GrowTargetGroup {
                    group,
                    power,
                    toughness,
                } => {
                    let stats = Stats {
                        power: i128::from(power),
                        toughness: i128::from(toughness),
                    };
                    for &target in &item.targets {
                        if target.group == group
                            && let Target::Card(id) = target.target
                            && self.same_target_object(target)
                            && self.on_battlefield(id)
                        {
                            self.state.objects[id as usize].growth += stats;
                        }
                    }
                }
                Instruction::GrowEventPowerToughnessDifference => {
                    let event = item
                        .entering_object
                        .or_else(|| item.event_object.as_ref().map(|event| event.object));
                    if let Some(object) = event.filter(|object| {
                        self.on_battlefield(object.card)
                            && self.object_ref(object.card) == *object
                            && self.is_creature(object.card)
                    }) {
                        let id = object.card;
                        let stats = self.stats(id);
                        let amount = i128::try_from(stats.power.abs_diff(stats.toughness))
                            .capacity("event creature stat difference exhausted");
                        self.state.objects[id as usize].growth += Stats {
                            power: amount,
                            toughness: amount,
                        };
                    }
                }
                Instruction::EvolveSource {
                    required,
                    types,
                    stats,
                    keywords,
                    ability,
                } => {
                    self.evolve_source(&item, required, types, stats, keywords, ability);
                }
                Instruction::AddCreatureTypes { subject, types } => {
                    self.add_creature_types(&item, subject, types)
                }
                Instruction::AddControlledCreatureTypes(types) => {
                    self.add_controlled_creature_types(&item, types);
                }
                Instruction::ChangeCreatureTypesUntilEndTurn {
                    subject,
                    types,
                    additional,
                } => self.change_creature_types_until_end_turn(&item, subject, types, additional),
                Instruction::GrantCreatureGraveyardCastThisTurn {
                    entry_counter,
                    additional_types,
                } => {
                    self.grant_paid_graveyard_cast_this_turn(
                        &item,
                        graveyard_paid_casts::PaidGraveyardGrant::Creature {
                            entry_counter,
                            additional_types,
                            repeat_with_forage: false,
                        },
                    );
                }
                Instruction::GrantCreatureGraveyardForageThisTurn { entry_counter } => {
                    self.grant_paid_graveyard_cast_this_turn(
                        &item,
                        graveyard_paid_casts::PaidGraveyardGrant::Creature {
                            entry_counter,
                            additional_types: &[],
                            repeat_with_forage: true,
                        },
                    );
                }
                Instruction::GrantInstantSorceryFromAnyGraveyardThisTurn => {
                    self.grant_paid_graveyard_cast_this_turn(
                        &item,
                        graveyard_paid_casts::PaidGraveyardGrant::InstantSorceryAnyGraveyard,
                    );
                }
                Instruction::GrantTargetedGraveyardCastWithExileReplacement
                | Instruction::GrantTargetedGraveyardPlayTapped
                | Instruction::GrantTargetedGraveyardCastUnlessOwnCreature { .. } => {
                    let own_creature_target_surcharge = match instruction {
                        Instruction::GrantTargetedGraveyardCastUnlessOwnCreature { increase } => {
                            increase
                        }
                        _ => 0,
                    };
                    let target = item.targets.iter().find_map(|bound| {
                        bound.object.filter(|object| {
                            self.same_target_object(*bound)
                                && self.state.objects[object.card as usize].zone == Zone::Graveyard
                                && self.state.objects[object.card as usize].owner == item.controller
                        })
                    });
                    if let Some(card) = target {
                        self.grant_paid_graveyard_cast_this_turn(
                            &item,
                            graveyard_paid_casts::PaidGraveyardGrant::ExactCard {
                                object: card,
                                own_creature_target_surcharge,
                                play_tapped: instruction
                                    == Instruction::GrantTargetedGraveyardPlayTapped,
                            },
                        );
                    }
                }
                Instruction::AddLegendaryCreatureTypes { subject, types } => {
                    self.grant_legendary_creature_types(&item, subject, types)
                }
                Instruction::GrantAllCreatureTypes(subject) => {
                    self.grant_all_creature_types(&item, subject)
                }
                Instruction::SetTargetBasicLandTypeUntilCleanup => {
                    self.state.pending = Pending::ResolutionBasicLandType {
                        player: item.controller,
                    };
                    return;
                }
                Instruction::GrantAllBasicLandTypesUntilCleanup => {
                    self.grant_all_basic_land_types_until_cleanup(&item);
                }
                Instruction::AddBasicLandType { subject, kind } => {
                    self.add_basic_land_type(&item, subject, kind, None);
                }
                Instruction::AddBasicLandTypeWhileCounter {
                    subject,
                    kind,
                    counter,
                } => {
                    self.add_basic_land_type(&item, subject, kind, Some(counter));
                }
                Instruction::SetCreatureTypes { subject, types } => {
                    self.set_creature_types(&item, subject, types);
                }
                Instruction::SacrificeAbilitySource => {
                    let source = item.target_source();
                    if self.on_battlefield(source.card)
                        && self.object_ref(source.card) == source
                        && self.state.objects[source.card as usize].controller == item.controller
                    {
                        self.sacrifice_batch(&[(item.controller, source.card)]);
                    }
                }
                Instruction::ExileBattlefieldSource
                | Instruction::ExileBattlefieldSourceOrSkip(_)
                | Instruction::ExileSourceGainLifeIfMoved(_) => {
                    let source = item.source.expect("battlefield exile has a source").object;
                    let exiled = self.on_battlefield(source.card)
                        && self.object_ref(source.card) == source
                        && {
                            let event = self.move_object(source.card, Zone::Exile);
                            event.moved && event.destination == Zone::Exile
                        };
                    match instruction {
                        Instruction::ExileBattlefieldSourceOrSkip(skip) if !exiled => {
                            self.state.resolving.as_mut().unwrap().pc += skip;
                        }
                        Instruction::ExileSourceGainLifeIfMoved(life) if exiled => {
                            self.gain_life(item.controller, i128::from(life));
                        }
                        _ => {}
                    }
                }
                Instruction::GrantCreatureAbility { filter, ability } => {
                    let ids = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.on_battlefield(id)
                                && self.is_creature(id)
                                && self.creature_matches(
                                    filter,
                                    item.controller,
                                    item.source
                                        .expect("instruction requires an object source")
                                        .object,
                                    id,
                                )
                        })
                        .collect::<Vec<_>>();
                    self.grant_temporary_ability_to(&item, ability, &ids);
                }
                Instruction::GrantUntilEndTurn { ability } => {
                    self.grant_temporary_ability(&item, ability)
                }
                Instruction::ReturnGrantedSource { counter, role } => {
                    self.return_granted_source(&item, counter, role, true)
                }
                Instruction::ReturnGrantedSourceUntapped => {
                    self.return_granted_source(&item, None, None, false)
                }
                Instruction::GrantSelfAbility(kind) => self.grant_self_ability(&item, kind),
                Instruction::GrantTargetSelfAbilityUntilEndOfTurn(kind)
                | Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(kind) => {
                    let recipients = if matches!(
                        instruction,
                        Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(_)
                    ) {
                        self.player_creature_recipients(PlayerSet::Controller, &item)
                    } else {
                        self.keyword_subjects(&item, Subject::Targets)
                    };
                    let mut timestamp = None;
                    for id in recipients {
                        let stamp = *timestamp.get_or_insert_with(|| self.next_role_timestamp());
                        self.grant_recipient_ability(
                            self.object_ref(id),
                            item.trigger_definition(),
                            kind,
                            stamp,
                            Some(self.state.turn),
                        );
                    }
                }
                Instruction::GrantTargetTriggerUntilEndOfTurn(ability) => {
                    let recipients = self.keyword_subjects(&item, Subject::Targets);
                    if !recipients.is_empty() {
                        self.grant_temporary_ability_to(&item, ability, &recipients);
                    }
                }
                Instruction::GrantBackupAbilities(grants) => {
                    self.grant_backup_abilities(&item, grants)
                }
                Instruction::GrantTargetActivationUntilEndOfTurn(ability) => {
                    self.grant_target_activation(&item, ability);
                }
                Instruction::GrantControlledCreatureActivationUntilEndOfTurn(ability) => {
                    self.grant_controlled_permanent_activation(&item, ability, None, true);
                }
                Instruction::GrantControlledSubtypeCreatureActivationUntilEndOfTurn {
                    subtype,
                    ability,
                } => {
                    self.grant_controlled_permanent_activation(&item, ability, Some(subtype), true);
                }
                Instruction::GrantControlledSubtypeActivationUntilEndOfTurn {
                    subtype,
                    ability,
                } => {
                    self.grant_controlled_permanent_activation(
                        &item,
                        ability,
                        Some(subtype),
                        false,
                    );
                }
                Instruction::GrantSourceTriggerUntilEndOfTurn(ability) => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        self.grant_temporary_ability_to(
                            &item,
                            ability,
                            &[item
                                .source
                                .expect("instruction requires an object source")
                                .object
                                .card],
                        );
                    }
                }
                Instruction::GrantSourcePermanentTrigger(ability) => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        let timestamp = self.next_role_timestamp();
                        self.grant_source_permanent_trigger(&item, ability, timestamp);
                    }
                }
                Instruction::GrantTargetPermanentTrigger(ability) => {
                    let recipients = self.keyword_subjects(&item, Subject::Targets);
                    if !recipients.is_empty() {
                        let timestamp = self.next_role_timestamp();
                        for recipient in recipients {
                            let object = self.object_ref(recipient);
                            self.grant_permanent_triggers(&item, object, &[ability], timestamp);
                        }
                    }
                }
                Instruction::GrantPermanentSelfAbility(kind) => {
                    self.grant_permanent_self_ability(&item, kind)
                }
                Instruction::GrantCastCreatureKeywords(keywords) => {
                    self.grant_cast_creature_keywords(&item, keywords);
                }
                Instruction::GrantCastSpellHaste | Instruction::GrantCastSpellKeywords(_) => {
                    let keywords = match instruction {
                        Instruction::GrantCastSpellKeywords(keywords) => keywords,
                        _ => Keywords::HASTE,
                    };
                    if let Some(spell) = self.live_cast_spell(&item) {
                        self.grant_stack_keywords(spell, keywords);
                    }
                }
                Instruction::GrantCastSpellTrigger(ability) => {
                    self.grant_cast_spell_trigger(&item, ability);
                }
                Instruction::RegisterEarthbendReturn => self.register_earthbend_return(&item),
                Instruction::AnimateEarthbendTargets => self.animate_earthbend_targets(&item),
                Instruction::GrantWarpedTargetsKeywords(keywords) => {
                    let ids: Vec<_> = self
                        .keyword_subjects(&item, Subject::Targets)
                        .into_iter()
                        .filter(|&id| self.state.objects[id as usize].cast_for_warp)
                        .collect();
                    self.grant_keyword_effects(
                        &ids,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        keywords,
                    );
                }
                Instruction::GrantChosenColorHexproof(subject) => {
                    let color = self
                        .resolution_chosen_color()
                        .expect("hexproof color chosen");
                    let ids = self.keyword_subjects(&item, subject);
                    let source = item.source.expect("hexproof grant source").object;
                    self.grant_keyword_effects(&ids, source, Keywords::hexproof_from_color(color));
                }
                Instruction::CannotBeBlockedByChosenColor(subject) => {
                    let color = self
                        .resolution_chosen_color()
                        .expect("blocker color chosen");
                    let ids = self.keyword_subjects(&item, subject);
                    self.restrict_blocker_colors(&ids, color);
                }
                Instruction::CannotBeBlockedBySubtype { subject, subtype } => {
                    self.restrict_blocker_subtype(&item, subject, subtype);
                }
                Instruction::GrantToxic {
                    subject,
                    amount,
                    duration,
                } => {
                    let mut ids = self.keyword_subjects(&item, subject);
                    ids.retain(|&id| self.on_battlefield(id));
                    let source = item
                        .source
                        .expect("instruction requires an object source")
                        .object;
                    self.grant_toxic(&ids, source, amount, duration);
                }
                Instruction::GrantToxicToOtherControlledToxicCreatures { amount, duration } => {
                    self.grant_toxic_to_other_controlled_toxic_creatures(&item, amount, duration);
                }
                Instruction::IfTargetHasToxic { skip } => {
                    let query = self.characteristic_query();
                    if !item.targets.iter().any(|&bound| {
                        self.same_target_object(bound)
                            && matches!(bound.target, Target::Card(id) if query.toxic_value(id) != 0)
                    }) {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::GrantKeywords { subject, keywords } => {
                    let ids = self.keyword_subjects(&item, subject);
                    self.grant_keyword_effects(
                        &ids,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        keywords,
                    );
                }
                Instruction::GrantKeywordsForIncarnation { subject, keywords } => {
                    let mut ids = self.keyword_subjects(&item, subject);
                    ids.retain(|&id| self.on_battlefield(id));
                    self.grant_keyword_effects_for_incarnation(
                        &ids,
                        item.source.expect("keyword grant has a source").object,
                        keywords,
                    );
                }
                Instruction::GrantKeywordsUntilNextTurn { subject, keywords } => {
                    let ids = self.keyword_subjects(&item, subject);
                    self.grant_keywords_until_next_turn(
                        &ids,
                        item.source
                            .expect("instruction requires an object source")
                            .object,
                        item.controller,
                        keywords,
                    );
                }
                Instruction::RemoveKeywordsForIncarnation { subject, keywords } => {
                    let recipients = self.keyword_subjects(&item, subject);
                    let source = item.source.expect("keyword removal has a source").object;
                    self.remove_keywords_with_expiration(
                        recipients,
                        keywords,
                        KeywordEffectOrigin::ResolutionRemoval { source },
                        None,
                    );
                }
                Instruction::RemoveKeywords { subject, keywords }
                | Instruction::RemoveKeywordsUntilNextTurn { subject, keywords } => {
                    let recipients = self.keyword_subjects(&item, subject);
                    let next_turn =
                        matches!(instruction, Instruction::RemoveKeywordsUntilNextTurn { .. })
                            .then_some(item.controller);
                    self.remove_group_keywords(
                        item.source.expect("keyword removal has a source").object,
                        recipients,
                        keywords,
                        next_turn,
                    );
                }
                Instruction::GrantControlledCreaturesWithoutSubtypeUntilNextTurn {
                    subtype,
                    keywords,
                } => {
                    let query = self.characteristic_query();
                    let recipients = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && query.kinds(id) & 1 != 0
                                && !query.subtypes(id).has(object.card, subtype))
                            .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    self.grant_keywords_until_next_turn(
                        &recipients,
                        item.source.expect("keyword grant has a source").object,
                        item.controller,
                        keywords,
                    );
                }
                Instruction::GrantControlledTokenKeywordsUntilNextTurn(keywords) => {
                    let ids = self
                        .controlled_token_ids(item.controller)
                        .collect::<Vec<_>>();
                    self.grant_keywords_until_next_turn(
                        &ids,
                        item.source.expect("keyword grant has a source").object,
                        item.controller,
                        keywords,
                    );
                }
                Instruction::GrantPermanentGroupKeywords { filters, keywords }
                | Instruction::GrantOtherPermanentGroupKeywords { filters, keywords } => {
                    self.grant_permanent_group_keywords(
                        &item,
                        filters,
                        keywords,
                        matches!(
                            instruction,
                            Instruction::GrantOtherPermanentGroupKeywords { .. }
                        ),
                    );
                }
                Instruction::GrantCreatures { filter, keywords }
                | Instruction::GrantCreatureKeywordAbilities { filter, keywords }
                | Instruction::GrantCreaturesWithPowerAtLeast {
                    filter, keywords, ..
                }
                | Instruction::GrantCreaturesWithPowerAtMost {
                    filter, keywords, ..
                } => {
                    let affected: Vec<_> = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                id,
                            ) && match instruction {
                                Instruction::GrantCreaturesWithPowerAtLeast { minimum, .. } => {
                                    self.stats(id).power >= i128::from(minimum)
                                }
                                Instruction::GrantCreaturesWithPowerAtMost { maximum, .. } => {
                                    self.stats(id).power <= i128::from(maximum)
                                }
                                _ => true,
                            }
                        })
                        .collect();
                    let source = item
                        .source
                        .expect("instruction requires an object source")
                        .object;
                    if matches!(
                        instruction,
                        Instruction::GrantCreatureKeywordAbilities { .. }
                    ) {
                        self.grant_keyword_abilities(&affected, source, keywords);
                    } else {
                        self.grant_keyword_effects(&affected, source, keywords);
                    }
                }
                Instruction::GrantColoredCreatures {
                    filter,
                    color,
                    keywords,
                } => {
                    let recipients = self.colored_creature_group(&item, filter, color);
                    let source = item.source.expect("keyword grant has a source").object;
                    self.grant_keyword_effects(&recipients, source, keywords);
                }
                Instruction::GrantRememberedCreatures(keywords)
                | Instruction::GrantRememberedCreaturesUntilNextTurn(keywords) => {
                    let objects = self
                        .state
                        .resolving
                        .as_mut()
                        .unwrap()
                        .remembered_objects
                        .take();
                    let affected: Vec<_> = objects
                        .into_iter()
                        .flatten()
                        .filter(|object| {
                            self.on_battlefield(object.card)
                                && self.object_ref(object.card) == *object
                        })
                        .map(|object| object.card)
                        .collect();
                    let source = item
                        .source
                        .expect("instruction requires an object source")
                        .object;
                    if matches!(instruction, Instruction::GrantRememberedCreatures(_)) {
                        self.grant_keyword_effects(&affected, source, keywords);
                    } else {
                        self.grant_keywords_until_next_turn(
                            &affected,
                            source,
                            item.controller,
                            keywords,
                        );
                    }
                }
                Instruction::SnapshotDoubleCreatures(filter) => {
                    // Snapshot every operand before changing any derived characteristic.
                    let affected: Vec<_> = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                id,
                            )
                        })
                        .map(|id| (id, self.stats(id)))
                        .collect();
                    for (id, delta) in affected {
                        self.state.objects[id as usize].growth += delta;
                    }
                }
                Instruction::BoostControlledPermanents {
                    filter,
                    stats,
                    keywords,
                } => {
                    self.boost_controlled_permanents(&item, filter, stats, keywords);
                }
                Instruction::GrowPermanentGroup {
                    filters,
                    power,
                    toughness,
                } => {
                    self.grow_permanent_group(
                        &item,
                        filters,
                        None,
                        Keywords::NONE,
                        power,
                        toughness,
                    );
                }
                Instruction::GrowColoredPermanentGroup {
                    filters,
                    colors,
                    power,
                    toughness,
                } => {
                    self.grow_permanent_group(
                        &item,
                        filters,
                        Some(colors),
                        Keywords::NONE,
                        power,
                        toughness,
                    );
                }
                Instruction::GrowKeywordPermanentGroup {
                    filters,
                    keywords,
                    power,
                    toughness,
                } => {
                    self.grow_permanent_group(&item, filters, None, keywords, power, toughness);
                }
                Instruction::GrowPermanentGroupScaled {
                    filters,
                    exclude_source,
                    amount,
                } => {
                    self.grow_permanent_group_scaled(&item, filters, exclude_source, amount);
                }
                Instruction::GrowFilteredScaled {
                    filter,
                    amount,
                    power,
                    toughness,
                } => {
                    self.grow_filtered_scaled(&item, filter, amount, power, toughness);
                }
                Instruction::GrowCreaturesScaled {
                    filter,
                    excluding_subtype,
                    amount,
                    power,
                    toughness,
                } => {
                    let amount = i128::try_from(self.item_amount(amount, &item))
                        .capacity("growth amount representation exhausted");
                    let delta = Stats {
                        power: i128::from(power)
                            .checked_mul(amount)
                            .capacity("power representation exhausted"),
                        toughness: i128::from(toughness)
                            .checked_mul(amount)
                            .capacity("toughness representation exhausted"),
                    };
                    let affected: Vec<_> = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                id,
                            ) && excluding_subtype
                                .is_none_or(|subtype| !self.has_subtype(id, subtype))
                        })
                        .collect();
                    for id in affected {
                        self.state.objects[id as usize].growth += delta;
                    }
                }
                Instruction::GrantChosenCreatureTypeKeywords { other, keywords } => {
                    self.grant_chosen_creature_type_keywords(&item, other, keywords)
                }
                Instruction::ModifyPlayerCreatures {
                    players,
                    power,
                    toughness,
                    keywords,
                } => {
                    let recipients = self.player_creature_recipients(players, &item);
                    for &id in &recipients {
                        self.state.objects[id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                    }
                    if let Some(source) = item.source {
                        self.grant_keyword_effects(&recipients, source.object, keywords);
                    }
                }
                Instruction::ModifyPlayerCreaturesScaled {
                    players,
                    value,
                    power_per_count,
                    toughness_per_count,
                    create_if_at_least,
                } => {
                    let source = item.source.expect("scaled creature change needs a source");
                    let count = self
                        .stat_value(value, source.object, item.controller)
                        .max(0);
                    let delta = Stats {
                        power: count
                            .checked_mul(i128::from(power_per_count))
                            .capacity("power representation exhausted"),
                        toughness: count
                            .checked_mul(i128::from(toughness_per_count))
                            .capacity("toughness representation exhausted"),
                    };
                    let recipients = self.player_creature_recipients(players, &item);
                    for id in recipients {
                        self.state.objects[id as usize].growth += delta;
                    }
                    if let Some((minimum, token, amount)) = create_if_at_least
                        && count >= i128::from(minimum)
                    {
                        self.create_tokens(item.controller, token, u128::from(amount), false);
                    }
                }
                Instruction::RemoveAbilitiesAndSetCreatureBaseUntilNextTurn {
                    power,
                    toughness,
                } => {
                    self.suppress_targets_and_set_creature_base_until_next_turn(
                        &item, power, toughness,
                    );
                }
                Instruction::RemoveAbilities { duration, .. }
                | Instruction::RemovePlayerCreatureAbilities { duration, .. } => {
                    if let Some(source) = item.source {
                        let recipients = match instruction {
                            Instruction::RemoveAbilities { subject, .. } => {
                                self.keyword_subjects(&item, subject)
                            }
                            Instruction::RemovePlayerCreatureAbilities { players, .. } => {
                                self.player_creature_recipients(players, &item)
                            }
                            _ => unreachable!("ability removal recipients"),
                        };
                        let recipients: Vec<_> = recipients
                            .into_iter()
                            .filter(|&id| self.on_battlefield(id))
                            .map(|id| self.object_ref(id))
                            .collect();
                        self.remove_abilities_exact(
                            &recipients,
                            source.object,
                            item.controller,
                            duration,
                        );
                    }
                }
                Instruction::SetPlayerCreatureCharacteristics {
                    players,
                    additional_types,
                    power,
                    toughness,
                    remove_abilities,
                } => self.set_player_creature_characteristics(
                    &item,
                    players,
                    additional_types,
                    power,
                    toughness,
                    remove_abilities,
                ),
                Instruction::DoublePlayerCreatureStats(players) => {
                    let recipients = self.player_creature_recipients(players, &item);
                    let query = self.characteristic_query();
                    let frozen: Vec<_> = recipients
                        .into_iter()
                        .map(|id| (id, query.stats(id)))
                        .collect();
                    for (id, stats) in frozen {
                        self.state.objects[id as usize].growth += stats;
                    }
                }
                Instruction::GrowPlayerCreatures {
                    players,
                    power,
                    toughness,
                } => {
                    let recipients = self.player_creature_recipients(players, &item);
                    for id in recipients {
                        self.state.objects[id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                    }
                }
                Instruction::ResolveEnlistBonus => self.resolve_enlist_bonus(&item),
                Instruction::GrowCreatures {
                    filter,
                    power,
                    toughness,
                } => {
                    // Lock the affected set at resolution; future entrants get no bonus.
                    let affected: Vec<_> = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                id,
                            )
                        })
                        .collect();
                    for id in affected {
                        self.state.objects[id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                    }
                }
                Instruction::GrowCreaturesExceptChosenType { power, toughness } => {
                    let chosen = self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .chosen_creature_type
                        .expect("preceding creature-type choice");
                    let query = self.characteristic_query();
                    let affected: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .map(|(id, _)| id as CardId)
                        .filter(|&id| {
                            self.on_battlefield(id)
                                && query.kinds(id) & 1 != 0
                                && !query.subtypes(id).has(query.definition(id), chosen.name())
                        })
                        .collect();
                    for id in affected {
                        self.state.objects[id as usize].growth += Stats {
                            power: i128::from(power),
                            toughness: i128::from(toughness),
                        };
                    }
                }
                Instruction::PutDiscardCounters(kind) => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .id,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                    {
                        self.effect_counter(
                            item.source
                                .expect("instruction requires an object source")
                                .id,
                            kind,
                            item.discard_event.expect("discard event").amount.into(),
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::PutFilteredCounters {
                    filter,
                    kind,
                    amount,
                } => {
                    let affected = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            Self::count_object_matches(
                                filter,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                item.controller,
                                *id as CardId,
                                object,
                                &|id| self.granted_subtypes(id),
                                &|id, object| self.object_kinds(id, object),
                            )
                        })
                        .map(|(id, _)| {
                            (
                                self.object_ref(id as CardId),
                                Counters::of(kind, u64::from(amount)),
                            )
                        })
                        .collect();
                    self.effect_counters(affected, replacements::ResumeMode::Program);
                }
                Instruction::PutCreatureCounters {
                    filter,
                    kind,
                    amount,
                }
                | Instruction::PutCreatureCountersAndRemember {
                    filter,
                    kind,
                    amount,
                } => {
                    let affected: Vec<_> = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            self.creature_matches(
                                filter,
                                item.controller,
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                id,
                            )
                        })
                        .map(|id| {
                            let mut c = Counters::default();
                            c.add(kind, u64::from(amount));
                            (self.object_ref(id), c)
                        })
                        .collect();
                    if matches!(
                        instruction,
                        Instruction::PutCreatureCountersAndRemember { .. }
                    ) {
                        self.state.resolving.as_mut().unwrap().remembered_objects = (!affected
                            .is_empty())
                        .then(|| affected.iter().map(|(object, _)| *object).collect());
                    }
                    self.effect_counters(affected, replacements::ResumeMode::Program);
                }
                Instruction::PutPowerExcessCounters { filter } => {
                    self.put_power_excess_counters(&item, filter);
                }
                Instruction::PutPermanentGroupCounters {
                    filters,
                    kind,
                    amount,
                }
                | Instruction::PutOtherPermanentGroupCounters {
                    filters,
                    kind,
                    amount,
                }
                | Instruction::PutGroupCountersOnControllerEntrants {
                    filters,
                    kind,
                    amount,
                } => {
                    let excluded = match instruction {
                        Instruction::PutOtherPermanentGroupCounters { .. } => {
                            item.source.map(|s| s.object)
                        }
                        _ => None,
                    };
                    let controller_at_entry = matches!(
                        instruction,
                        Instruction::PutGroupCountersOnControllerEntrants { .. }
                    );
                    let changes = self
                        .battlefield_group(&item, filters)
                        .into_iter()
                        .filter(|&id| {
                            let object = self.object_ref(id);
                            Some(object) != excluded
                                && (!controller_at_entry
                                    || self.entry_controller_this_turn(object)
                                        == Some(item.controller))
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::RemovePermanentGroupCounters {
                    filters,
                    kind,
                    amount,
                } => {
                    for id in self.battlefield_group(&item, filters) {
                        let removed = u64::from(amount).min(self.counter_count(id, kind));
                        self.pay_counters(id, &Counters::of(kind, removed));
                    }
                }
                Instruction::PutControlledPermanentCounterBatch(clauses) => {
                    self.put_controlled_permanent_counter_batch(item.controller, clauses);
                }
                Instruction::PutCreatureGroupCounters {
                    filters,
                    kind,
                    amount,
                } => {
                    let source = item.source.expect("creature group source").object;
                    let query = self.characteristic_query();
                    let changes = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            filters.iter().any(|&filter| {
                                query.creature_matches(filter, item.controller, source, id)
                            })
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCountersOnCreaturesThatAttackedThisTurn { kind, amount } => {
                    let changes = self
                        .creatures_that_attacked_this_turn()
                        .map(|object| (object, Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::ChangeControlledPermanentGroupCounters { filters, effect }
                | Instruction::ChangeNewlyEnteredPermanentGroupCounters { filters, effect } => {
                    self.change_controlled_permanent_group_counters(
                        item.controller,
                        filters,
                        effect,
                        matches!(
                            instruction,
                            Instruction::ChangeNewlyEnteredPermanentGroupCounters { .. }
                        ),
                    );
                }
                Instruction::DoubleCounterKind { subject, kind } => {
                    let changes = self
                        .keyword_subjects(&item, subject)
                        .into_iter()
                        .map(|id| {
                            let mut counters = Counters::default();
                            counters.add(kind, self.counter_count(id, kind));
                            (self.object_ref(id), counters)
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::ReturnLinkedGhosts => {
                    let ids = self.linked_exile_for_item(&item);
                    let moves = ids
                        .into_iter()
                        .filter(|r| self.current_kinds(r.card) & 1 != 0)
                        .map(|r| {
                            let mut movement = self.entry_move(r.card, Zone::Battlefield, false);
                            movement.controller = item.controller;
                            movement.effect_counter = Some((CounterKind::Flying, 1));
                            movement.ghost_vacuum_after = Some(
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                            );
                            movement
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ExileGraveTargetsLinked => {
                    self.exile_grave_targets_linked(&item, None);
                }
                Instruction::ExileGraveTargetsLinkedGrant { creature_reflexive } => {
                    self.exile_grave_targets_linked(&item, Some(creature_reflexive));
                }
                Instruction::ExileGraveTargets => {
                    let ids: Vec<_> = item
                        .targets
                        .iter()
                        .filter(|b| self.same_target_object(**b))
                        .filter_map(|b| match b.target {
                            Target::Card(id)
                                if self.state.objects[id as usize].zone == Zone::Graveyard =>
                            {
                                Some(id)
                            }
                            _ => None,
                        })
                        .collect();
                    let creatures: Vec<_> = ids
                        .iter()
                        .copied()
                        .filter(|&id| {
                            self.state.objects[id as usize].card.is_creature()
                                && !self.state.objects[id as usize].is_token()
                        })
                        .collect();
                    let events = self.move_objects_raw(&ids, Zone::Exile);
                    let count = events
                        .iter()
                        .filter(|e| {
                            e.moved
                                && e.destination == Zone::Exile
                                && creatures.contains(&e.before.id)
                        })
                        .count();
                    self.state.resolving.as_mut().unwrap().moved_count = Some(count as u64);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::IfExiledCreature { skip } => {
                    if self
                        .state
                        .resolving
                        .as_ref()
                        .unwrap()
                        .moved_count
                        .unwrap_or(0)
                        == 0
                    {
                        self.state.resolving.as_mut().unwrap().pc += skip;
                    }
                }
                Instruction::GainMissingTargetKeywordCounters => {
                    if self.on_battlefield(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) && self.object_ref(
                        item.source
                            .expect("instruction requires an object source")
                            .object
                            .card,
                    ) == item
                        .source
                        .expect("instruction requires an object source")
                        .object
                        && let Some(target) = item.targets.iter().find_map(|bound| {
                            if self.same_target_object(*bound)
                                && let Target::Card(id) = bound.target
                                && self.on_battlefield(id)
                                && self.is_creature(id)
                            {
                                Some(id)
                            } else {
                                None
                            }
                        })
                    {
                        let donor = self.keywords(target);
                        let existing = self.keywords(
                            item.source
                                .expect("instruction requires an object source")
                                .object
                                .card,
                        );
                        let mut counters = Counters::default();
                        for kind in CounterKind::KEYWORDS {
                            let keyword = kind.keyword().unwrap();
                            if donor.contains(keyword) && !existing.contains(keyword) {
                                counters = counters.with(kind, 1);
                            }
                        }
                        self.effect_counters(
                            vec![(
                                item.source
                                    .expect("instruction requires an object source")
                                    .object,
                                counters,
                            )],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::PutCountersOnConvokers(kind) => {
                    let changes = item
                        .convokers()
                        .into_iter()
                        .flat_map(|objects| objects.iter().copied())
                        .map(|object| {
                            let mut counters = Counters::default();
                            counters.add(kind, 1);
                            (object, counters)
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::AddOneOfEachCounterKind => {
                    let mut changes = Vec::new();
                    let mut player_counters = [[0; 5]; 2];
                    for bound in &item.targets {
                        if !self.same_target_object(*bound) {
                            continue;
                        }
                        match bound.target {
                            Target::Player(player) => {
                                for kind in crate::cards::PlayerCounterKind::ALL {
                                    if self.state.players[player.index()].player_counter(kind) > 0 {
                                        player_counters[player.index()][kind.index()] = 1;
                                    }
                                }
                            }
                            Target::Card(id) if self.on_battlefield(id) => {
                                let mut add = Counters::default();
                                for kind in CounterKind::ALL {
                                    if self.counter_count(id, kind) > 0 {
                                        add = add.with(kind, 1);
                                    }
                                }
                                changes.push((self.object_ref(id), add));
                            }
                            _ => {}
                        }
                    }
                    self.effect_counters_with_players(
                        changes,
                        player_counters,
                        item.controller,
                        replacements::ResumeMode::Program,
                    );
                }
                Instruction::DoubleCounters => {
                    // Doubling puts the existing quantity of each kind on the object.
                    // Replacement effects modify that added quantity, not the old total.
                    let changes = item
                        .targets
                        .iter()
                        .filter_map(|b| {
                            if !self.same_target_object(*b) {
                                return None;
                            }
                            let Target::Card(id) = b.target else {
                                return None;
                            };
                            Some((self.object_ref(id), self.counter_amounts(id).to_owned()))
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::RemoveCounter { subject, kind }
                | Instruction::RemoveCountersOfKind { subject, kind, .. }
                | Instruction::RemoveCountersOfKindScaled { subject, kind, .. } => {
                    let requested = match instruction {
                        Instruction::RemoveCountersOfKind { amount, .. } => u64::from(amount),
                        Instruction::RemoveCountersOfKindScaled { amount, .. } => {
                            u64::try_from(self.item_amount(amount, &item)).unwrap_or(u64::MAX)
                        }
                        _ => 1,
                    };
                    for id in self.keyword_subjects(&item, subject) {
                        if self.on_battlefield(id) {
                            let removed = requested.min(self.counter_count(id, kind));
                            self.pay_counters(id, &Counters::of(kind, removed));
                        }
                    }
                }
                Instruction::RemoveAllCountersFrom(subject) => {
                    let ids = if subject == Subject::Attached {
                        self.attached_permanent(&item).into_iter().collect()
                    } else {
                        self.keyword_subjects(&item, subject)
                    };
                    for id in ids {
                        self.remove_all_counters(id);
                    }
                }
                Instruction::Proliferate(amount) => {
                    let count = self.item_amount(amount, &item);
                    self.start_proliferate(item.controller, count);
                }
                Instruction::RemoveAllCounters => {
                    for bound in &item.targets {
                        if self.same_target_object(*bound)
                            && let Target::Card(id) = bound.target
                        {
                            self.remove_all_counters(id);
                        }
                    }
                }
                Instruction::PutCountersOnEnteredCreatures {
                    players,
                    kind,
                    amount,
                } => {
                    let changes = self
                        .player_creature_recipients(players, &item)
                        .into_iter()
                        .map(|id| self.object_ref(id))
                        .filter(|&object| self.entered_this_turn(object))
                        .map(|object| (object, Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCountersOnTappedControlledCreatures { kind, amount } => {
                    let changes = (0..self.state.objects.len())
                        .map(|id| id as CardId)
                        .filter(|&id| {
                            let object = &self.state.objects[id as usize];
                            object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && object.tapped
                                && self.current_kinds(id) & 1 != 0
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCountersOnTargetGroup {
                    group,
                    kind,
                    amount,
                } => {
                    let changes = item
                        .targets
                        .iter()
                        .filter_map(|bound| {
                            if bound.group != group || !self.same_target_object(*bound) {
                                return None;
                            }
                            let Target::Card(id) = bound.target else {
                                return None;
                            };
                            self.on_battlefield(id).then(|| {
                                (self.object_ref(id), Counters::of(kind, u64::from(amount)))
                            })
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCountersOnTargetsByController {
                    relation,
                    kind,
                    amount,
                } => {
                    let changes = self
                        .keyword_subjects(&item, Subject::Targets)
                        .into_iter()
                        .filter(|&id| {
                            self.on_battlefield(id)
                                && match relation {
                                    CastRelation::You => {
                                        self.state.objects[id as usize].controller
                                            == item.controller
                                    }
                                    CastRelation::Opponent => {
                                        self.state.objects[id as usize].controller
                                            != item.controller
                                    }
                                    CastRelation::Any => true,
                                }
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutCountersOnTargetKinds {
                    kinds,
                    kind,
                    amount,
                }
                | Instruction::PutCountersOnTargetAllKinds {
                    kinds,
                    kind,
                    amount,
                } => {
                    let changes = item
                        .targets
                        .iter()
                        .filter_map(|bound| {
                            let Target::Card(id) = bound.target else {
                                return None;
                            };
                            (self.same_target_object(*bound)
                                && self.on_battlefield(id)
                                && if matches!(
                                    instruction,
                                    Instruction::PutCountersOnTargetAllKinds { .. }
                                ) {
                                    self.current_kinds(id) & kinds == kinds
                                } else {
                                    self.current_kinds(id) & kinds != 0
                                })
                            .then(|| (self.object_ref(id), Counters::of(kind, u64::from(amount))))
                        })
                        .collect();
                    self.effect_counters(changes, replacements::ResumeMode::Program);
                }
                Instruction::PutXCountersOnAttachedPermanent(kind) => {
                    if let Some(host) = self.attached_permanent(&item) {
                        let counters = Counters::of(kind, u64::from(item.x.unwrap_or(0)));
                        self.effect_counters(
                            vec![(self.object_ref(host), counters)],
                            replacements::ResumeMode::Program,
                        );
                    }
                }
                Instruction::PutCounterOnAttackersWithCounter(kind) => {
                    let placements = self
                        .state
                        .attackers
                        .iter()
                        .map(|attack| attack.card)
                        .filter(|&id| {
                            self.on_battlefield(id)
                                && self.is_creature(id)
                                && self.counter_count(id, kind) > 0
                        })
                        .map(|id| (self.object_ref(id), Counters::of(kind, 1)))
                        .collect();
                    self.effect_counters(placements, replacements::ResumeMode::Program);
                }
                Instruction::PutCounters { .. }
                | Instruction::PutCountersThenScheduleEndStep { .. }
                | Instruction::PutCountersScaled { .. }
                | Instruction::PutCountersMixed { .. } => {
                    let (subject, counters) = match instruction {
                        Instruction::PutCounters {
                            subject,
                            kind,
                            amount,
                        }
                        | Instruction::PutCountersThenScheduleEndStep {
                            subject,
                            kind,
                            amount,
                            ..
                        } => (subject, Counters::of(kind, u64::from(amount))),
                        Instruction::PutCountersScaled {
                            subject,
                            kind,
                            amount,
                        } => (
                            subject,
                            Counters::of(
                                kind,
                                u64::try_from(self.item_amount(amount, &item))
                                    .capacity("counter amount exhausted"),
                            ),
                        ),
                        Instruction::PutCountersMixed { subject, amounts } => {
                            let mut counters = Counters::default();
                            for &(kind, amount) in amounts {
                                counters.add(kind, u64::from(amount));
                            }
                            (subject, counters)
                        }
                        _ => unreachable!(),
                    };
                    let ids: Vec<_> = match subject {
                        Subject::Entering => self.entering_subject(&item).into_iter().collect(),
                        Subject::Attached => self.attached_subject(&item).into_iter().collect(),
                        Subject::Source => {
                            if self.on_battlefield(
                                item.source
                                    .expect("instruction requires an object source")
                                    .id,
                            ) && self.object_ref(
                                item.source
                                    .expect("instruction requires an object source")
                                    .id,
                            ) == item
                                .source
                                .expect("instruction requires an object source")
                                .object
                            {
                                vec![
                                    item.source
                                        .expect("instruction requires an object source")
                                        .id,
                                ]
                            } else {
                                Vec::new()
                            }
                        }
                        Subject::Targets => item
                            .targets
                            .iter()
                            .filter_map(|b| {
                                if self.same_target_object(*b) {
                                    if let Target::Card(id) = b.target {
                                        Some(id)
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            })
                            .collect(),
                    };
                    let changes = ids
                        .into_iter()
                        .map(|id| (self.object_ref(id), counters.clone()))
                        .collect();
                    if let Instruction::PutCountersThenScheduleEndStep { kind, ability, .. } =
                        instruction
                    {
                        self.effect_counters_with_delayed_step(&item, changes, kind, ability);
                    } else {
                        self.effect_counters(changes, replacements::ResumeMode::Program);
                    }
                }
                Instruction::GainControlAndPreventCombatWhileSourceControlled => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::ControlAndCombatLockWhileControlled,
                    );
                }
                Instruction::PreventEntryResultAttackAndBlockWhileSourceControlled => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::CombatLockWhileSourceControlled,
                    );
                }
                Instruction::PreventTargetActivationsUntilNextTurn => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::PreventActivationsUntilNextTurn,
                    );
                }
                Instruction::PreventTargetActivationsUntilCleanup => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::PreventActivationsUntilCleanup,
                    );
                }
                Instruction::PreventTargetAttackAndBlockUntilNextTurn => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::CombatLockUntilNextTurn,
                    );
                }
                Instruction::PreventTargetAttackUntilNextTurn => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::AttackLockUntilNextTurn,
                    );
                }
                Instruction::PreventDamagedCreaturesBlockingThisTurn => {
                    self.prevent_damaged_creatures_blocking(&item)
                }
                Instruction::PreventTargetsBlockingThisTurn => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::BlockLockUntilCleanup,
                    );
                }
                Instruction::OwnersGainControlOfOwnedPermanents => {
                    let recipients: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(i, object)| {
                            let id = i as CardId;
                            self.on_battlefield(id)
                                .then(|| (self.object_ref(id), object.owner))
                        })
                        .collect();
                    self.record_fixed_control_batch(recipients);
                }
                Instruction::GrantKeywordsWhileSourceControlled(keywords) => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::GrantKeywordsWhileSourceControlled(keywords),
                    );
                }
                Instruction::GainControlTargetsWhileSourceControlled => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::ControlWhileSourceControlled,
                    );
                }
                Instruction::GainControlTargetsUntilSourceLeaves => {
                    self.resolve_source_linked_effect(&item, SourceLinkedEffectKind::Control);
                }
                Instruction::GainControlWhileEventAuraAttached => {
                    self.gain_control_while_event_aura_attached(&item);
                }
                Instruction::RemoveTargetAbilitiesUntilEndOfTurn => {
                    self.remove_target_abilities_until_end_of_turn(&item);
                }
                Instruction::BlankTargetLandWhileBlighted => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::BlankLandWhileBlighted,
                    );
                }
                Instruction::RemoveTargetAbilitiesUntilSourceLeaves => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::RemoveAbilities,
                    );
                }
                Instruction::MakeTargetsTreasureWhileSourceRemains => {
                    self.resolve_source_linked_effect(&item, SourceLinkedEffectKind::Treasure);
                }
                Instruction::MakeTargetsTreasure => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::TreasureForIncarnation,
                    );
                }
                Instruction::GrantTargetHexproofUntilSourceLeaves => {
                    self.resolve_source_linked_effect(&item, SourceLinkedEffectKind::GrantHexproof);
                }
                Instruction::PreventTargetDamageUntilSourceLeaves => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::PreventDamageBy,
                    );
                }
                Instruction::PreventTargetUntapWhileSourceControlled => {
                    self.resolve_source_linked_effect(&item, SourceLinkedEffectKind::PreventUntap);
                }
                Instruction::PreventNextControllerUntap(subject) => {
                    self.prevent_next_controller_untap(&item, subject);
                }
                Instruction::PreventKindsUntapInTargetPlayersNextStep(kinds) => {
                    self.prevent_kinds_untap_in_target_players_next_step(&item, kinds);
                }
                Instruction::DoubleTargetTriggersWhileSourceTapped => {
                    self.resolve_source_linked_effect(
                        &item,
                        SourceLinkedEffectKind::DoubleRecipientTriggersWhileSourceTapped,
                    );
                }
                Instruction::UntapOwnAndTapOtherTargets => {
                    let mut own = Vec::new();
                    let mut other = Vec::new();
                    for bound in &item.targets {
                        if let Target::Card(id) = bound.target
                            && self.same_target_object(*bound)
                            && self.on_battlefield(id)
                        {
                            let group =
                                if self.state.objects[id as usize].controller == item.controller {
                                    &mut own
                                } else {
                                    &mut other
                                };
                            if !group.contains(&id) {
                                group.push(id);
                            }
                        }
                    }
                    self.untap_objects(&own, untap_rules::UntapCause::Effect);
                    self.tap_objects_as(item.controller, &other);
                }
                Instruction::TapOrUntap => {
                    if let [bound] = item.targets.as_slice()
                        && self.same_target_object(*bound)
                        && let Target::Card(id) = bound.target
                    {
                        if self.state.objects[id as usize].tapped {
                            self.untap_objects(&[id], untap_rules::UntapCause::Effect);
                        } else {
                            self.tap_objects_as(item.controller, &[id]);
                        }
                    }
                }
                Instruction::Tap | Instruction::Untap => {
                    if instruction == Instruction::Untap {
                        let ids: Vec<_> = item
                            .targets
                            .iter()
                            .filter(|bound| self.same_target_object(**bound))
                            .filter_map(|bound| match bound.target {
                                Target::Card(id) => Some(id),
                                _ => None,
                            })
                            .collect();
                        self.untap_objects(&ids, untap_rules::UntapCause::Effect);
                    } else if let [bound] = item.targets.as_slice() {
                        if self.same_target_object(*bound)
                            && let Target::Card(id) = bound.target
                        {
                            self.tap_objects_as(item.controller, &[id]);
                        }
                    } else {
                        let ids: Vec<_> = item
                            .targets
                            .iter()
                            .filter_map(|bound| {
                                if self.same_target_object(*bound)
                                    && let Target::Card(id) = bound.target
                                {
                                    Some(id)
                                } else {
                                    None
                                }
                            })
                            .collect();
                        self.tap_objects_as(item.controller, &ids);
                    }
                }
                Instruction::CounterPermanentExileCast => self.counter_permanent_exile_cast(&item),
                Instruction::CounterAbilityAndRemoveSourceAbilities => {
                    self.counter_ability_and_remove_source_abilities(&item);
                }
                Instruction::RemoveAbilitiesThenDestroyCreaturesManaAtMost(amount) => {
                    self.remove_abilities_then_destroy_creatures_mana_at_most(&item, amount);
                }
                Instruction::Counter | Instruction::CounterExile => {
                    let exile = matches!(instruction, Instruction::CounterExile);
                    for bound in &item.targets {
                        if let Some(id) = self.bound_stack_item(bound).map(|s| s.id) {
                            self.counter_stack_item(id, exile);
                        }
                    }
                }
                Instruction::Suspect { subject } => {
                    self.set_suspected_subject(&item, subject, true)
                }
                Instruction::Unsuspect { subject } => {
                    self.set_suspected_subject(&item, subject, false)
                }
                Instruction::UnsuspectCreatures { filter } => {
                    self.unsuspect_creatures(&item, filter)
                }
                Instruction::ReturnGrantedSourceWithSuspect { tapped } => {
                    self.return_granted_source_suspected(&item, tapped)
                }
                Instruction::ReturnToBattlefieldSuspected => {
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|b| self.same_target_object(*b))
                        .filter_map(|b| match b.target {
                            Target::Card(id) => {
                                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                                movement.controller = item.controller;
                                movement.suspect_after = true;
                                Some(movement)
                            }
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnToBattlefieldWithRole { token } => {
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => {
                                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                                movement.controller = item.controller;
                                movement.role_after = Some((token, item.controller));
                                Some(movement)
                            }
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnGraveyardTargetsAnimated {
                    animation,
                    x_counters,
                } => {
                    self.return_graveyard_targets_animated(&item, animation, x_counters);
                }
                Instruction::ReturnGraveyardTargetsWithCreatureTypes(types)
                | Instruction::ReturnGraveyardTargetsWithCreatureTypesAndCounter {
                    types, ..
                } => {
                    let counter = match instruction {
                        Instruction::ReturnGraveyardTargetsWithCreatureTypesAndCounter {
                            counter,
                            ..
                        } => Some(counter),
                        _ => None,
                    };
                    let moves = item
                        .targets
                        .iter()
                        .filter(|&&bound| self.same_target_object(bound))
                        .filter_map(|bound| bound.object)
                        .filter(|object| {
                            self.state.objects[object.card as usize].zone == Zone::Graveyard
                        })
                        .map(|object| {
                            self.graveyard_return_adding_creature_types(
                                &item,
                                object.card,
                                types,
                                counter,
                            )
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnToBattlefieldWithCounters(amounts) => {
                    self.return_targets_with_counter_events(
                        &item,
                        amounts,
                        Zone::Graveyard,
                        false,
                        false,
                    );
                }
                Instruction::ReturnLinkedCreatureCardsWithKeywords(keywords) => {
                    self.return_linked_creature_cards_with_keywords(&item, keywords);
                }
                Instruction::ReturnExiledTargetTappedWithCounters(amounts) => {
                    self.return_targets_with_counter_events(
                        &item,
                        amounts,
                        Zone::Exile,
                        true,
                        false,
                    );
                }
                Instruction::ReturnToBattlefieldThenCounters(amounts) => {
                    self.return_targets_with_counter_events(
                        &item,
                        amounts,
                        Zone::Graveyard,
                        false,
                        true,
                    );
                }
                Instruction::ReturnToBattlefieldWithCounter(counter)
                | Instruction::ReturnToBattlefieldWithCounterIfKinds { kind: counter, .. } => {
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => {
                                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                                movement.controller = item.controller;
                                movement.effect_counter = Some((counter, 1));
                                if let Instruction::ReturnToBattlefieldWithCounterIfKinds {
                                    kinds,
                                    ..
                                } = instruction
                                {
                                    movement.effect_counter_kinds = kinds;
                                }
                                Some(movement)
                            }
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnToBattlefieldWithAttackTrigger(ability) => {
                    self.return_target_with_attack_trigger(&item, ability);
                }
                Instruction::ReturnTargetAttachmentToControlledCreature => {
                    if self.return_target_attachment(&item) {
                        return;
                    }
                }
                Instruction::ReturnToBattlefieldUnderControl => {
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => {
                                let mut movement = self.entry_move(id, Zone::Battlefield, false);
                                movement.controller = item.controller;
                                Some(movement)
                            }
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnToBattlefieldAttacking(players) => {
                    let defender = self
                        .program_players(players, &item)
                        .next()
                        .map(CombatDefender::Player);
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => {
                                let mut movement = self.entry_move(id, Zone::Battlefield, true);
                                movement.controller = item.controller;
                                movement.attacking = defender;
                                Some(movement)
                            }
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnSourceTappedAttacking
                | Instruction::ReturnSourceTappedAttackingWithCounter(_) => {
                    let counter = match instruction {
                        Instruction::ReturnSourceTappedAttackingWithCounter(kind) => Some(kind),
                        _ => None,
                    };
                    if let Some(source) = item.source {
                        self.return_graveyard_tapped_attacking(
                            source.object,
                            item.controller,
                            counter,
                        );
                    }
                }
                Instruction::ReturnTargetTappedAttacking => {
                    if let Some(id) = item.targets.iter().find_map(|&bound| {
                        if let Target::Card(id) = bound.target
                            && self.same_target_object(bound)
                            && self.state.objects[id as usize].zone == Zone::Graveyard
                        {
                            return Some(id);
                        }
                        None
                    }) {
                        self.return_graveyard_tapped_attacking(
                            self.object_ref(id),
                            item.controller,
                            None,
                        );
                    }
                }
                Instruction::ReturnToBattlefieldTapped => {
                    let moves = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| self.same_target_object(bound))
                        .filter_map(|bound| match bound.target {
                            Target::Card(id) => Some(self.entry_move(id, Zone::Battlefield, true)),
                            _ => None,
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnNonlandNontokenPermanents => {
                    let ids = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(index, object)| {
                            let id = index as CardId;
                            (object.zone == Zone::Battlefield
                                && !object.is_token()
                                && self.current_kinds(id) & 2 == 0)
                                .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    let events = self.move_objects_raw(&ids, Zone::Hand);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::ReturnToHandCounted => {
                    let mut ids = Vec::new();
                    for &bound in &item.targets {
                        if self.same_target_object(bound)
                            && let Target::Card(id) = bound.target
                            && !ids.contains(&id)
                        {
                            ids.push(id);
                        }
                    }
                    let events = self.move_objects_raw(&ids, Zone::Hand);
                    let count = events
                        .iter()
                        .filter(|event| event.moved && event.destination == Zone::Hand)
                        .count();
                    self.state.resolving.as_mut().unwrap().moved_count =
                        Some(count.try_into().capacity("returned object count exhausted"));
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::ReturnToHandOrSkip { skip } => {
                    self.return_targets_to_hand_or_skip(&item, skip);
                }
                Instruction::ReturnTargetsCreateNextUpkeep { token } => {
                    self.return_for_upkeep_tokens(&item, token)
                }
                Instruction::ResolveDelayedTokenCreation => {
                    if let StackKind::DelayedTokenCreation { token, amount } = item.kind {
                        self.create_tokens(item.controller, token, u128::from(amount), false);
                    }
                }
                Instruction::ReturnOtherGraveyardTargetsToBattlefield => {
                    self.return_other_graveyard_targets(&item);
                }
                Instruction::ReturnGraveyardTargetsToHandOrBattlefield {
                    maximum_mana_value,
                    bargain_only,
                } => {
                    if self.start_target_graveyard_return(&item, maximum_mana_value, bargain_only) {
                        return;
                    }
                }
                Instruction::ChooseControlledPermanentToHand(filter) => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ReturnToHand,
                        PlayerSet::Controller,
                        filter,
                        1,
                        None,
                    ) {
                        return;
                    }
                }
                Instruction::MayReturnCombatDamageContributor => {
                    if self.start_effect_choice(
                        &item,
                        EffectChoiceKind::ReturnCombatDamageContributor,
                        PlayerSet::Controller,
                        evidence::cost(0).filter,
                        1,
                        Some(0),
                    ) {
                        return;
                    }
                }
                Instruction::AllowSourceLoyaltyTwiceIfReturned => {
                    self.allow_source_loyalty_twice_if_returned(&item);
                }
                Instruction::AllowControlledPlaneswalkerLoyaltyTwiceThisTurn => {
                    self.allow_controlled_planeswalker_loyalty_twice(item.controller);
                }
                Instruction::ReturnCreaturesWithoutSubtype(_)
                | Instruction::ReturnCreaturesWithoutSubtypes(_)
                | Instruction::ReturnNonlandsWithoutSubtypes(_) => {
                    let nonlands =
                        matches!(instruction, Instruction::ReturnNonlandsWithoutSubtypes(_));
                    let subtypes = match &instruction {
                        Instruction::ReturnCreaturesWithoutSubtype(subtype) => {
                            std::slice::from_ref(subtype)
                        }
                        Instruction::ReturnCreaturesWithoutSubtypes(subtypes)
                        | Instruction::ReturnNonlandsWithoutSubtypes(subtypes) => *subtypes,
                        _ => unreachable!(),
                    };
                    let ids: Vec<_> = self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, object)| {
                            object.zone == Zone::Battlefield
                                && (if nonlands {
                                    self.current_kinds(*id as CardId) & 2 == 0
                                } else {
                                    self.is_creature(*id as CardId)
                                })
                                && !subtypes
                                    .iter()
                                    .any(|name| self.has_subtype(*id as CardId, name))
                        })
                        .map(|(id, _)| id as CardId)
                        .collect();
                    let events = self.move_objects_raw(&ids, Zone::Hand);
                    self.finish_zone_events(&events, &[]);
                }
                Instruction::ReturnToHandDrawForTokens
                | Instruction::ReturnToHandDrawForSubtype(_) => {
                    // Capture the legal target before changing its incarnation.
                    // The subtype condition is independent of a successful move.
                    let draws = item
                        .targets
                        .iter()
                        .filter(|&&bound| {
                            self.same_target_object(bound)
                                && match bound.target {
                                    Target::Card(id) => match instruction {
                                        Instruction::ReturnToHandDrawForTokens => {
                                            self.state.objects[id as usize].is_token()
                                        }
                                        Instruction::ReturnToHandDrawForSubtype(subtype) => {
                                            self.has_subtype(id, subtype)
                                        }
                                        _ => unreachable!(),
                                    },
                                    _ => false,
                                }
                        })
                        .count();
                    self.move_target_batch(&item.targets, Zone::Hand);
                    self.draw_many(item.controller, draws as u128);
                }
                Instruction::ReturnArtifactAsRobot => {
                    let source = item.source.expect("return spell has a source");
                    let moves = item
                        .targets
                        .iter()
                        .filter(|&&bound| self.same_target_object(bound))
                        .filter_map(|bound| bound.object)
                        .map(|object| {
                            let mut movement =
                                self.entry_move(object.card, Zone::Battlefield, false);
                            movement.controller = item.controller;
                            if !movement.before.is_creature() {
                                movement.return_modification =
                                    Some((ReturnKind::FlyingRobot, source.object));
                            }
                            movement
                        })
                        .collect();
                    self.stage_entries(moves, None);
                }
                Instruction::ReturnToBattlefieldAsSkeletonWithoutAbilities => {
                    self.return_targets_as_skeletons(&item);
                }
                Instruction::DestroyTargetsUnlessGreaterCreaturePower => {
                    self.destroy_targets_unless_greater_creature_power(&item);
                }
                Instruction::DestroyTargetsAtMostPower(maximum) => {
                    let targets: Vec<_> = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|&bound| {
                            let Target::Card(id) = bound.target else {
                                return false;
                            };
                            self.same_target_object(bound)
                                && self.on_battlefield(id)
                                && self.is_creature(id)
                                && self.stats(id).power <= i128::from(maximum)
                        })
                        .collect();
                    self.destroy_targets_outcome(&targets);
                }
                Instruction::DestroyCounted { kinds } => {
                    let (events, observers) =
                        self.destroy_objects_batch(Self::destruction_targets(&item.targets));
                    let count = events
                        .iter()
                        .filter(|e| {
                            e.moved && e.sacrificed_by.is_none() && e.before.kinds & kinds != 0
                        })
                        .count();
                    self.state.resolving.as_mut().unwrap().moved_count = Some(count as u64);
                    self.finish_zone_events(&events, &observers);
                }
                Instruction::DestroyThenRememberControlledOrToken => {
                    let events = self.destroy_targets_outcome(&item.targets);
                    let qualifies = events.iter().any(|event| {
                        event.moved
                            && (event.before.controller == item.controller
                                || event.before.is_token())
                    });
                    self.state.resolving.as_mut().unwrap().moved_count = Some(u64::from(qualifies));
                }
                Instruction::DestroyThenRememberIfControlled => {
                    let controlled = item.targets.iter().any(|&bound| {
                        self.same_target_object(bound)
                            && bound.object.is_some_and(|object| {
                                self.on_battlefield(object.card)
                                    && self.state.objects[object.card as usize].controller
                                        == item.controller
                            })
                    });
                    self.state.resolving.as_mut().unwrap().moved_count =
                        Some(u64::from(controlled));
                    self.destroy_targets_outcome(&item.targets);
                }
                Instruction::DestroyAllTargets => {
                    self.destroy_targets_outcome(&item.targets);
                }
                Instruction::DestroyTargetsRememberCopies { minimum_x } => {
                    self.destroy_targets_remember_copies(&item, minimum_x);
                }
                Instruction::CreateRememberedCopies => {
                    self.create_remembered_copies(&item, None);
                }
                Instruction::CreateRememberedCopiesThenCleanup { keywords, cleanup } => {
                    self.create_remembered_copies(&item, Some((keywords, cleanup)));
                }
                Instruction::ExileAllTargets
                | Instruction::ReturnAllTargetsToHand
                | Instruction::ReturnAllTargetsToBattlefield => {
                    // Independent target clauses may bind the same exact object (CR 115.3).
                    let mut seen = std::collections::BTreeSet::new();
                    let targets: Vec<_> = item
                        .targets
                        .iter()
                        .copied()
                        .filter(|target| target.object.is_some_and(|object| seen.insert(object)))
                        .collect();
                    let destination = match instruction {
                        Instruction::ReturnAllTargetsToHand => Zone::Hand,
                        Instruction::ReturnAllTargetsToBattlefield => Zone::Battlefield,
                        _ => Zone::Exile,
                    };
                    if destination == Zone::Battlefield
                        && let Some(frame) = self
                            .state
                            .resolving
                            .as_mut()
                            .unwrap()
                            .search_result
                            .as_mut()
                        && frame.capture_next_entry
                    {
                        // The entry transaction already captures the first origin.
                        // Register each additional selected origin before replacements.
                        frame.blink_companions.extend(
                            targets
                                .iter()
                                .skip(1)
                                .filter_map(|target| target.object.map(|object| (object, None))),
                        );
                    }
                    self.move_target_batch(&targets, destination);
                }
                Instruction::DestroySource => {
                    self.destroy_objects_outcome(item.source.map(|source| source.object));
                }
                Instruction::Exile
                | Instruction::Destroy
                | Instruction::ReturnToHand
                | Instruction::ReturnToBattlefield => {
                    let zone = if instruction == Instruction::Exile {
                        Zone::Exile
                    } else if instruction == Instruction::ReturnToHand {
                        Zone::Hand
                    } else if instruction == Instruction::ReturnToBattlefield {
                        Zone::Battlefield
                    } else {
                        Zone::Graveyard
                    };
                    if instruction == Instruction::Destroy {
                        self.destroy_targets_outcome(&item.targets);
                    } else {
                        self.move_target_batch(&item.targets, zone);
                    }
                }
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolution_chosen_color(&self) -> Option<crate::cards::ChoiceColor> {
        self.state.resolving.as_ref().and_then(|r| r.chosen_color)
    }
}
