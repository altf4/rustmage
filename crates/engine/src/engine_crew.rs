//! Non-targeting Crew costs and sparse exact-incarnation layer-4 animation.
use super::ability_world::CharacteristicWorld;
use super::characteristic_query::CharacteristicQuery;
use super::saddle::PowerSum;
use super::*;
use crate::cards::StaticAbilityFragment;

/// Printed crew/saddle bonuses are qualified by the subject's current subtype.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ContributorSubject {
    Vehicle,
    Mount,
    Other,
}

impl ContributorSubject {
    pub(super) fn for_cost(saddle: bool, has_subtype: bool) -> Self {
        match (saddle, has_subtype) {
            (_, false) => Self::Other,
            (true, true) => Self::Mount,
            (false, true) => Self::Vehicle,
        }
    }
}

fn contributor_eligible<W: CharacteristicWorld + ?Sized>(
    world: &W,
    excluded: Option<ObjectRef>,
    actor: Player,
    object: ObjectRef,
    restricted: &linear::IdSet,
) -> bool {
    let candidate = world.object(object.card);
    Some(object) != excluded
        && world.reference(object.card) == object
        && candidate.zone == Zone::Battlefield
        && candidate.controller == actor
        && !candidate.tapped
        && world.kinds(object.card) & 1 != 0
        && !restricted.contains(linear::identity(Some(object)))
}

/// Collect the affected incarnations once for this immutable contributor world.
fn restricted_contributors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    query: &CharacteristicQuery<'_, W>,
    subject: ContributorSubject,
) -> linear::IdSet {
    let mut restricted = linear::IdSet::default();
    if subject != ContributorSubject::Vehicle {
        return restricted;
    }
    let prohibits = |fragment: &StaticAbilityFragment| {
        matches!(fragment, StaticAbilityFragment::AttachedCannotCrewVehicles)
    };
    for &source in legality_work::rows(world.attachment_sources()) {
        let provider = world.object(source);
        if let Some(recipient) = provider.attached_to
            && !restricted.contains(linear::identity(Some(recipient)))
            && provider.card.static_fragments().any(prohibits)
            && world.reference(recipient.card) == recipient
            && world.attached(world.reference(source), recipient.card)
            && query.continuous_fragment_available(source, prohibits)
        {
            restricted.insert(linear::identity(Some(recipient)));
        }
    }
    restricted
}

pub(super) fn contribution_terms<W: CharacteristicWorld + ?Sized>(
    world: &W,
    query: &CharacteristicQuery<'_, W>,
    card: CardId,
    subject: ContributorSubject,
) -> (i128, i128) {
    let uses_toughness = |fragment: &StaticAbilityFragment| {
        matches!(fragment, StaticAbilityFragment::CrewSaddleWithToughness)
            || (subject == ContributorSubject::Vehicle
                && matches!(fragment, StaticAbilityFragment::CrewVehiclesWithToughness))
    };
    if subject != ContributorSubject::Other
        && world
            .definition(card)
            .static_fragments()
            .any(uses_toughness)
        && query.continuous_fragment_available(card, uses_toughness)
    {
        return (query.stats(card).toughness, 0);
    }
    let bonus = match subject {
        ContributorSubject::Other => 0,
        ContributorSubject::Mount | ContributorSubject::Vehicle => {
            let keywords = query.keywords(card);
            let both = keywords.contains(Keywords::CREW_SADDLE_PLUS_TWO);
            let vehicles = subject == ContributorSubject::Vehicle
                && keywords.contains(Keywords::CREW_VEHICLES_PLUS_TWO);
            2 * (i128::from(both) + i128::from(vehicles))
        }
    };
    (query.stats(card).power, bonus)
}

/// The maximum positive Crew contribution in one priority menu. Retain
/// each exact contributor's terms so an animated Vehicle cannot crew itself.
#[derive(Default)]
pub(super) struct PlainCrewPreflight {
    total: PowerSum,
    by_object: linear::IdMap<(i128, i128)>,
    named_taxes: std::collections::BTreeSet<&'static str>,
}

