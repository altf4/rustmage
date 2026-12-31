//! Opt-in entrant copy facts and post-entry continuous effects on exact results.
use super::*;
use crate::cards::AnimationSpec;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn bind_entering_copy(&mut self, entering: &ObjectView, program: &[Instruction]) {
        if program.iter().any(|i| {
            i.copies_subject(Subject::Entering)
                || matches!(
                    i,
                    Instruction::CopyEnteringPermanentThenAnimate(_)
                        | Instruction::CopyEnteringWithEquipDiscount(_)
                        | Instruction::FlipUntilLossCopyEnteringCreature { .. }
                        | Instruction::CreateHastyEnteringCreatureCopyNextEndExile { .. }
                        | Instruction::CopyEnteringOnSourceUntilEndKeepingName
                )
        }) {
            self.bind_permanent_copy_event(entering.reference);
        }
    }
    pub(super) fn bind_permanent_copy_event(&mut self, object: ObjectRef) {
        let recipe = self.copiable_recipe(object);
        self.state
            .pending_trigger_mut()
            .set_event_object(EventObjectView {
                object,
                facts: EventObjectFacts::Copiable(recipe),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
    }

    fn event_permanent_copy_recipe(&self, item: &SpellView) -> Option<CopyRecipe> {
        let event = item.event_object.as_ref()?;
        let EventObjectFacts::Copiable(saved) = event.facts else {
            return None;
        };
        Some(
            if self.on_battlefield(event.object.card)
                && self.object_ref(event.object.card) == event.object
            {
                self.copiable_recipe(event.object)
            } else {
                saved
            },
        )
    }

    fn entering_copy_recipe(&self, item: &SpellView) -> CopyRecipe {
        self.event_permanent_copy_recipe(item)
            .or_rollback("copiable entrant facts")
    }

    pub(super) fn create_event_permanent_copy(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
    ) {
        if let Some(recipe) = self.event_permanent_copy_recipe(item) {
            self.stage_copy_creation(item.controller, recipe.with_exceptions(exceptions), 1);
        }
    }
    pub(super) fn copy_entering_on_source_until_end_keeping_name(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let mut recipe = self.entering_copy_recipe(item);
        recipe.overrides = Some(CopyOverrides {
            name: Some(item.trigger_definition().name()),
            legendary: Some(true),
            ..recipe.overrides.unwrap_or(CopyOverrides::NONE)
        });
        self.apply_temporary_copy(source.object, recipe, CopyDeadline::EndOfTurn);
    }

    pub(super) fn copy_entering_then_animate(&mut self, item: &SpellView, spec: AnimationSpec) {
        self.stage_copy_creation_inner(
            item.controller,
            self.entering_copy_recipe(item),
            1,
            replacements::TokenCompletion::AnimateNoncreatures(spec),
        );
    }
    pub(super) fn flip_until_loss_copy_entering_creature(
        &mut self,
        item: &SpellView,
        ability: u16,
    ) {
        let recipe = self.entering_copy_recipe(item);
        let amount = self.count_consecutive_coin_wins(item.controller);
        if amount != 0 {
            self.stage_hasty_entrant_copies_to_exile(item, recipe, amount, ability);
        }
    }

    pub(super) fn create_hasty_entrant_copy_to_exile(&mut self, item: &SpellView, ability: u16) {
        self.stage_hasty_entrant_copies_to_exile(item, self.entering_copy_recipe(item), 1, ability);
    }

    fn stage_hasty_entrant_copies_to_exile(
        &mut self,
        item: &SpellView,
        recipe: CopyRecipe,
        amount: u128,
        ability: u16,
    ) {
        self.stage_copy_creation_inner(
            item.controller,
            recipe,
            amount,
            replacements::TokenCompletion::TemporaryTokens(Box::new(
                temporary_tokens::TokenInstructions {
                    item: item.clone(),
                    keywords: Keywords::HASTE,
                    permanent_keywords: true,
                    death_trigger: None,
                    post_entry_counters_from_source: None,
                    attack: temporary_tokens::TokenAttack::None,
                    cleanup: temporary_tokens::TokenCleanup::NextEndStepExile { ability },
                },
            )),
        );
    }

    pub(super) fn copy_entering_with_equip_discount(&mut self, item: &SpellView, generic: u32) {
        let recipe = self
            .entering_copy_recipe(item)
            .with_exceptions(CopyExceptions {
                equip_generic_reduction: generic,
                ..CopyExceptions::NONE
            });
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
                    post_entry_counters_from_source: None,
                    attack: temporary_tokens::TokenAttack::None,
                    cleanup: temporary_tokens::TokenCleanup::NextUpkeepSacrifice,
                },
            )),
        );
    }
    pub(super) fn animate_created_noncreatures(
        &mut self,
        created: &[ObjectRef],
        spec: AnimationSpec,
    ) {
        for &object in created {
            if self.on_battlefield(object.card)
                && self.object_ref(object.card) == object
                && !self.is_creature(object.card)
            {
                self.change_object_form(
                    object,
                    spec,
                    characteristic_layers::AnimationTypeMode::AddCreature,
                );
            }
        }
    }
}
