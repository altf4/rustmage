//! Boast and fixed turn limits both follow the exact ability on its battlefield incarnation.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

pub(super) fn tracks_turn_limit(definition: Card, ability: u16, rules: &ActivatedAbility) -> bool {
    rules.guard == ActivationGuard::Boast || definition.activation_turn_limit(ability).is_some()
}

/// Independent grants can refer to the same printed definition and slot.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GrantOrigin {
    Static {
        provider: ObjectRef,
        line: u16,
        fragment: u16,
    },
    Borrowed(u64),
    Retained,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn boast_grant(&self) -> Option<GrantOrigin> {
        if let Some(slot) = self.borrowed_slot {
            return Some(GrantOrigin::Borrowed(slot));
        }
        if let Some(origin) = self
            .attachment_trigger
            .as_ref()
            .and_then(|grant| grant.static_origin)
        {
            return Some(GrantOrigin::Static {
                provider: origin.provider,
                line: origin.line,
                fragment: origin.fragment,
            });
        }
        self.is_retained_copy_activation()
            .then_some(GrantOrigin::Retained)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn generic_discount<W: CharacteristicWorld + ?Sized>(world: &W, actor: Player) -> u64 {
    let mut discount = 0u64;
    for &id in world.static_sources() {
        let provider = world.object(id);
        if provider.zone != Zone::Battlefield || provider.controller != actor {
            continue;
        }
        for fragment in world
            .definition(id)
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
        {
            let StaticAbilityFragment::BoastReductionPerControlledSubtype(subtype) = *fragment
            else {
                continue;
            };
            if world.fragment_available(id, |candidate| std::ptr::eq(candidate, fragment)) {
                let count = (0..world.game().state.objects.len())
                    .map(|index| index as CardId)
                    .filter(|&id| {
                        let object = world.object(id);
                        object.zone == Zone::Battlefield
                            && object.controller == actor
                            && world.subtypes(id).has(world.definition(id), subtype)
                    })
                    .count();
                discount = discount.saturating_add(count as u64);
            }
        }
    }
    discount
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn turn_limit_available(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        ability: u16,
        origin: Option<u64>,
        grant: Option<GrantOrigin>,
    ) -> bool {
        let uses = self.activation_use_count(source, definition, ability, origin, grant);
        if let Some(limit) = definition.activation_turn_limit(ability) {
            return uses < u64::from(limit);
        }
        match uses {
            0 => true,
            1 if self.state.active == actor
                && self.state.objects[source.card as usize].controller == actor
                && self.current_kinds(source.card) & 1 != 0 =>
            {
                self.static_sources().iter().copied().any(|id| {
                    let provider = &self.state.objects[id as usize];
                    provider.zone == Zone::Battlefield
                        && provider.controller == actor
                        && self.active_rule_fragment(id, |fragment| {
                            matches!(fragment, StaticAbilityFragment::BoastTwiceOnOwnTurn)
                        })
                })
            }
            _ => false,
        }
    }

    pub(super) fn printed_turn_limit_available(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        ability: u16,
        rules: &ActivatedAbility,
    ) -> bool {
        !tracks_turn_limit(definition, ability, rules)
            || self.turn_limit_available(
                actor,
                source,
                definition,
                ability,
                self.copy_ability_origin(source),
                None,
            )
    }

    // Actions identify a provider and template. Equivalent fragments are chosen in
    // layer order, so that spending one use never consumes a second identical grant.
    fn available_static_activation(
        &self,
        actor: Player,
        source: ObjectRef,
        provider: ObjectRef,
        definition: Card,
        ability: u16,
    ) -> Option<StaticTriggerOrigin> {
        let layers = ability_evaluation::evaluate_abilities(self);
        let origin = self.copied_grant_origin(provider);
        layers.result.objects[source.card as usize]
            .grants
            .iter()
            .find_map(|grant| {
                if grant.source != provider
                    || grant.granting_card != definition
                    || grant.kind != ability_order::GrantedAbilityKind::ActivatedTemplate(ability)
                {
                    return None;
                }
                let (line, fragment) = grant.fragment?;
                let timestamp = origin.unwrap_or(grant.timestamp);
                self.turn_limit_available(
                    actor,
                    source,
                    definition,
                    ability,
                    Some(timestamp),
                    Some(GrantOrigin::Static {
                        provider,
                        line,
                        fragment,
                    }),
                )
                .then_some(StaticTriggerOrigin {
                    provider,
                    line,
                    fragment,
                    timestamp,
                    ability,
                })
            })
    }

    pub(super) fn granted_turn_limit_available(
        &self,
        actor: Player,
        source: ObjectRef,
        grantor: ObjectRef,
        definition: Card,
        ability: u16,
    ) -> bool {
        !tracks_turn_limit(definition, ability, definition.activation(ability))
            || self
                .available_static_activation(actor, source, grantor, definition, ability)
                .is_some()
    }

    pub(super) fn bind_static_activation(
        &self,
        item: &mut SpellView,
        recipient: ObjectRef,
        grantor: ObjectRef,
        definition: Card,
        ability: u16,
    ) {
        item.set_source_definition(definition);
        let static_origin = tracks_turn_limit(definition, ability, definition.activation(ability))
            .then(|| {
                self.available_static_activation(
                    item.controller,
                    recipient,
                    grantor,
                    definition,
                    ability,
                )
                .or_rollback("legally selected limited activation grant")
            });
        item.source_ability_origin = static_origin
            .map(|origin| origin.timestamp)
            .or_else(|| self.copied_grant_origin(grantor));
        item.attachment_trigger = Some(Box::new(AttachmentTriggerView {
            grantor,
            granting_card: definition,
            recipient,
            defender: None,
            static_origin,
            granted: true,
            origin: item.source_ability_origin,
        }));
    }

    pub(super) fn packet_turn_limit_available(
        &self,
        item: &SpellView,
        ability: u16,
        source: StackSourceView,
    ) -> bool {
        !tracks_turn_limit(source.card, ability, source.card.activation(ability))
            || self.turn_limit_available(
                item.controller,
                source.object,
                source.card,
                ability,
                item.source_ability_origin,
                item.boast_grant(),
            )
    }
}
