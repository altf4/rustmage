//! Copiable immutable activation templates with exact linked-acquisition identity.
use super::*;
use crate::cards::RetainedCopyActivation;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn linked_activation_cohort(&self) -> Option<u64> {
        self.acquired_link_cohort.or(self.borrowed_slot)
    }

    pub(super) fn is_retained_copy_activation(&self) -> bool {
        if self.borrowed_slot.is_some() {
            return false;
        }
        let StackKind::ActivatedAbility { ability } = self.kind else {
            return false;
        };
        self.source_copy_recipe
            .as_ref()
            .and_then(|r| r.exceptions.retained_activation)
            .is_some_and(|retained| {
                retained.ability == ability
                    && self.source.is_some_and(|s| s.card == retained.definition)
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn retained_link_origin(&self, source: ObjectRef) -> Option<u64> {
        self.temporary_copy_row(source)
            .and_then(|row| row.active().value.retained_link_origin)
            .map_or_else(
                || self.copy_ability_origin(source),
                |origin| origin.ability_origin,
            )
    }
    #[cfg(feature = "test-support")]
    pub(super) fn linked_exile_for_origin(
        &self,
        source: ObjectRef,
        origin: Option<u64>,
    ) -> Vec<ObjectRef> {
        self.linked_exile_for_cohort(source, origin, None)
    }

    pub(super) fn linked_exile_for_cohort(
        &self,
        source: ObjectRef,
        origin: Option<u64>,
        cohort: Option<u64>,
    ) -> Vec<ObjectRef> {
        self.iter_linked_exile_for_cohort(source, origin, cohort)
            .collect()
    }

    pub(super) fn has_linked_exile_for_cohort(
        &self,
        source: ObjectRef,
        origin: Option<u64>,
        cohort: Option<u64>,
    ) -> bool {
        self.iter_linked_exile_for_cohort(source, origin, cohort)
            .next()
            .is_some()
    }

    pub(super) fn iter_linked_exile_for_cohort(
        &self,
        source: ObjectRef,
        origin: Option<u64>,
        cohort: Option<u64>,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .linked_choices
            .iter()
            .flat_map(|state| &state.links)
            .filter_map(move |link| {
                (link.source == source
                    && link.ability_origin == origin
                    && link.acquired_link_cohort == cohort
                    && self.object_ref(link.exiled.card) == link.exiled
                    && self.state.objects[link.exiled.card as usize].zone == Zone::Exile)
                    .then_some(link.exiled)
            })
    }
    fn retained_copy_template(&self, source: ObjectRef) -> Option<RetainedCopyActivation> {
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return None;
        }
        self.copy_recipe(source)?.exceptions.retained_activation
    }
    pub(super) fn visit_retained_copy_activation(
        &self,
        id: CardId,
        actor: Player,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let source = self.object_ref(id);
        let Some(template) = self.retained_copy_template(source) else {
            return false;
        };
        let rules = template.definition.activation(template.ability);
        assert!(
            matches!(
                rules.origin,
                ActivationOrigin::Battlefield | ActivationOrigin::BattlefieldBottomLibrary
            ) && !rules.once_per_turn
                && !rules.exhaust
                && rules.mana_production().is_none(),
            "unsupported retained activation lifecycle"
        );
        if self.nonmana_actions_prohibited()
            || ability_evaluation::enchanted_nonmana_nonloyalty_prohibited(self, actor)
            || self.state.objects[id as usize].controller != actor
            || ability_world::CharacteristicWorld::activation_prohibited(self, actor, id)
            || ability_world::CharacteristicWorld::attached_nonmana_activation_prohibited(self, id)
            || self.named_activation_prohibited(id)
            || !self.printed_abilities_available(id)
            || !self.activation_guard_available(rules.guard, id, actor)
        {
            return false;
        }
        let readiness = self.activation_readiness(actor, rules);
        if activations::pure_loyalty_placement_prohibited(self, actor, source, &readiness)
            || !Self::object_activation_available_with_kinds(
                self,
                id,
                &self.state.objects[id as usize],
                self.counter_amounts(id),
                self.current_kinds(id),
                self.state.players[actor.index()].life,
                &readiness,
                usize::from(template.ability),
                actor,
                self.loyalty_timing(id, rules, actor, sorcery),
            )
        {
            return false;
        }
        let packet = self.retained_copy_activation_packet(source, template);
        (rules.declares_target_value_x()
            || self.item_targets_available(&packet, self.target_spec(&packet)))
            && self.initial_activation_packet_target_fundable(&packet, &Counters::default())
            && emit(Action::AnnounceRetainedCopyAbility { source })
    }
    pub(super) fn announce_retained_copy_ability(&mut self, source: ObjectRef) {
        let template = self
            .retained_copy_template(source)
            .or_rollback("retained copy template");
        let mut item = self.retained_copy_activation_packet(source, template);
        self.state.passes = 0;
        item.id = self.next_stack_id();
        self.open_payment_announcement(item, Counters::default(), None);
    }
    fn retained_copy_activation_packet(
        &self,
        source: ObjectRef,
        template: RetainedCopyActivation,
    ) -> SpellView {
        let actor = self.state.objects[source.card as usize].controller;
        let mut item = self.activation_packet(actor, source.card, template.ability);
        item.set_source_definition(template.definition);
        item.source_ability_origin = self.retained_link_origin(source);
        item.source_transform = None;
        item.attachment_trigger = None;
        self.bind_activation_source_quantities(
            &mut item,
            template.definition.activation(template.ability).program,
        );
        item
    }
    pub(super) fn copy_source_from_linked_exile(&mut self, item: &SpellView, base: (i16, i16)) {
        let Some(source) = item.source else { return };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return;
        }
        let Some(target) = item.targets.iter().find_map(|bound| {
            self.same_target_object(*bound)
                .then_some(bound.object)
                .flatten()
        }) else {
            return;
        };
        let object = &self.state.objects[target.card as usize];
        if object.zone != Zone::Exile
            || !object.is_card()
            || !object.card.is_creature()
            || !self.linked_exile_for_item(item).contains(&target)
        {
            return;
        }
        let recipe = CopyRecipe::new(object.card).with_exceptions(CopyExceptions {
            base: Some(base),
            ..CopyExceptions::NONE
        });
        self.apply_source_copy_retaining_activation(
            item,
            recipe,
            CopyDeadline::WhileSource {
                source: source.object,
            },
            Some(temporary_copy::RetainedActivationOrigin {
                ability_origin: item.source_ability_origin,
            }),
        );
    }
    pub(super) fn copy_source_from_graveyard_retaining_activation(
        &mut self,
        item: &SpellView,
        blueprint_group: u16,
        overrides: CopyOverrides,
    ) {
        let Some(blueprint) = item.targets.iter().find_map(|bound| {
            (bound.group == blueprint_group && self.same_target_object(*bound))
                .then_some(bound.object)
                .flatten()
        }) else {
            return;
        };
        let object = &self.state.objects[blueprint.card as usize];
        if object.zone != Zone::Graveyard
            || object.owner != item.controller
            || !object.is_card()
            || !object.card.is_creature()
        {
            return;
        }
        let recipe = CopyRecipe {
            overrides: Some(overrides),
            ..CopyRecipe::new(object.card)
        };
        self.apply_source_copy_retaining_activation(item, recipe, CopyDeadline::Permanent, None);
    }
    fn apply_source_copy_retaining_activation(
        &mut self,
        item: &SpellView,
        recipe: CopyRecipe,
        deadline: CopyDeadline,
        link_origin: Option<temporary_copy::RetainedActivationOrigin>,
    ) {
        let Some(source) = item.source else { return };
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return;
        };
        let recipe = recipe.with_exceptions(CopyExceptions {
            retained_activation: Some(RetainedCopyActivation {
                definition: source.card,
                ability,
            }),
            ..CopyExceptions::NONE
        });
        self.apply_temporary_copy(source.object, recipe, deadline);
        if let Some(origin) = link_origin
            && let Some(row) = self
                .state
                .temporary_copies
                .as_mut()
                .and_then(|rows| rows.iter_mut().find(|r| r.object == source.object))
        {
            row.layers
                .last_mut()
                .or_rollback("layers")
                .value
                .retained_link_origin = Some(origin);
        }
    }
}