impl PlainCrewPreflight {
    pub(super) fn new(game: &Game, actor: Player) -> Option<Self> {
        let mut result = Self::default();
        for &id in legality_work::rows(&game.state.static_sources) {
            let provider = &game.state.objects[id as usize];
            if provider.zone != Zone::Battlefield {
                continue;
            }
            if game.state.active != actor
                && provider.controller == game.state.active
                && game.active_rule_fragment(id, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(amount)
                            if *amount != 0
                    )
                })
            {
                // An actual mana cost can change the available contributors
                // during payment. Use the ordinary projected funding path.
                return None;
            }
            if let Some(EntryChoiceValue::CardName(name)) = game.entry_value(game.object_ref(id))
                && game.active_rule_fragment(id, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::NamedActivationGenericIncrease(amount)
                            | StaticAbilityFragment::NamedNonmanaActivationGenericIncrease(amount)
                            if *amount != 0
                    )
                })
            {
                result.named_taxes.extend(linear::name_keys(name.as_str()));
            }
        }

        let subject = ContributorSubject::Vehicle;
        let query = game.characteristic_query().with_contributor_index();
        let restricted = restricted_contributors(game, &query, subject);
        for index in 0..game.state.objects.len() {
            let id = index as CardId;
            let object = game.object_ref(id);
            if contributor_eligible(game, None, actor, object, &restricted) {
                let (base, bonus) = contribution_terms(game, &query, id, subject);
                if base > 0 || base + bonus > 0 {
                    result.total.add(base);
                    result.total.add(bonus);
                    *result.by_object.entry(linear::identity(Some(object))) = (base, bonus);
                }
            }
        }
        Some(result)
    }

    fn excludes_source(&self, source: ObjectRef, minimum: u16) -> bool {
        let mut total = self.total;
        if let Some(&(base, bonus)) = self.by_object.get(linear::identity(Some(source))) {
            // A positive contribution can include a small negative base.
            total.add(-base);
            total.add(-bonus);
        }
        total.enough(minimum)
    }
}

