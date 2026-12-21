//! Selected source-counter facts belong to owned ability packets, not hot objects.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourceCounterQuantityView {
    pub kind: CounterKind,
    pub count: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn read_counter_amount(value: AmountValue, kinds: &mut Vec<CounterKind>) {
    match value {
        AmountValue::SourceTotalCounters => {
            for kind in CounterKind::ALL {
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
        AmountValue::SourceCounterQuantity(kind) => {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        AmountValue::Multiple { value, .. } | AmountValue::Divided { value, .. } => {
            read_counter_amount(*value, kinds)
        }
        AmountValue::Sum(values) => {
            for value in values {
                read_counter_amount(*value, kinds);
            }
        }
        _ => (),
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn read_target_counter_kinds(targets: TargetPlan, kinds: &mut Vec<CounterKind>) {
    targets.visit_target_predicates(|predicate| {
        if let TargetPredicate::ManaValueLessThanSourceCounter(kind) = predicate {
            read_counter_amount(AmountValue::SourceCounterQuantity(kind), kinds);
        }
        false
    });
    if let TargetPlan::Single(spec) = targets {
        match spec.rule {
            TargetRule::ManaValueExactly { amount, .. }
            | TargetRule::ManaValueAtMost { amount, .. } => read_counter_amount(amount, kinds),
            _ => {}
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn read_counter_kinds(program: &[Instruction], kinds: &mut Vec<CounterKind>) {
    for instruction in program {
        match *instruction {
            Instruction::AddMana(production) => {
                if let Some(kind) = production.source_counter_kind() {
                    read_counter_amount(AmountValue::SourceCounterQuantity(kind), kinds);
                }
            }
            Instruction::CreateTokensWithSourceCounters { .. }
            | Instruction::PutSourceCountersOnTargets => {
                for kind in CounterKind::ALL {
                    if !kinds.contains(&kind) {
                        kinds.push(kind);
                    }
                }
            }
            Instruction::Modal(modes)
            | Instruction::ModalRandom(modes)
            | Instruction::ModalOnce(modes)
            | Instruction::ModalOncePerTurn(modes)
            | Instruction::ModalUpToX { modes, .. }
            | Instruction::ModalUpToStat { modes, .. } => {
                for mode in modes {
                    read_counter_kinds(mode.program, kinds);
                    read_target_counter_kinds(mode.targets, kinds);
                }
            }
            Instruction::SelectLibraryTo(effect)
            | Instruction::SelectLibraryToHandRememberCount(effect)
            | Instruction::SelectLibraryToHandGainLifeIfLegendary { effect, .. }
            | Instruction::SelectLibraryToExileRemember(effect)
            | Instruction::SelectLibraryToRememberEntryCount { effect, .. }
            | Instruction::SelectLibraryThenMayTransform(effect)
            | Instruction::SelectLibraryThenReflexiveEquipment { effect, .. } => {
                for value in effect.sampled_amounts() {
                    read_counter_amount(value, kinds);
                }
            }
            Instruction::CounterUnlessPayCosts { costs, .. }
            | Instruction::MayPayCosts { costs, .. } => {
                for cost in costs {
                    for value in cost.extra_generic.into_iter().chain(cost.life) {
                        read_counter_amount(value, kinds);
                    }
                }
            }
            Instruction::MayPayGenericX {
                maximum: Some(value),
                ..
            } => {
                read_counter_amount(value, kinds);
            }
            Instruction::UpToTargets(value)
            | Instruction::RememberCount(value)
            | Instruction::DiscoverScaled(value)
            | Instruction::IfAmountAtLeast { value, .. }
            | Instruction::IfAmountParity { value, .. }
            | Instruction::PutLandCards { maximum: value, .. }
            | Instruction::PutHandFilteredUpTo { maximum: value, .. }
            | Instruction::IfTargetManaValueAtMostAmount { maximum: value, .. }
            | Instruction::DestroyTargetsAtMostManaValue(value)
            | Instruction::ChooseGraveyardCreatureReturnTappedAtMost(value)
            | Instruction::ChooseGraveyardPermanentReturnAtMost { amount: value, .. }
            | Instruction::DamageBattlefieldScaled { amount: value, .. }
            | Instruction::DamageCreaturesWithKeyword { amount: value, .. }
            | Instruction::DestroyManaValueExactly { amount: value, .. }
            | Instruction::DestroyNonlandsAtMostManaValue(value)
            | Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                maximum: value, ..
            }
            | Instruction::DiscardScaled(_, value)
            | Instruction::AddCastEntryCounters { amount: value, .. }
            | Instruction::SearchCreatureExactManaValueWithoutShuffle(value)
            | Instruction::SearchScaled { maximum: value, .. }
            | Instruction::DrawThenDiscardIfDrew { amount: value, .. }
            | Instruction::SetCreatureForm { base: value, .. }
            | Instruction::ScryScaled(value)
            | Instruction::AnimateTargetsScaled { size: value, .. }
            | Instruction::AnimateTargetsScaledKeepingColors { size: value, .. }
            | Instruction::MoveCountersFromSource { amount: value, .. }
            | Instruction::RevealTargetHandSubsetDiscard(value)
            | Instruction::DrawScaled(_, value)
            | Instruction::DrawRemembered(value)
            | Instruction::MayMillAmount(value)
            | Instruction::Mill(_, MillAmount::Amount(value))
            | Instruction::GainLifeScaled(_, value)
            | Instruction::LoseLifeScaled(_, value)
            | Instruction::OpponentSacrificeDiscardOrLoseLife {
                repetitions: value, ..
            }
            | Instruction::DrainLifeScaled(value)
            | Instruction::LoseOpponentGainSame(value)
            | Instruction::DamageScaled(value)
            | Instruction::DamageAllTargetsScaled(value)
            | Instruction::DistributeCountersScaled { total: value, .. }
            | Instruction::DamageRememberPlayersScaled(value)
            | Instruction::DamageWithControllerScaled {
                controller_damage: value,
                ..
            }
            | Instruction::AddColorlessScaled(value)
            | Instruction::AddColorlessScaledFor(_, value)
            | Instruction::AddManaScaled { amount: value, .. }
            | Instruction::AddManaChosenScaled { amount: value, .. }
            | Instruction::AddCombatRedScaled(value)
            | Instruction::Mobilize { amount: value, .. }
            | Instruction::CounterUnlessPayScaled { amount: value, .. }
            | Instruction::CastHandFreeUpTo(value)
            | Instruction::CastHandPermanentFreeUpTo(value)
            | Instruction::CastHandPermanentFreeAtManaValue(value)
            | Instruction::CastHandFreeUpToOfType { maximum: value, .. }
            | Instruction::PutCountersScaled { amount: value, .. }
            | Instruction::PutControlledCreatureCountersBelowToughness {
                threshold: value, ..
            }
            | Instruction::PutPlayerCountersScaled { amount: value, .. }
            | Instruction::PutPermanentCountersScaled { amount: value, .. }
            | Instruction::PutPermanentCountersWithColors { amount: value, .. }
            | Instruction::PutLegendaryPermanentCountersScaled { amount: value, .. }
            | Instruction::PutNamedPermanentCountersScaled { amount: value, .. }
            | Instruction::GrowScaled { amount: value, .. }
            | Instruction::GrowFilteredScaled { amount: value, .. }
            | Instruction::GrowCreaturesScaled { amount: value, .. }
            | Instruction::GrowPermanentGroupScaled { amount: value, .. }
            | Instruction::ReduceColoredSpellCostsThisTurn { amount: value, .. }
            | Instruction::CreateTokensScaled { amount: value, .. }
            | Instruction::CreateTokensForScaled { amount: value, .. }
            | Instruction::CreateTokensRepeated { amount: value, .. }
            | Instruction::CreateCopyTokensScaled { amount: value, .. }
            | Instruction::CreateCopiesOfEachTarget(value)
            | Instruction::CreateTokensAttackingScaled { amount: value, .. }
            | Instruction::CreateTokensWithSourceDeparture { amount: value, .. }
            | Instruction::EndureScaled { amount: value, .. }
            | Instruction::CreateSizedToken { size: value, .. }
            | Instruction::CreateSizedTokenForTargetPlayer { size: value, .. }
            | Instruction::CreateSizedTokenThenCleanup { power: value, .. }
            | Instruction::CreateSquareTokenThenCleanup { size: value, .. }
            | Instruction::CreateTokensWithCounters {
                counters: value, ..
            }
            | Instruction::CreateTokensEnteringWithCounters {
                counters: value, ..
            }
            | Instruction::CreateTokensThenCounters {
                counters: value, ..
            } => read_counter_amount(value, kinds),
            Instruction::CreateAttackingSourceCopyWithCounters(kind) => {
                read_counter_amount(AmountValue::SourceCounterQuantity(kind), kinds);
            }
            _ => (),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(
    clippy::box_collection,
    reason = "Absent facts keep the common owned packet one pointer wide"
)]
pub(super) fn counter_quantity_facts(
    program: &[Instruction],
    targets: TargetPlan,
    count: impl Fn(CounterKind) -> u64,
) -> Option<Box<Vec<SourceCounterQuantityView>>> {
    let mut kinds = Vec::new();
    read_counter_kinds(program, &mut kinds);
    read_target_counter_kinds(targets, &mut kinds);
    if kinds.is_empty() {
        return None;
    }
    Some(Box::new(
        kinds
            .into_iter()
            .map(|kind| SourceCounterQuantityView {
                kind,
                count: count(kind),
            })
            .collect(),
    ))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn refresh_counter_quantities(&mut self, count: impl Fn(CounterKind) -> u64) {
        if let Some(facts) = &mut self.source_counter_lki {
            for fact in facts.iter_mut() {
                fact.count = count(fact.kind);
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn source_counter_quantity_live(
        &self,
        source: ObjectRef,
        kind: CounterKind,
    ) -> Option<u64> {
        self.state
            .objects
            .get(source.card as usize)
            .filter(|object| object.generation == source.generation)
            .map(|_| self.counter_count(source.card, kind))
    }
    pub(super) fn refresh_local_source_counter_quantities(&self, item: &mut SpellView) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if item.source_counter_lki.is_some()
            && self
                .state
                .objects
                .get(source.card as usize)
                .is_some_and(|object| object.generation == source.generation)
        {
            item.refresh_counter_quantities(|kind| {
                self.source_counter_quantity_live(source, kind)
                    .expect("exact live quantity source")
            });
        }
    }
    pub(super) fn capture_source_counter_departure(&mut self, before: &ObjectView) {
        for item in self
            .state
            .stack
            .iter_mut()
            .chain(&mut self.state.pending_triggers)
            .chain(&mut self.state.ordering_triggers)
            .chain(self.state.resolving.iter_mut().map(|r| &mut r.item))
            .chain(self.state.announcing.iter_mut().map(|a| &mut a.item))
            .chain(
                self.state
                    .activation_payment
                    .iter_mut()
                    .map(|p| &mut p.item),
            )
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter_mut()
                    .flat_map(|frames| frames.iter_mut())
                    .map(|frame| &mut frame.announcement.item),
            )
        {
            item.visit_with_captured_copies_mut(|item| {
                if item
                    .source
                    .is_some_and(|source| source.object == before.reference)
                {
                    if before.zone == Zone::Battlefield {
                        item.remember_source_types_at_departure(before);
                        item.remember_pending_backup_source(before);
                        if item.source_counter_lki.is_some()
                            && item.program().is_some_and(|(_, program)| {
                                program.iter().any(|instruction| {
                                    matches!(
                                        instruction,
                                        Instruction::CreateAttackingSourceCopyWithCounters(_)
                                    )
                                })
                            })
                        {
                            item.source_copy_recipe = Some(Box::new(
                                before
                                    .copy_recipe
                                    .unwrap_or_else(|| CopyRecipe::new(before.card)),
                            ));
                        }
                    }
                    item.refresh_counter_quantities(|kind| before.counters.get(kind));
                }
            });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn blocker_subtype_excluded(&self, attacker: CardId, blocker: CardId) -> bool {
        let exact = self.object_ref(attacker);
        if self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules
                .blocker_subtype_prohibitions
                .iter()
                .any(|row| row.attacker == exact && self.has_subtype(blocker, row.subtype))
        }) {
            return true;
        }
        self.state.objects[attacker as usize].card.static_ability_groups().iter().any(|group| {
            group.fragments.iter().any(|fragment| {
                let crate::cards::StaticAbilityFragment::CannotBeBlockedBySubtype(subtype) = *fragment else { return false; };
                self.has_subtype(blocker, subtype)
                    && self.continuous_fragment_available(attacker, |fragment| {
                        matches!(fragment, crate::cards::StaticAbilityFragment::CannotBeBlockedBySubtype(value) if *value == subtype)
                    })
            })
        })
    }
}
