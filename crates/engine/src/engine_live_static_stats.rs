//! Sparse live source clauses use current earlier-layer facts and a shared timestamp clock.
use super::*;
use crate::cards::LiveStaticEffect;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LiveStaticSourceView {
    pub source: ObjectRef,
    pub timestamp: u64,
    /// Immutable catalogue data; independent of every game/parent allocation.
    pub effects: &'static [LiveStaticEffect],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_live_static_source(&mut self, id: CardId) {
        let effects = self.state.objects[id as usize].card.live_static_effects();
        self.register_live_static_effects(id, effects);
    }
    fn register_live_static_effects(&mut self, id: CardId, effects: &'static [LiveStaticEffect]) {
        if effects.is_empty() {
            return;
        }
        let source = self.object_ref(id);
        if self
            .state
            .roles
            .as_ref()
            .is_some_and(|r| r.live_static.iter().any(|e| e.source == source))
        {
            return;
        }
        let timestamp = self.static_source_timestamp(source);
        self.state
            .roles
            .get_or_insert_with(Default::default)
            .live_static
            .push(LiveStaticSourceView {
                source,
                timestamp,
                effects,
            });
    }
    pub(super) fn forget_live_static_source(&mut self, source: ObjectRef) {
        if let Some(r) = &mut self.state.roles {
            r.live_static.retain(|e| e.source != source);
        }
    }
    pub(super) fn retimestamp_live_static_source(&mut self, source: ObjectRef) {
        if self.temporary_copy_row(source).is_some() {
            self.assign_static_source_timestamp(source);
            return;
        }
        let recorded = self.state.roles.as_ref().is_some_and(|r| {
            r.ability_timestamps
                .iter()
                .any(|entry| entry.source == source)
        });
        if !recorded
            && self.state.attachment_sources.iter().any(|&id| {
                let aura = &self.state.objects[id as usize];
                aura.attached_to == Some(source)
                    && aura.card.static_ability_groups().iter().any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_)
                                    | crate::cards::StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
                            )
                        })
                    })
            })
        {
            // An otherwise untracked permanent can acquire a timestamped static ability
            // from an attachment before it receives a new object timestamp.
            self.state
                .roles
                .get_or_insert_default()
                .ability_timestamps
                .push(ability_timeline::AbilitySourceTimestampView {
                    source,
                    timestamp: 0,
                });
        }
        if !self.state.roles.as_ref().is_some_and(|r| {
            r.live_static.iter().any(|e| e.source == source)
                || r.ability_timestamps.iter().any(|e| e.source == source)
        }) && !self
            .state
            .self_granted_abilities
            .as_ref()
            .is_some_and(|rows| rows.iter().any(|row| row.recipient == source))
        {
            return;
        }
        self.assign_static_source_timestamp(source);
    }

    pub(super) fn live_static_forbids_block(&self, blocker: CardId, attacker: CardId) -> bool {
        self.characteristic_query()
            .live_static_forbids_block(blocker, attacker)
    }
}
