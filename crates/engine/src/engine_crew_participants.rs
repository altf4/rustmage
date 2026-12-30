//! Committed Crew/Saddle contribution events retain post-tap effective abilities.
use super::ability_world::CharacteristicWorld;
use super::*;

pub(super) fn remember_paid_contributors(history: &mut Vec<ObjectRef>, contributors: &[ObjectRef]) {
    let mut seen = linear::IdSet::objects(history);
    for &contributor in contributors {
        if seen.insert(linear::identity(Some(contributor))) {
            history
                .try_reserve(1)
                .capacity("Crew or Saddle history capacity exhausted");
            history.push(contributor);
        }
    }
}

fn observes_contribution(event: TriggerCondition, saddle: bool) -> bool {
    event == TriggerCondition::SelfCrewsOrSaddles
        || (!saddle && event == TriggerCondition::SelfCrewsVehicle)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn capture_crew_saddle_participants(
        &self,
        selected: &[ObjectRef],
        saddle: bool,
    ) -> Vec<(ObjectView, Option<AttachmentTriggerView>)> {
        let has_event = |id| {
            self.has_trigger(id, |ability| {
                observes_contribution(ability.condition.event(), saddle)
            })
        };
        let mut ids: Vec<_> = selected
            .iter()
            .filter(|object| has_event(object.card))
            .map(|object| object.card)
            .collect();
        let members = linear::IdSet::objects(selected);
        let mut seen = linear::card_ids(&ids);
        // CR603.10 uses post-event characteristics. A participant can have a
        // real trigger granted by an attachment; freeze its effective post-tap
        // availability and grant origin before later costs or responses change it.
        for &id in &self.state.attachment_sources {
            if has_event(id)
                && seen.insert(id)
                && self
                    .attachment_recipient(id)
                    .is_some_and(|recipient| members.contains(linear::identity(Some(recipient))))
            {
                ids.push(id);
            }
        }
        self.indexed_trigger_sources(&ids)
            .into_iter()
            .filter(|(source, _)| members.contains(linear::identity(Some(source.reference))))
            .filter(|(source, grant)| {
                source
                    .trigger_templates_from(grant.as_ref())
                    .any(|(_, ability)| observes_contribution(ability.condition.event(), saddle))
            })
            .collect()
    }

    pub(super) fn tap_crew_saddle_participants(
        &mut self,
        actor: Player,
        source: StackSourceView,
        selected: &[ObjectRef],
        saddle: bool,
    ) {
        if selected.is_empty() {
            return;
        }
        self.tap_objects_as(actor, &selected.iter().map(|r| r.card).collect::<Vec<_>>());
        // Paying an inherited ability still taps its contributors. The
        // pilots' triggers specifically require a Vehicle or a Mount, so
        // check the recipient's types, not the donor's printed definition.
        let recipient = source.object;
        let subtype = if saddle { "Mount" } else { "Vehicle" };
        if !self.crew_saddle_subject_matches(recipient, subtype, source.facts.has_subtype(subtype))
        {
            return;
        }
        for (source, grant) in self.capture_crew_saddle_participants(selected, saddle) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if observes_contribution(ability.condition.event(), saddle)
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    // This is the exact non-targeted permanent whose activation
                    // was paid for, not the contributor and not an announced target.
                    self.state.pending_trigger_mut().entering_object = Some(recipient);
                }
            }
        }
    }
}