impl Game {
    /// For a plain printed Crew announcement, no other cost can change the
    /// live contributors. The transaction still prepares payment normally.
    pub(super) fn plain_crew_fundable(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        slot: u16,
        ability: &ActivatedAbility,
    ) -> Option<bool> {
        let minimum = ability.crew_minimum()?;
        if *ability != ActivatedAbility::untargeted(ActivationCost::ZERO, ability.program)
            || self.state.pending != Pending::Priority
            || self.state.announcing.is_some()
            || self
                .state
                .crew
                .as_ref()
                .is_some_and(|crew| crew.payment.is_some())
            || ability_evaluation::attachment_costs(self)
                .is_some_and(|costs| costs.activation(source.card) != 0)
            || definition.activation_snow_cost(slot) != 0
            || legality_work::rows(definition.power_up_abilities()).contains(&slot)
            || self.has_loyalty_crew_cost(source, actor)
            || !self.crew_saddle_subject_matches(source, "Vehicle", false)
        {
            return None;
        }

        let preflight = ability_evaluation::plain_crew_preflight(self, actor)?;
        if !preflight.named_taxes.is_empty()
            && linear::name_keys(self.object_name(source.card)).any(|name| {
                legality_work::charge(1);
                preflight.named_taxes.contains(name)
            })
        {
            return None;
        }
        Some(preflight.excludes_source(source, minimum))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrewContext {
    pub contributors: Vec<ObjectRef>,
    /// None means the exact signed sum is outside i128, not that it was clamped.
    pub paid_power: Option<i128>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CrewContext {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.contributors.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrewHistory {
    pub vehicle: ObjectRef,
    /// At least one Crew ability of this incarnation has resolved this turn.
    pub resolved: bool,
    /// Distinct exact creatures that paid a Crew cost this turn, even if countered.
    pub contributors: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrewChoiceView {
    pub source: ObjectRef,
    pub minimum: u16,
    pub selected: Vec<ObjectRef>,
    pub selected_power: Option<i128>,
    pub can_finish: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum LoyaltyCrewCost {
    #[default]
    Unavailable,
    Available,
    Selected(ObjectRef),
}

impl LoyaltyCrewCost {
    fn selected(self) -> Option<ObjectRef> {
        match self {
            Self::Selected(walker) => Some(walker),
            _ => None,
        }
    }
}

pub(super) fn can_remove_crew_loyalty<W: CharacteristicWorld + ?Sized>(
    world: &W,
    payer: Player,
    walker: ObjectRef,
) -> bool {
    let object = world.object(walker.card);
    object.zone == Zone::Battlefield
        && object.controller == payer
        && world.reference(walker.card) == walker
        && world.counter_count(walker.card, CounterKind::Loyalty) > 0
        && world.kinds(walker.card) & PermanentType::Planeswalker.mask() != 0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CrewPayment {
    pub loyalty: LoyaltyCrewCost,
    pub source: ObjectRef,
    pub actor: Player,
    pub minimum: u16,
    pub selected: legality_work::Rows<ObjectRef>,
    pub complete: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct ContributorSelection {
    pub loyalty: LoyaltyCrewCost,
    pub source: ObjectRef,
    pub actor: Player,
    pub minimum: u16,
    pub selected: legality_work::Rows<ObjectRef>,
    pub complete: bool,
    pub saddle: bool,
    pub source_subtype: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ContributorSelection {
    pub(super) fn payable<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
    ) -> bool {
        match self.loyalty {
            LoyaltyCrewCost::Selected(walker) => {
                return can_remove_crew_loyalty(world, self.actor, walker);
            }
            LoyaltyCrewCost::Available
                if self.selected.is_empty()
                    && !self.complete
                    && (0..world.game().state.objects.len())
                        .map(|id| world.reference(id as CardId))
                        .any(|walker| can_remove_crew_loyalty(world, self.actor, walker)) =>
            {
                return true;
            }
            _ => {}
        }
        self.powers(world, |_, _, _, _| {})
            .is_some_and(|(paid, maximum)| {
                let power = if self.complete { paid } else { maximum };
                power.enough(self.minimum)
            })
    }

    /// The maximum uses all positive, still available contributions. A
    /// proposed nonpositive crewer must be added to that bound exactly once.
    pub(super) fn powers<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        mut option: impl FnMut(ObjectRef, i128, i128, bool),
    ) -> Option<(PowerSum, PowerSum)> {
        ability_evaluation::during_visit(world, || {
            let subject = ContributorSubject::for_cost(
                self.saddle,
                world.crew_saddle_subject_matches(
                    self.source,
                    if self.saddle { "Mount" } else { "Vehicle" },
                    self.source_subtype,
                ),
            );
            let query = CharacteristicQuery::in_world(world).with_contributor_index();
            let restricted = restricted_contributors(world, &query, subject);
            let mut paid = PowerSum::default();
            let mut maximum = PowerSum::default();
            let selected = linear::IdSet::objects(&self.selected);
            if self.selected.iter().any(|&r| {
                !contributor_eligible(world, Some(self.source), self.actor, r, &restricted)
            }) {
                return None;
            }
            for id in 0..world.game().state.objects.len() {
                let id = id as CardId;
                let reference = world.reference(id);
                if !contributor_eligible(
                    world,
                    Some(self.source),
                    self.actor,
                    reference,
                    &restricted,
                ) {
                    continue;
                }
                let chosen = selected.contains(linear::identity(Some(reference)));
                let (base, bonus) = contribution_terms(world, &query, id, subject);
                let positive = base > 0 || base + bonus > 0;
                if chosen {
                    paid.add(base);
                    paid.add(bonus);
                } else {
                    option(reference, base, bonus, positive);
                }
                if chosen || positive {
                    maximum.add(base);
                    maximum.add(bonus);
                }
            }
            Some((paid, maximum))
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CrewState {
    pub animated: legality_work::Rows<ObjectRef>,
    pub history: legality_work::Rows<CrewHistory>,
    pub payment: Option<Box<CrewPayment>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CrewState {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.animated.len() * std::mem::size_of::<ObjectRef>()
            + self.history.len() * std::mem::size_of::<CrewHistory>()
            + self
                .history
                .iter()
                .map(|h| h.contributors.len())
                .sum::<usize>()
                * std::mem::size_of::<ObjectRef>()
            + self.payment.as_ref().map_or(0, |p| {
                std::mem::size_of::<CrewPayment>()
                    + p.selected.len() * std::mem::size_of::<ObjectRef>()
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectView {
    pub fn is_creature(&self) -> bool {
        self.kinds & 1 != 0
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DamageFacts {
    pub fn is_creature(self) -> bool {
        self.kinds & 1 != 0
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn contributor_source_facts(&self, source: ObjectRef) -> Option<DamageFacts> {
        self.state
            .announcing
            .iter()
            .map(|a| &a.item)
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|frames| frames.iter().map(|f| &f.announcement.item)),
            )
            .filter_map(|item| item.source)
            .find(|packet| packet.object == source)
            .map(|packet| packet.facts)
    }
    pub(super) fn contributor_sum(
        &self,
        source: ObjectRef,
        actor: Player,
        selected: &[ObjectRef],
        saddle: bool,
        maximum: bool,
        fallback: Option<DamageFacts>,
    ) -> PowerSum {
        use ability_world::CharacteristicWorld;
        let subtype = if saddle { "Mount" } else { "Vehicle" };
        let fallback = fallback
            .or_else(|| self.contributor_source_facts(source))
            .is_some_and(|facts| facts.has_subtype(subtype));
        let subject = ContributorSubject::for_cost(
            saddle,
            self.crew_saddle_subject_matches(source, subtype, fallback),
        );
        ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query().with_contributor_index();
            let restricted = restricted_contributors(self, &query, subject);
            let selected = linear::IdSet::objects(selected);
            let mut sum = PowerSum::default();
            for id in 0..self.state.objects.len() {
                let id = id as CardId;
                let object = self.object_ref(id);
                if !contributor_eligible(self, Some(source), actor, object, &restricted) {
                    continue;
                }
                let chosen = selected.contains(linear::identity(Some(object)));
                let (base, bonus) = contribution_terms(self, &query, id, subject);
                let positive = base > 0 || base + bonus > 0;
                if chosen || maximum && positive {
                    sum.add(base);
                    sum.add(bonus);
                }
            }
            sum
        })
    }
    pub(super) fn contributor_requirement(
        &self,
        goal: &FundingGoal,
    ) -> Option<Box<ContributorSelection>> {
        let (source, ability, _, definition, ..) = goal.source.as_ref()?;
        let rules = definition.activation(*ability);
        let (minimum, saddle) = rules
            .crew_minimum()
            .map(|n| (n, false))
            .or_else(|| rules.saddle_minimum().map(|n| (n, true)))?;
        let mut selection = ContributorSelection {
            loyalty: if !saddle && self.has_loyalty_crew_cost(*source, goal.actor) {
                LoyaltyCrewCost::Available
            } else {
                LoyaltyCrewCost::Unavailable
            },
            source: *source,
            actor: goal.actor,
            minimum,
            saddle,
            source_subtype: self.contributor_source_facts(*source).map_or_else(
                || {
                    self.on_battlefield(source.card)
                        && self.object_ref(source.card) == *source
                        && self.has_subtype(source.card, if saddle { "Mount" } else { "Vehicle" })
                },
                |facts| facts.has_subtype(if saddle { "Mount" } else { "Vehicle" }),
            ),
            selected: Default::default(),
            complete: false,
        };
        if saddle {
            if let Some(p) = self
                .state
                .saddle_payment
                .as_deref()
                .filter(|p| p.source == *source && p.actor == goal.actor)
            {
                selection.selected = p.selected.clone();
                selection.complete = p.complete;
            }
        } else if let Some(p) = self
            .state
            .crew
            .as_ref()
            .and_then(|c| c.payment.as_deref())
            .filter(|p| p.source == *source && p.actor == goal.actor)
        {
            selection.loyalty = p.loyalty;
            selection.selected = p.selected.clone();
            selection.complete = p.complete;
        }
        Some(Box::new(selection))
    }
    /// One borrowed query serves real objects and speculative funding overlays.
    pub(super) fn object_kinds(&self, id: CardId, object: &Object) -> u16 {
        characteristic_layers::kinds(self, id, object)
    }

    pub(super) fn current_kinds(&self, id: CardId) -> u16 {
        self.object_kinds(id, &self.state.objects[id as usize])
    }
    pub(super) fn is_creature(&self, id: CardId) -> bool {
        self.current_kinds(id) & 1 != 0
    }
    fn has_loyalty_crew_cost(&self, source: ObjectRef, actor: Player) -> bool {
        let accepts_loyalty = |fragment: &StaticAbilityFragment| {
            matches!(fragment, StaticAbilityFragment::CrewLoyaltyAlternative)
        };
        self.on_battlefield(source.card)
            && self.object_ref(source.card) == source
            && self.state.objects[source.card as usize].controller == actor
            && self
                .definition(source.card)
                .static_fragments()
                .any(accepts_loyalty)
            && self.fragment_available(source.card, accepts_loyalty)
    }

    fn vehicle_contributor_restrictions(&self, source: ObjectRef) -> linear::IdSet {
        let subject = ContributorSubject::for_cost(
            false,
            self.crew_saddle_subject_matches(source, "Vehicle", false),
        );
        restricted_contributors(self, &self.characteristic_query(), subject)
    }
    #[cfg(feature = "test-support")]
    pub(super) fn crew_fundable(&self, source: ObjectRef, actor: Player, minimum: u16) -> bool {
        if minimum == 0 {
            return true;
        }
        let restricted = self.vehicle_contributor_restrictions(source);
        let mut sum = PowerSum::default();
        for id in 0..self.state.objects.len() {
            let r = self.object_ref(id as CardId);
            if contributor_eligible(self, Some(source), actor, r, &restricted) {
                sum.add(
                    self.crew_saddle_power(r.card, source.card, "Vehicle")
                        .max(0),
                );
                if sum.enough(minimum) {
                    return true;
                }
            }
        }
        false
    }
    fn crew_valid(&self) -> bool {
        let Some(p) = self.state.crew.as_ref().and_then(|c| c.payment.as_deref()) else {
            return false;
        };
        self.on_battlefield(p.source.card)
            && self.object_ref(p.source.card) == p.source
            && self.state.objects[p.source.card as usize].controller == p.actor
            && (p.selected.is_empty() || {
                let restricted = self.vehicle_contributor_restrictions(p.source);
                p.selected
                    .iter()
                    .all(|&r| contributor_eligible(self, Some(p.source), p.actor, r, &restricted))
            })
    }
    fn crew_sum(&self, maximum: bool) -> PowerSum {
        let p = self
            .state
            .crew
            .as_ref()
            .or_rollback("crew")
            .payment
            .as_ref()
            .or_rollback("payment");
        self.contributor_sum(p.source, p.actor, &p.selected, false, maximum, None)
    }
    pub(super) fn crew_choice(&self, viewer: Player) -> Option<CrewChoiceView> {
        let viewer = self.choice_information_player(viewer);
        let p = self.state.crew.as_ref()?.payment.as_ref()?;
        if p.actor != viewer || self.semantic_actor() != Some(viewer) {
            return None;
        }
        self.choice_hint(|| {
            let sum = self.crew_sum(false);
            Some(CrewChoiceView {
                source: p.source,
                minimum: p.minimum,
                selected: p.selected.to_vec(),
                selected_power: sum.represented(),
                can_finish: !p.complete
                    && self.crew_valid()
                    && self.contributor_selection_fundable(&p.selected, true),
            })
        })
    }
    pub(super) fn visit_crew_actions(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        self.crew_valid() && self.visit_contributors(proposed, emit)
    }
    pub(super) fn start_crew_payment(&mut self) -> bool {
        let Some(a) = &self.state.announcing else {
            return false;
        };
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return false;
        };
        let Some(minimum) = a
            .item
            .source
            .or_rollback("cost announcement has object source")
            .card
            .activation(ability)
            .crew_minimum()
        else {
            return false;
        };
        assert!(a.pay_window && a.item.targets.is_empty());
        if self
            .state
            .crew
            .as_ref()
            .and_then(|c| c.payment.as_ref())
            .is_some()
        {
            return false;
        }
        let source = a.item.source.or_rollback("Crew source").object;
        let actor = a.item.controller;
        let loyalty = if self.has_loyalty_crew_cost(source, actor) {
            LoyaltyCrewCost::Available
        } else {
            LoyaltyCrewCost::Unavailable
        };
        let state = self.state.crew.get_or_insert_with(Default::default);
        state.payment = Some(Box::new(CrewPayment {
            loyalty,
            source,
            actor,
            minimum,
            selected: Default::default(),
            complete: false,
        }));
        self.state.pending = Pending::Crew {
            player: a.item.controller,
        };
        true
    }
    pub(super) fn choose_crewer(&mut self, object: ObjectRef) {
        let p = self
            .state
            .crew
            .as_mut()
            .or_rollback("crew")
            .payment
            .as_mut()
            .or_rollback("payment");
        p.selected
            .try_reserve(1)
            .capacity("Crew selection capacity exhausted");
        p.selected.push(object);
    }
    pub(super) fn choose_crew_loyalty(&mut self, walker: ObjectRef) {
        let payment = self
            .state
            .crew
            .as_mut()
            .and_then(|crew| crew.payment.as_mut())
            .or_rollback("Crew payment");
        payment.loyalty = LoyaltyCrewCost::Selected(walker);
        self.finish_crew_payment();
    }

    pub(super) fn finish_crew_payment(&mut self) {
        assert!(self.crew_valid());
        let p = self
            .state
            .crew
            .as_ref()
            .or_rollback("crew")
            .payment
            .as_ref()
            .or_rollback("payment");
        let loyalty = p.loyalty.selected();
        assert!(loyalty.map_or_else(
            || self.contributor_selection_fundable(&p.selected, true),
            |walker| self.crew_loyalty_fundable(walker),
        ));
        let actor = p.actor;
        let free = self
            .state
            .announcing
            .as_ref()
            .or_rollback("active announcement")
            .total_cost
            .or_rollback("frozen Crew cost")
            == ManaCost {
                colored: [0; 6],
                generic: 0,
            };
        if free && (loyalty.is_some() || self.crew_sum(false).enough(p.minimum)) {
            let sum = self.crew_sum(false);
            let p = self
                .state
                .crew
                .as_mut()
                .or_rollback("crew")
                .payment
                .take()
                .or_rollback("payment");
            let mut a = self
                .state
                .announcing
                .take()
                .or_rollback("active announcement");
            let context = CrewContext {
                contributors: p.selected.into(),
                paid_power: sum.represented(),
            };
            if let Some(phase) = self.pay_activation(&mut a.item, [0; 6], Counters::default()) {
                self.suspend_activation_payment(
                    a.item,
                    phase,
                    ActivationCostRoute::Printed,
                    activations::ActivationPaymentCompletion::Crew(context, loyalty),
                );
                return;
            }
            self.finish_paid_crew(a.item, context, loyalty);
            return;
        }
        self.state
            .crew
            .as_mut()
            .or_rollback("crew")
            .payment
            .as_mut()
            .or_rollback("payment")
            .complete = true;
        self.state.pending = Pending::PayCosts { player: actor };
    }
    pub(super) fn take_paid_contributor_completion(
        &mut self,
        item: &SpellView,
    ) -> Option<activations::ActivationPaymentCompletion> {
        let source = item.source?;
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return None;
        };
        let rules = source.card.activation(ability);
        if rules.crew_minimum().is_some()
            && self
                .state
                .crew
                .as_ref()
                .and_then(|c| c.payment.as_deref())
                .is_some_and(|p| {
                    p.complete && p.source == source.object && p.actor == item.controller
                })
        {
            let p = self.state.crew.as_ref()?.payment.as_ref()?;
            let sum = self.contributor_sum(
                p.source,
                p.actor,
                &p.selected,
                false,
                false,
                Some(source.facts),
            );
            let p = self.state.crew.as_mut()?.payment.take()?;
            let loyalty = p.loyalty.selected();
            assert!(loyalty.is_some() || sum.enough(p.minimum));
            return Some(activations::ActivationPaymentCompletion::Crew(
                CrewContext {
                    contributors: p.selected.into(),
                    paid_power: sum.represented(),
                },
                loyalty,
            ));
        }
        if rules.saddle_minimum().is_some()
            && self.state.saddle_payment.as_deref().is_some_and(|p| {
                p.complete && p.source == source.object && p.actor == item.controller
            })
        {
            let p = self.state.saddle_payment.take()?;
            return Some(activations::ActivationPaymentCompletion::Saddle(p.selected));
        }
        None
    }

    pub(super) fn finish_paid_crew(
        &mut self,
        mut item: SpellView,
        context: CrewContext,
        loyalty: Option<ObjectRef>,
    ) {
        if let Some(walker) = loyalty {
            assert!(can_remove_crew_loyalty(self, item.controller, walker));
            self.pay_counters(walker.card, &Counters::of(CounterKind::Loyalty, 1));
        }
        let source = item.source.or_rollback("Crew has an object source");
        let history = &mut self.crew_history_mut(source.object).contributors;
        crew_participants::remember_paid_contributors(history, &context.contributors);
        self.tap_crew_saddle_participants(item.controller, source, &context.contributors, false);
        item.crew = Some(Box::new(context));
        self.state.priority = item.controller;
        self.push_stack_item(item);
        self.state.pending = Pending::Priority;
        self.state.passes = 0;
    }
    fn crew_history_mut(&mut self, vehicle: ObjectRef) -> &mut CrewHistory {
        let history = &mut self.state.crew.get_or_insert_with(Default::default).history;
        let index = history
            .iter()
            .position(|entry| entry.vehicle == vehicle)
            .unwrap_or_else(|| {
                history
                    .try_reserve(1)
                    .capacity("Crew history capacity exhausted");
                history.push(CrewHistory {
                    vehicle,
                    resolved: false,
                    contributors: Vec::new(),
                });
                history.len() - 1
            });
        &mut history[index]
    }

    pub(super) fn crew_contributors(&self, vehicle: ObjectRef) -> &[ObjectRef] {
        self.state
            .crew
            .as_ref()
            .and_then(|state| state.history.iter().find(|row| row.vehicle == vehicle))
            .map_or(&[], |row| legality_work::rows(&row.contributors))
    }

    pub(super) fn crewed_vehicle_attack_triggers(&mut self, declared: &[AttackDeclaration]) {
        if self
            .state
            .crew
            .as_ref()
            .is_none_or(|state| state.history.is_empty())
        {
            return;
        }
        for attack in declared {
            let vehicle = self.object_ref(attack.card);
            let contributors = self.crew_contributors(vehicle);
            if contributors.is_empty() || !self.has_subtype(attack.card, "Vehicle") {
                continue;
            }
            // The paid cost relates two incarnations, regardless of who
            // controls either one now or whether the activation resolved.
            let observers: Vec<_> = contributors
                .iter()
                .filter(|crewer| {
                    self.on_battlefield(crewer.card)
                        && self.object_ref(crewer.card) == **crewer
                        && self.has_trigger(crewer.card, |ability| {
                            ability.condition.event() == TriggerCondition::CrewedVehicleAttacks
                        })
                })
                .map(|crewer| self.object_view(crewer.card))
                .collect();
            for source in observers {
                for (index, ability) in source.trigger_templates() {
                    if ability.condition.event() == TriggerCondition::CrewedVehicleAttacks
                        && self.queue_attack_trigger_from(&source, index, None)
                    {
                        self.state.pending_trigger_mut().refer_objects([vehicle]);
                    }
                }
            }
        }
    }
    pub(super) fn forget_vehicle_animation(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.crew
            && let Ok(at) = state.animated.binary_search(&object)
        {
            state.animated.remove(at);
        }
    }
    pub(super) fn expire_vehicle_animation(&mut self) -> bool {
        let Some(state) = &mut self.state.crew else {
            return false;
        };
        let changed = !state.animated.is_empty();
        state.animated.clear();
        changed
    }
    pub(super) fn clear_crew_history(&mut self) {
        if let Some(state) = &mut self.state.crew {
            state.history.clear();
            if state.animated.is_empty() && state.payment.is_none() {
                self.state.crew = None;
            }
        }
    }
    pub(super) fn resolve_crew(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id) || self.object_ref(source.id) != source.object {
            return;
        }
        self.animate_source(
            item,
            crate::cards::AnimationSpec {
                artifact: true,
                creature_types: crate::cards::AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::NONE,
                duration: crate::cards::AnimationDuration::EndOfTurn,
            },
        );
        let state = self.state.crew.get_or_insert_with(Default::default);
        if let Err(at) = state.animated.binary_search(&source.object) {
            state
                .animated
                .try_reserve(1)
                .capacity("Vehicle animation capacity exhausted");
            state.animated.insert(at, source.object);
        }
        let first = !std::mem::replace(&mut self.crew_history_mut(source.object).resolved, true);
        let current = self.object_view(source.id);
        for (index, ability) in current.trigger_templates() {
            if let TriggerCondition::SelfBecomesCrewed { first_each_turn } =
                ability.condition.event()
                && (!first_each_turn || first)
            {
                self.queue_trigger(&current, index);
            }
        }
    }
}
