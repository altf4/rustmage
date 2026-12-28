//! Cold combat history, resolved requirements and exact damage accounting.
use super::*;
use crate::cards::{CombatRequirement, CombatRequirementDuration, StaticAbilityFragment};

#[path = "engine_block_requirements.rs"]
mod block_requirements;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CombatRequirementRow {
    pub blocker: ObjectRef,
    attacker: Option<ObjectRef>,
    pub require_attack: bool,
    pub require_block: bool,
    pub duration: CombatRequirementDuration,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CombatDamagePlayerView {
    pub source: ObjectRef,
    pub player: Player,
}
/// Actual player combat damage by recipient seat during the current turn.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PlayerCombatDamageView {
    pub amounts: [u128; 2],
    pub by_legendary_creature: [bool; 2],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CombatRulesState {
    pub after_combat: legality_work::Rows<AfterCombatPhaseView>,
    pub in_inserted_upkeep: bool,
    pub land_creature_attackers_only: bool,
    pub after_main: Option<MainPhaseCombatView>,
    pub inserted_phases: legality_work::Rows<Step>,
    pub end_steps: AdditionalEndStepsView,
    pub turn_callbacks: legality_work::Rows<TurnCallbackView>,
    pub attack_without_defender: legality_work::Rows<ObjectRef>,
    #[allow(
        clippy::box_collection,
        reason = "Cold delayed packets use one pointer when absent"
    )]
    pub begin_combat_this_turn: Option<Box<legality_work::Rows<SpellView>>>,
    #[allow(
        clippy::box_collection,
        reason = "Cold delayed packets use one pointer when absent"
    )]
    pub scheduled_combat_triggers: Option<Box<legality_work::Rows<ScheduledCombatTriggerView>>>,
    // Outstanding companions for already selected menace and minimum-three
    // pairs. These exist only during a declaration and clone with it.
    pub unfilled_blocks: [Option<CardId>; blocking::OPEN_SLOTS],
    /// Sorted exact recipients. None means any number, Some(n) adds n slots.
    pub extra_blocks: legality_work::Rows<(ObjectRef, Option<u64>)>,
    pub must_be_blocked: legality_work::Rows<ObjectRef>,
    pub all_blockers_required: legality_work::Rows<ObjectRef>,
    pub creature_requirements: legality_work::Rows<CombatRequirementRow>,
    pub blocker_power_limits: legality_work::Rows<BlockerPowerLimitView>,
    pub blocker_power_ceilings: legality_work::Rows<(ObjectRef, i32)>,
    pub blocker_color_prohibitions: legality_work::Rows<BlockerColorProhibitionView>,
    pub blocker_subtype_prohibitions: legality_work::Rows<BlockerSubtypeProhibitionView>,
    /// Indexed by the restricted attacker's card slot; each row stores its exact incarnation.
    pub blocker_keyword_requirements: legality_work::Rows<Option<BlockerKeywordRequirementView>>,
    /// Indexed by card slot; restrictions identify their exact recipients.
    pub blocker_restrictions: legality_work::Rows<Option<BlockerRestrictionView>>,
    pub controlled_creatures_unblockable: [bool; 2],
    pub sneak_entries: Option<SharedVec<ObjectRef>>,
    pub must_attack_this_combat: legality_work::Rows<ObjectRef>,
    pub cannot_block_this_combat: legality_work::Rows<ObjectRef>,
    pub must_attack_next_combat: legality_work::Rows<ObjectRef>,
    pub require_all_attack_until_next_turn: [usize; 2],
    pub require_opposing_attack_until_next_turn: [usize; 2],
    pub require_attack_until_cleanup: [usize; 2],
    /// Per-attacker generic costs indexed by the protected defender seat.
    pub attack_taxes_until_next_turn: [u32; 2],
    /// Protected player seats, indexed by the attacking player.
    pub player_attack_prohibitions: [u8; 2],
    /// An optional draw-for-peace choice forbids every attack declaration.
    pub cannot_attack_this_turn: [bool; 2],
    /// Blocking prohibitions follow the defending creature's current controller.
    pub cannot_block_this_turn: [bool; 2],
    /// Per controller seat, the highest frozen power ceiling that forbids declaration.
    pub blocker_power_ceiling_by_controller_this_turn: [Option<u128>; 2],
    pub nonflying_cannot_block_this_turn: bool,
    pub blocker_colors_prohibited_this_turn: u8,
    pub monocolored_cannot_block_this_turn: bool,
    pub blocker_subtypes_prohibited_this_turn: legality_work::Rows<&'static str>,
    pub blocker_keywords_prohibited_this_turn: Option<Keywords>,
    pub damaged_players: legality_work::Rows<CombatDamagePlayerView>,
    pub player_damage_this_turn: PlayerCombatDamageView,
    excess: Option<ExcessDamage>,
    subtype_damage: Option<Box<SubtypeDamage>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BlockerPowerLimitView {
    pub attacker: ObjectRef,
    pub minimum: i32,
}
fn is_empty_mask(mask: &u8) -> bool {
    *mask == 0
}
/// Effective abilities needed to block the exact recipient this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BlockerKeywordRequirementView {
    /// Nonartifact blockers need every required color. Multiple effects intersect.
    #[serde(default, skip_serializing_if = "is_empty_mask")]
    pub nonartifact_colors: u8,
    pub attacker: ObjectRef,
    pub keywords: Keywords,
}
/// Creature colors that cannot be declared blocking this exact attacker this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BlockerColorProhibitionView {
    pub attacker: ObjectRef,
    pub colors: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BlockerSubtypeProhibitionView {
    pub attacker: ObjectRef,
    pub subtype: &'static str,
}
/// Independent until-cleanup restrictions on blocking this exact attacker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BlockerRestrictionView {
    pub attacker: ObjectRef,
    pub unblockable: bool,
    pub required_subtypes: Vec<&'static str>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct ExcessDamage {
    source: ObjectRef,
    target: ObjectRef,
    lethal: i128,
    dealt: i128,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct SubtypeDamage {
    source: ObjectRef,
    subtype: &'static str,
    recipients: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CombatRulesState {
    pub(super) fn clear_phase_schedule(&mut self) {
        self.after_combat.clear();
        self.in_inserted_upkeep = false;
        self.land_creature_attackers_only = false;
        self.after_main = None;
        self.inserted_phases.clear();
        self.scheduled_combat_triggers = None;
        self.end_steps = AdditionalEndStepsView::default();
    }
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.blocker_subtypes_prohibited_this_turn.len() * std::mem::size_of::<&str>()
            + self.subtype_damage.as_ref().map_or(0, |damage| {
                std::mem::size_of::<SubtypeDamage>()
                    + damage.recipients.len() * std::mem::size_of::<ObjectRef>()
            })
            + self.after_combat.len() * std::mem::size_of::<AfterCombatPhaseView>()
            + self.inserted_phases.len() * std::mem::size_of::<Step>()
            + self.attack_without_defender.len() * std::mem::size_of::<ObjectRef>()
            + self
                .turn_callbacks
                .iter()
                .map(|row| {
                    std::mem::size_of::<TurnCallbackView>()
                        + row.item.owned_bytes()
                        + std::mem::size_of_val(row.names.as_slice())
                })
                .sum::<usize>()
            + self.begin_combat_this_turn.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<SpellView>>()
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of::<SpellView>() + row.owned_bytes())
                        .sum::<usize>()
            })
            + self.scheduled_combat_triggers.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ScheduledCombatTriggerView>>()
                    + rows
                        .iter()
                        .map(|row| {
                            std::mem::size_of::<ScheduledCombatTriggerView>()
                                + row.trigger.owned_bytes()
                        })
                        .sum::<usize>()
            })
            + (self.must_be_blocked.len()
                + self.all_blockers_required.len()
                + self.must_attack_this_combat.len()
                + self.cannot_block_this_combat.len()
                + self.must_attack_next_combat.len())
                * std::mem::size_of::<ObjectRef>()
            + self.creature_requirements.len() * std::mem::size_of::<CombatRequirementRow>()
            + self.extra_blocks.len() * std::mem::size_of::<(ObjectRef, Option<u64>)>()
            + self.blocker_power_ceilings.len() * std::mem::size_of::<(ObjectRef, i32)>()
            + self.blocker_power_limits.len() * std::mem::size_of::<BlockerPowerLimitView>()
            + self.blocker_color_prohibitions.len()
                * std::mem::size_of::<BlockerColorProhibitionView>()
            + self.blocker_subtype_prohibitions.len()
                * std::mem::size_of::<BlockerSubtypeProhibitionView>()
            + self.blocker_keyword_requirements.len()
                * std::mem::size_of::<Option<BlockerKeywordRequirementView>>()
            + self.damaged_players.len() * std::mem::size_of::<CombatDamagePlayerView>()
            + self.blocker_restrictions.len()
                * std::mem::size_of::<Option<BlockerRestrictionView>>()
            + self
                .blocker_restrictions
                .iter()
                .flatten()
                .map(|row| std::mem::size_of_val(row.required_subtypes.as_slice()))
                .sum::<usize>()
            + self.sneak_entries.as_ref().map_or(0, |rows| {
                std::mem::size_of::<Vec<ObjectRef>>()
                    + rows.len() * std::mem::size_of::<ObjectRef>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn may_assign_combat_damage_as_unblocked(&self, attacker: CardId) -> bool {
        let controller = self.state.objects[attacker as usize].controller;
        if self
            .keywords(attacker)
            .contains(Keywords::ASSIGN_AS_UNBLOCKED)
        {
            return true;
        }
        let has_recipient_grant = self
            .state
            .self_granted_abilities
            .as_ref()
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.recipient.card == attacker
                        && row.kind == SelfGrantedAbilityKind::CombatDamageAsUnblocked
                        && row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                        && self
                            .characteristic_query()
                            .self_grant_available(row.recipient, row.timestamp)
                })
            });
        has_recipient_grant
            || self.state.static_sources.iter().copied().any(|source| {
                self.state.objects[source as usize].controller == controller
                    && self.active_rule_fragment(source, |fragment| match fragment {
                        StaticAbilityFragment::ControlledCombatDamageAsUnblocked {
                            excluded_subtype,
                        } => excluded_subtype
                            .is_none_or(|subtype| !self.has_subtype(attacker, subtype)),
                        _ => false,
                    })
            })
    }

    pub(super) fn distribute_counters(&mut self, item: &SpellView, kind: CounterKind) {
        let changes = item
            .target_allocations
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| item.targets.contains(&row.target) && self.same_target_object(row.target))
            .filter_map(|row| {
                row.target
                    .object
                    .map(|object| (object, Counters::of(kind, row.amount)))
            })
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }
    pub(super) fn damage_by_group(&mut self, item: &SpellView, first: i128, other: i128) {
        let source = self.program_damage_source(item);
        let mut events: Vec<DamageEvent> = Vec::new();
        for bound in item
            .targets
            .iter()
            .filter(|bound| self.same_target_object(**bound))
        {
            let amount = if bound.group == 0 { first } else { other };
            if amount <= 0 {
                continue;
            }
            if let Some(event) = events.iter_mut().find(|event| event.target == bound.target) {
                event.amount = event
                    .amount
                    .checked_add(amount)
                    .capacity("damage quantity exhausted");
            } else {
                events.push(DamageEvent {
                    source,
                    target: bound.target,
                    amount,
                    combat: false,
                    preventable: true,
                });
            }
        }
        self.apply_damage_batch(&events);
    }
    pub(super) fn damage_for_excess(&mut self, item: &SpellView, amount: AmountValue) {
        self.damage_for_tracked_target(item, amount, None);
    }
    pub(super) fn damage_target_excess_to_controller(&mut self, item: &SpellView, amount: u16) {
        let Some(target) = item
            .targets
            .first()
            .and_then(|bound| bound.object)
            .filter(|target| {
                self.on_battlefield(target.card)
                    && self.object_ref(target.card) == *target
                    && self.is_creature(target.card)
            })
        else {
            return;
        };
        self.split_damage_at_lethal(self.program_damage_source(item), target, i128::from(amount));
    }

    /// Determine both recipients before applying replacements to either damage event.
    pub(super) fn split_damage_at_lethal(
        &mut self,
        source: DamageSource,
        target: ObjectRef,
        amount: i128,
    ) {
        let creature_damage =
            amount.min(self.excess_damage_threshold(
                target.card,
                source.keywords.contains(Keywords::DEATHTOUCH),
            ));
        let event = |target, amount| DamageEvent {
            source,
            target,
            amount,
            combat: false,
            preventable: true,
        };
        self.apply_damage_batch(&[
            event(Target::Card(target.card), creature_damage),
            event(
                Target::Player(self.state.objects[target.card as usize].controller),
                amount - creature_damage,
            ),
        ]);
    }
    pub(super) fn damage_for_subtype_destruction(
        &mut self,
        item: &SpellView,
        amount: u16,
        subtype: &'static str,
    ) {
        self.damage_for_tracked_target(item, AmountValue::Fixed(amount), Some(subtype));
    }
    fn damage_for_tracked_target(
        &mut self,
        item: &SpellView,
        amount: AmountValue,
        destroy_subtype: Option<&'static str>,
    ) {
        let source = self.program_damage_source(item);
        let Some(bound) = item
            .targets
            .first()
            .filter(|b| self.same_target_object(**b))
        else {
            return;
        };
        self.clear_tracked_excess_damage();
        if let Some(subtype) = destroy_subtype {
            // Replacements can redirect a hit from even a targeted player to a permanent.
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .subtype_damage = Some(Box::new(SubtypeDamage {
                source: source.reference,
                subtype,
                recipients: Default::default(),
            }));
        } else if let Some(target) = bound.object {
            self.track_excess_damage(source, target);
        }
        let amount =
            i128::try_from(self.item_amount(amount, item)).capacity("damage amount exhausted");
        self.apply_damage_batch(&[DamageEvent {
            source,
            target: bound.target,
            amount,
            combat: false,
            preventable: true,
        }]);
    }
    pub(super) fn track_excess_damage(&mut self, source: DamageSource, target: ObjectRef) {
        // Excess is the greatest result for every applicable permanent type
        // (CR 120.10), equivalently the least applicable threshold.
        let lethal = self
            .excess_damage_threshold(target.card, source.keywords.contains(Keywords::DEATHTOUCH));
        self.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .excess = Some(ExcessDamage {
            source: source.reference,
            target,
            lethal,
            dealt: 0,
        });
    }
    fn excess_damage_threshold(&self, target: CardId, deathtouch: bool) -> i128 {
        self.excess_threshold_for_kinds(target, self.current_kinds(target), deathtouch, || {
            self.stats(target)
        })
    }

    fn excess_threshold_for_kinds(
        &self,
        target: CardId,
        kinds: u16,
        deathtouch: bool,
        stats: impl FnOnce() -> Stats,
    ) -> i128 {
        let creature = (kinds & 1 != 0)
            .then(|| self.lethal_damage_to_creature_with_stats(target, deathtouch, stats()));
        let loyalty =
            (kinds & 64 != 0).then(|| i128::from(self.counter_count(target, CounterKind::Loyalty)));
        let defense = (kinds & crate::cards::BATTLE_KIND != 0)
            .then(|| i128::from(self.counter_count(target, CounterKind::Defense)));
        [creature, loyalty, defense]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(0)
    }

    /// Freeze the threshold after all replacement side effects, before the
    /// simultaneous damage batch changes marked damage or loyalty counters.
    pub(super) fn refresh_excess_threshold(&mut self, events: &[DamageEvent]) {
        let tracked = self
            .state
            .combat_rules
            .as_ref()
            .and_then(|rules| rules.excess.as_ref());
        let Some(tracked) = tracked else { return };
        // Preserve the threshold once this tracked damage has begun; a later
        // split batch must not replace it after marking damage.
        if tracked.dealt != 0 {
            return;
        }
        let Some(event) = events.iter().find(|event| {
            event.source.reference == tracked.source
                && matches!(event.target, Target::Card(id) if self.object_ref(id) == tracked.target)
        }) else {
            return;
        };
        let lethal = self.excess_damage_threshold(
            tracked.target.card,
            event.source.keywords.contains(Keywords::DEATHTOUCH),
        );
        self.state
            .combat_rules
            .as_mut()
            .or_rollback("combat rules")
            .excess
            .as_mut()
            .or_rollback("excess")
            .lethal = lethal;
    }

    /// Freeze one threshold per recipient before this batch marks damage or removes counters.
    pub(super) fn excess_damage_results(
        &self,
        events: &[DamageEvent],
    ) -> (Vec<ExcessDamageRecipient>, u8) {
        #[derive(Clone, Copy, Default)]
        struct Hits {
            total: i128,
            noncombat: i128,
            deathtouch: bool,
            noncombat_deathtouch: bool,
        }
        impl Hits {
            fn add(&mut self, event: &DamageEvent) {
                let deathtouch = event.source.keywords.contains(Keywords::DEATHTOUCH);
                self.total = self
                    .total
                    .checked_add(event.amount)
                    .capacity("simultaneous damage exhausted");
                self.deathtouch |= deathtouch;
                if !event.combat {
                    self.noncombat = self
                        .noncombat
                        .checked_add(event.amount)
                        .capacity("simultaneous noncombat damage exhausted");
                    self.noncombat_deathtouch |= deathtouch;
                }
            }
        }
        let mut hits = events.iter().filter_map(|event| match event.target {
            Target::Card(id) if event.amount > 0 && self.on_battlefield(id) => Some((id, event)),
            _ => None,
        });
        let Some((first, event)) = hits.next() else {
            return (Vec::new(), 0);
        };
        let need_recipients = self.state.damage_sources.iter().any(|&id| {
            self.has_trigger(id, |ability| {
                matches!(
                    ability.condition.event(),
                    TriggerCondition::ExcessNoncombatDamageToCreatures { .. }
                        | TriggerCondition::ExcessDamageToCreatureOrPlaneswalker { .. }
                )
            })
        });
        let query = std::cell::LazyCell::new(|| {
            let query = self.characteristic_query();
            if events.len() > 1 {
                query.with_stat_provider_index()
            } else {
                query
            }
        });
        let mut recipients = Vec::new();
        let mut controllers = 0;
        let mut report = |id, hits: Hits| {
            let kinds = self.current_kinds(id);
            if kinds & (1 | 64 | crate::cards::BATTLE_KIND) == 0 {
                return;
            }
            let stats = std::cell::OnceCell::new();
            let creature_stats = || *stats.get_or_init(|| query.stats(id));
            let lethal =
                self.excess_threshold_for_kinds(id, kinds, hits.deathtouch, creature_stats);
            if hits.total <= lethal {
                return;
            }
            let total = (hits.total - lethal) as u128;
            if kinds & (1 | 64) != 0 {
                controllers |= 1 << self.state.objects[id as usize].controller.index();
            }
            if need_recipients {
                let noncombat = if hits.noncombat == hits.total {
                    total
                } else if hits.noncombat == 0 {
                    0
                } else {
                    let lethal = if hits.noncombat_deathtouch == hits.deathtouch {
                        lethal
                    } else {
                        self.excess_threshold_for_kinds(
                            id,
                            kinds,
                            hits.noncombat_deathtouch,
                            creature_stats,
                        )
                    };
                    (hits.noncombat - lethal).max(0) as u128
                };
                recipients.push(ExcessDamageRecipient {
                    object: self.object_ref(id),
                    total,
                    noncombat,
                });
            }
        };
        let mut first_hits = Hits::default();
        first_hits.add(event);
        if let Some(second) = hits.next() {
            let mut aggregate = std::collections::BTreeMap::from([(first, first_hits)]);
            for (id, event) in std::iter::once(second).chain(hits) {
                aggregate.entry(id).or_default().add(event);
            }
            for (id, group) in aggregate {
                report(id, group);
            }
        } else {
            report(first, first_hits);
        }
        (recipients, controllers)
    }

    pub(super) fn opponent_permanent_dealt_excess_damage(&self, player: Player) -> bool {
        self.state.excess_damage_controllers & (1 << player.other().index()) != 0
    }

    /// Qualify the permanent that actually took the damage, using its subtype at that time.
    pub(super) fn qualify_damage_destruction(&mut self, event: &DamageEvent) {
        let Target::Card(id) = event.target else {
            return;
        };
        let Some(tracked) = self
            .state
            .combat_rules
            .as_ref()
            .and_then(|r| r.subtype_damage.as_ref())
        else {
            return;
        };
        if tracked.source != event.source.reference
            || event.amount <= 0
            || !self.has_subtype(id, tracked.subtype)
        {
            return;
        }
        let recipient = self.object_ref(id);
        let recipients = &mut self
            .state
            .combat_rules
            .as_mut()
            .or_rollback("combat rules")
            .subtype_damage
            .as_mut()
            .or_rollback("subtype damage")
            .recipients;
        if !recipients.contains(&recipient) {
            recipients.push(recipient);
        }
    }

    pub(super) fn destroy_damaged_subtype(&mut self, item: &SpellView) {
        let tracked = self
            .state
            .combat_rules
            .as_mut()
            .and_then(|r| r.subtype_damage.take());
        if let Some(tracked) = tracked
            && !tracked.recipients.is_empty()
            && tracked.source == self.program_damage_source(item).reference
        {
            self.destroy_objects_outcome(tracked.recipients);
        }
    }
    pub(super) fn record_combat_and_excess_damage(&mut self, events: &[DamageEvent]) {
        for event in events.iter().filter(|e| e.amount > 0) {
            if event.combat
                && let Target::Player(player) = event.target
            {
                let row = CombatDamagePlayerView {
                    source: event.source.reference,
                    player,
                };
                let rules = self.state.combat_rules.get_or_insert_with(Default::default);
                if !rules.damaged_players.contains(&row) {
                    rules.damaged_players.push(row);
                }
                let history = &mut rules.player_damage_this_turn;
                let recipient = player.index();
                history.amounts[recipient] = history.amounts[recipient]
                    .checked_add(event.amount.unsigned_abs())
                    .capacity("player combat damage history exhausted");
                history.by_legendary_creature[recipient] |= event.source.facts.legendary_creature;
            }
            let target = match event.target {
                Target::Card(id) => Some(self.object_ref(id)),
                _ => None,
            };
            if let Some(excess) = self
                .state
                .combat_rules
                .as_mut()
                .and_then(|r| r.excess.as_mut())
                && event.source.reference == excess.source
                && target == Some(excess.target)
            {
                excess.dealt = excess
                    .dealt
                    .checked_add(event.amount)
                    .capacity("excess damage exhausted");
            }
        }
    }
    pub(super) fn player_combat_damaged_by(&self, source: ObjectRef, player: Player) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules
                .damaged_players
                .contains(&CombatDamagePlayerView { source, player })
        })
    }

    pub(super) fn player_combat_damage_this_turn(&self) -> Option<&PlayerCombatDamageView> {
        self.state
            .combat_rules
            .as_ref()
            .map(|rules| &rules.player_damage_this_turn)
            .filter(|history| history.amounts != [0; 2])
    }
    pub(super) fn any_player_combat_damage_at_least(&self, minimum: u128) -> bool {
        self.player_combat_damage_this_turn()
            .is_some_and(|history| history.amounts.into_iter().any(|amount| amount >= minimum))
    }
    pub(super) fn player_was_dealt_legendary_combat_damage(&self, player: Player) -> bool {
        self.player_combat_damage_this_turn()
            .is_some_and(|history| history.by_legendary_creature[player.index()])
    }
    pub(super) fn tracked_excess_damage(&self) -> u64 {
        let amount = self
            .state
            .combat_rules
            .as_ref()
            .and_then(|r| r.excess.as_ref())
            .map_or(0, |excess| {
                excess.dealt.saturating_sub(excess.lethal).max(0)
            });
        u64::try_from(amount).capacity("excess amass counter amount exhausted")
    }
    pub(super) fn clear_tracked_excess_damage(&mut self) {
        if let Some(state) = self.state.combat_rules.as_mut() {
            state.excess = None;
        }
    }
    pub(super) fn take_tracked_excess_damage(&mut self) -> u64 {
        let amount = self.tracked_excess_damage();
        self.clear_tracked_excess_damage();
        amount
    }
    pub(super) fn create_excess_tokens(&mut self, item: &SpellView, token: Card, tapped: bool) {
        let excess = self
            .state
            .combat_rules
            .as_mut()
            .and_then(|r| r.excess.take());
        if let Some(excess) = excess {
            let amount = excess.dealt.saturating_sub(excess.lethal).max(0) as u128;
            if amount > 0 {
                self.create_tokens(item.controller, token, amount, tapped);
            }
        }
    }
    pub(super) fn exile_excess_play(&mut self, item: &SpellView, next_turn: bool) {
        let excess = self
            .state
            .combat_rules
            .as_mut()
            .and_then(|r| r.excess.take());
        let Some(excess) = excess else { return };
        let amount = usize::try_from(excess.dealt.saturating_sub(excess.lethal).max(0))
            .unwrap_or(usize::MAX);
        let ids: Vec<_> = self.state.players[item.controller.index()]
            .library
            .iter()
            .rev()
            .filter(|&&id| self.state.objects[id as usize].is_card())
            .take(amount)
            .copied()
            .collect();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission(item.controller, event.after, next_turn);
            }
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn require_blocks(&mut self, item: &SpellView, filter: CreatureFilter) {
        let recipients: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && item.source.is_some_and(|source| {
                        self.creature_matches(filter, item.controller, source.object, *id as CardId)
                    })
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.add_block_requirements(recipients);
    }
    fn in_combat_phase(&self) -> bool {
        matches!(
            self.state.step,
            Step::BeginCombat
                | Step::Attackers
                | Step::Blockers
                | Step::FirstStrikeDamage
                | Step::CombatDamage
                | Step::EndCombat
        )
    }
    pub(super) fn prohibit_subject_blocks_this_combat(
        &mut self,
        item: &SpellView,
        subject: Subject,
    ) {
        if !self.in_combat_phase() {
            return;
        }
        for id in self.keyword_subjects(item, subject) {
            let reference = self.object_ref(id);
            let prohibited = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .cannot_block_this_combat;
            if !prohibited.contains(&reference) {
                prohibited.push(reference);
            }
        }
    }
    pub(super) fn require_subject_combat(
        &mut self,
        item: &SpellView,
        subject: Subject,
        requirement: CombatRequirement,
        duration: CombatRequirementDuration,
    ) {
        if duration == CombatRequirementDuration::ThisCombat && !self.in_combat_phase() {
            return;
        }
        let attacker = if requirement == CombatRequirement::BlockEventAttacker {
            let Some(attacker) = item.event_object.as_ref().map(|event| event.object) else {
                return;
            };
            if self.object_ref(attacker.card) != attacker
                || !self
                    .state
                    .attackers
                    .iter()
                    .any(|row| row.card == attacker.card)
            {
                return;
            }
            Some(attacker)
        } else {
            None
        };
        let mut blockers = self.keyword_subjects(item, subject);
        linear::order(&mut blockers, |&id| u128::from(id));
        blockers.dedup();
        let rows: Vec<_> = blockers
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| CombatRequirementRow {
                blocker: self.object_ref(id),
                attacker,
                require_attack: matches!(
                    requirement,
                    CombatRequirement::Attack | CombatRequirement::AttackOrBlock
                ),
                require_block: requirement != CombatRequirement::Attack,
                duration,
            })
            .collect();
        if !rows.is_empty() {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .creature_requirements
                .extend(rows);
        }
    }
    pub(super) fn restrict_blocker_power(&mut self, item: &SpellView, group: u16, minimum: i32) {
        let recipients: Vec<_> = item
            .targets
            .iter()
            .filter(|bound| bound.group == group && self.same_target_object(**bound))
            .filter_map(|bound| bound.object)
            .filter(|object| self.on_battlefield(object.card) && self.is_creature(object.card))
            .collect();
        if recipients.is_empty() {
            return;
        }
        let limits = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .blocker_power_limits;
        for attacker in recipients {
            if let Some(limit) = limits.iter_mut().find(|row| row.attacker == attacker) {
                limit.minimum = limit.minimum.min(minimum);
            } else {
                limits.push(BlockerPowerLimitView { attacker, minimum });
            }
        }
    }

    pub(super) fn prohibit_blocker_power_at_most(
        &mut self,
        item: &SpellView,
        subject: Subject,
        maximum: i32,
    ) {
        for id in self.keyword_subjects(item, subject) {
            if !self.on_battlefield(id) {
                continue;
            }
            let attacker = self.object_ref(id);
            let rows = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .blocker_power_ceilings;
            if let Some((_, bound)) = rows.iter_mut().find(|(object, _)| *object == attacker) {
                *bound = (*bound).max(maximum);
            } else {
                rows.push((attacker, maximum));
            }
        }
    }

    pub(super) fn require_blocker_qualities(
        &mut self,
        item: &SpellView,
        subject: Subject,
        keywords: Keywords,
        nonartifact_colors: u8,
    ) {
        let recipients: Vec<_> = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        let Some(last) = recipients.iter().map(|object| object.card as usize).max() else {
            return;
        };
        let rows = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .blocker_keyword_requirements;
        if rows.len() <= last {
            rows.resize(last + 1, None);
        }
        for attacker in recipients {
            let row = &mut rows[attacker.card as usize];
            if let Some(existing) = row
                .as_mut()
                .filter(|existing| existing.attacker == attacker)
            {
                existing.keywords = existing.keywords.union(keywords);
                existing.nonartifact_colors |= nonartifact_colors;
            } else {
                *row = Some(BlockerKeywordRequirementView {
                    attacker,
                    keywords,
                    nonartifact_colors,
                });
            }
        }
    }

    pub(super) fn restrict_blocker_colors(&mut self, recipients: &[CardId], color: ChoiceColor) {
        let colors = 1 << color.index();
        for &id in recipients {
            if !self.on_battlefield(id) {
                continue;
            }
            let attacker = self.object_ref(id);
            let restrictions = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .blocker_color_prohibitions;
            if let Some(row) = restrictions.iter_mut().find(|row| row.attacker == attacker) {
                row.colors |= colors;
            } else {
                restrictions.push(BlockerColorProhibitionView { attacker, colors });
            }
        }
    }

    pub(super) fn restrict_blocks_of_subjects(
        &mut self,
        item: &SpellView,
        subject: Subject,
        required_subtype: Option<&'static str>,
    ) {
        let recipients = self.keyword_subjects(item, subject);
        for id in recipients {
            if !self.on_battlefield(id) {
                continue;
            }
            let attacker = self.object_ref(id);
            let rows = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .blocker_restrictions;
            let slot = id as usize;
            if rows.len() <= slot {
                rows.resize(slot + 1, None);
            }
            let row = &mut rows[slot];
            if row
                .as_ref()
                .is_none_or(|stored| stored.attacker != attacker)
            {
                *row = Some(BlockerRestrictionView {
                    attacker,
                    unblockable: false,
                    required_subtypes: Vec::new(),
                });
            }
            let row = row.as_mut().or_rollback("blocker restriction");
            if let Some(subtype) = required_subtype {
                if !row.unblockable && !row.required_subtypes.contains(&subtype) {
                    row.required_subtypes.push(subtype);
                }
            } else {
                row.unblockable = true;
                row.required_subtypes.clear();
            }
        }
    }

    pub(super) fn restrict_blocks_of_controlled_creatures(
        &mut self,
        item: &SpellView,
        players: PlayerSet,
    ) {
        for player in self.program_players(players, item) {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .controlled_creatures_unblockable[player.index()] = true;
        }
    }

    pub(super) fn restrict_blocker_subtype(
        &mut self,
        item: &SpellView,
        subject: Subject,
        subtype: &'static str,
    ) {
        for id in self.keyword_subjects(item, subject) {
            if self.on_battlefield(id) {
                let row = BlockerSubtypeProhibitionView {
                    attacker: self.object_ref(id),
                    subtype,
                };
                let rows = &mut self
                    .state
                    .combat_rules
                    .get_or_insert_with(Default::default)
                    .blocker_subtype_prohibitions;
                if !rows.contains(&row) {
                    rows.push(row);
                }
            }
        }
    }

    pub(super) fn require_target_block(
        &mut self,
        item: &SpellView,
        attacker_group: Option<u16>,
        blocker: u16,
    ) {
        let selected = |group| {
            item.targets
                .iter()
                .find(|bound| bound.group == group && self.same_target_object(**bound))
                .and_then(|bound| bound.object)
                .filter(|object| self.on_battlefield(object.card))
        };
        let attacker = match attacker_group {
            Some(group) => selected(group),
            None => item.source.map(|source| source.object).filter(|object| {
                self.on_battlefield(object.card) && self.object_ref(object.card) == *object
            }),
        };
        if let (Some(attacker), Some(blocker)) = (attacker, selected(blocker))
            && attacker != blocker
        {
            self.state
                .combat_rules
                .get_or_insert_default()
                .creature_requirements
                .push(CombatRequirementRow {
                    blocker,
                    attacker: Some(attacker),
                    require_attack: false,
                    require_block: true,
                    duration: CombatRequirementDuration::ThisTurn,
                });
        }
    }

    pub(super) fn require_targets_blocked(&mut self, item: &SpellView, group: u16, all: bool) {
        let recipients: Vec<_> = item
            .targets
            .iter()
            .filter(|bound| bound.group == group && self.same_target_object(**bound))
            .filter_map(|bound| bound.object)
            .filter(|object| self.on_battlefield(object.card))
            .collect();
        if all {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .all_blockers_required
                .extend(recipients);
        } else {
            self.add_block_requirements(recipients);
        }
    }
    pub(super) fn require_subject_blocked(
        &mut self,
        item: &SpellView,
        subject: Subject,
        all: bool,
    ) {
        let recipients = self
            .keyword_subjects(item, subject)
            .into_iter()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        if all {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .all_blockers_required
                .extend(recipients);
        } else {
            self.add_block_requirements(recipients);
        }
    }
    fn add_block_requirements(&mut self, recipients: Vec<ObjectRef>) {
        let rules = self.state.combat_rules.get_or_insert_with(Default::default);
        // Repeated spells create independent requirements for the same object.
        rules.must_be_blocked.extend(recipients);
    }
    pub(super) fn destroy_combat_damaged_players_permanents(&mut self, item: &SpellView) {
        let mut damaged = [false; 2];
        if let Some(rules) = &self.state.combat_rules {
            for row in &rules.damaged_players {
                if item
                    .source
                    .is_some_and(|source| row.source == source.object)
                {
                    damaged[row.player.index()] = true;
                }
            }
        }
        let x = u64::from(item.x.or_rollback("announced X"));
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && damaged[object.controller.index()]
                    && self.current_kinds(id) & 2 == 0
                    && self.object_mana_value(id) == x
                    && !self.keywords(id).contains(Keywords::INDESTRUCTIBLE))
                .then_some(id)
            })
            .collect();
        let (events, sources) = self.destroy_ids_batch(ids);
        self.finish_zone_events(&events, &sources);
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn has_x_cost(&self) -> bool {
        match self.item.kind {
            StackKind::Spell => {
                self.flashback_counter_x()
                    || self.blight_x_cost()
                    || self.nonmana_x()
                    || self.payment_x_symbols() > 0
                    || match self.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .life_x_cost()
            }
            StackKind::ActivatedAbility { ability } => {
                match self.item.source {
                    Some(value) => value,
                    None => return false,
                }
                .card
                .activation_x_symbols(ability)
                    > 0
                    || match self.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .activation(ability)
                    .life_x_cost()
                    || match self.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .card
                    .activation(ability)
                    .nonmana_x()
            }
            _ => false,
        }
    }
}
