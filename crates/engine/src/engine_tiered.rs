//! Modal choices and additional mana are locked before payment.
use super::*;
use crate::cards::authored::ModalMaterialCost;

impl Announcement {
    pub(super) fn exact_cast_material_group(&self) -> Option<(AdditionalCost, Zone, usize)> {
        if self.item.kind != StackKind::Spell {
            return None;
        }
        let spec = self.additional_cost()?;
        let modal = self.selected_modal_material() == Some(spec);
        let (zone, count) = match spec.kind {
            EffectChoiceKind::DiscardXCards(Some(count)) if self.nonmana_x() => {
                (Zone::Hand, count.get() as usize)
            }
            EffectChoiceKind::DiscardCards(count) if modal => {
                (Zone::Hand, usize::from(count.get()))
            }
            EffectChoiceKind::TapPermanents(count) if modal => (Zone::Battlefield, count as usize),
            _ => return None,
        };
        Some((spec, zone, count))
    }

    pub(super) fn selected_modal_material(&self) -> Option<AdditionalCost> {
        if self.item.kind != StackKind::Spell {
            return None;
        }
        let card = self.item.source?.card;
        let count = card.selected_mode_count(self.item.mode?)?.checked_sub(1)?;
        if count == 0 {
            return None;
        }
        let (kind, filter) = match card.modal_material_cost()? {
            ModalMaterialCost::DiscardCard => (
                EffectChoiceKind::DiscardCards(std::num::NonZeroU16::new(u16::from(count))?),
                SacrificeFilter::ANY,
            ),
            ModalMaterialCost::TapPermanent(filter) => {
                (EffectChoiceKind::TapPermanents(u32::from(count)), filter)
            }
        };
        Some(AdditionalCost { kind, filter })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn add_tiered_mana(mut base: ManaCost, extra: ManaCost) -> Option<ManaCost> {
        base.generic = base.generic.checked_add(extra.generic)?;
        for (amount, extra) in base.colored.iter_mut().zip(extra.colored) {
            *amount = amount.checked_add(extra)?;
        }
        Some(base)
    }
    pub(super) fn selected_tiered_cost(item: &SpellView) -> Option<ManaCost> {
        if item.kind != StackKind::Spell {
            return None;
        }
        item.mode.and_then(|mode| {
            item.source?
                .card
                .tiered_costs()?
                .get(usize::from(mode))
                .copied()
        })
    }
    pub(super) fn with_tiered_mana(base: ManaCost, item: &SpellView) -> Option<ManaCost> {
        Self::selected_tiered_cost(item)
            .map_or(Some(base), |extra| Self::add_tiered_mana(base, extra))
    }
    pub(super) fn spell_mode_eligible(
        &self,
        actor: Player,
        source: ObjectRef,
        card: Card,
        index: usize,
    ) -> bool {
        card.cast_mode_requirement(index)
            .is_none_or(|condition| self.stat_value(condition, source, actor) > 0)
    }
    pub(super) fn item_mode_eligible(&self, item: &SpellView, index: usize) -> bool {
        item.kind != StackKind::Spell
            || item.source.is_some_and(|source| {
                self.spell_mode_eligible(item.controller, source.object, source.card, index)
                    && (!item.cast.is_some_and(|c| c.kicker == Some(false))
                        || source.card.unkicked_mode_count().is_none_or(|count| {
                            source
                                .card
                                .selected_mode_count(u16::try_from(index).capacity("mode index"))
                                == Some(count)
                        }))
            })
    }
    pub(super) fn tiered_initial_fundable(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
    ) -> bool {
        let card = self.state.objects[id as usize].card;
        let Some(costs) = card.tiered_costs() else {
            return false;
        };
        let Effect::Modal(modes) = card.effect() else {
            unreachable!("complete Tiered modal body")
        };
        let paired = &modes[..modes.len().min(costs.len())];
        self.any_cast_mode(actor, self.object_ref(id), paired, |index| {
            Self::add_tiered_mana(base, costs[index])
                .is_some_and(|cost| self.spell_can_fund(actor, id, cost))
        })
    }
    pub(super) fn mode_admitted(
        &self,
        a: &Announcement,
        index: usize,
        kicker_changes_targets: bool,
    ) -> bool {
        let mode = &match a.item.modes() {
            Some(value) => value,
            None => return false,
        }[index];
        !(a.item
            .mode_count_and_limit(index)
            .is_some_and(|(count, limit)| u32::from(count) > limit)
            || !self.item_mode_eligible(&a.item, index)
            || !self.teamwork_mode_allowed(&a.item, index)
            || !self.blight_mode_allowed(&a.item, index)
            || !self.modal_choice_unused(&a.item, index)
            || !kicker_changes_targets && !self.mode_targets_available(&a.item, index, mode))
    }

    pub(super) fn mode_choice_fundable(&self, a: &Announcement, index: usize) -> bool {
        let mode = &match a.item.modes() {
            Some(value) => value,
            None => return false,
        }[index];
        let kicker_changes_targets = a.item.kind == StackKind::Spell
            && a.pay_window
            && a.item
                .source
                .is_some_and(|source| source.card.kicked_targets().is_some());
        if !self.mode_admitted(a, index, kicker_changes_targets) {
            return false;
        }
        if kicker_changes_targets
            || (a.pay_window
                && a.item.kind == StackKind::Spell
                && a.item
                    .source
                    .is_some_and(|source| source.card.unkicked_mode_count().is_some()))
        {
            let mut proposal = a.clone();
            proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
            proposal.plan = mode.targets;
            return match proposal.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .kicker_selections()
            .any(|slots| self.kicker_choice_fundable(&proposal, slots));
        }
        let card = match a.item.source {
            Some(value) => value,
            None => return false,
        }
        .card;
        let x_limits_targets = mode.targets.has_chosen_x_target_value();
        let x_changes_target_payment = a.item.kind == StackKind::Spell
            && a.pay_window
            && a.payment_x_symbols() > 0
            && self.announcement_requires_target_payment(a);
        if a.item.kind == StackKind::Spell
            && a.item.x.is_none()
            && (x_limits_targets || x_changes_target_payment || self.protection_depends_on_x(card))
        {
            if !a.pay_window || !a.has_x_cost() {
                return self
                    .item_targets_available(&a.item, mode.targets.bind_chosen_x_target_value(0));
            }
            let mut proposal = a.clone();
            proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
            proposal.plan = mode.targets;
            let Some(source) = a.item.source else {
                return false;
            };
            return !self
                .scalar_x_intervals_with_announcement(
                    a.item.controller,
                    source.id,
                    card,
                    Some(&proposal),
                )
                .is_empty();
        }
        if a.pay_window
            && a.item.kind == StackKind::Spell
            && self.announcement_requires_target_payment(a)
        {
            let mut proposal = a.clone();
            proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
            proposal.plan = self.target_spec(&proposal.item);
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        if a.pay_window
            && (self.item_has_equipment_activation_target_discount(&a.item)
                || self.item_has_activation_subtype_target_tax(&a.item))
        {
            let mut proposal = a.clone();
            proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
            proposal.plan = self.target_spec(&proposal.item);
            return self.announcement_activation_target_fundable(&proposal, None, false);
        }
        if card.tiered_costs().is_none()
            && !(a.item.kind == StackKind::Spell && card.modal_material_cost().is_some())
        {
            return self.announcement_target_fundable(
                a,
                Some(mode.targets),
                None,
                None,
                None,
                false,
            );
        }
        // A prepaid compact cast cannot waive an unannounced mandatory tier.
        if a.item.kind != StackKind::Spell || !a.pay_window {
            return false;
        }
        let mut proposal = a.clone();
        proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
        proposal.plan = mode.targets;
        proposal
            .cost_options()
            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn shuffle_source_into_owner_library(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let Some(owner) = self.program_players(PlayerSet::SourceOwner, item).next() else {
            return;
        };
        if self.object_ref(source.id) == source.object && self.on_battlefield(source.id) {
            self.move_object(source.id, Zone::Library);
        }
        // CR701.24c requires this shuffle even if the source cannot be moved.
        self.shuffle_library_cards(owner);
    }

    pub(super) fn shuffle_departed_source_into_owner_library(&mut self, item: &SpellView) {
        let Some(movement) = item.source_move.as_ref() else {
            return;
        };
        let cards: Vec<_> = self.departed_source_in_graveyard(item).collect();
        self.shuffle_cards_into_library(movement.owner, &cards);
    }

    pub(super) fn shuffle_discarded_source_into_library(&mut self, item: &SpellView) {
        let discarded = item.source_move.as_deref().and_then(|movement| {
            let object = movement.after;
            let card = &self.state.objects[object.card as usize];
            (movement.origin == Zone::Hand
                && movement.destination == Zone::Graveyard
                && item
                    .source
                    .is_some_and(|source| source.object == movement.before)
                && self.object_ref(object.card) == object
                && card.zone == Zone::Graveyard
                && card.owner == item.controller)
                .then_some(object.card)
        });
        self.shuffle_cards_into_library(item.controller, discarded.as_slice());
    }
    pub(super) fn shuffle_source_and_target_into_libraries(&mut self, item: &SpellView) {
        let mut ids = Vec::new();
        if let Some(source) = item.source
            && self.object_ref(source.id) == source.object
            && self.on_battlefield(source.id)
        {
            ids.push(source.id);
        }
        for bound in &item.targets {
            if self.valid_library_target(item, *bound)
                && let Target::Card(id) = bound.target
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
        self.shuffle_into_owners_libraries(&ids);
    }

    pub(super) fn shuffle_source_and_combat_opponents(&mut self, item: &SpellView) {
        let Some((source, _)) = item.source_identity() else {
            return;
        };
        let mut ids = Vec::new();
        let live;
        let opponents = if self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
        {
            ids.push(source.card);
            live =
                SourceCombatOpponent::capture(source.card, &self.state.blocks, &self.state.objects);
            Some(&live)
        } else {
            item.targeting_lki
                .as_ref()
                .and_then(|facts| facts.source_combat_opponents.as_ref())
        };
        for opponent in opponents.into_iter().flat_map(|rows| rows.iter()) {
            let other = opponent.reference;
            if self.on_battlefield(other.card)
                && self.object_ref(other.card) == other
                && self.is_creature(other.card)
            {
                ids.push(other.card);
            }
        }
        if !ids.is_empty() {
            self.shuffle_into_owners_libraries(&ids);
        }
    }

    pub(super) fn shuffle_into_owners_libraries(&mut self, ids: &[CardId]) {
        self.shuffle_batch(ids, [false; 2]);
    }

    pub(super) fn shuffle_source_and_controller_graveyard(&mut self, item: &SpellView) {
        let mut ids = Vec::new();
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
        {
            ids.push(source.id);
        }
        // A departed source can still be among the graveyard's contents,
        // but a new incarnation on the battlefield does not follow it.
        for (id, object) in self.state.objects.iter().enumerate() {
            if object.zone == Zone::Graveyard && object.owner == item.controller && object.is_card()
            {
                ids.push(id as CardId);
            }
        }
        let mut owners = [false; 2];
        owners[item.controller.index()] = true;
        self.shuffle_batch(&ids, owners);
    }

    fn shuffle_batch(&mut self, ids: &[CardId], mut owners: [bool; 2]) {
        for &id in ids {
            owners[self.state.objects[id as usize].owner.index()] = true;
        }
        let events = self.move_objects_raw(ids, Zone::Library);
        self.finish_zone_events(&events, &[]);
        for player in [Player::P0, Player::P1] {
            if owners[player.index()] {
                self.shuffle_library_cards(player);
            }
        }
    }
    pub(super) fn shuffle_graveyard_targets(
        &mut self,
        item: &SpellView,
        library: crate::cards::ShuffleLibrary,
        cards_group: u16,
    ) {
        use crate::cards::ShuffleLibrary;
        let player = match library {
            ShuffleLibrary::Controller => Some(item.controller),
            ShuffleLibrary::Owners => None,
            ShuffleLibrary::Target(group) => {
                let Some(player) = item.targets.iter().find_map(|bound| match bound.target {
                    Target::Player(player) if bound.group == group => Some(player),
                    _ => None,
                }) else {
                    return;
                };
                Some(player)
            }
        };
        let mut seen = linear::IdSet::default();
        let mut ids = Vec::new();
        for bound in item
            .targets
            .iter()
            .filter(|bound| bound.group == cards_group)
        {
            let Some(reference) = bound.object else {
                continue;
            };
            if !self.same_target_object(*bound) {
                continue;
            }
            let object = &self.state.objects[reference.card as usize];
            if object.zone == Zone::Graveyard
                && object.is_card()
                && player.is_none_or(|owner| object.owner == owner)
                && seen.insert(linear::identity(bound.object))
            {
                ids.push(reference.card);
            }
        }
        if let Some(player) = player {
            self.shuffle_cards_into_library(player, &ids);
        } else {
            self.shuffle_into_owners_libraries(&ids);
        }
    }

    pub(super) fn shuffle_graveyard_into_library_count(
        &mut self,
        player: Player,
        excluded_kinds: u16,
    ) {
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Graveyard
                    && object.owner == player
                    && object.is_card()
                    && self.current_kinds(*id as CardId) & excluded_kinds == 0
            })
            .map(|(id, _)| id as CardId)
            .collect();
        let events = self.shuffle_cards_into_library(player, &ids);
        let count = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Library)
            .count();
        self.state.active_resolution_mut().moved_count =
            Some(u64::try_from(count).capacity("shuffled card count exhausted"));
    }

    pub(super) fn shuffle_owned_zones_into_libraries(
        &mut self,
        players: impl Iterator<Item = Player>,
        include_hands: bool,
    ) {
        let players = players.collect::<Vec<_>>();
        let cards: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                ((object.zone == Zone::Graveyard || include_hands && object.zone == Zone::Hand)
                    && object.is_card()
                    && players.contains(&object.owner))
                .then_some(id as CardId)
            })
            .collect();
        let events = self.move_objects_raw(&cards, Zone::Library);
        for player in players {
            self.shuffle_library_cards(player);
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn shuffle_cards_into_library(
        &mut self,
        player: Player,
        ids: &[CardId],
    ) -> Vec<ZoneChange> {
        let events = self.move_objects_raw(ids, Zone::Library);
        self.finish_zone_events(&events, &[]);
        // Shuffle even when no card arrives.
        self.shuffle_library_cards(player);
        events
    }

    pub(super) fn shuffle_target_into_library(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        for bound in &item.targets {
            if !self.valid_library_target(item, *bound) {
                continue;
            }
            let object = bound.object.or_rollback("public targeted object");
            let before = self.object_view(object.card);
            let event = self.move_object(object.card, Zone::Library);
            // CR701.24c: replacement of the move does not cancel the shuffle.
            self.shuffle_library_cards(before.owner);
            if event.moved && event.destination == Zone::Library {
                self.state.library_movements.get_or_insert_default().target =
                    Some(TargetLibraryMovement {
                        source: source.object,
                        card: before.card,
                        target_before: object,
                        target_after: event.after,
                        owner: before.owner,
                        destination: LibraryDestination::Shuffle,
                    });
            }
        }
    }
}
