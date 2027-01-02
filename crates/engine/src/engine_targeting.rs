//! Shared target predicates, binding, and owned incremental announcements.
use super::linear::IdSet;
use super::*;
use crate::cards::{StaticAbilityFragment, TargetMove};
use ability_world::CharacteristicWorld;
use std::cell::OnceCell;
#[cfg(feature = "test-support")]
thread_local! {
    static TARGET_WALKS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static GREATEST_POWER_TARGET_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(feature = "test-support")]
impl Game {
    /// Count whole target-pool traversals, even those that found no candidate.
    pub fn take_target_walks() -> usize {
        TARGET_WALKS.replace(0)
    }
    pub fn take_greatest_power_target_walks() -> usize {
        GREATEST_POWER_TARGET_WALKS.replace(0)
    }
}

/// A refinement cannot widen its base rule's candidate domain. Mixed
/// and unclassified rules still use the full candidate visitor.
fn stack_only_target_rule(mut rule: TargetRule) -> bool {
    loop {
        match rule {
            TargetRule::Spell { .. }
            | TargetRule::YourUncastSpell
            | TargetRule::SpellNotCastFromHand
            | TargetRule::SpellNamedByLinkedExile
            | TargetRule::SingleTargetStackObject
            | TargetRule::Ability { .. }
            | TargetRule::YourAbilityFromSourceKinds { .. }
            | TargetRule::LegendarySpell
            | TargetRule::CreatureOrLegendarySpell
            | TargetRule::SpellOrAbilityTargetsYouOrControlledCreature
            | TargetRule::SpellTargetsPlayer(_)
            | TargetRule::SpellOfKindsTargetsPlayer { .. }
            | TargetRule::SpellTargetsPermanent { .. }
            | TargetRule::SpellTypes { .. }
            | TargetRule::ColorlessSpell
            | TargetRule::MulticoloredSpell
            | TargetRule::SpellManaValueAtMostControlledSubtype(_)
            | TargetRule::SpellCharacteristics { .. } => return true,
            TargetRule::Filtered { base, .. }
            | TargetRule::Grouped { base, .. }
            | TargetRule::OtherThanEventObject { base, .. }
            | TargetRule::ManaValueExactly { base, .. }
            | TargetRule::ManaValueAtMost { base, .. }
            | TargetRule::ManaValueLessThanX { base, .. }
            | TargetRule::PowerAtMostX { base, .. }
            | TargetRule::ToughnessAtMostX { base, .. } => rule = *base,
            _ => return false,
        }
    }
}

pub(super) fn can_target_opposing_permanent(spec: TargetSpec) -> bool {
    fn can_match(mut rule: TargetRule) -> bool {
        if stack_only_target_rule(rule) {
            return false;
        }
        loop {
            match rule {
                TargetRule::None
                | TargetRule::Player { .. }
                | TargetRule::CreatureExiledUntilSourceLeaves
                | TargetRule::FaceUpExiledCard { .. }
                | TargetRule::OwnedExileWithFlashback
                | TargetRule::ExileWithWarp
                | TargetRule::LinkedExileCreature { .. }
                | TargetRule::LinkedExileCard { .. }
                | TargetRule::GraveCreatureEnteredThisTurn
                | TargetRule::GraveCreatureSourcePower { .. }
                | TargetRule::GraveCreaturePower { .. }
                | TargetRule::Object(ObjectTarget {
                    zone: TargetZone::Graveyard,
                    ..
                })
                | TargetRule::Object(ObjectTarget {
                    relation: TargetRelation::You,
                    ..
                })
                | TargetRule::CreatureOrVehicle(CastRelation::You) => return false,
                TargetRule::Filtered { base, .. }
                | TargetRule::Grouped { base, .. }
                | TargetRule::OtherThanEventObject { base, .. }
                | TargetRule::ManaValueExactly { base, .. }
                | TargetRule::ManaValueAtMost { base, .. }
                | TargetRule::ManaValueLessThanX { base, .. }
                | TargetRule::PowerAtMostX { base, .. }
                | TargetRule::ToughnessAtMostX { base, .. } => rule = *base,
                TargetRule::Union(rules) => return rules.iter().copied().any(can_match),
                _ => return true,
            }
        }
    }
    spec.max != 0 && can_match(spec.rule)
}

/// Distinct candidates contribute nonnegative mana values. A completion exists
/// exactly when the cheapest remaining required cards fit the unused budget.
fn mana_value_group_available(
    required: usize,
    budget: u64,
    visit: impl FnOnce(&mut dyn FnMut(u64) -> bool) -> bool,
) -> bool {
    if required == 0 {
        return true;
    }
    if required == 1 {
        return visit(&mut |value| value <= budget);
    }
    let mut values = Vec::new();
    visit(&mut |value| {
        if value <= budget {
            values.push(value);
        }
        false
    });
    if values.len() < required {
        return false;
    }
    values.select_nth_unstable(required - 1);
    legality_work::rows(&values[..required])
        .iter()
        .copied()
        .map(u128::from)
        .sum::<u128>()
        <= u128::from(budget)
}

/// A candidate fits if some set including it meets the quota and power cap.
/// The cheapest set uses every available negative power subject to the slot
/// limit, then enough nonnegative powers to meet the minimum. A new candidate
/// either occupies a spare slot or replaces the largest of the mandatory picks.
/// No subsets (or permutations of the same set) need to be generated.
fn next_power_limit(mut powers: Vec<i128>, min: usize, max: usize, left: i128) -> Option<i128> {
    let minimum = min.max(1);
    if powers.len() < minimum || max < minimum {
        return None;
    }
    let negatives = powers.iter().filter(|&&power| power < 0).count();
    let size = negatives.clamp(minimum, max);
    let (_, last, _) = powers.select_nth_unstable(size - 1);
    let replacement = if negatives >= minimum && negatives < max {
        0
    } else {
        *last
    };
    let cheapest = legality_work::rows(&powers[..size])
        .iter()
        .copied()
        .try_fold(0i128, i128::checked_add)
        .capacity("target power total exhausted");
    if cheapest > left {
        return None;
    }
    Some(left.saturating_sub(cheapest.saturating_sub(replacement)))
}

// For two disjoint groups the remaining candidates must cover each
// minimum and their union must cover both. Build those pools once. To
// consider one new target, subtract it from the pools that contain it.
pub(super) struct DisjointTargets {
    groups: [u16; 2],
    needed: [usize; 2],
    pools: [IdSet; 2],
    union: usize,
}

impl DisjointTargets {
    pub(super) fn fits(&self, proposed: Option<(u16, Target)>) -> bool {
        let mut needed = self.needed;
        let mut available = [self.pools[0].len(), self.pools[1].len()];
        let mut union = self.union;
        if let Some((group, target)) = proposed
            && let Some(side) = self.groups.iter().position(|&g| g == group)
        {
            needed[side] = needed[side].saturating_sub(1);
            let key = linear::target(target);
            let mut used = false;
            for (pool, n) in self.pools.iter().zip(&mut available) {
                if pool.contains(key) {
                    *n -= 1;
                    used = true;
                }
            }
            union -= usize::from(used);
        }
        needed[1] == 0
            || (available[0] >= needed[0]
                && available[1] >= needed[1]
                && union >= needed[0] + needed[1])
    }
}

