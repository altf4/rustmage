//! Actual battlefield-to-owner-hand events use pre-whole-event observer facts.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn freeze_returned_hand_observers(&self) -> Option<std::sync::Arc<[ObjectView]>> {
        let sources: Vec<_> = self
            .state
            .death_sources
            .iter()
            .filter(|&&id| {
                self.has_trigger(id, |a| {
                    matches!(
                        a.condition.event(),
                        TriggerCondition::OtherControlledNonlandReturnedToOwnersHand
                            | TriggerCondition::NoncreaturePermanentsReturnedToHand
                    )
                })
            })
            .map(|&id| self.object_view(id))
            .collect();
        (!sources.is_empty()).then(|| sources.into())
    }
    pub(super) fn returned_hand_triggers(&mut self, events: &[ZoneChange]) {
        let mut seen_batch = Vec::new();
        for event in events {
            if !event.moved
                || event.before.zone != Zone::Battlefield
                || event.destination != Zone::Hand
            {
                continue;
            }
            let Some(sources) = &event.returned_hand_observers else {
                continue;
            };
            for source in sources.iter() {
                for (index, ability) in source.trigger_templates() {
                    match ability.condition.event() {
                        TriggerCondition::OtherControlledNonlandReturnedToOwnersHand
                            if event.before.kinds & 2 == 0
                                && source.reference != event.before.reference
                                && source.controller == event.before.controller => {}
                        TriggerCondition::NoncreaturePermanentsReturnedToHand
                            if event.before.kinds & 1 == 0 =>
                        {
                            let key = (source.reference, index);
                            if seen_batch.contains(&key) {
                                continue;
                            }
                            seen_batch.push(key);
                        }
                        _ => continue,
                    }
                    self.queue_zone_trigger_from(source, index, event, None);
                }
            }
        }
    }
}
