//! Actual cast payments and complete coupled numeric allocation domains.
use super::*;

/// Every six-vector `payment` satisfying these constraints is a legal PayCosts
/// allocation. The sum pays all fixed symbols and the generic cost. Snow
/// constraints can reserve snow-produced units or let them cover color deficits.
/// Numeric representatives in legal_actions do not restrict this complete space.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaPaymentDomain {
    pub available: Mana,
    pub required: Mana,
    pub generic: u32,
    /// Generic-equivalent mana beyond the ordinary single-component range.
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub additional_generic: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snow: Option<SnowPaymentConstraint>,
    /// Available snow-produced mana of each actual type, usable as any color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snow_as_any_color: Option<Mana>,
    /// Coupled restrictions when the original symbols can be paid with other mana types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nongeneric: Option<NongenericPaymentConstraint>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SnowPaymentConstraint {
    pub required: u32,
    pub available: Mana,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaPaymentDomain {
    pub fn contains(&self, payment: Mana) -> bool {
        if let Some(locked) = self.nongeneric {
            return locked.contains(*self, payment);
        }
        if let Some(available_snow) = self.snow_as_any_color {
            let paid_snow = std::array::from_fn(|i| available_snow[i].min(payment[i]));
            return (0..6).all(|i| payment[i] <= self.available[i])
                && payment.into_iter().map(u64::from).sum::<u64>() == self.total_cost()
                && snow_colors_payable(
                    payment.map(u128::from),
                    paid_snow.map(u128::from),
                    self.required,
                );
        }
        if (0..6).any(|i| payment[i] < self.required[i] || payment[i] > self.available[i]) {
            return false;
        }
        payment
            .into_iter()
            .zip(self.required)
            .map(|(p, r)| u64::from(p - r))
            .sum::<u64>()
            == self.generic_total()
            && self.snow.is_none_or(|snow| {
                payment
                    .into_iter()
                    .zip(self.required)
                    .zip(snow.available)
                    .map(|((paid, fixed), held)| u64::from((paid - fixed).min(held)))
                    .sum::<u64>()
                    >= u64::from(snow.required)
            })
    }
    pub fn generic_total(&self) -> u64 {
        u64::from(self.generic) + self.additional_generic
    }

    fn total_cost(&self) -> u64 {
        self.required.into_iter().map(u64::from).sum::<u64>() + self.generic_total()
    }
    /// Exhaustive for spaces up to 64 points, bounded for larger numeric spaces.
    pub(super) fn representatives(&self, mut emit: impl FnMut(Mana)) {
        if let Some(locked) = self.nongeneric {
            locked.representatives(*self, emit);
            return;
        }
        if let Some(snow) = self.snow_as_any_color {
            self.snow_color_representatives(snow, emit);
            return;
        }
        fn visit(
            d: &ManaPaymentDomain,
            i: usize,
            left: u64,
            snow_left: u32,
            mut paid: Mana,
            count: &mut usize,
            emit: &mut impl FnMut(Mana),
        ) {
            if *count == 64 || u64::from(snow_left) > left {
                return;
            }
            if i == 5 {
                if u64::from(d.available[i] - d.required[i]) >= left
                    && (left as u32).min(d.snow.map_or(0, |snow| snow.available[i])) >= snow_left
                {
                    paid[i] += left as u32;
                    *count += 1;
                    emit(paid);
                }
                return;
            }
            let spare = d.available[i] - d.required[i];
            // Prune impossible branches before iterating. Work is bounded by
            // six components and the number of emitted representatives.
            let remaining_capacity: u64 = (i + 1..6)
                .map(|j| u64::from(d.available[j] - d.required[j]))
                .sum();
            let snow_here = d.snow.map_or(0, |snow| snow.available[i]);
            let snow_later = d.snow.map_or(0, |snow| {
                (i + 1..6)
                    .map(|j| u64::from(snow.available[j].min(d.available[j] - d.required[j])))
                    .sum()
            });
            let minimum_snow = u64::from(snow_left).saturating_sub(snow_later) as u32;
            if minimum_snow > snow_here {
                return;
            }
            let minimum = left
                .saturating_sub(remaining_capacity)
                .max(u64::from(minimum_snow));
            let maximum = u64::from(spare)
                .min(left)
                .min(left.saturating_sub(u64::from(snow_left.saturating_sub(snow_here))));
            for amount in minimum..=maximum {
                let mana = amount as u32;
                paid[i] = d.required[i] + mana;
                visit(
                    d,
                    i + 1,
                    left - amount,
                    snow_left.saturating_sub(mana.min(snow_here)),
                    paid,
                    count,
                    emit,
                );
                if *count == 64 {
                    break;
                }
            }
        }
        if (0..6).any(|i| self.available[i] < self.required[i]) {
            return;
        }
        visit(
            self,
            0,
            self.generic_total(),
            self.snow.map_or(0, |snow| snow.required),
            self.required,
            &mut 0,
            &mut emit,
        );
    }

    fn snow_color_representatives(&self, snow: Mana, mut emit: impl FnMut(Mana)) {
        fn visit(
            available: &[u64],
            useful: &[u64],
            left: u64,
            needed: u64,
            mut paid: Mana,
            emitted: &mut usize,
            emit: &mut impl FnMut(Mana),
        ) {
            let Some((&capacity, later)) = available.split_first() else {
                *emitted += 1;
                emit(paid);
                return;
            };
            if left < needed {
                return;
            }
            // Each useful unit covers a colored symbol. A component's first
            // units pay their own color, then its snow surplus can cover others.
            let ceiling = useful[0];
            let later_useful: u64 = useful[1..].iter().sum();
            let minimum_useful = needed.saturating_sub(later_useful);
            if minimum_useful > ceiling {
                return;
            }
            let minimum = minimum_useful.max(left.saturating_sub(later.iter().sum()));
            let maximum = capacity.min(left).min(left - needed + ceiling);
            let color = 6 - available.len();
            let base = paid[color];
            for amount in minimum..=maximum {
                paid[color] = base + amount as u32;
                visit(
                    later,
                    &useful[1..],
                    left - amount,
                    needed.saturating_sub(ceiling.min(amount)),
                    paid,
                    emitted,
                    emit,
                );
                if *emitted == 64 {
                    break;
                }
            }
        }

        let colorless = self.required[5];
        if self.available[5] < colorless {
            return;
        }
        let mut available = self.available.map(u64::from);
        available[5] -= u64::from(colorless);
        let mut useful = std::array::from_fn::<_, 6, _>(|i| {
            available[i].min(u64::from(self.required[i]) + u64::from(snow[i]))
        });
        useful[5] = available[5].min(u64::from(snow[5]));
        let mut paid = [0; 6];
        paid[5] = colorless;
        visit(
            &available,
            &useful,
            self.total_cost() - u64::from(colorless),
            self.required[..5].iter().copied().map(u64::from).sum(),
            paid,
            &mut 0,
            &mut emit,
        );
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn snow_colors_payable(pool: [u128; 6], snow: [u128; 6], required: Mana) -> bool {
    let required = required.map(u128::from);
    pool[5] >= required[5]
        && (0..5)
            .map(|i| required[i].saturating_sub(pool[i]))
            .sum::<u128>()
            <= (0..6)
                .map(|i| snow[i].min(pool[i].saturating_sub(required[i])))
                .sum::<u128>()
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastInfo {
    pub(super) fn record_payment(&mut self, payment: Mana, treasure_units: u64) {
        self.payment = payment;
        self.treasure_mana_units = treasure_units;
        self.treasure_mana_spent = treasure_units != 0;
    }

    pub fn mana_spent(self) -> u64 {
        self.payment.into_iter().map(u64::from).sum()
    }
    pub fn colors_spent(self) -> u8 {
        (0..5).filter(|&i| self.payment[i] > 0).count() as u8
    }
}

/// Frozen identity and actual payment of the completed cast that caused a trigger.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CastPaymentEvent {
    pub mana_value: u64,
    /// Effective card types of the selected spell when its cast committed.
    #[serde(skip)]
    pub kinds: u16,
    /// Effective colors at casting, updated to last known colors at stack departure.
    pub colors: u8,
    pub stack_id: u64,
    pub object: ObjectRef,
    pub card: Card,
    pub controller: Player,
    #[serde(skip)]
    pub cast_ordinal: u64,
    #[serde(skip)]
    pub cast_from_own_hand: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub escaped: bool,
    pub payment: Mana,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub treasure_mana_spent: bool,
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub treasure_mana_units: u64,
    /// Number of actual paid units produced by Cave sources.
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub cave_mana_spent: u64,
    /// Actual paid units whose producer was a creature when it made the mana.
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub creature_mana_spent: u64,
    #[serde(skip_serializing_if = "mana_lots::is_zero")]
    pub snow_mana_spent: u64,
    #[serde(skip)]
    pub snow_colors: u8,
    /// Actual Web-slinging return receipt; absent for other casts and uncast copies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_slinging_return_mana_value: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn record_mana_provenance(
        &mut self,
        provenance: Option<Box<mana_lots::SpellManaProvenance>>,
    ) {
        if let Some(prior) = &mut self.mana_provenance {
            let paid = provenance.unwrap_or_default();
            prior.sources = paid.sources;
            prior.creature_mana_spent = paid.creature_mana_spent;
            prior.snow_mana_spent = paid.snow_mana_spent;
            prior.snow_colors = paid.snow_colors;
        } else {
            self.mana_provenance = provenance;
        }
    }

    pub(super) fn convokers(&self) -> Option<&SharedVec<ObjectRef>> {
        self.mana_provenance
            .as_ref()
            .and_then(|spent| spent.convokers.as_ref())
    }

    pub(super) fn record_convokers(&mut self, convokers: SharedVec<ObjectRef>) {
        self.mana_provenance
            .get_or_insert_with(Box::default)
            .convokers = Some(convokers);
    }

    pub(super) fn cave_mana_spent(&self) -> u64 {
        self.mana_provenance
            .iter()
            .flat_map(|provenance| provenance.sources.iter())
            .filter(|payment| payment.cave)
            .map(|payment| payment.amount)
            .sum()
    }

    pub(super) fn paid_mana_from(&self, source: ObjectRef) -> bool {
        self.mana_provenance
            .iter()
            .flat_map(|provenance| provenance.sources.iter())
            .any(|payment| payment.source == source && payment.amount > 0)
    }

    /// Mana spent is a fact of an actual cast, never inherited by a spell copy.
    pub(super) fn actual_cast_event(&self) -> Option<CastPaymentEvent> {
        self.cast
            .filter(|_| !self.is_copy)
            .zip(self.source)
            .map(|(cast, source)| CastPaymentEvent {
                mana_value: self.mana_value(),
                kinds: source.facts.kinds,
                colors: source.facts.colors,
                stack_id: self.id,
                object: source.object,
                card: source.card,
                controller: cast.caster,
                cast_ordinal: cast.cast_ordinal,
                cast_from_own_hand: cast.cast_from_own_hand,
                escaped: cast.method.is_escape() && cast.origin == Zone::Graveyard,
                payment: cast.payment,
                treasure_mana_spent: cast.treasure_mana_spent,
                treasure_mana_units: cast.treasure_mana_units,
                cave_mana_spent: self.cave_mana_spent(),
                creature_mana_spent: self
                    .mana_provenance
                    .as_ref()
                    .map_or(0, |paid| paid.creature_mana_spent),
                snow_mana_spent: self.snow_mana_spent(),
                snow_colors: self
                    .mana_provenance
                    .as_ref()
                    .map_or(0, |paid| paid.snow_colors),
                web_slinging_return_mana_value: cast.web_slinging_return_mana_value,
            })
    }
    pub(super) fn snow_mana_spent(&self) -> u64 {
        if self.is_copy {
            return 0;
        }
        self.mana_provenance
            .as_ref()
            .map_or(0, |paid| paid.snow_mana_spent)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn live_cast_spell(&self, item: &SpellView) -> Option<ObjectRef> {
        let event = item.cast_event.as_deref()?;
        self.state
            .stack
            .iter()
            .any(|spell| {
                spell.kind == StackKind::Spell
                    && spell.id == event.stack_id
                    && !spell.is_copy
                    && spell
                        .source
                        .is_some_and(|source| source.object == event.object)
            })
            .then_some(event.object)
    }
    pub(super) fn grant_cast_spell_trigger(&mut self, item: &SpellView, ability: u16) {
        let (Some(recipient), Some(grantor)) = (self.live_cast_spell(item), item.source) else {
            return;
        };
        self.grant_trigger_to_entering_object(
            recipient,
            grantor.object,
            item.trigger_definition(),
            item.controller,
            ability,
        );
    }
    pub(super) fn item_cast_payment(&self, item: &SpellView) -> Mana {
        item.cast_event
            .as_ref()
            .map(|e| e.payment)
            .or_else(|| item.cast.map(|c| c.payment))
            .unwrap_or([0; 6])
    }
    pub(super) fn cast_payment_condition(
        &self,
        condition: TriggerCondition,
        source: ObjectRef,
        event: Option<&CastPaymentEvent>,
        departed_power: Option<i128>,
        departed_counters: Option<&[SourceCounterQuantityView]>,
    ) -> bool {
        if let Some((kind, offset)) = condition.cast_mana_value_source_counter() {
            let count = self.source_counter_quantity_live(source, kind).or_else(|| {
                departed_counters?
                    .iter()
                    .find(|row| row.kind == kind)
                    .map(|row| row.count)
            });
            if !event.zip(count).is_some_and(|(event, count)| {
                u128::from(event.mana_value) == u128::from(count) + u128::from(offset)
            }) {
                return false;
            }
        }
        if condition.requires_treasure_mana()
            && !event.is_some_and(|event| event.treasure_mana_spent)
        {
            return false;
        }
        if condition.requires_snow_mana_matching_spell_color()
            && !event.is_some_and(|event| event.snow_colors & event.colors != 0)
        {
            return false;
        }
        if let Some(minimum) = condition.creature_mana_spent_minimum()
            && !event.is_some_and(|event| event.creature_mana_spent >= minimum.get())
        {
            return false;
        }
        if condition.requires_mana_spent_above_source_power() {
            let Some(event) = event else {
                return false;
            };
            let power =
                if self.on_battlefield(source.card) && self.object_ref(source.card) == source {
                    Some(self.stats(source.card).power)
                } else {
                    departed_power
                };
            let spent = event.payment.into_iter().map(i128::from).sum::<i128>();
            if power.is_none_or(|power| spent <= power) {
                return false;
            }
        }
        if condition.requires_mana_spent_below_value()
            && !event.is_some_and(|event| {
                event.payment.into_iter().map(u64::from).sum::<u64>() < event.mana_value
            })
        {
            return false;
        }
        let Some((minimum, increment)) = condition.mana_spent_rule() else {
            return true;
        };
        let Some(event) = event else { return false };
        let spent = event.payment.into_iter().map(u64::from).sum::<u64>();
        if spent < minimum {
            return false;
        }
        if !increment {
            return true;
        }
        self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && self.is_creature(source.card)
            && {
                let stats = self.stats(source.card);
                i128::from(spent) > stats.power || i128::from(spent) > stats.toughness
            }
    }
}
