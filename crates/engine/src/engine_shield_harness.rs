//! Counter-created protection and noncopiable harness designation helpers.
use super::ability_world::CharacteristicWorld;
use super::zone_replacements::ZoneReplacementKind;
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct DestructionProtection {
    aura: ObjectRef,
    host: ObjectRef,
    sacrifice: Option<(Player, u64)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn remove_shield(&mut self, id: CardId) {
        self.pay_counters(id, &Counters::of(CounterKind::Shield, 1));
    }
    pub(super) fn replace_destruction(
        &mut self,
        id: CardId,
        by_effect: bool,
        protections: &mut Vec<DestructionProtection>,
    ) -> bool {
        if !self.on_battlefield(id) || self.keywords(id).contains(Keywords::INDESTRUCTIBLE) {
            return true;
        }
        let mut choices = Vec::new();
        // Shield counters only replace effect-caused destruction, not lethal damage SBAs.
        if by_effect && self.counter_count(id, CounterKind::Shield) > 0 {
            choices.push(ZoneReplacementKind::DestructionShield);
        }
        if self.surgeon_replaces_destruction(id) {
            choices.push(ZoneReplacementKind::DestructionHeal);
        }
        let host = self.object_ref(id);
        for &source in &self.state.attachment_sources {
            let aura = &self.state.objects[source as usize];
            if aura.zone == Zone::Battlefield
                && aura.attached_to == Some(host)
                && CharacteristicWorld::recipe(self, source)
                    .definition
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(fragment, StaticAbilityFragment::SacrificeToProtectAttached)
                        })
                    })
                && self.continuous_fragment_available(source, |fragment| {
                    matches!(fragment, StaticAbilityFragment::SacrificeToProtectAttached)
                })
            {
                choices.push(ZoneReplacementKind::SacrificeAttachment {
                    source: self.object_ref(source),
                });
            }
        }
        let replacement = match choices.as_slice() {
            [] => return false,
            [only] => *only,
            _ => self.choose_destruction_replacement(id, choices),
        };
        match replacement {
            ZoneReplacementKind::DestructionShield => self.remove_shield(id),
            ZoneReplacementKind::DestructionHeal => self.replace_destruction_with_healing(id),
            ZoneReplacementKind::SacrificeAttachment { source: aura } => {
                // The replacement modifies the original destruction event.
                // Lethal-damage SBAs have no spell or ability as their cause.
                let controller = self.state.objects[aura.card as usize].controller;
                let sacrifice = (!CharacteristicWorld::sacrifice_prohibited(self, aura.card)
                    && (!by_effect
                        || !self.resolution_discard_or_sacrifice_prohibited(controller)))
                .then(|| (controller, self.object_mana_value(aura.card)));
                protections.push(DestructionProtection {
                    aura,
                    host,
                    sacrifice,
                });
            }
            _ => unreachable!("destruction replacement"),
        }
        true
    }

    /// Put the replacement sacrifices and the unreplaced deaths into the same zone-change event.
    pub(super) fn move_destruction_batch(
        &mut self,
        mut deaths: Vec<CardId>,
        protections: &[DestructionProtection],
    ) -> Vec<ZoneChange> {
        for protection in protections {
            if protection.sacrifice.is_some() && !deaths.contains(&protection.aura.card) {
                deaths.push(protection.aura.card);
            }
        }
        let mut events = self.move_objects_raw(&deaths, Zone::Graveyard);
        for protection in protections {
            if let Some((actor, mana_value)) = protection.sacrifice
                && let Some(event) = events
                    .iter_mut()
                    .find(|e| e.before.reference == protection.aura && e.moved)
            {
                event.sacrificed_by = Some(actor);
                event.granted_departure_mana_value = mana_value;
            }
            if self.object_ref(protection.host.card) == protection.host
                && self.on_battlefield(protection.host.card)
            {
                self.grant_keyword_effects(
                    &[protection.host.card],
                    protection.aura,
                    Keywords::INDESTRUCTIBLE,
                );
            }
        }
        if !protections.is_empty() {
            self.record_own_sacrifices(&events);
        }
        events
    }

    fn replace_destruction_with_healing(&mut self, id: CardId) {
        let mut counters = self.counter_amounts(id).to_owned();
        counters.set(CounterKind::PlusOne, 0);
        self.set_counters(id, counters);
        let object = &mut self.state.objects[id as usize];
        object.damage = 0;
        object.deathtouch_since_sba = false;
    }

    fn surgeon_replaces_destruction(&self, id: CardId) -> bool {
        if !self.is_creature(id) || self.counter_count(id, CounterKind::PlusOne) == 0 {
            return false;
        }
        let controller = self.state.objects[id as usize].controller;
        let world = self.characteristic_query();
        CharacteristicWorld::static_source_candidates(&world)
            .into_iter()
            .any(|source| {
                source != id
                    && self.on_battlefield(source)
                    && self.state.objects[source as usize].controller == controller
                    && CharacteristicWorld::recipe(&world, source)
                        .definition
                        .static_ability_groups()
                        .iter()
                        .any(|group| {
                            group.fragments.iter().any(|fragment| {
                                matches!(
                                    fragment,
                                    StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction
                                )
                            })
                        })
                    && self.continuous_fragment_available(source, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction
                        )
                    })
            })
    }
}
