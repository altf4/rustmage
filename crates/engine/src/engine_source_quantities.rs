//! Opt-in public source quantities. No history rows or hot-object fields.
use super::*;
use crate::cards::LibraryLook;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SourceQuantityView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutations: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noted_life: Option<i128>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<i128>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<i128>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen_creature_type: Option<crate::cards::CreatureType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equipment_count: Option<u64>,
    /// Exact Equipment incarnations attached to the source before departure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_equipment: Option<Box<[ObjectRef]>>,
    /// Signed source facts for an intervening creature-stat comparison.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_comparison: Option<CreatureComparisonFacts>,
    /// This exact explorer's current or last-known battlefield characteristics.
    #[serde(skip)]
    pub(super) explorer: Option<ExplorerView>,
    /// Tracks the uninterrupted source-control duration of the pending ability.
    #[serde(skip)]
    pub(super) source_control_lost: Option<bool>,
    /// A "for as long as this remains" duration can expire on phasing even
    /// when the exact source phases back in before its trigger resolves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) source_presence_lost: Option<bool>,
    /// Whether the exact source stopped remaining tapped while this ability waited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) source_tap_duration_ended: Option<bool>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct SelectedQuantities {
    mutations: bool,
    noted_life: bool,
    power: bool,
    colors: bool,
    toughness: bool,
    equipment: bool,
    attached_equipment: bool,
    explorer: bool,
    source_control: bool,
    source_presence: bool,
    source_tapped: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn selected(program: &[Instruction]) -> SelectedQuantities {
    fn amount(value: AmountValue, result: &mut SelectedQuantities) {
        match value {
            AmountValue::SourceMutations => result.mutations = true,
            AmountValue::SourcePower | AmountValue::DeathPowerAboveSource => result.power = true,
            AmountValue::SourceToughness => result.toughness = true,
            AmountValue::SourceEquipmentCount => result.equipment = true,
            AmountValue::Multiple { value, .. } | AmountValue::Divided { value, .. } => {
                amount(*value, result)
            }
            AmountValue::Sum(values) => {
                for value in values {
                    amount(*value, result);
                }
            }
            _ => (),
        }
    }
    let mut result = SelectedQuantities::default();
    for instruction in program {
        match *instruction {
            Instruction::DrawIfLifeAtLeastSourceNote | Instruction::NoteControllerLife => {
                result.noted_life = true
            }
            Instruction::SearchSharingSourceColor { .. } => result.colors = true,
            Instruction::IfEnteringPowerGreaterThanSource { .. }
            | Instruction::CreateTokenSizedFromSourcePower { .. }
            | Instruction::CastLibraryTopUpToSourcePower { .. } => result.power = true,
            Instruction::Modal(modes)
            | Instruction::ModalRandom(modes)
            | Instruction::ModalOnce(modes)
            | Instruction::ModalOncePerTurn(modes)
            | Instruction::ModalUpToX { modes, .. }
            | Instruction::ModalUpToStat { modes, .. } => {
                for mode in modes {
                    let nested = selected(mode.program);
                    result.mutations |= nested.mutations;
                    result.noted_life |= nested.noted_life;
                    result.power |= nested.power;
                    result.colors |= nested.colors;
                    result.toughness |= nested.toughness;
                    result.equipment |= nested.equipment;
                    result.attached_equipment |= nested.attached_equipment;
                    result.explorer |= nested.explorer;
                    result.source_control |= nested.source_control;
                    result.source_presence |= nested.source_presence;
                    result.source_tapped |= nested.source_tapped;
                }
            }
            Instruction::CounterUnlessPayCosts { costs, .. }
            | Instruction::MayPayCosts { costs, .. } => {
                for cost in costs {
                    for value in cost.extra_generic.into_iter().chain(cost.life) {
                        amount(value, &mut result);
                    }
                }
            }
            Instruction::SetPermanentGroupBaseStats {
                power, toughness, ..
            }
            | Instruction::SetResolvedBaseStats {
                power, toughness, ..
            } => {
                result.power |= [power, toughness].contains(&Some(ResolvedStatValue::SourcePower));
                result.toughness |=
                    [power, toughness].contains(&Some(ResolvedStatValue::SourceToughness));
            }
            Instruction::CreateSizedAttackingToken { size: value, .. }
            | Instruction::GrowResolved { value, .. }
            | Instruction::IfResolvedStatAtLeast { value, .. } => {
                result.power |= value == ResolvedStatValue::SourcePower;
                result.toughness |= value == ResolvedStatValue::SourceToughness;
            }
            Instruction::SetBaseStatsFromSource { .. }
            | Instruction::AnimateTargetsWithSourceStats(_) => {
                result.power = true;
                result.toughness = true;
            }
            Instruction::DestroyOthersIfSourcePowerTwenty => result.power = true,
            Instruction::PreventTargetControllerUntapWhileSourceTapped
            | Instruction::DoubleTargetTriggersWhileSourceTapped
            | Instruction::AnimateTargetsWhileSourceTapped { .. }
            | Instruction::AnimateArtifactTargetsWhileSourceTapped { .. } => {
                result.source_tapped = true
            }
            Instruction::GainControlWithoutAbilitiesOrCombatUntilSourceLeaves => {
                result.source_presence = true;
            }
            Instruction::GainControlTargetsWhileSourceControlled
            | Instruction::GrantKeywordsWhileSourceControlled(_)
            | Instruction::PreventEntryResultAttackAndBlockWhileSourceControlled => {
                result.source_control = true;
            }
            Instruction::Explore(Subject::Source) => result.explorer = true,
            Instruction::ExploreRepeated {
                subject,
                amount: value,
            } => {
                result.explorer |= subject == Subject::Source;
                amount(value, &mut result);
            }
            Instruction::ReturnToBattlefieldThenExplore(value) => amount(value, &mut result),
            Instruction::AttachPriorSourceEquipment { .. } => result.attached_equipment = true,
            Instruction::SelectLibraryTo(effect)
            | Instruction::SelectLibraryToHandRememberCount(effect)
            | Instruction::SelectLibraryToHandGainLifeIfLegendary { effect, .. }
            | Instruction::SelectLibraryToExileRemember(effect)
            | Instruction::SelectLibraryToRememberEntryCount { effect, .. }
            | Instruction::SelectLibraryThenMayTransform(effect)
            | Instruction::SelectLibraryThenReflexiveEquipment { effect, .. } => {
                for value in effect.sampled_amounts() {
                    amount(value, &mut result);
                }
            }
            Instruction::UpToTargets(value)
            | Instruction::ReduceNextInstantSorceryCostThisTurn(value)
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
            | Instruction::DiscardScaled(_, value)
            | Instruction::AddCastEntryCounters { amount: value, .. }
            | Instruction::SearchCreatureExactManaValueWithoutShuffle(value)
            | Instruction::ExileUntilPermanents { amount: value, .. }
            | Instruction::SearchScaled { maximum: value, .. }
            | Instruction::DrawThenDiscardIfDrew { amount: value, .. }
            | Instruction::SetCreatureForm { base: value, .. }
            | Instruction::ScryScaled(value)
            | Instruction::AnimateTargetsScaled { size: value, .. }
            | Instruction::AnimateTargetsScaledKeepingColors { size: value, .. }
            | Instruction::MoveCountersFromSource { amount: value, .. }
            | Instruction::RevealTargetHandSubsetDiscard(value)
            | Instruction::DrawScaled(_, value)
            | Instruction::SacrificeAndCount { amount: value, .. }
            | Instruction::AdditionalLandPlaysScaled(value)
            | Instruction::MayDeployFromHandOrGraveyardAtMost {
                maximum_mana_value: value,
                ..
            }
            | Instruction::DrawRemembered(value)
            | Instruction::MayMillAmount(value)
            | Instruction::Mill(_, MillAmount::Amount(value))
            | Instruction::GainLifeScaled(_, value)
            | Instruction::LoseLifeScaled(_, value)
            | Instruction::DrainLifeScaled(value)
            | Instruction::LoseOpponentGainSame(value)
            | Instruction::DamageScaled(value)
            | Instruction::DamageAllTargetsScaled(value)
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
            | Instruction::PutPlayerCountersScaled { amount: value, .. }
            | Instruction::PutPermanentCountersScaled { amount: value, .. }
            | Instruction::PutPermanentCountersWithColors { amount: value, .. }
            | Instruction::PutLegendaryPermanentCountersScaled { amount: value, .. }
            | Instruction::PutNamedPermanentCountersScaled { amount: value, .. }
            | Instruction::GrowScaled { amount: value, .. }
            | Instruction::GrowFilteredScaled { amount: value, .. }
            | Instruction::GrowCreaturesScaled { amount: value, .. }
            | Instruction::GrowPermanentGroupScaled { amount: value, .. }
            | Instruction::CreateTokensScaled { amount: value, .. }
            | Instruction::CreateTokensForScaled { amount: value, .. }
            | Instruction::CreateTokensRepeated { amount: value, .. }
            | Instruction::CreateTokensAttackingScaled { amount: value, .. }
            | Instruction::CreateTokensWithSourceDeparture { amount: value, .. }
            | Instruction::EndureScaled { amount: value, .. }
            | Instruction::CreateSizedToken { size: value, .. }
            | Instruction::CreateSizedTokenForTargetPlayer { size: value, .. }
            | Instruction::CreateTokensWithCounters {
                counters: value, ..
            }
            | Instruction::CreateTokensEnteringWithCounters {
                counters: value, ..
            }
            | Instruction::CreateTokensThenCounters {
                counters: value, ..
            } => amount(value, &mut result),
            _ => (),
        }
    }
    result
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn source_quantity_packets(&self) -> impl Iterator<Item = &SpellView> {
        self.state
            .stack
            .iter()
            .chain(&self.state.pending_triggers)
            .chain(&self.state.ordering_triggers)
            .chain(self.state.resolving.iter().map(|r| &r.item))
            .chain(self.state.announcing.iter().map(|a| &a.item))
            .chain(self.state.activation_payment.iter().map(|p| &p.item))
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|frames| frames.iter())
                    .map(|frame| &frame.announcement.item),
            )
            .flat_map(SpellView::with_captured_copies)
    }
    fn visit_source_quantity_packets_mut(&mut self, mut visit: impl FnMut(&mut SpellView)) {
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
            item.visit_with_captured_copies_mut(&mut visit);
        }
    }

    pub(super) fn has_waiting_tap_duration(&self) -> bool {
        self.source_quantity_packets().any(|item| {
            item.source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_tap_duration_ended == Some(false))
        })
    }

    pub(super) fn end_waiting_tap_durations(&mut self, sources: &[ObjectRef]) {
        self.visit_source_quantity_packets_mut(|item| {
            if item
                .source
                .is_some_and(|source| sources.contains(&source.object))
                && let Some(facts) = &mut item.source_quantity_lki
                && facts.source_tap_duration_ended == Some(false)
            {
                facts.source_tap_duration_ended = Some(true);
            }
        });
    }

    /// As with an active source-linked duration, a pending one cannot restart
    /// by regaining the original source after it ceased to be controlled.
    pub(super) fn end_waiting_source_control(
        &mut self,
        sources: &[ObjectRef],
        new_controller: Option<Player>,
    ) {
        self.visit_source_quantity_packets_mut(|item| {
            if new_controller != Some(item.controller)
                && item
                    .source
                    .is_some_and(|source| sources.contains(&source.object))
                && let Some(facts) = &mut item.source_quantity_lki
            {
                if facts.source_control_lost.is_some() {
                    facts.source_control_lost = Some(true);
                }
                if new_controller.is_none() && facts.source_presence_lost.is_some() {
                    facts.source_presence_lost = Some(true);
                }
            }
        });
    }

    pub(super) fn equipped_creature_count(&self, player: Player) -> u128 {
        self.state
            .attachment_sources
            .iter()
            .filter_map(|&id| {
                let recipient = self.state.objects[id as usize].attached_to?;
                let creature = &self.state.objects[recipient.card as usize];
                (creature.controller == player
                    && ability_world::CharacteristicWorld::equipment_attached_to(
                        self, id, recipient,
                    )
                    && self.is_creature(recipient.card))
                .then_some(recipient)
            })
            .collect::<std::collections::HashSet<_>>()
            .len() as u128
    }
    pub(super) fn source_equipment_count(&self, source: ObjectRef) -> Option<u64> {
        (self.on_battlefield(source.card) && self.object_ref(source.card) == source).then(|| {
            self.source_equipment_refs(source)
                .count()
                .try_into()
                .capacity("equipment quantity exhausted")
        })
    }
    pub(super) fn source_equipment_refs(
        &self,
        source: ObjectRef,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(move |(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.attached_to == Some(source)
                    && self.has_subtype(id, "Equipment"))
                .then(|| self.object_ref(id))
            })
    }
    pub(super) fn source_life_note(&self, object: ObjectRef) -> Option<i128> {
        self.state
            .noted_life
            .as_ref()?
            .iter()
            .find(|(source, _)| *source == object)
            .map(|(_, life)| *life)
    }
    pub(super) fn set_source_life_note(&mut self, object: ObjectRef, life: i128) {
        if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
            let notes = self.state.noted_life.get_or_insert_with(Default::default);
            if let Some((_, note)) = notes.iter_mut().find(|(source, _)| *source == object) {
                *note = life;
            } else {
                notes.push((object, life));
            }
        }
        self.visit_source_quantity_packets_mut(|item| {
            if item.source.is_some_and(|s| s.object == object)
                && let Some(facts) = item.source_quantity_lki.as_mut()
            {
                facts.noted_life = Some(life);
            }
        });
    }
    pub(super) fn source_quantity_facts(
        &self,
        program: &[Instruction],
        targets: TargetPlan,
        source: &ObjectView,
        compare_cast_mana_to_power: bool,
    ) -> Option<Box<SourceQuantityView>> {
        let mut quantities = selected(program);
        quantities.power |= targets.reads_source_power() || compare_cast_mana_to_power;
        let chosen_type = targets.reads_source_creature_type() || reads_chosen_type(program);
        (quantities != SelectedQuantities::default() || chosen_type).then(|| {
            Box::new(SourceQuantityView {
                mutations: quantities
                    .mutations
                    .then(|| self.mutation_count(source.reference)),
                noted_life: quantities
                    .noted_life
                    .then(|| self.source_life_note(source.reference))
                    .flatten(),
                colors: quantities.colors.then_some(source.colors),
                power: quantities.power.then_some(
                    if source.zone == Zone::Battlefield && !source.is_creature() {
                        0
                    } else {
                        source.power
                    },
                ),
                creature_comparison: None,
                source_control_lost: quantities.source_control.then_some(false),
                source_presence_lost: quantities.source_presence.then_some(false),
                source_tap_duration_ended: quantities.source_tapped.then_some(false),
                explorer: quantities.explorer.then(|| ExplorerView::from_view(source)),
                chosen_creature_type: if chosen_type {
                    match source.entry_choice {
                        Some(EntryChoiceValue::CreatureType(kind)) => Some(kind),
                        _ => None,
                    }
                } else {
                    None
                },
                toughness: quantities.toughness.then_some(if source.is_creature() {
                    source.toughness
                } else {
                    0
                }),
                equipment_count: quantities
                    .equipment
                    .then(|| self.source_equipment_count(source.reference).unwrap_or(0)),
                attached_equipment: quantities
                    .attached_equipment
                    .then(|| self.source_equipment_refs(source.reference).collect()),
            })
        })
    }
    /// Bind to the final immutable activation program, not a same-index printed
    /// ability on a borrower or acquired recipient. Only requested facts allocate.
    pub(super) fn bind_activation_source_quantities(
        &self,
        item: &mut SpellView,
        program: &[Instruction],
    ) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if !self
            .state
            .objects
            .get(source.card as usize)
            .is_some_and(|object| object.generation == source.generation)
        {
            // A mana payment may already have sacrificed the source. Its exact
            // departure facts must survive final payment of the parent ability.
            return;
        }
        let targets = item.program().map_or(TargetPlan::NONE, |(plan, _)| plan);
        item.source_counter_lki =
            card_quantities::counter_quantity_facts(program, targets, |kind| {
                self.source_counter_quantity_live(source, kind)
                    .expect("exact activated quantity source")
            });
        if selected(program) != SelectedQuantities::default()
            || reads_chosen_type(program)
            || targets.reads_source_creature_type()
            || targets.reads_source_power()
        {
            let control_lost = item
                .source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_control_lost == Some(true));
            let presence_lost = item
                .source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_presence_lost == Some(true));
            let tap_ended = item
                .source_quantity_lki
                .as_ref()
                .is_some_and(|facts| facts.source_tap_duration_ended == Some(true));
            item.source_quantity_lki =
                self.source_quantity_facts(program, targets, &self.object_view(source.card), false);
            if control_lost
                && let Some(facts) = &mut item.source_quantity_lki
                && facts.source_control_lost.is_some()
            {
                facts.source_control_lost = Some(true);
            }
            if presence_lost
                && let Some(facts) = &mut item.source_quantity_lki
                && facts.source_presence_lost.is_some()
            {
                facts.source_presence_lost = Some(true);
            }
            if tap_ended
                && let Some(facts) = &mut item.source_quantity_lki
                && facts.source_tap_duration_ended.is_some()
            {
                facts.source_tap_duration_ended = Some(true);
            }
        } else {
            item.source_quantity_lki = None;
        }
    }
    /// The local paying packet is outside State during its own source costs.
    /// Refresh after counter payment and before any source-departure cost.
    pub(super) fn refresh_local_source_quantities(&self, item: &mut SpellView) {
        let Some(source) = item.source.map(|source| source.object) else {
            return;
        };
        if item.source_quantity_lki.is_none()
            || !self
                .state
                .objects
                .get(source.card as usize)
                .is_some_and(|object| object.generation == source.generation)
        {
            return;
        }
        let view = self.object_view(source.card);
        let saved = item.source_quantity_lki.as_mut().unwrap();
        if saved.mutations.is_some() {
            saved.mutations = Some(self.mutation_count(source));
        }
        if saved.colors.is_some() {
            saved.colors = Some(view.colors);
        }
        if saved.power.is_some() {
            saved.power = Some(if view.zone == Zone::Battlefield && !view.is_creature() {
                0
            } else {
                view.power
            });
        }
        if saved.toughness.is_some() {
            saved.toughness = Some(if view.is_creature() {
                view.toughness
            } else {
                0
            });
        }
        if saved.equipment_count.is_some() {
            saved.equipment_count = Some(self.source_equipment_count(source).unwrap_or(0));
        }
        if saved.attached_equipment.is_some() {
            saved.attached_equipment = Some(self.source_equipment_refs(source).collect());
        }
        if saved.explorer.is_some() {
            saved.explorer = Some(ExplorerView::from_view(&view));
        }
    }
    /// Freeze before ANY member commits. Live queries remain authoritative until
    /// the source actually leaves; a failed/skipped move cannot bind a new object.
    pub(super) fn capture_source_quantities<'a>(
        &mut self,
        before: impl IntoIterator<Item = &'a ObjectView>,
    ) {
        if !self
            .source_quantity_packets()
            .any(|item| item.source_quantity_lki.is_some())
        {
            return;
        }
        let facts: Vec<_> = before
            .into_iter()
            .filter_map(|source| {
                if source.zone != Zone::Battlefield {
                    return None;
                }
                let mut selected = SelectedQuantities::default();
                for item in self.source_quantity_packets().filter(|item| {
                    item.source
                        .is_some_and(|identity| identity.object == source.reference)
                }) {
                    if let Some(facts) = &item.source_quantity_lki {
                        selected.power |= facts.power.is_some();
                        selected.mutations |= facts.mutations.is_some();
                        selected.colors |= facts.colors.is_some();
                        selected.toughness |= facts.toughness.is_some();
                        selected.equipment |= facts.equipment_count.is_some();
                        selected.attached_equipment |= facts.attached_equipment.is_some();
                        selected.explorer |= facts.explorer.is_some();
                    }
                }
                (selected != SelectedQuantities::default()).then(|| {
                    (
                        source.reference,
                        SourceQuantityView {
                            mutations: selected
                                .mutations
                                .then(|| self.mutation_count(source.reference)),
                            noted_life: None,
                            colors: selected.colors.then_some(source.colors),
                            power: selected.power.then_some(if source.is_creature() {
                                source.power
                            } else {
                                0
                            }),
                            creature_comparison: None,
                            source_control_lost: None,
                            source_presence_lost: None,
                            source_tap_duration_ended: None,
                            explorer: selected.explorer.then(|| ExplorerView::from_view(source)),
                            chosen_creature_type: None,
                            toughness: selected.toughness.then_some(if source.is_creature() {
                                source.toughness
                            } else {
                                0
                            }),
                            equipment_count: selected.equipment.then(|| {
                                self.source_equipment_count(source.reference).unwrap_or(0)
                            }),
                            attached_equipment: selected
                                .attached_equipment
                                .then(|| self.source_equipment_refs(source.reference).collect()),
                        },
                    )
                })
            })
            .collect();
        if facts.is_empty() {
            return;
        }
        self.visit_source_quantity_packets_mut(|item| {
            if let Some(saved) = &mut item.source_quantity_lki
                && let Some((_, frozen)) = facts
                    .iter()
                    .find(|(object, _)| item.source.is_some_and(|source| *object == source.object))
            {
                if saved.colors.is_some() {
                    saved.colors = frozen.colors;
                }
                if saved.power.is_some() {
                    saved.power = frozen.power;
                }
                if saved.mutations.is_some() {
                    saved.mutations = frozen.mutations;
                }
                if saved.toughness.is_some() {
                    saved.toughness = frozen.toughness;
                }
                if saved.equipment_count.is_some() {
                    saved.equipment_count = frozen.equipment_count;
                }
                if saved.attached_equipment.is_some() {
                    saved.attached_equipment = frozen.attached_equipment.clone();
                }
                if saved.explorer.is_some() {
                    saved.explorer = frozen.explorer;
                }
            }
        });
    }
    pub(super) fn source_toughness(&self, item: &SpellView) -> u128 {
        let Some(source) = item.source else {
            return 0;
        };
        let value = if self.on_battlefield(source.object.card)
            && self.object_ref(source.object.card) == source.object
        {
            if self.is_creature(source.object.card) {
                self.stats(source.object.card).toughness
            } else {
                0
            }
        } else {
            item.source_quantity_lki
                .as_ref()
                .and_then(|f| f.toughness)
                .unwrap_or(0)
        };
        // An ordinary calculated +X/+X bonus treats a negative X as zero (CR107.1b).
        value.max(0) as u128
    }
    pub(super) fn signed_source_power(&self, item: &SpellView) -> i128 {
        item.source.map_or(0, |source| {
            if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
                self.stats(source.id).power
            } else {
                item.source_quantity_lki
                    .as_ref()
                    .and_then(|facts| facts.power)
                    .unwrap_or(source.facts.power)
            }
        })
    }
    pub(super) fn source_equipment_quantity(&self, item: &SpellView) -> u128 {
        let Some(source) = item.source else {
            return 0;
        };
        u128::from(
            self.source_equipment_count(source.object)
                .unwrap_or_else(|| {
                    item.source_quantity_lki
                        .as_ref()
                        .and_then(|f| f.equipment_count)
                        .unwrap_or(0)
                }),
        )
    }
    pub(super) fn source_quantity_guard(&self, item: &SpellView) -> bool {
        let StackKind::TriggeredAbility { ability } = item.kind else {
            return true;
        };
        item.trigger_definition().triggers()[usize::from(ability)]
            .condition
            .event()
            != TriggerCondition::SelfAttacksIfEquipped
            || self.source_equipment_quantity(item) > 0
    }
}

