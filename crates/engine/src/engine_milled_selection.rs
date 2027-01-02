//! Exact post-mill incarnations, public destinations and non-targeted choices.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MilledSelection {
    player: Player,
    owner: Player,
    spec: MilledSelectionSpec,
    minimum: u16,
    maximum: usize,
    selected: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl MilledSelection {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.selected.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct MilledSelectionView {
    pub player: Player,
    pub filter: MilledFilter,
    pub destination: MilledDestination,
    pub minimum: u16,
    pub maximum: usize,
    pub milled: Vec<ObjectRef>,
    pub selected: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn public_milled_object(&self, object: ObjectRef) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|card| {
                card.generation == object.generation
                    && matches!(
                        card.zone,
                        Zone::Battlefield
                            | Zone::Graveyard
                            | Zone::Exile
                            | Zone::Stack
                            | Zone::Command
                    )
                    && card.is_card()
                    && !(card.zone == Zone::Exile && self.exiled_face_down(object))
            })
    }
    /// The iterator supplies exact membership and stable mill order. Asking
    /// whether each card occurs in the batch again would make the menu quadratic.
    pub(super) fn recovery_candidates(
        &self,
        player: Player,
        filter: MilledFilter,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        legality_work::rows(&self.state.active_resolution().milled)
            .iter()
            .copied()
            .filter(move |&object| self.milled_matches(player, filter, object))
    }

    fn milled_matches(&self, player: Player, filter: MilledFilter, object: ObjectRef) -> bool {
        if !self.public_milled_object(object) {
            return false;
        }
        let card = &self.state.objects[object.card as usize];
        if card.owner != player && !matches!(filter, MilledFilter::CreatureOfParityAnyOwner(_)) {
            return false;
        }
        self.matches_recovery_filter(filter, object.card)
    }

    pub(super) fn matches_recovery_filter(&self, filter: MilledFilter, id: CardId) -> bool {
        let card = &self.state.objects[id as usize];
        let kinds = self.current_kinds(id);
        match filter {
            MilledFilter::Any => true,
            MilledFilter::CreatureOfParityAnyOwner(parity) => {
                kinds & 1 != 0 && parity.matches(self.object_mana_value(id))
            }
            MilledFilter::Permanent => kinds & crate::cards::PERMANENT_KINDS != 0,
            MilledFilter::Land => kinds & 2 != 0,
            MilledFilter::Kinds(mask) => kinds & mask != 0,
            MilledFilter::ExcludingKinds(mask) => kinds & mask == 0,
            MilledFilter::SubtypeOrKindsAtMost {
                subtype,
                kinds: mask,
                maximum,
            } => {
                self.has_subtype(id, subtype)
                    || kinds & mask != 0 && self.object_mana_value(id) <= maximum
            }
            MilledFilter::KindsOrSubtype {
                kinds: mask,
                subtype,
            } => kinds & mask != 0 || self.has_subtype(id, subtype),
            MilledFilter::KindsOrLegendary(mask) => {
                !self.exiled_face_down(self.object_ref(id))
                    && (kinds & mask != 0
                        || ability_world::CharacteristicWorld::legendary(self, id))
            }
            MilledFilter::Adventure => card.card.adventure_spell().is_some(),
            MilledFilter::CreatureWithNonmanaActivation => {
                use ability_world::CharacteristicWorld as _;
                kinds & 1 != 0
                    && (card.card.has_printed_activation(true)
                        || card
                            .card
                            .activations()
                            .iter()
                            .enumerate()
                            .any(|(index, ability)| {
                                ability.mana_production().is_none()
                                    && self.source_activation_template_available(id, index as u16)
                            }))
            }
        }
    }
    fn milled_selection(&self) -> Option<&MilledSelection> {
        self.state.resolving.as_ref()?.milled_selection.as_deref()
    }
    /// The cohort itself supplies membership. Index only earlier selections
    /// and preserve the original order of all remaining public cards.
    pub(super) fn milled_candidates(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        let frame = self.state.active_resolution();
        let choice = frame
            .milled_selection
            .as_deref()
            .or_rollback("milled selection");
        let chosen = linear::IdSet::objects(&choice.selected);
        legality_work::rows(&frame.milled)
            .iter()
            .copied()
            .filter(move |&object| {
                choice.selected.len() < choice.maximum
                    && !chosen.contains(linear::identity(Some(object)))
                    && self.milled_matches(choice.owner, choice.spec.filter, object)
            })
    }
    pub(super) fn can_finish_milled_selection(&self) -> bool {
        let Some(choice) = self.milled_selection() else {
            return false;
        };
        choice.selected.len() >= usize::from(choice.minimum)
            || ability_evaluation::during_visit(self, || self.milled_candidates().next().is_none())
    }
    pub(super) fn milled_selection_view(&self, viewer: Player) -> Option<MilledSelectionView> {
        let choice = self.milled_selection()?;
        if !self.shares_information(viewer, choice.player) {
            return None;
        }
        let frame = self.state.resolving.as_ref()?;
        ability_evaluation::during_visit(self, || {
            Some(MilledSelectionView {
                player: choice.player,
                filter: choice.spec.filter,
                destination: choice.spec.destination,
                minimum: choice.minimum,
                maximum: choice.maximum,
                milled: legality_work::rows(&frame.milled)
                    .iter()
                    .copied()
                    .filter(|&object| self.public_milled_object(object))
                    .collect(),
                selected: legality_work::rows(&choice.selected).to_vec(),
                candidates: self.choice_hint(|| self.milled_candidates().collect()),
            })
        })
    }
    pub(super) fn start_milled_selection(&mut self, spec: MilledSelectionSpec) -> bool {
        let player = self.state.active_resolution().item.controller;
        self.start_milled_selection_for(player, spec)
    }
    pub(super) fn choose_exiled_lands_for_battlefield(
        &mut self,
        owner: Player,
        controller: Player,
    ) -> bool {
        let eligible = ability_evaluation::during_visit(self, || {
            self.state
                .objects
                .rows()
                .enumerate()
                .filter_map(|(index, card)| {
                    let id = index as CardId;
                    let object = self.object_ref(id);
                    (card.zone == Zone::Exile
                        && card.owner == owner
                        && self.public_milled_object(object)
                        && self.matches_recovery_filter(MilledFilter::Land, id))
                    .then_some(object)
                })
                .collect()
        });
        self.state.active_resolution_mut().milled = eligible;
        self.start_milled_selection_for_chooser(
            owner,
            controller,
            MilledSelectionSpec {
                filter: MilledFilter::Land,
                count: MilledCount::AnyNumber,
                destination: MilledDestination::Battlefield,
            },
        )
    }
    pub(super) fn start_milled_selection_for(
        &mut self,
        player: Player,
        spec: MilledSelectionSpec,
    ) -> bool {
        self.start_milled_selection_for_chooser(player, player, spec)
    }
    pub(super) fn start_milled_selection_for_chooser(
        &mut self,
        owner: Player,
        player: Player,
        mut spec: MilledSelectionSpec,
    ) -> bool {
        let words = self.state.active_resolution().item.words();
        spec.filter = words.milled_filter(spec.filter);
        if let MilledDestination::HandAndCountSubtype(kind) = spec.destination {
            spec.destination = MilledDestination::HandAndCountSubtype(words.subtype(kind));
        }
        if matches!(
            spec.destination,
            MilledDestination::HandAndCount | MilledDestination::HandAndCountSubtype(_)
        ) {
            self.state.active_resolution_mut().moved_count = Some(0);
        }
        let eligible: Vec<_> = ability_evaluation::during_visit(self, || {
            self.recovery_candidates(owner, spec.filter).collect()
        });
        if eligible.is_empty()
            && !matches!(
                spec.destination,
                MilledDestination::BattlefieldWithHasteAndReturn { .. }
            )
        {
            return false;
        }
        if eligible.is_empty() {
            self.move_milled_selection(player, &eligible, spec.destination);
            return self.state.entry_batch.is_some();
        }
        let (minimum, maximum) = match spec.count {
            MilledCount::Range { minimum, maximum } => (minimum, usize::from(maximum)),
            MilledCount::AnyNumber => (0, eligible.len()),
            MilledCount::All => {
                self.move_milled_selection(player, &eligible, spec.destination);
                return self.state.entry_batch.is_some();
            }
        };
        self.state.active_resolution_mut().milled_selection = Some(Box::new(MilledSelection {
            player,
            owner,
            spec,
            minimum,
            maximum,
            selected: Default::default(),
        }));
        self.state.pending = Pending::MilledSelection { player };
        true
    }
    pub(super) fn select_milled(&mut self, object: ObjectRef) {
        assert!(ability_evaluation::during_visit(self, || {
            self.milled_candidates()
                .any(|candidate| candidate == object)
        }));
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .milled_selection
            .as_mut()
            .or_rollback("milled selection");
        choice.selected.push(object);
        if choice.selected.len() == choice.maximum {
            self.finish_milled_selection();
        }
    }
    pub(super) fn finish_milled_selection(&mut self) {
        assert!(self.can_finish_milled_selection());
        let choice = self
            .state
            .resolving
            .as_mut()
            .or_rollback("active resolution")
            .milled_selection
            .take()
            .or_rollback("milled selection");
        let selected: Vec<_> = ability_evaluation::during_visit(self, || {
            legality_work::rows(&choice.selected)
                .iter()
                .copied()
                .filter(|&object| self.milled_matches(choice.owner, choice.spec.filter, object))
                .collect()
        });
        self.move_milled_selection(choice.player, &selected, choice.spec.destination);
        self.run_program();
    }
    pub(super) fn move_milled_selection(
        &mut self,
        player: Player,
        selected: &[ObjectRef],
        destination: MilledDestination,
    ) {
        if let MilledDestination::PlayPermission { next_turn } = destination {
            for &object in selected {
                self.grant_exile_play_permission(player, object, next_turn);
            }
            return;
        }
        if destination == MilledDestination::AnyColorPlayThroughNextTurn {
            for &object in selected {
                if let Some(permission) = self.grant_exile_play_permission_with_expiry(
                    player,
                    object,
                    None,
                    ExilePlayExpiry::EndOfNextTurn,
                ) {
                    permission.spend_any_color = true;
                }
            }
            return;
        }
        if destination == MilledDestination::PlayPermissionWhileExiled {
            for &object in selected {
                self.grant_exile_play_permission_with_expiry(
                    player,
                    object,
                    None,
                    ExilePlayExpiry::WhileExiled,
                );
            }
            return;
        }
        // A public replacement destination can be the stack. Only the spell
        // for a selected stack object moves. Abilities from the same source
        // remain independent, including abilities from a card still in exile.
        let mut selected_spells = linear::IdSet::default();
        for &object in legality_work::rows(selected) {
            if self
                .state
                .objects
                .get(object.card as usize)
                .is_some_and(|card| {
                    card.zone == Zone::Stack && card.generation == object.generation
                })
            {
                selected_spells.insert(linear::identity(Some(object)));
            }
        }
        if selected_spells.len() != 0 {
            legality_work::charge(self.state.stack.len());
            let departing = self
                .state
                .stack
                .extract_if(.., |item| {
                    item.kind == StackKind::Spell
                        && item.source.is_some_and(|source| {
                            selected_spells.contains(linear::identity(Some(source.object)))
                        })
                })
                .collect::<Vec<_>>();
            for item in &departing {
                self.retain_departing_stack_for_triggers(item);
            }
        }
        let count_hand = matches!(
            destination,
            MilledDestination::HandAndCount | MilledDestination::HandAndCountSubtype(_)
        );
        let hand_subtype = match destination {
            MilledDestination::HandAndCountSubtype(subtype) => Some(subtype),
            _ => None,
        };
        let haste_and_return = match destination {
            MilledDestination::BattlefieldWithHasteAndReturn { ability } => {
                Some((self.state.active_resolution().item.clone(), ability))
            }
            _ => None,
        };
        let destination = match destination {
            MilledDestination::PlayPermission { .. }
            | MilledDestination::AnyColorPlayThroughNextTurn
            | MilledDestination::PlayPermissionWhileExiled => {
                unreachable!("handled permission without movement")
            }
            MilledDestination::Hand
            | MilledDestination::HandAndCount
            | MilledDestination::HandAndCountSubtype(_) => Zone::Hand,
            MilledDestination::Battlefield
            | MilledDestination::BattlefieldWithHasteAndReturn { .. } => Zone::Battlefield,
            MilledDestination::LibraryTop => Zone::Library,
        };
        let ids: Vec<_> = selected
            .iter()
            .filter(|object| self.state.objects[object.card as usize].zone != destination)
            .map(|object| object.card)
            .collect();
        if destination == Zone::Battlefield {
            let moves = ability_evaluation::during_visit(self, || {
                ids.into_iter()
                    .map(|id| {
                        let mut incoming = self.entry_move(id, destination, false);
                        incoming.controller = player;
                        if let Some((item, _)) = &haste_and_return {
                            let source = item.source.or_rollback("milled return has a source");
                            incoming.keywords_after = Some((source.object, Keywords::HASTE));
                            incoming.keywords_after_permanent = true;
                        }
                        incoming
                    })
                    .collect()
            });
            // Existing entry continuation handles mandatory Aura attachment and
            // retains an impossible Aura in its previous public zone, except
            // an Aura on the stack goes to its owner's graveyard (CR303.4g).
            if let Some((item, ability)) = haste_and_return {
                self.stage_entries_with_cleanup(
                    moves,
                    &item,
                    entries::EntryCleanup::NextStep {
                        step: TriggerStep::End,
                        relation: CastRelation::Any,
                        ability,
                    },
                );
            } else {
                self.stage_entries(moves, None);
            }
        } else {
            let events = self.move_objects_raw(&ids, destination);
            self.finish_zone_events(&events, &[]);
            if destination == Zone::Library {
                let ordered: Vec<_> = events
                    .iter()
                    .filter(|event| {
                        event.moved
                            && event.destination == Zone::Library
                            && self.object_ref(event.after.card) == event.after
                            && self.state.objects[event.after.card as usize].zone == Zone::Library
                    })
                    .map(|event| event.after.card)
                    .collect();
                if let Some(&id) = ordered.first() {
                    let ordered_ids = linear::IdSet::cards(&ordered);
                    self.forget_library_top(player);
                    let library = &mut self.state.players[player.index()].library;
                    legality_work::charge(library.len());
                    library.retain(|&id| !ordered_ids.contains(id));
                    library.extend(ordered.into_iter().rev());
                    let top = self.object_ref(id);
                    if selected.len() == 1 {
                        // One public object moved to a known position.
                        self.remember_library_top(player, top);
                    } else {
                        // The order among multiple cards is private.
                        self.remember_private_library_top(player, player, top);
                    }
                }
            }
            let mut hand_moves = 0;
            for event in events {
                if event.moved
                    && event.destination == Zone::Hand
                    && self.state.objects[event.after.card as usize].zone == Zone::Hand
                    && self.object_ref(event.after.card) == event.after
                {
                    if count_hand
                        && hand_subtype
                            .is_none_or(|subtype| self.has_subtype(event.after.card, subtype))
                    {
                        hand_moves += 1;
                    }
                    if !self.state.known_hand.contains(&event.after) {
                        self.state.known_hand.push(event.after);
                    }
                }
            }
            if count_hand {
                self.state.active_resolution_mut().moved_count = Some(hand_moves);
            }
        }
    }
}
