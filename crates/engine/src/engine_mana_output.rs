//! Owned recipe and choices for mana whose costs may change its quantity.
use super::*;
use crate::cards::{ChoiceColor, ManaSplit};
use ability_world::CharacteristicWorld;

/// Allocation of one exact quantity across the allowed mana types. Capacities
/// are zero for prohibited colors. Guided choices also have to satisfy any
/// enclosing payment, which can exclude allocations inside these bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaCombinationChoiceView {
    pub amount: u64,
    pub capacity: Mana,
    pub guided: bool,
}
impl ManaCombinationChoiceView {
    pub fn contains_allocation(self, production: Mana) -> bool {
        source_counter_cost::CounterMana {
            capacity: self.capacity,
        }
        .contains(self.amount, production)
    }
}

/// Exact capacity bounds for one color. The other receives the remaining amount.
/// A guided payment additionally requires checked membership in the enclosing
/// payment. The legal subset of a guided range may be noncontiguous.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaSplitChoiceView {
    pub first: ChoiceColor,
    pub second: ChoiceColor,
    pub total: u64,
    pub minimum_first: u32,
    pub maximum_first: u32,
    pub guided: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaSplitChoiceView {
    fn split(self) -> ManaSplit {
        ManaSplit {
            first: self.first,
            second: self.second,
            total: self.total,
        }
    }
    /// Checks the allocation and storage bounds. Use the game membership query
    /// to also check any guided payment.
    pub fn contains_allocation(self, production: Mana) -> bool {
        let amount = production[self.first.index()];
        (self.minimum_first..=self.maximum_first).contains(&amount)
            && self.split().contains(production)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ManaOutputChoice {
    Color(u8),
    Allocation(Mana),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManaOutput {
    pub recipe: ManaProduction,
    /// A donor or grantor can leave while the mana ability's costs are paid.
    pub words: TextChanges,
    pub choice: Option<ManaOutputChoice>,
    pub instance: mana_announcements::ManaActivationKey,
    pub controller: Player,
    pub quality: Option<mana_lots::Quality>,
    pub source_amount: i128,
    /// Only speculative not-yet-payable starts carry this cost.
    pub deferred_cost: Option<ManaCost>,
    pub resume: Option<Box<Pending>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaOutput {
    pub(super) fn new<W: CharacteristicWorld + ?Sized>(
        world: &W,
        recipe: ManaProduction,
        words: TextChanges,
        selected: Mana,
        instance: mana_announcements::ManaActivationKey,
        controller: Player,
        quality: Option<mana_lots::Quality>,
    ) -> Self {
        let recipe = match recipe.base() {
            base @ ManaProduction::ChosenColor(_) => base.in_world(world, instance.source.card),
            base => base,
        };
        let choice = match recipe {
            ManaProduction::Devotion | ManaProduction::ColorAmounts(_) if selected == [0; 6] => {
                Some(ManaOutputChoice::Allocation(selected))
            }
            ManaProduction::Choice { .. }
            | ManaProduction::Devotion
            | ManaProduction::ColorAmounts(_)
            | ManaProduction::TapChoiceAtCreaturePowerThreshold { .. }
            | ManaProduction::AnyColorChangingSource(_)
            | ManaProduction::ChoiceStat { .. }
            | ManaProduction::ControlledLandManaTypes { .. }
            | ManaProduction::LandManaColors { .. }
            | ManaProduction::BasicLandManaColors
            | ManaProduction::TapSourcePowerChoice { .. }
            | ManaProduction::TapGreatestControlledCreaturePower { .. }
            | ManaProduction::DistinctCreaturePowers
            | ManaProduction::LinkedExileCardColor
            | ManaProduction::GraveyardCardColors
            | ManaProduction::SourceColorsWithOtherActivation
            | ManaProduction::SourceColors
            | ManaProduction::CommanderIdentity
            | ManaProduction::TapLegendaryPermanentColor
            | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor => {
                let mut colors = selected.iter().enumerate().filter(|(_, n)| **n != 0);
                colors.next().and_then(|(color, _)| {
                    colors
                        .next()
                        .is_none()
                        .then_some(ManaOutputChoice::Color(color as u8))
                })
            }
            ManaProduction::Combination { .. }
            | ManaProduction::DistinctColorPair { .. }
            | ManaProduction::SourcePowerSplit { .. }
            | ManaProduction::Split(_)
                if selected != [0; 6] =>
            {
                Some(ManaOutputChoice::Allocation(selected))
            }
            _ => None,
        };
        Self {
            recipe,
            words,
            choice,
            instance,
            controller,
            quality,
            // A projected activation may need the source's last quantity after
            // its costs. Live packets refresh that quantity before departure.
            source_amount: match recipe {
                ManaProduction::SourcePower { .. }
                | ManaProduction::TapSourcePowerChoice { .. }
                | ManaProduction::SourcePowerSplit { .. } => world.power(instance.source.card),
                _ => recipe.source_counter_kind().map_or(0, |kind| {
                    i128::from(world.counter_count(instance.source.card, kind))
                }),
            },
            deferred_cost: None,
            resume: None,
        }
    }
    pub(super) fn fallback_amount(&self, item: &SpellView) -> i128 {
        if let Some(kind) = self.recipe.source_counter_kind() {
            item.source_counter_lki
                .iter()
                .flat_map(|rows| rows.iter())
                .find(|row| row.kind == kind)
                .map_or(self.source_amount, |row| i128::from(row.count))
        } else {
            item.source.or_rollback("mana source").facts.power
        }
    }
    pub(super) fn domain<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        fallback: i128,
    ) -> ManaProduction {
        let source = self.instance.source;
        let live = world.reference(source.card) == source
            && world.object(source.card).zone
                == self
                    .instance
                    .definition
                    .activation(self.instance.ability)
                    .source_zone();
        match self.recipe {
            ManaProduction::SourcePower { color }
            | ManaProduction::TapSourcePowerChoice { mask: color }
                if !live || world.kinds(source.card) & 1 == 0 =>
            {
                let power = if live {
                    0
                } else {
                    world.departed_source_power(source).unwrap_or(fallback)
                };
                let amount = u32::try_from(power.max(0)).capacity("mana representation exhausted");
                if let ManaProduction::SourcePower { color } = self.recipe {
                    let mut mana = [0; 6];
                    mana[usize::from(color)] = amount;
                    ManaProduction::Fixed(mana)
                } else if amount == 0 {
                    ManaProduction::Fixed([0; 6])
                } else {
                    ManaProduction::Choice {
                        mask: color,
                        amount,
                    }
                }
            }
            ManaProduction::SourcePowerSplit { first, second } if !live => {
                ManaProduction::split_for_power(
                    first,
                    second,
                    world.departed_source_power(source).unwrap_or(fallback),
                )
            }
            ManaProduction::ChoiceStat {
                colors,
                amount: &StatValue::SourceCounters(kind),
            } if !live => {
                let count = world
                    .departed_source_counter_count(source, kind)
                    .map_or(fallback, i128::from);
                let amount = u32::try_from(count).capacity("mana representation exhausted");
                if amount == 0 {
                    ManaProduction::Fixed([0; 6])
                } else {
                    ManaProduction::Choice {
                        mask: colors,
                        amount,
                    }
                }
            }
            ManaProduction::ControlledLandManaTypes {
                gates_only,
                with_plus_one: Some(amount),
            } if !live => {
                let count = world
                    .departed_source_counter_count(source, CounterKind::PlusOne)
                    .map_or(fallback, i128::from);
                let output = if count > 0 { amount } else { 1 };
                reflected_mana::production_with_amount(
                    world,
                    self.controller,
                    gates_only,
                    u32::from(output),
                )
            }
            ManaProduction::LinkedExileCardColor => {
                ManaProduction::linked_exile_card_color(world, source, self.instance.source_origin)
            }
            recipe => recipe.in_world_with_words(world, source.card, self.controller, self.words),
        }
    }
    pub(super) fn unselected_split<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        fallback: i128,
    ) -> Option<ManaSplit> {
        if self.choice.is_none()
            && matches!(
                self.recipe,
                ManaProduction::SourcePowerSplit { .. } | ManaProduction::Split(_)
            )
            && let ManaProduction::Split(split) = self.domain(world, fallback)
        {
            Some(split)
        } else {
            None
        }
    }

    pub(super) fn visit<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        fallback: i128,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        let domain = self.domain(world, fallback);
        match self.choice {
            Some(ManaOutputChoice::Color(color)) => match domain {
                ManaProduction::Choice { mask, amount } if mask & (1 << color) != 0 => {
                    let mut mana = [0; 6];
                    mana[usize::from(color)] = amount;
                    emit(mana)
                }
                ManaProduction::ColorAmounts(amounts) if color < 5 => {
                    let mut mana = [0; 6];
                    mana[usize::from(color)] = amounts[usize::from(color)];
                    emit(mana)
                }
                ManaProduction::Fixed(mana) if mana == [0; 6] => emit(mana),
                _ => false,
            },
            Some(ManaOutputChoice::Allocation(mana)) => {
                if let ManaProduction::Split(split) = domain {
                    split.contains(mana) && emit(mana)
                } else if let ManaProduction::Combination { mask, amount } = domain {
                    source_counter_cost::CounterMana::new(mask, [u32::MAX; 6])
                        .contains(amount, mana)
                        && emit(mana)
                } else {
                    domain.visit(|m| m == mana && emit(m))
                }
            }
            None => domain.visit(emit),
        }
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .resume
                .as_ref()
                .map_or(0, |p| std::mem::size_of::<Pending>() + p.owned_bytes())
    }
}
pub(super) trait ManaAtStart {
    fn source_counter_kind(self) -> Option<CounterKind>;
    fn with_sacrifice_mana_value(self, mana_value: u64) -> Self;
    fn has_late_choice(self) -> bool;
    fn visit_at_start_with_fixed_choice<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        words: TextChanges,
        late_fixed: bool,
        emit: impl FnMut(Mana) -> bool,
    ) -> bool;
    fn accepts_at_start<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        selected: Mana,
    ) -> bool;
}

