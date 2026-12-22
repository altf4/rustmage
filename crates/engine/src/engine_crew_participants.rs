//! Committed Crew/Saddle contribution events retain post-tap effective abilities.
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

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn capture_crew_saddle_participants(
        &self,
        selected: &[ObjectRef],
    ) -> Vec<(ObjectView, Option<AttachmentTriggerView>)> {
        let has_event = |id| {
            self.has_trigger(id, |ability| {
                ability.condition.event() == TriggerCondition::SelfCrewsOrSaddles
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
                    .any(|(_, ability)| {
                        ability.condition.event() == TriggerCondition::SelfCrewsOrSaddles
                    })
            })
            .collect()
    }

    pub(super) fn queue_crew_saddle_participant_triggers(
        &mut self,
        sources: Vec<(ObjectView, Option<AttachmentTriggerView>)>,
        recipient: ObjectRef,
    ) {
        for (source, grant) in sources {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::SelfCrewsOrSaddles
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    // This is the exact non-targeted permanent whose activation
                    // was paid for, not the contributor and not an announced target.
                    self.state
                        .pending_triggers
                        .last_mut()
                        .unwrap()
                        .entering_object = Some(recipient);
                }
            }
        }
    }
}
