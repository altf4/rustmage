//! Counter-created protection and noncopiable harness designation helpers.
use super::ability_world::CharacteristicWorld;
use super::zone_replacements::ZoneReplacementKind;
use super::*;
use crate::cards::{StaticAbilityFragment, Subject};

/// A regeneration effect continues to apply after its source has left play.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RegenerationShieldView {
    pub recipient: ObjectRef,
    pub source: Option<ObjectRef>,
    pub controller: Player,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DestructionCause {
    LethalDamage,
    Effect,
    EffectWithoutRegeneration,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct DestructionReplacements {
    pub(super) attachments: Vec<DestructionProtection>,
    regenerations: Vec<RegenerationShieldView>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct DestructionProtection {
    aura: ObjectRef,
    host: ObjectRef,
    sacrifice: Option<Player>,
}

impl DestructionReplacements {
    pub(super) fn sacrifices(&self, object: ObjectRef) -> bool {
        self.attachments
            .iter()
            .any(|row| row.aura == object && row.sacrifice.is_some())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn remove_shield(&mut self, id: CardId) {
        self.pay_counters(id, &Counters::of(CounterKind::Shield, 1));
    }
    pub(super) fn grant_regeneration(&mut self, item: &SpellView, subject: Subject) {
        self.grant_regeneration_to(item, self.permanent_subjects(item, subject));
    }

    pub(super) fn prohibit_regeneration_this_turn(&mut self, item: &SpellView, subject: Subject) {
        for id in self.permanent_subjects(item, subject) {
            if self.on_battlefield(id) {
                let recipient = self.object_ref(id);
                let rows = self
                    .state
                    .roles
                    .get_or_insert_default()
                    .regeneration_prohibited_this_turn
                    .get_or_insert_default();
                if let Err(index) = rows.search_ordered_key(&recipient, |&object| object) {
                    rows.insert(index, recipient);
                }
            }
        }
    }

    pub(super) fn grant_regeneration_to(&mut self, item: &SpellView, recipients: Vec<CardId>) {
        for id in recipients {
            if self.on_battlefield(id) {
                let recipient = self.object_ref(id);
                self.state
                    .roles
                    .get_or_insert_default()
                    .regeneration_shields
                    .push(RegenerationShieldView {
                        recipient,
                        source: item.source.map(|s| s.object),
                        controller: item.controller,
                    });
            }
        }
    }

    pub(super) fn replace_destruction(
        &mut self,
        id: CardId,
        cause: DestructionCause,
        replacements: &mut DestructionReplacements,
    ) -> bool {
        if !self.on_battlefield(id) || self.keywords(id).contains(Keywords::INDESTRUCTIBLE) {
            return true;
        }
        let by_effect = cause != DestructionCause::LethalDamage;
        let mut choices = Vec::new();
        // Shield counters only replace effect-caused destruction, not lethal damage SBAs.
        if by_effect && self.counter_count(id, CounterKind::Shield) > 0 {
            choices.push(ZoneReplacementKind::DestructionShield);
        }
        if self.surgeon_replaces_destruction(id) {
            choices.push(ZoneReplacementKind::DestructionHeal);
        }
        let host = self.object_ref(id);
        if cause != DestructionCause::EffectWithoutRegeneration
            && let Some(roles) = &self.state.roles
            && !roles
                .regeneration_prohibited_this_turn
                .as_ref()
                .is_some_and(|rows| rows.search_ordered_key(&host, |&object| object).is_ok())
        {
            for shield in &roles.regeneration_shields {
                if shield.recipient == host {
                    let choice = ZoneReplacementKind::Regeneration {
                        source: shield.source,
                        controller: shield.controller,
                    };
                    // Repeated activations from the same source are interchangeable.
                    if !choices.contains(&choice) {
                        choices.push(choice);
                    }
                }
            }
        }
        for &source in &self.state.attachment_sources {
            let aura = &self.state.objects[source as usize];
            if aura.zone == Zone::Battlefield
                && aura.attached_to == Some(host)
                && CharacteristicWorld::recipe(self, source)
                    .definition
                    .static_fragments()
                    .any(|fragment| {
                        matches!(fragment, StaticAbilityFragment::SacrificeToProtectAttached)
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
            ZoneReplacementKind::Regeneration { source, controller } => {
                let shields = &mut self
                    .state
                    .roles
                    .as_mut()
                    .or_rollback("regeneration")
                    .regeneration_shields;
                let index = shields
                    .iter()
                    .position(|shield| {
                        shield.recipient == host
                            && shield.source == source
                            && shield.controller == controller
                    })
                    .or_rollback("chosen regeneration shield");
                replacements.regenerations.push(shields.remove(index));
            }
            ZoneReplacementKind::SacrificeAttachment { source: aura } => {
                // The replacement modifies the original destruction event.
                // Lethal-damage SBAs have no spell or ability as their cause.
                let controller = self.state.objects[aura.card as usize].controller;
                let sacrifice = (!CharacteristicWorld::sacrifice_prohibited(self, aura.card)
                    && (!by_effect
                        || !self.resolution_discard_or_sacrifice_prohibited(controller)))
                .then_some(controller);
                replacements.attachments.push(DestructionProtection {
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
        replacements: &DestructionReplacements,
        exiles: [Option<CardId>; 2],
    ) -> Vec<ZoneChange> {
        let protections = &replacements.attachments;
        for protection in protections {
            if protection.sacrifice.is_some() && !deaths.contains(&protection.aura.card) {
                deaths.push(protection.aura.card);
            }
        }
        let mut events = if exiles != [None; 2] {
            for id in exiles.into_iter().flatten() {
                if !deaths.contains(&id) {
                    deaths.push(id);
                }
            }
            self.move_sba_deaths_and_exiles(&deaths, exiles)
        } else {
            self.move_objects_raw(&deaths, Zone::Graveyard)
        };
        for protection in protections {
            if let Some(actor) = protection.sacrifice
                && !exiles.contains(&Some(protection.aura.card))
                && let Some(event) = events
                    .iter_mut()
                    .find(|e| e.before.reference == protection.aura && e.moved)
            {
                event.sacrificed_by = Some(actor);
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
        if !replacements.regenerations.is_empty() {
            self.apply_regenerations(&replacements.regenerations);
        }
        events
    }

    /// One simultaneous destruction produces one tap event. A different simultaneous
    /// SBA (e.g. the legend rule) can still put the recipient in the graveyard.
    fn apply_regenerations(&mut self, shields: &[RegenerationShieldView]) {
        let mut taps = Vec::with_capacity(shields.len());
        for &shield in shields {
            let id = shield.recipient.card;
            if !self.on_battlefield(id) || self.object_ref(id) != shield.recipient {
                continue;
            }
            let object = &mut self.state.objects[id as usize];
            object.damage = 0;
            object.deathtouch_since_sba = false;
            // Do not remove an attacked planeswalker or battle from combat.
            if self
                .state
                .attackers
                .iter()
                .any(|attacker| attacker.card == id)
                || self.state.blocking.contains(&id)
            {
                self.remove_from_combat(id, shield.recipient);
            }
            taps.push((shield.controller, id));
        }
        self.tap_objects_by(taps);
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
                        .static_fragments()
                        .any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction
                            )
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