fn disjoint_target_pools(
    groups: &[TargetSpec],
    selected: &[BoundTarget],
    mut visit: impl FnMut(TargetRule, &mut dyn FnMut(Target) -> bool) -> bool,
) -> Vec<DisjointTargets> {
    let mut result = Vec::new();
    for (right_index, right) in groups.iter().enumerate() {
        let Some(TargetGroupConstraint::OtherThanGroup(left)) = right.rule.group_constraint()
        else {
            continue;
        };
        if right.min == 0 || usize::from(left) >= right_index {
            continue;
        }
        let pair = [
            left,
            u16::try_from(right_index).capacity("target group index"),
        ];
        let specs = [groups[usize::from(left)], *right];
        let mut needed = specs.map(|s| usize::from(s.min));
        let mut excluded = IdSet::default();
        for bound in legality_work::rows(selected) {
            if let Some(i) = pair.iter().position(|&g| g == bound.group) {
                excluded.insert(linear::target(bound.target));
                needed[i] = needed[i].saturating_sub(1);
            }
        }
        if needed[1] == 0 {
            continue;
        }
        // One extra distinct candidate covers the possible deletion.
        let cap = needed[0] + needed[1] + 1;
        let mut pools = [IdSet::default(), IdSet::default()];
        let mut union = 0;
        for i in 0..2 {
            if needed[i] == 0 {
                continue;
            }
            visit(specs[i].rule, &mut |target| {
                let key = linear::target(target);
                if !excluded.contains(key)
                    && pools[i].insert(key)
                    && (i == 0 || !pools[0].contains(key))
                {
                    union += 1;
                }
                pools[i].len() >= cap
            });
        }
        result.push(DisjointTargets {
            groups: pair,
            needed,
            pools,
            union,
        });
    }
    result
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ActivationCostChoice {
    pub base: ManaCost,
    pub reduction: ManaCost,
    pub route: ActivationCostRoute,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SpellAlternative {
    None,
    Phyrexian(u16),
    Evoke,
    Impending,
    Spectacle,
}

/// CardExtras stores the ordinary hybrid assignments first, followed by
/// the evoke options. Index the original rows before any costs are reduced.
pub(super) fn evoke_start(card: Card) -> Option<usize> {
    let evoke = card.evoke_costs();
    (!evoke.is_empty()).then(|| card.cost_options().count() - evoke.len())
}

impl SpellAlternative {
    pub(super) fn for_base(index: usize, first_evoke: Option<usize>) -> Self {
        if first_evoke.is_some_and(|first| index >= first) {
            Self::Evoke
        } else {
            Self::None
        }
    }

    pub(super) fn record(self, cast: &mut CastInfo) {
        cast.evoked = self == Self::Evoke;
        cast.impending = self == Self::Impending;
        cast.spectacle = self == Self::Spectacle;
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct AnnouncementCostChoice {
    cost: ManaCost,
    base: ManaCost,
    activation_route: ActivationCostRoute,
    activation_choice: Option<ActivationCostChoice>,
    spell_alternative: SpellAlternative,
    additional_cost_route: Option<AdditionalCostRoute>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LimitedCastPermission {
    FreeHand(ObjectRef),
    LibraryTop(LibraryTopCastPermission),
    LinkedExilePaid(linked_source_casts::LinkedExilePaidCast),
    PaidGraveyard(PaidGraveyardCastPermission),
    GraveyardSource(source_permissions::GraveyardSourcePlay),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LimitedCastPermission {
    pub(super) fn maximum_mana_value(self) -> Option<u64> {
        match self {
            Self::GraveyardSource(play) => play.maximum_mana_value,
            _ => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Announcement {
    pub behold_required: bool,
    /// Restriction from the timing permission used to start this cast.
    pub maximum_timing_x: Option<u32>,
    /// Fixed alternative mana base selected when the cast was announced.
    pub origin_alternative_cost: Option<ManaCost>,
    /// Generic X symbols on the announced resolution alternative's mana cost.
    pub resolution_cast_x_symbols: u32,
    /// Immutable front definition whose printed mana cost a granted Madness event captured.
    pub resolution_madness_card: Option<Card>,
    /// The eligible printed Spectacle base, frozen before choosing spell costs.
    pub spectacle_cost: Option<ManaCost>,
    pub item: SpellView,
    pub spec: TargetSpec,
    pub plan: TargetPlan,
    pub group: u16,
    pub trigger: bool,
    pub payment: Option<Mana>,
    pub cost: Option<ManaCost>,
    pub equip_zero_available: bool,
    /// Whether the cycling mana alternative was available before paying its discard.
    pub cycling_zero_mana_available: bool,
    /// Starting as-though authorization remains fixed while paying this activation.
    pub exhaust_reuse_authorized: bool,
    pub activation_cost_route: ActivationCostRoute,
    pub total_cost: Option<ManaCost>,
    /// Locked before mana abilities or any nonmana payment changes the source.
    pub activation_discount: u32,
    /// An activation surcharge is resampled at total-cost determination.
    /// A spell here retains the selected graveyard permission fee.
    pub generic_cost_increase: u32,
    /// Only explicit alternative choices allocate this cold pre-reduction receipt.
    pub activation_choice: Option<Box<ActivationCostChoice>>,
    pub activation_reductions: Option<Box<power_up::ActivationCostReductions>>,
    pub spell_order_costs: Option<Box<[ManaCost]>>,
    /// Exact frozen alternative on the selected face, shared by owned funding branches.
    pub foretold_face: Option<std::sync::Arc<plot::GrantedForetellCost>>,
    /// The selected independent use becomes spent only when this cast commits.
    pub limited_cast_permission: Option<Box<LimitedCastPermission>>,
    /// Independent alternate price, committed in addition to any origin use.
    pub zero_cast_provider: Option<ObjectRef>,
    /// Mandatory nonmana cost belonging to the selected origin permission.
    pub origin_counter_cost: Option<u16>,
    /// Immutable definition supplying mandatory costs for the chosen origin route.
    pub origin_additional_cost: Option<Card>,
    pub counter_payment: Counters,
    /// Zero until a payment announcement becomes an observable decision.
    pub attempt_id: u64,
    pub pay_window: bool,
    pub production: Option<Mana>,
    pub mana_output: Option<Box<mana_output::ManaOutput>>,
    pub additional: Option<ObjectRef>,
    /// Explicit chosen life route for a discard-or-life additional cost.
    pub additional_life: bool,
    pub defiler_selection: Option<Box<defilers::DefilerSelection>>,
    pub additional_group_complete: bool,
    #[allow(
        clippy::box_collection,
        reason = "Rare growable tap selections use one pointer in ordinary announcements"
    )]
    pub additional_group: Option<Box<legality_work::Rows<ObjectRef>>>,
    #[allow(
        clippy::box_collection,
        reason = "Rare growable counter selections use one pointer in ordinary announcements"
    )]
    pub creature_counter_cost: Option<Box<legality_work::Rows<(ObjectRef, CounterKind)>>>,
    pub forage: Option<Box<forage::ForageSelection>>,
    #[allow(
        clippy::box_collection,
        reason = "Rare casualty declarations use one pointer in ordinary announcements"
    )]
    pub casualty: Option<Box<legality_work::Rows<CasualtyDeclaration>>>,
    #[allow(clippy::box_collection, reason = "Rare conspire declarations are cold")]
    pub conspire: Option<Box<legality_work::Rows<ConspireDeclaration>>>,
    pub cast_costs: Option<Box<CastCostTransaction>>,
    pub evidence: Option<Box<evidence::EvidenceSelection>>,
    pub convoke: Option<Box<convoke::ConvokeSelection>>,
    /// None before choice; Some(None) declines the optional tap.
    pub harmonizer: Option<Option<ObjectRef>>,
    pub harmonize_discount: u64,
    pub additional_paid: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn cast_creature_type_target(&self) -> Option<(TargetSpec, TargetRule)> {
        let spec = self.plan.single()?;
        let TargetRule::Filtered {
            base,
            predicate: TargetPredicate::CastChosenCreatureType,
        } = spec.rule
        else {
            return None;
        };
        self.item.cast.is_some().then_some((spec, *base))
    }

    pub(super) fn needs_cast_creature_type(&self) -> bool {
        self.item
            .cast
            .is_some_and(|cast| cast.chosen_creature_type.is_none())
            && self.cast_creature_type_target().is_some()
    }

    pub(super) fn with_cast_creature_type(&self, kind: crate::cards::CreatureType) -> Self {
        let mut proposal = self.clone();
        proposal
            .item
            .cast
            .as_mut()
            .or_rollback("cast record")
            .chosen_creature_type = Some(kind);
        proposal
    }

    pub(super) fn library_top_cast_permission(&self) -> Option<LibraryTopCastPermission> {
        match self.limited_cast_permission.as_deref().copied() {
            Some(LimitedCastPermission::LibraryTop(permission)) => Some(permission),
            _ => None,
        }
    }

    pub(super) fn ordered_origin_counter_cost(&self) -> Option<u16> {
        if let Some(amount) = self
            .library_top_cast_permission()
            .and_then(LibraryTopCastPermission::counter_cost)
        {
            return Some(amount);
        }
        self.item
            .cast
            .filter(|c| {
                matches!(
                    c.method,
                    CastMethod::LinkedExileCounterCost | CastMethod::WebSlinging
                ) || c.origin == Zone::Exile
            })
            .and(self.origin_counter_cost)
    }
    pub(super) fn graveyard_origin_counter_cost(&self) -> Option<u16> {
        if self.ordered_origin_counter_cost().is_some() {
            return None;
        }
        self.origin_counter_cost.or_else(|| {
            self.item
                .cast
                .filter(|c| c.method == CastMethod::GraveyardCounterCost)
                .and_then(|_| {
                    self.item
                        .source
                        .or_rollback("announcement has object source")
                        .card
                        .graveyard_counter_cost()
                })
        })
    }
    pub(super) fn sneak_cost_options(&self) -> impl Iterator<Item = ManaCost> {
        let card = self
            .item
            .source
            .or_rollback("Sneak spell has a source")
            .card;
        let grant = self
            .origin_alternative_cost
            .filter(|cost| !card.sneak_cost_options().any(|printed| printed == *cost));
        card.sneak_cost_options().chain(grant)
    }
    pub(super) fn source_mana_alternative(&self) -> Option<ManaCost> {
        let cast = self
            .item
            .cast
            .filter(|cast| cast.method.allows_printed_alternative())?;
        if cast.method == CastMethod::GraveyardAdditionalCosts {
            let card = cast.physical_card.unwrap_or(self.item.source?.card);
            if let Some(mana) = card.self_graveyard_alternative_mana() {
                return Some(mana);
            }
        }
        self.origin_alternative_cost
    }
    pub(super) fn independent_additional_mana(&self) -> Option<ManaCost> {
        let cast = self.item.cast?;
        let card = self.item.source?.card;
        // A granted printed-cost ability replaces only the base mana cost.
        // Keep either printed additional payment independently selectable.
        match cast.method {
            CastMethod::Foretell if self.foretold_face.is_some() => {
                card.mana_additional_alternative()
            }
            CastMethod::GrantedFlashback
            | CastMethod::GrantedHarmonize
            | CastMethod::GrantedEscape(_) => card.mana_additional_alternative(),
            _ => card.explicit_additional_mana(),
        }
    }
    pub(super) fn fixed_alternative_cost(&self) -> Option<ManaCost> {
        self.item.cast.and_then(|c| match c.method {
            CastMethod::Harmonize => self.item.source?.card.harmonize_cost(),
            CastMethod::GrantedHarmonize => {
                crate::cards::mana_symbols::printed_cost(self.item.source?.card.info().mana_cost)?
                    .options
                    .first()
                    .copied()
            }
            CastMethod::Miracle | CastMethod::Madness | CastMethod::ResolutionAlternative => {
                self.origin_alternative_cost
            }
            CastMethod::Disturb => self.item.cast?.physical_card?.disturb_cost(),
            CastMethod::Foretell => match &self.foretold_face {
                Some(face) => face.mana_options(self.item.x).next(),
                None => self.item.source?.card.foretell_cost(),
            },
            CastMethod::GrantedFixedFlashback(cost) => Some(cost),
            CastMethod::Escape => Some(self.item.source?.card.escape_cost()?.0),
            CastMethod::WebSlinging | CastMethod::Mutate => self.origin_alternative_cost,
            CastMethod::BeamMeUp | CastMethod::BeamMeUpGranted(_) => self.origin_alternative_cost,
            CastMethod::LinkedExileWaterbend => self.origin_alternative_cost,
            CastMethod::Warp => Some(self.warp_spec().mana),
            CastMethod::Blitz => Some(self.item.source?.card.blitz_spec()?.mana),
            CastMethod::Dash => self.item.source?.card.dash_cost(),
            CastMethod::Cleave => Some(self.item.source?.card.cleave()?.mana),
            CastMethod::Overload => Some(self.item.source?.card.overload()?.mana),
            CastMethod::Airbend => Some(ManaCost {
                colored: [0; 6],
                generic: 2,
            }),
            CastMethod::Disguise | CastMethod::Morph => Some(ManaCost {
                colored: [0; 6],
                generic: 3,
            }),
            CastMethod::ExileLife
            | CastMethod::LibraryLife
            | CastMethod::Free
            | CastMethod::Plot
            | CastMethod::GrantedZeroFlashback => Some(ManaCost::ZERO),
            _ => self.source_mana_alternative(),
        })
    }
    pub(super) fn flashback_counter_x(&self) -> bool {
        self.item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Flashback)
            && self
                .item
                .source
                .is_some_and(|source| source.card.flashback_uses_counter_x())
    }
    pub(super) fn counter_cost_spec(&self) -> Option<AdditionalCost> {
        self.additional_cost()
            .filter(|cost| cost.kind.counter_requirement(None).is_some())
    }
    pub(super) fn has_compound_sneak_cost(&self) -> bool {
        self.item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Sneak)
            && self
                .item
                .source
                .is_some_and(|source| source.card.additional_cost().is_some())
    }
    pub(super) fn additional_cost(&self) -> Option<AdditionalCost> {
        match self
            .cast_costs
            .as_ref()
            .and_then(|costs| costs.active_clause())
        {
            Some(CastCostClause::OriginCounters(amount)) => {
                Some(Game::creature_counter_spec(amount))
            }
            Some(CastCostClause::OriginEvidence(threshold)) => Some(evidence::cost(threshold)),
            _ => self.printed_additional_cost(),
        }
    }
    pub(super) fn printed_alternative_payment(&self) -> Option<AdditionalCost> {
        let cost = self.item.cast?.printed_mana_alternative?;
        self.item
            .source?
            .card
            .static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::SelfAlternativeWithPayment { mana, payment, .. }
                    if mana == cost =>
                {
                    Some(*payment)
                }
                StaticAbilityFragment::SelfAlternativeManaAndTapPermanents {
                    mana,
                    count,
                    filter,
                } if mana == cost => Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(u32::from(count)),
                    filter,
                }),
                _ => None,
            })
    }

    pub(super) fn printed_additional_cost(&self) -> Option<AdditionalCost> {
        match self.activation_cost_route {
            ActivationCostRoute::FirstEquipZero => return None,
            ActivationCostRoute::DiscardCard => return Some(equip_costs::discard_cost()),
            ActivationCostRoute::Printed
            | ActivationCostRoute::ZeroCycling
            | ActivationCostRoute::PhyrexianLife
            | ActivationCostRoute::PhyrexianMultipleLife(_) => {}
        }
        if let Some((_, additional)) = self.self_graveyard_cast_cost() {
            return Some(additional);
        }
        if self
            .item
            .cast
            .is_some_and(|c| c.method == CastMethod::Flashback)
            && let Some(spec) = self.item.source?.card.flashback_additional()
        {
            let mut spec = spec;
            if let EffectChoiceKind::RemoveChosenXPermanentCounters { amount, .. } = &mut spec.kind
            {
                *amount = self.item.x.and_then(std::num::NonZeroU32::new);
            }
            return Some(spec);
        }
        if self
            .item
            .cast
            .is_some_and(|c| c.method == CastMethod::Sneak)
            && !self.has_compound_sneak_cost()
        {
            return Some(sneak::COST);
        }
        match self.item.kind {
            StackKind::Spell if self.graveyard_origin_counter_cost().is_some() => Some(
                Game::creature_counter_spec(self.graveyard_origin_counter_cost()?),
            ),
            StackKind::Spell if self.item.cast.is_some_and(|c| c.evidence == Some(true)) => Some(
                evidence::cost(self.item.source?.card.collect_evidence_cost()?.into()),
            ),
            StackKind::Spell if self.item.cast.is_some_and(|c| c.bargain == Some(true)) => {
                Some(bargain::COST)
            }
            StackKind::Spell
                if self.item.cast.is_some_and(|c| match c.method {
                    _ if self.independent_additional_mana().is_some() => false,
                    _ if self.source_mana_alternative().is_some() => {
                        let base = self
                            .source_mana_alternative()
                            .or_rollback("source mana alternative");
                        let card = self
                            .item
                            .source
                            .or_rollback("object-backed announcement")
                            .card;
                        self.cost
                            .zip(card.mana_additional_alternative())
                            .is_some_and(|(chosen, fee)| {
                                Card::add_mana_cost(base, fee)
                                    .and_then(|sum| self.apply_cost_declarations(sum))
                                    == Some(chosen)
                            })
                    }
                    CastMethod::Normal | CastMethod::LinkedExileCounterCost => {
                        self.cost.is_some_and(|cost| {
                            self.item
                                .source
                                .or_rollback("object-backed announcement")
                                .card
                                .mana_alternative_replaces_additional(
                                    self.cost_before_exile_play_surcharge(cost),
                                )
                        })
                    }
                    CastMethod::ExileLife
                    | CastMethod::LibraryLife
                    | CastMethod::Airbend
                    | CastMethod::LinkedExileWaterbend
                    | CastMethod::Free
                    | CastMethod::Plot
                    | CastMethod::Foretell
                    | CastMethod::Disturb
                    | CastMethod::GrantedZeroFlashback
                    | CastMethod::GrantedFixedFlashback(_)
                    | CastMethod::Miracle
                    | CastMethod::ResolutionAlternative
                    | CastMethod::Madness
                    | CastMethod::WebSlinging
                    | CastMethod::Cleave
                    | CastMethod::Overload
                    | CastMethod::Mutate
                    | CastMethod::BeamMeUp
                    | CastMethod::BeamMeUpGranted(_) => {
                        self.fixed_alternative_cost().is_some_and(|base| {
                            self.cost.is_some_and(|cost| {
                                self.cost_before_exile_play_surcharge(cost) != base
                            })
                        }) && self
                            .item
                            .source
                            .or_rollback("object-backed announcement")
                            .card
                            .mana_additional_alternative()
                            .is_some()
                    }
                    CastMethod::Warp => self
                        .cost
                        .is_some_and(|cost| self.warp_additional_mana_chosen(cost)),
                    CastMethod::Mayhem | CastMethod::GrantedMayhem => self
                        .cost
                        .is_some_and(|cost| self.mayhem_additional_mana_chosen(cost)),
                    _ => false,
                }) =>
            {
                None
            }
            StackKind::Spell => {
                let card = self.item.source?.card;
                self.item
                    .cast
                    .filter(|cast| cast.kicker == Some(true))
                    .and_then(|_| card.kicker_additional_cost())
                    .or_else(|| self.printed_alternative_payment())
                    .or_else(|| self.selected_modal_material())
                    .or_else(|| {
                        (self.item.cast?.additional_cost_route != Some(AdditionalCostRoute::Mana))
                            .then(|| card.additional_cost())
                            .flatten()
                    })
                    .and_then(|mut cost| {
                        if let EffectChoiceKind::OptionalBeholdType(amount) = cost.kind {
                            let kind = self.item.cast?.beheld_type?;
                            cost.kind = EffectChoiceKind::BeholdMany(amount);
                            cost.filter.subtype = Some(kind.name());
                        }
                        if cost.kind.generic_reduction_per_card().is_some()
                            && let Some(count) = self.cost_discount_count()
                        {
                            return cost
                                .kind
                                .declared_discount_cost(count)
                                .map(|kind| AdditionalCost { kind, ..cost });
                        }
                        if cost.kind == EffectChoiceKind::DiscardXCards(None) {
                            let count = std::num::NonZeroU32::new(self.item.x?)?;
                            cost.kind = EffectChoiceKind::DiscardXCards(Some(count));
                        }
                        if cost.kind == EffectChoiceKind::SacrificeXPermanents {
                            cost.kind = EffectChoiceKind::SacrificePermanents(
                                std::num::NonZeroU32::new(self.item.x?)?.get(),
                            );
                        }
                        if cost.kind == EffectChoiceKind::ExileXGraveyardCards {
                            // Zero has no selectable payment object.
                            cost.kind = EffectChoiceKind::ExileGraveyardCards(
                                std::num::NonZeroU32::new(self.item.x?)?.get(),
                            );
                        }
                        if cost.kind == EffectChoiceKind::BlightXCost {
                            cost.kind = EffectChoiceKind::BlightCost(self.item.x.unwrap_or(0));
                        }
                        if cost.kind == EffectChoiceKind::CollectEvidenceForTargetManaValue
                            && let Some(value) = self
                                .cast_costs
                                .as_ref()
                                .and_then(|costs| costs.target_mana_value)
                        {
                            cost.kind = EffectChoiceKind::CollectEvidence(value);
                        }
                        Some(cost)
                    })
            }
            StackKind::ActivatedAbility { ability } => self
                .item
                .source?
                .card
                .activation(ability)
                .cost
                .additional
                .and_then(|mut cost| {
                    match cost.kind {
                        // The mill clause itself is the entire nonmana cost. No
                        // additional card or permanent is chosen by its payer.
                        EffectChoiceKind::MillCards(_) => return None,
                        EffectChoiceKind::ExileXGraveyardCards => {
                            cost.kind = EffectChoiceKind::ExileGraveyardCards(
                                std::num::NonZeroU32::new(self.item.x?)?.get(),
                            );
                        }
                        EffectChoiceKind::RemoveChosenXPermanentCounters {
                            ref mut amount, ..
                        } if amount.is_none() => {
                            *amount = Some(std::num::NonZeroU32::new(self.item.x?)?);
                        }
                        EffectChoiceKind::ExileGraveyardLinkedPositiveX(None) => {
                            let count = std::num::NonZeroU32::new(self.item.x?)?;
                            cost.kind =
                                EffectChoiceKind::ExileGraveyardLinkedPositiveX(Some(count));
                        }
                        EffectChoiceKind::DiscardXCards(None) => {
                            let count = std::num::NonZeroU32::new(self.item.x?)?;
                            cost.kind = EffectChoiceKind::DiscardXCards(Some(count));
                        }
                        EffectChoiceKind::SacrificeXPermanents => {
                            let amount = self.item.x.filter(|&amount| amount != 0)?;
                            cost.kind = EffectChoiceKind::SacrificePermanents(amount);
                        }
                        EffectChoiceKind::TapXPermanents => {
                            let amount = self.item.x.filter(|&amount| amount != 0)?;
                            cost.kind = EffectChoiceKind::TapPermanents(amount);
                        }
                        EffectChoiceKind::ExilePermanentsForTargetManaValue { .. } => {
                            cost.kind = EffectChoiceKind::ExilePermanentsForTargetManaValue {
                                minimum: self.cast_costs.as_ref().and_then(|c| c.target_mana_value),
                            };
                        }
                        _ => {}
                    }
                    Some(self.item.words().activation_additional_cost(cost))
                }),
            StackKind::TriggeredAbility { .. }
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::GrantedMadness
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedSacrifice
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. }
            | StackKind::DelayedManifestDread
            | StackKind::DelayedWarpExile
            | StackKind::InherentRule { .. }
            | StackKind::SiegeDefeat => None,
        }
        .map(|mut cost| {
            if let EffectChoiceKind::SacrificeManaValue { value }
            | EffectChoiceKind::DiscardManaValue { value } = &mut cost.kind
                && value.is_none()
            {
                *value = self.item.x.map(u64::from);
            }
            cost
        })
    }

    fn warp_cost_options(&self) -> crate::cards::ManaCostOptions {
        let spec = self.warp_spec();
        ManaCost::options(Some(spec.mana), spec.alternatives)
    }
    pub(super) fn exile_play_surcharge(&self) -> u32 {
        self.item.cast.map_or(0, |cast| cast.exile_play_surcharge)
    }
    pub(super) fn cost_before_exile_play_surcharge(&self, mut cost: ManaCost) -> ManaCost {
        cost.generic = cost.generic.saturating_sub(self.exile_play_surcharge());
        cost
    }
    fn apply_cost_declarations(&self, cost: ManaCost) -> Option<ManaCost> {
        let graveyard_fee = if self.item.kind == StackKind::Spell {
            self.generic_cost_increase
        } else {
            0
        };
        let mut cost = Game::with_tiered_mana(
            Game::with_flash_surcharge(
                cost,
                self.item.source?.card,
                self.item.cast.is_some_and(|cast| cast.flash_surcharge),
            ),
            &self.item,
        )?;
        cost.generic = cost
            .generic
            .checked_add(self.behold_decline_generic())?
            .checked_add(self.exile_play_surcharge())?
            .checked_add(graveyard_fee)?
            .checked_add(self.fixed_waterbend_addition())?;
        Some(cost)
    }
    fn warp_additional_mana_chosen(&self, cost: ManaCost) -> bool {
        self.item
            .source
            .and_then(|source| source.card.mana_additional_alternative())
            .is_some_and(|fee| {
                self.warp_cost_options().any(|base| {
                    Card::add_mana_cost(base, fee).and_then(|sum| self.apply_cost_declarations(sum))
                        == Some(cost)
                })
            })
    }

    pub(super) fn mayhem_cost_options(&self) -> crate::cards::mana_symbols::ManaOptions {
        use crate::cards::mana_symbols::{ManaOptions, granted_cost};

        let card = self.item.source.or_rollback("Mayhem source").card;
        if self
            .item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::GrantedMayhem)
        {
            ManaOptions::Printed(
                granted_cost(card, card.info().mana_cost)
                    .or_rollback("granted Mayhem printed cost")
                    .options
                    .into_iter(),
            )
        } else {
            ManaOptions::Static(
                card.mayhem_cost_options()
                    .or_rollback("printed Mayhem cost"),
            )
        }
    }

    fn mayhem_additional_mana_chosen(&self, cost: ManaCost) -> bool {
        self.item
            .source
            .and_then(|source| source.card.mana_additional_alternative())
            .is_some_and(|fee| {
                self.mayhem_cost_options().any(|base| {
                    Card::add_mana_cost(base, fee).and_then(|sum| self.apply_cost_declarations(sum))
                        == Some(cost)
                })
            })
    }

    pub(super) fn has_equip_discard_alternative(&self) -> bool {
        match (self.item.kind, self.item.source) {
            (StackKind::ActivatedAbility { ability }, Some(source)) => {
                source.card.activation(ability).equip_discard_alternative()
            }
            _ => false,
        }
    }

    pub(super) fn equip_pays_life_for_hand(&self) -> bool {
        matches!((self.item.kind, self.item.source),
            (StackKind::ActivatedAbility { ability }, Some(source))
                if source.card.activation(ability).equip_pays_life_for_hand())
    }

    fn phyrexian_activation(&self) -> Option<Vec<(ManaCost, u16)>> {
        let StackKind::ActivatedAbility { ability } = self.item.kind else {
            return None;
        };
        let source = self.item.source?;
        let card = source.card;
        let scavenge = card.grants_scavenge(ability);
        if ability == embalm::ACTIVATION_INDEX || scavenge {
            let card = if scavenge { source.facts.card } else { card };
            return card.has_phyrexian_spell_cost().then(|| {
                let (colored, generic) = card.cost();
                crate::cards::mana_symbols::phyrexian_payment_options(
                    ManaCost { colored, generic },
                    card.phyrexian_spell_symbols(),
                )
            });
        }
        let definition = card.activation(ability);
        definition
            .has_phyrexian_activation_cost()
            .then(|| definition.phyrexian_activation_costs())
    }

    pub(super) fn has_phyrexian_activation_cost(&self) -> bool {
        self.phyrexian_activation().is_some()
    }

    fn phyrexian_spell(&self) -> Option<Card> {
        if self.source_mana_alternative().is_some() || self.waterbend_alternative().is_some() {
            return None;
        }
        let cast = self.item.cast?;
        if let Some(card) = self.resolution_madness_card {
            return card.has_phyrexian_spell_cost().then_some(card);
        }
        match cast.method {
            CastMethod::Foretell if self.foretold_face.is_some() => {}
            CastMethod::Normal
            | CastMethod::GrantedFlashback
            | CastMethod::GrantedEscape(_)
            | CastMethod::GrantedMayhem
            | CastMethod::GraveyardCounterCost
            | CastMethod::GraveyardAdditionalCosts
            | CastMethod::LinkedExileCounterCost => {}
            _ => return None,
        }
        Some(self.item.source?.card).filter(|card| card.has_phyrexian_spell_cost())
    }

    pub(super) fn has_phyrexian_spell_cost(&self) -> bool {
        self.phyrexian_spell().is_some()
    }

    fn cost_route_options(&self) -> impl Iterator<Item = AnnouncementCostChoice> + '_ {
        let source_mana_alternative = self.source_mana_alternative();
        let mut first_evoke = None;
        let options = match self.item.kind {
            StackKind::Spell if source_mana_alternative.is_some() => {
                ManaCost::options(source_mana_alternative, &[])
            }
            StackKind::Spell if self.waterbend_alternative().is_some() => {
                ManaCost::options(self.waterbend_alternative(), &[])
            }
            StackKind::Spell
                if self
                    .item
                    .cast
                    .is_some_and(|c| c.method.uses_resolution_alternative()) =>
            {
                ManaCost::options(self.origin_alternative_cost, &[])
            }
            StackKind::Spell
                if self
                    .item
                    .cast
                    .is_some_and(|c| c.method == CastMethod::Sneak) =>
            {
                ManaCost::options(self.sneak_cost_options().next(), &[])
            }
            StackKind::Spell if self.item.cast.is_some_and(|c| c.method.is_face_down()) => {
                ManaCost::options(
                    Some(ManaCost {
                        generic: 3,
                        ..ManaCost::ZERO
                    }),
                    &[],
                )
            }
            StackKind::Spell if self.item.cast.is_some_and(|c| c.method == CastMethod::Warp) => {
                self.warp_cost_options()
            }
            StackKind::Spell
                if self.item.cast.is_some_and(|cast| {
                    matches!(
                        cast.method,
                        CastMethod::WebSlinging
                            | CastMethod::Escape
                            | CastMethod::Blitz
                            | CastMethod::Dash
                            | CastMethod::Cleave
                            | CastMethod::Overload
                            | CastMethod::Mutate
                            | CastMethod::BeamMeUp
                            | CastMethod::BeamMeUpGranted(_)
                    )
                }) =>
            {
                ManaCost::options(self.fixed_alternative_cost(), &[])
            }
            StackKind::Spell
                if self
                    .item
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Harmonize) =>
            {
                ManaCost::options(
                    self.item
                        .source
                        .and_then(|source| source.card.harmonize_cost()),
                    &[],
                )
            }
            StackKind::Spell
                if self
                    .item
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Flashback) =>
            {
                self.item.source.map_or_else(
                    || ManaCost::options(None, &[]),
                    |source| source.card.flashback_cost_options(),
                )
            }
            StackKind::Spell
                if self.item.cast.is_some_and(|cast| {
                    matches!(
                        cast.method,
                        CastMethod::Airbend
                            | CastMethod::Foretell
                            | CastMethod::Disturb
                            | CastMethod::GrantedFixedFlashback(_)
                    )
                }) =>
            {
                // A granted foretell route supplies its expanded payment options
                // below, including an empty domain when announced X overflows.
                let cost = if self.foretold_face.is_some() {
                    Some(ManaCost::ZERO)
                } else {
                    self.fixed_alternative_cost()
                };
                ManaCost::options(cost, &[])
            }
            StackKind::Spell
                if self.item.cast.is_some_and(|c| {
                    matches!(
                        c.method,
                        CastMethod::ExileLife
                            | CastMethod::LibraryLife
                            | CastMethod::Plot
                            | CastMethod::Free
                            | CastMethod::GrantedZeroFlashback
                    )
                }) =>
            {
                ManaCost::options(Some(ManaCost::ZERO), &[])
            }
            StackKind::Spell => self.item.source.map_or_else(
                || ManaCost::options(None, &[]),
                |source| {
                    if self.item.cast.is_some_and(|cast| {
                        matches!(
                            cast.method,
                            CastMethod::Normal | CastMethod::LinkedExileCounterCost
                        )
                    }) && self.resolution_madness_card.is_none()
                    {
                        first_evoke = evoke_start(source.card);
                    }
                    source.card.cost_options()
                },
            ),
            StackKind::ActivatedAbility { ability } => self
                .item
                .source
                .and_then(|source| source.card.try_activation(ability))
                .map_or_else(|| ManaCost::options(None, &[]), |a| a.cost.mana_options()),
            StackKind::TriggeredAbility { .. }
            | StackKind::DecayedAttack
            | StackKind::SuspendTick
            | StackKind::SuspendCast
            | StackKind::ExileCounterTick { .. }
            | StackKind::ExileLandfallReturn { .. }
            | StackKind::ExileCounterCast { .. }
            | StackKind::ReboundCast
            | StackKind::GrantedMadness
            | StackKind::CopyEndStepSacrifice
            | StackKind::CopyEndStepConditionalSacrifice
            | StackKind::CasualtyCopy
            | StackKind::ConspireCopy
            | StackKind::DelayedSacrifice
            | StackKind::DelayedReturn
            | StackKind::DelayedTokenCreation { .. }
            | StackKind::DelayedManifestDread
            | StackKind::DelayedWarpExile
            | StackKind::InherentRule { .. }
            | StackKind::SiegeDefeat => {
                unreachable!("triggered ability has no activation cost")
            }
        };
        let mayhem = self.item.cast.is_some_and(|cast| cast.method.is_mayhem());
        let options = if mayhem {
            self.mayhem_cost_options()
        } else if let Some(card) = self.resolution_madness_card {
            crate::cards::mana_symbols::ManaOptions::Printed(
                crate::cards::mana_symbols::granted_cost(card, card.info().mana_cost)
                    .map_or_else(Vec::new, |quote| quote.options)
                    .into_iter(),
            )
        } else if self
            .item
            .cast
            .is_some_and(|cast| matches!(cast.method, CastMethod::GrantedEscape(_)))
            && let Some(cost) = crate::cards::mana_symbols::printed_cost(
                self.item
                    .source
                    .or_rollback("escape face")
                    .card
                    .info()
                    .mana_cost,
            )
        {
            // A card may also have unrelated alternative costs such as evoke.
            // The grant replaces only the chosen face's actual mana cost.
            crate::cards::mana_symbols::ManaOptions::Printed(cost.options.into_iter())
        } else if let Some(face) = &self.foretold_face {
            crate::cards::mana_symbols::ManaOptions::Printed(
                face.mana_options(self.item.x)
                    .collect::<Vec<_>>()
                    .into_iter(),
            )
        } else if let StackKind::ActivatedAbility { ability } = self.item.kind {
            let source = self.item.source.or_rollback("activated source");
            source
                .card
                .activation_cost_options_for(ability, source.facts.card)
        } else if self
            .item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::GrantedHarmonize)
        {
            crate::cards::mana_symbols::ManaOptions::Printed(
                crate::cards::mana_symbols::printed_cost(
                    self.item
                        .source
                        .or_rollback("harmonize source")
                        .card
                        .info()
                        .mana_cost,
                )
                .map_or_else(Vec::new, |cost| cost.options)
                .into_iter(),
            )
        } else if self
            .item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Sneak)
        {
            crate::cards::mana_symbols::ManaOptions::Printed(
                self.sneak_cost_options().collect::<Vec<_>>().into_iter(),
            )
        } else {
            crate::cards::mana_symbols::ManaOptions::Static(options)
        };
        let independent_fee = self.independent_additional_mana();
        let fixed_alternative = self.fixed_alternative_cost();
        let warp = self
            .item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Warp);
        // Keep Warp's bare colored alternatives before their fee variants.
        let inline_fee = independent_fee.filter(|_| !warp);
        let fixed_fee = fixed_alternative
            .filter(|_| warp || independent_fee.is_none())
            .and_then(|_| {
                self.item
                    .source
                    .or_rollback("object-backed announcement")
                    .card
                    .mana_additional_alternative()
            });
        let fee_bases = if warp {
            self.warp_cost_options()
        } else {
            ManaCost::options(fixed_alternative, &[])
        };
        let impending = self.item.cast.and_then(|cast| {
            if source_mana_alternative.is_some() || !cast.method.allows_printed_alternative() {
                return None;
            }
            self.item
                .source
                .and_then(|source| source.card.impending_spec())
                .map(|spec| {
                    (
                        spec.cost,
                        ActivationCostRoute::Printed,
                        SpellAlternative::Impending,
                    )
                })
        });
        let spectacle = self.spectacle_cost.filter(|_| {
            source_mana_alternative.is_none()
                && self.waterbend_alternative().is_none()
                && self.item.x.unwrap_or(0) == 0
                && self.item.cast.is_some_and(|cast| {
                    matches!(
                        cast.method,
                        CastMethod::Normal
                            | CastMethod::GraveyardCounterCost
                            | CastMethod::LinkedExileCounterCost
                            | CastMethod::GraveyardAdditionalCosts
                    )
                })
        });
        // Choose the printed base or its replacement before applying the
        // shared cost modifiers. A route identity survives equal mana totals.
        options
            .enumerate()
            .map(move |(index, cost)| {
                (
                    cost,
                    ActivationCostRoute::Printed,
                    SpellAlternative::for_base(index, first_evoke),
                )
            })
            .chain(impending)
            .chain(spectacle.map(|cost| {
                (
                    cost,
                    ActivationCostRoute::Printed,
                    SpellAlternative::Spectacle,
                )
            }))
            .chain(self.phyrexian_spell().into_iter().flat_map(|card| {
                let (colored, generic) = card.cost();
                let base = if self.foretold_face.is_some() {
                    self.fixed_alternative_cost()
                } else {
                    Some(ManaCost { colored, generic })
                };
                base.map_or_else(Vec::new, |base| {
                    crate::cards::mana_symbols::phyrexian_payment_options(
                        base,
                        card.phyrexian_spell_symbols(),
                    )
                })
                .into_iter()
                .skip(1)
                .map(|(cost, life)| {
                    (
                        cost,
                        ActivationCostRoute::Printed,
                        SpellAlternative::Phyrexian(life),
                    )
                })
            }))
            .chain(self.phyrexian_activation().into_iter().flat_map(|choices| {
                choices.into_iter().skip(1).map(|(cost, life)| {
                    let route = match life {
                        0 => ActivationCostRoute::Printed,
                        2 => ActivationCostRoute::PhyrexianLife,
                        _ => ActivationCostRoute::PhyrexianMultipleLife(life),
                    };
                    (cost, route, SpellAlternative::None)
                })
            }))
            .chain(self.equip_zero_available.then_some((
                ManaCost {
                    colored: [0; 6],
                    generic: 0,
                },
                ActivationCostRoute::FirstEquipZero,
                SpellAlternative::None,
            )))
            .chain(self.cycling_zero_mana_choice().then_some((
                ManaCost::ZERO,
                ActivationCostRoute::ZeroCycling,
                SpellAlternative::None,
            )))
            .chain(self.has_equip_discard_alternative().then_some((
                ManaCost::ZERO,
                ActivationCostRoute::DiscardCard,
                SpellAlternative::None,
            )))
            .flat_map(move |(cost, route, alternative)| {
                std::iter::once((cost, route, alternative)).chain(
                    (mayhem && independent_fee.is_none() && fixed_alternative.is_none())
                        .then(|| {
                            self.item
                                .source
                                .or_rollback("announcement has object source")
                                .card
                                .mana_additional_alternative()
                        })
                        .flatten()
                        .and_then(move |extra| Card::add_mana_cost(cost, extra))
                        .map(move |sum| (sum, route, alternative)),
                )
            })
            .flat_map(move |(cost, route, alternative)| {
                let discounts = self
                    .activation_discounts()
                    .with_ordinary(match self.item.kind {
                        StackKind::ActivatedAbility { ability } => {
                            5 * u64::from(
                                self.item
                                    .source
                                    .or_rollback("activation source")
                                    .card
                                    .activation_target_color_discount(ability),
                            )
                        }
                        _ => 0,
                    });
                power_up::ActivationCostReductions::options(self.activation_reductions.as_deref())
                    .iter()
                    .filter_map(move |&reduction| {
                        let choice = ActivationCostChoice {
                            base: cost,
                            reduction,
                            route,
                        };
                        self.activation_totals(choice, discounts, self.generic_cost_increase)[0]
                            .map(|reduced| {
                                (
                                    reduced,
                                    route,
                                    matches!(self.item.kind, StackKind::ActivatedAbility { .. })
                                        .then_some(choice),
                                    alternative,
                                )
                            })
                    })
            })
            .filter(|(cost, _, _, alternative)| {
                matches!(alternative, SpellAlternative::Phyrexian(_))
                    || self.item.cast.is_none_or(|cast| {
                        !matches!(
                            cast.method,
                            CastMethod::GrantedFlashback | CastMethod::GrantedEscape(_)
                        )
                    })
                    || (self
                        .item
                        .source
                        .or_rollback("announcement has object source")
                        .card
                        .cost_alternative_guard()
                        .is_none()
                        && !self
                            .item
                            .source
                            .or_rollback("object-backed announcement")
                            .card
                            .mana_alternative_replaces_additional(*cost))
                    || *cost
                        == ManaCost {
                            colored: self
                                .item
                                .source
                                .or_rollback("announcement has object source")
                                .card
                                .cost()
                                .0,
                            generic: self
                                .item
                                .source
                                .or_rollback("announcement has object source")
                                .card
                                .cost()
                                .1,
                        }
            })
            .flat_map(
                move |(base, activation_route, activation_choice, spell_alternative)| {
                    let nonmana = independent_fee.map(|_| AdditionalCostRoute::Nonmana);
                    let fee = inline_fee
                        .and_then(|fee| Card::add_mana_cost(base, fee))
                        .map(|sum| (sum, Some(AdditionalCostRoute::Mana)));
                    std::iter::once((base, nonmana)).chain(fee).filter_map(
                        move |(cost, additional_cost_route)| {
                            self.apply_cost_declarations(cost)
                                .map(|cost| AnnouncementCostChoice {
                                    cost,
                                    base,
                                    activation_route,
                                    activation_choice,
                                    spell_alternative,
                                    additional_cost_route,
                                })
                        },
                    )
                },
            )
            .chain(fee_bases.filter_map(move |base| {
                let cost = self.apply_cost_declarations(Card::add_mana_cost(base, fixed_fee?)?)?;
                Some(AnnouncementCostChoice {
                    cost,
                    base,
                    activation_route: ActivationCostRoute::Printed,
                    activation_choice: None,
                    spell_alternative: SpellAlternative::None,
                    additional_cost_route: independent_fee.map(|_| AdditionalCostRoute::Mana),
                })
            }))
    }
    fn cycling_zero_mana_choice(&self) -> bool {
        self.cycling_zero_mana_available
            && (self.item.x.unwrap_or(0) == 0
                || match (self.item.kind, self.item.source) {
                    (StackKind::ActivatedAbility { ability }, Some(source)) => {
                        source.card.activation_x_symbols(ability) == 0
                    }
                    _ => false,
                })
    }

    pub(super) fn activation_discounts(&self) -> power_up::ActivationDiscounts {
        let reductions = self.activation_reductions.as_deref();
        power_up::ActivationDiscounts {
            ordinary: u64::from(self.activation_discount)
                + reductions.map_or(0, |costs| costs.extra_ordinary),
            leave_one: reductions.map_or(0, |costs| costs.leave_one),
        }
    }
    pub(super) fn activation_totals(
        &self,
        choice: ActivationCostChoice,
        discounts: power_up::ActivationDiscounts,
        increase: u32,
    ) -> [Option<ManaCost>; 2] {
        let (x, snow) = match self.item.kind {
            StackKind::ActivatedAbility { ability } if !choice.route.waives_printed_mana() => {
                let definition = self.item.source.or_rollback("activation source").card;
                (
                    u64::from(self.item.x.unwrap_or(0))
                        * u64::from(definition.activation_x_symbols(ability)),
                    definition.activation_snow_cost(ability),
                )
            }
            _ => (0, 0),
        };
        // Waiving printed mana does not waive independent activation taxes.
        let increase = if matches!(self.item.kind, StackKind::ActivatedAbility { .. }) {
            u64::from(increase)
        } else {
            0
        };
        power_up::reduced_totals(choice.base, choice.reduction, discounts, x + increase, snow)
    }
    pub(super) fn untargeted_activation_totals(&self) -> [Option<ManaCost>; 2] {
        self.activation_totals(
            self.raw_activation_choice(),
            self.activation_discounts(),
            self.generic_cost_increase,
        )
    }
    pub(super) fn activation_order_costs(&self) -> Option<[ManaCost; 2]> {
        self.activation_reductions
            .as_ref()
            .and_then(|r| r.order_costs)
    }
    pub(super) fn cost_choices(&self) -> impl Iterator<Item = ManaCost> + '_ {
        let order_costs = self.activation_order_costs();
        order_costs.into_iter().flatten().chain(
            order_costs
                .is_none()
                .then(|| self.cost_options())
                .into_iter()
                .flatten(),
        )
    }
    pub(super) fn cost_options(&self) -> impl Iterator<Item = ManaCost> + '_ {
        self.cost_route_options().map(|choice| choice.cost)
    }
    pub(super) fn cast_base_cost_for_index(&self, index: usize) -> Option<ManaCost> {
        self.cost_route_options()
            .nth(index)
            .map(|choice| choice.base)
    }
    pub(super) fn additional_cost_route_for_index(
        &self,
        index: usize,
    ) -> Option<AdditionalCostRoute> {
        self.independent_additional_mana()?;
        self.cost_route_options().nth(index)?.additional_cost_route
    }
    pub(super) fn phyrexian_spell_life_for_index(&self, index: usize) -> Option<u32> {
        self.phyrexian_spell()?;
        match self.cost_route_options().nth(index)?.spell_alternative {
            SpellAlternative::Phyrexian(life) if life != 0 => Some(u32::from(life)),
            _ => None,
        }
    }
    pub(super) fn select_cost(&mut self, index: usize) {
        let choice = self
            .cost_route_options()
            .nth(index)
            .or_rollback("cost option");
        let phyrexian_life = match choice.spell_alternative {
            SpellAlternative::Phyrexian(life) if life != 0 => {
                self.add_target_life_costs(std::iter::once(u32::from(life)));
                life
            }
            _ => 0,
        };
        if let Some(cast) = &mut self.item.cast {
            cast.phyrexian_life = phyrexian_life;
            choice.spell_alternative.record(cast);
            cast.additional_cost_route = choice.additional_cost_route;
        }
        self.cost = Some(choice.cost);
        self.activation_cost_route = choice.activation_route;
        self.activation_choice = choice.activation_choice.map(Box::new);
    }
    pub(super) fn activation_route_for_index(&self, index: usize) -> ActivationCostRoute {
        if self.activation_order_costs().is_some() {
            self.activation_cost_route
        } else {
            self.cost_route_options()
                .nth(index)
                .or_rollback("cost option")
                .activation_route
        }
    }
    pub(super) fn impending_route_for_index(&self, index: usize) -> bool {
        self.item.source.is_some_and(|source| {
            self.item.cast.is_some() && source.card.impending_spec().is_some()
        }) && self
            .cost_route_options()
            .nth(index)
            .is_some_and(|choice| choice.spell_alternative == SpellAlternative::Impending)
    }
    pub(super) fn spectacle_route_for_index(&self, index: usize) -> bool {
        self.spectacle_cost.is_some()
            && self
                .cost_route_options()
                .nth(index)
                .is_some_and(|choice| choice.spell_alternative == SpellAlternative::Spectacle)
    }
    pub(super) fn raw_activation_choice(&self) -> ActivationCostChoice {
        self.activation_choice
            .as_deref()
            .copied()
            .unwrap_or_else(|| {
                self.cost_route_options()
                    .next()
                    .or_rollback("activation cost")
                    .activation_choice
                    .or_rollback("activation route")
            })
    }
    pub(super) fn needs_evidence(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .collect_evidence_cost()
            .is_some()
            && self.item.cast.is_some_and(|c| c.evidence.is_none())
    }
    pub(super) fn cost_discount_count(&self) -> Option<u32> {
        let costs = self.cast_costs.as_ref()?;
        costs
            .sacrifice_discount_count
            .or(costs.exile_discount_count)
            .or(costs.tap_discount_count)
    }
    pub(super) fn declare_cost_discount_count(&mut self, count: u32) {
        let kind = self
            .item
            .source
            .or_rollback("spell source")
            .card
            .additional_cost()
            .or_rollback("printed discount cost")
            .kind;
        let costs = self.cast_costs.get_or_insert_with(Default::default);
        match kind {
            EffectChoiceKind::SacrificeForGenericReduction
            | EffectChoiceKind::SacrificeForGenericReductionBy(_) => {
                costs.sacrifice_discount_count = Some(count)
            }
            EffectChoiceKind::ExileHandForGenericReduction(_) => {
                costs.exile_discount_count = Some(count)
            }
            EffectChoiceKind::TapForGenericReduction => costs.tap_discount_count = Some(count),
            _ => unreachable!("declared discount cost"),
        }
    }
    pub(super) fn needs_cost_discount_count(&self) -> bool {
        self.item.kind == StackKind::Spell
            && self.cost_discount_count().is_none()
            && (!self.has_x_cost() || self.item.x.is_some())
            && self
                .printed_additional_cost()
                .is_some_and(|spec| spec.kind.generic_reduction_per_card().is_some())
    }
    pub(super) fn needs_bargain(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .has_bargain()
            && self.item.cast.is_some_and(|c| c.bargain.is_none())
    }
    pub(super) fn needs_blight(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .blight()
            .is_some()
            && self.item.cast.is_some_and(|c| c.blight.is_none())
    }
    pub(super) fn needs_teamwork(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .teamwork()
            .is_some()
            && self.item.cast.is_some_and(|c| c.teamwork.is_none())
    }
    pub(super) fn needs_kicker(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .has_kicker()
            && self.item.cast.is_some_and(|c| c.kicker.is_none())
    }
    pub(super) fn needs_gift(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .gift()
            .is_some()
            && self.item.cast.is_some_and(|c| c.gift.is_none())
    }
    pub(super) fn needs_offspring(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .offspring_cost()
            .is_some()
            && self.item.cast.is_some_and(|c| c.offspring.is_none())
    }
    pub(super) fn needs_mana_cost(&self) -> bool {
        self.pay_window
            && self.cost.is_none()
            && match self.item.kind {
                StackKind::Spell | StackKind::ActivatedAbility { .. } => {
                    self.cost_options().count() > 1
                }
                StackKind::TriggeredAbility { .. }
                | StackKind::DecayedAttack
                | StackKind::SuspendTick
                | StackKind::SuspendCast
                | StackKind::ExileCounterTick { .. }
                | StackKind::ExileLandfallReturn { .. }
                | StackKind::ExileCounterCast { .. }
                | StackKind::ReboundCast
                | StackKind::GrantedMadness
                | StackKind::CopyEndStepSacrifice
                | StackKind::CopyEndStepConditionalSacrifice
                | StackKind::CasualtyCopy
                | StackKind::ConspireCopy
                | StackKind::DelayedSacrifice
                | StackKind::DelayedReturn
                | StackKind::DelayedTokenCreation { .. }
                | StackKind::DelayedManifestDread
                | StackKind::DelayedWarpExile
                | StackKind::InherentRule { .. }
                | StackKind::SiegeDefeat => false,
            }
    }
}

