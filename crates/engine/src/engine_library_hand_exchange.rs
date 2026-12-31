//! Exact exile results and APNAP private hand selections with simultaneous entry.
use super::*;
use crate::cards::SearchFilter;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HandDeploymentMode {
    CreaturesEach,
    LandsEach,
    ControllerCreatures,
    ControllerFaceDownArtifacts,
    ControllerPermanents {
        maximum: Option<u16>,
        filter: SearchFilter,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HandDeployment {
    players: [Player; 2],
    mode: HandDeploymentMode,
    next: usize,
    selected: [legality_work::Rows<ObjectRef>; 2],
    counts: [Option<usize>; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct HandDeploymentView {
    pub actor: Option<Player>,
    pub selected_counts: [Option<usize>; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl HandDeployment {
    fn player_count(&self) -> usize {
        match self.mode {
            HandDeploymentMode::CreaturesEach | HandDeploymentMode::LandsEach => 2,
            HandDeploymentMode::ControllerCreatures
            | HandDeploymentMode::ControllerFaceDownArtifacts
            | HandDeploymentMode::ControllerPermanents { .. } => 1,
        }
    }
    fn actor(&self) -> Option<Player> {
        (self.next < self.player_count()).then(|| self.players[self.next])
    }
    fn can_select(&self, player: Player) -> bool {
        match self.mode {
            HandDeploymentMode::ControllerPermanents {
                maximum: Some(maximum),
                ..
            } => self.selected[player.index()].len() < usize::from(maximum),
            _ => true,
        }
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .selected
                .iter()
                .map(legality_work::Rows::len)
                .sum::<usize>()
                * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exchange_hand_with(&mut self, player: Player, other_zone: Zone) {
        debug_assert!(matches!(other_zone, Zone::Library | Zone::Graveyard));
        let moves: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.owner == player && (object.zone == Zone::Hand || object.zone == other_zone)
            })
            .map(|(id, object)| {
                let destination = if object.zone == Zone::Hand {
                    other_zone
                } else {
                    Zone::Hand
                };
                (self.object_ref(id as CardId), destination)
            })
            .collect();
        // CR 701.12a,f: an empty zone can participate, but an impossible
        // exchange never moves just the cards from its other half.
        let Some(plans) = self.plan_atomic_zone_cost(&moves) else {
            return;
        };
        // CR 614.6: a replacement can change a legal move’s destination. The
        // other simultaneous moves still happen in the resulting event.
        if plans.iter().any(|(_, plan)| plan.prevented) {
            return;
        }
        if let Some(events) = self.commit_atomic_zone_cost(plans) {
            for event in &events {
                if event.moved
                    && event.before.zone == Zone::Graveyard
                    && event.destination == Zone::Hand
                {
                    self.remember_public_hand(event.after);
                }
            }
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn shuffle_hands_and_owned_permanents_then_draw(&mut self) {
        let cards: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.zone == Zone::Battlefield || object.zone == Zone::Hand && object.is_card()
            })
            .map(|(id, _)| id as CardId)
            .collect();
        let events = self.move_objects_raw(&cards, Zone::Library);
        let mut draws = [0; 2];
        for event in &events {
            if event.moved && event.destination == Zone::Library {
                // Count one departing permanent, even when it has multiple card components
                // or is a token. The ordered library index already excludes tokens.
                draws[event.before.owner.index()] += 1;
            }
        }

        let players = [self.state.active, self.state.active.other()];
        for player in players {
            self.shuffle_library_cards(player);
        }
        self.finish_zone_events(&events, &[]);
        for player in players {
            // Interruptible draws queue behind any earlier player's unresolved draw.
            self.draw_many(player, draws[player.index()]);
        }
    }

    pub(super) fn exile_all_creatures_remember(&mut self) {
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(i, o)| o.zone == Zone::Battlefield && self.is_creature(*i as CardId))
            .map(|(i, _)| i as CardId)
            .collect::<Vec<_>>();
        self.exile_cards_remember(&ids);
    }

    pub(super) fn exile_cards_remember(&mut self, ids: &[CardId]) {
        let before = self.death_trigger_sources();
        let events = self.move_objects_raw(ids, Zone::Exile);
        self.state.active_resolution_mut().milled = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile && event.was_card)
            .flat_map(ZoneChange::objects_after)
            .collect();
        self.finish_zone_events(&events, &before);
    }
    pub(super) fn exile_all_creatures_count(&mut self) {
        let ids = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(i, o)| o.zone == Zone::Battlefield && self.is_creature(*i as CardId))
            .map(|(i, _)| i as CardId)
            .collect::<Vec<_>>();
        let before = self.death_trigger_sources();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let count = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .count();
        self.state.active_resolution_mut().moved_count =
            Some(u64::try_from(count).capacity("exiled creature count exhausted"));
        self.finish_zone_events(&events, &before);
    }
    pub(super) fn return_exiled_result_to_hands(&mut self) {
        let objects = std::mem::take(&mut self.state.active_resolution_mut().milled);
        let moves = objects
            .into_iter()
            .filter(|r| {
                self.object_ref(r.card) == *r
                    && self.state.objects[r.card as usize].zone == Zone::Exile
                    && self.state.objects[r.card as usize].is_card()
            })
            .map(|r| {
                let mut movement = self.entry_move(r.card, Zone::Hand, false);
                movement.reveal_hand = !self.exiled_face_down(r);
                movement
            })
            .collect();
        self.stage_entries(moves, None);
    }

    pub(super) fn put_remembered_exiled_permanents_onto_battlefield(
        &mut self,
        filter: Option<crate::cards::RecoveryFilter>,
    ) {
        let objects = std::mem::take(&mut self.state.active_resolution_mut().milled);
        let moves = objects
            .into_iter()
            .filter(|r| {
                self.object_ref(r.card) == *r
                    && self.state.objects[r.card as usize].zone == Zone::Exile
                    && self.state.objects[r.card as usize].is_card()
                    && self.matches_recovery_filter(crate::cards::RecoveryFilter::Permanent, r.card)
                    && filter.is_none_or(|filter| {
                        !self.exiled_face_down(*r) && self.matches_recovery_filter(filter, r.card)
                    })
            })
            .map(|r| self.entry_move(r.card, Zone::Battlefield, false))
            .collect();
        self.stage_entries(moves, None);
    }
    pub(super) fn hand_deployment(&self) -> Option<&HandDeployment> {
        self.state.linked_choices.as_ref()?.deployment.as_deref()
    }
    pub(super) fn hand_deployment_active(&self) -> bool {
        self.hand_deployment()
            .is_some_and(|deployment| deployment.actor().is_some())
    }
    pub(super) fn start_hand_deployment(&mut self) {
        self.start_hand_deployment_mode(self.state.active, HandDeploymentMode::CreaturesEach);
    }
    pub(super) fn start_hand_land_deployment(&mut self) {
        self.start_hand_deployment_mode(self.state.active, HandDeploymentMode::LandsEach);
    }
    pub(super) fn start_controller_hand_creature_deployment(&mut self, item: &SpellView) {
        self.start_hand_deployment_mode(item.controller, HandDeploymentMode::ControllerCreatures);
    }

    pub(super) fn start_controller_hand_permanent_deployment(
        &mut self,
        item: &SpellView,
        maximum: Option<u16>,
        filter: SearchFilter,
    ) {
        self.start_hand_deployment_mode(
            item.controller,
            HandDeploymentMode::ControllerPermanents { maximum, filter },
        );
    }
    pub(super) fn start_hand_artifact_deployment(&mut self, player: Player) {
        self.start_hand_deployment_mode(player, HandDeploymentMode::ControllerFaceDownArtifacts);
    }
    fn start_hand_deployment_mode(&mut self, player: Player, mode: HandDeploymentMode) {
        self.state.linked_choices.get_or_insert_default().deployment =
            Some(Box::new(HandDeployment {
                players: [player, player.other()],
                mode,
                next: 0,
                selected: Default::default(),
                counts: [None; 2],
            }));
        self.state.pending = Pending::HandCardChoice { player };
    }
    fn deployment_object_eligible(
        &self,
        player: Player,
        object: ObjectRef,
        mode: HandDeploymentMode,
    ) -> bool {
        let Some(o) = self.state.objects.get(object.card as usize) else {
            return false;
        };
        self.object_ref(object.card) == object
            && o.zone == Zone::Hand
            && o.owner == player
            && o.is_card()
            && match mode {
                HandDeploymentMode::CreaturesEach | HandDeploymentMode::ControllerCreatures => {
                    o.card.is_creature()
                }
                HandDeploymentMode::LandsEach => o.card.is_land(),
                HandDeploymentMode::ControllerFaceDownArtifacts => true,
                HandDeploymentMode::ControllerPermanents { filter, .. } => {
                    self.card_search_filter_matches(filter, player, object.card)
                        && self.can_offer_permanent_entry(object.card, player)
                }
            }
    }
    pub(super) fn visit_hand_deployment(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(d) = self.hand_deployment() else {
            return false;
        };
        let Some(player) = d.actor() else {
            return false;
        };
        if emit(Action::ChooseHandCard { object: None }) {
            return true;
        }
        if !d.can_select(player) {
            return false;
        }
        if let Some(Action::ChooseHandCard {
            object: Some(wanted),
        }) = proposed
        {
            return !d.selected[player.index()].contains(wanted)
                && self.deployment_object_eligible(player, *wanted, d.mode)
                && emit(Action::ChooseHandCard {
                    object: Some(*wanted),
                });
        }
        if proposed.is_some() {
            return false;
        }
        let selected = linear::IdSet::objects(&d.selected[player.index()]);
        self.state.objects.iter().enumerate().any(|(i, _)| {
            let object = self.object_ref(i as CardId);
            !selected.contains(linear::identity(Some(object)))
                && self.deployment_object_eligible(player, object, d.mode)
                && emit(Action::ChooseHandCard {
                    object: Some(object),
                })
        })
    }
    pub(super) fn public_hand_deployment_view(&self) -> Option<HandDeploymentView> {
        let d = self.hand_deployment()?;
        Some(HandDeploymentView {
            actor: d.actor(),
            selected_counts: d.counts,
        })
    }
    pub(super) fn hand_deployment_view(
        &self,
        viewer: Player,
        rows: &[Action],
    ) -> Option<HandChoiceView> {
        let d = self.hand_deployment()?;
        let actor = d.actor()?;
        if !self.shares_information(viewer, actor) {
            return None;
        }
        Some(HandChoiceView {
            kind: match d.mode {
                HandDeploymentMode::CreaturesEach | HandDeploymentMode::ControllerCreatures => {
                    HandChoiceKind::DeployCreatures
                }
                HandDeploymentMode::LandsEach => HandChoiceKind::DeployLands,
                HandDeploymentMode::ControllerPermanents { .. } => HandChoiceKind::DeployPermanents,
                HandDeploymentMode::ControllerFaceDownArtifacts => {
                    HandChoiceKind::DeployFaceDownArtifacts
                }
            },
            inspected_cards: None,
            actor,
            victim: Some(actor),
            required: 0,
            selected: d.selected[actor.index()].to_vec(),
            candidates: Self::listed_objects(rows),
            optional: true,
        })
    }
    pub(super) fn choose_hand_deployment(&mut self, object: Option<ObjectRef>) {
        let d = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .deployment
            .as_mut()
            .or_rollback("deployment");
        let player = d.players[d.next];
        if let Some(object) = object {
            d.selected[player.index()].push(object);
            if d.can_select(player) {
                return;
            }
        }
        d.counts[player.index()] = Some(d.selected[player.index()].len());
        d.next += 1;
        if d.next < d.player_count() {
            self.state.pending = Pending::HandCardChoice {
                player: d.players[d.next],
            };
            return;
        }
        let d = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .deployment
            .as_mut()
            .or_rollback("deployment");
        let players = d.players;
        let player_count = d.player_count();
        let mode = d.mode;
        let selected = std::mem::take(&mut d.selected);
        let mut moves = Vec::new();
        for player in players.into_iter().take(player_count) {
            for &object in &selected[player.index()] {
                if !self.deployment_object_eligible(player, object, mode) {
                    continue;
                }
                if mode == HandDeploymentMode::ControllerFaceDownArtifacts {
                    if let Some(movement) =
                        self.hidden_face_down_entry(object, player, FaceDownCause::ArtifactCreature)
                    {
                        moves.push(movement);
                    }
                } else {
                    let mut movement = self.entry_move(object.card, Zone::Battlefield, false);
                    movement.controller = player;
                    moves.push(movement);
                }
            }
        }
        if mode == HandDeploymentMode::ControllerFaceDownArtifacts {
            self.stage_private_hand_entries(players[0], moves);
        } else {
            self.stage_entries(moves, None);
        }
        self.run_program();
    }
    pub(super) fn exile_damaged_library_until_nonland(&mut self, item: &SpellView) {
        let player = item
            .damage_event
            .or_rollback("damaged player packet")
            .player;
        let ids = self.state.players[player.index()]
            .library
            .iter()
            .rev()
            .copied()
            .filter(|&id| self.state.objects[id as usize].is_card())
            .collect::<Vec<_>>();
        self.state.active_resolution_mut().milled.clear();
        for id in ids {
            let events = self.move_objects_raw(&[id], Zone::Exile);
            let nonland = events
                .iter()
                .find(|e| e.moved && e.destination == Zone::Exile && !e.before.card.is_land())
                .map(|e| e.after);
            self.finish_zone_events(&events, &[]);
            if let Some(object) = nonland {
                self.state.active_resolution_mut().milled.push(object);
                break;
            }
        }
    }
    pub(super) fn offer_source_counter_or_cast(&mut self, item: &SpellView) -> bool {
        if item.source.is_some_and(|source| {
            self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
                && !replacements::counter_kind_prohibited(self, source.object, CounterKind::PlusOne)
        }) {
            let skip_to = self.state.active_resolution().pc;
            self.state.pending = Pending::EffectOptional {
                player: item.controller,
                skip_to,
            };
            true
        } else {
            self.grant_flexible_cast(item);
            false
        }
    }
    pub(super) fn complete_optional_source_counter_cast(&mut self, accept: bool) {
        let r = self.state.active_resolution();
        if r.program.get(r.pc.saturating_sub(1))
            != Some(&Instruction::MayCounterSourceOtherwiseCast)
        {
            return;
        }
        let item = r.item.clone();
        if accept {
            self.state.active_resolution_mut().milled.clear();
            if let Some(source) = item.source
                && self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
            {
                self.effect_counter_by(
                    source.id,
                    CounterKind::PlusOne,
                    1,
                    item.controller,
                    replacements::ResumeMode::Program,
                );
            }
        } else {
            self.grant_flexible_cast(&item);
        }
    }
    fn grant_flexible_cast(&mut self, item: &SpellView) {
        use crate::cards::{ExileGrant, ExilePayment, ExileWindow};
        self.grant_remembered_exiles(
            item,
            ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            },
        );
    }
}
