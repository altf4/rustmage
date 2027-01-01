//! Ward instances are frozen with the other target observers. A permanent
//! becoming a target doesn't change its abilities or those of its providers.
use super::*;

#[derive(Default)]
pub(super) struct WardIndex {
    suppress_creatures: bool,
    grants: linear::IdMap<Vec<WardGrant>>,
}

struct WardGrant {
    event: AttachmentTriggerView,
    ability: u16,
    slot: Option<usize>,
}

fn supplies_static_ward(card: Card) -> bool {
    use crate::cards::StaticAbilityFragment::*;
    card.static_fragments().any(|fragment| {
        let ability = match *fragment {
            SourceConditionalWard { ability, .. }
            | ConditionalWard { ability, .. }
            | CounterBearingPermanentWard { ability, .. }
            | ControlledPermanentWard { ability, .. }
            | OwnTurnSourceAndKindCreatureWard { ward: ability, .. }
            | ControlledTransformedKeywordsAndWard { ward: ability, .. }
            | ControlledCreatureTrigger { ability, .. }
            | ControlledArtifactCreatureTrigger { ability } => ability,
            _ => return false,
        };
        card.triggers()
            .get(usize::from(ability))
            .is_some_and(|trigger| {
                trigger.condition.is_granted()
                    && trigger.condition.event() == TriggerCondition::Ward
            })
    })
}