/// Shared only within one traversal of the same rule, source and world.
#[derive(Default)]
struct TargetPool {
    greatest_power: OnceCell<IdSet>,
    player_damage_recipients: OnceCell<std::rc::Rc<linear::IdMap<u8>>>,
    source_arrivals: OnceCell<IdSet>,
    spell_targeting_colors: OnceCell<u8>,
    // The controller and world stay fixed even when a target search
    // encounters many lands or graveyard cards before its first match.
    land_targeting_prohibited: OnceCell<bool>,
    graveyard_targeting_prohibited: OnceCell<bool>,
    linked_names: OnceCell<std::collections::HashSet<&'static str>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct TargetCandidate<'a> {
    target: Target,
    stack_item: Option<&'a SpellView>,
    pool: &'a TargetPool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct TargetSourceCharacteristics<'a> {
    text_changes: TextChanges,
    reference: ObjectRef,
    source_move: Option<&'a TriggerSourceMoveView>,
    snapshot: Option<&'a DamageFacts>,
    target_lki: Option<SourceTargetLki>,
    source_details_lki: Option<SourceDetailsLki>,
    source_combat_opponents: Option<&'a SharedVec<SourceCombatOpponent>>,
    attachment: Option<ObjectRef>,
    attachment_event_recipient: Option<ObjectRef>,
    spell: Option<Card>,
    choosing_cast_targets: bool,
    spell_mana_value: Option<u64>,
    cast_chosen_creature_type: Option<crate::cards::CreatureType>,
    chosen_x_ceiling: u64,
    source_quantities: Option<&'a SourceQuantityView>,
    source_counters: Option<&'a [SourceCounterQuantityView]>,
    event_object: Option<&'a EventObjectView>,
    cast_spell: Option<Card>,
    damaged_player: Option<Player>,
    event_player: Option<Player>,
    defending_player: Option<Player>,
    ability_origin: Option<u64>,
    acquired_link_cohort: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'a> TargetSourceCharacteristics<'a> {
    fn for_spell(reference: ObjectRef, definition: Card) -> Self {
        Self {
            text_changes: TextChanges::default(),
            reference,
            source_move: None,
            snapshot: None,
            target_lki: None,
            source_details_lki: None,
            source_combat_opponents: None,
            attachment: None,
            attachment_event_recipient: None,
            spell: Some(definition),
            choosing_cast_targets: true,
            spell_mana_value: (definition.x_symbols() == 0).then(|| definition.fixed_mana_value()),
            cast_chosen_creature_type: None,
            // Before announcing a concrete X, permit discovery of any potential target.
            chosen_x_ceiling: u64::MAX,
            source_quantities: None,
            source_counters: None,
            event_object: None,
            cast_spell: None,
            damaged_player: None,
            event_player: None,
            defending_player: None,
            ability_origin: None,
            acquired_link_cohort: None,
        }
    }
    fn initial_selection(item: &'a SpellView) -> Self {
        Self {
            choosing_cast_targets: item.kind == StackKind::Spell,
            ..Self::from_item(item)
        }
    }

    fn from_item(item: &'a SpellView) -> Self {
        let source = item
            .source
            .as_ref()
            .or_rollback("target source characteristics require an object source");
        Self {
            reference: source.object,
            text_changes: source.text_changes,
            source_move: item.source_move.as_deref(),
            snapshot: Some(&source.facts),
            target_lki: source.target_lki,
            source_details_lki: item.source_details_lki(),
            source_combat_opponents: item
                .targeting_lki
                .as_ref()
                .and_then(|facts| facts.source_combat_opponents.as_ref()),
            attachment: item.source_attachment,
            attachment_event_recipient: item
                .attachment_trigger
                .as_ref()
                .map(|event| event.recipient),
            spell: (item.kind == StackKind::Spell).then_some(source.card),
            spell_mana_value: (item.kind == StackKind::Spell).then(|| item.mana_value()),
            cast_chosen_creature_type: item.cast.and_then(|cast| cast.chosen_creature_type),
            chosen_x_ceiling: u64::from(item.x.unwrap_or(0)),
            choosing_cast_targets: false,
            source_quantities: item.source_quantity_lki.as_deref(),
            source_counters: item.source_counter_lki.as_deref().map(Vec::as_slice),
            event_object: item.event_object.as_deref(),
            cast_spell: item.cast_event.as_deref().map(|event| event.card),
            event_player: item.event_player,
            damaged_player: item.damage_event.map(|event| event.player),
            defending_player: item
                .attachment_trigger
                .as_ref()
                .map_or(item.event_player, |event| {
                    Some(event.defender.unwrap_or(item.controller.other()))
                }),
            ability_origin: item.source_ability_origin,
            acquired_link_cohort: item.linked_activation_cohort(),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    // CR 107.3f. With one required target of mana value X, choosing the
    // target also declares an otherwise unspecified X. A trigger carrying
    // an earlier choice (including zero) already has its exact restriction.
    fn unbound_trigger_mana_value(item: &SpellView, plan: TargetPlan) -> Option<TargetSpec> {
        if item.x.is_some() || !matches!(item.kind, StackKind::TriggeredAbility { .. }) {
            return None;
        }
        let (spec, base) = plan.chosen_x_exact_mana_value()?;
        (spec.min == 1 && spec.max == 1).then_some(TargetSpec::one(*base))
    }

    pub(super) fn target_spec(&self, item: &SpellView) -> TargetPlan {
        let mut plan = item
            .program()
            .map(|(plan, _)| plan)
            .unwrap_or(TargetPlan::NONE);
        if let TargetPlan::Single(mut spec) = plan
            && let TargetRule::Grouped {
                base,
                constraint: TargetGroupConstraint::TotalManaValueAtMostX,
            } = spec.rule
        {
            spec.rule = TargetRule::Grouped {
                base,
                constraint: TargetGroupConstraint::TotalManaValueAtMost(u64::from(
                    item.x.unwrap_or(0),
                )),
            };
            plan = TargetPlan::Single(spec);
        }
        if let TargetPlan::Single(mut spec) = plan
            && let Some((_, program)) = item.program()
        {
            if program.contains(&Instruction::TargetsExactlyX) {
                assert_eq!(spec.min, 0, "exact X has an explicit dynamic minimum");
                let required =
                    usize::try_from(item.x.unwrap_or(0)).capacity("X fits target capacity");
                // Exact-X templates may leave the static maximum at zero until X is chosen.
                spec.max = if spec.max == 0 {
                    required
                } else {
                    spec.max.min(required)
                };
                if let Some(total) = item.division_total() {
                    spec.max = spec.max.min(usize::try_from(total).unwrap_or(usize::MAX));
                }
            } else if let Some(Instruction::UpToTargets(value)) = program.first() {
                assert_eq!(spec.min, 0, "optional bound requires zero minimum");
                spec.max = usize::try_from(self.item_amount(*value, item)).unwrap_or(usize::MAX);
            }
            plan = TargetPlan::Single(spec);
        }
        if item.has_scaled_division() {
            if let TargetPlan::Single(mut spec) = plan {
                let total = item.division_total().map(u128::from).or_else(|| {
                    let amount = item.chosen_x_division_amount()?;
                    item.x.map(|_| self.item_amount(amount, item))
                });
                if let Some(total) = total {
                    spec.max = spec.max.min(usize::try_from(total).unwrap_or(usize::MAX));
                }
                plan = TargetPlan::Single(spec);
            } else {
                panic!("scaled division requires one homogeneous target group");
            }
        }
        if let TargetPlan::Single(mut spec) = plan {
            let ability_origin = Some(item.source_ability_origin);
            match spec.rule {
                TargetRule::LinkedExileCreature { .. } => {
                    spec.rule = TargetRule::LinkedExileCreature { ability_origin };
                    return TargetPlan::Single(spec);
                }
                TargetRule::LinkedExileCard { .. } => {
                    spec.rule = TargetRule::LinkedExileCard { ability_origin };
                    return TargetPlan::Single(spec);
                }
                _ => {}
            }
        }
        if let TargetPlan::Single(mut spec) = plan
            && let TargetRule::OtherThanEventObject { base, .. } = spec.rule
        {
            spec.rule = TargetRule::OtherThanEventObject {
                base,
                excluded: item.event_object.as_ref().map(|event| event.object),
            };
            return TargetPlan::Single(spec);
        }
        if let TargetPlan::Single(mut spec) = plan
            && let TargetRule::ManaValueExactly { base, amount, .. } = spec.rule
        {
            if let Some(initial) = Self::unbound_trigger_mana_value(item, plan) {
                return TargetPlan::Single(initial);
            }
            spec.rule = TargetRule::ManaValueExactly {
                base,
                amount,
                value: Some(u64::try_from(self.item_amount(amount, item)).unwrap_or(u64::MAX)),
            };
            return TargetPlan::Single(spec);
        }
        if let TargetPlan::Single(spec) = plan
            && matches!(
                spec.rule,
                TargetRule::ManaValueLessThanX { .. }
                    | TargetRule::PowerAtMostX { .. }
                    | TargetRule::ToughnessAtMostX { .. }
            )
        {
            return plan.bind_chosen_x_target_ceiling(item.x.unwrap_or(0));
        }
        if let TargetPlan::Single(mut spec) = plan
            && let TargetRule::ManaValueAtMost { base, amount, .. } = spec.rule
        {
            // Target legality uses the declared quantity even while the
            // payment is still reserved. Resolution reads the paid receipt.
            let declared = match amount {
                AmountValue::PaidSourceCounterQuantity(kind) => item
                    .source_counter_payment
                    .filter(|payment| payment.kind == kind)
                    .map(|payment| payment.amount),
                _ => None,
            };
            spec.rule = TargetRule::ManaValueAtMost {
                base,
                amount,
                maximum: Some(declared.unwrap_or_else(|| {
                    u64::try_from(self.item_amount(amount, item)).unwrap_or(u64::MAX)
                })),
            };
            return TargetPlan::Single(spec);
        }
        if let TargetPlan::Single(mut spec) = plan
            && matches!(spec.rule, TargetRule::GraveCreatureSourcePower { .. })
        {
            let Some(source) = item.source else {
                return plan;
            };
            let power =
                if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
                    self.stats(source.id).power
                } else {
                    source.facts.power
                };
            spec.rule = TargetRule::GraveCreatureSourcePower {
                maximum: Some(power),
            };
            TargetPlan::Single(spec)
        } else {
            plan
        }
    }

    /// Rebind target counts and numeric limits after choosing X in both the real and projected announcement.
    pub(super) fn chosen_x_target_plan(&self, a: &Announcement, x: u32) -> TargetPlan {
        let item = &a.item;
        let dynamic = item.program().is_some_and(|(plan, program)| {
            program
                .first()
                .and_then(Instruction::x_target_factor)
                .is_some()
                || matches!(
                    plan.single(),
                    Some(TargetSpec {
                        rule: TargetRule::Grouped {
                            constraint: TargetGroupConstraint::TotalManaValueAtMostX,
                            ..
                        } | TargetRule::ManaValueExactly {
                            amount: AmountValue::ChosenX,
                            ..
                        },
                        ..
                    })
                )
        });
        let plan = if dynamic
            || item.chosen_x_division_amount().is_some()
            || self.exact_x_target_group(item).is_some()
            || a.declares_target_value_x()
        {
            self.target_spec(item)
        } else {
            a.plan
        };
        plan.bind_chosen_x_target_ceiling(x)
    }

    pub(super) fn exact_x_target_group(&self, item: &SpellView) -> Option<(u16, usize)> {
        let (_, program) = item.program()?;
        let group = Self::exact_x_group_in(program)?;
        Some((group, usize::try_from(item.x.unwrap_or(0)).ok()?))
    }

    fn exact_x_group_in(program: &[Instruction]) -> Option<u16> {
        program.iter().find_map(|instruction| match instruction {
            Instruction::TargetsExactlyX => Some(0),
            Instruction::TargetGroupExactlyX(group) => Some(*group),
            _ => None,
        })
    }

    pub(super) fn exact_x_targets(&self, item: &SpellView, group: u16) -> Option<usize> {
        self.exact_x_target_group(item)
            .filter(|&(bounded, _)| bounded == group)
            .map(|(_, required)| required)
    }

    pub(super) fn exact_x_targets_fundable(
        &self,
        a: &Announcement,
        extra: Option<Target>,
        finished: bool,
    ) -> bool {
        let Some((group, required)) = self.exact_x_target_group(&a.item) else {
            return true;
        };
        let spec = match self.target_spec(&a.item).group(group) {
            Some(value) => value,
            None => return false,
        };
        if required > spec.max {
            return false;
        }
        let extra = extra.filter(|_| a.group == group);
        let count = legality_work::rows(&a.item.targets)
            .iter()
            .filter(|bound| bound.group == group)
            .count()
            + usize::from(extra.is_some());
        if count >= required || a.group > group || a.group == group && finished {
            return count == required;
        }
        self.has_remaining_group_targets(&a.item, spec.rule, group, extra, required - count)
    }

    pub(super) fn cast_creature_type_counts(
        &self,
        item: &SpellView,
        rule: TargetRule,
    ) -> [usize; crate::CREATURE_TYPES.len()] {
        let mut counts = [0; crate::CREATURE_TYPES.len()];
        self.visit_item_targets(item, rule, |target| {
            if let Target::Card(id) = target {
                let card = self.state.objects[id as usize].card;
                for index in self.granted_subtypes(id).creature_type_set(card).indices() {
                    counts[index] += 1;
                }
            }
            false
        });
        counts
    }

    pub(super) fn visit_cast_creature_type_choices(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let announcement = self.state.active_announcement();
        let (spec, base) = announcement
            .cast_creature_type_target()
            .or_rollback("creature-type target rule");
        let required = self
            .exact_x_targets(&announcement.item, 0)
            .unwrap_or(usize::from(spec.min));
        let counts =
            (required > 0).then(|| self.cast_creature_type_counts(&announcement.item, base));
        let needs_target_payment =
            required > 0 && self.announcement_requires_target_payment(announcement);
        let eligible = |kind: crate::cards::CreatureType| {
            counts
                .as_ref()
                .is_none_or(|counts| counts[kind.index()] >= required)
                && (!needs_target_payment || {
                    let proposal = announcement.with_cast_creature_type(kind);
                    proposal
                        .cost_options()
                        .filter(|cost| proposal.cost.is_none_or(|locked| locked == *cost))
                        .any(|cost| self.announcement_cost_fundable(&proposal, cost))
                })
        };
        match proposed {
            Some(Action::ChooseCreatureType { creature_type }) => {
                eligible(*creature_type)
                    && emit(Action::ChooseCreatureType {
                        creature_type: *creature_type,
                    })
            }
            Some(_) => false,
            None => crate::CREATURE_TYPES.iter().any(|name| {
                let creature_type =
                    crate::cards::CreatureType::from_name(name).or_rollback("validated taxonomy");
                eligible(creature_type) && emit(Action::ChooseCreatureType { creature_type })
            }),
        }
    }

    fn has_remaining_group_targets(
        &self,
        item: &SpellView,
        rule: TargetRule,
        group: u16,
        extra: Option<Target>,
        mut needed: usize,
    ) -> bool {
        if let TargetRule::Filtered {
            base,
            predicate: TargetPredicate::CastChosenCreatureType,
        } = rule
            && item
                .cast
                .is_some_and(|cast| cast.chosen_creature_type.is_none())
        {
            return self
                .cast_creature_type_counts(item, *base)
                .into_iter()
                .any(|count| count >= needed);
        }
        let selected = || {
            legality_work::rows(&item.targets)
                .iter()
                .filter(|bound| bound.group == group)
                .map(|bound| bound.target)
                .chain(extra)
        };
        let mut taken = IdSet::default();
        for target in selected() {
            taken.insert(linear::target(target));
        }
        let remaining = |target| !taken.contains(linear::target(target));
        if let Some(TargetGroupConstraint::TotalManaValueAtMost(budget)) = rule.group_constraint() {
            let Some(unused) = selected().try_fold(budget, |unused, target| {
                let Target::Card(id) = target else {
                    return None;
                };
                unused.checked_sub(self.object_mana_value(id))
            }) else {
                return false;
            };
            return mana_value_group_available(needed, unused, |emit| {
                self.visit_item_targets(item, rule, |target| {
                    remaining(target)
                        && matches!(target, Target::Card(id) if emit(self.object_mana_value(id)))
                })
            });
        }
        if let Some(TargetGroupConstraint::TotalPowerAtMost(limit)) = rule.group_constraint() {
            let Some(left) = selected().try_fold(i128::from(limit), |left, target| {
                let Target::Card(card) = target else {
                    return None;
                };
                left.checked_sub(self.stats(card).power)
            }) else {
                return false;
            };
            let mut powers = Vec::new();
            self.visit_item_targets(item, rule, |target| {
                if remaining(target)
                    && let Target::Card(card) = target
                {
                    powers.push(self.stats(card).power);
                }
                false
            });
            return next_power_limit(powers, needed, needed, left).is_some();
        }
        let distinct_values =
            rule.group_constraint() == Some(TargetGroupConstraint::DistinctManaValues);
        let mut values = IdSet::default();
        if distinct_values {
            for target in selected() {
                if let Target::Card(id) = target {
                    values.insert(self.object_mana_value(id));
                }
            }
        }
        self.visit_item_targets(item, rule, |target| {
            if remaining(target)
                && (!distinct_values
                    || matches!(target, Target::Card(id) if values.insert(self.object_mana_value(id))))
            {
                needed -= 1;
            }
            needed == 0
        })
    }

    // A spell will leave its origin before targets are chosen (CR601.2a/c).
    // In particular, it cannot target its own soon-to-depart graveyard card.
    pub(super) fn cast_targets_available(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
    ) -> bool {
        self.cast_definition_targets_available(
            plan,
            actor,
            source,
            self.state.objects[source.card as usize].card,
        )
    }
    pub(super) fn cast_definition_targets_available(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        definition: Card,
    ) -> bool {
        if !plan.has_targets() {
            return true;
        }
        self.with_cast_target_plans(actor, source, definition, |available| available(plan))
    }

    // Modes change the target plan and price, but move the same object to the
    // stack. Keep one projection for the entire scan, including failed modes.
    pub(super) fn any_cast_mode(
        &self,
        actor: Player,
        source: ObjectRef,
        modes: &[SpellMode],
        accept: impl Fn(usize) -> bool,
    ) -> bool {
        let card = self.state.objects[source.card as usize].card;
        self.with_cast_target_plans(actor, source, card, |available| {
            modes.iter().enumerate().any(|(index, mode)| {
                self.spell_mode_eligible(actor, source, card, index)
                    && (!mode.targets.has_targets() || available(mode.targets))
                    && accept(index)
            })
        })
    }

    fn with_cast_target_plans(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        visit: impl FnOnce(&dyn Fn(TargetPlan) -> bool) -> bool,
    ) -> bool {
        if let Some(world) = self.cast_departure(source, actor) {
            world.with_layers(|world| {
                visit(&|plan| {
                    self.cast_definition_targets_in_world(world, plan, actor, source, definition)
                })
            })
        } else {
            visit(&|plan| {
                self.cast_definition_targets_in_world(self, plan, actor, source, definition)
            })
        }
    }

    fn cast_definition_targets_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        definition: Card,
    ) -> bool {
        // Before an X declaration, the base cast check asks whether there is
        // any candidate. The scalar domain then intersects the minimum X for
        // a legal target with the affordable intervals.
        let plan = if plan.single().is_some_and(|spec| {
            matches!(
                spec.rule,
                TargetRule::ManaValueAtMost {
                    amount: AmountValue::ChosenX,
                    maximum: None,
                    ..
                } | TargetRule::ManaValueLessThanX { x: None, .. }
                    | TargetRule::PowerAtMostX { x: None, .. }
                    | TargetRule::ToughnessAtMostX { x: None, .. }
            )
        }) {
            plan.bind_chosen_x_target_ceiling(u32::MAX)
        } else if let Some((spec, base)) = plan.chosen_x_exact_mana_value()
            && matches!(spec.rule, TargetRule::ManaValueExactly { value: None, .. })
        {
            TargetPlan::Single(TargetSpec {
                rule: *base,
                ..spec
            })
        } else {
            plan
        };
        self.target_specs_available_in_world(
            world,
            plan,
            actor,
            source,
            Some(TargetSourceCharacteristics::for_spell(source, definition)),
            true,
        )
    }

    /// Preflight for a concrete X before an announcement exists. The ordinary
    /// broad preflight allows either parity until X is known.
    pub(super) fn cast_targets_at_x(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        x: u32,
    ) -> bool {
        let plan = plan.bind_chosen_x_target_value(x);
        let mut context = TargetSourceCharacteristics::for_spell(source, definition);
        context.chosen_x_ceiling = u64::from(x);
        context.spell_mana_value =
            Some(definition.fixed_mana_value() + u64::from(definition.x_symbols()) * u64::from(x));
        if let Some(world) = self.cast_departure(source, actor) {
            world.with_layers(|world| {
                self.target_specs_available_in_world(
                    world,
                    plan,
                    actor,
                    source,
                    Some(context),
                    true,
                )
            })
        } else {
            self.target_specs_available_in_world(self, plan, actor, source, Some(context), true)
        }
    }

    pub(super) fn minimum_cast_target_x(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        definition: Card,
    ) -> Option<u32> {
        let Some((spec, base)) = plan.chosen_x_target_ceiling() else {
            return Some(0);
        };
        if spec.min == 0 {
            return Some(0);
        }
        let qualification = TargetSourceCharacteristics::for_spell(source, definition);
        if let Some(world) = self.cast_departure(source, actor) {
            world.with_layers(|world| {
                self.minimum_target_x_in_world(world, *base, spec, actor, source, qualification)
            })
        } else {
            self.minimum_target_x_in_world(self, *base, spec, actor, source, qualification)
        }
    }

    // A new legal target can change the funding frontier. Share the exact
    // breakpoints between the spell, activation and target-cost paths.
    pub(super) fn target_x_bound<W: CharacteristicWorld>(
        world: &W,
        ceiling: TargetRule,
        id: CardId,
    ) -> u64 {
        match ceiling {
            TargetRule::PowerAtMostX { .. } => {
                u64::try_from(world.power(id).max(0)).unwrap_or(u64::MAX)
            }
            TargetRule::ToughnessAtMostX { .. } => u64::try_from(
                characteristic_query::CharacteristicQuery::in_world(world)
                    .stats(id)
                    .toughness
                    .max(0),
            )
            .unwrap_or(u64::MAX),
            TargetRule::ManaValueLessThanX { .. } => world.mana_value(id).saturating_add(1),
            TargetRule::ManaValueAtMost { .. } => world.mana_value(id),
            _ => unreachable!("an X-dependent target ceiling"),
        }
    }

    fn minimum_target_x_in_world<W: CharacteristicWorld>(
        &self,
        world: &W,
        rule: TargetRule,
        spec: TargetSpec,
        actor: Player,
        source: ObjectRef,
        qualification: TargetSourceCharacteristics<'_>,
    ) -> Option<u32> {
        let minimum = usize::from(spec.min);
        let mut values = Vec::new();
        self.visit_targets_in_world(world, rule, actor, source, Some(qualification), |target| {
            if let Target::Card(id) = target
                && id != source.card
                && let Ok(value) = u32::try_from(Self::target_x_bound(world, spec.rule, id))
            {
                values.push(value);
            }
            false
        });
        if rule.group_constraint() == Some(TargetGroupConstraint::DistinctManaValues) {
            linear::order(&mut values, |&v| u128::from(v));
            values.dedup();
            return values.get(minimum - 1).copied();
        }
        (values.len() >= minimum).then(|| *values.select_nth_unstable(minimum - 1).1)
    }

    pub(super) fn targets_available(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
    ) -> bool {
        self.targets_available_with(plan, actor, source, None)
    }
    pub(super) fn item_targets_available(&self, item: &SpellView, plan: TargetPlan) -> bool {
        if item.source.is_none() {
            // The supported source-less rules have no targets. Future rule
            // abilities with targets need a source-optional target query.
            return plan == TargetPlan::NONE;
        }
        if let Some((group, required)) = self.exact_x_target_group(item) {
            let Some(spec) = plan.group(group) else {
                return false;
            };
            let chosen = legality_work::rows(&item.targets)
                .iter()
                .filter(|b| b.group == group)
                .count();
            if required > spec.max
                || (required > chosen
                    && !self.has_remaining_group_targets(
                        item,
                        spec.rule,
                        group,
                        None,
                        required - chosen,
                    ))
            {
                return false;
            }
        }
        self.targets_available_with(
            plan,
            item.controller,
            item.target_source(),
            Some(TargetSourceCharacteristics::initial_selection(item)),
        )
    }
    fn targets_available_with(
        &self,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> bool {
        self.target_specs_available_in_world(self, plan, actor, source, qualification, false)
    }
    fn target_specs_available_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        plan: TargetPlan,
        actor: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
        exclude_source: bool,
    ) -> bool {
        let available = |spec: TargetSpec| {
            if spec.min == 0 {
                return true;
            }
            let constraint = spec.rule.group_constraint();
            if let Some(TargetGroupConstraint::SharesCardTypeWithGroup(first)) = constraint {
                let Some(other) = plan.group(first) else {
                    return false;
                };
                let mut kinds = 0;
                self.visit_targets_in_world(
                    world,
                    other.rule,
                    actor,
                    source,
                    qualification,
                    |target| {
                        if let Target::Card(id) = target
                            && (!exclude_source || id != source.card)
                        {
                            kinds |= world.kinds(id);
                        }
                        false
                    },
                );
                return kinds != 0
                    && self.visit_targets_in_world(
                        world,
                        spec.rule,
                        actor,
                        source,
                        qualification,
                        |target| {
                            matches!(target, Target::Card(id)
                        if (!exclude_source || id != source.card) && kinds & world.kinds(id) != 0)
                        },
                    );
            }
            if let Some(TargetGroupConstraint::TotalManaValueAtMost(budget)) = constraint {
                return mana_value_group_available(usize::from(spec.min), budget, |emit| {
                    self.visit_targets_in_world(
                        world,
                        spec.rule,
                        actor,
                        source,
                        qualification,
                        |target| {
                            matches!(target, Target::Card(id)
                            if (!exclude_source || id != source.card) && emit(world.mana_value(id)))
                        },
                    )
                });
            }
            if let Some(TargetGroupConstraint::TotalPowerAtMost(limit)) = constraint {
                let mut powers = Vec::new();
                self.visit_targets_in_world(
                    world,
                    spec.rule,
                    actor,
                    source,
                    qualification,
                    |target| {
                        if let Target::Card(card) = target
                            && (!exclude_source || card != source.card)
                        {
                            powers.push(world.power(card));
                        }
                        false
                    },
                );
                return next_power_limit(
                    powers,
                    usize::from(spec.min),
                    spec.max,
                    i128::from(limit),
                )
                .is_some();
            }
            if constraint == Some(TargetGroupConstraint::OptionalOtherThanEarlierGroups) {
                return false;
            }
            let mut count = [0usize; 2];
            let mut seen_kinds = 0u16;
            let mut seen_creature_types = [subtypes::CreatureTypeSet::default(); 2];
            let mut seen_names = std::collections::BTreeSet::new();
            let mut seen_values = IdSet::default();
            self.visit_targets_in_world(world, spec.rule, actor, source, qualification, |target| {
                if exclude_source && target == Target::Card(source.card) {
                    return false;
                }
                if constraint == Some(TargetGroupConstraint::DistinctManaValues) {
                    if let Target::Card(id) = target {
                        seen_values.insert(world.mana_value(id));
                    }
                    return seen_values.len() >= usize::from(spec.min);
                }
                if constraint == Some(TargetGroupConstraint::DistinctNames) {
                    let Target::Card(id) = target else {
                        return false;
                    };
                    let name = crate::card_names::comparison_key(world.name(id));
                    seen_names.insert(name);
                    return seen_names.len() >= usize::from(spec.min);
                }
                if constraint == Some(TargetGroupConstraint::SharedCreatureType) {
                    let Target::Card(id) = target else {
                        return false;
                    };
                    let object = world.object(id);
                    let seen = match object.zone {
                        Zone::Battlefield => &mut seen_creature_types[0],
                        Zone::Graveyard => &mut seen_creature_types[1],
                        _ => return false,
                    };
                    let types = world.subtypes(id).creature_type_set(object.card);
                    let available = seen.intersects(types);
                    seen.union(types);
                    return available;
                }
                if let Some(mask) = constraint.and_then(TargetGroupConstraint::shared_type_mask) {
                    let Target::Card(id) = target else {
                        return false;
                    };
                    let kinds = world.kinds(id) & mask;
                    let available = seen_kinds & kinds != 0;
                    seen_kinds |= kinds;
                    return available;
                }
                let distinct = constraint == Some(TargetGroupConstraint::DifferentControllers);
                let same_controller = constraint == Some(TargetGroupConstraint::SameController);
                let bucket = if matches!(constraint, Some(TargetGroupConstraint::OtherThanGroup(_)))
                {
                    0
                } else if constraint.is_some() {
                    let Target::Card(id) = target else {
                        return false;
                    };
                    let object = world.object(id);
                    if distinct || same_controller {
                        object.controller.index()
                    } else {
                        object.owner.index()
                    }
                } else {
                    0
                };
                count[bucket] += 1;
                if distinct {
                    spec.min <= 1 || spec.min <= 2 && count[0] > 0 && count[1] > 0
                } else {
                    count[bucket] >= usize::from(spec.min)
                }
            })
        };
        match plan {
            TargetPlan::Single(spec) => available(spec),
            TargetPlan::Random(rule) => available(TargetSpec::one(rule)),
            TargetPlan::Groups(groups)
                if groups.first().is_some_and(|spec| {
                    spec.rule.group_constraint() == Some(TargetGroupConstraint::DistinctOccurrences)
                }) =>
            {
                let rule = groups[0].rule;
                assert!(
                    groups
                        .iter()
                        .all(|spec| { spec.rule == rule && spec.max == usize::from(spec.min) }),
                    "distinct target occurrences must share a rule and have fixed counts"
                );
                let needed: usize = groups.iter().map(|spec| usize::from(spec.min)).sum();
                let mut remaining = needed;
                needed == 0
                    || self.visit_targets_in_world(
                        world,
                        rule,
                        actor,
                        source,
                        qualification,
                        |target| {
                            if !exclude_source || target != Target::Card(source.card) {
                                remaining -= 1;
                            }
                            remaining == 0
                        },
                    )
            }
            TargetPlan::Groups(groups) => {
                groups.iter().copied().all(available)
                    && disjoint_target_pools(groups, &[], |rule, emit| {
                        self.visit_targets_in_world(
                            world,
                            rule,
                            actor,
                            source,
                            qualification,
                            |target| {
                                (!exclude_source || target != Target::Card(source.card))
                                    && emit(target)
                            },
                        )
                    })
                    .iter()
                    .all(|pair| pair.fits(None))
            }
        }
    }

    pub(super) fn disjoint_announcement_pools(&self, a: &Announcement) -> Vec<DisjointTargets> {
        let TargetPlan::Groups(groups) = a.plan else {
            return Vec::new();
        };
        disjoint_target_pools(groups, &a.item.targets, |rule, emit| {
            self.visit_item_targets(&a.item, rule, emit)
        })
    }

    fn group_power(&self, chosen: &[BoundTarget], group: u16) -> i128 {
        let query = self.characteristic_query();
        chosen
            .iter()
            .filter(|bound| bound.group == group)
            .map(|bound| {
                let Target::Card(card) = bound.target else {
                    unreachable!("power budget needs card targets")
                };
                query.stats(card).power
            })
            .try_fold(0i128, i128::checked_add)
            .capacity("target power total exhausted")
    }

    pub(super) fn target_power_remaining(&self, a: &Announcement) -> Option<i128> {
        let TargetGroupConstraint::TotalPowerAtMost(limit) = a.spec.rule.group_constraint()? else {
            return None;
        };
        Some(i128::from(limit).saturating_sub(self.group_power(&a.item.targets, a.group)))
    }

    /// Make one price threshold and one set of exclusions for the current
    /// announcement. For an exact quota, any unused slot works once the
    /// remaining pool can supply that many distinct targets. A power or mana
    /// budget additionally requires that the cheapest completion fits.
    pub(super) fn next_targets<'a>(
        &'a self,
        a: &'a Announcement,
        count: usize,
        taken: &'a IdSet,
        remaining_power: Option<i128>,
    ) -> Option<impl Fn(Target) -> bool + 'a> {
        let constraint = a.spec.rule.group_constraint();
        let exact = self.exact_x_targets(&a.item, a.group);
        let minimum = exact
            .unwrap_or(usize::from(a.spec.min))
            .saturating_sub(count);
        let maximum = exact
            .unwrap_or(a.spec.max)
            .min(a.spec.max)
            .saturating_sub(count);
        if maximum == 0 || minimum > maximum {
            return None;
        }
        let remaining =
            if let Some(TargetGroupConstraint::TotalManaValueAtMost(budget)) = constraint {
                let mut left = i128::from(budget);
                for bound in legality_work::rows(&a.item.targets)
                    .iter()
                    .filter(|b| b.group == a.group)
                {
                    let Target::Card(card) = bound.target else {
                        return None;
                    };
                    left = left.checked_sub(i128::from(self.object_mana_value(card)))?;
                }
                Some(left)
            } else {
                remaining_power
            };
        if (exact.is_none() || remaining.is_none())
            && !self.exact_x_targets_fundable(a, None, false)
        {
            return None;
        }
        let query = self.characteristic_query();
        let score = move |id| {
            if remaining_power.is_some() {
                query.stats(id).power
            } else {
                i128::from(self.object_mana_value(id))
            }
        };
        let limit = if let Some(left) = remaining {
            if minimum <= 1 && remaining_power.is_none() {
                Some(left)
            } else {
                let mut scores = Vec::new();
                self.visit_item_targets(&a.item, a.spec.rule, |target| {
                    if let Target::Card(id) = target
                        && !taken.contains(linear::target(target))
                    {
                        scores.push(score(id));
                    }
                    false
                });
                Some(next_power_limit(scores, minimum, maximum, left)?)
            }
        } else {
            None
        };
        let partners = self.target_partners(&a.item, a.spec, count);
        // Inspect the *legal* partner pool once. A type represented only by
        // an untargetable permanent cannot support a first choice.
        let partner_kinds = if let TargetPlan::Groups(groups) = a.plan {
            groups
                .iter()
                .skip(usize::from(a.group) + 1)
                .find(|spec| {
                    spec.rule.group_constraint()
                        == Some(TargetGroupConstraint::SharesCardTypeWithGroup(a.group))
                })
                .map(|spec| {
                    let mut kinds = 0;
                    self.visit_item_targets(&a.item, spec.rule, |target| {
                        if let Target::Card(id) = target {
                            kinds |= self.current_kinds(id);
                        }
                        false
                    });
                    kinds
                })
        } else {
            None
        };
        let mut distinct_values = IdSet::default();
        let mut excluded = IdSet::default();
        let mut distinct_names = std::collections::BTreeSet::new();
        for bound in legality_work::rows(&a.item.targets) {
            match constraint {
                Some(
                    TargetGroupConstraint::DistinctManaValues
                    | TargetGroupConstraint::DistinctNames,
                ) if bound.group == a.group && self.same_target_object(*bound) => {
                    let Target::Card(id) = bound.target else {
                        return None;
                    };
                    if constraint == Some(TargetGroupConstraint::DistinctManaValues) {
                        distinct_values.insert(self.object_mana_value(id));
                    } else {
                        distinct_names
                            .extend(linear::name_keys(CharacteristicWorld::name(self, id)));
                    }
                }
                Some(TargetGroupConstraint::OptionalOtherThanEarlierGroups)
                    if bound.group < a.group && self.same_target_object(*bound) =>
                {
                    excluded.insert(linear::target(bound.target));
                }
                Some(TargetGroupConstraint::DistinctOccurrences)
                    if bound.group != a.group && self.same_target_object(*bound) =>
                {
                    excluded.insert(linear::target(bound.target));
                }
                Some(TargetGroupConstraint::OtherThanGroup(g))
                    if bound.group == g && self.same_target_object(*bound) =>
                {
                    excluded.insert(linear::target(bound.target));
                }
                _ => {}
            }
        }
        Some(move |target| {
            let key = linear::target(target);
            if taken.contains(key)
                || excluded.contains(key)
                || partners.as_ref().is_some_and(|p| !p.contains(key))
                || partner_kinds.is_some_and(|kinds|
                    !matches!(target, Target::Card(id) if self.current_kinds(id) & kinds != 0))
            {
                return false;
            }
            if let Some(cap) = limit {
                return matches!(target,Target::Card(id) if score(id)<=cap);
            }
            match constraint {
                None
                | Some(
                    TargetGroupConstraint::OptionalOtherThanEarlierGroups
                    | TargetGroupConstraint::DistinctOccurrences
                    | TargetGroupConstraint::OtherThanGroup(_)
                    | TargetGroupConstraint::DistinctCardTypeSlots
                    | TargetGroupConstraint::DistinctColorSlots,
                ) => true,
                Some(TargetGroupConstraint::DistinctManaValues) => {
                    matches!(target,Target::Card(id) if !distinct_values.contains(self.object_mana_value(id)))
                }
                Some(TargetGroupConstraint::DistinctNames) => {
                    let Target::Card(id) = target else {
                        return false;
                    };
                    let name = CharacteristicWorld::name(self, id);
                    !name.is_empty()
                        && !linear::name_keys(name).any(|key| distinct_names.contains(key))
                }
                _ => self.target_group_compatible(a.spec.rule, a.group, &a.item.targets, target),
            }
        })
    }

    /// A separate target may depend on this player's identity even after
    /// the first target becomes illegal. A new incarnation must not supply it.
    fn target_group_controller(
        &self,
        chosen: &[BoundTarget],
        group: u16,
        item: Option<&SpellView>,
    ) -> Option<Player> {
        let first = chosen.iter().find(|bound| bound.group == group)?;
        match first.target {
            Target::Player(player) => Some(player),
            Target::Card(id)
                if self.same_target_object(*first)
                    && matches!(
                        self.state.objects[id as usize].zone,
                        Zone::Battlefield | Zone::PhasedOut
                    ) =>
            {
                Some(self.state.objects[id as usize].controller)
            }
            Target::Card(_) => item?.departed_controller(first.object?),
            Target::Stack(_) | Target::Spell(_) => None,
        }
    }

    /// Graveyard identity is its owner's player, never the battlefield controller.
    /// Bindings already own exact incarnations; this relationship adds no state.
    pub(super) fn target_group_compatible(
        &self,
        rule: TargetRule,
        group: u16,
        chosen: &[BoundTarget],
        target: Target,
    ) -> bool {
        let Some(constraint) = rule.group_constraint() else {
            return true;
        };
        legality_work::charge(chosen.len());
        if let TargetGroupConstraint::TotalPowerAtMost(maximum) = constraint {
            let Target::Card(card) = target else {
                return false;
            };
            let mut total = self.group_power(chosen, group);
            if !chosen
                .iter()
                .any(|b| b.group == group && b.target == target)
            {
                total = total
                    .checked_add(self.stats(card).power)
                    .capacity("target power total exhausted");
            }
            return total <= i128::from(maximum);
        }
        if let TargetGroupConstraint::TotalManaValueAtMost(maximum) = constraint {
            let mut total = 0u128;
            for bound in chosen.iter().filter(|b| b.group == group) {
                let Target::Card(id) = bound.target else {
                    return false;
                };
                total += u128::from(self.object_mana_value(id));
            }
            if !chosen
                .iter()
                .any(|b| b.group == group && b.target == target)
            {
                let Target::Card(id) = target else {
                    return false;
                };
                total += u128::from(self.object_mana_value(id));
            }
            return total <= u128::from(maximum);
        }
        if matches!(
            constraint,
            TargetGroupConstraint::DistinctCardTypeSlots
                | TargetGroupConstraint::DistinctColorSlots
        ) {
            let Target::Card(id) = target else {
                return false;
            };
            if self
                .state
                .objects
                .get(id as usize)
                .is_none_or(|o| o.zone != Zone::Graveyard)
            {
                return false;
            }
            let mut masks = Vec::new();
            for bound in chosen.iter().filter(|b| b.group == group) {
                let Target::Card(other) = bound.target else {
                    return false;
                };
                if other == id
                    || !self.same_target_object(*bound)
                    || self.state.objects[other as usize].zone != Zone::Graveyard
                {
                    return false;
                }
                masks.push(match self.target_slot_mask(rule, Target::Card(other)) {
                    Some(value) => value,
                    None => return false,
                });
            }
            masks.push(match self.target_slot_mask(rule, target) {
                Some(value) => value,
                None => return false,
            });
            return card_type_assignment::distinct_type_assignment(&masks);
        }
        if constraint == TargetGroupConstraint::OptionalOtherThanEarlierGroups {
            return chosen.iter().all(|bound| {
                bound.group >= group || bound.target != target || !self.same_target_object(*bound)
            });
        }
        if constraint == TargetGroupConstraint::DistinctOccurrences {
            return chosen.iter().all(|bound| {
                bound.group == group || bound.target != target || !self.same_target_object(*bound)
            });
        }
        if let TargetGroupConstraint::OtherThanGroup(first) = constraint {
            return chosen.iter().all(|bound| {
                bound.group != first || bound.target != target || !self.same_target_object(*bound)
            });
        }
        let Target::Card(id) = target else {
            return false;
        };
        let Some(object) = self.state.objects.get(id as usize) else {
            return false;
        };
        match constraint {
            TargetGroupConstraint::OtherThanGroup(_) | TargetGroupConstraint::OptionalOtherThanEarlierGroups
                | TargetGroupConstraint::DistinctOccurrences
                | TargetGroupConstraint::TotalManaValueAtMost(_)
                | TargetGroupConstraint::TotalPowerAtMost(_)
                | TargetGroupConstraint::DistinctCardTypeSlots
                | TargetGroupConstraint::DistinctColorSlots => unreachable!(),
            TargetGroupConstraint::TotalManaValueAtMostX => false,
            TargetGroupConstraint::SharesCardTypeWithGroup(first_group) => object.zone == Zone::Battlefield
                && chosen.iter().find(|b| b.group == first_group).is_some_and(|b| {
                    matches!(b.target, Target::Card(other) if self.same_target_object(*b)
                        && self.on_battlefield(other) && self.current_kinds(other) & self.current_kinds(id) != 0)
                }),
            TargetGroupConstraint::ControllerOfPlayerGroup(first_group) => object.zone == Zone::Battlefield
                && self.target_group_controller(chosen, first_group, None) == Some(object.controller),
            TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(first_group) => object.zone == Zone::Graveyard
                && chosen.iter().find(|b| b.group == first_group).is_some_and(|b| matches!(b.target, Target::Player(player) if object.owner == player)),
            TargetGroupConstraint::AttachedToGroup(first_group) => object.zone == Zone::Battlefield
                && chosen.iter().find(|b| b.group == first_group).is_some_and(|b| {
                    self.same_target_object(*b) && object.attached_to == b.object
                }),
            TargetGroupConstraint::DistinctManaValues => {
                let value = self.object_mana_value(id);
                chosen.iter().filter(|bound| bound.group == group && bound.target != target && self.same_target_object(**bound))
                    .all(|bound| matches!(bound.target, Target::Card(other) if self.object_mana_value(other) != value))
            }
            TargetGroupConstraint::DistinctNames => {
                let name = CharacteristicWorld::name(self, id);
                !name.is_empty() && chosen.iter()
                    .filter(|bound| bound.group == group && bound.target != target && self.same_target_object(**bound))
                    .all(|bound| matches!(bound.target, Target::Card(other)
                        if !crate::card_names::same_name(name, CharacteristicWorld::name(self, other))))
            }
            TargetGroupConstraint::SameGraveyard => object.zone == Zone::Graveyard && chosen.iter().filter(|b| b.group == group).all(|b| {
                matches!(b.target, Target::Card(other) if self.state.objects.get(other as usize).is_some_and(|o| o.owner == object.owner))
            }),
            TargetGroupConstraint::SharedCreatureType => matches!(object.zone, Zone::Battlefield | Zone::Graveyard)
                && chosen.iter().filter(|bound| bound.group == group).all(|bound| {
                    matches!(bound.target, Target::Card(other)
                        if self.same_target_object(*bound)
                            && self.share_creature_type(id, other))
                }),
            shared @ (TargetGroupConstraint::SharedCardType | TargetGroupConstraint::SharedPermanentType) => {
                let mask = shared.shared_type_mask().or_rollback("shared target type mask");
                let kinds = self.current_kinds(id) & mask;
                object.zone == Zone::Battlefield && chosen.iter().filter(|b| b.group == group).all(|b| {
                    matches!(b.target, Target::Card(other) if self.same_target_object(*b)
                        && self.on_battlefield(other) && self.current_kinds(other) & kinds != 0)
                })
            },
            TargetGroupConstraint::DifferentControllers => object.zone == Zone::Battlefield && chosen.iter().filter(|b| b.group == group).all(|b| {
                matches!(b.target, Target::Card(other) if self.state.objects.get(other as usize).is_some_and(|o| o.controller != object.controller))
            }),
            TargetGroupConstraint::SameController => self.on_battlefield(id)
                && chosen.iter().filter(|b| b.group == group).all(|b| {
                    // Only the surviving exact incarnations still form a group.
                    matches!(b.target, Target::Card(other) if !self.same_target_object(*b)
                        || !self.on_battlefield(other)
                        || self.state.objects[other as usize].controller == object.controller)
                }),
        }
    }

    pub(super) fn bind_announced_target(&mut self, target: Target, slot: Option<u16>) {
        let mut bound = self.bind_target(target);
        let item = &self.state.active_announcement().item;
        if let Target::Card(id) = target
            && item.x.is_none()
            && matches!(item.kind, StackKind::TriggeredAbility { .. })
            && let Some((plan, _)) = item.program()
            && Self::unbound_trigger_mana_value(item, plan).is_some()
        {
            let x = u32::try_from(self.object_mana_value(id)).capacity("trigger target mana value");
            self.state.active_announcement_mut().item.x = Some(x);
        }
        let item = self.state.active_announcement().item.clone();
        self.target_becomes_bound(&item, bound);
        let announcement = self.state.active_announcement_mut();
        bound.group = announcement.group;
        if let Some(slot) = slot {
            let selected = announcement.item.targets.len();
            announcement
                .item
                .target_type_slots
                .get_or_insert_with(|| Box::new(legality_work::table(0, selected)))
                .push(slot);
        } else if let Some(slots) = &mut announcement.item.target_type_slots {
            slots.push(0);
        }
        announcement.item.targets.push(bound);
        if announcement
            .item
            .targets
            .iter()
            .filter(|bound| bound.group == announcement.group)
            .count()
            == announcement.spec.max
        {
            self.finish_target_group();
        }
    }

    pub(super) fn target_slot_mask(&self, rule: TargetRule, target: Target) -> Option<u16> {
        let Target::Card(id) = target else {
            return None;
        };
        match rule.group_constraint() {
            Some(TargetGroupConstraint::DistinctCardTypeSlots) => Some(self.current_kinds(id)),
            Some(TargetGroupConstraint::DistinctColorSlots) => Some(u16::from(self.colors(id))),
            _ => None,
        }
    }

    pub(super) fn target_fits_assigned_slot(
        &self,
        item: &SpellView,
        index: usize,
        rule: TargetRule,
        target: Target,
    ) -> Option<bool> {
        let mask = self.target_slot_mask(rule, target)?;
        Some(
            item.target_type_slots
                .as_ref()
                .and_then(|slots| slots.get(index))
                .is_some_and(|&slot| mask & slot != 0),
        )
    }

    fn target_creature_types(&self, id: CardId) -> subtypes::CreatureTypeSet {
        self.granted_subtypes(id)
            .creature_type_set(self.state.objects[id as usize].card)
    }

    fn share_creature_type(&self, first: CardId, second: CardId) -> bool {
        self.state.objects[first as usize].zone == self.state.objects[second as usize].zone
            && self
                .target_creature_types(first)
                .intersects(self.target_creature_types(second))
    }

    pub(super) fn capture_target_types_departure(&mut self, before: &ObjectView) {
        if !matches!(before.zone, Zone::Battlefield | Zone::Graveyard) {
            return;
        }
        fn remember(
            mut item: &mut SpellView,
            before: &ObjectView,
            facts: &mut Option<TargetTypeLki>,
        ) {
            loop {
                if item
                    .targets
                    .iter()
                    .any(|bound| bound.object == Some(before.reference))
                    && item.target_type_lki(before.reference).is_none()
                    && (item.needs_target_relation_lki(TargetGroupConstraint::SharedCreatureType)
                        || before.zone == Zone::Battlefield
                            && item.reads_target_relation(|constraint| {
                                matches!(
                                    constraint,
                                    TargetGroupConstraint::SharedCardType
                                        | TargetGroupConstraint::SharesCardTypeWithGroup(_)
                                        | TargetGroupConstraint::SharedPermanentType
                                )
                            }))
                {
                    let facts = *facts.get_or_insert_with(|| TargetTypeLki {
                        kinds: before.kinds,
                        creature_types: before.granted_subtypes.creature_type_set(before.card),
                    });
                    item.targeting_lki
                        .get_or_insert_default()
                        .target_types
                        .push((before.reference, facts));
                }
                let Some(event) = &mut item.copy_event else {
                    break;
                };
                item = &mut event.spell;
            }
        }
        let mut facts = None;
        let mut remember = |item: &mut SpellView| remember(item, before, &mut facts);
        self.state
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
            .for_each(&mut remember);
        if let Some(data) = &mut self.state.stack_copy_data {
            data.visit_owned_packets(&mut remember);
        }
        if let Some(data) = &mut self.state.replacements {
            data.visit_owned_packets(&mut remember);
        }
        if let Some(data) = self
            .state
            .entry_batch
            .as_mut()
            .and_then(|batch| batch.replacement_resume.as_deref_mut())
        {
            data.visit_owned_packets(&mut remember);
        }
    }

    /// Index compatible first picks in one traversal. A shared type needs
    /// another card in its zone. A controller or graveyard must supply the full minimum.
    pub(super) fn target_partners(
        &self,
        item: &SpellView,
        spec: TargetSpec,
        count: usize,
    ) -> Option<IdSet> {
        if count != 0 || spec.min < 2 {
            return None;
        }
        use TargetGroupConstraint::{
            SameController, SameGraveyard, SharedCardType, SharedCreatureType, SharedPermanentType,
        };
        let constraint = spec.rule.group_constraint()?;
        if !matches!(
            constraint,
            SharedCreatureType
                | SharedCardType
                | SharedPermanentType
                | SameController
                | SameGraveyard
        ) {
            return None;
        }
        let mut supported = IdSet::default();
        let mut by_player = [Vec::new(), Vec::new()];
        let mut first = Vec::<Option<CardId>>::new();
        self.visit_item_targets(item, spec.rule, |target| {
            let Target::Card(id) = target else {
                return false;
            };
            let object = &self.state.objects[id as usize];
            let mut record = |key: usize| {
                legality_work::grow_with(&mut first, key + 1, || None);
                match first[key] {
                    Some(previous) if previous != id => {
                        supported.insert(linear::target(Target::Card(previous)));
                        supported.insert(linear::target(target));
                    }
                    None => first[key] = Some(id),
                    _ => {}
                }
            };
            match constraint {
                SharedCreatureType => {
                    let zone = match object.zone {
                        Zone::Battlefield => 0,
                        Zone::Graveyard => 1,
                        _ => return false,
                    };
                    for kind in self.target_creature_types(id).indices() {
                        record(2 * kind + zone);
                    }
                }
                shared @ (SharedCardType | SharedPermanentType) => {
                    let mask = shared
                        .shared_type_mask()
                        .or_rollback("shared target type mask");
                    let mut kinds = self.current_kinds(id) & mask;
                    while kinds != 0 {
                        record(kinds.trailing_zeros() as usize);
                        kinds &= kinds - 1;
                    }
                }
                SameController => by_player[object.controller.index()].push(target),
                SameGraveyard => by_player[object.owner.index()].push(target),
                _ => unreachable!(),
            }
            false
        });
        for cohort in by_player {
            if cohort.len() >= usize::from(spec.min) {
                for &target in legality_work::rows(&cohort) {
                    supported.insert(linear::target(target));
                }
            }
        }
        Some(supported)
    }

    pub(super) fn resolution_target_relations_hold(
        &self,
        item: &SpellView,
        mut bound: BoundTarget,
        plan: TargetPlan,
        recheck_dependencies: bool,
    ) -> bool {
        // Index the first member of each earlier group once. Each dependency
        // must strictly decrease the group number.
        let mut first = None;
        while let Some(TargetGroupConstraint::AttachedToGroup(parent)) = plan
            .group(bound.group)
            .and_then(|g| g.rule.group_constraint())
        {
            let Target::Card(id) = bound.target else {
                return false;
            };
            if !self.same_target_object(bound) || !self.on_battlefield(id) {
                return false;
            }
            let rows = first.get_or_insert_with(|| {
                let mut rows = Vec::new();
                for &row in legality_work::rows(&item.targets) {
                    let group = usize::from(row.group);
                    legality_work::grow_with(&mut rows, group + 1, || None);
                    rows[group].get_or_insert(row);
                }
                rows
            });
            let Some(&Some(other)) = rows.get(usize::from(parent)) else {
                return false;
            };
            if !self.same_target_object(other)
                || self.state.objects[id as usize].attached_to != other.object
            {
                return false;
            }
            if !recheck_dependencies {
                return true;
            }
            if other.group >= bound.group
                || !plan
                    .group(other.group)
                    .is_some_and(|g| self.item_target_matches(item, g.rule, other.target))
            {
                return false;
            }
            bound = other;
        }
        let Some(group) = plan.group(bound.group) else {
            return true;
        };
        let Some(constraint) = group.rule.group_constraint() else {
            return true;
        };
        if matches!(
            constraint,
            TargetGroupConstraint::DistinctNames
                | TargetGroupConstraint::DistinctManaValues
                | TargetGroupConstraint::SameController
        ) {
            return self.same_target_object(bound)
                && self.target_group_compatible(
                    group.rule,
                    bound.group,
                    &item.targets,
                    bound.target,
                );
        }
        if matches!(
            constraint,
            TargetGroupConstraint::DistinctCardTypeSlots
                | TargetGroupConstraint::DistinctColorSlots
        ) {
            let Some(index) = legality_work::rows(&item.targets)
                .iter()
                .position(|target| *target == bound)
            else {
                return false;
            };
            return self.same_target_object(bound)
                && self.target_fits_assigned_slot(item, index, group.rule, bound.target)
                    == Some(true);
        }
        let partner = match constraint {
            TargetGroupConstraint::SharesCardTypeWithGroup(group) => Some(group),
            _ => None,
        };
        if let Some(mask) = constraint.shared_type_mask().or(partner.map(|_| u16::MAX)) {
            let Target::Card(id) = bound.target else {
                return false;
            };
            let kinds = self.current_kinds(id) & mask;
            let mut others = legality_work::rows(&item.targets)
                .iter()
                .filter(|other| {
                    other.group == partner.unwrap_or(bound.group)
                        && (partner.is_some() || other.target != bound.target)
                })
                .peekable();
            if partner.is_some() && others.peek().is_none() {
                return false;
            }
            return others.all(|other| {
                let Target::Card(other_id) = other.target else {
                    return false;
                };
                let other_kinds =
                    if self.same_target_object(*other) && self.on_battlefield(other_id) {
                        Some(self.current_kinds(other_id))
                    } else {
                        other
                            .object
                            .and_then(|object| item.target_type_lki(object))
                            .map(|facts| facts.kinds)
                    };
                other_kinds.is_some_and(|other| kinds & other != 0)
            });
        }
        if constraint == TargetGroupConstraint::SharedCreatureType {
            let Target::Card(id) = bound.target else {
                return false;
            };
            let first = self.target_creature_types(id);
            let zone = self.state.objects[id as usize].zone;
            return legality_work::rows(&item.targets)
                .iter()
                .filter(|other| other.group == bound.group && other.target != bound.target)
                .all(|other| {
                    let Target::Card(other_id) = other.target else {
                        return false;
                    };
                    let second = if self.same_target_object(*other)
                        && self.state.objects[other_id as usize].zone == zone
                    {
                        Some(self.target_creature_types(other_id))
                    } else {
                        other
                            .object
                            .and_then(|object| item.target_type_lki(object))
                            .map(|facts| facts.creature_types)
                    };
                    second.is_some_and(|types| first.intersects(types))
                });
        }
        if let TargetGroupConstraint::ControllerOfPlayerGroup(first_group) = constraint {
            let Target::Card(id) = bound.target else {
                return false;
            };
            return self.same_target_object(bound)
                && self.on_battlefield(id)
                && self.target_group_controller(
                    legality_work::rows(&item.targets),
                    first_group,
                    Some(item),
                ) == Some(self.state.objects[id as usize].controller);
        }
        if matches!(
            constraint,
            TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(_)
        ) {
            return self.target_group_compatible(
                group.rule,
                bound.group,
                &item.targets,
                bound.target,
            );
        }
        if constraint != TargetGroupConstraint::DifferentControllers {
            return true;
        }
        let Target::Card(id) = bound.target else {
            return false;
        };
        let controller = self.state.objects[id as usize].controller;
        legality_work::rows(&item.targets)
            .iter()
            .filter(|other| other.group == bound.group && other.target != bound.target)
            .all(|other| {
                let Target::Card(other_id) = other.target else {
                    return false;
                };
                let other_controller =
                    if self.same_target_object(*other) && self.on_battlefield(other_id) {
                        Some(self.state.objects[other_id as usize].controller)
                    } else {
                        other
                            .object
                            .and_then(|object| item.departed_controller(object))
                    };
                other_controller.is_some_and(|other| other != controller)
            })
    }

    pub(super) fn retain_resolution_target_budgets(&self, item: &mut SpellView, plan: TargetPlan) {
        let failed: Vec<_> = item
            .targets
            .iter()
            .enumerate()
            .filter_map(|(index, bound)| {
                // Slots stay in announcement order. Compute each surviving
                // group's budget once, after stale bindings have been removed.
                if index > 0 && item.targets[index - 1].group == bound.group {
                    return None;
                }
                let maximum = match plan.group(bound.group)?.rule.group_constraint()? {
                    TargetGroupConstraint::TotalPowerAtMost(maximum) => {
                        return (self.group_power(&item.targets, bound.group)
                            > i128::from(maximum))
                        .then_some(bound.group);
                    }
                    TargetGroupConstraint::TotalManaValueAtMost(maximum) => maximum,
                    _ => return None,
                };
                let total: u128 = item
                    .targets
                    .iter()
                    .filter(|b| b.group == bound.group)
                    .map(|b| match b.target {
                        Target::Card(id) => u128::from(self.object_mana_value(id)),
                        _ => u128::MAX,
                    })
                    .fold(0u128, u128::saturating_add);
                (total > u128::from(maximum)).then_some(bound.group)
            })
            .collect();
        if !failed.is_empty() {
            item.targets.retain(|b| !failed.contains(&b.group));
        }
    }
    pub(super) fn choose_mana_cost(&mut self, index: u16) {
        let a = self.state.active_announcement_mut();
        if let Some(totals) = a
            .activation_reductions
            .as_mut()
            .and_then(|r| r.order_costs.take())
        {
            a.total_cost = Some(totals[usize::from(index)]);
            self.state.pending = Pending::Targets {
                player: a.item.controller,
            };
            self.finish_announcement();
        } else {
            a.select_cost(index as usize);
            self.continue_announcement_choices(false);
        }
    }

    pub(super) fn choose_mode(&mut self, mode: u16) {
        let item = &self.state.active_announcement().item;
        if matches!(item.mode_count_and_limit(usize::from(mode)), Some((0, _))) {
            // CR700.2b/603.3c: choosing no modes removes the triggered ability.
            if !self.state.announcing.take().is_some_and(|a| a.trigger) {
                transaction::abort("missing trigger announcement");
            }
            self.continue_trigger_order();
            return;
        }
        let faces_dilemma = !item.is_copy
            && match item.kind {
                StackKind::Spell => item
                    .source
                    .and_then(|source| source.card.selected_mode_count(mode))
                    .is_some_and(|count| count > 0),
                StackKind::ActivatedAbility { .. } | StackKind::TriggeredAbility { .. } => true,
                _ => false,
            };
        let dilemma_player = item.controller;
        if matches!(item.kind, StackKind::TriggeredAbility { .. })
            && let Some(key) = modal_history::key(item)
        {
            self.record_modal_choice(key, mode);
        }
        let announcement = self.state.active_announcement_mut();
        announcement.item.mode = Some(mode);
        // Its chosen mode is now fixed, including on copies. A new reflexive or
        // delayed ability created on resolution has its own modal bound.
        announcement.item.modal_choice_limit = None;
        announcement.group = 0;
        // A trigger may already carry the entering spell's X. Bind the selected
        // mode's target count and restrictions before offering its first target.
        let plan = self.target_spec(&self.state.active_announcement().item);
        self.state.active_announcement_mut().plan = plan;
        if faces_dilemma {
            self.face_dilemma(dilemma_player);
        }
        self.continue_announcement_choices(false);
    }

    pub(super) fn mode_targets_available(
        &self,
        item: &SpellView,
        index: usize,
        mode: &SpellMode,
    ) -> bool {
        // A spell or activation may still have to announce X after its mode.
        // A triggered ability has no such declaration; an absent X is zero.
        if item.kind == StackKind::Spell
            && item.x.is_none()
            && (mode.targets.has_chosen_x_target_value()
                || item
                    .source
                    .is_some_and(|s| self.protection_depends_on_x(s.card)))
        {
            let Some(source) = item.source else {
                return false;
            };
            return self.cast_definition_targets_available(
                mode.targets,
                item.controller,
                source.object,
                source.card,
            );
        }
        if item.x.is_none() && !matches!(item.kind, StackKind::TriggeredAbility { .. })
            || mode.targets == TargetPlan::NONE
        {
            return self.item_targets_available(item, mode.targets);
        }
        let needs_bound_rule = mode.targets.single().is_some_and(|spec| {
            spec.min > 0
                && matches!(
                    spec.rule,
                    TargetRule::Grouped {
                        constraint: TargetGroupConstraint::TotalManaValueAtMostX,
                        ..
                    } | TargetRule::ManaValueAtMost { maximum: None, .. }
                        | TargetRule::ManaValueExactly { value: None, .. }
                        | TargetRule::ManaValueLessThanX { x: None, .. }
                        | TargetRule::PowerAtMostX { x: None, .. }
                        | TargetRule::ToughnessAtMostX { x: None, .. }
                )
        });
        if !needs_bound_rule && Self::exact_x_group_in(mode.program).is_none() {
            return self.item_targets_available(item, mode.targets);
        }
        let mut selected = item.clone();
        selected.mode = Some(u16::try_from(index).capacity("mode index"));
        self.item_targets_available(&selected, self.target_spec(&selected))
    }

    /// CR 700.17: one event for the choice, even when the chosen mode packet
    /// contains several modes. It occurs during announcement, before payment.
    fn face_dilemma(&mut self, player: Player) {
        self.state.players[player.index()].dilemmas_faced_this_turn += 1;
        for (source, grant) in self.indexed_trigger_sources(&self.state.cast_sources) {
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                let TriggerCondition::FaceDilemma(relation) = ability.condition.event() else {
                    continue;
                };
                let related = relation.matches(source.controller, player);
                if related && self.queue_trigger_from(&source, index, grant.map(Box::new)) {
                    self.state.pending_trigger_mut().event_player = Some(player);
                }
            }
        }
    }

