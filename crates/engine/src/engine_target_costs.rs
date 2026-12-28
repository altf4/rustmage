//! Target-aware cost proposals. Queries observe current facts; virtual funding
//! never changes which targets qualify. Only the final total enters mutable state.
use super::*;

#[cfg(feature = "test-support")]
thread_local! {
    static TARGET_PAYMENT_PROOFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(feature = "test-support")]
impl Game {
    pub fn take_target_payment_proofs() -> usize {
        TARGET_PAYMENT_PROOFS.replace(0)
    }
}

use crate::cards::{CREATURE_TYPES, CreatureType};

#[derive(Clone, Copy)]
enum BundleFilter {
    Kinds(u16),
    CreatureType(CreatureType),
}

#[derive(Clone, Copy)]
struct TargetBundle {
    filter: BundleFilter,
    generic: u64,
}

impl Default for TargetBundle {
    fn default() -> Self {
        Self {
            filter: BundleFilter::Kinds(0),
            generic: 0,
        }
    }
}

impl TargetBundle {
    fn matches(self, game: &Game, types: &SubtypeTargetTaxes, actor: Player, id: CardId) -> bool {
        match self.filter {
            BundleFilter::Kinds(kinds) => {
                kinds != 0
                    && game.state.objects[id as usize].controller != actor
                    && game.current_kinds(id) & kinds != 0
            }
            BundleFilter::CreatureType(kind) => types.of(game, actor, id).contains_type(kind),
        }
    }
}

/// One index per actor and immutable world. Equal provider types are collapsed,
/// and each opposing permanent is classified once for all casts/activations.
pub(super) struct SubtypeTargetTaxes {
    rates: Vec<(CreatureType, u64)>,
    memberships: std::cell::RefCell<linear::IdMap<Option<subtypes::CreatureTypeSet>>>,
}

