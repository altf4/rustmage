//! Owned non-targeting printed-symbol cost and the cards it actually exiled.
use super::*;
use crate::cards::ChoiceColor;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// The target list was filtered at resolution. Commit one frozen zone batch,
    /// then copy the specified public cards. The copy belongs to
    /// the resolving ability's controller, regardless of its owner's identity.
    fn exile_graveyard_targets_and_copy(
        &mut self,
        item: &SpellView,
        only_exiled: bool,
    ) -> Vec<ObjectRef> {
        let ids: Vec<_> = item
            .targets
            .iter()
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                (self.same_target_object(*bound)
                    && self.state.objects[id as usize].zone == Zone::Graveyard
                    && self.state.objects[id as usize].is_card())
                .then_some(id)
            })
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        self.finish_zone_events(&events, &[]);
        let mut copies = Vec::with_capacity(events.len());
        for event in events {
            if only_exiled && (!event.moved || event.destination != Zone::Exile) {
                continue;
            }
            let Some((original, origin)) = self.public_card_after_copy_instruction(&event) else {
                continue;
            };
            let recipe = self.copiable_recipe(original);
            let copy = self.allocate_card_copy_in_zone(recipe.definition, item.controller, origin);
            self.set_copy_recipe(copy, recipe);
            copies.push(copy);
        }
        copies
    }

    fn public_card_after_copy_instruction(&self, event: &ZoneChange) -> Option<(ObjectRef, Zone)> {
        let original = event.after;
        let card = &self.state.objects[original.card as usize];
        (self.object_ref(original.card) == original
            && card.is_card()
            && matches!(card.zone, Zone::Graveyard | Zone::Exile | Zone::Command)
            && !self.exiled_face_down(original))
        .then_some((original, card.zone))
    }

    pub(super) fn exile_targets_copy_offer_free_cast(&mut self, item: &SpellView) -> bool {
        let copies = self.exile_graveyard_targets_and_copy(item, false);
        if copies.is_empty() {
            return false;
        }
        self.offer_exact_free_casts(item.controller, copies, Zone::Exile, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .casts_remaining = None;
        true
    }

    pub(super) fn exile_targets_copy_free_with_budget(
        &mut self,
        item: &SpellView,
        mana_value: u64,
    ) -> bool {
        let remaining = self.exile_graveyard_targets_and_copy(item, true);
        if remaining.is_empty() {
            return false;
        }
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: None,
            pending_cast: None,
            remaining_mana_value: Some(mana_value),
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            allow_lands: false,
            player: item.controller,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
        true
    }
    pub(super) fn exile_targets_copy_offer_paid_cast(
        &mut self,
        item: &SpellView,
        casts_remaining: Option<u16>,
    ) -> bool {
        let remaining = self.exile_graveyard_targets_and_copy(item, true);
        if remaining.is_empty() {
            return false;
        }
        self.offer_cards_paid_cast(item.controller, Zone::Exile, remaining, casts_remaining);
        true
    }

    // CR707.12: the copy instruction does not depend on a successful exile.
    // Find the exact tracked object in the public zone where it actually wound up.
    fn exile_exact_target_for_copy(
        &mut self,
        item: &SpellView,
        link: bool,
    ) -> Option<(ObjectRef, Zone)> {
        let [bound] = item.targets.as_slice() else {
            return None;
        };
        let Target::Card(id) = bound.target else {
            return None;
        };
        let target = &self.state.objects[id as usize];
        if !self.same_target_object(*bound) || target.zone != Zone::Graveyard || !target.is_card() {
            return None;
        }
        let event = self.move_object_raw(id, Zone::Exile);
        if link {
            self.remember_linked_exile_events(item, std::slice::from_ref(&event));
        }
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
        self.public_card_after_copy_instruction(&event)
    }

    pub(super) fn exile_target_for_linked_copy(&mut self, item: &SpellView) {
        let tracked = self.exile_exact_target_for_copy(item, true);
        self.state.active_resolution_mut().remembered_objects =
            tracked.map(|(original, _)| vec![original].into());
    }
    pub(super) fn copy_remembered_card_may_cast(
        &mut self,
        item: &SpellView,
        alternative: Option<ManaCost>,
    ) -> bool {
        let Some(original) = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .as_ref()
            .and_then(|objects| objects.first())
            .copied()
        else {
            return false;
        };
        let zone = self.state.objects[original.card as usize].zone;
        if self.object_ref(original.card) != original
            || !matches!(zone, Zone::Graveyard | Zone::Exile | Zone::Command)
        {
            return false;
        }
        self.offer_copy_at_cost(item.controller, original, zone, alternative);
        true
    }
    fn offer_copy_at_cost(
        &mut self,
        player: Player,
        original: ObjectRef,
        origin: Zone,
        alternative: Option<ManaCost>,
    ) {
        let recipe = self.copiable_recipe(original);
        let copy = self.allocate_card_copy_in_zone(recipe.definition, player, origin);
        self.set_copy_recipe(copy, recipe);
        if let Some(cost) = alternative {
            self.offer_exact_free_cast(player, copy, origin, None);
            self.state
                .resolution_free_casts
                .as_mut()
                .or_rollback("suspended cast")
                .alternative_cost = Some(cost);
        } else {
            self.offer_cards_paid_cast(player, origin, vec![copy], Some(1));
        }
    }
    pub(super) fn exile_target_copy_offer_paid_cast(&mut self, item: &SpellView) -> bool {
        let Some((original, origin)) = self.exile_exact_target_for_copy(item, false) else {
            return false;
        };
        self.offer_copy_at_cost(item.controller, original, origin, None);
        true
    }

    pub(super) fn exile_target_copy_offer_free_cast(&mut self, item: &SpellView) -> bool {
        let Some((original, origin)) = self.exile_exact_target_for_copy(item, false) else {
            return false;
        };
        let recipe = self.copiable_recipe(original);
        let copy = self.allocate_card_copy_in_zone(recipe.definition, item.controller, origin);
        self.set_copy_recipe(copy, recipe);
        self.offer_exact_free_cast(item.controller, copy, origin, None);
        true
    }

    pub(super) fn exile_target_copy_offer_repeated_free_cast(
        &mut self,
        item: &SpellView,
        value: crate::cards::StatValue,
    ) -> bool {
        let count = u16::try_from(
            self.stat_value(
                value,
                item.source.or_rollback("resolving spell source").object,
                item.controller,
            )
            .max(0),
        )
        .capacity("repeated card-copy count exhausted");
        let Some((original, origin)) = self.exile_exact_target_for_copy(item, false) else {
            return false;
        };
        if count == 0 {
            return false;
        }
        let recipe = self.copiable_recipe(original);
        let remaining = (0..count)
            .map(|_| {
                let copy =
                    self.allocate_card_copy_in_zone(recipe.definition, item.controller, origin);
                self.set_copy_recipe(copy, recipe);
                copy
            })
            .collect();
        self.offer_repeated_exact_free_casts(item.controller, remaining, origin);
        true
    }

    pub(super) fn graveyard_symbol_total(&self, cards: &[ObjectRef], color: ChoiceColor) -> u128 {
        cards
            .iter()
            .map(|r| {
                u128::from(
                    self.state.objects[r.card as usize]
                        .card
                        .mana_symbols_of_color(color),
                )
            })
            .sum()
    }
    pub(super) fn graveyard_symbol_selection_complete(&self) -> bool {
        let Some(a) = &self.state.announcing else {
            return false;
        };
        let Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardSymbols { color, minimum },
            ..
        }) = a.additional_cost()
        else {
            return false;
        };
        let selected = a
            .additional_group
            .as_deref()
            .map_or(&[][..], |v| v.as_slice());
        self.graveyard_symbol_total(selected, color) >= u128::from(minimum)
            && self.can_fund_symbol_cost_group(
                self.funding_goal(a),
                self.purpose_for_item(&a.item),
                match a.additional_cost() {
                    Some(value) => value,
                    None => return false,
                },
                match a.item.source {
                    Some(value) => value,
                    None => return false,
                }
                .object,
                selected,
            )
    }
    pub(super) fn finish_graveyard_symbol_cost(&mut self) {
        let a = self.state.active_announcement_mut();
        a.additional = a.additional_group.as_ref().and_then(|v| v.last().copied());
        self.state.pending = Pending::PayCosts {
            player: a.item.controller,
        };
        self.resume_cast_cost_selection();
    }
    pub(super) fn copy_paid_exiled_cards_free(
        &mut self,
        item: &SpellView,
        maximum_casts: u16,
    ) -> bool {
        let definitions = item
            .exiled_symbol_cards
            .as_ref()
            .into_iter()
            .flat_map(|v| v.iter())
            .filter_map(|r| {
                (self.object_ref(r.card) == *r
                    && self.state.objects[r.card as usize].zone == Zone::Exile)
                    .then_some(self.state.objects[r.card as usize].card)
            })
            .collect::<Vec<_>>();
        if definitions.is_empty() {
            return false;
        }
        let remaining = definitions
            .into_iter()
            .map(|card| self.allocate_card_copy(card, item.controller))
            .collect();
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: Some(maximum_casts),
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            allow_lands: false,
            player: item.controller,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
        true
    }
}