    pub(super) fn continue_announcement_choices(&mut self, needs_mode: bool) {
        self.freeze_library_entry_counter_choice();
        let a = self.state.active_announcement();
        let player = a.item.controller;
        // CR601.2b announces the mode before a hybrid equivalent. Both
        // declarations precede targets, mana abilities and payment.
        if a.needs_behold_type() {
            self.state.pending = Pending::BeholdType { player };
        } else if a.needs_behold() {
            self.state.pending = Pending::CastBehold { player };
        } else if a.needs_blight() {
            self.state.pending = Pending::BlightIntent { player };
        } else if a.needs_teamwork() {
            self.state.pending = Pending::TeamworkIntent { player };
        } else if needs_mode || a.item.modes().is_some() && a.item.mode.is_none() {
            self.state.pending = Pending::Modes { player };
        } else if a.pay_window
            && a.item.source_counter_cost().is_some()
            && a.item.source_counter_mana_x().is_none()
            && a.item.source_counter_payment.is_none()
        {
            self.state.pending = Pending::SourceCounterAmount { player };
        } else if a.pay_window && a.has_x_cost() && a.item.x.is_none() {
            self.state.pending = Pending::X { player };
        } else if a.needs_offspring() {
            self.state.pending = Pending::Offspring { player };
        } else if a.needs_evidence() {
            self.state.pending = Pending::EvidenceIntent { player };
        } else if a.needs_bargain() {
            self.state.pending = Pending::Bargain { player };
        } else if self.needs_library_entry_counter_choice(&a.item) {
            self.state.pending = Pending::LibraryCastPermission { player };
        } else if a.needs_kicker() {
            self.state.pending = Pending::Kicker { player };
        } else if a.needs_waterbend_cost() {
            self.state.pending = Pending::WaterbendCost { player };
        } else if a.needs_gift() {
            self.state.pending = Pending::Gift { player };
        } else if a.needs_mana_cost() {
            self.state.pending = if a.item.kind == StackKind::Spell {
                Pending::SpellCost { player }
            } else {
                Pending::ActivationCost { player }
            };
        } else if a.needs_cost_discount_count() || a.needs_casualty_x() {
            self.state.pending = Pending::X { player };
        } else if a.needs_cast_creature_type() {
            self.state.pending = Pending::CastCreatureTypeChoice { player };
        } else if a.additional_cost().is_some_and(forage::is_forage_cost) && a.forage.is_none() {
            self.state.pending = Pending::ForageMethod { player };
        } else if a
            .conspire
            .as_ref()
            .is_some_and(|rows| rows.iter().any(|r| !r.declared))
        {
            self.state.pending = Pending::Conspire { player };
        } else if a
            .casualty
            .as_ref()
            .is_some_and(|rows| rows.iter().any(|row| !row.declared))
        {
            self.state.pending = Pending::Casualty { player };
        } else if a.pay_window
            && a.item.cast.is_some_and(|c| c.method.is_harmonize())
            && a.harmonizer.is_none()
        {
            self.state.pending = Pending::Harmonize { player };
        } else {
            if self.begin_defiler_choices() {
                return;
            }
            self.capture_announcement_division();
            let improvise =
                convoke::item_cost_potential(self, &self.state.active_announcement().item);
            if delve::item_potential(self, &self.state.active_announcement().item) {
                self.state
                    .active_announcement_mut()
                    .add_cast_cost_clause(CastCostClause::Mana);
            }
            self.state
                .active_announcement_mut()
                .initialize_cast_costs(improvise);
            self.state.pending = Pending::Targets { player };
            self.advance_target_groups();
        }
    }

