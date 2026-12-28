//! Exact-object layer-7b effects share the Role timestamp clock (CR613.4/613.7).
use super::ability_world::CharacteristicWorld as _;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BaseStatsEffectView {
    pub recipient: ObjectRef,
    pub source: ObjectRef,
    pub power: Option<i128>,
    pub toughness: Option<i128>,
    pub timestamp: u64,
    pub static_source: bool,
    pub permanent: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_next_turn_of: Option<Player>,
}
/// A layer-7c modifier lasting until the specified player's next actual turn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct UntilNextTurnStatsView {
    pub recipient: ObjectRef,
    pub controller: Player,
    pub power: i128,
    pub toughness: i128,
}
/// Sparse facts only for exact entering subjects read by resolved expressions.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ResolvedStatSubjectView {
    pub object: ObjectRef,
    /// Power immediately before the latest departure or phase-out of this incarnation.
    /// A currently phased-in subject still uses its live stats.
    pub departure_power: Option<i128>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn target_stats_until_next_turn(
        &mut self,
        item: &SpellView,
        power: i128,
        toughness: i128,
    ) {
        let recipients = self
            .keyword_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        self.record_stats_until_next_turn(recipients, item.controller, power, toughness);
    }
    pub(super) fn creature_stats_until_next_turn(
        &mut self,
        item: &SpellView,
        filter: CreatureFilter,
        power: i32,
        toughness: i32,
    ) {
        let source = item
            .source
            .or_rollback("creature group has a source")
            .object;
        let recipients = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| self.creature_matches(filter, item.controller, source, id))
            .map(|id| self.object_ref(id))
            .collect();
        self.record_stats_until_next_turn(
            recipients,
            item.controller,
            i128::from(power),
            i128::from(toughness),
        );
    }
    fn record_stats_until_next_turn(
        &mut self,
        recipients: Vec<ObjectRef>,
        controller: Player,
        power: i128,
        toughness: i128,
    ) {
        if recipients.is_empty() {
            return;
        }
        let roles = self.state.roles.get_or_insert_default();
        roles
            .until_next_turn_stats
            .extend(
                recipients
                    .into_iter()
                    .map(|recipient| UntilNextTurnStatsView {
                        recipient,
                        controller,
                        power,
                        toughness,
                    }),
            );
    }
    pub(super) fn expire_next_turn_stats(&mut self, player: Player) {
        if let Some(roles) = &mut self.state.roles {
            roles
                .until_next_turn_stats
                .retain(|row| row.controller != player);
            roles
                .base_stats
                .retain(|row| row.expires_at_next_turn_of != Some(player));
        }
    }
    /// The two signed values used by layer 7b, sampled from the same incarnation.
    pub(super) fn source_base_setting_stats(&self, item: &SpellView) -> Option<Stats> {
        let source = item.source?;
        if self.on_battlefield(source.object.card)
            && self.object_ref(source.object.card) == source.object
        {
            return Some(if self.is_creature(source.object.card) {
                self.stats(source.object.card)
            } else {
                Stats::default()
            });
        }
        let facts = item.source_quantity_lki.as_ref()?;
        Some(Stats {
            power: facts.power?,
            toughness: facts.toughness?,
        })
    }
    pub(super) fn set_base_stats_from_source(&mut self, item: &SpellView, subject: Subject) {
        if let Some(stats) = self.source_base_setting_stats(item) {
            self.set_base_stats(item, subject, Some(stats.power), Some(stats.toughness));
        }
    }
    pub(super) fn bind_stat_subject(&mut self, object: ObjectRef, program: &[Instruction]) {
        let reads_power = program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::SetResolvedBaseStats {
                    power: Some(ResolvedStatValue::EnteringPower),
                    ..
                } | Instruction::SetResolvedBaseStats {
                    toughness: Some(ResolvedStatValue::EnteringPower),
                    ..
                } | Instruction::SetPermanentGroupBaseStats {
                    power: Some(ResolvedStatValue::EnteringPower),
                    ..
                } | Instruction::SetPermanentGroupBaseStats {
                    toughness: Some(ResolvedStatValue::EnteringPower),
                    ..
                } | Instruction::GrowResolved {
                    value: ResolvedStatValue::EnteringPower,
                    ..
                } | Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::EnteringPower,
                    ..
                } | Instruction::SetControllerLife(ResolvedStatValue::EnteringPower)
                    | Instruction::SetPlayersLife {
                        value: ResolvedStatValue::EnteringPower,
                        ..
                    }
                    | Instruction::IfEnteringPowerGreaterThanSource { .. }
                    | Instruction::DamageByEnteringPower
            )
        });
        if !reads_power {
            return;
        }
        let facts = &mut self
            .state
            .roles
            .get_or_insert_with(Default::default)
            .stat_subjects;
        if !facts.iter().any(|fact| fact.object == object) {
            facts.push(ResolvedStatSubjectView {
                object,
                departure_power: None,
            });
        }
    }
    pub(super) fn capture_stat_subject_battlefield_power(&mut self, before: &ObjectView) {
        if let Some(fact) = self.state.roles.as_mut().and_then(|roles| {
            roles
                .stat_subjects
                .iter_mut()
                .find(|fact| fact.object == before.reference)
        }) {
            fact.departure_power = Some(if before.is_creature() {
                before.power
            } else {
                0
            });
        }
    }
    pub(super) fn resolved_stat_value(
        &self,
        item: &SpellView,
        value: ResolvedStatValue,
    ) -> Option<i128> {
        match value {
            ResolvedStatValue::Fixed(value) => Some(value),
            ResolvedStatValue::TotalControlledCreatureToughness => {
                let query = self.characteristic_query();
                Some(
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(id, object)| {
                            let id = id as CardId;
                            (object.zone == Zone::Battlefield
                                && object.controller == item.controller
                                && query.kinds(id) & 1 != 0)
                                .then(|| query.stats(id).toughness)
                        })
                        .try_fold(0i128, i128::checked_add)
                        .capacity("total creature toughness exhausted"),
                )
            }
            ResolvedStatValue::ChosenX => item.x.map(i128::from),
            ResolvedStatValue::Stat(value) => {
                Some(self.stat_value(value, item.source?.object, item.controller))
            }
            ResolvedStatValue::ActivePlayerStat(value) => {
                Some(self.stat_value(value, item.source?.object, self.state.active))
            }
            ResolvedStatValue::Threshold {
                value,
                minimum,
                yes,
                no,
            } => Some(
                if self.stat_value(value, item.source?.object, item.controller) >= minimum {
                    yes
                } else {
                    no
                },
            ),
            ResolvedStatValue::SourcePower | ResolvedStatValue::SourceToughness => {
                let source = item.source?;
                let power = value == ResolvedStatValue::SourcePower;
                if self.on_battlefield(source.object.card)
                    && self.object_ref(source.object.card) == source.object
                {
                    let stats = if self.is_creature(source.object.card) {
                        self.stats(source.object.card)
                    } else {
                        Stats::default()
                    };
                    Some(if power { stats.power } else { stats.toughness })
                } else {
                    let departed = item
                        .source_quantity_lki
                        .as_ref()
                        .and_then(|facts| if power { facts.power } else { facts.toughness });
                    Some(departed.unwrap_or_else(|| {
                        if power && source.facts.is_creature() {
                            source.facts.power
                        } else {
                            0
                        }
                    }))
                }
            }
            ResolvedStatValue::EnteringPower => {
                let subject = item.entering_object?;
                let fact = self
                    .state
                    .roles
                    .as_ref()?
                    .stat_subjects
                    .iter()
                    .find(|fact| fact.object == subject)?;
                if self.on_battlefield(subject.card) && self.object_ref(subject.card) == subject {
                    Some(if self.is_creature(subject.card) {
                        self.stats(subject.card).power
                    } else {
                        0
                    })
                } else {
                    fact.departure_power
                }
            }
            ResolvedStatValue::GreatestOtherAttackingCreaturePower => {
                let source = item.source?.object;
                let query = self.characteristic_query();
                Some(
                    self.state
                        .attackers
                        .iter()
                        .map(|attacker| attacker.card)
                        .filter(|&id| {
                            self.on_battlefield(id)
                                && self.object_ref(id) != source
                                && self.is_creature(id)
                        })
                        .map(|id| query.stats(id).power)
                        .max()
                        .unwrap_or(0),
                )
            }
            ResolvedStatValue::GreatestOtherControlledCreaturePowerPlusOne => {
                let source = item.source?.object;
                let query = self.characteristic_query();
                let greatest = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(id, object)| {
                        let id = id as CardId;
                        (object.controller == item.controller
                            && self.on_battlefield(id)
                            && self.object_ref(id) != source
                            && query.kinds(id) & 1 != 0)
                            .then(|| query.stats(id).power)
                    })
                    .max()
                    .unwrap_or(0);
                Some(greatest.checked_add(1).capacity("power overflow"))
            }
        }
    }
    pub(super) fn set_permanent_group_base_stats(
        &mut self,
        item: &SpellView,
        filters: &[BattlefieldFilter],
        exclude_source: bool,
        power: Option<ResolvedStatValue>,
        toughness: Option<ResolvedStatValue>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        // Select exact recipients and sample all expressions before any layer-7b writes.
        let recipients = self
            .battlefield_group(item, filters)
            .into_iter()
            .map(|id| self.object_ref(id))
            .filter(|recipient| !exclude_source || *recipient != source.object)
            .collect();
        let p = power.map(|value| self.resolved_stat_value(item, value));
        let t = if toughness == power {
            p
        } else {
            toughness.map(|value| self.resolved_stat_value(item, value))
        };
        if p.is_some_and(|value| value.is_none()) || t.is_some_and(|value| value.is_none()) {
            return;
        }
        self.set_base_stats_recipients(item, recipients, p.flatten(), t.flatten(), None, false);
    }
    pub(super) fn set_resolved_base_stats(
        &mut self,
        item: &SpellView,
        subject: Subject,
        power: Option<ResolvedStatValue>,
        toughness: Option<ResolvedStatValue>,
    ) {
        let p = power.map(|value| self.resolved_stat_value(item, value));
        let t = toughness.map(|value| self.resolved_stat_value(item, value));
        if p.is_some_and(|value| value.is_none()) || t.is_some_and(|value| value.is_none()) {
            return;
        }
        self.set_base_stats(item, subject, p.flatten(), t.flatten());
    }
    pub(super) fn register_static_base_stats(&mut self, id: CardId) {
        let Some(spec) = self.state.objects[id as usize].card.base_stat_setter() else {
            return;
        };
        let object = self.object_ref(id);
        let timestamp = self.static_source_timestamp(object);
        self.state
            .roles
            .get_or_insert_with(Default::default)
            .base_stats
            .push(BaseStatsEffectView {
                recipient: object,
                source: object,
                power: spec.power,
                toughness: spec.toughness,
                timestamp,
                static_source: true,
                permanent: false,
                expires_at_next_turn_of: None,
            });
    }
    pub(super) fn set_base_stats(
        &mut self,
        item: &SpellView,
        subject: Subject,
        power: Option<i128>,
        toughness: Option<i128>,
    ) {
        self.set_base_stats_with_duration(item, subject, power, toughness, false);
    }
    pub(super) fn set_permanent_base_stats(
        &mut self,
        item: &SpellView,
        subject: Subject,
        power: Option<i128>,
        toughness: Option<i128>,
    ) {
        self.set_base_stats_with_duration(item, subject, power, toughness, true);
    }
    fn set_base_stats_with_duration(
        &mut self,
        item: &SpellView,
        subject: Subject,
        power: Option<i128>,
        toughness: Option<i128>,
        permanent: bool,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let recipients: Vec<_> = match subject {
            Subject::Source => (self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object)
                .then_some(source.object)
                .into_iter()
                .collect(),
            Subject::Attached => self
                .attached_subject(item)
                .map(|id| self.object_ref(id))
                .into_iter()
                .collect(),
            Subject::Entering => self
                .entering_subject(item)
                .map(|id| self.object_ref(id))
                .into_iter()
                .collect(),
            Subject::Targets => item
                .targets
                .iter()
                .filter_map(|bound| {
                    if self.same_target_object(*bound)
                        && let Target::Card(id) = bound.target
                    {
                        Some(self.object_ref(id))
                    } else {
                        None
                    }
                })
                .collect(),
        };
        self.set_base_stats_recipients(item, recipients, power, toughness, None, permanent);
    }

    pub(super) fn suppress_targets_and_set_creature_base_until_next_turn(
        &mut self,
        item: &SpellView,
        power: i128,
        toughness: i128,
    ) {
        self.resolve_source_linked_effect(
            item,
            SourceLinkedEffectKind::RemoveAbilitiesUntilNextTurn,
        );
        self.set_target_creature_base_until_next_turn(item, power, toughness);
    }

    pub(super) fn set_source_base_until_next_turn(&mut self, item: &SpellView, stats: Stats) {
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
        {
            self.set_base_stats_recipients(
                item,
                vec![source.object],
                Some(stats.power),
                Some(stats.toughness),
                Some(item.controller),
                false,
            );
        }
    }

    pub(super) fn set_target_creature_base_until_next_turn(
        &mut self,
        item: &SpellView,
        power: i128,
        toughness: i128,
    ) {
        let creatures = self
            .keyword_subjects(item, Subject::Targets)
            .into_iter()
            .filter(|&id| self.on_battlefield(id) && self.is_creature(id))
            .map(|id| self.object_ref(id))
            .collect();
        self.set_base_stats_recipients(
            item,
            creatures,
            Some(power),
            Some(toughness),
            Some(item.controller),
            false,
        );
    }

    fn set_base_stats_recipients(
        &mut self,
        item: &SpellView,
        recipients: Vec<ObjectRef>,
        power: Option<i128>,
        toughness: Option<i128>,
        expires_at_next_turn_of: Option<Player>,
        permanent: bool,
    ) {
        if recipients.is_empty() {
            return;
        }
        let Some(source) = item.source else {
            return;
        };
        let timestamp = self.next_role_timestamp();
        let state = self.state.roles.get_or_insert_with(Default::default);
        for recipient in recipients {
            state.base_stats.push(BaseStatsEffectView {
                recipient,
                source: source.object,
                power,
                toughness,
                timestamp,
                static_source: false,
                permanent,
                expires_at_next_turn_of,
            });
        }
    }
    pub(super) fn forget_base_stats(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            state.base_stats.retain(|effect| effect.recipient != object);
            state
                .until_next_turn_stats
                .retain(|effect| effect.recipient != object);
        }
    }
    pub(super) fn expire_base_stats(&mut self) {
        if let Some(state) = &mut self.state.roles {
            state.base_stats.retain(|effect| {
                effect.static_source || effect.permanent || effect.expires_at_next_turn_of.is_some()
            });
            // Legal cleanup cannot begin with an unresolved stack or announcement.
            state.stat_subjects.clear();
        }
    }
}