impl TargetObserverIndex {
    /// Acquire the precise opposing recipients before the first event, including
    /// distinct recipients across copies that share an observer index.
    pub(in crate::engine) fn prepare_ward(
        game: &Game,
        actor: Player,
        candidates: impl Iterator<Item = ObjectRef>,
        observers: &OnceCell<Self>,
    ) {
        if game.state.temporary_abilities.is_none()
            && game.state.attachment_sources.is_empty()
            && game.state.static_sources.is_empty()
        {
            return;
        }
        let mut seen = linear::IdSet::default();
        let targets: Vec<_> = candidates
            .filter(|&object| {
                game.on_battlefield(object.card)
                    && game.object_ref(object.card) == object
                    && game.state.objects[object.card as usize].controller != actor
                    && seen.insert(linear::identity(Some(object)))
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        observers.get_or_init(|| {
            ability_evaluation::during_visit(game, || {
                Self::collect_opposing(game, actor, &targets, &seen)
            })
        });
    }

    fn collect_opposing(
        game: &Game,
        actor: Player,
        targets: &[ObjectRef],
        seen: &linear::IdSet,
    ) -> Self {
        let mut temporary = linear::IdMap::<Vec<TemporaryAbilityView>>::default();
        if let Some(rows) = &game.state.temporary_abilities {
            for &row in rows.iter() {
                let key = linear::identity(Some(row.recipient));
                if seen.contains(key)
                    && (row.permanent || row.expires_turn == game.state.turn)
                    && row.granting_card.triggers()[usize::from(row.ability)]
                        .condition
                        .event()
                        == TriggerCondition::Ward
                {
                    temporary.entry(key).push(row);
                }
            }
        }
        let mut providers = Vec::new();
        let mut can_suppress = false;
        for &id in game.state.static_sources.iter() {
            let source = &game.state.objects[id as usize];
            if source.zone == Zone::Battlefield
                || source.zone == Zone::Command && source.card.is_emblem()
            {
                if supplies_static_ward(source.card) {
                    providers.push(id);
                }
                can_suppress |= source.controller == actor
                    && source.card.static_fragments().any(|fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::OpposingCreatureHexproofAndWardDisabled
                        )
                    });
            }
        }
        let mut attached = linear::IdMap::<Vec<CardId>>::default();
        let mut givers = Vec::new();
        for &id in game.state.attachment_sources.iter() {
            if let Some(host) = game.state.objects[id as usize].attached_to
                && seen.contains(linear::identity(Some(host)))
                && game.has_trigger(id, |ability| {
                    ability.condition.is_granted()
                        && ability.condition.event() == TriggerCondition::Ward
                })
                && game.attachment_recipient(id) == Some(host)
            {
                attached.entry(linear::identity(Some(host))).push(id);
                givers.push(id);
            }
        }

        let mut index = Self::collect(game, &givers);
        let mut ward = Box::<WardIndex>::default();
        let query = game.characteristic_query().with_contributor_index();
        // The only suppression condition on a live opponent-controlled
        // recipient is its creature type. Check the providers once.
        if can_suppress
            && let Some(object) = targets
                .iter()
                .find(|r| query.kinds(r.card) & CREATURE_KIND != 0)
        {
            ward.suppress_creatures =
                game.opposing_creature_hexproof_and_ward_disabled(object.card, actor);
        }
        let origins = copy_grant_origins::BatchOrigins::default();
        let frozen = index.grants.get_or_insert_with(Default::default);
        for &recipient in legality_work::rows(targets) {
            let key = linear::identity(Some(recipient));
            let id = recipient.card;
            let bearer = frozen.views.entry(u128::from(id)).get_or_insert_with(|| {
                query.object_view_with_provided_origin(id, origins.get(game, recipient))
            });
            if ward.suppress_creatures && bearer.is_creature() {
                continue;
            }
            let temporary = temporary.get(key);
            let attached = attached.get(key);
            if temporary.is_none() && providers.is_empty() && attached.is_none() {
                continue;
            }
            let mut by_time = linear::IdIndex::default();
            let mut by_provider = linear::IdIndex::default();
            if let Some(abilities) = &bearer.abilities {
                for (slot, row) in legality_work::rows(&abilities.grants).iter().enumerate() {
                    if let Some(ability) = row.ability
                        && row.static_rule.is_none()
                    {
                        by_time.insert(
                            (u128::from(row.timestamp) << 16) | u128::from(ability),
                            slot,
                        );
                        by_provider.insert(
                            TargetGrantIndex::instance_key(row.grantor.card, ability),
                            slot,
                        );
                    }
                }
            }
            let out = ward.grants.entry(key);
            // Preserve the original order: temporary rows, static provider
            // groups, then attached grantors in attachment registration order.
            for &row in temporary.into_iter().flatten() {
                let slot = by_time.get((u128::from(row.timestamp) << 16) | u128::from(row.ability));
                if (slot.is_some() || bearer.abilities.is_none())
                    && bearer.grant_available_at(
                        row.grantor,
                        row.granting_card,
                        row.ability,
                        Some(row.timestamp),
                        slot,
                    )
                {
                    out.push(WardGrant {
                        event: row.context(),
                        ability: row.ability,
                        slot,
                    });
                }
            }
            for grant in query.static_ward_grants_from(id, &providers) {
                let ability = grant.ability.or_rollback("static Ward trigger");
                let slot =
                    by_provider.get(TargetGrantIndex::instance_key(grant.grantor.card, ability));
                if slot.is_some() || bearer.abilities.is_none() {
                    out.push(WardGrant {
                        ability,
                        slot,
                        event: AttachmentTriggerView {
                            grantor: grant.grantor,
                            granting_card: grant.granting_card,
                            recipient,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin: origins.get(game, grant.grantor),
                        },
                    });
                }
            }
            for &giver in attached.into_iter().flatten() {
                if !frozen.live.contains(giver) {
                    continue;
                }
                for (ability, trigger) in game.state.objects[giver as usize]
                    .card
                    .triggers()
                    .iter()
                    .enumerate()
                {
                    if trigger.condition.is_granted()
                        && trigger.condition.event() == TriggerCondition::Ward
                        && let Ok(ability) = u16::try_from(ability)
                        && let Some(instances) = frozen
                            .instances
                            .get(TargetGrantIndex::instance_key(giver, ability))
                    {
                        for &(event, slot) in legality_work::rows(instances) {
                            out.push(WardGrant {
                                event,
                                ability,
                                slot,
                            });
                        }
                    }
                }
            }
        }
        index.ward = Some(ward);
        index
    }

    pub(in crate::engine) fn ward_suppressed(&self, source: &ObjectView) -> bool {
        self.ward
            .as_ref()
            .is_some_and(|ward| ward.suppress_creatures && source.is_creature())
    }

    pub(in crate::engine) fn queue_granted_wards(
        &self,
        game: &mut Game,
        source: &ObjectView,
        item: &SpellView,
    ) {
        let Some(grants) = self
            .ward
            .as_ref()
            .and_then(|ward| ward.grants.get(linear::identity(Some(source.reference))))
        else {
            return;
        };
        let providers = &self
            .grants
            .as_ref()
            .or_rollback("frozen Ward grants")
            .providers;
        for grant in legality_work::rows(grants) {
            if game.queue_trigger_with_batch_guards(
                source,
                usize::from(grant.ability),
                Some(Box::new(grant.event)),
                grant.slot,
                Some(steps::TriggerGuardBatch::Targets(providers)),
            ) {
                let trigger = game.state.pending_trigger_mut();
                trigger.refer_sources(item.semantic_stack_reference());
                trigger.related_stack = Some(StackLink {
                    id: item.id,
                    controller: item.controller,
                });
            }
        }
    }
}
