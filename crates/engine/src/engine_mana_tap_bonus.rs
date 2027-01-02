//! Tap receipts retain the event for mana replacement and triggered mana abilities.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

/// The immediate mana pipeline stores these trigger templates as rule fragments.
pub(super) fn is_tap_mana_trigger(fragment: &StaticAbilityFragment) -> bool {
    matches!(
        fragment,
        StaticAbilityFragment::ControlledLandTapManaBonus(_)
            | StaticAbilityFragment::ControlledLandSubtypeTapManaBonus { .. }
            | StaticAbilityFragment::ControlledCreatureTapManaBonus(_)
            | StaticAbilityFragment::ControlledLandColorlessTapManaBonus
            | StaticAbilityFragment::ControlledPermanentColorlessTapManaBonus
            | StaticAbilityFragment::ControlledArtifactTokenTapManaBonus
            | StaticAbilityFragment::ControlledNonlandTapManaBonus
            | StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus
            | StaticAbilityFragment::AttachmentManaBonus(_)
            | StaticAbilityFragment::BasicLandTapManaBonus(_)
            | StaticAbilityFragment::LandTapManaBonus(_)
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn acquired_tap_mana_triggers<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: CardId,
) -> impl Iterator<Item = &'static StaticAbilityFragment> {
    borrowed_activations::chosen_trigger_donor(world, source)
        .into_iter()
        .flat_map(|grant| grant.definition.static_ability_groups())
        .flat_map(|group| group.fragments)
        .filter(|fragment| is_tap_mana_trigger(fragment))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(super) enum LandAtTap {
    Basic,
    Nonbasic,
}

impl LandAtTap {
    fn from_card(card: Card) -> Self {
        if card.is_basic_land() {
            Self::Basic
        } else {
            Self::Nonbasic
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaTapBonus {
    pub fixed: Mana,
    /// One freely selected type actually produced by the permanent, per trigger.
    pub amount: u32,
    // Evaluated after paying costs, against the base mana event's output.
    #[serde(skip)]
    pub(super) colorless: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) land_at_tap: Option<LandAtTap>,
    #[serde(skip)]
    pub(super) basic_land_types: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) artifact_token_at_tap: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) creature_at_tap: bool,
    #[serde(skip)]
    multiplier: u64,
}

impl Default for ManaTapBonus {
    fn default() -> Self {
        Self {
            fixed: [0; 6],
            amount: 0,
            colorless: 0,
            land_at_tap: None,
            basic_land_types: 0,
            artifact_token_at_tap: false,
            creature_at_tap: false,
            multiplier: 1,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaTapBonus {
    pub(super) fn has_any(self) -> bool {
        self.has_trigger_bonuses()
            || self.land_at_tap.is_some()
            || self.artifact_token_at_tap
            || self.creature_at_tap
            || self.multiplier != 1
    }
    pub(super) fn has_trigger_bonuses(self) -> bool {
        self.fixed != [0; 6] || self.amount != 0 || self.colorless != 0
    }
    pub(super) fn with_event_effects<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        actor: Player,
        source: Option<ObjectRef>,
    ) -> ManaTapReceipt {
        self.payment_event(world, actor, source, false)
    }

    /// The payer loses an attached Aura and the source's own static
    /// abilities when it sacrifices the source to activate it. Preserve
    /// the tap-time types for other permanents' triggered mana.
    pub(super) fn payment_event<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        actor: Player,
        source: Option<ObjectRef>,
        sacrificed: bool,
    ) -> ManaTapReceipt {
        let mut receipt = ManaTapReceipt {
            primary_tap: source.is_some(),
            base: self,
            ..ManaTapReceipt::default()
        };
        let Some(permanent) = source else {
            return receipt;
        };
        if world.static_sources().is_empty() {
            return receipt;
        }
        // CR106.12: providers must be active when the ability produces mana.
        // A source that departed while paying costs keeps its tap-time identity.
        let object = world.object(permanent.card);
        let live = !sacrificed
            && world.reference(permanent.card) == permanent
            && object.zone == Zone::Battlefield;
        let kinds = live.then(|| world.kinds(permanent.card));
        let land_kind = kinds.map_or(self.land_at_tap, |kinds| {
            (kinds & 2 != 0).then(|| LandAtTap::from_card(world.definition(permanent.card)))
        });
        let artifact_token = kinds.map_or(self.artifact_token_at_tap, |kinds| {
            kinds & 16 != 0 && object.is_token()
        });
        let creature = kinds.map_or(self.creature_at_tap, |kinds| kinds & 1 != 0);
        // Most static abilities have no effect on this tap. Only compute
        // the post-payment layers if a provider could affect the event.
        let query =
            std::cell::LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(world));
        for &source in world.static_sources() {
            let provider = world.object(source);
            if sacrificed && source == permanent.card || provider.zone != Zone::Battlefield {
                continue;
            }
            let native = world
                .definition(source)
                .static_fragments()
                .map(|fragment| (fragment, false));
            let acquired = acquired_tap_mana_triggers(world, source)
                .filter(|_| {
                    query.continuous_fragment_available(source, |candidate| {
                        matches!(
                            candidate,
                            StaticAbilityFragment::GrantChosenLinkedCreatureAbilities
                        )
                    })
                })
                .map(|fragment| (fragment, true));
            let copied = copied_triggers::tap_mana_triggers(world, source)
                .filter(|_| query.printed_mana_abilities_available(source))
                .map(|fragment| (fragment, true));
            for (ordinal, (fragment, acquired)) in native.chain(acquired).chain(copied).enumerate()
            {
                let available = || {
                    acquired
                        || is_tap_mana_trigger(fragment)
                            && query.printed_mana_abilities_available(source)
                            && world.definition(source).static_ability_groups().iter().any(
                                |group| {
                                    group
                                        .fragments
                                        .iter()
                                        .any(|candidate| std::ptr::eq(candidate, fragment))
                                        && entry_modes::group_enabled(
                                            world,
                                            world.reference(source),
                                            group,
                                        )
                                },
                            )
                        || query.continuous_fragment_available(source, |candidate| {
                            std::ptr::eq(candidate, fragment)
                        })
                };
                let (production, amount, colorless) = match *fragment {
                    StaticAbilityFragment::ControlledBasicLandManaMultiplier(factor)
                    | StaticAbilityFragment::ControlledTapManaMultiplier(factor)
                        if provider.controller == actor
                            && (land_kind == Some(LandAtTap::Basic)
                                || matches!(
                                    fragment,
                                    StaticAbilityFragment::ControlledTapManaMultiplier(_)
                                )) =>
                    {
                        if available() {
                            // Each replacement applies once. A saturated factor is
                            // already larger than any representable positive output.
                            receipt.base.multiplier = receipt
                                .base
                                .multiplier
                                .saturating_mul(u64::from(factor.max(1)));
                            if land_kind.is_some() && factor > 1 {
                                receipt.production_effects.push(TapProductionReplacement {
                                    source: world.reference(source),
                                    ability: u16::try_from(ordinal)
                                        .capacity("mana replacement count exhausted"),
                                    kind: TapProductionReplacementKind::Multiply(factor),
                                });
                            }
                        }
                        continue;
                    }
                    StaticAbilityFragment::LimitLandManaToOneColorless if land_kind.is_some() => {
                        if available() {
                            receipt.production_effects.push(TapProductionReplacement {
                                source: world.reference(source),
                                ability: u16::try_from(ordinal)
                                    .capacity("mana replacement count exhausted"),
                                kind: TapProductionReplacementKind::OneColorless,
                            });
                        }
                        continue;
                    }
                    StaticAbilityFragment::ControlledLandTapManaBonus(mana)
                        if provider.controller == actor && land_kind.is_some() =>
                    {
                        (Some(ManaProduction::Fixed(mana)), 0, 0)
                    }
                    StaticAbilityFragment::ControlledLandSubtypeTapManaBonus {
                        land_type,
                        mana,
                    } if provider.controller == actor
                        && land_kind.is_some()
                        && if live {
                            world.subtypes(permanent.card).has(
                                object.card,
                                provider.text_changes.land_type(land_type).name(),
                            )
                        } else {
                            self.basic_land_types
                                & (1 << provider.text_changes.land_type(land_type).index())
                                != 0
                        } =>
                    {
                        (Some(ManaProduction::Fixed(mana)), 0, 0)
                    }
                    StaticAbilityFragment::ControlledCreatureTapManaBonus(mana)
                        if provider.controller == actor && creature =>
                    {
                        (Some(ManaProduction::Fixed(mana)), 0, 0)
                    }
                    StaticAbilityFragment::ControlledLandColorlessTapManaBonus
                        if provider.controller == actor && land_kind.is_some() =>
                    {
                        (None, 0, 1u32)
                    }
                    StaticAbilityFragment::ControlledPermanentColorlessTapManaBonus
                        if provider.controller == actor =>
                    {
                        (None, 0, 1u32)
                    }
                    StaticAbilityFragment::ControlledNonlandTapManaBonus
                    | StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus
                        if provider.controller == actor
                            && (land_kind.is_some()
                                == matches!(
                                    fragment,
                                    StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus
                                )) =>
                    {
                        (None, 1u32, 0)
                    }
                    StaticAbilityFragment::ControlledArtifactTokenTapManaBonus
                        if provider.controller == actor && artifact_token =>
                    {
                        (None, 1u32, 0)
                    }
                    StaticAbilityFragment::LandTapManaBonus(amount) if land_kind.is_some() => {
                        (None, u32::from(amount), 0)
                    }
                    StaticAbilityFragment::BasicLandTapManaBonus(amount)
                        if land_kind == Some(LandAtTap::Basic) =>
                    {
                        (None, u32::from(amount), 0)
                    }
                    // CR303.4m: a departed land has no current Aura.
                    StaticAbilityFragment::AttachmentManaBonus(production)
                        if live
                            && land_kind.is_some()
                            && provider.attached_to == Some(permanent) =>
                    {
                        (Some(production), 0, 0)
                    }
                    _ => continue,
                };
                if !available() {
                    continue;
                }
                let count = trigger_count(&query, source);
                let quality = mana_lots::Quality::ORDINARY.with_producer(world, source);
                let mut fixed = None;
                if let Some(production) = production {
                    let production = production.in_world(world, source);
                    let multiple = production
                        .visit(|mana| fixed.replace(mana).is_some_and(|previous| previous != mana));
                    if multiple {
                        assert!(
                            matches!(
                                production,
                                ManaProduction::Choice { .. } | ManaProduction::Combination { .. }
                            ),
                            "attachment bonus requires fixed or selectable colors"
                        );
                        // Each copy makes an independent choice. Hand off
                        // before expanding the trigger count into a list.
                        if auto_tap::limits::active() {
                            auto_tap::limits::hand_off();
                        }
                        // An additional trigger makes its own choice, with the same producer.
                        // Copies can come from other permanents. Reserve their whole
                        // expansion before allocating a list of separate decisions.
                        legality_work::charge(count as usize);
                        receipt.choices.extend(std::iter::repeat_n(
                            TapBonusOption {
                                production,
                                quality: Some(quality),
                                occurrences: 1,
                            },
                            count as usize,
                        ));
                        continue;
                    }
                }
                let scaled = |value: u32| {
                    value
                        .checked_mul(count)
                        .capacity("mana representation exhausted")
                };
                let fixed = fixed.unwrap_or_default().map(scaled);
                if fixed != [0; 6] || amount != 0 || colorless != 0 {
                    receipt.sources.push(TapBonusSource {
                        quality,
                        fixed,
                        amount: scaled(amount),
                        colorless: scaled(colorless),
                        occurrences: count,
                    });
                }
            }
        }
        receipt
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ManaTapReceipt {
    /// The activated mana ability actually included the tap symbol in its cost.
    primary_tap: bool,
    base: ManaTapBonus,
    production_effects: legality_work::Rows<TapProductionReplacement>,
    sources: legality_work::Rows<TapBonusSource>,
    choices: legality_work::Rows<TapBonusOption>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct TapBonusSource {
    quality: mana_lots::Quality,
    fixed: Mana,
    amount: u32,
    colorless: u32,
    occurrences: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default)]
pub(super) struct TapBonusOutput {
    pub total: Mana,
    pub lots: legality_work::Rows<(mana_lots::Quality, Mana)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TapBonusOutput {
    fn add(&mut self, mana: Mana, quality: Option<mana_lots::Quality>) {
        for (total, amount) in self.total.iter_mut().zip(mana) {
            *total = total
                .checked_add(amount)
                .capacity("mana representation exhausted");
        }
        if let Some(quality) = quality
            && mana != [0; 6]
        {
            self.lots.push((quality, mana));
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum TapProductionReplacementKind {
    Multiply(u16),
    OneColorless,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TapProductionReplacement {
    pub(super) source: ObjectRef,
    pub(super) ability: u16,
    kind: TapProductionReplacementKind,
}

/// The public production event before its next mana replacement applies.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaProductionReplacementView {
    pub player: Player,
    pub source: ObjectRef,
    pub production: [u128; 6],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TapProductionChoice {
    actor: Player,
    source: ObjectRef,
    receipt: ManaTapReceipt,
    production: [u128; 6],
    quality: Option<mana_lots::Quality>,
    previous: Option<Pending>,
}

impl TapProductionChoice {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(self.receipt.production_effects.as_slice())
            + std::mem::size_of_val(self.receipt.choices.as_slice())
            + std::mem::size_of_val(self.receipt.sources.as_slice())
            + self.previous.as_ref().map_or(0, Pending::owned_bytes)
    }

    fn can_finish_after(&self, game: &Game, index: usize, limits: usize, guided: bool) -> bool {
        let effects = &self.receipt.production_effects;
        let remaining_limits = limits - usize::from(effects[index].is_limit());
        let mut production = self.production;
        effects[index].apply(&mut production);
        let check = |output| {
            game.tap_production_output_fundable(
                self.actor,
                self.previous.as_ref(),
                output,
                self.quality,
                &self.receipt,
            )
        };
        if remaining_limits == 0 {
            // With no limits left, the remaining replacements commute.
            for (other, effect) in effects.iter().copied().enumerate() {
                if other != index {
                    effect.apply(&mut production);
                }
            }
            if production
                .iter()
                .any(|&amount| amount > u128::from(u32::MAX))
            {
                return false;
            }
            return check(production.map(|amount| amount as u32));
        }
        if !guided {
            // After any cap fires, every possible output is colorless.
            // Applying all other factors before the last applicable cap yields one.
            return check([0, 0, 0, 0, 0, 1]);
        }

        let mut remaining = self.receipt.clone();
        remaining.production_effects.remove(index);
        remaining.base.multiplier = remaining
            .production_effects
            .iter()
            .filter_map(|effect| match effect.kind {
                TapProductionReplacementKind::Multiply(factor) => Some(u64::from(factor)),
                TapProductionReplacementKind::OneColorless => None,
            })
            .fold(1, u64::saturating_mul);
        // Before the first remaining cap, only the distinction between one
        // and more than one matters. The cap replaces the entire production.
        let at_least_two = production.iter().any(|&amount| amount >= 2)
            || production
                .iter()
                .filter(|&&amount| amount != 0)
                .take(2)
                .count()
                == 2;
        remaining
            .visit_replaced_production([0, 0, 0, 0, 0, if at_least_two { 2 } else { 1 }], check)
    }
}

impl TapProductionReplacement {
    fn is_limit(self) -> bool {
        self.kind == TapProductionReplacementKind::OneColorless
    }

    fn applies(self, output: &[u128; 6]) -> bool {
        if self.is_limit() {
            output.iter().any(|&amount| amount >= 2)
                || output.iter().filter(|&&amount| amount != 0).take(2).count() == 2
        } else {
            output.iter().any(|&amount| amount != 0)
        }
    }

    fn apply(self, output: &mut [u128; 6]) {
        match self.kind {
            TapProductionReplacementKind::Multiply(factor) => {
                for amount in output {
                    *amount = amount.saturating_mul(u128::from(factor));
                }
            }
            TapProductionReplacementKind::OneColorless => *output = [0, 0, 0, 0, 0, 1],
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TapBonusOption {
    production: ManaProduction,
    quality: Option<mana_lots::Quality>,
    occurrences: u32,
}

fn mana_amount(mana: Mana) -> u64 {
    mana.into_iter().map(u64::from).sum()
}

fn visit_bonus_options(
    output: &mut TapBonusOutput,
    options: &[TapBonusOption],
    emit: &mut impl FnMut(&TapBonusOutput) -> bool,
) -> bool {
    if options.is_empty() {
        return emit(output);
    }
    auto_tap::limits::manual_only();
    legality_work::charge(options.len().saturating_add(output.lots.len()));
    // For several independent choices use one uniform color witness per
    // mana type. Do not try the Cartesian product of choices. Each real
    // bonus is still selected by the player after the tap.
    let [current] = options else {
        return (0..6).any(|color| {
            let mut candidate = output.clone();
            for option in options {
                let mut mana = [0; 6];
                match option.production.base() {
                    ManaProduction::Choice { mask, amount } if mask & (1 << color) != 0 => {
                        mana[color] = amount
                    }
                    ManaProduction::Combination { mask, amount } if mask & (1 << color) != 0 => {
                        let Ok(value) = u32::try_from(amount) else {
                            return false;
                        };
                        mana[color] = value;
                    }
                    _ => return false,
                }
                if candidate.total[color].checked_add(mana[color]).is_none() {
                    return false;
                }
                candidate.add(mana, option.quality);
            }
            emit(&candidate)
        });
    };
    if matches!(
        current.production.base(),
        ManaProduction::Combination { amount: 5.., .. } | ManaProduction::Split(_)
    ) {
        return false;
    }
    let total = output.total;
    let len = output.lots.len();
    current.production.visit(|mana| {
        output.add(mana, current.quality);
        let done = emit(output);
        output.total = total;
        output.lots.truncate(len);
        done
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaTapReceipt {
    pub(super) fn has_trigger_bonuses(&self) -> bool {
        self.base.has_trigger_bonuses() || !self.sources.is_empty() || !self.choices.is_empty()
    }
    fn limits_land_production(&self) -> bool {
        self.production_effects
            .iter()
            .any(|effect| effect.is_limit())
    }

    pub(super) fn visit_replaced_production(
        &self,
        production: Mana,
        mut emit: impl FnMut(Mana) -> bool,
    ) -> bool {
        let limits = self
            .production_effects
            .iter()
            .filter(|effect| effect.is_limit())
            .count();
        let raw_amount = mana_amount(production);
        if limits == 0 || raw_amount == 0 || (raw_amount == 1 && self.base.multiplier == 1) {
            return self
                .replace_unrestricted_production(production)
                .is_some_and(emit);
        }
        if self.base.multiplier == 1 {
            return emit([0, 0, 0, 0, 0, 1]);
        }

        // A cap collapses the event to one colorless. Any further mana must
        // come from factors kept until every other cap has been applied.
        let mut factors = self
            .production_effects
            .iter()
            .filter_map(|effect| match effect.kind {
                TapProductionReplacementKind::Multiply(factor) => Some(factor),
                TapProductionReplacementKind::OneColorless => None,
            })
            .collect::<Vec<_>>();
        let before_last_limit = limits - 1 + usize::from(raw_amount == 1);
        let available = factors.len().saturating_sub(before_last_limit);
        if available == 0 {
            return emit([0, 0, 0, 0, 0, 1]);
        }

        auto_tap::limits::manual_only();
        // Product values that fit a mana component are sparse. Keep the
        // fewest factors needed to produce each value, never permutations.
        linear::order(&mut factors, |&factor| u128::from(factor));
        let mut products = std::collections::BTreeMap::from([(1u32, 0usize)]);
        for factor in factors {
            legality_work::charge(products.len());
            auto_tap::limits::charge();
            let additions = products
                .iter()
                .filter_map(|(&amount, &used)| {
                    if used == available {
                        None
                    } else {
                        amount
                            .checked_mul(u32::from(factor))
                            .map(|next| (next, used + 1))
                    }
                })
                .collect::<Vec<_>>();
            for (amount, used) in additions {
                products
                    .entry(amount)
                    .and_modify(|previous| *previous = (*previous).min(used))
                    .or_insert(used);
            }
        }
        products
            .keys()
            .rev()
            .any(|&amount| emit([0, 0, 0, 0, 0, amount]))
    }

    pub(super) fn replace_production(&self, production: Mana) -> Option<Mana> {
        let mut result = None;
        self.visit_replaced_production(production, |output| {
            result = Some(output);
            true
        });
        result
    }

    pub(super) fn singleton_replaced_production(&self, production: Mana) -> Option<Mana> {
        let mut result = None;
        let mut multiple = false;
        self.visit_replaced_production(production, |output| {
            if result.is_some() {
                multiple = true;
                return true;
            }
            result = Some(output);
            false
        });
        if multiple { None } else { result }
    }

    fn replace_unrestricted_production(&self, mut production: Mana) -> Option<Mana> {
        if self.base.multiplier != 1 {
            for amount in &mut production {
                *amount =
                    u32::try_from(u128::from(*amount) * u128::from(self.base.multiplier)).ok()?;
            }
        }
        Some(production)
    }
    pub(super) fn unreplaced_capacity(&self, available: Mana) -> Mana {
        if self.limits_land_production() && available[5] != 0 {
            return [u32::MAX; 6];
        }
        if self.base.multiplier == 1 {
            return available;
        }
        available.map(|amount| (u64::from(amount) / self.base.multiplier) as u32)
    }
    pub(super) fn unreplaced_required(&self, amount: u128) -> u128 {
        amount.div_ceil(u128::from(self.base.multiplier))
    }
    fn output(
        &self,
        production: Mana,
        mut resolved: impl FnMut(ObjectRef, u64),
    ) -> (TapBonusOutput, legality_work::Rows<TapBonusOption>) {
        let mut output = TapBonusOutput::default();
        // CR106.12a: tapping for mana must actually produce mana.
        if production == [0; 6] || !self.has_trigger_bonuses() {
            return (output, Default::default());
        }
        let mut options = self.choices.clone();
        let mask = production
            .iter()
            .enumerate()
            .fold(0u8, |mask, (color, &amount)| {
                mask | (u8::from(amount != 0) << color)
            });
        let mut add = |mut fixed: Mana,
                       amount,
                       colorless,
                       quality: Option<mana_lots::Quality>,
                       occurrences| {
            if production[5] != 0 {
                fixed[5] = fixed[5]
                    .checked_add(colorless)
                    .capacity("mana representation exhausted");
            }
            if amount != 0 {
                if mask.count_ones() == 1 {
                    let color = mask.trailing_zeros() as usize;
                    fixed[color] = fixed[color]
                        .checked_add(amount)
                        .capacity("mana representation exhausted");
                } else {
                    options.push(TapBonusOption {
                        production: ManaProduction::Combination {
                            mask,
                            amount: u64::from(amount),
                        },
                        quality,
                        occurrences,
                    });
                }
            }
            output.add(fixed, quality);
            if fixed != [0; 6]
                && let Some(producer) = quality.and_then(|quality| quality.producer)
            {
                resolved(producer, mana_amount(fixed) / u64::from(occurrences));
            }
        };
        add(
            self.base.fixed,
            self.base.amount,
            self.base.colorless,
            None,
            1,
        );
        for source in &self.sources {
            add(
                source.fixed,
                source.amount,
                source.colorless,
                Some(source.quality),
                source.occurrences,
            );
        }
        (output, options)
    }

    pub(super) fn visit(
        &self,
        production: Mana,
        mut emit: impl FnMut(&TapBonusOutput) -> bool,
    ) -> bool {
        let (mut output, options) = self.output(production, |_, _| {});
        visit_bonus_options(&mut output, &options, &mut emit)
    }

    pub(super) fn singleton(&self, production: Mana) -> Option<TapBonusOutput> {
        let (output, options) = self.output(production, |_, _| {});
        options.is_empty().then_some(output)
    }
}

fn trigger_count<W: CharacteristicWorld + ?Sized>(
    query: &characteristic_query::CharacteristicQuery<'_, W>,
    source: CardId,
) -> u32 {
    trigger_multiplicity::additional_triggers(query, source)
        .checked_add(1)
        .and_then(|n| u32::try_from(n).ok())
        .capacity("mana trigger count exhausted")
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn capture<W: CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    id: CardId,
    source_may_depart: bool,
) -> ManaTapBonus {
    let object = world.object(id);
    let controlled = object.zone == Zone::Battlefield && object.controller == actor;
    let kinds = if controlled { world.kinds(id) } else { 0 };
    // Capture each additional red once, while the Mountain is still present.
    // Execution and both the single and joint payment checks share this event.
    let mut fixed = [0; 6];
    let extra = world.game().state.players[actor.index()].mountain_mana_bonus;
    if extra != 0 && controlled && world.subtypes(id).has(object.card, "Mountain") {
        fixed[3] = extra;
    }
    ManaTapBonus {
        fixed,
        land_at_tap: (kinds & 2 != 0).then(|| LandAtTap::from_card(world.definition(id))),
        basic_land_types: if source_may_depart && kinds & 2 != 0 {
            world
                .subtypes(id)
                .basic_land_colors(object.card)
                .fold(0, |mask, color| mask | (1 << color))
        } else {
            0
        },
        artifact_token_at_tap: kinds & 16 != 0 && object.is_token(),
        creature_at_tap: kinds & 1 != 0,
        ..ManaTapBonus::default()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TapBonusChoice {
    pub player: Player,
    options: legality_work::Rows<TapBonusOption>,
    at: usize,
    pub previous: Option<Pending>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TapBonusChoice {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.options.len() * std::mem::size_of::<TapBonusOption>()
            + self.previous.as_ref().map_or(0, Pending::owned_bytes)
    }

    pub(super) fn visit_output(
        &self,
        production: Mana,
        mut emit: impl FnMut(&TapBonusOutput) -> bool,
    ) -> bool {
        let mut output = TapBonusOutput::default();
        output.add(production, self.options[self.at].quality);
        visit_bonus_options(&mut output, &self.options[self.at + 1..], &mut emit)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn add_mana_tap_event(
        &mut self,
        actor: Player,
        source: ObjectRef,
        receipt: ManaTapReceipt,
        production: Mana,
        quality: Option<mana_lots::Quality>,
    ) {
        self.record_permanent_activation(source);
        if receipt.limits_land_production()
            && receipt.base.multiplier != 1
            && mana_amount(production) != 0
        {
            let state = self.state.mana_lots.get_or_insert_default();
            assert!(
                state.tap_production.is_none(),
                "one mana production event at a time"
            );
            state.tap_production = Some(Box::new(TapProductionChoice {
                actor,
                source,
                receipt,
                production: production.map(u128::from),
                quality,
                previous: None,
            }));
        } else {
            let replaced = receipt
                .replace_production(production)
                .capacity("mana representation exhausted");
            self.finish_primary_tap_production(actor, source, receipt, replaced, quality);
        }
    }

    fn finish_primary_tap_production(
        &mut self,
        actor: Player,
        source: ObjectRef,
        receipt: ManaTapReceipt,
        replaced: Mana,
        quality: Option<mana_lots::Quality>,
    ) {
        self.add_quality_mana(actor, replaced, quality);
        if receipt.primary_tap && replaced != [0; 6] {
            self.source_tapped_for_mana(actor, source);
        }
        let observing = self.state.activation_observers.is_some();
        if observing {
            self.mana_ability_resolved(source, mana_amount(replaced));
            // CR 106.12a counts the primary ability once, after replacement.
            // Its tap receipt survives a sacrifice paid before production.
            if replaced != [0; 6] && receipt.base.land_at_tap == Some(LandAtTap::Nonbasic) {
                self.nonbasic_land_tapped_for_mana(actor, source);
            }
        }
        self.finish_mana_tap_bonus(actor, receipt, replaced);
    }

    pub(super) fn advance_tap_production_replacement(&mut self) -> bool {
        let Some(mut choice) = self
            .state
            .mana_lots
            .as_mut()
            .and_then(|state| state.tap_production.take())
        else {
            return false;
        };
        loop {
            let effects = &choice.receipt.production_effects;
            if !effects.iter().any(|effect| effect.is_limit()) {
                for effect in effects.iter() {
                    effect.apply(&mut choice.production);
                }
                break;
            }
            let mut applicable = effects
                .iter()
                .enumerate()
                .filter_map(|(index, effect)| effect.applies(&choice.production).then_some(index));
            match (applicable.next(), applicable.next()) {
                (Some(_), Some(_)) => {
                    if choice.previous.is_none() {
                        choice.previous = Some(self.state.pending.clone());
                    }
                    self.state.pending = Pending::ManaProductionReplacement {
                        player: choice.actor,
                    };
                    self.state
                        .mana_lots
                        .as_mut()
                        .or_rollback("active mana state")
                        .tap_production = Some(choice);
                    return true;
                }
                (Some(index), _) => choice
                    .receipt
                    .production_effects
                    .remove(index)
                    .apply(&mut choice.production),
                (None, _) => break,
            }
        }
        if let Some(previous) = choice.previous.take() {
            self.state.pending = previous;
        }
        let replaced = choice
            .production
            .map(|amount| u32::try_from(amount).capacity("mana replacement output exhausted"));
        self.finish_primary_tap_production(
            choice.actor,
            choice.source,
            choice.receipt,
            replaced,
            choice.quality,
        );
        false
    }

    pub(super) fn mana_production_replacement_view(&self) -> Option<ManaProductionReplacementView> {
        if !matches!(
            self.state.pending,
            Pending::ManaProductionReplacement { .. }
        ) {
            return None;
        }
        let choice = self.state.mana_lots.as_ref()?.tap_production.as_ref()?;
        Some(ManaProductionReplacementView {
            player: choice.actor,
            source: choice.source,
            production: choice.production,
        })
    }

    pub(super) fn visit_tap_production_replacements(
        &self,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let Some(choice) = self
            .state
            .mana_lots
            .as_ref()
            .and_then(|state| state.tap_production.as_ref())
        else {
            return false;
        };
        let effects = &choice.receipt.production_effects;
        let limits = effects.iter().filter(|effect| effect.is_limit()).count();
        let guided = !self.mana_output_escaping()
            && (self.state.announcing.is_some()
                || choice
                    .previous
                    .as_ref()
                    .and_then(|pending| self.guided_mana_goal(pending))
                    .is_some());
        let mut routes = std::collections::BTreeMap::new();
        effects.iter().enumerate().any(|(index, effect)| {
            if !effect.applies(&choice.production) {
                return false;
            }
            let kind = if guided || effect.is_limit() {
                effect.kind
            } else {
                TapProductionReplacementKind::Multiply(1)
            };
            *routes
                .entry(kind)
                .or_insert_with(|| choice.can_finish_after(self, index, limits, guided))
                && emit(Action::ChooseReplacement {
                    source: effect.source,
                    ability: effect.ability,
                })
        })
    }

    pub(super) fn choose_tap_production_replacement(&mut self, source: ObjectRef, ability: u16) {
        let choice = self
            .state
            .mana_lots
            .as_mut()
            .and_then(|state| state.tap_production.as_mut())
            .or_rollback("pending mana production");
        let index = choice
            .receipt
            .production_effects
            .iter()
            .position(|effect| {
                effect.source == source
                    && effect.ability == ability
                    && effect.applies(&choice.production)
            })
            .or_rollback("legal mana replacement");
        choice
            .receipt
            .production_effects
            .remove(index)
            .apply(&mut choice.production);
    }

    pub(super) fn finish_mana_tap_bonus(
        &mut self,
        actor: Player,
        receipt: ManaTapReceipt,
        production: Mana,
    ) {
        let observing = self.state.activation_observers.is_some();
        // A tap-triggered mana ability has its own producer and output. Its
        // output contributes to the mana pool independently of the activation.
        let mut resolved = Vec::new();
        let (output, options) = receipt.output(production, |producer, amount| {
            if observing {
                resolved.push((producer, amount));
            }
        });
        self.produce_tap_mana_bonus(actor, &output);
        for (producer, amount) in resolved {
            self.mana_ability_resolved(producer, amount);
        }
        if !options.is_empty() {
            let state = self.state.mana_lots.get_or_insert_default();
            assert!(state.tap_bonus.is_none(), "one mana event at a time");
            state.tap_bonus = Some(Box::new(TapBonusChoice {
                player: actor,
                options,
                at: 0,
                previous: None,
            }));
        }
    }
    pub(super) fn mana_tap_bonus_pending(&self) -> bool {
        self.state
            .mana_lots
            .as_ref()
            .is_some_and(|s| s.tap_production.is_some() || s.tap_bonus.is_some())
    }
    pub(super) fn mana_tap_bonus_active(&self) -> bool {
        self.state
            .mana_lots
            .as_ref()
            .and_then(|s| s.tap_bonus.as_ref())
            .is_some_and(|c| c.previous.is_some())
    }
    pub(super) fn mana_tap_bonus_source(&self) -> Option<ObjectRef> {
        let choice = self.state.mana_lots.as_ref()?.tap_bonus.as_ref()?;
        choice.previous.as_ref()?;
        choice.options.get(choice.at)?.quality?.producer
    }
    pub(super) fn advance_mana_tap_bonus(&mut self) -> bool {
        let Some(choice) = self
            .state
            .mana_lots
            .as_mut()
            .and_then(|s| s.tap_bonus.as_mut())
        else {
            return false;
        };
        if choice.previous.is_none() {
            choice.previous = Some(self.state.pending.clone());
        }
        self.state.pending = Pending::EffectMana {
            player: choice.player,
            production: choice.options[choice.at].production,
            recipients: std::array::from_fn(|i| i == choice.player.index()),
        };
        true
    }
    pub(super) fn choose_mana_tap_bonus(&mut self, production: Mana) {
        let mut choice = self
            .state
            .mana_lots
            .as_mut()
            .or_rollback("mana lots")
            .tap_bonus
            .take()
            .or_rollback("tap bonus");
        let option = choice.options[choice.at];
        let mut output = TapBonusOutput::default();
        output.add(production, option.quality);
        self.produce_tap_mana_bonus(choice.player, &output);
        if self.state.activation_observers.is_some()
            && let Some(producer) = option.quality.and_then(|quality| quality.producer)
        {
            self.mana_ability_resolved(
                producer,
                mana_amount(production) / u64::from(option.occurrences),
            );
        }
        choice.at += 1;
        if choice.at == choice.options.len() {
            self.state.pending = choice.previous.or_rollback("active bonus choice");
            self.compact_mana_lots();
        } else {
            self.state
                .mana_lots
                .as_mut()
                .or_rollback("mana lots")
                .tap_bonus = Some(choice);
        }
    }
}
