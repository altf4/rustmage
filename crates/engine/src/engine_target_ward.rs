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

/// In the absence of layer-six rows, group grants by the part of their
/// predicate shared by all providers. Source exclusions, grant identity and
/// registration order still come from the normal per-provider query.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WardRecipients {
    Controlled(crate::cards::ControlledPermanentFilter),
    Matching(crate::cards::CountFilter),
    WithCounters,
    Creature { nontoken: bool },
    CreatureOfKind(u16),
    Transformed,
}

impl WardRecipients {
    fn includes(self, game: &Game, controller: Player, bearer: &ObjectView) -> bool {
        let id = bearer.id;
        match self {
            Self::Controlled(filter) => game.controlled_permanent_matches(id, controller, filter),
            Self::Matching(filter) => Game::count_object_matches(
                filter,
                bearer.reference,
                controller,
                id,
                &game.state.objects[id as usize],
                &|_| bearer.granted_subtypes,
                &|_, _| bearer.kinds,
            ),
            Self::WithCounters => {
                bearer.controller == controller && game.counter_amounts(id).has_any()
            }
            Self::Creature { nontoken } => {
                bearer.controller == controller
                    && bearer.is_creature()
                    && (!nontoken || !game.is_token(id))
            }
            Self::CreatureOfKind(kinds) => {
                bearer.controller == controller && bearer.is_creature() && bearer.kinds & kinds != 0
            }
            Self::Transformed => bearer.controller == controller && game.is_transformed(id),
        }
    }
}

#[derive(Default)]
struct StaticWards {
    order: linear::IdIndex,
    source: linear::IdSet,
    group_by_fragment: linear::IdIndex,
    groups: Vec<(Player, WardRecipients, Vec<CardId>)>,
}

impl StaticWards {
    fn record(&mut self, game: &Game, id: CardId, position: usize, layered: bool) {
        use crate::cards::StaticAbilityFragment::*;
        let provider = &game.state.objects[id as usize];
        for (slot, fragment) in provider.card.static_fragments().enumerate() {
            let (ability, recipients) = match *fragment {
                SourceConditionalWard { ability, .. } => (ability, None),
                ConditionalWard {
                    ability,
                    condition,
                    mut filter,
                } => {
                    if layered || game.value(condition, id) != 0 {
                        filter.other = false;
                        (ability, Some(WardRecipients::Matching(filter)))
                    } else {
                        continue;
                    }
                }
                CounterBearingPermanentWard { ability, condition } => {
                    if !layered && game.value(condition, id) == 0 {
                        continue;
                    }
                    (ability, Some(WardRecipients::WithCounters))
                }
                ControlledPermanentWard {
                    ability, filter, ..
                } => (ability, Some(WardRecipients::Controlled(filter))),
                OwnTurnSourceAndKindCreatureWard { kinds, ward, .. } => {
                    if provider.controller != game.state.active {
                        continue;
                    }
                    (ward, Some(WardRecipients::CreatureOfKind(kinds)))
                }
                ControlledTransformedKeywordsAndWard { ward, .. } => {
                    (ward, Some(WardRecipients::Transformed))
                }
                ControlledCreatureTrigger {
                    ability, nontoken, ..
                } => (ability, Some(WardRecipients::Creature { nontoken })),
                ControlledArtifactCreatureTrigger { ability } => (
                    ability,
                    Some(WardRecipients::CreatureOfKind(crate::cards::ARTIFACT_KIND)),
                ),
                _ => continue,
            };
            if !provider
                .card
                .triggers()
                .get(usize::from(ability))
                .is_some_and(|trigger| {
                    trigger.condition.is_granted()
                        && trigger.condition.event() == TriggerCondition::Ward
                })
            {
                continue;
            }
            self.order.insert(u128::from(id), position);
            // The surviving grants themselves identify all candidate sources.
            if layered {
                return;
            }
            if matches!(
                fragment,
                SourceConditionalWard { .. } | OwnTurnSourceAndKindCreatureWard { .. }
            ) {
                self.source.insert(id);
            }
            let Some(recipients) = recipients else {
                continue;
            };
            // A fragment of one definition has a fixed recipient filter.
            // Repeated copies add providers to that group without rescanning
            // older filters. A provider's own condition was checked above.
            let key = ((provider.card.index() as u128) << 65)
                | ((slot as u128) << 1)
                | (provider.controller.index() as u128);
            if let Some(row) = self.group_by_fragment.insert(key, self.groups.len()) {
                self.groups[row].2.push(id);
            } else {
                self.groups
                    .push((provider.controller, recipients, vec![id]));
            }
        }
    }