impl SubtypeTargetTaxes {
    pub(super) fn new(game: &Game, actor: Player) -> Self {
        use crate::cards::StaticAbilityFragment::OpponentTargetSubtypeBundleTax;
        let mut rates = [None::<(CreatureType, u64)>; CREATURE_TYPES.len()];
        let query = std::cell::LazyCell::new(|| game.characteristic_query());
        for &id in &game.state.static_sources {
            let source = &game.state.objects[id as usize];
            if source.zone != Zone::Battlefield || source.controller == actor {
                continue;
            }
            for (index, group) in source.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    if let OpponentTargetSubtypeBundleTax { subtype, generic } = *fragment
                        && generic != 0
                        && query.continuous_group_available(game.object_ref(id), index, group)
                    {
                        let rate = rates[subtype.index()].get_or_insert((subtype, 0));
                        rate.1 = rate.1.saturating_add(u64::from(generic));
                    }
                }
            }
        }
        Self {
            rates: rates.into_iter().flatten().collect(),
            memberships: std::cell::RefCell::new(linear::IdMap::default()),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rates.is_empty()
    }

    fn of(&self, game: &Game, actor: Player, id: CardId) -> subtypes::CreatureTypeSet {
        let Some(object) = game.state.objects.get(id as usize) else {
            return subtypes::CreatureTypeSet::default();
        };
        if self.rates.is_empty() || object.zone != Zone::Battlefield || object.controller == actor {
            return subtypes::CreatureTypeSet::default();
        }
        let key = linear::identity(Some(game.object_ref(id)));
        if let Some(Some(types)) = self.memberships.borrow().get(key) {
            return *types;
        }
        let types = subtypes::battlefield_creature_types(game, id);
        *self.memberships.borrow_mut().entry(key) = Some(types);
        types
    }

    fn fee(&self, types: subtypes::CreatureTypeSet) -> u64 {
        if types.is_empty() {
            return 0;
        }
        self.rates
            .iter()
            .filter(|&&(kind, _)| types.contains_type(kind))
            .fold(0u64, |total, &(_, fee)| total.saturating_add(fee))
    }

    pub(super) fn candidate_fee(&self, game: &Game, actor: Player, target: Target) -> u64 {
        if let Target::Card(id) = target {
            self.fee(self.of(game, actor, id))
        } else {
            0
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct Completion<'a> {
    actor: Player,
    source: ObjectRef,
    definition: Card,
    plan: TargetPlan,
    chosen: &'a [BoundTarget],
    group: u16,
    extra: Option<Target>,
    finished: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct CostedTargetCompletion<'a> {
    item: &'a SpellView,
    plan: TargetPlan,
    optional_targets_help: bool,
    discount_for_creature: bool,
    discount_for_own_creature: bool,
}

#[derive(Clone, Copy)]
enum TargetPricing {
    Unchanged,
    MissingSource,
    Activation,
    Spell { target_payment: bool },
}

const SINGLETON_TARGET_GROUPS: usize = 5;
const SINGLETON_BUNDLE_TYPES: usize = 2;
const SINGLETON_TARGET_STATES: usize = 1 << (SINGLETON_TARGET_GROUPS + SINGLETON_BUNDLE_TYPES);

#[derive(Clone, Copy)]
struct SingletonTargetWitness {
    fee: u64,
    by_group: [Option<CardId>; SINGLETON_TARGET_GROUPS],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn visit_opposing_target_life_costs(
        &self,
        actor: Player,
        mut emit: impl FnMut(ObjectRef, u32) -> bool,
    ) -> bool {
        use crate::cards::StaticAbilityFragment::OpponentSpellsTargetingSourceLifeCost;
        let mut query = None;
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield || object.controller == actor {
                continue;
            }
            let reference = self.object_ref(id);
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    if let OpponentSpellsTargetingSourceLifeCost(amount) = *fragment
                        && amount != 0
                        && query
                            .get_or_insert_with(|| self.characteristic_query())
                            .continuous_group_available(reference, index, group)
                        && emit(reference, amount)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Distinct-target adjustments and one-off creature-target discounts are independent.
    fn target_mana_rates(
        &self,
        actor: Player,
        targets_source: impl Fn(ObjectRef) -> bool,
    ) -> (i64, u64, u64) {
        self.visit_target_mana_rates(actor, targets_source, |_, _| {}, None)
    }

    fn visit_target_mana_rates(
        &self,
        actor: Player,
        targets_source: impl Fn(ObjectRef) -> bool,
        mut charge: impl FnMut(CardId, u64),
        bundle_quotes: Option<&mut Vec<TargetBundle>>,
    ) -> (i64, u64, u64) {
        use crate::cards::StaticAbilityFragment::{
            ControlledPermanentTargetTax, ControlledSpellsTargetingCreatureReduction,
            OpponentSpellTargetBundleTax, OpponentSpellsTargetingSourceGenericCost,
            OpposingSpellTaxPerControlledKeywordCreature, SpellCostPerTarget,
        };
        let mut per_target = 0i64;
        let mut creature_discount = 0u64;
        let mut source_increase = 0u64;
        let mut counted_grants = false;
        // A provider contributes a rate, not a new traversal of all
        // recipients. Aggregate duplicate keyword conditions first.
        let mut taxes: Vec<(Keywords, u64)> = Vec::new();
        let mut bundle_taxes = linear::IdMap::<(u16, u64)>::default();
        let mut query = None;
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let (rate, discount, increase) = match *fragment {
                        SpellCostPerTarget { caster, change }
                            if caster.matches(object.controller, actor) =>
                        {
                            (change, 0, 0)
                        }
                        ControlledSpellsTargetingCreatureReduction(amount)
                            if object.controller == actor =>
                        {
                            (0, amount, 0)
                        }
                        OpponentSpellsTargetingSourceGenericCost(amount)
                            if object.controller != actor
                                && targets_source(self.object_ref(id)) =>
                        {
                            (0, 0, u64::from(amount))
                        }
                        ControlledPermanentTargetTax { .. }
                            if !counted_grants
                                && object.controller != actor
                                && object.zone == Zone::Battlefield =>
                        {
                            // The layer-six result includes every surviving grant. Visit
                            // each exact target once, even across distinct target groups.
                            counted_grants = true;
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            for (target, recipient) in self.state.objects.iter().enumerate() {
                                let target = target as CardId;
                                if recipient.zone == Zone::Battlefield
                                    && recipient.controller != actor
                                    && targets_source(self.object_ref(target))
                                {
                                    let fee = query.granted_target_tax(target);
                                    source_increase = source_increase.saturating_add(fee);
                                    charge(target, fee);
                                }
                            }
                            continue;
                        }
                        OpponentSpellTargetBundleTax { kinds, generic }
                            if object.controller != actor
                                && object.zone == Zone::Battlefield
                                && generic != 0 =>
                        {
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            if query.continuous_group_available(self.object_ref(id), index, group) {
                                let (mask, total) = bundle_taxes.entry(u128::from(kinds));
                                *mask = kinds;
                                *total = total.saturating_add(u64::from(generic));
                            }
                            continue;
                        }
                        OpposingSpellTaxPerControlledKeywordCreature { keyword, generic }
                            if object.controller != actor && object.zone == Zone::Battlefield =>
                        {
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            if !query.continuous_group_available(self.object_ref(id), index, group)
                            {
                                continue;
                            }
                            if let Some((_, total)) = taxes.iter_mut().find(|(k, _)| *k == keyword)
                            {
                                *total = total.saturating_add(u64::from(generic));
                            } else {
                                // Each condition is a printed keyword. Keep the lookup independent
                                // of provider count, even for unsupported custom combinations.
                                if taxes.len() == u64::BITS as usize {
                                    return (per_target, 0, u64::MAX);
                                }
                                taxes.push((keyword, u64::from(generic)));
                            }
                            continue;
                        }
                        _ => continue,
                    };
                    if object.zone == Zone::Battlefield
                        && query
                            .get_or_insert_with(|| self.characteristic_query())
                            .continuous_group_available(self.object_ref(id), index, group)
                    {
                        per_target = per_target.saturating_add(i64::from(rate));
                        creature_discount = creature_discount.saturating_add(u64::from(discount));
                        source_increase = source_increase.saturating_add(increase);
                        if increase != 0 {
                            charge(id, increase);
                        }
                    }
                }
            }
        }
        let bundle_taxes = bundle_taxes.values();
        if let Some(quotes) = bundle_quotes {
            quotes.extend(
                legality_work::rows(bundle_taxes)
                    .iter()
                    .map(|&(kinds, generic)| TargetBundle {
                        filter: BundleFilter::Kinds(kinds),
                        generic,
                    }),
            );
        }
        if !bundle_taxes.is_empty() {
            let mut target_fees = linear::IdMap::<Option<u64>>::default();
            let mut targeted_kinds = 0;
            for (index, object) in self.state.objects.iter().enumerate() {
                let id = index as CardId;
                if object.zone == Zone::Battlefield
                    && object.controller != actor
                    && targets_source(self.object_ref(id))
                {
                    let kinds = self.current_kinds(id);
                    targeted_kinds |= kinds;
                    let fee = target_fees.entry(u128::from(kinds)).get_or_insert_with(|| {
                        legality_work::rows(bundle_taxes)
                            .iter()
                            .filter(|(mask, _)| kinds & mask != 0)
                            .fold(0u64, |total, (_, fee)| total.saturating_add(*fee))
                    });
                    if *fee != 0 {
                        charge(id, *fee);
                    }
                }
            }
            for &(mask, fee) in legality_work::rows(bundle_taxes) {
                if targeted_kinds & mask != 0 {
                    source_increase = source_increase.saturating_add(fee);
                }
            }
        }
        if !taxes.is_empty() {
            let query = query.or_rollback("query");
            for (i, object) in self.state.objects.iter().enumerate() {
                let id = i as CardId;
                if object.zone != Zone::Battlefield
                    || object.controller == actor
                    || !targets_source(self.object_ref(id))
                    || !self.is_creature(id)
                {
                    continue;
                }
                let keywords = query.keywords(id);
                for &(keyword, fee) in &taxes {
                    if keywords.contains(keyword) {
                        source_increase = source_increase.saturating_add(fee);
                        charge(id, fee);
                    }
                }
            }
        }
        (per_target, creature_discount, source_increase)
    }

    fn target_creature_controller(&self, target: Target) -> Option<Player> {
        let Target::Card(id) = target else {
            return None;
        };
        (self.on_battlefield(id) && self.is_creature(id))
            .then(|| self.state.objects[id as usize].controller)
    }

    fn targets_creature(
        &self,
        targets: &[BoundTarget],
        extra: Option<Target>,
        owner: Option<Player>,
    ) -> bool {
        let qualifies = |target| {
            self.target_creature_controller(target)
                .is_some_and(|controller| owner.is_none_or(|wanted| wanted == controller))
        };
        extra.is_some_and(qualifies)
            || targets
                .iter()
                .any(|bound| self.same_target_object(*bound) && qualifies(bound.target))
    }

    pub(super) fn opposing_subtype_target_tax(
        &self,
        actor: Player,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> u64 {
        if targets.is_empty() && extra.is_none() {
            return 0;
        }
        let taxes = ability_evaluation::subtype_target_taxes(self, actor);
        if taxes.is_empty() {
            return 0;
        }
        let mut types = subtypes::CreatureTypeSet::default();
        if let Some(Target::Card(id)) = extra {
            types.union(taxes.of(self, actor, id));
        }
        for bound in legality_work::rows(targets) {
            if let Target::Card(id) = bound.target
                && self.same_target_object(*bound)
            {
                types.union(taxes.of(self, actor, id));
            }
        }
        taxes.fee(types)
    }

    /// CR 115.9 counts one object or player once across target clauses. The
    /// normal target visitor gives each stack object a single canonical target.
    pub(super) fn per_target_adjustments(
        &self,
        actor: Player,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> (u64, u64) {
        if targets.is_empty() && extra.is_none() {
            return (0, 0);
        }
        let targeted = Self::target_objects(targets);
        let (rate, creature_discount, source_increase) = self.target_mana_rates(actor, |source| {
            extra == Some(Target::Card(source.card))
                || targeted.contains(linear::identity(Some(source)))
        });
        let source_increase =
            source_increase.saturating_add(self.opposing_subtype_target_tax(actor, targets, extra));
        let discount = if creature_discount > 0 && self.targets_creature(targets, extra, None) {
            creature_discount
        } else {
            0
        };
        if rate == 0 {
            return (source_increase, discount);
        }
        let mut seen = linear::IdSet::default();
        let mut count = 0u64;
        for bound in targets {
            let key = match bound.target {
                Target::Card(id) | Target::Spell(id) => {
                    (linear::target(bound.target) >> 64) << 96
                        | u128::from(id) << 64
                        | u128::from(bound.object.map_or(0, |r| r.generation))
                }
                Target::Stack(id) => (3 << 96) | u128::from(id),
                Target::Player(player) => player.index() as u128,
            };
            if seen.insert(key) {
                count += 1;
            }
        }
        if extra.is_some_and(|target| !targets.iter().any(|bound| bound.target == target)) {
            count += 1;
        }
        let generic = rate.unsigned_abs().saturating_mul(count);
        if rate > 0 {
            (generic.saturating_add(source_increase), discount)
        } else {
            (source_increase, generic.saturating_add(discount))
        }
    }

    pub(super) fn cast_requires_target_payment(&self, actor: Player, card: Card) -> bool {
        if card.additional_target_mana().is_some()
            || card.additional_cost().is_some_and(|cost| {
                cost.kind == EffectChoiceKind::CollectEvidenceForTargetManaValue
            })
        {
            return true;
        }
        if card.x_symbols() > 0
            && match card.effect() {
                Effect::Spell(plan, _) | Effect::Aura(plan) => {
                    plan.chosen_x_exact_mana_value().is_some()
                }
                Effect::Modal(modes) => modes
                    .iter()
                    .any(|mode| mode.targets.chosen_x_exact_mana_value().is_some()),
                _ => false,
            }
        {
            return true;
        }
        let has_target = |plan: TargetPlan| match plan {
            TargetPlan::Single(spec) => spec.rule != TargetRule::None,
            TargetPlan::Groups(groups) => groups.iter().any(|spec| spec.rule != TargetRule::None),
        };
        let can_target = match card.effect() {
            Effect::Spell(plan, _) | Effect::Aura(plan) => has_target(plan),
            Effect::Modal(modes) => modes.iter().any(|mode| has_target(mode.targets)),
            _ => false,
        } || card.kicked_targets().is_some_and(has_target)
            || card.bargain_targets().is_some_and(has_target)
            || card
                .gift()
                .is_some_and(|gift| has_target(gift.promised_targets))
            || card
                .teamwork()
                .and_then(|teamwork| teamwork.paid_targets)
                .is_some_and(has_target);
        can_target && self.target_cost_rules_apply(actor)
    }

    fn target_cost_rules_apply(&self, actor: Player) -> bool {
        !ability_evaluation::subtype_target_taxes(self, actor).is_empty()
            || self.target_mana_rates(actor, |_| true) != (0, 0, 0)
            || self.visit_opposing_target_life_costs(actor, |_, _| true)
    }

    pub(super) fn announcement_requires_target_payment(&self, a: &Announcement) -> bool {
        a.own_creature_target_surcharge() != 0
            // A mutating spell acquires its target from the casting method.
            // Casting the same card normally has no such target.
            || (a.item.kind == StackKind::Spell
                && a.item.cast.is_some_and(|cast| cast.method == CastMethod::Mutate)
                && self.target_cost_rules_apply(a.item.controller))
            || a.item.source.is_some_and(|source| {
                self.cast_requires_target_payment(a.item.controller, source.card)
            })
    }

    /// Isolate changes in the set or number of targets available at each X.
    /// A homogeneous count-only discount is monotonic on each side of saturation.
    pub(super) fn add_target_price_x_cuts(&self, a: &Announcement, cuts: &mut Vec<u64>) -> bool {
        let card = a.item.source.or_rollback("spell cost source").card;
        if !self.announcement_requires_target_payment(a) && !card.has_target_cost_modifier() {
            return false;
        }
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            for index in 0..modes.len() {
                let mut choice = a.clone();
                choice.item.mode = Some(index as u16);
                self.add_target_price_x_cuts_for_mode(&choice, cuts, false);
            }
            return false;
        }
        self.add_target_price_x_cuts_for_mode(a, cuts, true)
    }

    fn add_target_price_x_cuts_for_mode(
        &self,
        a: &Announcement,
        cuts: &mut Vec<u64>,
        allow_count_only: bool,
    ) -> bool {
        let Some((plan, program)) = a.item.program() else {
            return false;
        };
        let mut threshold_cuts = program
            .iter()
            .filter_map(|instruction| match *instruction {
                Instruction::DamageDividedScaled(AmountValue::ChosenXWithThresholdMultiplier {
                    minimum,
                    ..
                })
                | Instruction::DistributeCountersScaled {
                    total: AmountValue::ChosenXWithThresholdMultiplier { minimum, .. },
                    ..
                } => Some(u64::from(minimum)),
                _ => None,
            })
            .peekable();
        let threshold_division = threshold_cuts.peek().is_some();
        cuts.extend(threshold_cuts);
        let card = a.item.source.or_rollback("spell cost source").card;
        let target_factor = program.first().and_then(Instruction::x_target_factor);
        let group = self
            .exact_x_target_group(&a.item)
            .map(|(group, _)| group)
            .or_else(|| {
                (card.targets_up_to_x()
                    || a.item.chosen_x_division_amount().is_some()
                    || target_factor.is_some()
                    || program.iter().any(|instruction| {
                        matches!(instruction, Instruction::DistributeCountersX { .. })
                    }))
                .then_some(0)
            });
        if let Some((_, base)) = plan.chosen_x_exact_mana_value() {
            // A target of value v qualifies only at X = v. An optional target can
            // therefore change the price at v while leaving both neighbors unchanged.
            // Use stack characteristics for spells, including the chosen X and copies.
            self.visit_item_target_mana_values(&a.item, *base, |value| {
                cuts.extend([value, value.saturating_add(1)]);
                false
            });
        }
        if let Some((spec, base)) = plan.chosen_x_target_ceiling() {
            self.visit_item_targets(&a.item, *base, |target| {
                if let Target::Card(id) = target {
                    cuts.push(Self::target_x_bound(self, spec.rule, id));
                }
                false
            });
        }
        let Some(spec) = group.and_then(|group| plan.group(group)) else {
            return false;
        };
        let rule = match spec.rule {
            TargetRule::Grouped { base, .. } => *base,
            _ => plan
                .chosen_x_target_ceiling()
                .map_or(spec.rule, |(_, base)| *base),
        };
        let mut count = 0u64;
        self.visit_item_targets(&a.item, rule, |_| {
            count += 1;
            false
        });
        let (per_target, creature_discount, source_increase) =
            self.target_mana_rates(a.item.controller, |_| true);
        let factor = u64::from(target_factor.unwrap_or(1));
        let only_count = allow_count_only
            && factor == 1
            && !threshold_division
            && matches!(plan, TargetPlan::Single(_))
            && spec.rule.group_constraint().is_none()
            && plan.chosen_x_target_ceiling().is_none()
            && per_target < 0
            && creature_discount == 0
            && source_increase == 0
            && ability_evaluation::subtype_target_taxes(self, a.item.controller).is_empty()
            && a.own_creature_target_surcharge() == 0
            && card.additional_target_mana().is_none()
            && !card.has_target_cost_modifier()
            && a.additional_cost().is_none()
            && !self.visit_opposing_target_life_costs(a.item.controller, |_, _| true);
        if only_count {
            cuts.push(count);
            cuts.push(count + 1);
        } else {
            // Independent target groups and target-specific payments can make different
            // sizes affordable. Only actual candidates can create new cardinalities.
            cuts.extend(1..=count.div_ceil(factor) + 1);
        }
        only_count
    }

    pub(super) fn target_evidence_threshold(&self, a: &Announcement) -> Option<u64> {
        let additional = a.printed_additional_cost()?;
        if additional.kind != EffectChoiceKind::CollectEvidenceForTargetManaValue {
            return None;
        }
        // Independent target occurrences can bind the same permanent (CR 115.3).
        // Each chosen occurrence contributes its current value before payment.
        Some(
            legality_work::rows(&a.item.targets)
                .iter()
                .filter_map(|bound| bound.object)
                .map(|object| self.object_mana_value(object.card))
                .try_fold(0u64, u64::checked_add)
                .capacity("target evidence threshold exhausted"),
        )
    }

    fn target_objects(targets: &[BoundTarget]) -> linear::IdSet {
        let mut selected = linear::IdSet::default();
        for bound in legality_work::rows(targets) {
            if matches!(bound.target, Target::Card(_)) {
                selected.insert(linear::identity(bound.object));
            }
        }
        selected
    }

    pub(super) fn locked_target_life_costs(&self, a: &Announcement) -> Vec<u32> {
        let mut fees = Vec::new();
        if !a.item.targets.is_empty() {
            let selected = Self::target_objects(&a.item.targets);
            self.visit_opposing_target_life_costs(a.item.controller, |source, amount| {
                if selected.contains(linear::identity(Some(source))) {
                    fees.push(amount);
                }
                false
            });
        }
        fees
    }

    fn fixed_singleton_target_witness(
        &self,
        item: &SpellView,
        groups: &[TargetSpec],
        targets: &mut Vec<BoundTarget>,
        mana: &[u64],
        types: &SubtypeTargetTaxes,
        bundles: &[TargetBundle],
    ) -> bool {
        assert!(bundles.len() <= SINGLETON_BUNDLE_TYPES);
        let full = (1usize << groups.len()) - 1;
        let bundle_bit = |index: usize| 1usize << (groups.len() + index);
        let mut covered = 0usize;
        let mut already_bound = linear::IdSet::default();
        let bundle_bits = |id| {
            bundles.iter().enumerate().fold(0, |bits, (index, bundle)| {
                if bundle.matches(self, types, item.controller, id) {
                    bits | bundle_bit(index)
                } else {
                    bits
                }
            })
        };
        let added_fee = |bits: usize, kinds_only: bool| {
            bundles
                .iter()
                .enumerate()
                .filter(|&(index, bundle)| {
                    bits & bundle_bit(index) != 0
                        && (!kinds_only || matches!(bundle.filter, BundleFilter::Kinds(_)))
                })
                .fold(0u64, |total, (_, bundle)| {
                    total.saturating_add(bundle.generic)
                })
        };
        for bound in legality_work::rows(targets) {
            let Target::Card(id) = bound.target else {
                return false;
            };
            if usize::from(bound.group) >= groups.len() || !self.same_target_object(*bound) {
                return false;
            }
            covered |= 1 << bound.group;
            already_bound.insert(id);
            covered |= bundle_bits(id);
        }

        let mut membership = legality_work::table(0usize, self.state.objects.len());
        for (group, spec) in groups.iter().enumerate() {
            let bit = 1 << group;
            if covered & bit == 0 {
                self.visit_item_targets(item, spec.rule, |target| {
                    if let Target::Card(id) = target {
                        membership[id as usize] |= bit;
                    }
                    false
                });
            }
        }

        // Exact objects with identical eligibility and bundle membership are
        // interchangeable for funding. Keep the cheapest representative.
        let mut representatives = [None::<(u64, CardId)>; SINGLETON_TARGET_STATES];
        for (index, &roles) in legality_work::rows(&membership).iter().enumerate() {
            if roles == 0 {
                continue;
            }
            let id = index as CardId;
            let taxes = bundle_bits(id);
            let signature = roles | taxes;
            let fee = if already_bound.contains(id) {
                0
            } else {
                mana[index] - added_fee(taxes, true)
            };
            let incumbent = &mut representatives[signature];
            if incumbent.is_none_or(|(price, _)| fee < price) {
                *incumbent = Some((fee, id));
            }
        }

        // State bits combine covered printed clauses with the active bundle
        // conditions. This fixed table is independent of board size.
        let state_count = 1 << (groups.len() + bundles.len());
        let mut witnesses = [None::<SingletonTargetWitness>; SINGLETON_TARGET_STATES];
        witnesses[covered] = Some(SingletonTargetWitness {
            fee: 0,
            by_group: [None; SINGLETON_TARGET_GROUPS],
        });
        let candidates = representatives.iter().take(state_count);
        legality_work::product(
            SINGLETON_TARGET_STATES + state_count,
            candidates.clone().flatten().count(),
        );
        for (signature, candidate) in candidates.enumerate() {
            let Some((price, id)) = *candidate else {
                continue;
            };
            let earlier = witnesses;
            for (state, witness) in earlier.iter().take(state_count).enumerate() {
                let Some(mut witness) = *witness else {
                    continue;
                };
                let fresh_groups = signature & full & !state;
                if fresh_groups == 0 {
                    continue;
                }
                let extra_tax = added_fee(signature & !state & !full, false);
                witness.fee = witness.fee.saturating_add(price).saturating_add(extra_tax);
                let next = &mut witnesses[state | signature];
                if next.is_some_and(|old| old.fee <= witness.fee) {
                    continue;
                }
                for (group, card) in witness.by_group.iter_mut().enumerate() {
                    if fresh_groups & (1 << group) != 0 {
                        *card = Some(id);
                    }
                }
                *next = Some(witness);
            }
        }
        let Some(best) = legality_work::rows(&witnesses[..state_count])
            .iter()
            .enumerate()
            .filter(|(state, _)| state & full == full)
            .filter_map(|(_, witness)| *witness)
            .min_by_key(|witness| witness.fee)
        else {
            return false;
        };
        for (group, card) in best.by_group.into_iter().enumerate() {
            if let Some(card) = card {
                let mut bound = self.bind_target(Target::Card(card));
                bound.group = group as u16;
                targets.push(bound);
            }
        }
        true
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Shared-type funding receives both fee tables"
    )]
    fn fixed_shared_type_witnesses(
        &self,
        item: &SpellView,
        rule: TargetRule,
        targets: &[BoundTarget],
        mana: &[u64],
        life: &[u64],
        types: &SubtypeTargetTaxes,
        bundle: TargetBundle,
    ) -> Option<[Option<[CardId; 2]>; 3]> {
        let mask = rule.group_constraint()?.shared_type_mask()?;
        let unit_life = legality_work::rows(life)
            .iter()
            .copied()
            .find(|&fee| fee != 0)
            .unwrap_or(0);
        if legality_work::rows(life)
            .iter()
            .any(|&fee| fee != 0 && fee != unit_life)
        {
            return None;
        }
        let existing = match targets {
            [] => None,
            [bound] if self.same_target_object(*bound) => {
                let Target::Card(card) = bound.target else {
                    return Some([None; 3]);
                };
                if !self.on_battlefield(card) {
                    return Some([None; 3]);
                }
                let kinds = self.current_kinds(card);
                let taxed = bundle.matches(self, types, item.controller, card);
                Some((card, kinds & mask, taxed))
            }
            _ => return Some([None; 3]),
        };

        // Keep the cheapest mana quote for each number of separate life fees.
        // Exact funding accounts for all other costs and life replacements.
        let mut pairs = [None::<(u64, [CardId; 2])>; 3];
        let mut offer =
            |(first_fee, first): (u64, CardId), (second_fee, second): (u64, CardId), tax| {
                let fee_count = usize::from(life[first as usize] != 0)
                    + usize::from(life[second as usize] != 0);
                let price = first_fee.saturating_add(second_fee).saturating_add(tax);
                let next = (price, [first, second]);
                let pair = &mut pairs[fee_count];
                if first != second && pair.is_none_or(|current| next < current) {
                    *pair = Some(next);
                }
            };
        // For each type, keep two distinct objects in each class of bundle and
        // uniform life fee. Each fixed class combination needs one comparison.
        let mut by_kind = [[[None::<(u64, CardId)>; 2]; 4]; u16::BITS as usize];
        self.visit_item_targets(item, rule, |target| {
            let Target::Card(card) = target else {
                return false;
            };
            if !self.on_battlefield(card) {
                return false;
            }
            let kinds = self.current_kinds(card);
            let taxed = bundle.matches(self, types, item.controller, card);
            let fee = mana[card as usize]
                - if taxed && matches!(bundle.filter, BundleFilter::Kinds(_)) {
                    bundle.generic
                } else {
                    0
                };
            let quoted = (fee, card);
            if let Some((first, first_kinds, first_taxed)) = existing {
                if kinds & first_kinds != 0 {
                    offer(
                        (0, first),
                        quoted,
                        if taxed && !first_taxed {
                            bundle.generic
                        } else {
                            0
                        },
                    );
                }
            } else {
                let class = usize::from(taxed) | (usize::from(life[card as usize] != 0) << 1);
                let mut unmatched = kinds & mask;
                while unmatched != 0 {
                    legality_work::charge(1);
                    let row = &mut by_kind[unmatched.trailing_zeros() as usize][class];
                    if row[0].is_none_or(|best| quoted < best) {
                        row[1] = row[0];
                        row[0] = Some(quoted);
                    } else if row[1].is_none_or(|second| quoted < second) {
                        row[1] = Some(quoted);
                    }
                    unmatched &= unmatched - 1;
                }
            }
            false
        });
        if existing.is_none() {
            for classes in by_kind {
                for (left, firsts) in classes.iter().enumerate() {
                    for (right, seconds) in classes.iter().enumerate().skip(left) {
                        if let (Some(first), Some(second)) =
                            (firsts[0], seconds[usize::from(left == right)])
                        {
                            offer(
                                first,
                                second,
                                if (left | right) & 1 != 0 {
                                    bundle.generic
                                } else {
                                    0
                                },
                            );
                        }
                    }
                }
            }
        }
        Some(pairs.map(|pair| pair.map(|(_, cards)| cards)))
    }

    fn costed_target_completion(
        &self,
        completion: &CostedTargetCompletion<'_>,
        targets: &mut Vec<BoundTarget>,
        group: u16,
        closed: bool,
        test: &mut impl FnMut(&[BoundTarget]) -> bool,
    ) -> bool {
        let mut life = legality_work::table(0u64, self.state.objects.len());
        let mut compound_life_fee = false;
        if completion.item.kind == StackKind::Spell {
            self.visit_opposing_target_life_costs(completion.item.controller, |r, n| {
                let fee = &mut life[r.card as usize];
                compound_life_fee |= *fee != 0;
                *fee = fee.saturating_add(u64::from(n));
                false
            });
        }
        let mut mana = legality_work::table(0u64, life.len());
        let mut saturated_mana_fee = false;
        let mut bundles = Vec::new();
        let rate = if completion.item.kind == StackKind::Spell {
            self.visit_target_mana_rates(
                completion.item.controller,
                |_| true,
                |id, amount| {
                    let fee = &mut mana[id as usize];
                    *fee = fee.saturating_add(amount);
                    saturated_mana_fee |= *fee == u64::MAX;
                },
                Some(&mut bundles),
            )
            .0
        } else {
            0
        };
        let subtype_taxes =
            ability_evaluation::subtype_target_taxes(self, completion.item.controller);
        if !subtype_taxes.is_empty() {
            bundles.extend(
                subtype_taxes
                    .rates
                    .iter()
                    .map(|&(kind, generic)| TargetBundle {
                        filter: BundleFilter::CreatureType(kind),
                        generic,
                    }),
            );
        }
        if bundles.len() <= SINGLETON_BUNDLE_TYPES
            && completion.item.kind == StackKind::Spell
            && !completion.discount_for_creature
            && !completion.discount_for_own_creature
            && completion.item.source.is_some_and(|source| {
                !source.card.has_target_cost_modifier() && source.card.additional_cost().is_none()
            })
            && !saturated_mana_fee
        {
            let bundle = bundles.first().copied().unwrap_or_default();
            match completion.plan {
                TargetPlan::Groups(groups)
                    if (2..=SINGLETON_TARGET_GROUPS).contains(&groups.len())
                        && rate == 0
                        && !completion.optional_targets_help
                        && legality_work::rows(&life).iter().all(|fee| *fee == 0)
                        && groups.iter().enumerate().all(|(index, spec)| {
                            spec.min == 1
                                && spec.max == 1
                                && self
                                    .exact_x_targets(completion.item, index as u16)
                                    .is_none()
                                && matches!(
                                    spec.rule,
                                    TargetRule::Object {
                                        zone: TargetZone::Battlefield,
                                        ..
                                    }
                                )
                        }) =>
                {
                    if closed
                        && !legality_work::rows(targets)
                            .iter()
                            .any(|target| target.group == group)
                    {
                        return false;
                    }
                    return self.fixed_singleton_target_witness(
                        completion.item,
                        groups,
                        targets,
                        &mana,
                        &subtype_taxes,
                        &bundles,
                    ) && test(targets);
                }
                TargetPlan::Single(spec)
                    if spec.min == 2
                        && spec.max == 2
                        && !compound_life_fee
                        && bundles.len() <= 1
                        && spec
                            .rule
                            .group_constraint()
                            .and_then(TargetGroupConstraint::shared_type_mask)
                            .is_some()
                        && self.exact_x_targets(completion.item, 0).is_none() =>
                {
                    // Both completions have exactly two distinct targets,
                    // so any per-target change is fixed across every pair.
                    if closed && targets.len() != 2 {
                        return false;
                    }
                    let selected = targets.len();
                    if selected == 2 {
                        return test(targets);
                    }
                    if let Some(witnesses) = self.fixed_shared_type_witnesses(
                        completion.item,
                        spec.rule,
                        targets,
                        &mana,
                        &life,
                        &subtype_taxes,
                        bundle,
                    ) {
                        return witnesses.into_iter().flatten().any(|pair| {
                            for card in pair.into_iter().skip(selected) {
                                targets.push(self.bind_target(Target::Card(card)));
                            }
                            let fundable = test(targets);
                            targets.truncate(selected);
                            fundable
                        });
                    }
                }
                _ => {}
            }
        }
        // Build one witness in printed group order. A paid optional target
        // never makes a witness cheaper than a free one of the same kind.
        // Price target-dependent discounts in one traversal of the target
        // rule, so ties in the base fee favor the matching recipient.
        let mut reduced = linear::IdSet::default();
        let mut increased = linear::IdSet::default();
        if completion.item.kind == StackKind::Spell
            && let Some(source) = completion.item.source
        {
            for (rule, set) in [
                (
                    source.card.target_cost_reduction().map(|r| r.rule),
                    &mut reduced,
                ),
                (
                    source.card.target_cost_increase().map(|r| r.rule),
                    &mut increased,
                ),
            ] {
                if let Some(rule) = rule {
                    self.visit_cast_targets(
                        rule,
                        completion.item.controller,
                        source.object,
                        source.card,
                        |target| {
                            set.insert(linear::target(target));
                            false
                        },
                    );
                }
            }
        }
        let mut distinct = linear::IdSet::default();
        for bound in targets.iter() {
            distinct.insert(linear::target(bound.target));
        }
        // A recipient already bound in a different group pays its distinct-
        // target tax only once.
        let mut bound_objects = Self::target_objects(targets);
        let equipment = match completion.item.kind {
            StackKind::ActivatedAbility { .. } => completion
                .item
                .source
                .and_then(|s| self.equipment_activation_controller(s.object)),
            _ => None,
        };
        let equipment_query = equipment.map(|actor| (actor, self.characteristic_query()));
        let mut index = group;
        while let Some(spec) = completion.plan.group(index) {
            let exact = self.exact_x_targets(completion.item, index);
            let minimum = exact.unwrap_or(usize::from(spec.min));
            let maximum = exact.map_or(spec.max, |n| n.min(spec.max));
            let mut selected = linear::IdSet::default();
            for t in targets.iter().filter(|t| t.group == index) {
                selected.insert(linear::target(t.target));
            }
            let mut count = selected.len();
            if count > maximum || minimum > maximum {
                return false;
            }
            if count < maximum && !(index == group && closed) {
                let mut candidates = Vec::new();
                let mut creature =
                    completion.discount_for_creature && !self.targets_creature(targets, None, None);
                let player = completion.item.controller;
                let mut own = completion.discount_for_own_creature
                    && !self.targets_creature(targets, None, Some(player));
                if count < minimum || completion.optional_targets_help || creature || own {
                    let partners = self.target_partners(completion.item, spec, count);
                    self.visit_item_targets(completion.item, spec.rule, |candidate| {
                        let key = linear::target(candidate);
                        if !selected.contains(key)
                            && partners
                                .as_ref()
                                .is_none_or(|compatible| compatible.contains(key))
                        {
                            let fee = match candidate {
                                Target::Card(id)
                                    if !bound_objects
                                        .contains(linear::identity(Some(self.object_ref(id)))) =>
                                {
                                    u128::from(life[id as usize].min(u64::from(u32::MAX))) << 64
                                        | u128::from(mana[id as usize].saturating_add(
                                            subtype_taxes.candidate_fee(self, player, candidate),
                                        ))
                                }
                                _ => 0,
                            };
                            let controller = if creature || own {
                                self.target_creature_controller(candidate)
                            } else {
                                None
                            };
                            let new_target = !distinct.contains(linear::target(candidate));
                            let tied = if rate < 0 {
                                !new_target
                            } else {
                                rate > 0 && new_target
                            };
                            let adjusted = linear::target(candidate);
                            let rank = (fee << 5)
                                | (u128::from(increased.contains(adjusted)) << 4)
                                | (u128::from(!reduced.contains(adjusted)) << 3)
                                | (u128::from(tied) << 2)
                                | (u128::from(own && controller != Some(player)) << 1)
                                | u128::from(creature && controller.is_none());
                            let discount = match (equipment_query.as_ref(), candidate) {
                                (Some((actor, query)), Target::Card(id))
                                    if !bound_objects
                                        .contains(linear::identity(Some(self.object_ref(id)))) =>
                                {
                                    query.equipment_target_reduction_for_controller(*actor, id)
                                }
                                _ => 0,
                            };
                            candidates.push((rank, candidate, controller, discount));
                        }
                        false
                    });
                    // An already bound permanent cannot reduce the price twice.
                    if equipment.is_some() {
                        linear::order(&mut candidates, |e| u128::from(u64::MAX - e.3));
                    }
                    linear::order(&mut candidates, |entry| entry.0);
                }
                for (rank, target, controller, _) in candidates {
                    if count == maximum {
                        break;
                    }
                    if count >= minimum
                        && (rank >> 4 != 0
                            || (!completion.optional_targets_help
                                && !(creature && controller.is_some()
                                    || own && controller == Some(player))))
                    {
                        continue;
                    }
                    // Compatibility may read each member of a constrained
                    // prefix. Never repeat that scan for an unbounded group.
                    if spec.rule.group_constraint().is_some()
                        && (targets.len() > 32
                            || !self.target_group_compatible(spec.rule, index, targets, target))
                    {
                        continue;
                    }
                    if !selected.insert(linear::target(target)) {
                        continue;
                    }
                    distinct.insert(linear::target(target));
                    let mut bound = self.bind_target(target);
                    bound.group = index;
                    if let Some(object) = bound.object {
                        bound_objects.insert(linear::identity(Some(object)));
                    }
                    targets.push(bound);
                    creature &= controller.is_none();
                    own &= controller != Some(player);
                    count += 1;
                }
            }
            if count < minimum {
                return false;
            }
            let Some(next) = index.checked_add(1) else {
                return false;
            };
            index = next;
        }
        test(targets)
    }

    pub(super) fn visit_costed_activation_target_completions(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
        emit: &mut impl FnMut(&[BoundTarget]) -> bool,
    ) -> bool {
        let mut targets = legality_work::rows(&a.item.targets).to_vec();
        if let Some(target) = extra {
            let mut bound = self.bind_target(target);
            bound.group = a.group;
            targets.push(bound);
        }
        let completion = CostedTargetCompletion {
            item: &a.item,
            plan: a.plan,
            optional_targets_help: true,
            discount_for_creature: false,
            discount_for_own_creature: false,
        };
        self.costed_target_completion(&completion, &mut targets, a.group, finished, emit)
    }

    pub(super) fn target_payment_fundable(
        &self,
        a: &Announcement,
        plan: TargetPlan,
        cost: ManaCost,
        offspring: Option<bool>,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        #[cfg(feature = "test-support")]
        TARGET_PAYMENT_PROOFS.set(TARGET_PAYMENT_PROOFS.get().saturating_add(1));
        let mut providers = Vec::new();
        self.visit_opposing_target_life_costs(a.item.controller, |source, amount| {
            providers.push((source, amount));
            false
        });
        legality_work::charge(a.item.targets.len());
        let mut proposal = a.clone();
        proposal.cost = Some(cost);
        if let Some(offspring) = offspring {
            match proposal.item.cast.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .offspring = Some(offspring);
        }
        let Some(source) = proposal.item.source else {
            return false;
        };
        let base = Self::announcement_base_cost(&proposal);
        let harmonizer = proposal.harmonizer.flatten();
        let discount = harmonizer
            .and_then(|reference| self.harmonizer_discount(&proposal.item, reference))
            .unwrap_or(0);
        let reduction = Self::announcement_optional_reduction(&proposal).saturating_add(discount);
        let mut targets = legality_work::rows(&a.item.targets).to_vec();
        if let Some(target) = extra {
            let mut bound = self.bind_target(target);
            bound.group = a.group;
            targets.push(bound);
        }
        let (change_per_target, creature_discount, source_increase) =
            self.target_mana_rates(a.item.controller, |_| true);
        let completion = CostedTargetCompletion {
            item: &a.item,
            plan,
            optional_targets_help: source.card.target_cost_reduction().is_some()
                || change_per_target < 0,
            discount_for_creature: creature_discount > 0,
            discount_for_own_creature: a.own_creature_target_surcharge() > 0,
        };
        proposal.group = u16::MAX;
        let mut fund = |targets: &[BoundTarget]| {
            proposal.item.targets = legality_work::rows(targets).to_vec();
            let Some(total) =
                self.target_proposal_total(&proposal, base, plan, None, true, reduction)
            else {
                return false;
            };
            let mut choice = proposal.clone();
            // Install ordinary costs first so matching life amounts stay separate.
            choice.cast_costs.get_or_insert_with(Default::default);
            if let Some(threshold) = self.target_evidence_threshold(&choice) {
                choice.lock_target_evidence(threshold);
            }
            choice.initialize_cast_costs(convoke::item_cost_potential(self, &choice.item));
            let selected = Self::target_objects(targets);
            choice.add_target_life_costs(providers.iter().filter_map(|&(provider, amount)| {
                selected
                    .contains(linear::identity(Some(provider)))
                    .then_some(amount)
            }));
            self.harmonize_proposal_fundable(&choice, harmonizer, total)
        };
        // When only the number of targets affects the price, every subset of a
        // given size costs the same. Check the cheapest reachable size in one
        // pass, even for "any number" of targets on a large battlefield.
        if change_per_target != 0
            && creature_discount == 0
            && source_increase == 0
            && ability_evaluation::subtype_target_taxes(self, a.item.controller).is_empty()
            && a.own_creature_target_surcharge() == 0
            && providers.is_empty()
            && source.card.additional_target_mana().is_none()
            && !source.card.has_target_cost_modifier()
            && a.additional_cost().is_none()
            && a.group == 0
            && let TargetPlan::Single(spec) = plan
            && spec.rule.group_constraint().is_none()
        {
            let exact = self.exact_x_targets(&a.item, 0);
            let min = exact.unwrap_or(usize::from(spec.min));
            let max = exact.map_or(spec.max, |x| x.min(spec.max));
            if min > max || targets.len() > max {
                return false;
            }
            let preferred = if change_per_target < 0 { max } else { min };
            if !finished && targets.len() < preferred {
                let mut selected = linear::IdSet::default();
                for bound in &targets {
                    selected.insert(linear::target(bound.target));
                }
                self.visit_item_targets(&a.item, spec.rule, |candidate| {
                    if selected.insert(linear::target(candidate)) {
                        targets.push(self.bind_target(candidate));
                    }
                    targets.len() == preferred
                });
            }
            return targets.len() >= min && fund(&targets);
        }
        self.costed_target_completion(&completion, &mut targets, a.group, finished, &mut fund)
    }

    pub(super) fn target_payment_announcement_fundable(
        &self,
        a: &Announcement,
        cost: ManaCost,
    ) -> bool {
        let Some(source) = a.item.source else {
            return false;
        };
        if a.needs_cast_creature_type()
            && let Some((spec, base)) = a.cast_creature_type_target()
            && let required = self
                .exact_x_targets(&a.item, 0)
                .unwrap_or(usize::from(spec.min))
            && required > 0
        {
            let counts = self.cast_creature_type_counts(&a.item, base);
            return counts.into_iter().enumerate().any(|(index, count)| {
                count >= required
                    && self.price_target_payment_routes(
                        &a.with_cast_creature_type(
                            crate::cards::CreatureType::from_name(crate::CREATURE_TYPES[index])
                                .or_rollback("validated taxonomy"),
                        ),
                        cost,
                        source.card,
                    )
            });
        }
        self.price_target_payment_routes(a, cost, source.card)
    }

    fn price_target_payment_routes(&self, a: &Announcement, cost: ManaCost, card: Card) -> bool {
        if a.needs_kicker() {
            let independent = card.independent_kicker_costs().is_some();
            return card.kicker_selections().any(|slots| {
                let mut proposal = a.clone();
                proposal
                    .item
                    .cast
                    .as_mut()
                    .or_rollback("cast record")
                    .choose_kicker(slots, independent);
                proposal.plan = self.target_spec(&proposal.item);
                self.price_target_intent(&proposal, cost)
            });
        }
        self.price_target_intent(a, cost)
    }

    fn price_target_intent(&self, a: &Announcement, cost: ManaCost) -> bool {
        let mut proposed = a.clone();
        if a.needs_bargain() || a.needs_evidence() || a.needs_gift() || a.needs_blight() {
            // An unchosen optional cost never justifies looking ahead to
            // another optional cost. Check the player's choice when supplied.
            let Some(cast) = proposed.item.cast.as_mut() else {
                return false;
            };
            if a.needs_bargain() {
                cast.bargain = Some(false);
            }
            if a.needs_evidence() {
                cast.evidence = Some(false);
            }
            if a.needs_gift() {
                cast.gift = Some(GiftDeclaration::Declined);
            }
            if a.needs_blight() {
                cast.blight = Some(false);
            }
            proposed.plan = self.target_spec(&proposed.item);
        }
        let a = &proposed;
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            return modes.iter().enumerate().any(|(index, _)| {
                if !self.item_mode_eligible(&a.item, index)
                    || !self.teamwork_mode_allowed(&a.item, index)
                    || !self.blight_mode_allowed(&a.item, index)
                {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
                proposal.plan = self.target_spec(&proposal.item);
                Self::with_tiered_mana(cost, &proposal.item)
                    .is_some_and(|total| self.price_target_mode(&proposal, total))
            });
        }
        self.price_target_mode(a, cost)
    }
    fn price_target_mode(&self, a: &Announcement, cost: ManaCost) -> bool {
        let Some(source) = a.item.source else {
            return false;
        };
        if let Some(index) = a.item.mode.map(usize::from)
            && (!self.teamwork_mode_allowed(&a.item, index)
                || !self.blight_mode_allowed(&a.item, index))
        {
            return false;
        }
        let Some(cast) = a.item.cast else {
            return false;
        };
        if cast.method == CastMethod::Normal
            && a.source_mana_alternative().is_none()
            && a.independent_additional_mana().is_none()
            && !cast.flash_surcharge
            && !self.spell_cost_option_available_for_definition(
                a.item.controller,
                source.id,
                a.cost_before_exile_play_surcharge(cost),
                source.card,
            )
        {
            return false;
        }
        if cast.method.is_harmonize() && a.harmonizer.is_none() {
            let mut proposal = a.clone();
            proposal.cost = Some(cost);
            return self.any_harmonizer_fundable(&proposal);
        }
        let mut proposal = a.clone();
        proposal.cost = Some(cost);
        if let Some(result) = proposal.undeclared_forage_fundable(|declared| {
            self.announcement_target_fundable(declared, None, Some(cost), None, None, false)
        }) {
            return result;
        }
        self.announcement_target_fundable(&proposal, None, Some(cost), None, None, false)
    }

    fn completion_qualification(
        &self,
        c: &Completion<'_>,
        rule: TargetRule,
        prefer_matching: bool,
    ) -> Option<bool> {
        let matches =
            |target| self.cast_target_matches(rule, c.actor, c.source, c.definition, target);
        let mut qualifies = legality_work::rows(c.chosen)
            .iter()
            .any(|b| self.same_target_object(*b) && matches(b.target))
            || c.extra.is_some_and(matches);
        let mut group = 0;
        while let Some(spec) = c.plan.group(group) {
            let count = legality_work::rows(c.chosen)
                .iter()
                .filter(|b| b.group == group)
                .count()
                + usize::from(group == c.group && c.extra.is_some());
            if count > spec.max {
                return None;
            }
            let closed = group < c.group || group == c.group && c.finished || count == spec.max;
            if closed {
                if count < usize::from(spec.min) {
                    return None;
                }
            } else {
                let mut available = 0;
                let mut can_qualify = false;
                let mut nonmatching = 0usize;
                let mut taken = linear::IdSet::default();
                for bound in c.chosen.iter().filter(|b| b.group == group) {
                    taken.insert(linear::target(bound.target));
                }
                self.visit_cast_targets(spec.rule, c.actor, c.source, c.definition, |target| {
                    if target == Target::Card(c.source.card)
                        || taken.contains(linear::target(target))
                        || group == c.group && c.extra == Some(target)
                    {
                        return false;
                    }
                    available += 1;
                    let matching = matches(target);
                    can_qualify |= matching;
                    nonmatching += usize::from(!matching);
                    false
                });
                if count + available < usize::from(spec.min) {
                    return None;
                }
                // A discount may choose a qualifying target. An increase is
                // unavoidable only when every legal completion includes one.
                qualifies |= if prefer_matching {
                    count < spec.max && can_qualify
                } else {
                    count + nonmatching < usize::from(spec.min)
                };
            }
            group += 1;
        }
        Some(qualifies)
    }
    fn completion_modifiers(&self, c: &Completion<'_>) -> Option<(bool, bool)> {
        let reduced = match c.definition.target_cost_reduction() {
            Some(r) => self.completion_qualification(c, r.rule, true)?,
            None => false,
        };
        let increased = match c.definition.target_cost_increase() {
            Some(r) => self.completion_qualification(c, r.rule, false)?,
            None => false,
        };
        Some((reduced, increased))
    }
    pub(super) fn with_additional_target_mana(
        mut base: ManaCost,
        definition: Card,
        targets: usize,
    ) -> Option<ManaCost> {
        if let Some(mana) = definition.additional_target_mana() {
            let additional = u32::try_from(targets.saturating_sub(1)).ok()?;
            for (amount, extra) in base.colored.iter_mut().zip(mana.colored) {
                *amount = amount.checked_add(extra.checked_mul(additional)?)?;
            }
            base.generic = base
                .generic
                .checked_add(mana.generic.checked_mul(additional)?)?;
        }
        Some(base)
    }

    /// A proposal before targets are complete uses a legal completion; the
    /// final locked total uses the concrete bound target identities instead.
    pub(super) fn target_proposal_total(
        &self,
        a: &Announcement,
        base: ManaCost,
        plan: TargetPlan,
        extra: Option<Target>,
        finished: bool,
        reduction: u64,
    ) -> Option<ManaCost> {
        self.target_proposal_with_order(a, base, plan, extra, finished, reduction, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn target_proposal_with_order(
        &self,
        a: &Announcement,
        base: ManaCost,
        plan: TargetPlan,
        extra: Option<Target>,
        finished: bool,
        reduction: u64,
        order: Option<&mut Vec<ManaCost>>,
    ) -> Option<ManaCost> {
        let source = a.item.source?;
        let c = Completion {
            actor: a.item.controller,
            source: a.item.target_source(),
            definition: source.card,
            plan,
            chosen: legality_work::rows(&a.item.targets),
            group: a.group,
            extra,
            finished,
        };
        let (reduced, increased) = self.completion_modifiers(&c)?;
        let (per_target_increase, per_target_reduction) =
            self.per_target_adjustments(c.actor, c.chosen, c.extra);
        let surcharge = a.own_creature_target_surcharge();
        let route_increase =
            if surcharge != 0 && !self.targets_creature(c.chosen, c.extra, Some(c.actor)) {
                u64::from(surcharge)
            } else {
                0
            };
        let target_count = c.chosen.len() + usize::from(c.extra.is_some());
        let base = Self::with_additional_target_mana(base, source.card, target_count)?;
        let x = u64::from(a.item.x.unwrap_or(0));
        let extra = (u64::from(a.payment_x_symbols()) * x).checked_add(
            source
                .card
                .target_cost_increase()
                .filter(|_| increased)
                .map_or(0, |r| u64::from(r.generic)),
        )?;
        let discount = source
            .card
            .target_cost_reduction()
            .filter(|_| reduced)
            .map_or(
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                |r| r.discount,
            );
        self.spell_total_with_reductions_and_types(
            a.item.controller,
            source.id,
            base,
            source.card,
            source.card.fixed_mana_value() + u64::from(source.card.x_symbols()) * x,
            extra
                .checked_add(per_target_increase)?
                .checked_add(route_increase)?,
            discount,
            reduction.saturating_add(per_target_reduction),
            spell_costs::SpellCostTraits::from_item(&a.item),
            order,
        )
    }
    fn target_total(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        qualifies: (bool, bool),
        extra_increase: u64,
        extra_reduction: u64,
    ) -> Option<ManaCost> {
        let definition = self.effective_spell_card(id);
        let discount = definition
            .target_cost_reduction()
            .filter(|_| qualifies.0)
            .map_or(
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                |rule| rule.discount,
            );
        self.spell_total_with_reductions(
            actor,
            id,
            base,
            definition,
            definition.fixed_mana_value(),
            definition
                .target_cost_increase()
                .filter(|_| qualifies.1)
                .map_or(0, |r| u64::from(r.generic))
                .checked_add(extra_increase)?,
            discount,
            extra_reduction,
        )
    }
    pub(super) fn target_spell_cost(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        targets: &[BoundTarget],
    ) -> Option<ManaCost> {
        let extra = self
            .state
            .announcing
            .as_ref()
            .filter(|a| {
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .id
                    == id
                    && a.item.controller == actor
            })
            .map_or(0, Self::announcement_optional_reduction);
        self.target_spell_cost_with_extra(actor, id, base, targets, extra)
    }
    pub(super) fn target_spell_cost_with_extra(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        targets: &[BoundTarget],
        extra: u64,
    ) -> Option<ManaCost> {
        let card = self.effective_spell_card(id);
        let reduced = card.target_cost_reduction().is_some_and(|r| {
            targets.iter().any(|b| {
                self.same_target_object(*b)
                    && self.cast_target_matches(r.rule, actor, self.object_ref(id), card, b.target)
            })
        });
        let increased = self.target_spell_increase(actor, id, card, targets);
        let base = Self::with_additional_target_mana(base, card, targets.len())?;
        let (per_target_increase, per_target_reduction) =
            self.per_target_adjustments(actor, targets, None);
        self.target_total(
            actor,
            id,
            base,
            (reduced, increased != 0),
            per_target_increase,
            extra.saturating_add(per_target_reduction),
        )
    }
    pub(super) fn target_spell_increase(
        &self,
        actor: Player,
        id: CardId,
        card: Card,
        targets: &[BoundTarget],
    ) -> u64 {
        card.target_cost_increase()
            .filter(|r| {
                targets.iter().any(|b| {
                    self.same_target_object(*b)
                        && self.cast_target_matches(
                            r.rule,
                            actor,
                            self.object_ref(id),
                            card,
                            b.target,
                        )
                })
            })
            .map_or(0, |r| u64::from(r.generic))
    }
    pub(super) fn initial_target_cost_fundable(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
    ) -> bool {
        let source = self.object_ref(id);
        let card = self.effective_spell_card(id);
        let available = |plan| {
            let c = Completion {
                actor,
                source,
                definition: card,
                plan,
                chosen: &[],
                group: 0,
                extra: None,
                finished: false,
            };
            self.completion_modifiers(&c).is_some_and(|qualifies| {
                self.target_total(actor, id, base, qualifies, 0, 0)
                    .is_some_and(|total| self.spell_can_fund_total(actor, id, total, None))
            })
        };
        match card.effect() {
            Effect::Modal(modes) => modes.iter().enumerate().any(|(index, mode)| {
                self.spell_mode_eligible(actor, source, card, index) && available(mode.targets)
            }),
            Effect::Spell(plan, _) | Effect::Aura(plan) => available(plan),
            _ => available(TargetPlan::NONE),
        }
    }
    pub(super) fn announcement_target_fundable(
        &self,
        a: &Announcement,
        plan: Option<TargetPlan>,
        cost: Option<ManaCost>,
        offspring: Option<bool>,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        if !self.exact_x_targets_fundable(a, extra, finished) {
            return false;
        }
        self.prepare_target_pricing(a, plan, cost, offspring)(extra, finished)
    }

    fn target_pricing(&self, a: &Announcement) -> TargetPricing {
        if let StackKind::ActivatedAbility { ability } = a.item.kind {
            let Some(source) = a.item.source else {
                return TargetPricing::MissingSource;
            };
            if Self::activation_target_sensitive(source.card, ability)
                || self.item_has_equipment_activation_target_discount(&a.item)
                || self.item_has_activation_subtype_target_tax(&a.item)
            {
                return TargetPricing::Activation;
            }
        }
        if a.item.kind != StackKind::Spell || !a.pay_window {
            return TargetPricing::Unchanged;
        }
        let Some(source) = a.item.source else {
            return TargetPricing::MissingSource;
        };
        let target_payment = self.announcement_requires_target_payment(a);
        if target_payment || source.card.has_target_cost_modifier() {
            TargetPricing::Spell { target_payment }
        } else {
            TargetPricing::Unchanged
        }
    }

    /// The visitor checks exact-X target completion separately. Price the
    /// remaining candidates using one lazy route for this unchanged announcement.
    pub(super) fn prepare_target_pricing<'a>(
        &'a self,
        a: &'a Announcement,
        plan: Option<TargetPlan>,
        cost: Option<ManaCost>,
        offspring: Option<bool>,
    ) -> impl Fn(Option<Target>, bool) -> bool + 'a {
        let route = std::cell::LazyCell::new(|| self.target_pricing(a));
        let stack_quote = std::cell::Cell::new(None);
        let share_stack_quote = std::cell::LazyCell::new(move || {
            a.group == 0
                && a.item.targets.is_empty()
                && matches!(
                    plan.unwrap_or(a.plan),
                    TargetPlan::Single(TargetSpec { min: 1, max: 1, rule })
                        if rule.group_constraint().is_none()
                )
                && self.exact_x_targets(&a.item, 0).is_none()
                // Active or printed additional costs may read target mana value.
                && a.additional_cost().is_none()
                && a.item
                    .source
                    .is_some_and(|source| !source.card.has_target_cost_modifier())
        });
        let shared_subtype_quotes = std::cell::OnceCell::new();
        let subtype_quotes = [std::cell::Cell::new(None), std::cell::Cell::new(None)];
        move |extra, finished| {
            let price = |extra, finished| match *route {
                TargetPricing::Unchanged => true,
                TargetPricing::MissingSource => false,
                TargetPricing::Activation => {
                    self.announcement_activation_target_fundable(a, extra, finished)
                }
                TargetPricing::Spell { target_payment } => {
                    let price = |plan| {
                        self.price_target_plan(
                            a,
                            plan,
                            cost,
                            offspring,
                            extra,
                            finished,
                            target_payment,
                        )
                    };
                    if plan.is_none()
                        && a.item.mode.is_none()
                        && let Some(modes) = a.item.modes()
                    {
                        modes.iter().enumerate().any(|(index, mode)| {
                            self.item_mode_eligible(&a.item, index) && price(Some(mode.targets))
                        })
                    } else if target_payment
                        && !finished
                        && matches!(extra, Some(Target::Spell(_) | Target::Stack(_)))
                        && *share_stack_quote
                    {
                        // Either stack representation fills the whole plan. Global
                        // per-target rates count one, and battlefield fees only
                        // apply to card targets. Candidate legality stays per target.
                        let fundable = stack_quote.get().unwrap_or_else(|| price(plan));
                        stack_quote.set(Some(fundable));
                        fundable
                    } else {
                        price(plan)
                    }
                }
            };
            if !finished
                && let Some(target) = extra
                && let Some(taxes) = shared_subtype_quotes.get_or_init(|| {
                    if !*share_stack_quote
                        || a.own_creature_target_surcharge() != 0
                        || (a.item.mode.is_none() && a.item.modes().is_some())
                    {
                        return None;
                    }
                    let taxes = ability_evaluation::subtype_target_taxes(self, a.item.controller);
                    if taxes.rates.len() != 1 {
                        return None;
                    }
                    let independent = match *route {
                        TargetPricing::Spell {
                            target_payment: true,
                        } => {
                            let (_, creature_discount, target_increase) =
                                self.target_mana_rates(a.item.controller, |_| true);
                            creature_discount == 0
                                && target_increase == 0
                                && !self
                                    .visit_opposing_target_life_costs(a.item.controller, |_, _| {
                                        true
                                    })
                        }
                        TargetPricing::Activation => {
                            let StackKind::ActivatedAbility { ability } = a.item.kind else {
                                return None;
                            };
                            a.item.source.is_some_and(|source| {
                                !Self::activation_target_sensitive(source.card, ability)
                                    && !self.item_has_equipment_activation_target_discount(&a.item)
                            })
                        }
                        _ => false,
                    };
                    independent.then_some(taxes)
                })
            {
                let fee = taxes.candidate_fee(self, a.item.controller, target);
                let slot = &subtype_quotes[usize::from(fee != 0)];
                let fundable = slot.get().unwrap_or_else(|| price(extra, finished));
                slot.set(Some(fundable));
                return fundable;
            }
            price(extra, finished)
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "The prepared route is independent of the selected plan, price, and targets"
    )]
    fn price_target_plan(
        &self,
        a: &Announcement,
        plan: Option<TargetPlan>,
        cost: Option<ManaCost>,
        offspring: Option<bool>,
        extra: Option<Target>,
        finished: bool,
        target_payment: bool,
    ) -> bool {
        let plan = plan.unwrap_or_else(|| {
            if a.plan == TargetPlan::NONE {
                self.target_spec(&a.item)
            } else {
                a.plan
            }
        });
        let test = |cost| {
            if target_payment {
                return self.target_payment_fundable(a, plan, cost, offspring, extra, finished);
            }
            let mut base = Self::with_offspring_cost(
                cost,
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card,
                offspring.unwrap_or_else(|| a.item.cast.is_some_and(|c| c.offspring == Some(true))),
            );
            base = Self::with_kicker_cost(
                base,
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card,
                a.item.cast.as_ref(),
            );
            if a.forage
                .as_ref()
                .is_some_and(|f| f.route == Some(ForageRoute::Black))
            {
                base.colored[2] = base.colored[2]
                    .checked_add(1)
                    .capacity("forage alternative mana cost exhausted");
            }
            self.target_proposal_total(
                a,
                a.apply_defiler_reductions(base),
                plan,
                extra,
                finished,
                Self::announcement_optional_reduction(a).saturating_add(
                    a.harmonizer
                        .flatten()
                        .and_then(|r| self.harmonizer_discount(&a.item, r))
                        .unwrap_or(0),
                ),
            )
            .is_some_and(|total| {
                if a.tap_payment().is_some() {
                    return self.waterbend_spell_total_fundable(a, total);
                }
                if a.independent_additional_mana().is_some() {
                    let mut proposal = a.clone();
                    proposal.cast_costs.get_or_insert_with(Default::default);
                    return self.harmonize_proposal_fundable(
                        &proposal,
                        a.harmonizer.flatten(),
                        total,
                    );
                }
                if a.item.cast.is_some_and(|c| c.method.is_harmonize())
                    || a.cost_discount_count().is_some()
                    || a.has_ordered_origin_payment()
                    || a.has_ordered_life_cost()
                {
                    return self.harmonize_proposal_fundable(a, a.harmonizer.flatten(), total);
                }
                self.announcement_spell_total_fundable(
                    a,
                    total,
                    a.forage.as_ref().and_then(|f| f.route),
                )
            })
        };
        if let Some(cost) = cost.or(a.cost) {
            test(cost)
        } else {
            a.cost_options().any(test)
        }
    }
    pub(super) fn provisional_target_cost(&self, a: &Announcement, base: ManaCost) -> ManaCost {
        let c = Completion {
            actor: a.item.controller,
            source: a.item.target_source(),
            definition: a.item.source.or_rollback("cost source").card,
            plan: a.plan,
            chosen: legality_work::rows(&a.item.targets),
            group: a.group,
            extra: None,
            finished: false,
        };
        let qualifies = self
            .completion_modifiers(&c)
            .or_rollback("completable target cost");
        self.target_total(
            a.item.controller,
            a.item
                .source
                .or_rollback("cost announcement has object source")
                .id,
            base,
            qualifies,
            0,
            Self::announcement_optional_reduction(a),
        )
        .or_rollback("validated provisional cost")
    }
}
