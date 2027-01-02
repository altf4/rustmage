//! Target-aware cost proposals. Queries observe current facts; virtual funding
//! never changes which targets qualify. Only the final total enters mutable state.
use super::*;
use ability_world::CharacteristicWorld;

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
    ControllerOrPermanent,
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
    const CONTROLLER: u8 = 1;
    const KINDS: u8 = 2;
    const SUBTYPE: u8 = 4;

    fn bit(self) -> u8 {
        match self.filter {
            BundleFilter::ControllerOrPermanent => Self::CONTROLLER,
            BundleFilter::Kinds(_) => Self::KINDS,
            BundleFilter::CreatureType(_) => Self::SUBTYPE,
        }
    }

    fn matches(self, game: &Game, types: &TargetCostIndex, actor: Player, id: CardId) -> bool {
        match self.filter {
            BundleFilter::ControllerOrPermanent => {
                let object = &game.state.objects[id as usize];
                object.zone == Zone::Battlefield && object.controller != actor
            }
            BundleFilter::Kinds(kinds) => {
                kinds != 0
                    && game.state.objects[id as usize].controller != actor
                    && game.current_kinds(id) & kinds != 0
            }
            BundleFilter::CreatureType(kind) => types.of(game, actor, id).contains_type(kind),
        }
    }
}

/// One index per actor, spell class and immutable world. Equal provider types are collapsed,
/// and each opposing permanent is classified once for all casts/activations.
pub(super) struct TargetCostIndex {
    rates: Vec<(CreatureType, u64)>,
    // Keyed by canonical target within this immutable world. Bound targets
    // from previous worlds also require an exact generation check.
    discounts: linear::IdMap<u64>,
    memberships: std::cell::RefCell<linear::IdMap<Option<subtypes::CreatureTypeSet>>>,
}