    pub(super) fn finish_target_group(&mut self) {
        self.state.active_announcement_mut().group += 1;
        self.advance_target_groups();
    }

    /// Use the same source, protection, zone and target checks as the player
    /// menu. Only a committed announcement may advance the random stream.
    fn sample_legal_target(&mut self, item: &SpellView, rule: TargetRule) -> Option<Target> {
        let mut candidates = Vec::new();
        self.visit_item_targets(item, rule, |target| {
            candidates.push(target);
            false
        });
        match candidates.len() {
            0 => None,
            1 => Some(candidates[0]),
            count => Some(candidates[self.state.rng.below(count as u64) as usize]),
        }
    }

    fn advance_target_groups(&mut self) {
        loop {
            let announcement = self.state.active_announcement();
            let Some(mut spec) = announcement.plan.group(announcement.group) else {
                self.finish_announcement();
                return;
            };
            let item = &announcement.item;
            if let Some(required) = self.exact_x_targets(item, announcement.group) {
                assert_eq!(spec.min, 0, "exact X has an explicit dynamic minimum");
                spec.max = required;
            }
            if let TargetPlan::Random(rule) = announcement.plan {
                let item = item.clone();
                let target = self
                    .sample_legal_target(&item, rule)
                    .or_rollback("random target for a legal announcement");
                self.state.active_announcement_mut().spec = spec;
                self.bind_announced_target(target, None);
                return;
            }
            if spec.max > 0 && self.visit_item_targets(item, spec.rule, |_| true) {
                let player = item.controller;
                self.state.active_announcement_mut().spec = spec;
                self.state.pending = Pending::Targets { player };
                return;
            }
            assert_eq!(spec.min, 0, "validated group completion");
            self.state.active_announcement_mut().group += 1;
        }
    }

    pub(super) fn bind_target(&self, target: Target) -> BoundTarget {
        BoundTarget {
            group: 0,
            target,
            object: match target {
                Target::Player(_) => None,
                Target::Stack(id) => self
                    .stack_items_for_targets()
                    .find(|item| item.id == id)
                    .filter(|item| item.kind == StackKind::Spell)
                    .and_then(|item| item.source)
                    .filter(|source| {
                        source.id == source.object.card
                            && self.object_ref(source.id) == source.object
                            && self.state.objects[source.id as usize].zone == Zone::Stack
                    })
                    .map(|source| source.object),
                Target::Card(id) | Target::Spell(id) => Some(self.object_ref(id)),
            },
        }
    }

    fn ability_source_controller<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> Option<Player> {
        let source = qualification.map_or(source, |q| q.reference);
        if self.state.objects.get(source.card as usize).is_some()
            && world.reference(source.card) == source
            && world.object(source.card).zone != Zone::PhasedOut
        {
            let current = world.object(source.card);
            (matches!(current.zone, Zone::Battlefield | Zone::Stack)
                || current.zone == Zone::Command && current.card.is_emblem())
            .then_some(current.controller)
        } else {
            qualification.and_then(|q| {
                q.target_lki.map(|facts| facts.controller).or_else(|| {
                    q.snapshot.and_then(|facts| {
                        (facts.battlefield || facts.card.is_emblem()).then_some(facts.controller)
                    })
                })
            })
        }
    }

