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
    selected: Vec<ObjectRef>,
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
    fn milled_matches(&self, player: Player, filter: MilledFilter, object: ObjectRef) -> bool {
        if !self.public_milled_object(object) {
            return false;
        }
        let card = &self.state.objects[object.card as usize];
        if card.owner != player && !matches!(filter, MilledFilter::CreatureOfParityAnyOwner(_)) {
            return false;
        }
        let kinds = self.current_kinds(object.card);
        match filter {
            MilledFilter::Any => true,
            MilledFilter::CreatureOfParityAnyOwner(parity) => {
                kinds & 1 != 0 && parity.matches(self.object_mana_value(object.card))
            }
            MilledFilter::Permanent => kinds & crate::cards::PERMANENT_KINDS != 0,
            MilledFilter::Kinds(mask) => kinds & u16::from(mask) != 0,
            MilledFilter::WideKinds(mask) => kinds & mask != 0,
            MilledFilter::KindsOrSubtype {
                kinds: mask,
                subtype,
            } => kinds & u16::from(mask) != 0 || self.has_subtype(object.card, subtype),
            MilledFilter::KindsOrLegendary(mask) => {
                !self.exiled_face_down(object)
                    && (kinds & mask != 0
                        || ability_world::CharacteristicWorld::legendary(self, object.card))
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
                                    && self.source_activation_template_available(
                                        object.card,
                                        index as u16,
                                    )
                            }))
            }
        }
    }
    fn milled_selection(&self) -> Option<&MilledSelection> {
        self.state.resolving.as_ref()?.milled_selection.as_deref()
    }
    pub(super) fn is_milled_selection_candidate(&self, object: ObjectRef) -> bool {
        let Some(choice) = self.milled_selection() else {
            return false;
        };
        choice.selected.len() < choice.maximum
            && !choice.selected.contains(&object)
            && self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .milled
                .contains(&object)
            && self.milled_matches(choice.owner, choice.spec.filter, object)
    }
    pub(super) fn can_finish_milled_selection(&self) -> bool {
        let Some(choice) = self.milled_selection() else {
            return false;
        };
        choice.selected.len() >= usize::from(choice.minimum)
            || !self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .milled
                .iter()
                .any(|&object| self.is_milled_selection_candidate(object))
    }
    pub(super) fn milled_selection_view(&self, viewer: Player) -> Option<MilledSelectionView> {
        let choice = self.milled_selection()?;
        if !self.shares_information(viewer, choice.player) {
            return None;
        }
        Some(MilledSelectionView {
            player: choice.player,
            filter: choice.spec.filter,
            destination: choice.spec.destination,
            minimum: choice.minimum,
            maximum: choice.maximum,
            milled: self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .milled
                .iter()
                .copied()
                .filter(|&object| self.public_milled_object(object))
                .collect(),
            selected: choice.selected.clone(),
            candidates: self
                .state
                .resolving
                .as_ref()
                .unwrap()
                .milled
                .iter()
                .copied()
                .filter(|&object| self.is_milled_selection_candidate(object))
                .collect(),
        })
    }
    pub(super) fn start_milled_selection(&mut self, spec: MilledSelectionSpec) -> bool {
        let player = self.state.resolving.as_ref().unwrap().item.controller;
        self.start_milled_selection_for(player, spec)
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
        spec: MilledSelectionSpec,
    ) -> bool {
        if matches!(
            spec.destination,
            MilledDestination::HandAndCount | MilledDestination::HandAndCountSubtype(_)
        ) {
            self.state.resolving.as_mut().unwrap().moved_count = Some(0);
        }
        let resolution = self.state.resolving.as_ref().unwrap();
        let eligible: Vec<_> = resolution
            .milled
            .iter()
            .copied()
            .filter(|&object| self.milled_matches(owner, spec.filter, object))
            .collect();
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
        self.state.resolving.as_mut().unwrap().milled_selection = Some(Box::new(MilledSelection {
            player,
            owner,
            spec,
            minimum,
            maximum,
            selected: Vec::new(),
        }));
        self.state.pending = Pending::MilledSelection { player };
        true
    }
    pub(super) fn select_milled(&mut self, object: ObjectRef) {
        assert!(self.is_milled_selection_candidate(object));
        let choice = self
            .state
            .resolving
            .as_mut()
            .unwrap()
            .milled_selection
            .as_mut()
            .unwrap();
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
            .unwrap()
            .milled_selection
            .take()
            .unwrap();
        let selected: Vec<_> = choice
            .selected
            .into_iter()
            .filter(|&object| self.milled_matches(choice.owner, choice.spec.filter, object))
            .collect();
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
        // A public replacement destination can be the stack. Removing its spell
        // packet is movement, not a counter event. Hidden destinations never enter
        // this continuation and no old-generation object can be recovered.
        let departing = self
            .state
            .stack
            .extract_if(.., |item| {
                item.source
                    .is_some_and(|source| selected.contains(&source.object))
            })
            .collect::<Vec<_>>();
        for item in &departing {
            self.retain_departing_stack_for_triggers(item);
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
                Some((self.state.resolving.as_ref().unwrap().item.clone(), ability))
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
            let moves = ids
                .into_iter()
                .map(|id| {
                    let mut incoming = self.entry_move(id, destination, false);
                    incoming.controller = player;
                    if let Some((item, _)) = &haste_and_return {
                        let source = item.source.expect("milled return has a source");
                        incoming.keywords_after = Some((source.object, Keywords::HASTE));
                        incoming.keywords_after_permanent = true;
                    }
                    incoming
                })
                .collect();
            // Existing entry continuation handles mandatory Aura attachment and
            // retains an impossible Aura in its previous public zone, except
            // an Aura on the stack goes to its owner's graveyard (CR303.4g).
            if let Some((item, ability)) = haste_and_return {
                self.stage_entries_with_cleanup(
                    moves,
                    &item,
                    entries::EntryCleanup::NextEndStep {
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
                    self.forget_library_top(player);
                    let library = &mut self.state.players[player.index()].library;
                    library.retain(|id| !ordered.contains(id));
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
                self.state.resolving.as_mut().unwrap().moved_count = Some(hand_moves);
            }
        }
    }
}