impl ManaAtStart for ManaProduction {
    fn source_counter_kind(self) -> Option<CounterKind> {
        match self.base() {
            Self::ChoiceStat {
                amount: &StatValue::SourceCounters(kind),
                ..
            } => Some(kind),
            Self::ControlledLandManaTypes {
                with_plus_one: Some(_),
                ..
            } => Some(CounterKind::PlusOne),
            _ => None,
        }
    }

    fn with_sacrifice_mana_value(self, mana_value: u64) -> Self {
        let Self::SacrificeManaValue(color) = self.base() else {
            return self;
        };
        let mut mana = [0; 6];
        mana[color.index()] = u32::try_from(mana_value).capacity("mana representation exhausted");
        Self::Fixed(mana)
    }

    fn has_late_choice(self) -> bool {
        matches!(
            self.base(),
            Self::Choice { .. }
                | Self::AnyColorChangingSource(_)
                | Self::ControlledLandManaTypes { .. }
                | Self::LandManaColors { .. }
                | Self::BasicLandManaColors
                | Self::ChoiceStat { .. }
                | Self::Combination { .. }
                | Self::DistinctColorPair { .. }
                | Self::SourcePowerSplit { .. }
                | Self::Split(_)
                | Self::TapSourcePowerChoice { .. }
                | Self::TapGreatestControlledCreaturePower { .. }
                | Self::TapChoiceAtCreaturePowerThreshold { .. }
                | Self::DistinctCreaturePowers
                | Self::LinkedExileCardColor
                | Self::GraveyardCardColors
                | Self::SourceColorsWithOtherActivation
                | Self::SourceColors
                | Self::CommanderIdentity
                | Self::TapLegendaryPermanentColor
                | Self::TapLegendaryCreatureOrPlaneswalkerColor
        )
    }
    /// Planning fixed domains uses concrete outputs once; real costly actions
    /// may additionally retain an unselected choice until those costs finish.
    fn visit_at_start_with_fixed_choice<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        words: TextChanges,
        late_fixed: bool,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        if matches!(self.base(), Self::SourcePowerSplit { .. } | Self::Split(_)) {
            return emit([0; 6]);
        }
        let mut zero = false;
        if self
            .in_world_with_words(world, source, world.object(source).controller, words)
            .visit(|mana| {
                zero |= mana == [0; 6];
                emit(mana)
            })
        {
            return true;
        }
        let late_dynamic = matches!(
            self.base(),
            Self::TapSourcePowerChoice { .. }
                | Self::TapGreatestControlledCreaturePower { .. }
                | Self::TapChoiceAtCreaturePowerThreshold { .. }
                | Self::DistinctCreaturePowers
                | Self::ChoiceStat { .. }
        );
        (late_dynamic || (late_fixed && self.has_late_choice())) && !zero && emit([0; 6])
    }
    fn accepts_at_start<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        source: CardId,
        selected: Mana,
    ) -> bool {
        self.visit_at_start_with_fixed_choice(
            world,
            source,
            world.object(source).text_changes,
            true,
            |mana| mana == selected,
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn mana_output_escaping(&self) -> bool {
        self.foreign_cast_choice_pending()
            && self
                .state
                .cast_rollback
                .as_ref()
                .is_some_and(|r| r.capture.is_some())
    }

    fn mana_split_capacity(&self, player: Player) -> Mana {
        self.state.players[player.index()]
            .mana
            .map(|pool| u32::MAX - pool)
    }

    // One resolving instruction can give the same combination to multiple
    // players. Each quantity must fit every affected player's pool.
    fn combination_capacity(&self, recipients: [bool; 2]) -> Mana {
        let mut capacity = [u32::MAX; 6];
        for player in [Player::P0, Player::P1] {
            if recipients[player.index()] {
                let available = self.mana_split_capacity(player);
                capacity = std::array::from_fn(|i| capacity[i].min(available[i]));
            }
        }
        capacity
    }

    pub(super) fn require_mana_split_capacity(
        &self,
        player: Player,
        production: ManaProduction,
        recipients: [bool; 2],
    ) {
        match production {
            ManaProduction::Split(split) => {
                split
                    .bounds(self.mana_split_capacity(player))
                    .capacity("mana representation exhausted");
            }
            ManaProduction::Combination { mask, amount } => {
                let available = source_counter_cost::CounterMana::new(
                    mask,
                    self.combination_capacity(recipients),
                );
                (available.limit(amount) == amount)
                    .then_some(())
                    .capacity("mana representation exhausted");
            }
            _ => {}
        }
    }

    fn mana_split_tap_receipt(&self) -> mana_tap_bonus::ManaTapReceipt {
        self.state
            .announcing
            .as_ref()
            .filter(|a| a.mana_output.is_some())
            .map_or_else(mana_tap_bonus::ManaTapReceipt::default, |a| {
                a.item.tap_mana_bonus(self)
            })
    }

    /// Exact domain of a resolving effect or a paid source's mana allocation.
    pub fn mana_combination_choice(&self) -> Option<ManaCombinationChoiceView> {
        self.choice_hint(|| self.read_mana_combination_choice())
    }

    fn read_mana_combination_choice(&self) -> Option<ManaCombinationChoiceView> {
        let Pending::EffectMana {
            recipients,
            production: ManaProduction::Combination { mask, amount },
            ..
        } = self.state.pending
        else {
            return None;
        };
        if self.mana_tap_bonus_active() {
            return None;
        }
        let receipt = self.mana_split_tap_receipt();
        let domain = source_counter_cost::CounterMana::new(
            mask,
            receipt.unreplaced_capacity(self.combination_capacity(recipients)),
        );
        Some(ManaCombinationChoiceView {
            amount,
            capacity: domain.capacity.map(|n| u64::from(n).min(amount) as u32),
            guided: !self.mana_output_escaping() && self.mana_output_parent_goal().is_some(),
        })
    }

    /// Validate a proposed allocation, including its enclosing payment.
    pub fn mana_combination_production_legal(&self, production: Mana) -> bool {
        self.choice_hint(|| {
            self.read_mana_combination_choice().is_some_and(|choice| {
                choice.contains_allocation(production)
                    && (!choice.guided || self.mana_output_choice_fundable(production))
            })
        })
    }
    pub fn mana_split_choice(&self) -> Option<ManaSplitChoiceView> {
        transaction::advisory(|| self.check_work(|| self.read_mana_split_choice()).flatten())
            .unwrap_or_default()
    }
    fn read_mana_split_choice(&self) -> Option<ManaSplitChoiceView> {
        let Pending::EffectMana {
            player,
            production: ManaProduction::Split(split),
            ..
        } = self.state.pending
        else {
            return None;
        };
        let receipt = self.mana_split_tap_receipt();
        let capacity = receipt.unreplaced_capacity(self.mana_split_capacity(player));
        let (minimum_first, maximum_first) = split.bounds(capacity)?;
        Some(ManaSplitChoiceView {
            first: split.first,
            second: split.second,
            total: split.total,
            minimum_first,
            maximum_first,
            guided: !self.mana_output_escaping() && self.mana_output_parent_goal().is_some(),
        })
    }

    /// Exact membership for the current split, including any enclosing payment.
    pub fn mana_split_production_legal(&self, production: Mana) -> bool {
        self.choice_hint(|| {
            self.read_mana_split_choice().is_some_and(|choice| {
                choice.contains_allocation(production)
                    && (!choice.guided || self.mana_output_choice_fundable(production))
            })
        })
    }

    fn visit_mana_split_choices(
        &self,
        choice: ManaSplitChoiceView,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        let split = choice.split();
        let min = choice.minimum_first;
        let max = choice.maximum_first;
        let legal = |mana| !choice.guided || self.mana_output_choice_fundable(mana);
        if max - min < 64 {
            return (min..=max).any(|amount| {
                let mana = split.production(amount);
                legal(mana) && emit(mana)
            });
        }
        let preferred = self.mana_output_parent_goal().map_or(min, |goal| {
            let first = split.first.index();
            let missing = goal.required[first]
                .saturating_sub(self.state.players[goal.actor.index()].mana[first]);
            self.mana_split_tap_receipt()
                .unreplaced_required(u128::from(missing))
                .clamp(u128::from(min), u128::from(max)) as u32
        });
        let points = [min, min + (max - min) / 2, max, preferred];
        for (index, &amount) in points.iter().enumerate() {
            if legality_work::rows(&points[..index]).contains(&amount) {
                continue;
            }
            let mana = split.production(amount);
            if legal(mana) && emit(mana) {
                return true;
            }
        }
        false
    }

    /// One domain for the observation and checked raw/index actions. Only an
    /// owned paid activation has an enclosing payment promise to preserve.
    pub(super) fn visit_effect_mana_choices(
        &self,
        proposed: Option<&Action>,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        let Pending::EffectMana {
            production,
            recipients,
            ..
        } = self.state.pending
        else {
            return false;
        };
        if matches!(production, ManaProduction::Split(_)) {
            return self
                .mana_split_choice()
                .is_some_and(|choice| self.visit_mana_split_choices(choice, emit));
        }
        let owned = self
            .state
            .announcing
            .as_ref()
            .is_some_and(|a| a.mana_output.is_some());
        // A foreign choice can already have stranded the parent. CR605 requires
        // finishing this captured child before the existing rollback/replay.
        let escaping = self.mana_output_escaping();
        if let ManaProduction::Combination { mask, amount } = production
            && !self.mana_tap_bonus_active()
        {
            let receipt = self.mana_split_tap_receipt();
            let domain = source_counter_cost::CounterMana::new(
                mask,
                receipt.unreplaced_capacity(self.combination_capacity(recipients)),
            );
            let requested = match proposed {
                Some(Action::ChooseMana { production }) => Some(*production),
                _ => None,
            };
            let preferred = self.mana_output_parent_goal().map_or([0; 6], |goal| {
                let announcement = self.state.active_announcement();
                self.paid_mana_parent_world(announcement)
                    .preferred_mana_allocation(&goal, &receipt)
            });
            return domain.visit(amount, requested, preferred, |mana| {
                (!owned || escaping || self.mana_output_choice_fundable(mana)) && emit(mana)
            });
        }
        production.visit(|mana| {
            if self.mana_tap_bonus_active() {
                return (escaping || self.tap_bonus_choice_fundable(mana)) && emit(mana);
            }
            (!owned || escaping || self.mana_output_choice_fundable(mana)) && emit(mana)
        })
    }
    pub(super) fn visit_activation_mana_outputs(
        &self,
        production: ManaProduction,
        source: CardId,
        definition: Card,
        index: u16,
        words: TextChanges,
        emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        let late_fixed = matches!(
            production.base(),
            ManaProduction::Choice { .. }
                | ManaProduction::Combination { .. }
                | ManaProduction::DistinctColorPair { .. }
                | ManaProduction::AnyColorChangingSource(_)
                | ManaProduction::ControlledLandManaTypes { .. }
                | ManaProduction::LandManaColors { .. }
                | ManaProduction::BasicLandManaColors
                | ManaProduction::LinkedExileCardColor
                | ManaProduction::GraveyardCardColors
                | ManaProduction::CommanderIdentity
                | ManaProduction::TapLegendaryPermanentColor
                | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor
        ) && self.fixed_mana_choice_can_be_late(source, definition, index);
        // Pure tap-only fixed mana has no intervening information choice and
        // retains its original concrete action set. Real costs retain a full
        // late color/allocation route after those costs have been paid.
        production.visit_at_start_with_fixed_choice(self, source, words, late_fixed, emit)
    }
    pub(super) fn mana_output(&self, item: &SpellView, selected: Mana) -> Option<Box<ManaOutput>> {
        let recipe = self.announced_mana_recipe(item, Some(selected))?;
        let instance = item.mana_activation_key()?;
        if matches!(recipe.base(), ManaProduction::Fixed(_))
            && !matches!(
                instance.ability,
                Card::GRANTED_TAP_MANA | Card::GRANTED_SACRIFICE_MANA
            )
        {
            return None;
        }
        Some(Box::new(ManaOutput::new(
            self,
            recipe,
            item.words(),
            selected,
            instance,
            item.controller,
            self.announced_mana_quality(item, Some(selected))
                .map(|(_, quality)| quality),
        )))
    }
    pub(super) fn start_direct_mana_output(
        &mut self,
        item: SpellView,
        counters: Counters,
        payment: Mana,
        production: Mana,
    ) -> bool {
        self.reveal_hand_activation_source(&item);
        let Some(mut output) = self.mana_output(&item, production) else {
            return false;
        };
        if let ManaProduction::Combination { mask, amount: 0 } = output.recipe
            && let Some((kind, _)) = output
                .instance
                .definition
                .activation(output.instance.ability)
                .variable_counter_mana()
        {
            let amount = counters.get(kind);
            output.recipe = if amount == 0 {
                ManaProduction::Fixed([0; 6])
            } else {
                ManaProduction::Combination { mask, amount }
            };
        }
        if self.state.announcing.is_none() {
            output.resume = Some(Box::new(self.state.pending.clone()));
        }
        self.suspend_mana_announcement();
        let mut a = self.payment_announcement(item, counters, Some(production), None);
        let source = a.item.source.or_rollback("activation source").object;
        let total = (0..a.cost_options().count())
            .find_map(|slot| {
                a.select_cost(slot);
                a.untargeted_activation_totals()
                    .into_iter()
                    .flatten()
                    .find(|cost| {
                        let cost = cast_origins::activation_payment_cost(
                            self,
                            a.item.controller,
                            source,
                            a.item.borrowed_slot,
                            *cost,
                        );
                        payment.iter().zip(cost.required).all(|(p, c)| *p >= c)
                            && payment.into_iter().map(u64::from).sum::<u64>()
                                == cost.required.into_iter().map(u64::from).sum::<u64>()
                                    + cost.generic
                    })
            })
            .or_rollback("legal direct mana payment has a cost option");
        a.total_cost = Some(total);
        a.payment = Some(payment);
        a.mana_output = Some(output);
        self.state.pending = Pending::PayCosts {
            player: a.item.controller,
        };
        self.state.announcing = Some(a);
        self.finish_announcement();
        true
    }
    pub(super) fn finish_mana_output(&mut self, mut a: Announcement) {
        let output = a.mana_output.as_ref().or_rollback("owned mana output");
        let amount = output.fallback_amount(&a.item);
        let domain = output.domain(self, amount);
        if output.choice.is_none()
            && matches!(
                domain,
                ManaProduction::Choice { .. }
                    | ManaProduction::ColorAmounts(_)
                    | ManaProduction::Combination { .. }
                    | ManaProduction::DistinctColorPair { .. }
                    | ManaProduction::Split(_)
            )
        {
            if let ManaProduction::Split(split) = domain {
                let capacity = a
                    .item
                    .tap_mana_bonus(self)
                    .unreplaced_capacity(self.mana_split_capacity(a.item.controller));
                split
                    .bounds(capacity)
                    .capacity("mana representation exhausted");
            }
            self.state.pending = Pending::EffectMana {
                player: a.item.controller,
                production: domain,
                recipients: std::array::from_fn(|i| i == a.item.controller.index()),
            };
            self.state.announcing = Some(a);
            return;
        }
        let mut production = None;
        output.visit(self, amount, |mana| {
            production = Some(mana);
            true
        });
        let production = production.or_rollback("frozen mana choice remains legal after costs");
        self.complete_mana_output(&mut a, production);
    }
    pub(super) fn complete_mana_output(&mut self, a: &mut Announcement, production: Mana) {
        let output = a.mana_output.take().or_rollback("owned paid mana output");
        self.add_mana_tap_event(
            a.item.controller,
            output.instance.source,
            a.item.tap_mana_bonus(self),
            production,
            output.quality,
        );
        self.apply_mana_color_change(output.recipe, output.instance.source, production);
        self.committed_mana_followups(&a.item);
        if self.restore_mana_announcement() {
            self.reopen_evidence_after_mana_sacrifice(output.instance.source.card);
            return;
        }
        if let Some(pending) = output.resume {
            self.state.pending = *pending;
        } else if let Some(payment) = &self.state.combat_payment {
            self.state.pending = payment.pending();
        } else {
            self.state.pending = Pending::Priority;
        }
    }
}