    fn source_restriction_blocks<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
        controller: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
        pool: &TargetPool,
    ) -> bool {
        use crate::cards::StaticAbilityFragment::{
            CannotBeTargetedByOpposingAbilities, CannotBeTargetedByOpposingArtifactAbilities,
            CannotBeTargetedByOpposingSourcesWithoutColor,
            CannotBeTargetedByOpposingSpellsOfColors, CannotBeTargetedBySourcesWithoutColor,
        };
        let object = world.object(id);
        if object.zone != Zone::Battlefield {
            return false;
        }
        // Cast proposals carry the proposed face and stack items carry the actual face.
        // Preflight of an activation has no spell, even if its source also has a spell on the stack.
        let opposing_spell =
            controller != object.controller && qualification.is_some_and(|q| q.spell.is_some());
        let restrictions = || {
            world
                .recipe(id)
                .definition
                .static_fragments()
                .filter(|fragment| {
                    matches!(
                        fragment,
                        CannotBeTargetedByOpposingAbilities
                            | CannotBeTargetedByOpposingArtifactAbilities
                            | CannotBeTargetedByOpposingSourcesWithoutColor(_)
                            | CannotBeTargetedBySourcesWithoutColor(_)
                    ) || opposing_spell
                        && matches!(fragment, CannotBeTargetedByOpposingSpellsOfColors(_))
                })
        };
        if restrictions().next().is_none() {
            return false;
        }
        let qualification = self.target_source_context(source, qualification);
        let spell = qualification.is_some_and(|q| q.spell.is_some());
        let opposing_controller = if spell {
            Some(controller)
        } else {
            self.ability_source_controller(world, source, qualification)
        };
        let ability = qualification.is_some_and(|q| q.snapshot.is_some() && q.spell.is_none());
        let qualities = std::cell::OnceCell::new();
        let source_qualities =
            || self.target_source_qualities(world, controller, source, qualification);
        let opposing_source = opposing_controller.is_some_and(|actor| actor != object.controller);
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        restrictions().any(|fragment| {
            let blocks = match *fragment {
                CannotBeTargetedByOpposingAbilities => ability && controller != object.controller,
                CannotBeTargetedByOpposingSpellsOfColors(mask) => {
                    // Share one color read with any turn-wide targeting prohibition.
                    *pool
                        .spell_targeting_colors
                        .get_or_init(|| source_qualities().map_or(0, |(colors, _)| colors))
                        & object.text_changes.colors(mask)
                        != 0
                }
                CannotBeTargetedByOpposingArtifactAbilities if ability && opposing_source => {
                    qualities
                        .get_or_init(source_qualities)
                        .is_some_and(|(_, kinds)| kinds & 16 != 0)
                }
                CannotBeTargetedByOpposingSourcesWithoutColor(color)
                | CannotBeTargetedBySourcesWithoutColor(color)
                    if (spell || ability)
                        && (opposing_source
                            || matches!(fragment, CannotBeTargetedBySourcesWithoutColor(_))) =>
                {
                    qualities
                        .get_or_init(source_qualities)
                        .is_some_and(|(colors, _)| {
                            colors & (1 << object.text_changes.color(color).index()) == 0
                        })
                }
                _ => false,
            };
            blocks
                && query.continuous_fragment_available(id, |candidate| {
                    std::ptr::eq(candidate, fragment)
                })
        })
    }

    fn player_hexproof_blocks<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
        controller: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> bool {
        if player == controller {
            return false;
        }
        let protected_colors = self.state.players[player.index()].hexproof_colors_until_end_turn;
        let has_hexproof = self.player_has_hexproof(world, player)
            || protected_colors != 0
                && self
                    .target_source_qualities(world, controller, source, qualification)
                    .is_some_and(|(colors, _)| protected_colors & colors != 0);
        has_hexproof
            && !self.state.players[controller.index()].ignore_opposing_player_and_creature_hexproof
            && !world.ignores_opposing_hexproof(controller)
    }

    /// Only qualified recipients inspect source facts; ordinary targets keep their fast path.
    fn qualified_hexproof_blocks<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
        controller: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
        keywords: Keywords,
    ) -> bool {
        let object = world.object(id);
        if object.zone != Zone::Battlefield || object.controller == controller {
            return false;
        }
        let monocolored = keywords.contains(Keywords::HEXPROOF_MONOCOLORED);
        let multicolored = keywords.contains(Keywords::HEXPROOF_MULTICOLORED);
        let instants = keywords.contains(Keywords::HEXPROOF_INSTANTS);
        let planeswalkers = keywords.contains(Keywords::HEXPROOF_PLANESWALKERS);
        let hexproof_colors = keywords.hexproof_colors()
            | if keywords.contains(Keywords::HEXPROOF_OWN_COLORS) {
                world.colors(id)
            } else {
                0
            };
        if !monocolored && !multicolored && !instants && !planeswalkers && hexproof_colors == 0 {
            return false;
        }
        let Some((colors, kinds)) =
            self.target_source_qualities(world, controller, source, qualification)
        else {
            return false;
        };
        (monocolored && colors.count_ones() == 1)
            || (multicolored && colors.count_ones() >= 2)
            || (instants && Card::kinds_are_instant(kinds))
            || (planeswalkers && kinds & 64 != 0)
            || hexproof_colors & colors != 0
    }

    pub(super) fn item_target_matches(
        &self,
        item: &SpellView,
        rule: TargetRule,
        target: Target,
    ) -> bool {
        target != Target::Stack(item.id)
            && self.target_matches_in_world(
                self,
                rule,
                item.controller,
                item.target_source(),
                target,
                Some(TargetSourceCharacteristics::from_item(item)),
            )
            && self.paid_cost_target_matches(item, target)
    }

    fn paid_cost_target_matches(&self, item: &SpellView, target: Target) -> bool {
        item.paid_additional_cost
            .as_ref()
            .and_then(|cost| cost.total_mana_value)
            .is_none_or(|maximum| {
                matches!(target, Target::Card(id) if self.object_mana_value(id) <= maximum)
            })
    }

    pub(super) fn activation_target_matches(
        &self,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        target: Target,
    ) -> bool {
        self.target_matches_in_world(self, rule, controller, source, target, None)
    }
    pub(super) fn cast_target_matches(
        &self,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        definition: Card,
        target: Target,
    ) -> bool {
        let qualification = Some(TargetSourceCharacteristics::for_spell(source, definition));
        if let Some(world) = self.cast_departure(source, controller) {
            world.with_layers(|world| {
                let rule = self.live_mana_value_target_rule(world, rule, source, controller);
                self.target_matches_in_world(world, rule, controller, source, target, qualification)
            })
        } else {
            let rule = self.live_mana_value_target_rule(self, rule, source, controller);
            self.target_matches_in_world(self, rule, controller, source, target, qualification)
        }
    }

    // A live stat is available before a spell has a stack item. Read it in
    // the same world that supplies the potential targets.
    fn live_mana_value_target_rule<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        source: ObjectRef,
        controller: Player,
    ) -> TargetRule {
        if let TargetRule::ManaValueAtMost {
            base,
            amount: AmountValue::Stat(value),
            maximum: None,
        } = rule
        {
            let maximum = self
                .stat_value_in_world(world, value, source, controller)
                .max(0);
            TargetRule::ManaValueAtMost {
                base,
                amount: AmountValue::Stat(value),
                maximum: Some(u64::try_from(maximum).unwrap_or(u64::MAX)),
            }
        } else {
            rule
        }
    }

    fn target_source_context<'a>(
        &'a self,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'a>>,
    ) -> Option<TargetSourceCharacteristics<'a>> {
        qualification.or_else(|| {
            self.state
                .stack
                .iter()
                .chain(&self.state.pending_triggers)
                .chain(&self.state.ordering_triggers)
                .chain(self.state.announcing.iter().map(|a| &a.item))
                .chain(self.state.resolving.iter().map(|r| &r.item))
                .find(|item| {
                    item.source
                        .is_some_and(|identity| identity.object == source)
                })
                .map(TargetSourceCharacteristics::from_item)
        })
    }

    fn target_source_subtypes<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        controller: Player,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> Option<(Card, GrantedSubtypes)> {
        let qualification = self.target_source_context(source, qualification);
        let source = qualification.map_or(source, |q| q.reference);
        let snapshot = qualification.and_then(|q| q.snapshot);
        if let Some(spell) = qualification.and_then(|q| q.spell) {
            let base =
                snapshot.map_or_else(GrantedSubtypes::default, |facts| facts.granted_subtypes);
            let subtypes = if self.state.objects.get(source.card as usize).is_some()
                && world.reference(source.card) == source
            {
                if self.state.objects[source.card as usize].zone == Zone::Stack
                    && world.object(source.card).zone == Zone::Stack
                    && self.effective_spell_card(source.card) == spell
                {
                    world.subtypes(source.card)
                } else {
                    subtypes::spell_subtypes(world, controller, spell, base)
                }
            } else {
                base
            };
            Some((spell, subtypes))
        } else if self.state.objects.get(source.card as usize).is_some()
            && world.reference(source.card) == source
            && world.object(source.card).zone != Zone::PhasedOut
        {
            Some((world.definition(source.card), world.subtypes(source.card)))
        } else {
            snapshot.map(|facts| (facts.card, facts.granted_subtypes))
        }
    }

    fn target_source_value<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> Option<u64> {
        let qualification = self.target_source_context(source, qualification);
        if let Some(q) = qualification
            && q.spell.is_some()
        {
            return q.spell_mana_value;
        }
        let source = qualification.map_or(source, |q| q.reference);
        if self.state.objects.get(source.card as usize).is_some()
            && world.reference(source.card) == source
            && world.object(source.card).zone != Zone::PhasedOut
        {
            Some(world.source_mana_value(source.card))
        } else {
            qualification.and_then(|q| {
                q.source_details_lki
                    .map(|last| last.mana_value)
                    .or_else(|| q.snapshot.map(|facts| facts.source_mana_value))
            })
        }
    }
    fn target_source_qualities<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> Option<(u8, u16)> {
        let qualification = self.target_source_context(source, qualification);
        let source = qualification.map_or(source, |q| q.reference);
        if let Some(definition) = qualification.and_then(|q| q.spell) {
            // Preflight uses the chosen face before the proposed spell is on the stack.
            if self.state.objects.get(source.card as usize).is_some()
                && world.reference(source.card) == source
                && world.object(source.card).zone == Zone::Stack
                && self.effective_spell_card(source.card) == definition
            {
                Some((world.colors(source.card), world.kinds(source.card)))
            } else {
                let kinds = self.spell_face_kinds(source, definition);
                Some((
                    definition.colors(),
                    characteristic_layers::add_nonland_permanent_artifact(world, controller, kinds),
                ))
            }
        } else if self.state.objects.get(source.card as usize).is_some()
            && world.reference(source.card) == source
            && world.object(source.card).zone != Zone::PhasedOut
        {
            Some((world.colors(source.card), world.kinds(source.card)))
        } else {
            qualification.and_then(|q| {
                q.target_lki
                    .map(|facts| (facts.colors, facts.kinds))
                    .or_else(|| {
                        q.snapshot
                            .map(|snapshot| (snapshot.colors(), snapshot.kinds))
                    })
            })
        }
    }
    fn target_source_name<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> &'static str {
        let qualification = self.target_source_context(source, qualification);
        let source = qualification.map_or(source, |q| q.reference);
        let current = self.state.objects.get(source.card as usize).is_some()
            && world.reference(source.card) == source;
        if let Some(definition) = qualification.and_then(|q| q.spell) {
            if current
                && world.object(source.card).zone == Zone::Stack
                && self.effective_spell_card(source.card) == definition
            {
                world.name(source.card)
            } else {
                definition.name()
            }
        } else if current && world.object(source.card).zone != Zone::PhasedOut {
            world.name(source.card)
        } else {
            qualification
                .and_then(|q| {
                    q.source_details_lki
                        .map(|last| last.name)
                        .or_else(|| q.snapshot.map(|snapshot| snapshot.name))
                })
                .unwrap_or_default()
        }
    }

    fn target_matches_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        target: Target,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> bool {
        self.target_candidate_matches(
            world,
            rule,
            controller,
            source,
            TargetCandidate {
                target,
                stack_item: None,
                pool: &TargetPool::default(),
            },
            qualification,
        )
    }

    /// The stack traversal already holds the corresponding spell or
    /// ability. Reuse it across all predicates of this target rule.
    fn target_candidate_matches<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        candidate: TargetCandidate<'_>,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> bool {
        let target = candidate.target;
        let lookup = |id: CardId| {
            self.state
                .objects
                .get(id as usize)
                .map(|_| world.object(id))
        };
        if let Target::Card(id) = target
            && let Some(spell) = qualification.filter(|source| source.spell.is_some())
            && let Some(roles) = &self.state.roles
        {
            let protected = controller.other();
            let colors = roles.opponent_spell_targeting_colors_this_turn[protected.index()];
            if colors != 0
                && lookup(id).is_some_and(|object| {
                    object.zone == Zone::Battlefield && object.controller == protected
                })
                && *candidate.pool.spell_targeting_colors.get_or_init(|| {
                    self.target_source_qualities(world, controller, source, Some(spell))
                        .map_or(0, |(source_colors, _)| source_colors)
                }) & colors
                    != 0
            {
                return false;
            }
        }
        if let Target::Card(id) = target
            && lookup(id).is_some_and(|object| {
                object.zone == Zone::Battlefield
                    || object.zone == Zone::Graveyard && object.is_card()
            })
            && world.kinds(id) & 2 != 0
            && *candidate.pool.land_targeting_prohibited.get_or_init(|| {
                cast_origins::has_fragment(world, controller.other(), |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::OpponentLandTargetingProhibited
                    )
                })
            })
        {
            return false;
        }
        if matches!(target, Target::Card(id) if lookup(id).is_some_and(|object| object.zone == Zone::Graveyard && object.is_card()))
            && *candidate
                .pool
                .graveyard_targeting_prohibited
                .get_or_init(|| {
                    world.static_sources().iter().any(|&provider| {
                        let is_prohibition = |fragment: &StaticAbilityFragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::GraveyardCardsCannotBeTargeted
                            )
                        };
                        let object = world.object(provider);
                        object.zone == Zone::Battlefield
                            && world
                                .definition(provider)
                                .static_fragments()
                                .any(is_prohibition)
                            && characteristic_query::CharacteristicQuery::in_world(world)
                                .continuous_fragment_available(provider, is_prohibition)
                    })
                })
        {
            return false;
        }
        linear::evaluate(
            rule,
            |rule| match rule {
                TargetRule::Union(rules) => linear::Term::Any(rules),
                TargetRule::Filtered { base, .. }
                | TargetRule::Grouped { base, .. }
                | TargetRule::OtherThanEventObject { base, .. }
                | TargetRule::ManaValueExactly { base, .. }
                | TargetRule::PowerAtMostX { base, .. }
                | TargetRule::ToughnessAtMostX { base, .. }
                | TargetRule::ManaValueLessThanX { base, .. }
                | TargetRule::ManaValueAtMost { base, .. } => linear::Term::Refine(*base),
                _ => linear::Term::Leaf,
            },
            |rule| self.target_clause(world, rule, controller, source, candidate, qualification),
        )
    }

    fn greatest_power_targets<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
    ) -> IdSet {
        #[cfg(feature = "test-support")]
        GREATEST_POWER_TARGET_WALKS.set(GREATEST_POWER_TARGET_WALKS.get() + 1);
        let query =
            characteristic_query::CharacteristicQuery::in_world(world).with_stat_provider_index();
        let mut greatest = None;
        let mut tied = Vec::new();
        legality_work::charge(self.state.objects.len());
        for index in 0..self.state.objects.len() {
            let id = index as CardId;
            let object = world.object(id);
            if object.zone != Zone::Battlefield
                || object.controller != controller
                || query.kinds(id) & 1 == 0
            {
                continue;
            }
            let power = query.stats(id).power;
            if greatest.is_none_or(|current| power > current) {
                greatest = Some(power);
                tied.clear();
            }
            if greatest == Some(power) {
                tied.push(id);
            }
        }
        IdSet::cards(&tied)
    }

    fn stack_candidate(
        &self,
        known: Option<&SpellView>,
        mut matches: impl FnMut(&SpellView) -> bool,
    ) -> bool {
        if let Some(item) = known {
            matches(item)
        } else {
            self.stack_items_for_targets().any(matches)
        }
    }

    fn target_candidate_mana_value<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        target: Target,
        stack_item: Option<&SpellView>,
    ) -> Option<u64> {
        match target {
            Target::Card(id) => self
                .state
                .objects
                .get(id as usize)
                .map(|_| world.mana_value(id)),
            Target::Player(_) => None,
            Target::Spell(_) | Target::Stack(_) => {
                let mut value = None;
                self.stack_candidate(stack_item, |item| {
                    let matches = match target {
                        Target::Spell(card) => item.source.is_some_and(|source| source.id == card),
                        Target::Stack(id) => item.id == id,
                        _ => unreachable!("a stack target"),
                    };
                    if item.kind == StackKind::Spell && matches {
                        value = Some(item.mana_value());
                        true
                    } else {
                        false
                    }
                });
                value
            }
        }
    }

    /// Evaluate just the characteristic or state predicate for a member of
    /// a non-targeted group. No shroud, protection or targeting restrictions.
    pub(super) fn filter_permanent_group(
        &self,
        item: &SpellView,
        ids: &mut Vec<CardId>,
        predicates: &'static [TargetPredicate],
    ) {
        let query = self.characteristic_query();
        let pool = TargetPool::default();
        let source = item.source.or_rollback("group effect has a source").object;
        // A resolving ability can have sacrificed its source for the cost.
        // Sample its signed power once, including last-known power.
        let source_power = std::cell::LazyCell::new(|| self.signed_source_power(item));
        ids.retain(|&id| {
            predicates.iter().all(|predicate| {
                if *predicate == TargetPredicate::PowerLessThanSourcePower {
                    return query.stats(id).power < *source_power;
                }
                self.target_clause(
                    &query,
                    TargetRule::Filtered {
                        base: &TargetRule::Any,
                        predicate,
                    },
                    item.controller,
                    source,
                    TargetCandidate {
                        target: Target::Card(id),
                        stack_item: None,
                        pool: &pool,
                    },
                    None,
                )
            })
        });
    }

    /// Blocking is not targeting. Use the live characteristic predicates
    /// without testing shroud, hexproof, or other targeting prohibitions.
    pub(super) fn forbidden_blocker_matches(
        &self,
        attacker: CardId,
        blocker: CardId,
        predicates: &'static [TargetPredicate],
    ) -> bool {
        let query = self.characteristic_query();
        let pool = TargetPool::default();
        predicates.iter().all(|predicate| {
            self.target_clause(
                &query,
                TargetRule::Filtered {
                    base: &TargetRule::Any,
                    predicate,
                },
                self.state.objects[attacker as usize].controller,
                self.object_ref(attacker),
                TargetCandidate {
                    target: Target::Card(blocker),
                    stack_item: None,
                    pool: &pool,
                },
                None,
            )
        })
    }

    fn target_clause<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        candidate: TargetCandidate<'_>,
        qualification: Option<TargetSourceCharacteristics<'_>>,
    ) -> bool {
        let TargetCandidate {
            target,
            stack_item,
            pool,
        } = candidate;
        let lookup = |id: CardId| {
            self.state
                .objects
                .get(id as usize)
                .map(|_| world.object(id))
        };
        let characteristics = || characteristic_query::CharacteristicQuery::in_world(world);
        let words =
            || qualification.map_or_else(|| self.text_at(source), |facts| facts.text_changes);
        let has_subtype = |id, subtype| world.subtypes(id).has(world.definition(id), subtype);
        match rule {
            TargetRule::Union(_) => unreachable!(),
            TargetRule::OtherThanEventObject { excluded, .. } => {
                let Some(excluded) = excluded else {
                    return false;
                };
                let target_ref = match target {
                    Target::Card(id) | Target::Spell(id) => {
                        if lookup(id).is_none() {
                            return false;
                        }
                        Some(world.reference(id))
                    }
                    Target::Player(_) => None,
                    Target::Stack(_) => self.bind_target(target).object,
                };
                return target_ref.is_none_or(|target_ref| {
                    target_ref != excluded
                        && qualification
                            .and_then(|q| q.event_object)
                            .filter(|event| event.object == excluded)
                            .is_none_or(|event| {
                                !event.graveyard_objects().any(|card| card == target_ref)
                            })
                });
            }
            TargetRule::ManaValueExactly { value, .. } => {
                return value.is_some_and(|value| {
                    self.target_candidate_mana_value(world, target, stack_item) == Some(value)
                });
            }
            TargetRule::PowerAtMostX { x, .. } => {
                return x.is_some_and(|x| matches!(target, Target::Card(id) if lookup(id).is_some_and(|_| world.power(id) <= i128::from(x))));
            }
            TargetRule::ToughnessAtMostX { x, .. } => {
                let x = x
                    .map(u64::from)
                    .or_else(|| qualification.map(|facts| facts.chosen_x_ceiling));
                return x.is_some_and(|x| {
                    matches!(target, Target::Card(id)
                        if lookup(id).is_some_and(|_| characteristics().stats(id).toughness <= i128::from(x)))
                });
            }
            TargetRule::ManaValueLessThanX { x, .. } => {
                return x.is_some_and(|x| matches!(target, Target::Card(id) if lookup(id).is_some_and(|_| world.mana_value(id) < u64::from(x))));
            }
            TargetRule::ManaValueAtMost {
                amount, maximum, ..
            } => {
                // Grouped target plans retain borrowed specs. Resolve their
                // numeric ceiling in the same item context as the bound target.
                let maximum = maximum.or_else(|| match amount {
                    AmountValue::Fixed(amount) => Some(u64::from(amount)),
                    AmountValue::ChosenX => qualification.map(|facts| facts.chosen_x_ceiling),
                    _ => None,
                });
                return maximum.is_some_and(|maximum| {
                    self.target_candidate_mana_value(world, target, stack_item)
                        .is_some_and(|value| value <= maximum)
                });
            }
            TargetRule::SpellNamedByLinkedExile => {
                if !matches!(target, Target::Stack(_) | Target::Spell(_)) {
                    return false;
                }
                // Build this set once for the whole stack traversal. An activation
                // retains its original source and link even after a sacrifice.
                let names = pool.linked_names.get_or_init(|| {
                    let origin = qualification
                        .map_or_else(|| self.copy_ability_origin(source), |q| q.ability_origin);
                    let cohort = qualification.and_then(|q| q.acquired_link_cohort);
                    let mut names = std::collections::HashSet::new();
                    for object in self.face_up_linked_cards(world, source, origin, cohort) {
                        let card = world.definition(object.card);
                        let name = world.name(object.card);
                        if name == card.name()
                            && let Some(halves) = outside_names::names(card)
                        {
                            names.extend(halves.iter().flat_map(|name| linear::name_keys(name)));
                        } else {
                            names.extend(linear::name_keys(name));
                        }
                    }
                    names
                });
                return !names.is_empty()
                    && self.stack_candidate(stack_item, |item| {
                        let Some(spell) = item.source else {
                            return false;
                        };
                        item.kind == StackKind::Spell
                            && spell.object != source
                            && match target {
                                Target::Stack(serial) => item.id == serial,
                                Target::Spell(id) => spell.id == id,
                                _ => false,
                            }
                            && linear::name_keys(spell.card.name()).any(|key| names.contains(key))
                    });
            }
            TargetRule::LinkedExileCreature { ability_origin }
            | TargetRule::LinkedExileCard { ability_origin } => {
                return matches!(target,Target::Card(id) if lookup(id).is_some_and(|o|
                                    o.zone==Zone::Exile && o.is_card()
                                    && (!matches!(rule, TargetRule::LinkedExileCreature { .. }) || world.kinds(id) & 1 != 0)
                && self.any_exile_link(world.reference(id),Some(source), |link|
                    link.ability_origin==ability_origin.or_else(||qualification.map(|q|q.ability_origin)).unwrap_or_else(||self.copy_ability_origin(source))
                    && link.acquired_link_cohort==qualification.and_then(|source|source.acquired_link_cohort)
                )));
            }
            TargetRule::CreatureExiledUntilSourceLeaves => {
                let origin = qualification
                    .map_or_else(|| self.copy_ability_origin(source), |q| q.ability_origin);
                return matches!(target, Target::Card(id) if lookup(id).is_some_and(|card|
                    card.zone == Zone::Exile && card.is_card() && world.kinds(id) & 1 != 0
                ) && self.state.exile_links.iter().any(|link| link.source == source && link.ability_origin == origin && link.exiled == world.reference(id)));
            }
            TargetRule::FaceUpExiledCard { owner } => {
                return matches!(target, Target::Card(id) if lookup(id).is_some_and(|object|
                    object.zone == Zone::Exile
                        && object.is_card()
                        && !self.exiled_face_down(world.reference(id))
                        && match owner {
                            CastRelation::Any => true,
                            CastRelation::You => object.owner == controller,
                            CastRelation::Opponent => object.owner != controller,
                        }
                ));
            }
            TargetRule::OwnedExileWithFlashback => {
                return matches!(target, Target::Card(id) if lookup(id).is_some_and(|o|
                    self.owned_exile_with_flashback(controller, world.reference(id), o)));
            }
            TargetRule::ExileWithWarp => {
                return matches!(target, Target::Card(id) if lookup(id).is_some_and(|o|
                    o.zone == Zone::Exile && o.is_card()
                    && !self.exiled_face_down(world.reference(id))
                    && o.card.warp_spec().is_some()));
            }
            TargetRule::GraveCreatureEnteredThisTurn => {
                return matches!(target, Target::Card(id) if lookup(id).is_some_and(|o|
                    o.zone == Zone::Graveyard && o.is_card() && o.card.is_creature()
                    && self.graveyard_entry_this_turn(self.object_ref(id))));
            }
            TargetRule::GraveCreatureSourcePower { maximum } => {
                let Target::Card(id) = target else {
                    return false;
                };
                return lookup(id).is_some_and(|o| {
                    o.zone == Zone::Graveyard
                        && o.is_card()
                        && o.owner == controller
                        && o.card.is_creature()
                        && maximum.is_some_and(|max| i128::from(o.card.fixed_mana_value()) <= max)
                });
            }
            TargetRule::GraveCreaturePower {
                excluded_subtype,
                maximum,
            } => {
                let Target::Card(id) = target else {
                    return false;
                };
                return lookup(id).is_some_and(|object| {
                    object.zone == Zone::Graveyard
                        && object.is_card()
                        && object.owner == controller
                        && object.card.is_creature()
                        && !has_subtype(id, excluded_subtype)
                        && self.object_ref(id) != source
                        && maximum
                            .is_some_and(|max| i128::from(object.card.fixed_mana_value()) <= max)
                });
            }
            TargetRule::Grouped { constraint, .. } => {
                if constraint == TargetGroupConstraint::DistinctNames
                    && !matches!(target, Target::Card(id) if lookup(id).is_some_and(|object|
                        object.zone == Zone::Graveyard && object.is_card()
                            && object.card.is_creature() && !world.name(id).is_empty()))
                {
                    return false;
                }
                if constraint == TargetGroupConstraint::DistinctCardTypeSlots
                    && !matches!(target, Target::Card(id) if lookup(id).is_some_and(|o| !o.is_token() && !o.is_spell_copy()))
                {
                    return false;
                }
                if constraint == TargetGroupConstraint::DistinctColorSlots
                    && !matches!(target, Target::Card(id)
                        if lookup(id).is_some_and(|o| o.is_card()) && world.colors(id) != 0)
                {
                    return false;
                }
                let zone = match constraint {
                    TargetGroupConstraint::SameGraveyard
                    | TargetGroupConstraint::DistinctManaValues
                    | TargetGroupConstraint::DistinctNames
                    | TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(_)
                    | TargetGroupConstraint::DistinctCardTypeSlots
                    | TargetGroupConstraint::DistinctColorSlots => Some(Zone::Graveyard),
                    TargetGroupConstraint::DifferentControllers
                    | TargetGroupConstraint::SameController
                    | TargetGroupConstraint::SharedCardType
                    | TargetGroupConstraint::SharesCardTypeWithGroup(_)
                    | TargetGroupConstraint::SharedPermanentType
                    | TargetGroupConstraint::ControllerOfPlayerGroup(_)
                    | TargetGroupConstraint::AttachedToGroup(_) => Some(Zone::Battlefield),
                    TargetGroupConstraint::OtherThanGroup(_)
                    | TargetGroupConstraint::OptionalOtherThanEarlierGroups
                    | TargetGroupConstraint::DistinctOccurrences
                    | TargetGroupConstraint::SharedCreatureType
                    | TargetGroupConstraint::TotalPowerAtMost(_)
                    | TargetGroupConstraint::TotalManaValueAtMost(_) => None,
                    TargetGroupConstraint::TotalManaValueAtMostX => return false,
                };
                return zone.is_none_or(|zone| matches!(target, Target::Card(id) if lookup(id).is_some_and(|o| o.zone == zone)));
            }
            TargetRule::Filtered { predicate, .. } => {
                if *predicate == TargetPredicate::OtherThanEventPlayer {
                    return matches!(target, Target::Player(player) if qualification.and_then(|q| q.event_player).is_some_and(|event| event != player));
                }
                if *predicate == TargetPredicate::PlayerCombatDamagedBySource {
                    return matches!(target, Target::Player(player) if self.player_combat_damaged_by(source, player));
                }
                if matches!(
                    predicate,
                    TargetPredicate::OtherThanAuraAttachment | TargetPredicate::OtherThanSource
                ) && matches!(target, Target::Player(_))
                {
                    return true;
                }
                if *predicate == TargetPredicate::ManaValueAtMostControllerGraveyardCards
                    && matches!(target, Target::Spell(_) | Target::Stack(_))
                {
                    // Use the actual spell's characteristics, including X and copies.
                    return self.stack_candidate(stack_item, |item| {
                        let selected = match target {
                            Target::Spell(id) => {
                                !item.is_copy && item.source.is_some_and(|s| s.id == id)
                            }
                            Target::Stack(id) => item.id == id,
                            _ => false,
                        };
                        selected
                            && item.kind == StackKind::Spell
                            && activations::graveyard_count_at_least(
                                world,
                                item.controller,
                                0,
                                item.mana_value(),
                            )
                    });
                }
                let Target::Card(id) = target else {
                    return false;
                };
                // The base rule validates the object index and zone before this lookup.
                let object = world.object(id);
                return match *predicate {
                    TargetPredicate::OtherThanEventPlayer
                    | TargetPredicate::PlayerCombatDamagedBySource => false,
                    TargetPredicate::HasForetell => {
                        world.printed_abilities_available(id)
                            && object.card.foretell_cost().is_some()
                            || object.zone == Zone::Hand
                                && !object.card.is_land()
                                && Game::foretell_permissions_in(world, object.owner)
                                    .grant
                                    .is_some()
                    }
                    TargetPredicate::HasDisturb => {
                        object.card.disturb_cost().is_some()
                            && world.printed_abilities_available(id)
                    }
                    TargetPredicate::HasCycling => {
                        world.definition(id).has_cycling() && world.printed_abilities_available(id)
                    }
                    TargetPredicate::HasNonmanaActivatedAbility => {
                        inherited_activations::has_nonmana_activated_ability(world, id)
                    }
                    TargetPredicate::HasKicker => {
                        world.definition(id).has_kicker() && world.printed_abilities_available(id)
                    }
                    TargetPredicate::HasAwaken => {
                        world.definition(id).awaken().is_some()
                            && world.printed_abilities_available(id)
                    }
                    TargetPredicate::HasAdventure => self.is_adventurer_card(id, object),
                    TargetPredicate::CastChosenCreatureType => qualification.is_some_and(|facts| {
                        facts
                            .cast_chosen_creature_type
                            .map_or(facts.choosing_cast_targets, |kind| {
                                has_subtype(id, kind.name())
                            })
                    }),
                    TargetPredicate::SourceChosenCreatureType => {
                        let chosen = qualification
                            .and_then(|row| row.source_quantities)
                            .map(|facts| facts.chosen_creature_type)
                            .unwrap_or_else(|| match world.entry_value(source) {
                                Some(EntryChoiceValue::CreatureType(kind)) => Some(kind),
                                _ => None,
                            });
                        chosen.is_some_and(|kind| has_subtype(id, kind.name()))
                    }
                    TargetPredicate::OwnedByController => object.owner == controller,
                    TargetPredicate::ControllerCombatDamagedByThreePirates => {
                        self.combat_damage_from_three_pirates(object.controller)
                    }
                    TargetPredicate::SameOwnerAsSource => {
                        lookup(source.card).is_some_and(|spell| spell.owner == object.owner)
                    }
                    TargetPredicate::ControllerGraveyardCardsAtLeast(minimum) => {
                        activations::graveyard_cards_at_least(world, object.controller, 0, minimum)
                    }
                    TargetPredicate::ManaValueAtMostControllerGraveyardCards => {
                        activations::graveyard_count_at_least(
                            world,
                            object.controller,
                            0,
                            world.mana_value(id),
                        )
                    }
                    TargetPredicate::Basic => world.definition(id).is_basic_land(),
                    TargetPredicate::Kinds(kinds) => world.kinds(id) & kinds == kinds,
                    TargetPredicate::EnteredGraveyardThisTurn => {
                        object.zone == Zone::Graveyard
                            && object.is_card()
                            && self.graveyard_entry_this_turn(self.object_ref(id))
                    }
                    TargetPredicate::NotPutInGraveyardThisCombat => {
                        // A combat damage trigger and its copies cannot remain on the
                        // stack across a phase transition. Recheck exact arrivals in
                        // the current combat, including those after damage was dealt.
                        object.zone == Zone::Graveyard
                            && object.is_card()
                            && !self
                                .state
                                .combat_graveyard_entries
                                .as_ref()
                                .is_some_and(|rows| {
                                    rows.binary_search_by_key(&id, |row| row.card)
                                        .is_ok_and(|index| rows[index] == world.reference(id))
                                })
                    }
                    TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn => {
                        object.zone == Zone::Graveyard
                            && object.is_card()
                            && ability_evaluation::entered_graveyard_from_battlefield(
                                self,
                                world.reference(id),
                            )
                    }
                    TargetPredicate::EnteredUnderYourControlThisTurn => {
                        world.entry_controller_this_turn(world.reference(id)) == Some(controller)
                    }
                    TargetPredicate::EnteredBattlefieldThisTurn => {
                        object.zone == Zone::Battlefield
                            && self.entered_this_turn(self.object_ref(id))
                    }
                    TargetPredicate::ManaValueAtMostLifeGained => {
                        u128::from(world.mana_value(id))
                            <= self.state.players[controller.index()].life_gained_this_turn
                    }
                    TargetPredicate::ManaValueLessThanSourcePower
                    | TargetPredicate::ManaValueAtMostSourcePower
                    | TargetPredicate::PowerLessThanSourcePower
                    | TargetPredicate::PowerAtMostSourcePower => {
                        let power = if lookup(source.card).is_some_and(|object| {
                            object.zone == Zone::Battlefield
                                && world.reference(source.card) == source
                        }) {
                            (world.kinds(source.card) & 1 != 0).then(|| world.power(source.card))
                        } else {
                            qualification
                                .and_then(|facts| facts.source_quantities)
                                .and_then(|facts| facts.power)
                        };
                        match *predicate {
                            TargetPredicate::ManaValueLessThanSourcePower => {
                                power.is_some_and(|power| i128::from(world.mana_value(id)) < power)
                            }
                            TargetPredicate::ManaValueAtMostSourcePower => {
                                i128::from(world.mana_value(id)) <= power.unwrap_or(0)
                            }
                            TargetPredicate::PowerAtMostSourcePower => {
                                power.is_some_and(|power| world.power(id) <= power)
                            }
                            _ => world.power(id) < power.unwrap_or(0),
                        }
                    }
                    TargetPredicate::ManaValueLessThanSourceCounter(kind) => {
                        let count = if lookup(source.card)
                            .is_some_and(|_| world.reference(source.card) == source)
                        {
                            world.counter_count(source.card, kind)
                        } else {
                            qualification
                                .and_then(|source| source.source_counters)
                                .and_then(|counters| counters.iter().find(|row| row.kind == kind))
                                .map_or(0, |row| row.count)
                        };
                        world.mana_value(id) < count
                    }
                    TargetPredicate::CrewedSourceThisTurn => ability_evaluation::paid_contributor(
                        self,
                        source,
                        world.reference(id),
                        false,
                    ),
                    TargetPredicate::SaddledSourceThisTurn => {
                        object.zone == Zone::Battlefield
                            && ability_evaluation::paid_contributor(
                                self,
                                source,
                                world.reference(id),
                                true,
                            )
                    }
                    TargetPredicate::ManaValueLessThanEvent { other } => qualification
                        .and_then(|source| source.event_object)
                        .is_some_and(|event| {
                            (!other || id != event.object.card)
                                && event
                                    .target_mana_value(world)
                                    .is_some_and(|value| world.mana_value(id) < value)
                        }),
                    TargetPredicate::OtherThanSource => {
                        // CR 731.3c. Each card of a split permanent is the
                        // tracked source until that exact object moves again.
                        let candidate = world.reference(id);
                        candidate != source
                            && qualification
                                .and_then(|q| q.source_move)
                                .filter(|m| m.merged_after.is_some() || m.melded_after.is_some())
                                .is_none_or(|movement| {
                                    !pool
                                        .source_arrivals
                                        .get_or_init(|| {
                                            let mut ids = IdSet::default();
                                            for object in movement.objects_after() {
                                                ids.insert(linear::identity(Some(object)));
                                            }
                                            ids
                                        })
                                        .contains(linear::identity(Some(candidate)))
                                })
                    }
                    TargetPredicate::Name(name) => {
                        crate::card_names::same_name(world.name(id), name)
                    }
                    // The spell may have left the stack. Use its committed face
                    // and the candidate's current names in its own zone.
                    TargetPredicate::SharesNameWithCastSpell => qualification
                        .and_then(|source| source.cast_spell)
                        .is_some_and(|spell| {
                            crate::CardName::from_name(spell.name()).map_or_else(
                                || crate::card_names::same_name(world.name(id), spell.name()),
                                |name| world.rules_name_matches(id, name),
                            )
                        }),
                    TargetPredicate::WithoutName(excluded) => {
                        !crate::card_names::same_name(world.name(id), excluded)
                    }
                    TargetPredicate::OtherThanPhysicalSource => id != source.card,
                    TargetPredicate::OtherThanAttachmentEventRecipient => qualification
                        .and_then(|q| q.attachment_event_recipient)
                        .is_some_and(|recipient| world.reference(id) != recipient),
                    TargetPredicate::OtherThanSourceAttachment
                    | TargetPredicate::OtherThanAuraAttachment => {
                        let attached = if self.on_battlefield(source.card)
                            && self.object_ref(source.card) == source
                        {
                            self.state.objects[source.card as usize].attached_to
                        } else {
                            qualification.and_then(|q| q.attachment)
                        };
                        if *predicate == TargetPredicate::OtherThanAuraAttachment {
                            attached != Some(self.object_ref(id))
                        } else {
                            attached.is_some_and(|r| self.object_ref(id) != r)
                        }
                    }
                    TargetPredicate::Blocked => ability_evaluation::attacker(self, id)
                        .is_some_and(|attacker| attacker.blocked),
                    TargetPredicate::Blocking => ability_evaluation::blocking(self, id),
                    relation @ (TargetPredicate::CombatOpponentOfSource
                    | TargetPredicate::BlockedBySource) => {
                        let either = relation == TargetPredicate::CombatOpponentOfSource;
                        let reference = world.reference(id);
                        if reference != self.object_ref(id)
                            || object.zone != Zone::Battlefield
                            || object.controller != self.state.objects[id as usize].controller
                        {
                            return false;
                        }
                        let source_object = world.object(source.card);
                        if world.reference(source.card) == source
                            && source_object.zone == Zone::Battlefield
                        {
                            source_object.controller
                                == self.state.objects[source.card as usize].controller
                                && (ability_evaluation::blocking_source(self, source.card, id)
                                    || (either
                                        && ability_evaluation::blocking_source(
                                            self,
                                            id,
                                            source.card,
                                        )))
                                && world.kinds(source.card) & PermanentType::Creature.mask() != 0
                        } else {
                            qualification
                                .and_then(|facts| facts.source_combat_opponents)
                                .and_then(|opponents| {
                                    let key = linear::identity(Some(reference));
                                    opponents
                                        .search_ordered_key(&key, |row| {
                                            linear::identity(Some(row.reference))
                                        })
                                        .ok()
                                        .map(|index| opponents[index])
                                })
                                .is_some_and(|opponent| {
                                    if opponent.blocking {
                                        either && ability_evaluation::blocking(self, id)
                                    } else {
                                        ability_evaluation::attacker(self, id).is_some()
                                    }
                                })
                        }
                    }
                    TargetPredicate::BlockingSource => {
                        ability_evaluation::blocking_source(self, id, source.card)
                            && world.reference(id) == self.object_ref(id)
                            && world.reference(source.card) == source
                            && object.zone == Zone::Battlefield
                            && world.object(source.card).zone == Zone::Battlefield
                            && world.kinds(source.card) & 1 != 0
                            && object.controller == self.state.objects[id as usize].controller
                            && world.object(source.card).controller
                                == self.state.objects[source.card as usize].controller
                    }
                    TargetPredicate::Nontoken => !object.is_token(),
                    TargetPredicate::NoAbilities => !self.object_has_rules_abilities(id),
                    TargetPredicate::Suspected => world.suspected(id),
                    TargetPredicate::Equipped => world.equipped(id),
                    TargetPredicate::EquipmentAttachedToSource => {
                        world.equipment_attached_to(id, source)
                    }
                    TargetPredicate::AuraAttachedToCreature => {
                        world.is_aura(id)
                            && object.attached_to.is_some_and(|bearer| {
                                world.attachment_link(world.reference(id), bearer)
                                    && world.kinds(bearer.card) & 1 != 0
                            })
                    }
                    TargetPredicate::AuraOrEquipmentAttachedToControlledCreature => {
                        (world.is_aura(id) || world.is_equipment(id))
                            && object.attached_to.is_some_and(|bearer| {
                                world.attachment_link(world.reference(id), bearer)
                                    && world.kinds(bearer.card) & 1 != 0
                                    && world.object(bearer.card).controller == controller
                            })
                    }
                    TargetPredicate::Enchanted => world.enchanted(id),
                    TargetPredicate::EnchantedOrEnchantment => world.enchanted_or_enchantment(id),
                    TargetPredicate::NoOtherControlledSameName { tokens_only } => {
                        let name = world.name(id);
                        name.is_empty()
                            || !(0..self.state.objects.len()).any(|other| {
                                let other = other as CardId;
                                let candidate = world.object(other);
                                other != id
                                    && candidate.zone == Zone::Battlefield
                                    && candidate.controller == controller
                                    && (!tokens_only || candidate.is_token())
                                    && crate::card_names::same_name(name, world.name(other))
                            })
                    }
                    TargetPredicate::Modified => {
                        world.kinds(id) & 1 != 0 && world.has_modification(id)
                    }
                    TargetPredicate::Attacking => world.attacking(id),
                    TargetPredicate::UnblockedAttacker => {
                        world.attacking(id)
                            && self.ninjutsu_attacker(self.state.active, world.reference(id))
                    }
                    TargetPredicate::ActivatedThisTurn => {
                        object.zone == Zone::Battlefield
                            && self.permanent_activated_this_turn(world.reference(id))
                    }
                    TargetPredicate::AttackedThisTurn => {
                        ability_evaluation::attacked(self, self.object_ref(id))
                    }
                    TargetPredicate::BlockedThisTurn => {
                        self.permanent_blocked_this_turn(world.reference(id))
                    }
                    TargetPredicate::BlockedOrWasBlockedByZombieThisTurn => {
                        object.zone == Zone::Battlefield
                            && world.kinds(id) & 1 != 0
                            && self.has_zombie_block_opponent_this_turn(world.reference(id))
                    }
                    TargetPredicate::Nonattacking => {
                        ability_evaluation::attacker(self, id).is_none()
                    }
                    TargetPredicate::AttackingAlone => {
                        self.state.attackers.len() == 1 && self.state.attackers[0].card == id
                    }
                    TargetPredicate::AttackingOrBlocking => {
                        ability_evaluation::attacker(self, id).is_some()
                            || ability_evaluation::blocking(self, id)
                    }
                    TargetPredicate::Untapped => object.zone == Zone::Battlefield && !object.tapped,
                    TargetPredicate::TappedAsCastTarget => {
                        !qualification.is_some_and(|source| source.choosing_cast_targets)
                            || (object.zone == Zone::Battlefield && object.tapped)
                    }

                    TargetPredicate::FaceDown | TargetPredicate::FaceUp => {
                        object.zone == Zone::Battlefield
                            && self.is_face_down(world.reference(id))
                                == (*predicate == TargetPredicate::FaceDown)
                    }
                    TargetPredicate::Damaged => object.turn_history.damaged(),
                    TargetPredicate::DealtDamage => object.dealt_damage_this_turn(),
                    TargetPredicate::DealtDamageToControllerThisTurn => {
                        object.zone == Zone::Battlefield
                            && pool
                                .player_damage_recipients
                                .get_or_init(|| ability_evaluation::player_damage_recipients(world))
                                .get(linear::identity(Some(world.reference(id))))
                                .is_some_and(|&mask| mask & (1 << controller.index()) != 0)
                    }
                    TargetPredicate::HasCounter(kind) => world.counter_count(id, kind) > 0,
                    TargetPredicate::WithoutCounter(kind) => world.counter_count(id, kind) == 0,
                    TargetPredicate::HasAnyCounter => world.counter_amounts(id).has_any(),
                    TargetPredicate::NoCounters => world.counter_amounts(id).total() == 0,
                    TargetPredicate::PowerAtLeast(n) => world.power(id) >= i128::from(n),
                    TargetPredicate::GreatestPowerYouControl => {
                        object.zone == Zone::Battlefield
                            && object.controller == controller
                            && pool
                                .greatest_power
                                .get_or_init(|| self.greatest_power_targets(world, controller))
                                .contains(id)
                    }
                    TargetPredicate::PowerAtLeastStat(value) => {
                        world.power(id)
                            >= self.stat_value_in_world(world, value, source, controller)
                    }
                    TargetPredicate::PowerAtMostStat(value) => {
                        world.power(id)
                            <= self.stat_value_in_world(world, value, source, controller)
                    }
                    TargetPredicate::PowerAtMost(n) => world.power(id) <= i128::from(n),
                    TargetPredicate::ToughnessAtLeast(n) => {
                        characteristics().stats(id).toughness >= i128::from(n)
                    }
                    TargetPredicate::ToughnessAtMost(n) => {
                        characteristics().stats(id).toughness <= i128::from(n)
                    }
                    TargetPredicate::ToughnessLessThanSourceToughness => {
                        let characteristics = characteristics();
                        let source_toughness = if lookup(source.card).is_some_and(|object| {
                            object.zone == Zone::Battlefield
                                && world.reference(source.card) == source
                        }) {
                            characteristics.stats(source.card).toughness
                        } else {
                            qualification
                                .and_then(|facts| facts.source_quantities)
                                .and_then(|facts| facts.toughness)
                                .unwrap_or(0)
                        };
                        characteristics.stats(id).toughness < source_toughness
                    }
                    TargetPredicate::ToughnessAtMostStat(value) => {
                        characteristics().stats(id).toughness
                            <= self.stat_value_in_world(world, value, source, controller)
                    }
                    TargetPredicate::PowerOrToughnessAtLeast(n) => {
                        let stats = characteristics().stats(id);
                        stats.power >= i128::from(n) || stats.toughness >= i128::from(n)
                    }
                    TargetPredicate::PowerPlusToughnessAtMost(n) => {
                        let stats = characteristics().stats(id);
                        stats.power.saturating_add(stats.toughness) <= i128::from(n)
                    }
                    TargetPredicate::UnequalPowerAndToughness => {
                        let stats = characteristics().stats(id);
                        stats.power != stats.toughness
                    }
                    TargetPredicate::Colors(mask) => world.colors(id) & words().colors(mask) != 0,
                    TargetPredicate::WithoutColors(mask) => {
                        world.colors(id) & words().colors(mask) == 0
                    }
                    TargetPredicate::ColorCount(count) => count.matches(world.colors(id)),
                    TargetPredicate::Keyword(keyword) => world
                        .effective_keywords(id)
                        .contains(words().keywords(keyword)),
                    TargetPredicate::AnyKeyword(keywords) => world
                        .effective_keywords(id)
                        .intersects(words().keywords(keywords)),
                    TargetPredicate::WithoutKeyword(keyword) => !world
                        .effective_keywords(id)
                        .contains(words().keywords(keyword)),
                    TargetPredicate::HasToxic => characteristics().toxic_value(id) != 0,
                    TargetPredicate::WithoutKinds(kinds) => world.kinds(id) & kinds == 0,
                    TargetPredicate::WithoutSubtype(subtype) => {
                        !has_subtype(id, words().subtype(subtype))
                    }
                    TargetPredicate::Token => object.is_token(),
                    TargetPredicate::Subtype(subtype) => has_subtype(id, words().subtype(subtype)),
                    TargetPredicate::Legendary => world.legendary(id),
                    TargetPredicate::Historic => world.historic(id),
                    TargetPredicate::Snow => world.snow(id),
                    TargetPredicate::Nonsnow => !world.snow(id),
                    TargetPredicate::Nonlegendary => !world.legendary(id),
                    TargetPredicate::Nonbasic => !object.card.is_basic_land(),
                    TargetPredicate::Outlaw | TargetPredicate::NonOutlaw => {
                        let outlaw = crate::cards::OUTLAW_SUBTYPES
                            .iter()
                            .any(|subtype| has_subtype(id, subtype));
                        outlaw == (*predicate == TargetPredicate::Outlaw)
                    }
                };
            }
            _ => {}
        }
        match target {
            Target::Player(player) => {
                let allowed = match rule {
                    TargetRule::Any => true,
                    TargetRule::Player { opponent_only } => !opponent_only || player != controller,
                    _ => false,
                };
                // CR 702.16k uses the spell or ability controller when targeting.
                allowed
                    && !self.player_protected_from_everything(player)
                    && !self.player_hexproof_blocks(
                        world,
                        player,
                        controller,
                        source,
                        qualification,
                    )
                    && !ability_world::player_protected_from_source(
                        world,
                        player,
                        controller,
                        || self.target_source_name(world, source, qualification),
                    )
            }
            Target::Stack(id) => self.stack_candidate(stack_item, |item| {
                item.id == id && self.stack_target_rule_matches(world, rule, item, controller)
            }),
            Target::Spell(id) => self.stack_candidate(stack_item, |item| {
                item.kind == StackKind::Spell
                    && item
                        .source
                        .is_some_and(|identity| identity.id == id && identity.object != source)
                    && self.stack_target_rule_matches(world, rule, item, controller)
            }),
            Target::Card(id) => {
                let Some(obj) = lookup(id) else {
                    return false;
                };
                if self.source_restriction_blocks(
                    world,
                    id,
                    controller,
                    source,
                    qualification,
                    pool,
                ) {
                    return false;
                }
                let battlefield_keywords =
                    (obj.zone == Zone::Battlefield).then(|| characteristics().keywords(id));
                if battlefield_keywords.is_some_and(|keywords| {
                    keywords.contains(Keywords::PROTECTION_EVERYTHING)
                        || (obj.controller != controller
                            && keywords.contains(Keywords::PROTECTION_OPPONENTS))
                        || keywords.protects_from_parity(|| {
                            self.target_source_value(world, source, qualification)
                                .or_else(|| {
                                    qualification?
                                        .spell
                                        .filter(|card| card.x_symbols().is_multiple_of(2))
                                        .map(Card::fixed_mana_value)
                                })
                                .map(|value| value % 2 == 1)
                        })
                        || world.protection_exception(id).is_some_and(|allowed| {
                            self.target_source_value(world, source, qualification)
                                .is_some_and(|value| value != allowed)
                        })
                        || keywords.has_qualified_protection()
                            && self
                                .target_source_qualities(world, controller, source, qualification)
                                .is_some_and(|(colors, kinds)| {
                                    keywords.protects_from(colors, kinds)
                                })
                }) {
                    return false;
                }
                if obj.zone == Zone::Battlefield {
                    let source_subtypes = std::cell::OnceCell::new();
                    if world
                        .protections_from_source(
                            id,
                            || {
                                let context = self.target_source_context(source, qualification);
                                let (colors, kinds) = self
                                    .target_source_qualities(world, controller, source, context)?;
                                // A creature can change control after its ability has been activated.
                                // Consult the source itself, including its last known controller.
                                let owner = if context.is_some_and(|q| q.spell.is_some()) {
                                    controller
                                } else {
                                    self.ability_source_controller(world, source, context)
                                        .unwrap_or(controller)
                                };
                                Some((colors, kinds, owner))
                            },
                            |subtype| {
                                source_subtypes
                                    .get_or_init(|| {
                                        self.target_source_subtypes(
                                            world,
                                            source,
                                            controller,
                                            qualification,
                                        )
                                    })
                                    .is_some_and(|(card, types)| types.has(card, subtype))
                            },
                        )
                        .any()
                    {
                        return false;
                    }
                }
                if let Some(keywords) = battlefield_keywords
                    && obj.controller != controller
                    && (keywords.contains(Keywords::HEXPROOF)
                        || self.qualified_hexproof_blocks(
                            world,
                            id,
                            controller,
                            source,
                            qualification,
                            keywords,
                        ))
                    && !world.opposing_creature_hexproof_and_ward_disabled(id, controller)
                    && !(self.state.players[controller.index()]
                        .ignore_opposing_player_and_creature_hexproof
                        && world.kinds(id) & 1 != 0)
                    && !world.ignores_opposing_hexproof(controller)
                {
                    return false;
                }
                match rule {
                    TargetRule::CreatureOrVehicle(relation) => {
                        obj.zone == Zone::Battlefield
                            && relation.matches(controller, obj.controller)
                            && (world.kinds(id) & 1 != 0 || has_subtype(id, "Vehicle"))
                    }
                    TargetRule::Any => {
                        obj.zone == Zone::Battlefield
                            && world.kinds(id)
                                & (1 | crate::cards::PLANESWALKER_KIND | crate::cards::BATTLE_KIND)
                                != 0
                    }
                    TargetRule::DamagedPlayerPlaneswalkerOrProtectedBattle => {
                        let Some(player) = qualification.and_then(|facts| facts.damaged_player)
                        else {
                            return false;
                        };
                        let kinds = world.kinds(id);
                        obj.zone == Zone::Battlefield
                            && (kinds & 64 != 0 && obj.controller == player
                                || kinds & crate::cards::BATTLE_KIND != 0
                                    && world.battle_protector(world.reference(id)) == Some(player))
                    }
                    TargetRule::Object(filter) => {
                        let player = match filter.zone {
                            TargetZone::Battlefield if obj.zone == Zone::Battlefield => {
                                obj.controller
                            }
                            TargetZone::Graveyard
                                if obj.zone == Zone::Graveyard && obj.is_card() =>
                            {
                                obj.owner
                            }
                            _ => return false,
                        };
                        // Compare the live owner or controller with the original
                        // event. This also works under unions and nested predicates.
                        let matches_player = match filter.relation {
                            TargetRelation::Any => true,
                            TargetRelation::You => player == controller,
                            TargetRelation::Opponent => player != controller,
                            TargetRelation::ActivePlayer => player == self.state.active,
                            TargetRelation::DefendingPlayer => {
                                qualification.and_then(|facts| facts.defending_player)
                                    == Some(player)
                            }
                            TargetRelation::DamagedPlayer => {
                                qualification.and_then(|facts| facts.damaged_player) == Some(player)
                            }
                        };
                        matches_player
                            && (!filter.other || world.reference(id) != source)
                            && (!filter.tapped || obj.tapped)
                            && ((filter.kinds == 0 && !filter.nonland) || {
                                let kinds = world.kinds(id);
                                (filter.kinds == 0 || kinds & filter.kinds != 0)
                                    && (!filter.nonland || kinds & 2 == 0)
                            })
                            && ((filter.min_mana == 0 && filter.max_mana == u32::MAX) || {
                                let value = world.mana_value(id);
                                value >= u64::from(filter.min_mana)
                                    && value <= u64::from(filter.max_mana)
                            })
                    }
                    _ => false,
                }
            }
        }
    }

    pub(super) fn same_target_object(&self, target: BoundTarget) -> bool {
        match target.target {
            Target::Stack(id) => self.stack_items_for_targets().any(|item| item.id == id),
            Target::Player(_) => target.object.is_none(),
            Target::Card(id) | Target::Spell(id) => self
                .state
                .objects
                .get(id as usize)
                .is_some_and(|_| target.object == Some(self.object_ref(id))),
        }
    }

    pub(super) fn visit_requested_item_targets(
        &self,
        item: &SpellView,
        rule: TargetRule,
        requested: Option<Target>,
        mut emit: impl FnMut(Target) -> bool,
    ) -> bool {
        self.visit_qualified_item_targets(
            item,
            rule,
            TargetSourceCharacteristics::initial_selection(item),
            requested,
            |target, _| emit(target),
        )
    }
    pub(super) fn visit_item_targets(
        &self,
        item: &SpellView,
        rule: TargetRule,
        emit: impl FnMut(Target) -> bool,
    ) -> bool {
        self.visit_requested_item_targets(item, rule, None, emit)
    }
    pub(super) fn visit_item_target_mana_values(
        &self,
        item: &SpellView,
        rule: TargetRule,
        mut emit: impl FnMut(u64) -> bool,
    ) -> bool {
        self.visit_qualified_item_targets(
            item,
            rule,
            TargetSourceCharacteristics::initial_selection(item),
            None,
            |target, stack_item| {
                self.target_candidate_mana_value(self, target, stack_item)
                    .is_some_and(&mut emit)
            },
        )
    }

    pub(super) fn visit_retarget_candidates(
        &self,
        item: &SpellView,
        rule: TargetRule,
        requested: Option<Target>,
        mut emit: impl FnMut(Target) -> bool,
    ) -> bool {
        // The original or the copied packet already represents a committed
        // spell. Qualification uses the live world, including current colors.
        #[cfg(feature = "test-support")]
        if requested.is_none() {
            TARGET_WALKS.set(TARGET_WALKS.get() + 1);
        }
        let source = item.target_source();
        let query = (
            Some(TargetSourceCharacteristics::from_item(item)),
            requested,
        );
        ability_evaluation::during_visit(self, || {
            self.visit_target_candidates(
                self,
                rule,
                item.controller,
                source,
                query,
                |target, stack_item| {
                    stack_item.is_none_or(|stack_item| stack_item.id != item.id)
                        && self.paid_cost_target_matches(item, target)
                        && emit(target)
                },
            )
        })
    }
    fn visit_qualified_item_targets(
        &self,
        item: &SpellView,
        rule: TargetRule,
        qualification: TargetSourceCharacteristics<'_>,
        requested: Option<Target>,
        mut emit: impl FnMut(Target, Option<&SpellView>) -> bool,
    ) -> bool {
        #[cfg(feature = "test-support")]
        if requested.is_none() {
            TARGET_WALKS.set(TARGET_WALKS.get() + 1);
        }
        let source = item.target_source();
        let query = (Some(qualification), requested);
        let filter = |target, stack_item: Option<&SpellView>| {
            target != Target::Stack(item.id)
                && self.paid_cost_target_matches(item, target)
                && emit(target, stack_item)
        };
        if item.kind == StackKind::Spell
            && let Some(world) = self.cast_departure(source, item.controller)
        {
            return world.with_layers(|world| {
                self.visit_target_candidates(world, rule, item.controller, source, query, filter)
            });
        }
        ability_evaluation::during_visit(self, || {
            self.visit_target_candidates(self, rule, item.controller, source, query, filter)
        })
    }
    pub(super) fn visit_targets(
        &self,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        emit: impl FnMut(Target) -> bool,
    ) -> bool {
        self.visit_targets_in_world(self, rule, controller, source, None, emit)
    }
    pub(super) fn visit_cast_targets(
        &self,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        definition: Card,
        emit: impl FnMut(Target) -> bool,
    ) -> bool {
        let qualification = Some(TargetSourceCharacteristics::for_spell(source, definition));
        if let Some(world) = self.cast_departure(source, controller) {
            world.with_layers(|world| {
                self.visit_targets_in_world(world, rule, controller, source, qualification, emit)
            })
        } else {
            self.visit_targets_in_world(self, rule, controller, source, qualification, emit)
        }
    }
    fn visit_targets_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        qualification: Option<TargetSourceCharacteristics<'_>>,
        mut emit: impl FnMut(Target) -> bool,
    ) -> bool {
        ability_evaluation::during_visit(world, || {
            self.visit_target_candidates(
                world,
                rule,
                controller,
                source,
                (qualification, None),
                |target, _| emit(target),
            )
        })
    }

    fn visit_target_candidates<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        rule: TargetRule,
        controller: Player,
        source: ObjectRef,
        (qualification, requested): (Option<TargetSourceCharacteristics<'_>>, Option<Target>),
        mut emit: impl FnMut(Target, Option<&SpellView>) -> bool,
    ) -> bool {
        if rule == TargetRule::None {
            return false;
        }
        let stack_only = stack_only_target_rule(rule);
        let nonstack_request =
            requested.filter(|t| matches!(t, Target::Card(_) | Target::Player(_)));
        if stack_only && nonstack_request.is_some() {
            return false;
        }
        let rule = self.live_mana_value_target_rule(world, rule, source, controller);
        let pool = TargetPool::default();
        let matches = |target, stack_item| {
            self.target_candidate_matches(
                world,
                rule,
                controller,
                source,
                TargetCandidate {
                    target,
                    stack_item,
                    pool: &pool,
                },
                qualification,
            )
        };
        if let Some(target) = nonstack_request {
            if matches!(target,Target::Card(id) if id as usize >= self.state.objects.len()) {
                return false;
            }
            return matches(target, None) && emit(target, None);
        }
        if requested.is_none() && !stack_only {
            for player in [Player::P0, Player::P1] {
                let target = Target::Player(player);
                if matches(target, None) && emit(target, None) {
                    return true;
                }
            }
            // A legal player can satisfy the entire target requirement.
            // Charge the object scan only when we actually start it.
            legality_work::charge(self.state.objects.len());
            for id in 0..self.state.objects.len() {
                let target = Target::Card(id as CardId);
                if matches(target, None) && emit(target, None) {
                    return true;
                }
            }
        }
        for item in self.stack_items_for_targets() {
            let target = if item.kind == StackKind::Spell && !item.is_copy {
                let Some(source) = item.source else {
                    continue;
                };
                Target::Spell(source.id)
            } else {
                Target::Stack(item.id)
            };
            if requested.is_none_or(|wanted| wanted == target)
                && matches(target, Some(item))
                && emit(target, Some(item))
            {
                return true;
            }
        }
        false
    }

    /// Resolve the shortcut against the original zone and payment permissions
    /// before moving the object. Mana spent is recorded separately at payment.
    pub(super) fn direct_cast_item(
        &mut self,
        actor: Player,
        card: CardId,
        target: Option<Target>,
        payment: Mana,
    ) -> Result<(SpellView, mana_lots::Purpose), Error> {
        let definition = self.effective_spell_card(card);
        let purpose = self.spell_mana_purpose_for_card(actor, card, definition);
        let alternative = if definition.evoke_costs().is_empty() {
            SpellAlternative::None
        } else {
            let bound = target.map(|target| self.bind_target(target));
            let reduction = self.direct_spell_reduction(
                actor,
                card,
                definition.cost_options().any(|cost| cost.generic != 0),
            );
            self.direct_cast_routes(actor, card, bound.as_slice(), purpose, reduction)
                .and_then(|routes| routes.choice(payment))
                .ok_or(Error::IllegalAction)?
        };
        let mut item = self.cast_item(actor, card, [0; 6]);
        alternative.record(item.cast.as_mut().or_rollback("direct spell cast"));
        Ok((item, purpose))
    }

    pub(super) fn cast_item(&mut self, actor: Player, card: CardId, payment: Mana) -> SpellView {
        self.cast_item_with_face_down(actor, card, payment, None)
    }

    pub(super) fn cast_item_with_face_down(
        &mut self,
        actor: Player,
        card: CardId,
        payment: Mana,
        face_down: Option<(Card, bool)>,
    ) -> SpellView {
        let purpose = (payment != [0; 6]).then(|| {
            self.spell_mana_purpose_for_card(actor, card, self.effective_spell_card(card))
        });
        self.state.passes = 0;
        let stash_origin = self.foreign_stash(actor, card);
        let opposing_ice_exile = self.opposing_ice_exile(actor, card);
        let library_counter = self.library_entry_counter(actor, card);
        let linked_play = self
            .prepare_linked_exile_cast(actor, card)
            .map(|approval| (approval, self.has_exile_free_permission(actor, card)));
        let modifiers = self.exile_cast_modifiers(actor, card);
        let foreign_library_color =
            self.state.resolving.is_none() && cast_origins::foreign_library_top(self, actor, card);
        let origin = self.state.objects[card as usize].zone;
        // Origin permissions and payment modifiers belong to the original card.
        // CR 708.4 puts its face-down characteristics on the spell.
        if let Some((definition, _)) = face_down {
            self.state.objects[card as usize].card = definition;
        }
        let before = self.object_view(card);
        let was_foretold = origin == Zone::Exile && self.is_foretold(before.reference);
        let play_links = self.links_before_play(&before);
        let mut event = self.transition_object_under_control(
            before,
            Zone::Stack,
            false,
            Counters::default(),
            Some(actor),
            false,
        );
        // Keep the exact departure for linked abilities, visibility cleanup, and
        // the original library slot. Only the public arrival receives a fresh ID.
        if face_down.is_some_and(|(_, private)| private)
            && event.moved
            && event.destination == Zone::Stack
        {
            event.after = self.conceal_stack_arrival(event.after);
        }
        if origin == Zone::Exile
            && event.moved
            && event.destination == Zone::Stack
            && let Some(data) = &mut self.state.linked_choices
        {
            for link in &mut data.null_cast_links {
                if link.exiled == event.before.reference {
                    link.exiled = event.after;
                }
            }
        }
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
        let object = event.after;
        self.advance_prepared_copy(event.before.reference, event.after);
        let id = self.next_stack_id();
        let mut item = self.cast_preview(actor, object.card, origin, object, id, [0; 6]);
        if !play_links.is_empty() && event.moved && event.destination == Zone::Stack {
            item.proposed_play_links = Some(Box::new(play_links));
        }
        if let Some(mut counter) = library_counter {
            counter.spell = id;
            self.state
                .linked_choices
                .get_or_insert_default()
                .library_entry_counter = Some(counter);
        }
        if let Some((approval, independent_free)) = linked_play {
            self.state
                .linked_choices
                .as_mut()
                .or_rollback("linked choice")
                .play_approvals
                .push((id, approval, independent_free));
        }
        item.cast.as_mut().or_rollback("cast record").was_foretold = was_foretold;
        item.cast.as_mut().or_rollback("cast record").stash_origin = stash_origin;
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .opposing_ice_exile = opposing_ice_exile;
        item.cast.as_mut().or_rollback("cast record").spend_any_mana = modifiers.any_type;
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .spend_any_color = modifiers.any_color || foreign_library_color;
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .exile_on_graveyard = modifiers.exile_on_graveyard;
        if let Some(purpose) = purpose {
            self.pay_spell_mana(&mut item, payment, purpose);
        }
        item
    }

    /// Apply the same paid effects to the stack object and spell packet for
    /// both direct casts and staged cost payments (CR 601.2h).
    pub(super) fn pay_spell_mana(
        &mut self,
        item: &mut SpellView,
        payment: Mana,
        purpose: mana_lots::Purpose,
    ) {
        let purpose = purpose.with_spell_source(item.source.map(|source| source.object));
        let outcome = self.spend_mana_for(item.controller, payment, purpose);
        if outcome.haste {
            self.grant_stack_keywords(
                item.source.or_rollback("paid spell source").object,
                Keywords::HASTE,
            );
            item.source_keywords = item.source_keywords.union(Keywords::HASTE);
        }
        if outcome.uncounterable {
            self.mark_spell_uncounterable(item.id);
        }
        self.grant_cast_mana_riot(item, outcome.riot_instances);
        self.record_paid_entry_counters(item, outcome.plus_one_entry_counters);
        let cast = item.cast.as_mut().or_rollback("paid spell metadata");
        cast.record_payment(payment, outcome.treasure_units);
        item.mana_copy_sources = outcome.copies;
        item.record_mana_provenance(outcome.provenance);
    }
    pub(super) fn cast_preview(
        &self,
        actor: Player,
        card: CardId,
        origin: Zone,
        object: ObjectRef,
        id: u64,
        payment: Mana,
    ) -> SpellView {
        let mut facts = self.damage_facts(card);
        if !CharacteristicWorld::entry_values(self).is_empty() {
            // The packet holds cast receipts. The live grant uses the caster
            // and selected spell face at the point of each characteristic query.
            facts.granted_subtypes = subtypes::initial_subtypes(self, card);
        }
        SpellView {
            source: Some(StackSourceView {
                text_changes: TextChanges::default(),
                id: card,
                object,
                card: self.state.objects[card as usize].card,
                facts,
                target_lki: None,
            }),
            source_less_rule: None,
            additional_triggers: 0,
            gift: None,
            source_move: None,
            borrowed_slot: None,
            acquired_link_cohort: None,
            self_granted_activation: None,
            target_controller_lki: None,
            targeting_lki: None,
            target_type_slots: None,
            reflexive_subject: None,
            crew: None,
            cast_event: None,
            cast_creature_subjects: None,
            copy_event: None,
            captured_artifact_copy: None,
            source_copy_recipe: None,
            source_ability_origin: None,
            backup: None,
            target_allocations: None,
            announced_division: None,
            mana_copy_sources: None,
            mana_provenance: None,
            activation_mana_payment: Default::default(),
            activation_began_as_artifact: false,
            is_copy: false,
            ninjutsu_defender: None,
            delayed_sacrifice: None,
            delayed_warp_exile: None,
            return_link: None,
            x: None,
            loyalty_x: None,
            modal_choice_limit: None,
            reflexive_target_limit: None,
            acquired_trigger_definition: None,
            attachment_trigger: None,
            cast: Some(CastInfo {
                color_payment_source: None,
                spend_any_color: self.exile_cast_modifiers(actor, card).any_color
                    || (self.state.resolving.is_none()
                        && cast_origins::foreign_library_top(self, actor, card)),
                spend_any_mana: self.exile_cast_modifiers(actor, card).any_type
                    || self.resolution_offer_spends_any_mana(actor, card),
                exile_on_graveyard: self.exile_cast_modifiers(actor, card).exile_on_graveyard,
                permission_enters_tapped: false,
                bottom_on_graveyard: false,
                return_to_hand_on_resolution: false,
                caster: actor,
                first_spell_cast_this_game: false,
                cast_ordinal: 0,
                cast_from_own_hand: false,
                was_foretold: origin == Zone::Exile && self.is_foretold(object),
                cast_during_casters_main_phase: false,
                gift: None,
                chosen_creature_type: None,
                physical_card: None,
                face: CastFace::Normal,
                payment,
                treasure_mana_spent: false,
                treasure_mana_units: 0,
                treasure_mana_only: false,
                printed_mana_alternative: None,
                ranged_sacrifices: 0,
                controlled_subtype_at_cast: false,
                modified_creatures_at_cast: 0,
                origin,
                stash_origin: self.foreign_stash(actor, card),
                opposing_ice_exile: self.opposing_ice_exile(actor, card),
                method: CastMethod::Normal,
                granted_warp: false,
                exile_play_surcharge: 0,
                evoked: false,
                impending: false,
                spectacle: false,
                phyrexian_life: 0,
                additional_cost_route: None,
                beheld_type: None,
                behold_type_declared: false,
                behold_exiled: None,
                sneak_defender: None,
                web_slinging_return_mana_value: None,
                flash_surcharge: false,
                offspring: None,
                kicker: None,
                kicker_slots: None,
                waterbend: None,
                teamwork: None,
                blight: None,
                bargain: None,
                evidence: None,
                beheld: None,
            }),
            id,
            kind: StackKind::Spell,
            source_transform: None,

            split_second: false,
            source_keywords: self.keywords(card),
            source_tapped: self.state.objects[card as usize].tapped,
            mana_tap_bonus: None,
            related_stack: None,
            entering_object: None,
            entry_kicker_count: None,
            entry_spectacle: false,
            entering_explorer: None,
            evidence_collected: false,
            damage_event: None,
            damage_received: None,
            creature_combat_event: None,
            discard_event: None,
            draw_event: None,
            life_event: None,
            dice_event: None,
            scried_to_bottom: None,
            source_counter_payment: None,
            mana_activation_life_increase: 0,
            loyalty_counters_paid: 0,
            exiled_symbol_cards: None,
            craft_materials: None,
            paid_additional_cost: None,
            exiled_trigger_cards: None,
            proposed_play_links: None,
            source_counter_lki: None,
            source_quantity_lki: None,
            event_player: None,
            counter_placement: None,
            event_object: None,
            manifest_event: None,
            sacrificed_toughness: None,
            sacrificed_mana_value: None,
            sacrificed_power: None,
            source_attachment: self.state.objects[card as usize].attached_to,
            source_attached_player: self.state.objects[card as usize].attached_to_player,

            controller: actor,
            targets: Vec::new(),
            mode: None,
        }
    }

    /// Returns true only when a decision suspends the enclosing ordering/cast work.
    pub(super) fn start_announcement(&mut self, mut item: SpellView, trigger: bool) -> bool {
        if trigger {
            self.freeze_backup_abilities(&mut item);
        }
        if trigger && item.copies_related_trigger() {
            self.capture_observed_trigger(&mut item);
        }
        if trigger
            && !item.is_copy
            && item.mode.is_none()
            && matches!(item.kind, StackKind::TriggeredAbility { .. })
            && let Some(Instruction::Modal {
                modes,
                selection: ModeSelection::Random,
            }) = item.triggered_ability().program.first()
        {
            // CR 603.3c and 700.2b: choose from legal modes before announcing
            // targets. A copied ability retains the public result of this roll.
            let legal: Vec<_> = modes
                .iter()
                .enumerate()
                .filter(|(index, mode)| self.mode_targets_available(&item, *index, mode))
                .map(|(index, _)| u16::try_from(index).capacity("mode index"))
                .collect();
            if legal.is_empty() {
                return false;
            }
            item.mode = Some(legal[self.state.rng.below(legal.len() as u64) as usize]);
            self.face_dilemma(item.controller);
        }
        let needs_mode = item.modes().is_some() && item.mode.is_none();
        if needs_mode
            && !item
                .modes()
                .or_rollback("modes")
                .iter()
                .enumerate()
                .any(|(index, mode)| {
                    self.item_mode_eligible(&item, index)
                        && self.modal_choice_unused(&item, index)
                        && self.mode_targets_available(&item, index, mode)
                })
        {
            assert!(trigger, "validated modal spell");
            return false;
        }
        let plan = self.target_spec(&item);
        if trigger
            && !needs_mode
            && let TargetPlan::Random(rule) = plan
        {
            // Like an untargeted trigger this needs no controller decision.
            // Keep the trigger-order loop iterative even for a large batch.
            if let Some(target) = self.sample_legal_target(&item, rule) {
                let binding = self.bind_target(target);
                self.target_becomes_bound(&item, binding);
                item.targets.push(binding);
                self.capture_division(&mut item);
                self.capture_transform_stack_serial(&mut item);
                self.push_stack_item(item);
            }
            return false;
        }
        if !self.item_targets_available(&item, plan) {
            assert!(
                trigger,
                "validated spell announcement: {} ({plan:?})",
                item.source
                    .map_or("inherent rule", |source| source.card.name())
            );
            return false;
        }
        let has_choice = needs_mode
            || match plan {
                TargetPlan::Random(_) => true,
                TargetPlan::Single(spec) => {
                    spec.max > 0 && self.visit_item_targets(&item, spec.rule, |_| true)
                }
                TargetPlan::Groups(groups) => groups.iter().any(|spec| {
                    spec.max > 0 && self.visit_item_targets(&item, spec.rule, |_| true)
                }),
            };
        if !has_choice {
            // Prepaid declarations settle their deferred costs in the caller.
            // A spell is still only a proposal here, so do not fire cast triggers.
            self.capture_division(&mut item);
            self.capture_transform_stack_serial(&mut item);
            self.state.stack.push(item);
            return false;
        }
        assert!(self.state.announcing.is_none());
        let (activation_discount, activation_reductions) = self.capture_activation_discounts(&item);
        self.state.announcing = Some(Announcement {
            behold_required: false,
            maximum_timing_x: None,
            equip_zero_available: false,
            cycling_zero_mana_available: false,
            exhaust_reuse_authorized: self.item_exhaust_reuse_available(&item),
            activation_cost_route: ActivationCostRoute::Printed,
            activation_discount,
            generic_cost_increase: self.item_activation_generic_increase(&item, false),
            activation_choice: None,
            mana_output: None,
            activation_reductions,
            spell_order_costs: None,
            foretold_face: None,
            limited_cast_permission: None,
            zero_cast_provider: None,
            origin_counter_cost: None,
            origin_additional_cost: None,
            origin_alternative_cost: self.origin_alternative_cost_for(&item),
            resolution_cast_x_symbols: self.resolution_cast_x_symbols(&item),
            resolution_madness_card: self.resolution_madness_card(&item),
            spectacle_cost: self.spectacle_cost_for(&item),
            item,
            spec: TargetSpec::NONE,
            plan,
            group: 0,
            trigger,
            payment: None,
            cost: None,
            total_cost: None,
            counter_payment: Counters::default(),
            additional: None,
            additional_life: false,
            defiler_selection: None,
            additional_group_complete: false,
            additional_group: None,
            creature_counter_cost: None,
            forage: None,
            casualty: None,
            conspire: None,
            cast_costs: None,
            evidence: None,
            convoke: None,
            harmonizer: None,
            harmonize_discount: 0,
            additional_paid: false,
            attempt_id: 0,
            pay_window: false,
            production: None,
        });
        self.continue_announcement_choices(needs_mode);
        true
    }

    pub(super) fn spectacle_cost_for(&self, item: &SpellView) -> Option<ManaCost> {
        item.cast?;
        let cost = item.source?.card.spectacle_cost()?;
        (self.state.players[item.controller.other().index()].life_lost_this_turn > 0)
            .then_some(cost)
    }

    pub(super) fn origin_alternative_cost_for(&self, item: &SpellView) -> Option<ManaCost> {
        self.resolution_alternative_cost_for(item).or_else(|| {
            let cast = item.cast?;
            if cast.method == CastMethod::Sneak && cast.origin == Zone::Graveyard {
                self.granted_sneak_cost(item.controller, item.source?.card)
            } else {
                None
            }
        })
    }

    pub(super) fn open_payment_announcement(
        &mut self,
        item: SpellView,
        counters: Counters,
        production: Option<Mana>,
    ) {
        self.open_payment_announcement_with_origin_cost(item, counters, production, None);
    }

    pub(super) fn open_payment_announcement_with_origin_cost(
        &mut self,
        item: SpellView,
        counters: Counters,
        production: Option<Mana>,
        origin_counter_cost: Option<u16>,
    ) {
        self.open_payment_announcement_with_origin_rules(
            item,
            counters,
            production,
            origin_counter_cost,
            None,
            None,
        );
    }

    pub(super) fn open_payment_announcement_with_origin_rules(
        &mut self,
        item: SpellView,
        counters: Counters,
        production: Option<Mana>,
        origin_counter_cost: Option<u16>,
        origin_additional_cost: Option<Card>,
        origin_life_cost: Option<u32>,
    ) {
        self.open_payment_announcement_configured(
            item,
            counters,
            production,
            origin_counter_cost,
            |announcement| {
                announcement.origin_additional_cost = origin_additional_cost;
                if let Some(life) = origin_life_cost {
                    announcement.add_origin_life_cost(life);
                }
            },
        );
    }

    pub(super) fn open_payment_announcement_configured(
        &mut self,
        mut item: SpellView,
        counters: Counters,
        production: Option<Mana>,
        origin_counter_cost: Option<u16>,
        configure: impl FnOnce(&mut Announcement),
    ) {
        let source = item
            .source
            .or_rollback("payment announcement has object source");
        self.reveal_hand_activation_source(&item);
        if item.cast.is_some_and(|cast| {
            matches!(
                cast.face,
                CastFace::Back | CastFace::Prototype | CastFace::Bestow
            )
        }) {
            self.state.objects[source.id as usize].card = source.card;
        }
        // A copied card becomes a genuine token when its permanent spell resolves.
        // Freeze the selected face now, after face choice and before any zone move.
        if self.state.objects[source.id as usize].copy_kind == CopyKind::Card
            && source.card.kind_mask() & (1 | 16 | 32 | 64 | 256) != 0
        {
            let recipe = CopyRecipe::new(source.card);
            self.set_copy_recipe(source.object, recipe);
            item.source_copy_recipe = Some(Box::new(recipe));
        }
        let resume_mana = (production.is_some() && self.state.announcing.is_none())
            .then(|| self.state.pending.clone());
        if production.is_some() {
            self.suspend_mana_announcement();
            if resume_mana
                .as_ref()
                .is_none_or(|pending| *pending == Pending::Priority)
                && production.is_some_and(|p| self.mana_output(&item, p).is_none())
            {
                self.capture_announced_mana_quality(&item, production);
            }
        }
        let plan = self.target_spec(&item);
        assert!(
            item.x.is_none()
                && (matches!(item.kind, StackKind::ActivatedAbility { ability } if source.card.activation(ability).declares_target_value_x())
                    || item.kind == StackKind::Spell
                        && (source.card.x_symbols() != 0
                            || self.resolution_cast_x_symbols(&item) != 0)
                        && (plan.has_chosen_x_target_value()
                            || self.protection_depends_on_x(source.card)))
                || self.item_targets_available(&item, plan)
                || source.card.gift().is_some_and(|gift| {
                    self.item_targets_available(&item, gift.promised_targets)
                })
                || source
                    .card
                    .teamwork()
                    .and_then(|s| s.paid_targets)
                    .is_some_and(|plan| self.item_targets_available(&item, plan))
                || source
                    .card
                    .kicked_targets()
                    .is_some_and(|plan| self.item_targets_available(&item, plan))
                || source
                    .card
                    .bargain_targets()
                    .is_some_and(|plan| self.item_targets_available(&item, plan))
        );
        let needs_mode = item.modes().is_some() && item.mode.is_none();
        let mut announcement =
            self.payment_announcement(item, counters, production, origin_counter_cost);
        configure(&mut announcement);
        if announcement.item.kind == StackKind::Spell {
            announcement.generic_cost_increase = self
                .graveyard_cast_increase(&announcement.item, announcement.origin_additional_cost);
        }
        self.mark_emerge_announcement(&announcement.item);
        announcement.maximum_timing_x = self.announcement_timing_maximum_x(&announcement);
        if matches!(
            announcement.limited_cast_permission.as_deref(),
            Some(LimitedCastPermission::LinkedExilePaid(grant)) if grant.grants_flash
        ) {
            announcement.behold_required = false;
        }
        // Fixed direct mana keeps its hot path. An announced fixed ability in
        // a guided/optional payment window must own that window through costs.
        if announcement.mana_output.is_none()
            && resume_mana
                .as_ref()
                .is_some_and(|pending| *pending != Pending::Priority)
        {
            let selected = production.or_rollback("mana resume has production");
            let recipe = self
                .announced_mana_recipe(&announcement.item, production)
                .or_rollback("announced mana recipe");
            let instance = announcement
                .item
                .mana_activation_key()
                .or_rollback("mana activation");
            announcement.mana_output = Some(Box::new(mana_output::ManaOutput::new(
                self,
                recipe,
                announcement.item.words(),
                selected,
                instance,
                announcement.item.controller,
                self.announced_mana_quality(&announcement.item, production)
                    .map(|(_, q)| q),
            )));
        }
        if let Some(output) = announcement.mana_output.as_mut() {
            output.resume = resume_mana.map(Box::new);
        }
        self.state.announcing = Some(announcement);
        self.state
            .active_announcement_mut()
            .initialize_alternative_life();
        self.continue_announcement_choices(needs_mode);
    }

    pub(super) fn payment_announcement(
        &self,
        mut item: SpellView,
        counters: Counters,
        production: Option<Mana>,
        origin_counter_cost: Option<u16>,
    ) -> Announcement {
        if let StackKind::ActivatedAbility { ability } = item.kind {
            let source = item.source.or_rollback("activated ability source");
            let program = source.card.activation(ability).program;
            // Bind after any copy or borrowed template has supplied its exact
            // origin. Preserve the declared value through payment and copies.
            if item.x.is_none()
                && matches!(
                    program.first(),
                    Some(Instruction::ActivationXFromLinkedExileManaValue)
                )
            {
                item.x = Some(self.linked_activation_x(
                    source.object,
                    item.source_ability_origin,
                    item.linked_activation_cohort(),
                ));
            }
            self.bind_activation_source_quantities(&mut item, program);
        }
        let plan = self.target_spec(&item);
        let casualty = self.casualty_declarations(&item);
        let conspire = self.conspire_declarations(&item);
        let mana_output = production.and_then(|selected| self.mana_output(&item, selected));
        let (activation_discount, activation_reductions) = self.capture_activation_discounts(&item);
        Announcement {
            behold_required: self.behold_timing_required(&item),
            maximum_timing_x: None,
            equip_zero_available: self.item_first_equip_zero_available(&item)
                && counters == Counters::default(),
            cycling_zero_mana_available: !item.is_copy
                && matches!((item.kind, item.source),
                    (StackKind::ActivatedAbility { ability }, Some(source))
                        if source.card.activation(ability).cycling)
                && ability_evaluation::zero_cycling_mana_available(self, item.controller),
            exhaust_reuse_authorized: self.item_exhaust_reuse_available(&item),
            activation_cost_route: ActivationCostRoute::Printed,
            activation_discount,
            generic_cost_increase: self
                .item_activation_generic_increase(&item, production.is_some()),
            activation_choice: None,
            mana_output,
            activation_reductions,
            spell_order_costs: None,
            foretold_face: None,
            limited_cast_permission: None,
            zero_cast_provider: None,
            origin_counter_cost,
            origin_additional_cost: None,
            origin_alternative_cost: self.origin_alternative_cost_for(&item),
            resolution_cast_x_symbols: self.resolution_cast_x_symbols(&item),
            resolution_madness_card: self.resolution_madness_card(&item),
            spectacle_cost: self.spectacle_cost_for(&item),
            item,
            spec: TargetSpec::NONE,
            plan,
            group: 0,
            trigger: false,
            payment: None,
            cost: None,
            total_cost: None,
            counter_payment: counters,
            additional: None,
            additional_life: false,
            defiler_selection: None,
            additional_group_complete: false,
            additional_group: None,
            creature_counter_cost: None,
            forage: None,
            casualty,
            conspire,
            cast_costs: None,
            evidence: None,
            convoke: None,
            harmonizer: None,
            harmonize_discount: 0,
            additional_paid: false,
            attempt_id: 0,
            pay_window: true,
            production,
        }
    }

    pub(super) fn finish_announcement(&mut self) {
        if self.start_target_amounts() {
            return;
        }
        if self.freeze_activation_total() {
            return;
        }
        if let Some(a) = &mut self.state.announcing
            && a.additional_cost().is_some_and(|cost| {
                matches!(
                    cost.kind,
                    EffectChoiceKind::DiscardHand | EffectChoiceKind::DiscardRandomCard
                )
            })
        {
            // Automatic discards sample the hand at payment, after the mana window.
            a.additional_group_complete = true;
        }
        if self.start_crew_payment() {
            return;
        }
        if self.start_saddle_payment() {
            return;
        }
        if let Some(announcement) = &self.state.announcing
            && announcement.pay_window
            && matches!(self.state.pending, Pending::Targets { .. })
        {
            let announcement = self.state.active_announcement();
            if announcement.item.kind == StackKind::Spell && announcement.total_cost.is_none() {
                let base = Self::announcement_base_cost(announcement);
                let discount = announcement.harmonizer.flatten().map_or(0, |reference| {
                    self.harmonizer_discount(&announcement.item, reference)
                        .or_rollback(
                            "chosen Harmonizer remains available before cost determination",
                        )
                });
                let extra =
                    Self::announcement_optional_reduction(announcement).saturating_add(discount);
                let total = if announcement.own_creature_target_surcharge() > 0 {
                    self.target_proposal_total(
                        announcement,
                        base,
                        announcement.plan,
                        None,
                        true,
                        extra,
                    )
                    .or_rollback("validated graveyard cast surcharge")
                } else if announcement.payment_x_symbols() > 0
                    || announcement
                        .item
                        .source
                        .or_rollback("announcement has object source")
                        .card
                        .x_symbols()
                        > 0
                {
                    self.scalar_x_total_with_extra(
                        announcement.item.controller,
                        announcement
                            .item
                            .source
                            .or_rollback("announcement has object source")
                            .id,
                        base,
                        announcement.item.x.or_rollback("X chosen"),
                        announcement
                            .item
                            .source
                            .or_rollback("announcement has object source")
                            .card,
                        extra,
                    )
                    .or_rollback("validated scalar cost")
                } else {
                    self.target_spell_cost_with_extra(
                        announcement.item.controller,
                        announcement
                            .item
                            .source
                            .or_rollback("announcement has object source")
                            .id,
                        base,
                        &announcement.item.targets,
                        extra,
                    )
                    .or_rollback("validated target spell cost")
                };
                let fees = self.locked_target_life_costs(announcement);
                let mut orders = self.spell_reduction_orders(announcement, base, extra);
                let evidence = self.target_evidence_threshold(announcement);
                let initialize = !fees.is_empty() || evidence.is_some();
                let can_contribute =
                    initialize && convoke::item_cost_potential(self, &announcement.item);
                let announcement = self.state.active_announcement_mut();
                if let Some(threshold) = evidence {
                    announcement.lock_target_evidence(threshold);
                }
                if initialize {
                    announcement.add_target_life_costs(fees.into_iter());
                    announcement.initialize_cast_costs(can_contribute);
                }
                announcement.harmonize_discount = discount;
                announcement.total_cost = Some(total);
                if !orders.is_empty() {
                    let template = announcement.clone();
                    orders.retain(|&cost| self.locked_spell_total_fundable(&template, cost));
                    if orders.len() > 1 {
                        let announcement = self.state.active_announcement_mut();
                        announcement.total_cost = None;
                        announcement.spell_order_costs = Some(orders.into_boxed_slice());
                        self.state.pending = Pending::SpellCost {
                            player: announcement.item.controller,
                        };
                        return;
                    }
                    if let Some(&cost) = orders.first() {
                        self.state.active_announcement_mut().total_cost = Some(cost);
                    }
                }
            }
            if self.state.active_announcement().cast_costs.is_none()
                && self
                    .state
                    .announcing
                    .as_ref()
                    .or_rollback("active announcement")
                    .additional_cost()
                    .and_then(evidence::threshold)
                    .is_some()
            {
                self.start_announcement_evidence();
                return;
            }
            let announcement = self.state.active_announcement();
            self.state.pending = if announcement.cast_costs.is_some()
                || announcement
                    .additional_cost()
                    .is_some_and(|spec| matches!(spec.kind, EffectChoiceKind::UntapCreatures(_)))
            {
                Pending::PayCosts {
                    player: announcement.item.controller,
                }
            } else if announcement
                .additional_cost()
                .is_some_and(forage::is_forage_cost)
                && announcement.forage.as_ref().is_some_and(|f| !f.complete())
            {
                Pending::Forage {
                    player: announcement.item.controller,
                }
            } else if announcement
                .additional_cost()
                .is_some_and(|spec| !forage::is_forage_cost(spec))
                && announcement.additional.is_none()
                && !announcement.additional_group_complete
                && !announcement.additional_life
            {
                Pending::AdditionalCost {
                    player: announcement.item.controller,
                }
            } else {
                Pending::PayCosts {
                    player: announcement.item.controller,
                }
            };
            self.open_counter_cost_mana_if_needed();
            return;
        }
        let mut announcement = self
            .state
            .announcing
            .take()
            .or_rollback("active announcement");
        self.capture_announced_cast_mana(&announcement);
        if announcement.cast_costs.is_none() && announcement.convoke.is_some() {
            self.pay_mana_contributors(&mut announcement);
            announcement.convoke = None;
        }
        if let Some(slots) = &mut announcement.item.target_type_slots {
            let mut rows: Vec<_> = announcement
                .item
                .targets
                .iter()
                .copied()
                .zip(slots.iter().copied())
                .collect();
            linear::order(&mut rows, |(bound, _)| linear::bound(bound));
            announcement.item.targets = rows.iter().map(|(bound, _)| *bound).collect();
            **slots = rows.into_iter().map(|(_, slot)| slot).collect();
        } else {
            linear::order(&mut announcement.item.targets, linear::bound);
        }
        // External discard precedes source sacrifice so it captures battlefield
        // observers. External sacrifice follows source tap/mana costs: the chosen
        // object may itself be this ability's source. No priority is granted.
        if !announcement.ordered_craft()
            && announcement.cast_costs.is_none()
            && matches!(announcement.item.kind, StackKind::ActivatedAbility { .. })
            && !announcement.additional_paid
        {
            let choose_untaps = announcement
                .additional_cost()
                .is_some_and(|spec| matches!(spec.kind, EffectChoiceKind::UntapCreatures(_)));
            if announcement.additional_cost().is_some_and(|spec| {
                let spec = announcement.additional.map_or(spec, |object| {
                    spec.in_zone(self.state.objects[object.card as usize].zone)
                });
                matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::Sacrifice
                        | EffectChoiceKind::SacrificeRange { .. }
                        | EffectChoiceKind::SacrificeDifferentNames(_)
                        | EffectChoiceKind::SacrificePermanents(_)
                        | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                        | EffectChoiceKind::ReturnToHand
                        | EffectChoiceKind::ReturnSnowLands(_)
                        | EffectChoiceKind::ReturnBasicLands(_)
                        | EffectChoiceKind::ReturnLands(_)
                        | EffectChoiceKind::UntapCreatures(_)
                ) || forage::is_forage_cost(spec)
                    || evidence::threshold(spec).is_some()
            }) && let Some(payment) = announcement.payment.take()
                && let Some(phase) = self.pay_activation_route(
                    &mut announcement.item,
                    payment,
                    announcement.counter_payment.clone(),
                    announcement.activation_cost_route,
                )
            {
                let item = announcement.item.clone();
                let route = announcement.activation_cost_route;
                self.state.announcing = Some(announcement);
                self.suspend_activation_payment(
                    item,
                    phase,
                    route,
                    activations::ActivationPaymentCompletion::Announcement,
                );
                return;
            }
            if choose_untaps {
                self.open_activation_untap_cost(announcement);
                return;
            }
            self.pay_additional_cost(&mut announcement);
            announcement.additional_paid = true;
        }
        if let Some(payment) = announcement.payment {
            if announcement.ordered_craft() {
                self.spend_mana_for(
                    announcement.item.controller,
                    payment,
                    self.purpose_for_item(&announcement.item),
                );
            } else if matches!(announcement.item.kind, StackKind::ActivatedAbility { .. }) {
                if let Some(phase) = self.pay_activation_route(
                    &mut announcement.item,
                    payment,
                    announcement.counter_payment.clone(),
                    announcement.activation_cost_route,
                ) {
                    announcement.payment = None;
                    let item = announcement.item.clone();
                    let route = announcement.activation_cost_route;
                    self.state.announcing = Some(announcement);
                    self.suspend_activation_payment(
                        item,
                        phase,
                        route,
                        activations::ActivationPaymentCompletion::Announcement,
                    );
                    return;
                }
            } else {
                let purpose = self.purpose_for_item(&announcement.item);
                self.pay_spell_mana(&mut announcement.item, payment, purpose);
                if announcement.cast_costs.is_none() {
                    self.record_spell_waterbend_costs(&announcement);
                }
            }
        }
        self.finish_paid_announcement(announcement);
    }

    /// Finish the remaining external cost and announcement after an owned
    /// activation payment resumes from a replacement choice.
    pub(super) fn resume_activation_announcement(&mut self, item: SpellView) {
        let mut announcement = self
            .state
            .announcing
            .take()
            .or_rollback("suspended activation announcement");
        announcement.item = item;
        if announcement
            .additional_cost()
            .is_some_and(|spec| matches!(spec.kind, EffectChoiceKind::UntapCreatures(_)))
        {
            self.open_activation_untap_cost(announcement);
            return;
        }
        if announcement.cast_costs.is_none() && !announcement.additional_paid {
            self.pay_additional_cost(&mut announcement);
            announcement.additional_paid = true;
        }
        self.finish_paid_announcement(announcement);
    }

    fn open_activation_untap_cost(&mut self, announcement: Announcement) {
        self.state.pending = Pending::AdditionalCost {
            player: announcement.item.controller,
        };
        self.state.announcing = Some(announcement);
    }

    pub(super) fn finish_paid_announcement(&mut self, mut announcement: Announcement) {
        // Costs may synchronously return exiled Auras/lands. Finish their entry
        // choices before the spell becomes cast and cast observers are collected.
        announcement.payment = None;
        if self.wait_for_cost_tokens(replacements::ResumeMode::CastCosts)
            || self.state.entry_batch.is_some()
        {
            self.state.announcing = Some(announcement);
            return;
        }
        if self.continue_cast_cost_payment(&mut announcement) {
            self.wait_for_cost_tokens(replacements::ResumeMode::CastCosts);
            self.state.announcing = Some(announcement);
            return;
        }
        if announcement.cast_costs.is_none()
            && announcement.item.kind == StackKind::Spell
            && !announcement.additional_paid
        {
            self.pay_additional_cost(&mut announcement);
            if self.wait_for_cost_tokens(replacements::ResumeMode::CastCosts)
                || self.state.entry_batch.is_some()
            {
                announcement.additional_paid = true;
                self.state.announcing = Some(announcement);
                return;
            }
        }
        if let Some(completion) = self.take_paid_contributor_completion(&announcement.item) {
            match completion {
                activations::ActivationPaymentCompletion::Crew(context, loyalty) => {
                    self.finish_paid_crew(announcement.item, context, loyalty)
                }
                activations::ActivationPaymentCompletion::Saddle(selected) => {
                    self.finish_paid_saddle(announcement.item, selected.into())
                }
                _ => unreachable!("contributor completion"),
            }
            return;
        }
        self.state.priority = if announcement.trigger {
            self.state.priority
        } else {
            announcement.item.controller
        };
        if let Some(production) = announcement.production {
            if announcement.mana_output.is_some() {
                self.finish_mana_output(announcement);
                return;
            }
            self.add_announced_mana(&announcement.item, production);
            self.committed_mana_followups(&announcement.item);
            if self.restore_mana_announcement() {
                return;
            }
            if let Some(payment) = &self.state.combat_payment {
                self.state.pending = payment.pending();
                return;
            }
        } else {
            if let Some(provider) = announcement.zero_cast_provider {
                self.use_free_hand_permission(provider);
            }
            if let Some(permission) = announcement.limited_cast_permission.take() {
                match *permission {
                    LimitedCastPermission::FreeHand(source) => {
                        self.use_free_hand_permission(source)
                    }
                    LimitedCastPermission::LibraryTop(permission) => self
                        .use_library_top_cast_permission(announcement.item.controller, permission),
                    LimitedCastPermission::PaidGraveyard(permission) => {
                        self.consume_paid_graveyard_permission(&announcement.item, permission);
                    }
                    LimitedCastPermission::GraveyardSource(play) => {
                        self.use_source_play(announcement.item.controller, play.source, play.kind);
                        if play.kind == SourcePlayKind::GraveyardCastSacrificeCreature {
                            announcement
                                .item
                                .cast
                                .as_mut()
                                .or_rollback("graveyard cast")
                                .exile_on_graveyard = true;
                        }
                        self.grant_graveyard_source_play_trigger(
                            announcement
                                .item
                                .source
                                .or_rollback("graveyard spell")
                                .object,
                            announcement.item.controller,
                            play,
                        );
                    }
                    LimitedCastPermission::LinkedExilePaid(permission) => {
                        let player = announcement.item.controller;
                        match permission.usage {
                            Some(linked_source_casts::LinkedExilePaidUse::Allowance(allowance)) => {
                                self.use_exile_allowance(allowance, player);
                            }
                            Some(linked_source_casts::LinkedExilePaidUse::ControlledAllowance(
                                allowance,
                            )) => {
                                // Already-announced spells can finish even if a mana ability ended this duration.
                                if self.state.linked_choices.as_ref().is_some_and(|state| {
                                    state
                                        .paid_exile_allowances
                                        .iter()
                                        .any(|grant| grant.view.id == allowance)
                                }) {
                                    self.use_exile_allowance(allowance, player);
                                }
                            }
                            Some(linked_source_casts::LinkedExilePaidUse::Collection {
                                ability_origin,
                            }) => {
                                self.use_source_play_with_origin(
                                    player,
                                    permission.source,
                                    SourcePlayKind::CollectedExile,
                                    ability_origin,
                                );
                            }
                            Some(linked_source_casts::LinkedExilePaidUse::SpellOnce {
                                ability_origin,
                            }) => self.use_source_play_with_origin(
                                player,
                                permission.source,
                                SourcePlayKind::LinkedExileSpellOnce,
                                ability_origin,
                            ),
                            Some(linked_source_casts::LinkedExilePaidUse::Class { .. }) | None => {}
                        }
                        if let Some(kind) = permission.entry_counter {
                            let spell = announcement.item.source.or_rollback("paid spell").object;
                            self.record_cast_entry_counters(spell, kind, 1);
                        }
                    }
                }
            }
            self.queue_casualty_copies(&announcement);
            self.queue_conspire_copies(&announcement);
            self.clear_emerge_announcement(&announcement.item);
            self.push_stack_item(announcement.item);
        }
        if announcement.trigger {
            self.continue_trigger_order();
        } else if self.finish_committed_free_cast_offer()
            || self.finish_committed_library_top_play()
        {
            self.run_program();
        } else {
            self.state.pending =
                self.state
                    .resolution_free_casts
                    .as_ref()
                    .map_or(Pending::Priority, |free| Pending::ResolutionCasts {
                        player: free.player,
                    });
            self.state.passes = 0;
        }
    }

    pub(super) fn target_batch_cards<'a>(
        &'a self,
        targets: &'a [BoundTarget],
    ) -> impl Iterator<Item = CardId> + 'a {
        targets
            .iter()
            .copied()
            .filter(|&bound| self.same_target_object(bound))
            .filter_map(|bound| match bound.target {
                Target::Card(id) | Target::Spell(id) => Some(id),
                _ => None,
            })
    }

    pub(super) fn return_graveyard_target_and_shrink(
        &mut self,
        item: &SpellView,
        returned_group: u16,
        creature_group: u16,
    ) {
        let Some(returned) = item
            .targets
            .iter()
            .filter(|bound| bound.group == returned_group)
            .find_map(|&bound| self.subject_target(bound))
            .filter(|&id| self.state.objects[id as usize].zone == Zone::Graveyard)
        else {
            return;
        };
        let events = self.move_objects_raw(&[returned], Zone::Hand);
        let toughness = events.iter().find_map(|event| {
            (event.before.id == returned
                && event.moved
                && event.destination == Zone::Hand
                && event.before.owner == item.controller)
                .then_some(event.before.toughness)
        });
        self.finish_zone_events(&events, &[]);
        if let Some(toughness) = toughness
            && let Some(creature) = item
                .targets
                .iter()
                .filter(|bound| bound.group == creature_group)
                .find_map(|&bound| self.subject_target(bound))
                .filter(|&id| self.on_battlefield(id))
        {
            let delta = toughness
                .checked_neg()
                .capacity("returned toughness exhausted");
            self.state.objects[creature as usize].growth += Stats {
                power: delta,
                toughness: delta,
            };
        }
    }

    pub(super) fn move_target_batch(&mut self, item: &SpellView, movement: TargetMove) {
        match movement {
            TargetMove::Destroy { regenerate: true } => {
                self.destroy_targets_outcome(&item.targets);
            }
            TargetMove::Destroy { regenerate: false } => {
                self.destroy_without_regeneration(&item.targets);
            }
            TargetMove::ExileLinked => self.exile_targets_linked(item, false),
            TargetMove::Battlefield(spec) => {
                let moves: Vec<_> = self
                    .target_batch_cards(&item.targets)
                    .map(|id| self.return_entry_move(id, item.controller, spec))
                    .collect();
                if moves.len() > 1
                    && let Some(frame) = self.state.active_resolution_mut().search_result.as_mut()
                    && frame.capture_next_entry
                {
                    // The entry transaction captures the first origin. Register
                    // each additional one before replacement choices begin.
                    frame.blink_companions.extend(
                        moves
                            .iter()
                            .skip(1)
                            .map(|entry| (entry.before.reference, None)),
                    );
                }
                self.stage_entries(moves, None);
            }
            TargetMove::Hand
            | TargetMove::HandCountedForController
            | TargetMove::HandRememberTargetManaValue
            | TargetMove::HandProhibitNameUntilNextTurn
            | TargetMove::Exile
            | TargetMove::ExileCounting { .. } => {
                let counted_hand = movement == TargetMove::HandCountedForController;
                let mut seen = linear::IdSet::default();
                let ids: Vec<_> = self
                    .target_batch_cards(&item.targets)
                    .filter(|&id| !counted_hand || seen.insert(id))
                    .collect();
                let prohibit_name = movement == TargetMove::HandProhibitNameUntilNextTurn;
                let remember_mana_value = movement == TargetMove::HandRememberTargetManaValue;
                if remember_mana_value {
                    let mana_value = ids.first().map_or(0, |&id| self.object_mana_value(id));
                    self.state.active_resolution_mut().moved_count = Some(mana_value);
                }
                let destination = if movement == TargetMove::Hand
                    || counted_hand
                    || prohibit_name
                    || remember_mana_value
                {
                    Zone::Hand
                } else {
                    Zone::Exile
                };
                let events = self.move_objects_raw(&ids, destination);
                if let TargetMove::ExileCounting {
                    kinds,
                    require_exile,
                } = movement
                {
                    let count = events
                        .iter()
                        .filter(|event| {
                            event.was_card
                                && event.before.kinds & kinds != 0
                                && (!require_exile
                                    || (event.moved && event.destination == Zone::Exile))
                        })
                        .count();
                    self.state.active_resolution_mut().moved_count =
                        Some(count.try_into().capacity("exile count exhausted"));
                } else if prohibit_name {
                    // This is a separate instruction from the return. The spell
                    // ban applies even when the target did not reach a hand.
                    for event in &events {
                        if event.before.zone == Zone::Battlefield {
                            self.prohibit_owner_casting_name(
                                item.controller,
                                event.before.owner,
                                event.before.name(),
                            );
                        }
                    }
                } else if counted_hand {
                    // A melded or merged permanent can return multiple
                    // physical cards. Follow its exact arrivals before any
                    // departure triggers can change the destinations again.
                    let count = events
                        .iter()
                        .filter(|event| event.moved && event.destination == Zone::Hand)
                        .flat_map(ZoneChange::objects_after)
                        .filter(|&after| {
                            let object = &self.state.objects[after.card as usize];
                            object.generation == after.generation
                                && object.zone == Zone::Hand
                                && object.owner == item.controller
                                && object.is_card()
                        })
                        .count();
                    self.state.active_resolution_mut().moved_count =
                        Some(count.try_into().capacity("returned card count exhausted"));
                }
                self.finish_zone_events(&events, &[]);
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Current immutable recipe plus any rules abilities acquired in the current zone.
    pub(super) fn object_has_rules_abilities(&self, id: CardId) -> bool {
        let object = &self.state.objects[id as usize];
        if object.card.has_rules_abilities()
            || zone_replacements::has_granted_madness(self, id)
            || ability_evaluation::has_graveyard_activation_grant(self, id)
            || self.copy_recipe(self.object_ref(id)).is_some_and(|recipe| {
                recipe.exceptions.retained_activation.is_some()
                    || recipe.exceptions.equip_generic_reduction != 0
                    || recipe.exceptions.add_keywords != Keywords::NONE
                    || ((recipe.exceptions.construct_bonuses != 0
                        || recipe.copied_trigger_group.is_some())
                        && self.printed_abilities_available(id))
            })
        {
            return true;
        }
        if object.zone == Zone::Library
            && self.top_library_card(object.owner) == Some(id)
            && self.can_plot_library_top(object.owner)
        {
            return true;
        }
        // Escape is an ability even when casting is prohibited or the cost
        // is unaffordable. Only the owner's nonland cards receive the grant.
        if object.zone == Zone::Graveyard
            && object.is_card()
            && !object.card.is_land()
            && !self.escape_grants(object.owner).is_empty()
        {
            return true;
        }
        // Existing graveyard cast rows grant flashback-like abilities, rather than
        // merely allowing an out-of-zone cast. They count even while unusable.
        object.zone == Zone::Graveyard
            && self
                .state
                .graveyard_cast_permissions
                .as_ref()
                .is_some_and(|rows| {
                    rows.iter().any(|row| {
                        row.object == self.object_ref(id)
                            && matches!(
                                row.kind,
                                crate::cards::GraveyardCastKind::Flashback
                                    | crate::cards::GraveyardCastKind::FlashbackZero
                                    | crate::cards::GraveyardCastKind::Harmonize
                            )
                            && row.available_at(self.state.turn)
                    })
                })
    }
    pub(super) fn object_search_filter_matches(
        &self,
        filter: crate::SearchFilter,
        id: CardId,
    ) -> bool {
        linear::evaluate(
            filter,
            |f| match f {
                crate::SearchFilter::AllOf(terms) => linear::Term::All(terms),
                crate::SearchFilter::AnyOf(terms) => linear::Term::Any(terms),
                _ => linear::Term::Leaf,
            },
            |filter| match filter {
                crate::SearchFilter::CreaturePowerOrToughnessAtLeast(minimum) => {
                    if self.current_kinds(id) & 1 == 0 {
                        return false;
                    }
                    let stats = self.stats(id);
                    stats.power.max(stats.toughness) >= i128::from(minimum)
                }
                crate::SearchFilter::NoAbilities => !self.object_has_rules_abilities(id),
                crate::SearchFilter::Historic => {
                    ability_world::CharacteristicWorld::historic(self, id)
                }
                crate::SearchFilter::Snow => ability_world::CharacteristicWorld::snow(self, id),
                crate::SearchFilter::Subtype(subtype) => self.has_subtype(id, subtype),
                crate::SearchFilter::NonSubtype(subtype) => !self.has_subtype(id, subtype),
                crate::SearchFilter::AllOf(_) | crate::SearchFilter::AnyOf(_) => unreachable!(),
                filter => filter.matches_with_kinds(self.state.objects[id as usize].card, || {
                    self.current_kinds(id)
                }),
            },
        )
    }
}