impl TargetCostIndex {
    pub(super) fn new(game: &Game, actor: Player, instant_sorcery: bool) -> Self {
        use crate::cards::StaticAbilityFragment::{
            ControlledInstantSorceryReductionPerTargetCreature,
            ControlledSpellsTargetingEnchantedPlayerReduction,
            OpponentSpellsTargetingSourceReduction, OpponentTargetSubtypeBundleTax,
        };
        let mut discounts = linear::IdMap::<u64>::default();
        let mut per_creature = 0u64;
        let mut rates = [None::<(CreatureType, u64)>; CREATURE_TYPES.len()];
        let query = std::cell::LazyCell::new(|| game.characteristic_query());
        for &id in &game.state.static_sources {
            let source = &game.state.objects[id as usize];
            if source.zone != Zone::Battlefield {
                continue;
            }
            for (index, group) in source.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let (target, amount) = match *fragment {
                        OpponentTargetSubtypeBundleTax { subtype, generic }
                            if source.controller != actor && generic != 0 =>
                        {
                            if query.continuous_group_available(game.object_ref(id), index, group) {
                                let rate = rates[subtype.index()].get_or_insert((subtype, 0));
                                rate.1 = rate.1.saturating_add(u64::from(generic));
                            }
                            continue;
                        }
                        ControlledInstantSorceryReductionPerTargetCreature(amount)
                            if instant_sorcery && source.controller == actor =>
                        {
                            if query.continuous_group_available(game.object_ref(id), index, group) {
                                per_creature = per_creature.saturating_add(u64::from(amount));
                            }
                            continue;
                        }
                        OpponentSpellsTargetingSourceReduction(amount)
                            if source.controller != actor =>
                        {
                            (Target::Card(id), amount)
                        }
                        ControlledSpellsTargetingEnchantedPlayerReduction(amount)
                            if source.controller == actor =>
                        {
                            let Some(player) = source.attached_to_player else {
                                continue;
                            };
                            (Target::Player(player), amount)
                        }
                        _ => continue,
                    };
                    if amount != 0
                        && query.continuous_group_available(game.object_ref(id), index, group)
                    {
                        let discount = discounts.entry(linear::target(target));
                        *discount = discount.saturating_add(u64::from(amount));
                    }
                }
            }
        }
        // Multiple providers share one type query and one classification of each
        // permanent. Group completion and the locked price consume the same index.
        if per_creature > 0 {
            for (index, object) in game.state.objects.iter().enumerate() {
                let id = index as CardId;
                if object.zone == Zone::Battlefield
                    && query.kinds(id) & crate::cards::CREATURE_KIND != 0
                {
                    let discount = discounts.entry(linear::target(Target::Card(id)));
                    *discount = discount.saturating_add(per_creature);
                }
            }
        }
        Self {
            rates: rates.into_iter().flatten().collect(),
            discounts,
            memberships: std::cell::RefCell::new(linear::IdMap::default()),
        }
    }

    pub(super) fn has_subtype_taxes(&self) -> bool {
        !self.rates.is_empty()
    }

    fn has_discounts(&self) -> bool {
        !self.discounts.values().is_empty()
    }

    fn is_empty(&self) -> bool {
        !self.has_subtype_taxes() && !self.has_discounts()
    }

    fn discount(&self, target: Target) -> u64 {
        self.discounts
            .get(linear::target(target))
            .copied()
            .unwrap_or_default()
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

    fn subtype_tax(
        &self,
        game: &Game,
        actor: Player,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> u64 {
        if !self.has_subtype_taxes() {
            return 0;
        }
        let mut types = subtypes::CreatureTypeSet::default();
        if let Some(Target::Card(id)) = extra {
            types.union(self.of(game, actor, id));
        }
        for bound in legality_work::rows(targets) {
            if let Target::Card(id) = bound.target
                && game.same_target_object(*bound)
            {
                types.union(self.of(game, actor, id));
            }
        }
        self.fee(types)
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
    prepaid_bundles: u8,
    target_life_slots: Option<usize>,
    discount_for_creature: u64,
    discount_for_own_creature: u32,
}

#[derive(Clone, Copy)]
enum TargetPricing {
    Unchanged,
    MissingSource,
    Activation,
    Spell { target_payment: bool },
}

// Leave room for two u64 discounts, two u32 adjustments, a u64 fee and
// a signed per-target rate. Life fees sort above that entire range.
const NEUTRAL_TARGET_PRICE: u128 = 1 << 66;

// Price each distinct recipient once. These four conditions adjust the cost
// of the whole spell only on their first matching target.
struct RecipientQuote {
    target: Target,
    price: u128,
    once: [i128; 4],
    tie: u128,
    equipment_discount: u64,
}
impl RecipientQuote {
    fn life(&self) -> u128 {
        self.price >> 67
    }

    // For a single group with life reserved separately, minimize mana
    // first, then break ties in favor of preserving life.
    fn mana_rank(&self, paid: [bool; 4]) -> u128 {
        let rank = self.rank(paid);
        let mana = (rank >> 5) & ((1 << 67) - 1);
        (mana << 37) | (self.life() << 5) | self.tie
    }

    fn rank(&self, paid: [bool; 4]) -> u128 {
        let mut price = self.price as i128;
        for (applied, adjustment) in paid.into_iter().zip(self.once) {
            if !applied {
                price += adjustment;
            }
        }
        ((price as u128) << 5) | self.tie
    }
}
const SINGLETON_TARGET_GROUPS: usize = 5;
const SINGLETON_BUNDLE_TYPES: usize = 2;
const SINGLETON_TARGET_STATES: usize = 1 << (SINGLETON_TARGET_GROUPS + SINGLETON_BUNDLE_TYPES);

#[derive(Clone, Copy)]
struct SingletonTargetWitness {
    fee: i128,
    by_group: [Option<Target>; SINGLETON_TARGET_GROUPS],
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
        self.visit_target_mana_rates(actor, true, targets_source, |_, _| {}, None)
    }

    fn visit_target_mana_rates(
        &self,
        actor: Player,
        targets_opponent: bool,
        targets_source: impl Fn(ObjectRef) -> bool,
        charge: impl FnMut(CardId, u64),
        bundle_quotes: Option<&mut Vec<TargetBundle>>,
    ) -> (i64, u64, u64) {
        // Standalone price checks also need one shared entry-mode index
        // across all tax and discount providers in this immutable world.
        ability_evaluation::during_visit(self, || {
            self.target_mana_rates_in_world(
                actor,
                targets_opponent,
                targets_source,
                charge,
                bundle_quotes,
            )
        })
    }

    fn target_mana_rates_in_world(
        &self,
        actor: Player,
        targets_opponent: bool,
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
        let mut controller_tax = 0u64;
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
                        crate::cards::StaticAbilityFragment::OpponentSpellTargetingControllerOrPermanentTax(generic)
                            if object.controller != actor
                                && object.zone == Zone::Battlefield
                                && generic != 0 =>
                        {
                            let query = query.get_or_insert_with(|| self.characteristic_query());
                            if query.continuous_group_available(self.object_ref(id), index, group) {
                                controller_tax = controller_tax.saturating_add(u64::from(generic));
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
                            if let Some(slot) = legality_work::rows(&taxes)
                                .iter().position(|(k, _)| *k == keyword)
                            {
                                let total = &mut taxes[slot].1;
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
        if controller_tax != 0
            && (targets_opponent
                || self.state.objects.iter().enumerate().any(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller != actor
                        && targets_source(self.object_ref(id as CardId))
                }))
        {
            source_increase = source_increase.saturating_add(controller_tax);
        }
        if let Some(quotes) = bundle_quotes {
            if controller_tax != 0 {
                quotes.push(TargetBundle {
                    filter: BundleFilter::ControllerOrPermanent,
                    generic: controller_tax,
                });
            }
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
                for &(keyword, fee) in legality_work::rows(&taxes) {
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
        ability_evaluation::target_cost_index(self, actor).subtype_tax(self, actor, targets, extra)
    }

    #[cfg(feature = "test-support")]
    pub fn per_target_adjustments(
        &self,
        actor: Player,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> (u64, u64) {
        self.spell_target_adjustments(actor, None, targets, extra)
    }

    /// CR 115.9 counts one object or player once across target clauses. The
    /// normal target visitor gives each stack object a single canonical target.
    pub(super) fn spell_target_adjustments(
        &self,
        actor: Player,
        spell: Option<Card>,
        targets: &[BoundTarget],
        extra: Option<Target>,
    ) -> (u64, u64) {
        if targets.is_empty() && extra.is_none() {
            return (0, 0);
        }
        let targeted = Self::target_objects(targets);
        let opponent = Target::Player(actor.other());
        let targets_opponent =
            extra == Some(opponent) || targets.iter().any(|bound| bound.target == opponent);
        let (rate, creature_discount, source_increase) = self.visit_target_mana_rates(
            actor,
            targets_opponent,
            |source| {
                extra == Some(Target::Card(source.card))
                    || targeted.contains(linear::identity(Some(source)))
            },
            |_, _| {},
            None,
        );
        let prices = ability_evaluation::target_cost_index_for_spell(self, actor, spell);
        let source_increase =
            source_increase.saturating_add(prices.subtype_tax(self, actor, targets, extra));
        let mut discount = if creature_discount > 0 && self.targets_creature(targets, extra, None) {
            creature_discount
        } else {
            0
        };
        if rate == 0 && !prices.has_discounts() {
            return (source_increase, discount);
        }
        let mut seen = linear::IdSet::default();
        let mut count = 0u64;
        for bound in legality_work::rows(targets) {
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
                let reduction = prices.discount(bound.target);
                if reduction > 0 && self.same_target_object(*bound) {
                    discount = discount.saturating_add(reduction);
                }
            }
        }
        if let Some(target) = extra
            && !legality_work::rows(targets).iter().any(|bound| {
                bound.target == target
                    && (matches!(target, Target::Stack(_)) || self.same_target_object(*bound))
            })
        {
            count += 1;
            discount = discount.saturating_add(prices.discount(target));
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
            TargetPlan::Random(rule) => rule != TargetRule::None,
            TargetPlan::Groups(groups) => groups.iter().any(|spec| spec.rule != TargetRule::None),
        };
        let can_target = match card.effect() {
            Effect::Spell(plan, _) | Effect::Aura(plan) => has_target(plan),
            Effect::Modal(modes) => modes.iter().any(|mode| has_target(mode.targets)),
            _ => false,
        } || card.kicked_targets().is_some_and(has_target)
            || card.bargain_targets().is_some_and(has_target)
            || card.awaken().is_some()
            || card
                .gift()
                .is_some_and(|gift| has_target(gift.promised_targets))
            || card
                .teamwork()
                .and_then(|teamwork| teamwork.paid_targets)
                .is_some_and(has_target);
        can_target && self.target_cost_rules_apply(actor, Some(card))
    }

    fn target_cost_rules_apply(&self, actor: Player, spell: Option<Card>) -> bool {
        !ability_evaluation::target_cost_index_for_spell(self, actor, spell).is_empty()
            || self.target_mana_rates(actor, |_| true) != (0, 0, 0)
            || self.visit_opposing_target_life_costs(actor, |_, _| true)
    }

    pub(super) fn announcement_requires_target_payment(&self, a: &Announcement) -> bool {
        a.own_creature_target_surcharge() != 0
            // A mutating spell acquires its target from the casting method.
            // Casting the same card normally has no such target.
            || (a.item.kind == StackKind::Spell
                && a.item.cast.is_some_and(|cast| cast.method == CastMethod::Mutate)
                && self.target_cost_rules_apply(a.item.controller, None))
            || a.item.source.is_some_and(|source| {
                self.cast_requires_target_payment(a.item.controller, source.card)
            })
    }

    /// Isolate changes in the set or number of targets available at each X.
    /// Mark intervals that can become cheaper as more recipients are chosen.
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
        let division = a.item.chosen_x_division_amount();
        let threshold_division =
            if let Some(AmountValue::ChosenXWithThresholdMultiplier { minimum, .. }) = division {
                cuts.push(u64::from(minimum));
                true
            } else {
                false
            };
        let card = a.item.source.or_rollback("spell cost source").card;
        let target_factor = program.first().and_then(Instruction::x_target_factor);
        let group = self
            .exact_x_target_group(&a.item)
            .map(|(group, _)| group)
            .or_else(|| (division.is_some() || target_factor.is_some()).then_some(0));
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
        let factor = u64::from(target_factor.unwrap_or(1));
        if allow_count_only
            && factor == 1
            && !threshold_division
            && matches!(plan, TargetPlan::Single(_))
            && spec.rule.group_constraint().is_none()
            && plan.chosen_x_target_ceiling().is_none()
            && plan.chosen_x_exact_mana_value().is_none()
            && card.additional_target_mana().is_none()
            && !card.has_target_cost_modifier()
        {
            return self.single_group_price_cuts(a, rule, cuts);
        }
        // Constrained and independent groups can change at each cardinality.
        let mut count = 0u64;
        self.visit_item_targets(&a.item, rule, |_| {
            count += 1;
            false
        });
        cuts.extend(1..=count.div_ceil(factor) + 1);
        false
    }

    /// In an unconstrained group each unit of X unlocks one more recipient.
    /// The cheapest first k recipients have nondecreasing marginal costs.
    /// Only the end of the saving prefix and the supply of recipients can
    /// change the direction of the search. Keep the first target separate
    /// for one-time reductions such as Killian's. Splitting at every target
    /// would exhaust the price-band budget and silently drop interior X.
    fn single_group_price_cuts(
        &self,
        a: &Announcement,
        rule: TargetRule,
        cuts: &mut Vec<u64>,
    ) -> bool {
        let actor = a.item.controller;
        let prices = self.item_target_prices(&a.item);
        let mut fees = legality_work::table(0u64, self.state.objects.len());
        let mut bundles = Vec::new();
        let (rate, _, _) = self.visit_target_mana_rates(
            actor,
            true,
            |_| true,
            |id, amount| {
                let fee = &mut fees[id as usize];
                *fee = fee.saturating_add(amount);
            },
            Some(&mut bundles),
        );
        let mut life = linear::IdSet::default();
        let mut providers = Vec::new();
        self.visit_opposing_target_life_costs(actor, |source, amount| {
            life.insert(source.card);
            providers.push((source, amount));
            false
        });
        let unit = i128::from(rate) + i128::from(a.payment_x_symbols());
        // Count independently within the three whole-spell tax classes.
        // Each payment route admits exactly the rows whose classes it covers.
        // There are at most eight such routes, independent of board size.
        let mut supply = [[0u64; 2]; 8];
        let mut savings = [[0u64; 2]; 8];
        let mut active = 0;
        self.visit_item_targets(&a.item, rule, |target| {
            let mut mask = 0;
            let mut fee = 0;
            let mut pays_life = false;
            if let Target::Card(id) = target {
                fee = fees[id as usize];
                pays_life = life.contains(id);
                for bundle in &bundles {
                    if bundle.matches(self, &prices, actor, id) {
                        mask |= bundle.bit();
                        // visit_target_mana_rates quotes a kind tax per object
                        // for ranking purposes. It is paid only once per route.
                        if bundle.bit() == TargetBundle::KINDS {
                            fee = fee.saturating_sub(bundle.generic);
                        }
                    }
                }
                if prices.candidate_fee(self, actor, target) != 0 {
                    mask |= TargetBundle::SUBTYPE;
                }
            } else if target == Target::Player(actor.other())
                && bundles.iter().any(|b| b.bit() == TargetBundle::CONTROLLER)
            {
                mask |= TargetBundle::CONTROLLER;
            }
            active |= mask;
            supply[usize::from(mask)][usize::from(pays_life)] += 1;
            if unit + i128::from(fee) < i128::from(prices.discount(target)) {
                savings[usize::from(mask)][usize::from(pays_life)] += 1;
            }
            false
        });
        // A mana source may itself cost life. A nominal life / fee bound
        // can miss the cheapest X when the next recipient would leave no
        // life for the spell's mandatory colors. Funding can change at a
        // mana-value threshold, so probe once per existing payment band.
        let mut limits = Vec::new();
        if savings.iter().any(|row| row[1] != 0) {
            let (minimum, end) = (cuts[0], cuts[1]);
            cuts.retain(|&x| (minimum..=end).contains(&x));
            linear::order(cuts, |&x| u128::from(x));
            cuts.dedup();
            for band in linear::price_bands(cuts.windows(2)) {
                let x = band[0] as u32;
                let mut candidate = a.clone();
                candidate.item.x = Some(x);
                candidate.plan = self.chosen_x_target_plan(&candidate, x);
                for cost in candidate
                    .cost_options()
                    .filter(|cost| a.cost.is_none_or(|locked| locked == *cost))
                {
                    let mut proposal = candidate.clone();
                    proposal.cost = Some(cost);
                    let mut price =
                        self.target_price_probe(proposal, candidate.plan, &providers, 0);
                    if let Some(limit) =
                        Self::affordable_life_slots(&providers, providers.len(), |life| {
                            price(&[], true, Some(life))
                        })
                    {
                        limits.push((band[0], band[1], limit as u64));
                    }
                }
            }
        }
        cuts.push(1);
        let mut decreasing = false;
        for route in 0..=active {
            if route & !active != 0 {
                continue;
            }
            let count = |rows: &[[u64; 2]; 8]| {
                let mut sums = [0; 2];
                for (mask, row) in rows.iter().enumerate() {
                    if mask & !usize::from(route) == 0 {
                        sums[0] += row[0];
                        sums[1] += row[1];
                    }
                }
                sums
            };
            let [free, taxed] = count(&supply);
            let [cheap, taxed_cheap] = count(&savings);
            decreasing |= cheap + taxed_cheap != 0;
            // Include the endpoints of both the untaxed and full supplies.
            // The turning point itself belongs to the preceding band.
            for n in [free, free + taxed, cheap, cheap + taxed_cheap] {
                cuts.push(n + 1);
            }
            for &(start, end, limit) in &limits {
                for n in [free + taxed.min(limit), cheap + taxed_cheap.min(limit)] {
                    if (start..end).contains(&n) {
                        cuts.push(n + 1);
                    }
                }
            }
        }
        decreasing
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

    pub(super) fn target_objects(targets: &[BoundTarget]) -> linear::IdSet {
        let mut selected = linear::IdSet::default();
        for bound in legality_work::rows(targets) {
            if let (Target::Card(id), Some(object)) = (bound.target, bound.object)
                && object.card == id
            {
                selected.insert(linear::identity(Some(object)));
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
        types: &TargetCostIndex,
        bundles: &[TargetBundle],
    ) -> bool {
        assert!(bundles.len() <= SINGLETON_BUNDLE_TYPES);
        let full = (1usize << groups.len()) - 1;
        let bundle_bit = |index: usize| 1usize << (groups.len() + index);
        let mut covered = 0usize;
        let mut already_bound = linear::IdSet::default();
        let bundle_bits = |target| {
            bundles.iter().enumerate().fold(0, |bits, (index, bundle)| {
                let taxed = match target {
                    Target::Card(id) => bundle.matches(self, types, item.controller, id),
                    Target::Player(player) => {
                        player != item.controller
                            && matches!(bundle.filter, BundleFilter::ControllerOrPermanent)
                    }
                    _ => false,
                };
                if taxed {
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
            if usize::from(bound.group) >= groups.len() || !self.same_target_object(*bound) {
                return false;
            }
            covered |= 1 << bound.group;
            already_bound.insert(linear::target(bound.target));
            covered |= bundle_bits(bound.target);
        }

        let mut membership = legality_work::table(0usize, self.state.objects.len());
        let mut player_groups = [0usize; 2];
        for (group, spec) in groups.iter().enumerate() {
            let bit = 1 << group;
            if covered & bit == 0 {
                self.visit_item_targets(item, spec.rule, |target| {
                    match target {
                        Target::Card(id) => membership[id as usize] |= bit,
                        Target::Player(p) => player_groups[p.index()] |= bit,
                        _ => unreachable!("battlefield or player target"),
                    }
                    false
                });
            }
        }

        // One representative can satisfy every eligible clause. A discount,
        // however, rewards distinct choices. At most one new object per
        // uncovered clause can ever contribute, even on a wide board.
        let mut representatives: [Vec<(i128, Target)>; SINGLETON_TARGET_STATES] =
            std::array::from_fn(|_| Vec::new());
        // Player slots compete with permanent slots in "any target" groups.
        // Keeping them in the same table lets a later player-only clause
        // claim its discount without spending it on the first group.
        let objects = legality_work::rows(&membership)
            .iter()
            .enumerate()
            .map(|(index, &roles)| (Target::Card(index as CardId), roles));
        let players =
            [Player::P0, Player::P1].map(|p| (Target::Player(p), player_groups[p.index()]));
        for (target, roles) in objects.chain(players) {
            if roles == 0 {
                continue;
            }
            let taxes = bundle_bits(target);
            let base = match target {
                Target::Card(id) => mana[id as usize],
                _ => 0,
            };
            let signature = roles | taxes;
            let fee = if already_bound.contains(linear::target(target)) {
                0
            } else {
                i128::from(base - added_fee(taxes, true)) - i128::from(types.discount(target))
            };
            let row = &mut representatives[signature];
            let limit = if types.has_discounts() {
                roles.count_ones() as usize
            } else {
                1
            };
            let index = row.partition_point(|&(price, _)| price <= fee);
            if index < limit {
                row.insert(index, (fee, target));
                row.truncate(limit);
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
        for (signature, row) in representatives.iter().take(state_count).enumerate() {
            legality_work::product(SINGLETON_TARGET_STATES + state_count, row.len());
            for &(price, target) in row {
                let earlier = witnesses;
                for (state, witness) in earlier.iter().take(state_count).enumerate() {
                    let Some(witness) = *witness else {
                        continue;
                    };
                    let fresh = signature & full & !state;
                    let extra_tax = added_fee(signature & !state & !full, false);
                    let fee = witness.fee + price + i128::from(extra_tax);
                    // A spell may leave some eligible clauses for other
                    // discounted objects. Charge this object once for any
                    // nonempty subset of the remaining clauses (at most five).
                    let mut assigned = fresh;
                    while assigned != 0 {
                        legality_work::charge(1);
                        let next = &mut witnesses[state | assigned | (signature & !full)];
                        if next.is_none_or(|old| old.fee > fee) {
                            let mut choice = witness;
                            choice.fee = fee;
                            for (group, binding) in choice.by_group.iter_mut().enumerate() {
                                if assigned & (1 << group) != 0 {
                                    *binding = Some(target);
                                }
                            }
                            *next = Some(choice);
                        }
                        if !types.has_discounts() {
                            break;
                        }
                        assigned = (assigned - 1) & fresh;
                    }
                }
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
        for (group, target) in best.by_group.into_iter().enumerate() {
            if let Some(target) = target {
                let mut bound = self.bind_target(target);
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
        types: &TargetCostIndex,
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
        let mut pairs = [None::<(i128, [CardId; 2])>; 3];
        let mut offer =
            |(first_fee, first): (i128, CardId), (second_fee, second): (i128, CardId), tax: u64| {
                let fee_count = usize::from(life[first as usize] != 0)
                    + usize::from(life[second as usize] != 0);
                let price = first_fee + second_fee + i128::from(tax);
                let next = (price, [first, second]);
                let pair = &mut pairs[fee_count];
                if first != second && pair.is_none_or(|current| next < current) {
                    *pair = Some(next);
                }
            };
        // For each type, keep two distinct objects in each class of bundle and
        // uniform life fee. Each fixed class combination needs one comparison.
        let mut by_kind = [[[None::<(i128, CardId)>; 2]; 4]; u16::BITS as usize];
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
            let quoted = (i128::from(fee) - i128::from(types.discount(target)), card);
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
        test: &mut dyn FnMut(&[BoundTarget]) -> bool,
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
                true,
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
        let subtype_taxes = self.item_target_prices(completion.item);
        if subtype_taxes.has_subtype_taxes() {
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
            && completion.discount_for_creature == 0
            && completion.discount_for_own_creature == 0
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
                                    TargetRule::Object(ObjectTarget {
                                        zone: TargetZone::Battlefield,
                                        ..
                                    }) | TargetRule::Any
                                        | TargetRule::Player { .. }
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
        let mut surcharge = 0;
        let mut reduction = 0;
        let mut extra_mana = None;
        if completion.item.kind == StackKind::Spell
            && let Some(source) = completion.item.source
        {
            reduction = source
                .card
                .target_cost_reduction()
                .map_or(0, |r| r.discount.generic);
            surcharge = source.card.target_cost_increase().map_or(0, |r| r.generic);
            if matches!(completion.plan, TargetPlan::Single(_)) {
                extra_mana = source.card.additional_target_mana();
            }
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
        let exact_discounts =
            completion.item.kind == StackKind::Spell && subtype_taxes.has_discounts();
        let controller_tax = bundles
            .iter()
            .find(|bundle| matches!(bundle.filter, BundleFilter::ControllerOrPermanent))
            .map_or(0, |bundle| bundle.generic);
        let protected = |target| match target {
            Target::Player(p) => p != completion.item.controller,
            Target::Card(id) => {
                self.on_battlefield(id)
                    && self.state.objects[id as usize].controller != completion.item.controller
            }
            _ => false,
        };
        let mut distinct = linear::IdSet::default();
        // A Siege charges once over the full target list. Carry that fact
        // forward when adding new target groups instead of rereading them.
        let mut controller_unpaid =
            controller_tax != 0 && completion.prepaid_bundles & TargetBundle::CONTROLLER == 0;
        let mut life_slots = completion.target_life_slots;
        if completion.prepaid_bundles & TargetBundle::KINDS != 0 {
            // These taxes apply to the whole spell. On a path that already
            // pays them they are not a per-recipient mana fee.
            for bundle in bundles.iter().filter(|b| b.bit() == TargetBundle::KINDS) {
                for (index, fee) in mana.iter_mut().enumerate() {
                    if *fee != 0
                        && bundle.matches(
                            self,
                            &subtype_taxes,
                            completion.item.controller,
                            index as CardId,
                        )
                    {
                        *fee = fee.saturating_sub(bundle.generic);
                    }
                }
            }
        }
        for bound in legality_work::rows(targets) {
            distinct.insert(linear::target(bound.target));
            controller_unpaid = controller_unpaid && !protected(bound.target);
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

            let reduced_already = reduction != 0
                && legality_work::rows(targets)
                    .iter()
                    .any(|t| reduced.contains(linear::target(t.target)));
            let increased_already = surcharge != 0
                && legality_work::rows(targets)
                    .iter()
                    .any(|t| increased.contains(linear::target(t.target)));
            if count > maximum || minimum > maximum {
                return false;
            }
            if count < maximum && !(index == group && closed) {
                let mut candidates = Vec::new();
                let creature = completion.discount_for_creature != 0
                    && !self.targets_creature(targets, None, None);
                let player = completion.item.controller;
                let own = completion.discount_for_own_creature != 0
                    && !self.targets_creature(targets, None, Some(player));
                let mut paid = [increased_already, reduced_already, !creature, !own];
                if count < minimum
                    || completion.optional_targets_help
                    || creature
                    || own
                    || exact_discounts
                {
                    let partners = self.target_partners(completion.item, spec, count);
                    self.visit_item_targets(completion.item, spec.rule, |candidate| {
                        let key = linear::target(candidate);
                        if !selected.contains(key)
                            && partners
                                .as_ref()
                                .is_none_or(|compatible| compatible.contains(key))
                        {
                            let (life_fee, mana_fee) = match candidate {
                                Target::Card(id)
                                    if !bound_objects
                                        .contains(linear::identity(Some(self.object_ref(id)))) =>
                                {
                                    (
                                        life[id as usize].min(u64::from(u32::MAX)),
                                        mana[id as usize].saturating_add(
                                            if completion.prepaid_bundles & TargetBundle::SUBTYPE
                                                != 0
                                            {
                                                0
                                            } else {
                                                subtype_taxes.candidate_fee(self, player, candidate)
                                            },
                                        ),
                                    )
                                }
                                _ => (0, 0),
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
                            // Keep life fees first. Bias signed generic prices
                            // into an unsigned field so a savings of two ranks
                            // ahead of one, and both beat an ordinary free target.
                            let once = [
                                i128::from(increased.contains(key)) * i128::from(surcharge),
                                -i128::from(reduced.contains(key)) * i128::from(reduction),
                                -i128::from(controller.is_some())
                                    * i128::from(completion.discount_for_creature),
                                -i128::from(controller == Some(player))
                                    * i128::from(completion.discount_for_own_creature),
                            ];
                            let additional_tax = if controller_unpaid && protected(candidate) {
                                controller_tax
                            } else {
                                0
                            };
                            let net = i128::from(mana_fee.saturating_add(additional_tax))
                                + if (exact_discounts || life_slots.is_some()) && new_target {
                                    i128::from(rate) - i128::from(subtype_taxes.discount(candidate))
                                } else {
                                    0
                                };
                            let price = (u128::from(life_fee) << 67)
                                | (NEUTRAL_TARGET_PRICE as i128 + net) as u128;
                            let tie = (u128::from(once[0] != 0) << 4)
                                | (u128::from(!reduced.contains(key)) << 3)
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
                            candidates.push(RecipientQuote {
                                target: candidate,
                                price,
                                once,
                                tie,
                                equipment_discount: discount,
                            });
                        }
                        false
                    });
                    // An already bound permanent cannot reduce the price twice.
                    if equipment.is_some() {
                        linear::order(&mut candidates, |e| {
                            u128::from(u64::MAX - e.equipment_discount)
                        });
                    }
                }
                // A life fee is independent of mana. Test the cheapest recipient
                // in each class rather than assuming a zero-life payment wins.
                if count == 0
                    && minimum == 1
                    && maximum == 1
                    && matches!(completion.plan, TargetPlan::Single(_))
                    && !compound_life_fee
                    && legality_work::rows(&life).iter().any(|&cost| cost != 0)
                {
                    for pays_life in [false, true] {
                        let cheapest = legality_work::rows(&candidates)
                            .iter()
                            .filter(|quote| (quote.price >> 67 != 0) == pays_life)
                            .min_by_key(|quote| quote.rank(paid));
                        if let Some(quote) = cheapest {
                            targets.push(self.bind_target(quote.target));
                            if test(targets) {
                                return true;
                            }
                            targets.pop();
                        }
                    }
                    return false;
                }
                // Reorder only after consuming a one-time condition. The number
                // of passes is bounded by the four conditions, not target count.
                for _ in 0..=paid.len() {
                    if candidates.is_empty() || count == maximum {
                        break;
                    }
                    linear::order(&mut candidates, |entry| {
                        if life_slots.is_some() {
                            entry.mana_rank(paid)
                        } else {
                            entry.rank(paid)
                        }
                    });
                    let mut restart = None;
                    for (slot, quote) in candidates.iter().enumerate() {
                        if count == maximum {
                            break;
                        }
                        let target = quote.target;
                        let price = if let Some(slots) = life_slots {
                            if quote.life() != 0 && slots == 0 {
                                continue;
                            }
                            quote.mana_rank(paid) >> 37
                        } else {
                            quote.rank(paid) >> 5
                        };
                        if count >= minimum
                            && (price > NEUTRAL_TARGET_PRICE
                                || (price == NEUTRAL_TARGET_PRICE
                                    && !completion.optional_targets_help))
                        {
                            break;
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
                        // The first target carries no surcharge. Beyond that, stop
                        // once another target cannot even reduce the generic cost.
                        // A full-price check below accounts for all colored mana.
                        if let Some(extra) = extra_mana
                            && count > 0
                            && count >= minimum
                            && price as i128
                                + i128::from(extra.generic)
                                + if exact_discounts || life_slots.is_some() {
                                    0
                                } else {
                                    i128::from(rate)
                                }
                                >= NEUTRAL_TARGET_PRICE as i128
                        {
                            break;
                        }
                        if quote.life() > 0
                            && let Some(slots) = &mut life_slots
                        {
                            *slots -= 1;
                        }
                        distinct.insert(linear::target(target));
                        controller_unpaid = controller_unpaid && !protected(target);
                        let mut bound = self.bind_target(target);
                        bound.group = index;
                        if let Some(object) = bound.object {
                            bound_objects.insert(linear::identity(Some(object)));
                        }
                        targets.push(bound);
                        count += 1;
                        let previous = paid;
                        for (applied, change) in paid.iter_mut().zip(quote.once) {
                            *applied |= change != 0;
                        }
                        if previous != paid {
                            restart = Some(slot + 1);
                            break;
                        }
                    }
                    let Some(consumed) = restart else { break };
                    candidates.drain(..consumed);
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
            prepaid_bundles: 0,
            target_life_slots: None,
            discount_for_creature: 0,
            discount_for_own_creature: 0,
        };
        self.costed_target_completion(&completion, &mut targets, a.group, finished, emit)
    }

    /// Reserve declared life fees and mandatory mana before ranking new recipients.
    /// Count probes are valid when all new recipients charge the same life fee.
    fn affordable_life_slots(
        providers: &[(ObjectRef, u32)],
        max: usize,
        mut payable: impl FnMut(u128) -> bool,
    ) -> Option<usize> {
        let Some((_, fee)) = providers.first() else {
            return Some(0);
        };
        if !providers.iter().all(|(_, amount)| amount == fee) {
            return None;
        }
        let (mut low, mut high) = (0, max.min(providers.len()));
        // Wide ordinary batches often fit in full. Prove that endpoint in
        // one call before looking for a smaller available count.
        if high == 0 || payable(high as u128 * u128::from(*fee)) {
            return Some(high);
        }
        high -= 1;
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if payable(mid as u128 * u128::from(*fee)) {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        Some(low)
    }

    fn target_price_probe<'a>(
        &'a self,
        mut proposal: Announcement,
        plan: TargetPlan,
        providers: &'a [(ObjectRef, u32)],
        prefix: usize,
    ) -> impl FnMut(&[BoundTarget], bool, Option<u128>) -> bool + 'a {
        let base = Self::announcement_base_cost(&proposal);
        let harmonizer = proposal.harmonizer.flatten();
        let discount = harmonizer
            .and_then(|reference| self.harmonizer_discount(&proposal.item, reference))
            .unwrap_or(0);
        let reduction = Self::announcement_optional_reduction(&proposal).saturating_add(discount);
        proposal.group = u16::MAX;
        // A search probe reserves every declared fee and a life amount
        // for new recipients. Only actual bindings may certify a cast.
        move |targets: &[BoundTarget], colors_only: bool, extra_life: Option<u128>| {
            proposal.item.targets = legality_work::rows(targets).to_vec();
            let Some(mut total) =
                self.target_proposal_total(&proposal, base, plan, None, true, reduction)
            else {
                return false;
            };
            if colors_only {
                total.generic = 0;
            }
            let mut choice = proposal.clone();
            // Install ordinary costs first so matching life amounts stay separate.
            choice.cast_costs.get_or_insert_with(Default::default);
            if let Some(threshold) = self.target_evidence_threshold(&choice) {
                choice.lock_target_evidence(threshold);
            }
            choice.initialize_cast_costs(convoke::item_cost_potential(self, &choice.item));
            let selected = Self::target_objects(if extra_life.is_some() {
                &targets[..prefix]
            } else {
                targets
            });
            let mut remaining = extra_life.unwrap_or(0);
            choice.add_target_life_costs(providers.iter().filter_map(|&(provider, amount)| {
                if selected.contains(linear::identity(Some(provider))) {
                    return Some(amount);
                }
                if remaining == 0 {
                    return None;
                }
                let reserved = remaining.min(u128::from(amount));
                remaining -= reserved;
                Some(reserved as u32)
            }));
            remaining == 0 && self.harmonize_proposal_fundable(&choice, harmonizer, total)
        }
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
        let mut targets = legality_work::rows(&a.item.targets).to_vec();
        if let Some(target) = extra {
            let mut bound = self.bind_target(target);
            bound.group = a.group;
            targets.push(bound);
        }
        let mut bundles = Vec::new();
        let (change_per_target, creature_discount, source_increase) = self.visit_target_mana_rates(
            a.item.controller,
            true,
            |_| true,
            |_, _| {},
            Some(&mut bundles),
        );
        let mut completion = CostedTargetCompletion {
            item: &a.item,
            plan,
            prepaid_bundles: 0,
            target_life_slots: None,
            optional_targets_help: source.card.target_cost_reduction().is_some()
                || change_per_target < 0,
            discount_for_creature: creature_discount,
            discount_for_own_creature: a.own_creature_target_surcharge(),
        };
        let prefix = targets.len();
        let mut price = self.target_price_probe(proposal, plan, &providers, prefix);
        let optional = a.group == 0
            && matches!(plan, TargetPlan::Single(spec)
                if spec.min == 0 && spec.rule.group_constraint().is_none())
            && self.exact_x_targets(&a.item, 0).is_none();
        let surcharge = source.card.additional_target_mana().filter(|_| optional);
        let exact = self.exact_x_targets(&a.item, 0);
        let exact_group = a.group == 0
            && matches!(plan, TargetPlan::Single(spec) if spec.rule.group_constraint().is_none())
            && exact.is_some();
        // An optional target can introduce colored costs even if every target
        // is discounted. Always honor an already-payable declared prefix.
        if optional && (surcharge.is_some() || !providers.is_empty()) {
            if price(&targets, false, None) {
                return true;
            }
            if finished {
                return false;
            }
        }
        if surcharge.is_some() || (optional || exact_group) && !providers.is_empty() {
            let max = exact.map_or(providers.len(), |n| n.saturating_sub(prefix));
            completion.target_life_slots = Self::affordable_life_slots(&providers, max, |life| {
                price(&targets, true, Some(life))
            });
        }
        let mut fund = |bindings: &[BoundTarget], extra_life: Option<u128>| {
            if price(bindings, false, extra_life) {
                return true;
            }
            if bindings.len() <= prefix + 1 || !surcharge.is_some_and(|c| c.colored != [0; 6]) {
                return false;
            }
            // The first target alone never adds colored symbols.
            if prefix == 0 && price(&bindings[..1], false, extra_life) {
                return true;
            }
            // The ranked optional suffix only saves generic mana. Added color
            // requirements are monotone. Locate their last affordable prefix
            // with at most one probe per count bit, then verify the actual
            // total. Never run a funding proof for every possible prefix.
            let mut low = prefix;
            let mut high = bindings.len();
            for _ in 0..usize::BITS {
                if high - low <= 1 {
                    break;
                }
                let middle = low + (high - low) / 2;
                if price(&bindings[..middle], true, extra_life) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            low > prefix && price(&bindings[..low], false, extra_life)
        };
        // When only the number of targets affects the price, every subset of a
        // given size costs the same. Check the cheapest reachable size in one
        // pass, even for "any number" of targets on a large battlefield.
        if change_per_target != 0
            && creature_discount == 0
            && source_increase == 0
            && self.item_target_prices(&a.item).is_empty()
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
            return targets.len() >= min && fund(&targets, None);
        }
        // A shared increase applies once even when several discounts are
        // needed. Try the fixed classes of shared taxes, never subsets of
        // recipients. Verify every proposed witness with the full bill.
        let mut available = bundles.iter().fold(0, |mask, bundle| mask | bundle.bit());
        if (optional || exact_group) && self.item_target_prices(&a.item).has_subtype_taxes() {
            available |= TargetBundle::SUBTYPE;
        } else if !optional && !exact_group {
            available &= TargetBundle::CONTROLLER;
        }
        let initial = completion.target_life_slots;
        let mut prepaid = 0;
        loop {
            completion.prepaid_bundles = prepaid;
            let mut check = |slots, test: &mut dyn FnMut(&[BoundTarget]) -> bool| {
                targets.truncate(prefix);
                completion.target_life_slots = slots;
                self.costed_target_completion(&completion, &mut targets, a.group, finished, test)
            };
            if check(initial, &mut |bindings| fund(bindings, None)) {
                return true;
            }
            if finished && plan.group(a.group.saturating_add(1)).is_none() {
                return false;
            }
            if let Some(limit) = initial.filter(|&n| n > 0) {
                // Reserving only the colored symbols gives an upper bound on
                // life for new targets. Also try the least life at the required
                // count, preserving the declared prefix and all its fees.
                if check(optional.then_some(0), &mut |bindings| fund(bindings, None)) {
                    return true;
                }
                if limit > 1
                    && Self::mixed_target_quota(
                        limit,
                        providers[0].1,
                        |quota, test| check(Some(quota), test),
                        &mut fund,
                    )
                {
                    return true;
                }
            }
            prepaid = prepaid.wrapping_sub(1) & available;
            if prepaid == 0 {
                return false;
            }
        }
    }

    /// On one tax route, each additional life fee can replace a progressively
    /// cheaper mana target. The unit allocator consumes the cheapest available
    /// mana first, so the life saved by each such swap is nonincreasing.
    /// Locate the minimum in a bounded number of count and life bits. Testing
    /// mana alone would miss a swap that removes an expensive mana activation.
    fn mixed_target_quota(
        limit: usize,
        fee: u32,
        mut check: impl FnMut(usize, &mut dyn FnMut(&[BoundTarget]) -> bool) -> bool,
        mut fund: impl FnMut(&[BoundTarget], Option<u128>) -> bool,
    ) -> bool {
        // The general ordered-cost planner already bounds unusual costs
        // to a fixed set of rows. Check that small domain directly, including
        // mana bundles with indivisible life costs. Independent life fees can
        // exceed that domain, so retain the count search for large batches.
        if limit <= funding::cast_cost_planning::MAX_COST_CLAUSES {
            return (1..limit)
                .rev()
                .any(|quota| check(quota, &mut |bindings| fund(bindings, None)));
        }
        let fee = u128::from(fee);
        let (mut low, mut high) = (1, limit - 1);
        while low <= high {
            let mid = low + (high - low) / 2;
            let mut spare = None;
            if check(mid, &mut |bindings| {
                if fund(bindings, None) {
                    return true;
                }
                if high - low < 2 || !fund(bindings, Some(0)) {
                    return false;
                }
                // Measure the life remaining after paying for mana and all
                // already-declared fees. Keep the partial last fee to avoid
                // rounding away a one-life difference between slopes.
                let (mut left, mut right) = (0, mid as u128 * fee);
                while right - left > 1 {
                    let amount = left + (right - left) / 2;
                    if fund(bindings, Some(amount)) {
                        left = amount;
                    } else {
                        right = amount;
                    }
                }
                spare = Some(left);
                false
            }) {
                return true;
            }
            let Some(spare) = spare else {
                // Even with the new fees omitted the mana is short, or
                // there is just one other quota left to test.
                low = mid + 1;
                continue;
            };
            let mut saves_fee = false;
            if check(mid + 1, &mut |bindings| {
                if fund(bindings, None) {
                    return true;
                }
                saves_fee = fund(bindings, Some(spare + fee));
                false
            }) {
                return true;
            }
            if saves_fee {
                low = mid + 2;
            } else {
                high = mid - 1;
            }
        }
        false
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
            self.spell_target_adjustments(c.actor, Some(c.definition), c.chosen, c.extra);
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
            self.spell_target_adjustments(actor, Some(card), targets, None);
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

    fn item_target_prices(&self, item: &SpellView) -> std::rc::Rc<TargetCostIndex> {
        let spell = item
            .source
            .filter(|_| item.kind == StackKind::Spell)
            .map(|s| s.card);
        ability_evaluation::target_cost_index_for_spell(self, item.controller, spell)
    }

    fn interchangeable_target_prices(
        &self,
        a: &Announcement,
        plan: TargetPlan,
        route: TargetPricing,
        singleton: bool,
    ) -> Option<(std::rc::Rc<TargetCostIndex>, linear::IdMap<u128>)> {
        if a.own_creature_target_surcharge() != 0
            || (a.item.mode.is_none() && a.item.modes().is_some())
        {
            return None;
        }
        let taxes = self.item_target_prices(&a.item);
        let per_extra = matches!(plan, TargetPlan::Single(_))
            && a.item
                .source
                .is_some_and(|s| s.card.additional_target_mana().is_some());
        if taxes.rates.len() > 1 || taxes.is_empty() && !per_extra {
            return None;
        }
        // With a common unconstrained rule, exchanging two recipients
        // of equal price preserves every remaining group and its count.
        // A target used in another group cannot give a second discount.
        // Low flags describe one-time price conditions. Keep the distinct
        // recipient's life and mana costs in separate fixed-width fields.
        let mut classes = linear::IdMap::<u128>::default();
        if !singleton {
            let first = plan.group(0)?;
            if a.item.kind != StackKind::Spell
                || a.additional_cost().is_some()
                || first.rule.group_constraint().is_some()
                || !per_extra && !taxes.has_discounts()
                || taxes.has_subtype_taxes() && !matches!(plan, TargetPlan::Single(_))
                || matches!(plan, TargetPlan::Groups(groups) if groups.len() > SINGLETON_TARGET_GROUPS
                                || groups.iter().any(|group| group.rule != first.rule))
            {
                return None;
            }
            for bound in legality_work::rows(&a.item.targets) {
                *classes.entry(linear::target(bound.target)) |= 1;
            }
        }
        let independent = match route {
            TargetPricing::Spell {
                target_payment: true,
            } => {
                let actor = a.item.controller;
                let mut bundles = Vec::new();
                let (_, creature_discount, _) = self.visit_target_mana_rates(
                    actor,
                    true,
                    |_| true,
                    |id, amount| {
                        if amount != 0 {
                            let class = classes.entry(linear::target(Target::Card(id)));
                            *class = class.saturating_add(u128::from(amount) << 64);
                        }
                    },
                    Some(&mut bundles),
                );
                if bundles.len() > SINGLETON_BUNDLE_TYPES {
                    return None;
                }
                for (slot, bundle) in bundles.into_iter().enumerate() {
                    let bit = 16u128 << slot;
                    if matches!(bundle.filter, BundleFilter::ControllerOrPermanent) {
                        *classes.entry(linear::target(Target::Player(actor.other()))) |= bit;
                    }
                    for (index, object) in self.state.objects.iter().enumerate() {
                        let id = index as CardId;
                        if object.zone == Zone::Battlefield
                            && bundle.matches(self, &taxes, actor, id)
                        {
                            *classes.entry(linear::target(Target::Card(id))) |= bit;
                        }
                    }
                }
                if self.visit_opposing_target_life_costs(actor, |provider, fee| {
                    let class = classes.entry(linear::target(Target::Card(provider.card)));
                    // Multiple independent payments can have different replacement choices.
                    if *class & (u128::from(u32::MAX) << 8) != 0 {
                        return true;
                    }
                    *class |= u128::from(fee) << 8;
                    false
                }) {
                    return None;
                }
                // A spell's own modifier and a creature-wide reduction
                // each distinguish recipients with the same exact fee.
                // Index matching recipients once for the immutable menu.
                let source = a.item.source?;
                for (rule, bit) in [
                    (source.card.target_cost_reduction().map(|r| r.rule), 2),
                    (source.card.target_cost_increase().map(|r| r.rule), 4),
                ] {
                    if let Some(rule) = rule {
                        self.visit_cast_targets(
                            rule,
                            a.item.controller,
                            source.object,
                            source.card,
                            |target| {
                                *classes.entry(linear::target(target)) |= bit;
                                false
                            },
                        );
                    }
                }
                if creature_discount > 0 {
                    let query = self.characteristic_query();
                    for (index, object) in self.state.objects.iter().enumerate() {
                        if object.zone == Zone::Battlefield && query.kinds(index as CardId) & 1 != 0
                        {
                            *classes.entry(linear::target(Target::Card(index as CardId))) |= 8;
                        }
                    }
                }
                true
            }
            TargetPricing::Activation => {
                let StackKind::ActivatedAbility { ability } = a.item.kind else {
                    return None;
                };
                a.item.source.is_some_and(|source| {
                    taxes.has_subtype_taxes()
                        && !Self::activation_target_sensitive(source.card, ability)
                        && !self.item_has_equipment_activation_target_discount(&a.item)
                })
            }
            _ => false,
        };
        independent.then_some((taxes, classes))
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
        let shared_prices = std::cell::OnceCell::new();
        let quotes =
            std::cell::RefCell::new(linear::IdMap::<linear::IdMap<Option<bool>>>::default());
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
                && let Some((prices, classes)) = shared_prices.get_or_init(|| {
                    self.interchangeable_target_prices(
                        a,
                        plan.unwrap_or(a.plan),
                        *route,
                        *share_stack_quote,
                    )
                })
            {
                // Funding is identical for interchangeable recipients. Keep spell
                // reductions separate from subtype taxes shared with abilities.
                let fee = prices.candidate_fee(self, a.item.controller, target);
                let reduction = if a.item.kind == StackKind::Spell {
                    prices.discount(target)
                } else {
                    0
                };
                let key = (u128::from(reduction) << 64) | u128::from(fee);
                let class = classes
                    .get(linear::target(target))
                    .copied()
                    .unwrap_or_default();
                return *quotes
                    .borrow_mut()
                    .entry(class)
                    .entry(key)
                    .get_or_insert_with(|| price(extra, finished));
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