fn reads_chosen_type(program: &[Instruction]) -> bool {
    fn filter(value: crate::cards::LibrarySelectionFilter) -> bool {
        use crate::cards::LibrarySelectionFilter as F;
        match value {
            F::SourceChosenCreatureType => true,
            F::AnyOf(rows) | F::AllOf(rows) => rows.iter().any(|row| filter(*row)),
            _ => false,
        }
    }
    program.iter().any(|instruction| match instruction {
        Instruction::SelectLibrary(spec) => filter(spec.filter),
        Instruction::SelectLibraryTo(effect)
        | Instruction::SelectLibraryToHandRememberCount(effect)
        | Instruction::SelectLibraryToHandGainLifeIfLegendary { effect, .. }
        | Instruction::SelectLibraryToExileRemember(effect)
        | Instruction::SelectLibraryToRememberEntryCount { effect, .. }
        | Instruction::SelectLibraryThenMayTransform(effect)
        | Instruction::SelectLibraryThenReflexiveEquipment { effect, .. } => {
            filter(effect.spec.filter)
                || match effect.look {
                    LibraryLook::UntilMatch(quality)
                    | LibraryLook::UntilMatchBelowManaValue {
                        filter: quality, ..
                    }
                    | LibraryLook::UntilMatchAboveManaValue {
                        filter: quality, ..
                    } => filter(quality),
                    _ => false,
                }
        }
        Instruction::Modal(modes)
        | Instruction::ModalRandom(modes)
        | Instruction::ModalOnce(modes)
        | Instruction::ModalOncePerTurn(modes)
        | Instruction::ModalUpToX { modes, .. }
        | Instruction::ModalUpToStat { modes, .. } => modes.iter().any(|mode| {
            mode.targets.reads_source_creature_type() || reads_chosen_type(mode.program)
        }),
        _ => false,
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// A linked as-entry choice belongs to this ability acquisition, even if a later copy masks it.
    pub(super) fn source_chosen_creature_type(
        &self,
        item: &SpellView,
    ) -> Option<crate::cards::CreatureType> {
        item.source_quantity_lki
            .as_ref()
            .and_then(|facts| facts.chosen_creature_type)
    }
}
