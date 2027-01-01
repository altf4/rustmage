//! Enlist is an optional attack cost and a linked, untargeted trigger.
use super::ability_world::CharacteristicWorld;
use super::funding::AttackReturnWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EnlistSlot {
    source: ObjectView,
    ability: usize,
    contributor: Option<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttackEnlist {
    slots: legality_work::Rows<EnlistSlot>,
    next: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AttackEnlist {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.slots.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EnlistChoiceView {
    pub attacker: ObjectRef,
}

// Scope the cache to one payment world and player. A copy choice changes
// the batch and cannot share these post-entry characteristics.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct EnlistPreview {
    pub(super) models: usize,
    natural: linear::IdMap<Option<ReleasedForm>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct ReleasedForm {
    source: ObjectRef,
    creature: bool,
    haste: bool,
}

impl EnlistPreview {
    fn new() -> Self {
        Self {
            models: combat_menu::CLASSES,
            natural: Default::default(),
        }
    }
}

fn eligible_contributor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    reference: ObjectRef,
) -> bool {
    let object = world.object(reference.card);
    object.zone == Zone::Battlefield
        && object.generation == reference.generation
        && object.controller == player
        && !object.tapped
        && world.kinds(reference.card) & 1 != 0
        && (!object.summoning_sick
            || characteristic_query::CharacteristicQuery::in_world(world)
                .keywords(reference.card)
                .contains(Keywords::HASTE))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn begin_attack_declaration(&mut self, player: Player) {
        let may_enlist = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card));
        let may_exert = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_attack_exert(attack.card));
        if !may_enlist && !may_exert && !self.attack_payment_required() {
            self.finish_attack_declaration(player, false);
            return;
        }

        // If funding is later aborted, undo the turn-based taps, the optional
        // cost declarations and all resulting packets with the same checkpoint.
        self.begin_combat_rollback(player);
        self.tap_selected_attackers();
        self.refresh_continuous_designations();

        if !may_exert || !self.begin_attack_exert(player) {
            self.begin_attack_enlist(player);
        }
    }

    pub(super) fn begin_attack_enlist(&mut self, player: Player) {
        if self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card))
        {
            let slots: Vec<_> = self
                .state
                .selected_attackers
                .iter()
                .filter(|a| self.has_enlist(a.card))
                .flat_map(|a| {
                    let source = self.object_view(a.card);
                    source
                        .trigger_templates()
                        .filter(move |(_, ability)| {
                            ability.condition.event() == TriggerCondition::EnlistBonus
                        })
                        .filter_map(move |(ability, _)| {
                            if !source.printed_abilities_available()
                                || (ability < granted_abilities::ACQUIRED_TRIGGER_INDEX
                                    && (!entry_modes::trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    ) || !rooms::printed_trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    )))
                            {
                                return None;
                            }
                            Some(EnlistSlot {
                                source: source.clone(),
                                ability,
                                contributor: None,
                            })
                        })
                })
                .collect();
            if !slots.is_empty() {
                self.state.attack_enlist = Some(Box::new(AttackEnlist {
                    slots: slots.into(),
                    next: 0,
                }));
                self.state.pending = Pending::Enlist { player };
                return;
            }
        }
        self.begin_attack_payment_or_commit(player);
    }

    fn has_enlist(&self, id: CardId) -> bool {
        self.has_trigger(id, |a| a.condition.event() == TriggerCondition::EnlistBonus)
    }

    pub(super) fn enlist_choice_view(&self) -> Option<EnlistChoiceView> {
        let Pending::Enlist { .. } = self.state.pending else {
            return None;
        };
        let enlist = self.state.attack_enlist.as_ref()?;
        Some(EnlistChoiceView {
            attacker: enlist.slots[enlist.next].source.reference,
        })
    }

    // CR 508.1g–j, 610.3. A mandatory return cost can supply the creature
    // that will pay enlist. Index only public, exact links into play. During
    // a projected return the source has already left the funding world.
    fn enlist_release_sources<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        departing: Option<ObjectRef>,
    ) -> Vec<Option<ObjectRef>> {
        if self.state.exile_links.is_empty() {
            return Vec::new();
        }
        let hidden = self.face_down_exile_identities();
        let mut releases = legality_work::table(None, self.state.objects.len());
        let mut sources = linear::IdMap::<Option<bool>>::default();
        for link in &self.state.exile_links {
            let id = link.exiled.card;
            if link.return_zone != Zone::Battlefield
                || hidden.contains(linear::identity(Some(link.exiled)))
                || world.reference(id) != link.exiled
            {
                continue;
            }
            let object = world.object(id);
            if object.zone != Zone::Exile || object.owner != player || !object.is_card() {
                continue;
            }
            // A printed noncreature can be animated after the batch enters.
            if world.battlefield_entry_prohibited(id, object.card.front_face().kind_mask(), false) {
                continue;
            }
            let source = link.source;
            let valid = sources
                .entry(linear::identity(Some(source)))
                .get_or_insert_with(|| {
                    if world.reference(source.card) != source {
                        return departing == Some(source);
                    }
                    let prison = world.object(source.card);
                    prison.zone == Zone::Battlefield
                        && prison.controller == player
                        && world.kinds(source.card) & crate::cards::ENCHANTMENT_KIND != 0
                });
            if *valid {
                releases[id as usize] = Some(source);
            }
        }
        releases
    }

    pub(super) fn returning_enlist_candidate(
        &self,
        source: ObjectRef,
        id: CardId,
        player: Player,
        preview: &mut EnlistPreview,
    ) -> bool {
        let exiles = self.exiles_uncast_creature_entries();
        // CR 614.12. Assess replacements without the other entrants. After
        // CR 610.3's simultaneous return, their static abilities all apply.
        let enters = |entry: &entries::EntryMove| {
            !(exiles && self.uncast_entry_is_projected_creature(entry))
                && (!entry.needs_aura_attachment()
                    || Self::attack_return_aura_has_host(
                        self,
                        entry.controller,
                        entry.before.card,
                        source,
                    ))
        };
        let companions = std::cell::LazyCell::new(|| {
            let hidden = self.face_down_exile_identities();
            let mut others = Vec::new();
            let mut named = None;
            let mut seen = linear::IdSet::default();
            for link in legality_work::rows(&self.state.exile_links) {
                let other = link.exiled.card;
                if link.source != source
                    || other == id
                    || link.return_zone != Zone::Battlefield
                    || hidden.contains(linear::identity(Some(link.exiled)))
                    || self.object_ref(other) != link.exiled
                    || !seen.insert(other)
                {
                    continue;
                }
                let object = &self.state.objects[other as usize];
                if object.zone != Zone::Exile
                    || !object.is_card()
                    || self.battlefield_entry_prohibited(
                        other,
                        object.card.front_face().kind_mask(),
                        false,
                    )
                {
                    continue;
                }
                let mut entry = self.entry_move(other, Zone::Battlefield, false);
                entry.refresh_printed_entry_abilities(self, &mut named, |m| {
                    self.ghost_entry_preview(&m.replacement_preview())
                });
                self.replace_entry_controller(&mut entry);
                if enters(&entry) {
                    others.push(entry);
                }
            }
            others
        });
        self.released_attack_cost_form(id, u16::MAX, &mut preview.models, |movement| {
            let mut candidate = movement.clone();
            self.replace_entry_controller(&mut candidate);
            if candidate.controller != player
                || !enters(&candidate)
                || candidate.intrinsic_entry_card().is_some_and(|card| {
                    self.self_entry_definition_requires_tapped(card, id, player)
                })
            {
                return false;
            }
            let Some(view) = self.ghost_entry_preview(&candidate) else {
                return false;
            };
            if self.external_entry_kinds_require_tapped(
                view.kinds,
                player,
                view.card.is_basic_land(),
                view.snow,
            ) || self
                .state
                .static_sources
                .iter()
                .any(|&source| entry_tap::subtype_entry_tap_provider(self, source, Some(&view)))
            {
                return false;
            }
            let usable = |form: ReleasedForm| {
                form.creature && (form.haste || self.preview_entry_riot(movement).is_some())
            };
            let natural = candidate.copy_preparation.is_none();
            if natural
                && let Some(Some(form)) = preview
                    .natural
                    .get(linear::identity(Some(candidate.before.reference)))
                && form.source == source
            {
                return usable(*form);
            }
            let mut moves = companions.clone();
            moves.push(candidate);
            let objects: Vec<_> = moves.iter().map(|m| m.before.reference).collect();
            let order: Vec<_> = (0..moves.len()).collect();
            self.attack_return_projection(player)
                .commit_projected_entries(moves, &order, &mut |world| {
                    ability_evaluation::during_visit(world, || {
                        let query = characteristic_query::CharacteristicQuery::in_world(world);
                        let form = |card| {
                            let creature = world.object(card).controller == player
                                && CharacteristicWorld::kinds(world, card)
                                    & crate::cards::CREATURE_KIND
                                    != 0;
                            ReleasedForm {
                                source,
                                creature,
                                haste: creature && query.keywords(card).contains(Keywords::HASTE),
                            }
                        };
                        if natural {
                            for &object in objects.iter().take(combat_menu::CLASSES) {
                                *preview.natural.entry(linear::identity(Some(object))) =
                                    Some(form(object.card));
                            }
                        }
                        usable(form(id))
                    })
                })
        })
    }

    pub(super) fn visit_enlist_actions(
        &self,
        player: Player,
        proposed: Option<&Action>,
        partial: &mut bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let enlist = self
            .state
            .attack_enlist
            .as_ref()
            .filter(|e| e.next < e.slots.len())
            .or_rollback("attack enlist");
        if emit(Action::ChooseEnlist { contributor: None }) {
            return true;
        }
        let only = match proposed {
            Some(Action::ChooseEnlist {
                contributor: Some(r),
            }) => Some(*r),
            Some(_) => return false,
            None => None,
        };
        let tax = self.selected_attack_tax();
        let due = self.attack_returns_due();
        let releases = if due == 0 {
            Vec::new()
        } else {
            self.enlist_release_sources(self, player, None)
        };
        let mut reserved = linear::IdSet::default();
        let mut required = linear::IdSet::default();
        for attack in &self.state.selected_attackers {
            reserved.insert(attack.card);
        }
        for contributor in enlist.slots.iter().filter_map(|slot| slot.contributor) {
            reserved.insert(contributor.card);
            if let Some(Some(source)) = releases.get(contributor.card as usize) {
                required.insert(linear::identity(Some(*source)));
            }
        }
        let mut projections = 0;
        let mut preview = EnlistPreview::new();
        let payment = std::cell::LazyCell::new(|| self.attack_return_projection(player));
        for index in self.entry_candidate_ids(only) {
            legality_work::charge(1);
            let reference = self.object_ref(index as CardId);
            if reserved.contains(reference.card) {
                continue;
            }
            if let Some(Some(source)) = releases.get(index) {
                // Several contributors can share a release, but two distinct
                // prisons cannot be returned for a single Serpent.
                if required.len() == due && !required.contains(linear::identity(Some(*source))) {
                    continue;
                }
                // A prospective Haste query can read the entire board. Bound
                // indexed projections and check raw proposals individually.
                if projections == combat_menu::CLASSES {
                    *partial = true;
                    continue;
                }
                projections += 1;
                let legal =
                    payment.can_release_contributor(*source, reference.card, player, &mut preview);
                // Raw proposals start with their own copy-model allowance.
                *partial |= preview.models == 0;
                if !legal {
                    continue;
                }
            } else if !eligible_contributor(self, player, reference) {
                continue;
            }
            if tax != 0 {
                let mut preview = self.clone();
                let enlist = preview
                    .state
                    .attack_enlist
                    .as_mut()
                    .or_rollback("attack enlist");
                enlist.slots[enlist.next].contributor = Some(reference);
                if !preview.combat_tax_fundable(player, tax) {
                    continue;
                }
            }
            if emit(Action::ChooseEnlist {
                contributor: Some(reference),
            }) {
                return true;
            }
        }
        false
    }

    pub(super) fn choose_enlist(&mut self, player: Player, contributor: Option<ObjectRef>) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("attack enlist");
        enlist.slots[enlist.next].contributor = contributor;
        enlist.next += 1;
        if enlist.next == enlist.slots.len() {
            self.begin_attack_payment_or_commit(player);
        }
    }

    fn begin_attack_payment_or_commit(&mut self, player: Player) {
        let generic = self.selected_attack_tax();
        if generic == 0 && self.attack_returns_due() == 0 {
            self.pay_enlist_contributors(player);
            self.state.cast_rollback = None;
            self.finish_attack_declaration(player, true);
        } else {
            let attackers = self
                .state
                .selected_attackers
                .iter()
                .map(|a| self.object_ref(a.card))
                .collect();
            self.start_combat_payment(player, generic, CombatDeclaration::Attack(attackers));
        }
    }

    pub(super) fn enlist_contributors(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .attack_enlist
            .iter()
            .flat_map(|enlist| enlist.slots.iter().filter_map(|slot| slot.contributor))
    }

    pub(super) fn enlist_payable_in<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
    ) -> bool {
        self.enlist_costs_payable(world, player, None)
    }

    pub(super) fn enlist_payable_after_return<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        remaining: usize,
        departing: ObjectRef,
    ) -> bool {
        self.enlist_costs_payable(world, player, Some((remaining, departing)))
    }

    fn enlist_costs_payable<W: AttackReturnWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        projection: Option<(usize, ObjectRef)>,
    ) -> bool {
        let departing = projection.map(|(_, source)| source);
        let releases =
            std::cell::LazyCell::new(|| self.enlist_release_sources(world, player, departing));
        let payment = std::cell::LazyCell::new(|| world.attack_return_projection(player));
        let mut preview = EnlistPreview::new();
        let mut checked = Vec::new();
        let mut required = linear::IdSet::default();
        for object in self.enlist_contributors() {
            if eligible_contributor(world, player, object) {
                continue;
            }
            if world.reference(object.card) != object
                || world.object(object.card).zone != Zone::Exile
            {
                return false;
            }
            let Some(Some(source)) = releases.get(object.card as usize) else {
                return false;
            };
            let key = (world.object(object.card).card, *source);
            if !legality_work::rows(&checked).contains(&key) {
                if checked.len() == combat_menu::CLASSES
                    || !payment.can_release_contributor(*source, object.card, player, &mut preview)
                {
                    return false;
                }
                checked.push(key);
            }
            if Some(*source) != departing || world.reference(source.card) == *source {
                required.insert(linear::identity(Some(*source)));
            }
        }
        required.len() == 0
            || required.len()
                <= projection.map_or_else(|| self.attack_returns_due(), |(due, _)| due)
    }

    // Follow only the reserved exile incarnation through a committed return.
    // A replacement that prevented entry, or another card reusing a slot,
    // can never stand in for that contributor.
    pub(super) fn bind_returned_enlist_contributors(&mut self, events: &[ZoneChange]) {
        let Some(enlist) = self.state.attack_enlist.as_mut() else {
            return;
        };
        let mut arrivals = linear::IdMap::<Option<ObjectRef>>::default();
        for event in events {
            if event.moved
                && event.before.zone == Zone::Exile
                && event.destination == Zone::Battlefield
            {
                *arrivals.entry(linear::identity(Some(event.before.reference))) = Some(event.after);
            }
        }
        for slot in &mut enlist.slots {
            if let Some(arrival) = arrivals.get(linear::identity(slot.contributor)) {
                slot.contributor = *arrival;
            }
        }
    }

    pub(super) fn pay_one_enlist_contributor(&mut self, player: Player, contributor: ObjectRef) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("enlist payment");
        let slot = (&mut enlist.slots)
            .into_iter()
            .find(|slot| slot.contributor == Some(contributor))
            .or_rollback("announced contributor");
        slot.contributor = None;
        let slot = slot.clone();
        self.pay_enlist_slot(player, slot, contributor);
    }

    pub(super) fn pay_enlist_contributors(&mut self, player: Player) {
        assert!(self.enlist_payable_in(self, player));
        let Some(enlist) = self.state.attack_enlist.take() else {
            return;
        };
        for slot in enlist.slots {
            let Some(contributor) = slot.contributor else {
                continue;
            };
            self.pay_enlist_slot(player, slot, contributor);
        }
    }

    fn pay_enlist_slot(&mut self, player: Player, mut slot: EnlistSlot, contributor: ObjectRef) {
        self.tap_objects_as(player, &[contributor.card]);
        // The linked bonus exists even if subsequent mana funding removed
        // the original ability. A surviving source uses its live controller.
        let source_id = slot.source.reference.card;
        let live_source = (self.on_battlefield(source_id)
            && self.object_ref(source_id) == slot.source.reference)
            .then(|| self.object_view(source_id));
        if let Some(source) = &live_source {
            slot.source.controller = source.controller;
        }
        if self.queue_trigger(&slot.source, slot.ability) {
            let power = self.stats(contributor.card).power;
            self.state.pending_trigger_mut().event_object = Some(Box::new(EventObjectView {
                object: contributor,
                facts: EventObjectFacts::ChosenCostCreaturePower(power),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            }));
        }
        if let Some(source) = live_source {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfEnlists {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }

    pub(super) fn resolve_enlist_bonus(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
            let power = self.chosen_cost_creature_power(item);
            self.state.objects[source.id as usize].growth += Stats {
                power,
                toughness: 0,
            };
        }
    }
}