    fn candidates(&self, game: &Game, bearer: &ObjectView, ids: &mut Vec<CardId>) {
        if bearer.abilities.is_none() {
            if self.source.contains(bearer.id) {
                ids.push(bearer.id);
            }
            for (controller, filter, providers) in legality_work::rows(&self.groups) {
                if filter.includes(game, *controller, bearer) {
                    ids.extend_from_slice(legality_work::rows(providers));
                }
            }
        }
        if ids.len() > 1 {
            linear::order(ids, |&id| {
                self.order
                    .get(u128::from(id))
                    .or_rollback("Ward provider order") as u128
            });
            ids.dedup();
        }
    }
}

impl TargetObserverIndex {
    /// Freeze only newly targeted recipients, including distinct targets
    /// across copies. A self-target trigger also sees its controller's spells.
    pub(in crate::engine) fn prepare_target_grants(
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
        let mut creature_grants = [false; 2];
        if let Some(sources) = &game.state.ability_target_sources {
            for &id in sources {
                let source = &game.state.objects[id as usize];
                if source.zone == Zone::Battlefield && source.card.static_fragments().any(|f| {
                    matches!(
                        f,
                        crate::cards::StaticAbilityFragment::OpposingCreatureTargetTrigger { .. }
                    )
                }) {
                    creature_grants[source.controller.other().index()] = true;
                }
            }
        }
        let mut seen = linear::IdSet::default();
        let targets: Vec<_> = candidates
            .filter(|&object| {
                game.on_battlefield(object.card)
                    && game.object_ref(object.card) == object
                    && (game.state.objects[object.card as usize].controller != actor
                        || creature_grants[actor.index()])
                    && seen.insert(linear::identity(Some(object)))
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        observers.get_or_init(|| {
            ability_evaluation::during_visit(game, || {
                Self::collect_target_grants(game, actor, &targets, &seen, creature_grants)
            })
        });
    }

    fn collect_target_grants(
        game: &Game,
        actor: Player,
        targets: &[ObjectRef],
        seen: &linear::IdSet,
        creature_grants: [bool; 2],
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
        let query = game.characteristic_query().with_contributor_index();
        let layered = query.visible_ability_grants(targets[0].card).is_some();
        let mut providers = StaticWards::default();
        let mut can_suppress = false;
        for (position, &id) in game.state.static_sources.iter().enumerate() {
            let source = &game.state.objects[id as usize];
            if source.zone == Zone::Battlefield
                || source.zone == Zone::Command && source.card.is_emblem()
            {
                providers.record(game, id, position, layered);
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
        let mut candidates = Vec::new();
        // The only suppression condition on a live opponent-controlled
        // recipient is its creature type. Check the providers once.
        if can_suppress
            && let Some(object) = targets.iter().find(|r| {
                query.object(r.card).controller != actor && query.kinds(r.card) & CREATURE_KIND != 0
            })
        {
            ward.suppress_creatures =
                game.opposing_creature_hexproof_and_ward_disabled(object.card, actor);
        }
        let origins = copy_grant_origins::BatchOrigins::default();
        let frozen = index.grants.get_or_insert_with(Default::default);
        for &recipient in legality_work::rows(targets) {
            let key = linear::identity(Some(recipient));
            let id = recipient.card;
            if creature_grants[query.object(id).controller.index()] {
                frozen.freeze_creature_targets(game, &query, &origins, recipient);
            }
            let bearer = frozen.views.entry(u128::from(id)).get_or_insert_with(|| {
                query.object_view_with_provided_origin(id, origins.get(game, recipient))
            });
            if bearer.controller == actor || ward.suppress_creatures && bearer.is_creature() {
                continue;
            }
            let temporary = temporary.get(key);
            let attached = attached.get(key);
            candidates.clear();
            let mut by_time = linear::IdIndex::default();
            let mut by_provider = linear::IdIndex::default();
            if let Some(abilities) = &bearer.abilities {
                for (slot, row) in legality_work::rows(&abilities.grants).iter().enumerate() {
                    if let Some(ability) = row.ability
                        && row.static_rule.is_none()
                    {
                        if providers.order.get(u128::from(row.grantor.card)).is_some() {
                            candidates.push(row.grantor.card);
                        }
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
            providers.candidates(game, bearer, &mut candidates);
            if temporary.is_none() && candidates.is_empty() && attached.is_none() {
                continue;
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
            for grant in query.static_ward_grants_from(id, &candidates) {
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
