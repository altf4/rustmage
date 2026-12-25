//! Public day/night designation and immediate bound-face changes (CR 502.2, 702.145, 732).
use super::*;
use crate::cards::{DayNight, PERMANENT_KINDS};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_bound_source(&mut self, id: CardId) {
        if self.state.objects[id as usize].card.bound_face().is_some() {
            let sources = self.state.bound_sources.get_or_insert_default();
            if !sources.contains(&id) {
                sources.push(id);
            }
        }
    }

    pub(super) fn forget_bound_source(&mut self, id: CardId) {
        if let Some(sources) = &mut self.state.bound_sources {
            sources.retain(|candidate| *candidate != id);
            if sources.is_empty() {
                self.state.bound_sources = None;
            }
        }
    }

    pub(super) fn live_bound_face(&self, id: CardId) -> Option<DayNight> {
        let bound = self.state.objects[id as usize].card.bound_face()?;
        (self.on_battlefield(id) && self.printed_abilities_available(id)).then_some(bound)
    }

    pub(super) fn become_day_night(&mut self, designation: DayNight) {
        let previous = self.state.day_night.replace(designation);
        self.sync_bound_faces();
        if previous.is_some_and(|old| old != designation) {
            if let Some(batch) = &mut self.state.transform_choices {
                batch.day_changed = true;
            } else {
                self.day_night_changed_triggers();
            }
        }
    }
    pub(super) fn day_night_changed_triggers(&mut self) {
        let observers = self.indexed_trigger_sources(&self.state.step_sources);
        for (source, grant) in observers {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::DayNightChanged {
                    self.queue_trigger_from(&source, index, grant.map(Box::new));
                }
            }
        }
    }

    pub(super) fn update_day_night_at_untap(&mut self, previous_active_casts: Option<u64>) {
        // Phasing happens first. A phased-in daybound or nightbound permanent may
        // establish the designation before the turn's normal day/night check.
        self.sync_bound_faces();
        if let Some(batch) = &mut self.state.transform_choices {
            batch.resume = faces::TransformResume::UntapDesignation(previous_active_casts);
        } else {
            self.finish_untap_designation(previous_active_casts);
        }
    }
    pub(super) fn finish_untap_designation(&mut self, previous_active_casts: Option<u64>) {
        match (self.state.day_night, previous_active_casts) {
            (Some(DayNight::Day), Some(0)) => self.become_day_night(DayNight::Night),
            (Some(DayNight::Night), Some(2..)) => self.become_day_night(DayNight::Day),
            _ => (),
        }
        if let Some(batch) = &mut self.state.transform_choices {
            batch.resume = faces::TransformResume::UntapPermanents;
        } else {
            self.finish_untap_after_transforms();
        }
    }

    pub(super) fn sync_bound_faces(&mut self) {
        let Some(sources) = &self.state.bound_sources else {
            return;
        };
        let designation = if let Some(current) = self.state.day_night {
            current
        } else {
            // Front and back may enter simultaneously. Day takes precedence even
            // when the front is an untransformable single-faced copy.
            let mut initial = None;
            for &id in sources.iter() {
                if let Some(bound) = self.live_bound_face(id) {
                    initial = Some(bound);
                    if bound == DayNight::Day {
                        break;
                    }
                }
            }
            let Some(initial) = initial else {
                return;
            };
            self.state.day_night = Some(initial);
            initial
        };
        let mut changes = Vec::new();
        for &id in sources.iter() {
            let bound = self.state.objects[id as usize].card.bound_face();
            if bound.is_none() || bound == Some(designation) || self.live_bound_face(id).is_none() {
                continue;
            }
            let object = self.object_ref(id);
            // A granted/copied bound ability acts only on its specified physical side.
            if let CopyFaces::Double { back_up, .. } = self.physical_copy_faces(object)
                && back_up == (designation == DayNight::Day)
                && self.permanent_transform_face(object).is_some()
            {
                changes.push(object);
            }
        }
        if !changes.is_empty() {
            self.transform_eligible_batch(&changes, true);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl entries::EntryMove {
    pub(super) fn establishes_day_on_entry(
        &self,
        preview: impl FnOnce(&Self) -> Option<ObjectView>,
    ) -> bool {
        !self.skipped
            && self.destination == Zone::Battlefield
            && self.face_down.is_none()
            && self
                .intrinsic_entry_card()
                .is_some_and(Card::establishes_day_as_enters)
            && preview(&self.replacement_preview())
                .is_none_or(|view| view.printed_abilities_available())
    }

    pub(super) fn apply_daybound_entry(
        &mut self,
        designation: Option<DayNight>,
        represented_by_card: bool,
        has_abilities: impl FnOnce(&Self) -> bool,
    ) {
        let movement = self;
        if designation != Some(DayNight::Night)
            || movement.destination != Zone::Battlefield
            || movement.skipped
            || movement.face_down.is_some()
            || movement.intrinsic_entry_card().and_then(Card::bound_face) != Some(DayNight::Day)
        {
            return;
        }
        let copied = movement
            .copy_preparation
            .as_ref()
            .and_then(|copy| copy.recipe);
        let physical = movement
            .copy_preparation
            .as_ref()
            .and_then(|copy| copy.entering_face)
            .or_else(|| movement.source_before.as_ref().map(|before| before.card))
            .unwrap_or(movement.before.card);
        // CR 702.145b applies only to a permanent represented by a double-faced card.
        // Copies enter front face up and may transform immediately after entry.
        if !represented_by_card || physical.face_parent().is_some() {
            return;
        }
        let Some(back) = physical.back_face() else {
            return;
        };
        if !has_abilities(movement) {
            return;
        }
        if back.kind_mask() & PERMANENT_KINDS == 0 {
            // CR 701.27j and 712.11b: a resolving spell goes to the graveyard;
            // a card entering from another zone stays where it was.
            if movement.before.zone == Zone::Stack {
                movement.destination = Zone::Graveyard;
            } else {
                movement.skipped = true;
            }
        } else if copied.is_some() {
            // An as-entry copy effect continues to set the new permanent's
            // characteristics on either face. Turn only its underlying card.
            movement
                .copy_preparation
                .as_mut()
                .or_rollback("copy preparation")
                .entering_face = Some(back);
        } else {
            movement.project_printed_face(back);
            if !back.enchants_player() {
                movement.player_attachment = None;
            }
            if back.aura().is_none() {
                movement.attachment = None;
            }
        }
    }
}
