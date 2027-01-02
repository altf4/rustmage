//! Check one payment order for declared nonmana clauses. Each submitted
//! choice is authoritative. No permutations of objects, rows or counters.
use super::*;
use crate::cards::ZoneReplacementRule;
use ability_world::CharacteristicWorld;

#[cfg(feature = "test-support")]
thread_local! {
    /// Count complete graveyard groups projected while looking for a later cost.
    pub static TEST_GRAVEYARD_GROUP_PROJECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static TEST_CRAFT_GROUP_PROJECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static TEST_BLIGHT_SUBJECT_ROWS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}

// Each projected rule may inspect the whole board. Check a fixed number
// in the declared order. Very wide payment interactions require the player
// to supply resources or commit choices before asking for another preview.
pub(in crate::engine) const MAX_COST_CLAUSES: usize = 16;
pub(in crate::engine) const MAX_DEPARTURES: usize = 32;

#[derive(Clone, Copy)]
enum CostMoveCompletion {
    GainLife(Player, u8),
    CreateToken(replacements::DeathToken),
}
type CostMoveDestination = (Option<Zone>, Option<CostMoveCompletion>);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
enum CostWeight {
    PrintedManaValue,
    LiveManaValue,
    ManaSymbols(crate::cards::ChoiceColor),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct CostContext {
    actor: Player,
    life_cost_kind: life_loss::CostKind,
    source: ObjectRef,
    // A borrowed activation is priced before it becomes the live
    // announcement. Keep its frozen text in this projected world.
    words: TextChanges,
    source_tap_reserved: bool,
    /// Preserve the declared sacrifice group after binding its X to a fixed count.
    activation_sacrifice_x: bool,
    source_counter_reservation: Counters,
    clauses: legality_work::Rows<CastCostRow>,
    active: Option<u16>,
    casualty: legality_work::Rows<CasualtyDeclaration>,
    conspire: legality_work::Rows<ConspireDeclaration>,
    additional: Option<AdditionalCost>,
    additional_life: bool,
    forage: Option<ForageRoute>,
    origin_forage: Option<forage::ForageSelection>,
    paid_evidence: legality_work::Rows<ObjectRef>,
    escape_exiles: legality_work::Rows<ObjectRef>,
    selected: legality_work::Rows<ObjectRef>,
    exact: bool,
    counters: legality_work::Rows<(ObjectRef, CounterKind)>,
    mana: Option<ManaCost>,
    teammates: legality_work::Rows<ObjectRef>,
    teamwork_exact: bool,
    delve_selected: bool,
    pub(super) tap_payment_used: usize,
    /// Existing announcement phase, retained only in this private query context.
    mana_closed: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CostContext {
    /// A declared teammate, harmonizer or conspire payment already owns
    /// its tap. Reserve these before assigning any ordinary mana.
    pub(super) fn reserve_taps(
        &self,
        world: &FundingState<'_>,
        modes: &[FundingMove],
        reserved: &mut [bool],
    ) {
        if self.source_tap_reserved {
            reserved[self.source.card as usize] = true;
        }
        for r in &self.teammates {
            reserved[r.card as usize] = true;
        }
        for row in &self.clauses {
            if row.paid {
                continue;
            }
            match row.clause {
                CastCostClause::Harmonize(r) => reserved[r.card as usize] = true,
                CastCostClause::Conspire(i) => {
                    if let Some(objects) = self.conspire[usize::from(i)].objects {
                        for r in objects {
                            reserved[r.card as usize] = true;
                        }
                    }
                }
                _ => {}
            }
        }
        // An as-yet undeclared additional tap can otherwise be spent by
        // the allocator even if an ordinary land could cover the mana.
        let Some(spec) = self.additional else { return };
        let EffectChoiceKind::TapPermanents(n) = spec.kind.payment_kind() else {
            return;
        };
        if !self
            .clauses
            .iter()
            .any(|row| !row.paid && row.clause == CastCostClause::Additional)
        {
            return;
        }
        for r in &self.selected {
            reserved[r.card as usize] = true;
        }
        let mut need = (n as usize).saturating_sub(self.selected.len());
        if need == 0 || self.exact {
            return;
        }
        let mut produces = legality_work::table(false, reserved.len());
        for m in modes {
            produces[world.resources[m.resource].id as usize] = true;
        }
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        // Prefer nonproducers. The final payment still verifies this witness.
        for is_producer in [false, true] {
            for r in &world.resources {
                let i = r.id as usize;
                if !reserved[i]
                    && produces[i] == is_producer
                    && world.cost_object_with_query(
                        spec,
                        world.reference(r.id),
                        self.source,
                        Some(&query),
                    )
                {
                    reserved[i] = true;
                    need -= 1;
                    if need == 0 {
                        return;
                    }
                }
            }
        }
    }

    #[cfg(feature = "test-support")]
    pub(super) fn crafts_permanents(&self) -> bool {
        self.clauses.iter().any(|row| {
            !row.paid
                && (row.clause == CastCostClause::CraftSource
                    || row.clause == CastCostClause::Additional
                        && self.additional.is_some_and(|spec| {
                            matches!(
                                spec.kind.payment_kind(),
                                EffectChoiceKind::ExileCraftNonlands(_)
                                    | EffectChoiceKind::ExileCraftMaterials(_)
                            )
                        }))
        })
    }

    #[cfg(feature = "test-support")]
    pub(super) fn needs_web_return(&self) -> bool {
        self.clauses
            .iter()
            .any(|row| !row.paid && matches!(row.clause, CastCostClause::WebSlingingReturn(_)))
    }

    fn unpaid(&self) -> Vec<usize> {
        self.clauses
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.paid)
            .map(|(i, _)| i)
            .collect()
    }
    fn from_announcement(a: &Announcement) -> Option<Box<Self>> {
        let c = a.cast_costs.as_ref()?;
        let mut selected = Vec::new();
        let mut exact = false;
        // Paid selections remain on the announcement as receipts. Only an
        // unpaid printed cost can supply the current choice's prefix.
        if !a.additional_paid {
            selected = a
                .additional_group
                .as_deref()
                .map(|rows| rows.to_vec())
                .unwrap_or_default();
            if selected.is_empty() {
                selected.extend(a.additional);
            }
            exact = a.additional.is_some() || a.additional_group_complete;
            if let Some(f) = &a.forage {
                selected = f.selected.to_vec();
                exact = f.complete();
            }
        }
        if let Some(e) = a.evidence.as_ref().filter(|e| !e.paid) {
            selected = e.selected.to_vec();
            exact = e.complete;
        }
        let mut source_tap_reserved = false;
        let mut source_counter_reservation = Counters::default();
        if let StackKind::ActivatedAbility { ability } = a.item.kind
            && !a.activation_cost_route.replaces_printed_cost()
        {
            let cost = a.item.source?.card.activation(ability).cost;
            // Retain the frozen definition and selected route, including a
            // borrowed or granted ability whose source has different rules.
            source_tap_reserved = cost.tap;
            source_counter_reservation = a.counter_payment.clone();
            if let Some(change) = cost.loyalty.filter(|change| *change < 0) {
                source_counter_reservation
                    .add(CounterKind::Loyalty, u64::from(change.unsigned_abs()));
            }
        }
        Some(Box::new(Self {
            delve_selected: a.convoke.as_ref().is_some_and(|f| !f.delved.is_empty()),
            tap_payment_used: a
                .convoke
                .as_ref()
                .map_or(0, |frame| frame.substituted.len()),
            mana_closed: c.mana_closed,
            activation_sacrifice_x: matches!(a.item.kind, StackKind::ActivatedAbility { .. })
                && a.sacrifice_count_x_filter().is_some(),
            source_tap_reserved,
            source_counter_reservation,
            teammates: c.teammates.as_slice().into(),
            teamwork_exact: false,
            actor: a.item.controller,
            life_cost_kind: life_loss::CostKind::item(&a.item),
            mana: a
                .convoke
                .as_ref()
                .map(|c| c.remaining)
                .or(a.total_cost)
                .or(a.cost)
                .or_else(|| {
                    if !a.ordered_craft() && !a.ordered_mill() {
                        return None;
                    }
                    let StackKind::ActivatedAbility { ability } = a.item.kind else {
                        return None;
                    };
                    let _ = ability;
                    a.cost_options().next()
                }),
            source: a.item.source?.object,
            words: a.item.words(),
            clauses: c.clauses.as_slice().into(),
            active: c.active,
            casualty: a.casualty.as_deref().cloned().unwrap_or_default(),
            conspire: a.conspire.as_deref().cloned().unwrap_or_default(),
            additional: a.printed_additional_cost(),
            additional_life: a.additional_life,
            forage: a.forage.as_ref().and_then(|v| v.route),
            origin_forage: c.origin_forage.as_deref().cloned(),
            paid_evidence: c.paid_evidence.as_slice().into(),
            escape_exiles: c.escape_exiles.as_slice().into(),
            selected: selected.into(),
            exact,
            // The announcement retains the printed payment as an observation receipt.
            // Falco's separate counter clause starts with its own empty selection.
            counters: if !a.additional_paid
                || matches!(c.active_clause(), Some(CastCostClause::OriginCounters(_)))
            {
                a.creature_counter_cost
                    .as_deref()
                    .cloned()
                    .unwrap_or_default()
            } else {
                Default::default()
            },
        }))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    pub(super) fn beam_return_prohibited(&self, candidate: ObjectRef) -> bool {
        self.attachment_sources().iter().copied().any(|id| {
            let aura = self.object(id);
            aura.zone == Zone::Battlefield
                && aura.attached_to == Some(candidate)
                && CharacteristicWorld::printed_abilities_available(self, id)
                && CharacteristicWorld::definition(self, id)
                    .static_fragments()
                    .any(|fragment| {
                        matches!(
                            fragment,
                            crate::cards::StaticAbilityFragment::AttachedCannotBeBeamedUp
                        )
                    })
        })
    }

    pub(super) fn mana_window_open(&self, goal: &FundingGoal) -> bool {
        goal.requires_mana() && self.cast_costs.as_ref().is_none_or(|c| !c.mana_closed)
    }

    #[cfg(feature = "test-support")]
    /// Keep a fixed mana requirement for reveals, graveyard exiles, craft and
    /// witnessed returns. The fixed-world proof separately excludes departures
    /// that could restore mana sources or change an attached recipient.
    pub(super) fn fixed_mana_costs(&self, goal: &FundingGoal) -> bool {
        self.cast_costs.as_ref().is_none_or(|c| {
            c.mana
                == Some(ManaCost {
                    colored: goal.required,
                    generic: goal.generic,
                })
                && c.clauses
                    .iter()
                    .any(|row| !row.paid && row.clause == CastCostClause::Mana)
                && c.clauses
                    .iter()
                    .filter(|row| !row.paid)
                    .all(|row| match row.clause {
                        CastCostClause::Mana
                        | CastCostClause::Escape(_)
                        | CastCostClause::Behold(_)
                        | CastCostClause::RevealHandSubtype(_)
                        | CastCostClause::CraftSource
                        | CastCostClause::WebSlingingReturn(_)
                        | CastCostClause::BeamMeUpReturn(_, _) => true,
                        CastCostClause::Additional => c.additional.is_some_and(|spec| {
                            matches!(
                                spec.kind.payment_kind(),
                                EffectChoiceKind::Behold
                                    | EffectChoiceKind::BeholdMany(_)
                                    | EffectChoiceKind::CollectEvidence(_)
                                    | EffectChoiceKind::ExileGraveyard
                                    | EffectChoiceKind::ExileGraveyardCards(_)
                                    | EffectChoiceKind::ExileHandCardsOfColor { .. }
                                    | EffectChoiceKind::DiscardCards(_)
                                    | EffectChoiceKind::DiscardXCards(Some(_))
                                    | EffectChoiceKind::ExileGraveyardRange { .. }
                                    | EffectChoiceKind::ExileGraveyardSymbols { .. }
                                    | EffectChoiceKind::ExileCraftNonlands(_)
                                    | EffectChoiceKind::ExileCraftMaterials(_)
                            )
                        }),
                        _ => false,
                    })
        })
    }
    #[cfg(feature = "test-support")]
    /// In the fixed tap-only proof, a live exile link is inert unless one of
    /// the remaining ordered costs can remove its source. Unknown cost packets
    /// are rejected separately by `fixed_mana_costs`.
    pub(super) fn fixed_mana_link_can_return(&self, goal: &FundingGoal, source: ObjectRef) -> bool {
        if self.reference(source.card) != source
            || self.object(source.card).zone != Zone::Battlefield
        {
            return true;
        }
        if goal
            .source
            .as_ref()
            .is_some_and(|(object, index, _, card, ..)| {
                *object == source && {
                    let ability = card.activation(*index);
                    let cost = ability.cost;
                    cost.sacrifice || cost.exile_self || ability.puts_source_on_library_bottom()
                }
            })
        {
            return true;
        }
        self.cast_costs.as_ref().is_some_and(|c| {
            c.clauses
                .iter()
                .filter(|row| !row.paid)
                .any(|row| match row.clause {
                    CastCostClause::CraftSource | CastCostClause::SacrificeSource => {
                        c.source == source
                    }
                    CastCostClause::Additional => c.additional.is_some_and(|spec| {
                        !matches!(
                            spec.kind.payment_kind(),
                            EffectChoiceKind::Behold | EffectChoiceKind::BeholdMany(_)
                        ) && self.cost_object(spec, source, c.source)
                    }),
                    CastCostClause::WebSlingingReturn(selected) => {
                        selected.is_none_or(|selected| selected == source)
                            && self.cost_object(web_slinging::RETURN_COST, source, c.source)
                    }
                    CastCostClause::BeamMeUpReturn(selected, provider) => {
                        Some(source) != provider
                            && selected.is_none_or(|selected| selected == source)
                            && self.cost_object(web_slinging::BEAM_RETURN_COST, source, c.source)
                    }
                    _ => false,
                })
        })
    }
    /// If only mana and escape are unpaid, pure tap abilities cannot add
    /// another card to exile. Count every other card, including selections
    /// still in the graveyard, before exploring subsets of lands to tap.
    pub(super) fn fixed_escape_card_deficit(&self) -> bool {
        let Some(c) = &self.cast_costs else {
            return false;
        };
        let mut required = 0;
        for row in c.clauses.iter().filter(|row| !row.paid) {
            match row.clause {
                CastCostClause::Escape(n) => required = required.max(n),
                CastCostClause::Mana => (),
                // A discard or sacrifice can provide the final card.
                _ => return false,
            }
        }
        if required == 0 || self.actor != c.actor || !self.payment_departures.is_empty() {
            return false;
        }
        let other_cards = self.resources.iter().filter(|r| {
            r.object.zone == Zone::Graveyard
                && r.object.owner == c.actor
                && r.object.is_card()
                && (r.id != c.source.card || r.object.generation != c.source.generation)
        });
        other_cards.take(usize::from(required)).count() < usize::from(required)
            && !self.mismatched_bound_source()
            && !self.tap_life_cost_can_be_replaced(false)
            && self.fixed_payment_inventory(|ability| {
                // Gaining life can change which producers are usable, but
                // cannot put a card in the graveyard. Triggered abilities
                // wait until casting finishes. Avoid this bound for damage,
                // counter changes, sacrifices and other effects.
                Self::only_tap_mana(ability)
                    || (Self::tap_mana_cost(ability, false)
                        && matches!(
                            ability.mana_followup(),
                            Some(
                                ManaFollowup::GainLife(_)
                                    | ManaFollowup::GainLifeIfControlsAny { .. }
                            )
                        ))
            })
    }

    /// A replacement in a hidden zone cannot affect a fixed set of taps.
    /// Some callers allow printed life costs. Others can only pay life for
    /// a surcharge. Include suppressed providers since a tap can expose them.
    pub(super) fn tap_life_cost_can_be_replaced(&self, printed_life_costs: bool) -> bool {
        if !self.life_replacement_possible {
            return false;
        }
        let mut pays_life = printed_life_costs;
        let mut replacement = false;
        for &id in self.static_sources() {
            let object = self.object(id);
            if object.zone != Zone::Battlefield || object.controller != self.actor {
                continue;
            }
            for fragment in self.definition(id).static_fragments() {
                match fragment {
                    StaticAbilityFragment::SourceManaActivationAdditionalLife(_) => {
                        pays_life = true
                    }
                    StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                    | StaticAbilityFragment::TransformOnLethalLifeLoss { .. } => replacement = true,
                    _ => {}
                }
            }
        }
        pays_life && replacement
    }

    /// Intrinsic land mana cannot repair a counter shortfall. Avoid enumerating
    /// equivalent land subsets while retaining the complete search for costs or
    /// mana abilities that can introduce counters, objects, or new abilities.
    pub(super) fn fixed_origin_counter_deficit(&self) -> bool {
        let Some(c) = &self.cast_costs else {
            return false;
        };
        let mut required = 0;
        for row in c.clauses.iter().filter(|row| !row.paid) {
            match row.clause {
                CastCostClause::OriginCounters(amount) => required = required.max(amount),
                CastCostClause::Mana => (),
                _ => return false,
            }
        }
        let state = &self.game.state;
        if required == 0
            || self.entry_projection.is_some()
            || !state.exile_links.is_empty()
            || state.borrowed_links.is_some()
            || state.graveyard_borrowing.is_some()
            || state.borrowed_slots.is_some()
            || state.activation_observers.is_some()
            || state.temporary_abilities.is_some()
            || state.self_granted_abilities.is_some()
            || !state.attachment_sources.is_empty()
            || !state.tap_sources.is_empty()
        {
            return false;
        }
        let mut upper = 0u128;
        for id in 0..state.objects.len() {
            let id = id as CardId;
            let object = self.object(id);
            // Include inactive and nonbattlefield definitions: a change in
            // availability must not hide a future counter-producing route.
            if object.card.borrows_activations()
                || object
                    .card
                    .activations()
                    .iter()
                    .any(|ability| ability.mana_production().is_some())
                || !CharacteristicWorld::granted_mana(self, id).is_empty()
            {
                return false;
            }
            if object.zone == Zone::Battlefield {
                // Ignore control and creature restrictions for an overestimate.
                upper =
                    upper.saturating_add(CharacteristicWorld::counter_amounts(self, id).total());
            }
        }
        upper < u128::from(required)
    }
    /// Reject an unpaid additional cost only if even an overestimate of the
    /// resources available after funding cannot satisfy any of its routes.
    /// Unknown costs and worlds with linked or nested state changes retain the
    /// complete search. Counts deliberately ignore filters, control, names,
    /// counters and tapping, all of which can change during funding.
    pub(super) fn additional_cost_deficit(&self) -> bool {
        let Some(c) = &self.cast_costs else {
            return false;
        };
        // Jump-start and similar origins use the same discard as a
        // printed cost. If there is also a printed cost it could return
        // a permanent to hand, so only bound that cost in such a packet.
        let Some(spec) =
            c.clauses
                .iter()
                .filter(|row| !row.paid)
                .find_map(|row| match row.clause {
                    CastCostClause::Additional => c.additional,
                    CastCostClause::OriginDiscard(_)
                    | CastCostClause::OriginDiscardNamed { .. }
                        if c.additional.is_none() =>
                    {
                        row.clause.origin_object_payment().map(|(cost, _)| cost)
                    }
                    _ => None,
                })
        else {
            return false;
        };
        if !self.game.state.exile_links.is_empty() || self.entry_projection.is_some() {
            return false;
        }
        if self.unchanging_behold_witness_deficit(c, spec)
            || self.stable_sacrifice_deficit(c, spec)
            || self.stable_untap_witness_deficit(c, spec)
            || self.stable_material_deficit(c, spec)
        {
            return true;
        }
        // These clauses can consume resources, tap, add counters, or move a
        // battlefield object to a graveyard. Without linked returns they cannot
        // increase life or introduce a card to hand or a new battlefield object.
        // Keep this exhaustive so new ordered clauses require a bound audit.
        for row in &c.clauses {
            match row.clause {
                CastCostClause::OriginCounters(_)
                | CastCostClause::OriginForage
                | CastCostClause::OriginEvidence(_)
                | CastCostClause::OriginDiscard(_)
                | CastCostClause::OriginDiscardNamed { .. }
                | CastCostClause::PrintedDiscard { .. }
                | CastCostClause::OriginSacrificeCreature(_)
                | CastCostClause::OriginGraveyardExile { .. }
                | CastCostClause::Escape(_)
                | CastCostClause::Additional
                | CastCostClause::CraftSource
                | CastCostClause::SacrificeSource
                | CastCostClause::Mill(_)
                | CastCostClause::Mana
                | CastCostClause::Life(_)
                | CastCostClause::AlternativeLife(_)
                | CastCostClause::Teamwork(_)
                | CastCostClause::Blight { .. }
                | CastCostClause::Casualty(_)
                | CastCostClause::Conspire(_)
                | CastCostClause::Harmonize(_) => {}
                CastCostClause::SneakReturn(_)
                | CastCostClause::WebSlingingReturn(_)
                | CastCostClause::BeamMeUpReturn(_, _)
                    if !row.paid =>
                {
                    return false;
                }
                CastCostClause::Behold(_)
                | CastCostClause::RevealHandSubtype(_)
                | CastCostClause::SneakReturn(_)
                | CastCostClause::WebSlingingReturn(_)
                | CastCostClause::BeamMeUpReturn(_, _) => {}
            }
        }
        let mut hand = 0usize;
        let mut battlefield = 0usize;
        let mut graveyard = 0usize;
        for r in &self.resources {
            match r.object.zone {
                Zone::Hand if r.object.owner == c.actor && self.reference(r.id) != c.source => {
                    hand += 1;
                }
                Zone::Battlefield => battlefield += 1,
                Zone::Graveyard => graveyard += 1,
                _ => {}
            }
        }
        // Mana payments may sacrifice battlefield objects into graveyards. We
        // count every object there even if it is an opponent's, a token, or not
        // actually sacrificable, and ignore all card-characteristic filters.
        let potential_graveyard = graveyard
            .saturating_add(battlefield)
            .saturating_add(self.active_melds().count())
            .saturating_add(
                self.active_merges()
                    .map(|row| row.components.len() - 1)
                    .sum(),
            );
        let possible = match spec.kind.payment_kind() {
            EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary
            | EffectChoiceKind::ExileFromHand => hand > 0,
            kind @ (EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))) => {
                hand >= match kind.discard_group_size() {
                    Some(value) => value,
                    None => return false,
                }
            }
            EffectChoiceKind::ExileHandCardsOfColor { count, .. } => {
                hand.saturating_add(self.game.state.exile_links.len()) >= count as usize
            }
            EffectChoiceKind::DiscardOrLife(life) => hand > 0 || self.life >= i128::from(life),
            EffectChoiceKind::SacrificeOrLife(life) => {
                battlefield > 0 || self.life >= i128::from(life)
            }
            EffectChoiceKind::SacrificeDiscardOrLife(life) => {
                battlefield > 0 || hand > 0 || self.life >= i128::from(life)
            }
            EffectChoiceKind::Behold
            | EffectChoiceKind::BeholdMany(_)
            | EffectChoiceKind::BeholdAndExile
            | EffectChoiceKind::OptionalBeholdType(_)
            | EffectChoiceKind::SacrificeOrDiscard { .. } => battlefield > 0 || hand > 0,
            EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeAttachedEquipment
            | EffectChoiceKind::SacrificeAttachedPermanent
            | EffectChoiceKind::ReturnUnblockedAttacker
            | EffectChoiceKind::ReturnToHand => battlefield > 0,
            EffectChoiceKind::SacrificeRange { minimum: n }
            | EffectChoiceKind::SacrificeDifferentNames(n) => battlefield >= usize::from(n),
            EffectChoiceKind::ExileSourceAndOtherPermanents { count, .. } => {
                battlefield.saturating_add(self.game.state.exile_links.len()) > usize::from(count)
            }
            EffectChoiceKind::SacrificePermanents(n) => {
                battlefield.saturating_add(self.game.state.exile_links.len()) >= n as usize
            }
            EffectChoiceKind::TapPermanents(n)
            | EffectChoiceKind::ReturnSnowLands(n)
            | EffectChoiceKind::ReturnBasicLands(n)
            | EffectChoiceKind::ReturnLands(n) => battlefield >= n as usize,
            EffectChoiceKind::UntapCreatures(n) => battlefield >= usize::from(n.get()),
            EffectChoiceKind::ExileGraveyard => potential_graveyard > 0,
            EffectChoiceKind::ExileGraveyardCards(n) => potential_graveyard >= n as usize,
            EffectChoiceKind::ExileGraveyardRange { minimum: n } => {
                potential_graveyard >= usize::from(n)
            }
            // Any one potential card is treated as sufficient for a positive
            // weight. Its future face, colors and value need not be stable.
            EffectChoiceKind::CollectEvidence(n) => n == 0 || potential_graveyard > 0,
            EffectChoiceKind::ExileGraveyardSymbols { minimum: n, .. } => {
                n == 0 || potential_graveyard > 0
            }
            EffectChoiceKind::RemoveCreatureCounters(n) => n == 0 || battlefield > 0,
            EffectChoiceKind::RemoveOnePermanentCounter { .. }
            | EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            | EffectChoiceKind::RemovePermanentCounters { .. }
            | EffectChoiceKind::RemoveOtherPermanentCounters { .. } => battlefield > 0,
            EffectChoiceKind::RemoveCreatureCounter(_) => battlefield > 0,
            EffectChoiceKind::Forage | EffectChoiceKind::ForageOrBlack => match c.forage {
                Some(ForageRoute::Food) => battlefield > 0,
                Some(ForageRoute::ExileThree) => potential_graveyard >= 3,
                Some(ForageRoute::Black) | None => true,
            },
            _ => true,
        };
        !possible
    }
    /// Only a fixed witness set permits rejecting an absent chosen subtype
    /// before allocating mana. This also handles mandatory single behold/exile costs.
    fn unchanging_behold_witness_deficit(&self, c: &CostContext, spec: AdditionalCost) -> bool {
        let required = match spec.kind.payment_kind() {
            EffectChoiceKind::BeholdMany(amount) => usize::from(amount),
            EffectChoiceKind::Behold | EffectChoiceKind::BeholdAndExile => 1,
            _ => return false,
        };
        if required == 0
            || spec.filter.keywords != Keywords::NONE
            || c.clauses.iter().filter(|row| !row.paid).any(|row| {
                !matches!(
                    row.clause,
                    CastCostClause::Mana
                        | CastCostClause::Additional
                        | CastCostClause::Behold(_)
                        | CastCostClause::RevealHandSubtype(_)
                )
            })
        {
            return false;
        }
        let candidates = self.resources.iter().filter(|resource| {
            let object = &resource.object;
            (object.zone == Zone::Battlefield && object.controller == c.actor
                || object.zone == Zone::Hand && object.owner == c.actor)
                && self.cost_object(spec, self.reference(resource.id), c.source)
        });
        if candidates.take(required).count() >= required {
            return false;
        }
        self.cost_witnesses_stable(c, true)
    }

    // Craft may use either a controlled permanent or a graveyard card.
    // Check both before trying mana. This is a negative proof only when no
    // remaining payment can create a witness or change its characteristics.
    fn stable_material_deficit(&self, c: &CostContext, spec: AdditionalCost) -> bool {
        spec.kind == EffectChoiceKind::ExileControlledOrGraveyard
            && spec.filter.other
            && spec.filter.keywords == Keywords::NONE
            && !spec.filter.has_subtype_requirements()
            && c.clauses.iter().filter(|row| !row.paid).all(|row| {
                matches!(
                    row.clause,
                    CastCostClause::Mana | CastCostClause::CraftSource | CastCostClause::Additional
                )
            })
            && !self.resources.iter().any(|r| {
                matches!(r.object.zone, Zone::Battlefield | Zone::Graveyard)
                    && self.cost_object(spec, self.reference(r.id), c.source)
            })
            && !self.tap_life_cost_can_be_replaced(true)
            && self.cost_witnesses_stable(c, true)
    }

    // An opponent's creatures cannot supply a sacrifice. A target tax
    // can change the mana price but can't fix an absent permanent. Only
    // reject when even the broad kind filter has no controlled match and
    // every remaining payment leaves the permanent types and control fixed.
    fn stable_sacrifice_deficit(&self, c: &CostContext, spec: AdditionalCost) -> bool {
        spec.kind == EffectChoiceKind::Sacrifice
            && spec.filter.kinds != 0
            && !spec.filter.artifact_enchantment_or_token
            && c.clauses.iter().all(|row| {
                row.paid
                    || matches!(
                        row.clause,
                        CastCostClause::Mana | CastCostClause::Additional
                    )
            })
            && !self.game().state.objects.iter().enumerate().any(|(id, _)| {
                let id = id as CardId;
                let object = self.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == c.actor
                    && CharacteristicWorld::kinds(self, id) & spec.filter.kinds != 0
            })
            && self.cost_witnesses_stable(c, true)
    }

    fn stable_untap_witness_deficit(&self, c: &CostContext, spec: AdditionalCost) -> bool {
        let EffectChoiceKind::UntapCreatures(amount) = spec.kind else {
            return false;
        };
        let amount = usize::from(amount.get());
        // The stable subset can only tap the paying source, existing printed
        // mana sources, or recipients of an existing tap-for-mana grant.
        let potential = self.resources.iter().filter(|resource| {
            let object = &resource.object;
            object.zone == Zone::Battlefield
                && object.controller == c.actor
                && CharacteristicWorld::kinds(self, resource.id) & 1 != 0
                && (object.tapped
                    || resource.id == c.source.card && c.source_tap_reserved
                    || CharacteristicWorld::intrinsic_mana_color(self, resource.id).is_some()
                    || object.card.activations().iter().any(Self::only_tap_mana)
                    || !CharacteristicWorld::granted_mana(self, resource.id).is_empty())
        });
        potential.take(amount).count() < amount
            && c.clauses.iter().filter(|row| !row.paid).all(|row| {
                matches!(
                    row.clause,
                    CastCostClause::Mana | CastCostClause::Additional
                )
            })
            && self.cost_witnesses_stable(c, true)
    }

    /// In this narrow mana-only world, payments cannot change the inventory
    /// of controlled permanents, their types or their available mana routes.
    fn cost_witnesses_stable(&self, c: &CostContext, check_granted_mana: bool) -> bool {
        debug_assert!(check_granted_mana || c.mana_closed);
        let state = &self.game.state;
        if self.entry_projection.is_some()
            || self.controls().is_some()
            || state.temporary_controls.is_some()
            || self.copy_recipes.is_some()
            || self.temporary_copy_rows_state().is_some()
            || self.cost_group.is_some()
            || !self.sacrifice_group.is_empty()
            || self.required_face_up.is_some()
            || self.has_contributions()
            || !state.exile_links.is_empty()
            || state.borrowed_links.is_some()
            || state.borrowed_slots.is_some()
            || state.graveyard_borrowing.is_some()
            || state.self_granted_abilities.is_some()
            || state.temporary_abilities.is_some()
            || state.activation_observers.is_some()
            || !state.tap_sources.is_empty()
            || self.roles().is_some_and(|roles| {
                !roles.source_linked_effects.is_empty()
                    || !roles.resolved_ability_modifications.is_empty()
                    || !roles.ability_removal_sources.is_empty()
                    || !roles.creature_types.is_empty()
                    || !roles.basic_land_types.is_empty()
                    || !roles.animations.is_empty()
                    || !roles.live_static.is_empty()
            })
        {
            return false;
        }
        // Ordinary life payments cannot add a craft material. Other callers
        // still require the stricter, life-free tap proof.
        let material = c
            .additional
            .is_some_and(|spec| spec.kind == EffectChoiceKind::ExileControlledOrGraveyard);
        // Explicitly recognize read-only production. In particular, source
        // recoloring and new production types must opt in explicitly.
        let read_only_output = |production: ManaProduction| {
            matches!(
                production.base(),
                ManaProduction::Fixed(_)
                    | ManaProduction::Choice { .. }
                    | ManaProduction::Combination { .. }
                    | ManaProduction::DistinctColorPair { .. }
                    | ManaProduction::ColorsAmongControlledPermanents
                    | ManaProduction::TapLegendaryPermanentColor
                    | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor
                    | ManaProduction::MonocoloredPermanentColors
                    | ManaProduction::ChosenColor(_)
                    | ManaProduction::CommanderIdentity
            )
        };
        for resource in &self.resources {
            let object = &resource.object;
            let card = object.card;
            // Command-zone static effects are outside this narrow battlefield
            // proof, including emblems with active characteristic providers.
            if object.zone == Zone::Command {
                return false;
            }
            // The characteristic-source index also contains color-only Auras.
            // Inspect their immutable fragments: AttachedChosenColor is stable
            // here, while AttachedCharacteristics still takes the fallback.
            if object.zone == Zone::Battlefield
                && (card.borrows_activations()
                    || card.graveyard_activation_scope().is_some()
                    || card.static_fragments().any(|fragment| {
                        use crate::cards::StaticAbilityFragment::*;
                        match *fragment {
                            Changeling
                            | AttachmentStats(_)
                            | AttachmentKeywords(_)
                            | AttachmentTrigger(_)
                            | DynamicStats(..)
                            | NoMaximumHandSize
                            | BaseStatSetter(..)
                            | CostReduction(..)
                            | GrantGraveyardEscape(_)
                            | TargetCostReduction(..)
                            | OpponentNoncreatureSpellTax(_)
                            | OpponentNoncreatureSpellTaxAtManaValue { .. }
                            | OpponentSpellTaxDuringOwnTurn(_)
                            | OpponentSpellKindTax { .. }
                            | ControllerCreatureSpellTax(_)
                            | NoncreatureSpellTax(_)
                            | OpponentNamedSpellTax(_)
                            | NamedSpellReduction(_)
                            | EnchantedPlayerNamedSpellTax(_)
                            | OpponentGraveyardOrExileSpellTax(_)
                            | SpellCastLimit(_)
                            | NoncreatureSpellCastLimit(_)
                            | ControllerOwnTurnSpellCastLimit(_)
                            | SpellCastLimitExceptCreatureType { .. }
                            | SpellCostPerTarget { .. }
                            | OpponentSpellsTargetingSourceGenericCost(_)
                            | OpponentSpellsTargetingSourceReduction(_)
                            | ControlledSpellsTargetingEnchantedPlayerReduction(_)
                            | OpposingSpellTaxPerControlledKeywordCreature { .. }
                            | ControlledPermanentTargetTax { .. }
                            | OpponentSpellTargetBundleTax { .. }
                            | OpponentSpellTargetingControllerOrPermanentTax(_)
                            | AttackingSourceProhibitsDefenderCasting
                            | OpponentTargetSubtypeBundleTax { .. }
                            | OpponentNonhandCastProhibited
                            | ControlledKeywordSpellsUncounterable(_)
                            | ControlledSpellsTargetingCreatureReduction(_)
                            | ControlledInstantSorceryReductionPerTargetCreature(_)
                            | ChosenCardTypeSpellTax(_)
                            | AdditionalTriggers { .. }
                            | AttachedChosenColor
                            | BasicLandTapManaBonus(_)
                            | LandTapManaBonus(_)
                            | ControlledBasicLandManaMultiplier(_)
                            | ControlledTapManaMultiplier(_)
                            | ControlledLandTapManaBonus(_)
                            | ControlledLandSubtypeTapManaBonus { .. }
                            | ControlledCreatureTapManaBonus(_)
                            | ControlledLandColorlessTapManaBonus
                            | ControlledPermanentColorlessTapManaBonus
                            | ControlledNonlandTapManaBonus
                            | ControlledLandProducedTypeTapManaBonus
                            | ControlledArtifactTokenTapManaBonus => false,
                            ChosenBasicLandType | ChosenBasicLandTypeInAddition if material => {
                                false
                            }
                            // This replacement changes only damage amounts;
                            // pure tap/AddMana payments never deal damage.
                            Replacement(
                                _,
                                crate::cards::ReplacementSpec::DoubleControlledChosenTypeDamage,
                            ) => false,
                            AttachmentMana {
                                kinds: 0,
                                sacrifice: false,
                                production,
                            }
                            | AttachmentManaBonus(production)
                            | TapMana {
                                recipients:
                                    crate::cards::ManaRecipients::Controlled(2)
                                    | crate::cards::ManaRecipients::NamedLands
                                    | crate::cards::ManaRecipients::OpposingNamedLands
                                    | crate::cards::ManaRecipients::OtherControlledLegendaryCreatures
                                    | crate::cards::ManaRecipients::OtherControlled,
                                condition: None,
                                production,
                            } => {
                                !read_only_output(production)
                            }
                            _ => true,
                        }
                    }))
            {
                return false;
            }
            let owner = if object.zone == Zone::Battlefield {
                object.controller
            } else {
                object.owner
            };
            if owner != c.actor {
                continue;
            }
            // Include temporarily unavailable printed routes. Pure taps cannot
            // change their zone, restore a removed ability, or acquire a new one.
            for (index, ability) in card.activations().iter().enumerate() {
                if let Some(production) = ability.mana_production()
                    && ability.source_zone() == object.zone
                    && (!Self::tap_mana_cost(ability, material)
                        || !matches!(ability.program, [Instruction::AddMana(_)])
                        || !read_only_output(production)
                        || card.activation_put_counter(index as u16).is_some())
                {
                    return false;
                }
            }
            if check_granted_mana
                && object.zone == Zone::Battlefield
                && CharacteristicWorld::granted_mana(self, resource.id)
                    .iter()
                    .any(|grant| grant.sacrifice || !read_only_output(grant.production))
            {
                return false;
            }
        }
        true
    }
    pub(super) fn set_cost_context(&mut self, a: Option<&Announcement>) {
        // Alternative spell costs are intentionally unset while choices are
        // enumerated. Only contributor activations need this separate receipt.
        self.contributors = a
            .filter(|a| {
                matches!(a.item.kind, StackKind::ActivatedAbility { .. })
                    && a.item.program().is_some_and(|(_, program)| {
                        matches!(
                            program,
                            [Instruction::Crew { .. }] | [Instruction::BecomeSaddled { .. }]
                        )
                    })
            })
            .and_then(|a| {
                self.game
                    .contributor_requirement(&self.game.funding_goal(a))
            });
        self.install_cost_context(a.and_then(CostContext::from_announcement));
        if let Some(source) = a.and_then(|a| a.item.source) {
            self.payment_source = Some(source.object);
            if a.is_some_and(|a| a.item.kind == StackKind::Spell) {
                self.project_cost_spell_source(source.object);
            }
        }
        if let Some(a) = a.filter(|a| a.cast_costs.is_some())
            && let Some(frame) = &a.convoke
        {
            // A contributor is reserved during selection and becomes tapped in
            // the speculative world. The live group commits only with payment.
            for selected in frame.objects() {
                if let Some(r) = self
                    .resources
                    .get_mut(self.resource_by_id[selected.card as usize])
                    && r.object.generation == selected.generation
                {
                    r.object.tapped = true;
                }
            }
            if !frame.delved.is_empty() {
                let mut projected = None;
                self.cost_departures(&frame.delved, Zone::Exile, &mut |next| {
                    projected = Some(next.clone());
                    true
                });
                if let Some(next) = projected {
                    *self = next;
                }
            }
        }
    }
    pub(super) fn set_payment_context(&mut self, a: &Announcement) {
        self.set_tap_payment(a.tap_payment());
        self.payment_source = a.item.source.map(|s| s.object);
        self.payment_mana_life_increase = a.item.mana_activation_life_increase;
        self.exhaust_source_reuse_authorized = a.exhaust_reuse_authorized;
        self.source_use_independent = a.item.self_granted_activation.is_some();
        if a.cast_costs.is_none() && a.additional_cost().is_some() {
            let mut shadow = a.clone();
            shadow.cast_costs = Some(Box::default());
            shadow.initialize_cast_costs(matches!(self.purpose, mana_lots::Purpose::Spell(spell) if convoke::cost_potential(self, &spell)));
            self.set_cost_context(Some(&shadow));
        } else {
            self.set_cost_context(Some(a));
        }
    }
    fn install_cost_context(&mut self, context: Option<Box<CostContext>>) {
        if let Some(context) = &context {
            self.payment_source = Some(context.source);
        }
        self.cast_costs = context;
        if self.cast_costs.is_some() {
            // Keep cost witnesses in ID order. Automatic validation never
            // reads a concealed card to predict a new source.
            let automatic = auto_tap::limits::active();
            let actor = self.actor;
            let game = self.game;
            self.include_missing_resources(|id, o| {
                !automatic
                    || match o.zone {
                        Zone::Library | Zone::Outside => false,
                        Zone::Exile => !game.exiled_face_down(game.object_ref(id)),
                        Zone::Hand => o.owner == actor,
                        _ => true,
                    }
            });
        }
        if let Some(source) = self.cast_costs.as_ref().map(|context| context.source) {
            self.project_cost_spell_source(source);
        }
    }
    fn project_cost_spell_source(&mut self, source: ObjectRef) {
        // CR601.2a precedes mana abilities and every cost payment. A borrowed
        // proposal has already left its origin, even before the real card has
        // moved. Excluding it only from Delve leaves it available to a mana
        // child's external graveyard cost. Keep the bound proposal reference;
        // this shadow move does not allocate a new live incarnation.
        if !matches!(self.purpose, mana_lots::Purpose::Spell(_))
            || self.game.state.objects.get(source.card as usize).is_none()
            || self.reference(source.card) != source
        {
            return;
        }
        let index = self
            .resources
            .iter()
            .position(|resource| resource.id == source.card)
            .unwrap_or_else(|| {
                let object = *self.object(source.card);
                self.push_resource(Resource {
                    id: source.card,
                    object,
                    attacking: false,
                });
                self.resources.len() - 1
            });
        let object = &mut self.resources[index].object;
        if matches!(
            object.zone,
            Zone::Hand | Zone::Graveyard | Zone::Exile | Zone::Library
        ) {
            if object.zone == Zone::Graveyard && object.is_card() {
                let count = &mut self.graveyard_left[object.owner.index()];
                *count = count
                    .checked_add(1)
                    .capacity("projected graveyard departure history exhausted");
            }
            object.zone = Zone::Stack;
            object.controller = self.actor;
        }
    }
    pub(super) fn cost_words(&self, source: ObjectRef) -> TextChanges {
        self.cast_costs
            .as_ref()
            .filter(|c| c.source == source)
            .map_or_else(|| self.game.announced_cost_words(source), |c| c.words)
    }

    pub(super) fn cost_object(
        &self,
        spec: AdditionalCost,
        r: ObjectRef,
        source: ObjectRef,
    ) -> bool {
        self.cost_object_with_query(spec, r, source, None)
    }

    pub(super) fn cost_object_with_query(
        &self,
        spec: AdditionalCost,
        r: ObjectRef,
        source: ObjectRef,
        query: Option<&characteristic_query::CharacteristicQuery<'_, Self>>,
    ) -> bool {
        if spec.kind.chooses_cost_creature() {
            return additional_costs::chosen_cost_creature_matches(self, self.actor, r, spec.kind);
        }
        if let Some((_, land_filter)) = spec.kind.return_land_group() {
            return additional_costs::land_return_candidate(self, self.actor, r, land_filter);
        }
        if evidence::threshold(spec).is_some() {
            return r != source
                && additional_costs::graveyard_exile_card_matches(self, self.actor, r, None);
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
        ) {
            return additional_costs::controlled_exile_group_candidate(
                self, self.actor, source, r, spec.kind,
            );
        }
        if let EffectChoiceKind::ExileSourceAndNamed { name, .. } = spec.kind {
            return additional_costs::named_graveyard_exile_candidate(
                self, self.actor, source, r, name,
            );
        }
        let o = self.object(r.card);
        if let EffectChoiceKind::ExileHandCardsOfColor { color, .. } = spec.kind
            && (r == source
                || o.owner != self.actor
                || self.colors(r.card) & (1 << color.index()) == 0)
        {
            return false;
        }
        if spec.kind.payment_kind() == EffectChoiceKind::ExileFromHand && o.owner != self.actor {
            return false;
        }
        if spec.kind.is_attached_sacrifice() && o.attached_to != Some(source) {
            return false;
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileCraftNonlands(_)
        ) && !additional_costs::has_craft_activated_ability(self, r.card)
        {
            return false;
        }
        if spec.kind.craft_materials().is_some()
            && (r == source || !craft::material_matches(self, spec.kind, r))
        {
            return false;
        }
        let spec = spec.in_zone(o.zone);
        if matches!(spec.kind.payment_kind(), EffectChoiceKind::BlightCost(amount) if amount > 0)
            && replacements::counter_kind_prohibited(self, r, CounterKind::MinusOne)
        {
            return false;
        }
        (!additional_costs::exiles_from_graveyard(spec.kind)
            || !CharacteristicWorld::graveyard_exile_prohibited(self, r.card))
            && (spec.kind.payment_kind() != EffectChoiceKind::ReturnUnblockedAttacker
                || (self.unblocked[r.card as usize]
                    && self.game.ninjutsu_source(self.actor, r)
                    && self.attacking(r.card)))
            && self.reference(r.card) == r
            && (r != source
                || !matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::Discard
                        | EffectChoiceKind::DiscardCards(_)
                        | EffectChoiceKind::DiscardXCards(Some(_))
                        | EffectChoiceKind::DiscardNamed(_)
                        | EffectChoiceKind::DiscardMatchingLegendary
                        | EffectChoiceKind::DiscardLegendary
                ) && !spec.filter.other)
            && (!spec.filter.source_only || r == source)
            && (spec.kind.payment_kind() != EffectChoiceKind::DiscardLegendary
                || self.legendary(r.card))
            && (spec.kind.payment_kind() != EffectChoiceKind::DiscardMatchingLegendary
                || additional_costs::legendary_name_match(self, self.actor, r.card))
            && Game::additional_object_matches(
                spec,
                self.cost_words(source),
                self.actor,
                o,
                r == source,
                CharacteristicWorld::kinds(self, r.card),
                CharacteristicWorld::mana_value(self, r.card),
                || self.keywords_for_cost(r.card),
                self.subtypes(r.card),
                self.name(r.card),
                || self.colors(r.card),
                || self.legendary(r.card),
                || self.suspected(r.card),
                || self.snow(r.card),
            )
            && (!spec.kind.sacrifices_permanent_as_cost()
                || !self.sacrifice_payment_prohibited_with_query(r.card, query))
    }
    fn keywords_for_cost(&self, id: CardId) -> Keywords {
        self.resources
            .get(self.resource_by_id[id as usize])
            .map_or(Keywords::NONE, |r| self.keywords(r))
    }
    /// Price only colors that can be added by this particular sacrifice.
    /// Reuse the same pre-move replacement rules as the selected cost batch.
    pub(in crate::engine) fn sacrifice_reaches_graveyard(&self, id: CardId) -> bool {
        self.cost_move_destinations(
            &self.reference(id),
            CharacteristicWorld::kinds(self, id),
            Zone::Graveyard,
            &std::cell::OnceCell::new(),
        )
        .first()
        .is_some_and(|(zone, _)| *zone == Some(Zone::Graveyard))
    }

    fn cost_move_destinations(
        &self,
        r: &ObjectRef,
        kinds: u16,
        requested: Zone,
        discard_providers: &std::cell::OnceCell<Vec<CardId>>,
    ) -> Vec<CostMoveDestination> {
        let o = self.object(r.card);
        let prevented = self.zone_move_prevented(*r, requested);
        let exile_on_exit = zone_replacements::exile_on_battlefield_exit(self, *r, requested);
        if requested != Zone::Graveyard {
            let destination = if exile_on_exit {
                Zone::Exile
            } else {
                requested
            };
            let cannot_exile =
                destination == Zone::Exile && self.graveyard_exile_prohibited(r.card);
            return vec![((!prevented && !cannot_exile).then_some(destination), None)];
        }
        let hidden = o.zone == Zone::Exile && self.game.exiled_face_down(*r);
        let own = if hidden {
            None
        } else {
            o.card
                .zone_replacement()
                .filter(|_| o.zone != Zone::Battlefield || self.printed_abilities_available(r.card))
        };
        let shuffle = own == Some(ZoneReplacementRule::RevealShuffleSelf);
        let exile_self = own == Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard)
            || o.zone == Zone::Battlefield
                && matches!(
                    own,
                    Some(
                        ZoneReplacementRule::ExileSelfCreatureDeath
                            | ZoneReplacementRule::ExileSelfForExtraTurn
                            | ZoneReplacementRule::ExileSelfDeathWithCounters { .. }
                    )
                );
        let providers = if o.zone == Zone::Hand {
            legality_work::rows(
                discard_providers.get_or_init(|| zone_replacements::hand_graveyard_providers(self)),
            )
        } else {
            self.static_sources()
        };
        let exile =
            providers.iter().any(|&id| {
                let p = self.object(id);
                p.zone == Zone::Battlefield
                && self.printed_abilities_available(id)
                && match p.card.zone_replacement() {
                    Some(ZoneReplacementRule::ExileAllCardsAndTokens) => {
                        o.is_card() || o.is_token()
                    }
                    Some(ZoneReplacementRule::ExileControllerGraveyard) => {
                        (o.is_card() || o.is_token()) && p.controller == o.owner
                    }
                    Some(ZoneReplacementRule::ExileControllerGraveyardCyclingCards) => {
                        !hidden && o.is_card() && p.controller == o.owner
                            && zone_replacements::has_available_cycling(self, r.card)
                    }
                    Some(
                        rule @ (ZoneReplacementRule::ExileOpponentGraveyardCards
                        | ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked),
                    ) => zone_replacements::opponent_graveyard_card_matches(
                        rule, p.controller, o.owner, o.controller, o.zone, o.is_card(),
                    ),
                    Some(
                        ZoneReplacementRule::ExileOpposingNontokenCreatureDeath { .. }
                        | ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(_),
                    ) => {
                        o.zone == Zone::Battlefield
                            && kinds & 1 != 0
                            && p.controller != o.controller
                            && !o.is_token()
                    }
                    Some(
                        ZoneReplacementRule::ExileOpposingCreatureDeath { .. }
                        | ZoneReplacementRule::ExileOpposingCreatureDeathLinked
                        | ZoneReplacementRule::ExileOpposingCreatureDeathPlain,
                    ) => {
                        o.zone == Zone::Battlefield
                            && kinds & 1 != 0
                            && p.controller != o.controller
                    }
                    Some(ZoneReplacementRule::ExileOpponentCreatureCards) => {
                        !hidden && o.is_card() && p.controller != o.owner
                            && kinds & crate::cards::CREATURE_KIND != 0
                    }
                    Some(ZoneReplacementRule::ExileInstantSorceryCards) => {
                        !hidden && kinds & 12 != 0 && o.is_card()
                    }
                    _ => false,
                }
            }) || (o.zone == Zone::Battlefield
                && (self.counter_count(r.card, CounterKind::Finality) > 0
                    || self.game.opponent_death_exile_applies(o.controller, kinds)
                    || (kinds & 1 != 0 && self.live_damage_exile(*r))
                    || self
                        .game
                        .state
                        .death_exile_replacements
                        .as_ref()
                        .is_some_and(|rules| {
                            rules.iter().any(|rule| {
                                rule.object == *r && rule.expires_turn == self.game.state.turn
                            })
                        })));
        let mut choices = Vec::new();
        if shuffle && !exile_on_exit {
            choices.push((Some(Zone::Library), None));
        }
        let madness = o.zone == Zone::Hand
            && (zone_replacements::discard_with_madness(o.card)
                || zone_replacements::discard_with_granted_madness(self, r.card));
        if exile_self
            || exile_on_exit
            || exile
            || madness
            || self.game.turn_exiles_graveyard_card(o)
        {
            choices.push((Some(Zone::Exile), None));
        }
        if o.zone == Zone::Battlefield && kinds & 1 != 0 && !o.is_token() {
            let mut gains = linear::IdSet::default();
            let mut token = None;
            for &id in self.static_sources() {
                let provider = self.object(id);
                if provider.zone != Zone::Battlefield || provider.controller == o.controller {
                    continue;
                }
                let controller = provider.controller;
                match provider.card.zone_replacement() {
                    Some(ZoneReplacementRule::ExileOpposingNontokenCreatureDeathLinked {
                        life,
                    }) if self.printed_abilities_available(id)
                        && gains.insert((u128::from(life) << 1) | controller.index() as u128) =>
                    {
                        choices.push((
                            Some(Zone::Exile),
                            Some(CostMoveCompletion::GainLife(controller, life)),
                        ));
                    }
                    Some(ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(
                        card,
                    )) if token.is_none() && self.printed_abilities_available(id) => {
                        token = Some(CostMoveCompletion::CreateToken(
                            replacements::DeathToken::new(provider, card),
                        ));
                    }
                    _ => {}
                }
            }
            // The live menu offers plain and linked exile before token creation.
            // Keep the first result for this single-witness payment preview.
            if let Some(token) = token {
                choices.push((Some(Zone::Exile), Some(token)));
            }
        }
        if prevented {
            choices.push((None, None));
        }
        if choices.is_empty() {
            choices.push((Some(Zone::Graveyard), None));
        }
        choices
    }

    pub(in crate::engine) fn cost_departures(
        &self,
        objects: &[ObjectRef],
        requested: Zone,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if objects.len() > MAX_DEPARTURES
            || objects.iter().any(|&object| {
                self.reference(object.card) != object
                    || self.object(object.card).zone == Zone::Outside
                    || self
                        .roles()
                        .and_then(|roles| roles.merged_permanent(object))
                        .is_some_and(|merge| merge.components.len() > MAX_DEPARTURES)
            })
        {
            return false;
        }
        // Simultaneous departures all use characteristics from the same
        // pre-event world, even when one leaving object is a type provider.
        let before_facts: Vec<_> = objects
            .iter()
            .map(|r| {
                let object = self.object(r.card);
                let kinds = CharacteristicWorld::kinds(self, r.card);
                let graveyard_move =
                    object.zone == Zone::Battlefield && requested == Zone::Graveyard;
                let subtypes = graveyard_move.then(|| self.subtypes(r.card));
                let has_subtype = |subtype| {
                    subtypes
                        .as_ref()
                        .is_some_and(|types| types.has(self.definition(r.card), subtype))
                };
                (
                    object.zone,
                    object.controller,
                    object.owner,
                    kinds,
                    self.active_melds()
                        .find(|row| row.object == *r)
                        .map(|row| row.entry),
                    object.is_card(),
                    (has_subtype("Food"), has_subtype("Clue")),
                    (!has_subtype("Zombie"), !has_subtype("Skeleton")),
                )
            })
            .collect();
        let destinations = ability_evaluation::during_visit(self, || {
            let discard_providers = std::cell::OnceCell::new();
            objects
                .iter()
                .zip(&before_facts)
                .map(|(r, &(_, _, _, kinds, _, _, _, _))| {
                    self.cost_move_destinations(r, kinds, requested, &discard_providers)
                })
                .collect::<Vec<_>>()
        });
        let mut initial = self.clone();
        // These costs move one simultaneous group. Freeze all source facts
        // before any member or a layer provider leaves that world.
        for object in objects {
            initial.freeze_projected_entry_copy_model(object.card);
            initial.remember_payment_departure(object.card);
        }
        let mut n = initial;
        let mut gains = Vec::new();
        let mut tokens = Vec::new();
        for (
            (r, choices),
            &(
                before_zone,
                controller,
                owner,
                kinds,
                meld,
                was_card,
                artifact_subtypes,
                (non_zombie, non_skeleton),
            ),
        ) in objects.iter().zip(destinations).zip(&before_facts)
        {
            // Replacement ordering is a player choice. Follow one result
            // for this preview, without forking the entire departure batch.
            let Some(&(zone, completion)) = choices.first() else {
                return false;
            };
            let Some(zone) = zone else {
                // No departure happened; do not retain a newly captured
                // departure witness for this prevented event.
                if !self
                    .payment_departures
                    .iter()
                    .any(|departure| departure.object == *r)
                {
                    n.payment_departures
                        .retain(|departure| departure.object != *r);
                }
                continue;
            };
            if before_zone == Zone::Battlefield && zone != Zone::Battlefield {
                n.permanent_left_battlefield[controller.index()] = true;
                n.zone_change_turn_history
                    .record_battlefield_departure(owner, kinds, zone);
                if zone == Zone::Graveyard {
                    n.zone_change_turn_history
                        .graveyard_permanent_named_counters |=
                        CharacteristicWorld::counter_amounts(self, r.card).named_mask();
                }
                n.void_active_this_turn |= kinds & 2 == 0;
            }
            if before_zone == Zone::Battlefield && zone == Zone::Graveyard && kinds & 1 != 0 {
                n.controlled_creatures_died[controller.index()] = n.controlled_creatures_died
                    [controller.index()]
                .checked_add(1)
                .capacity("virtual controlled death history exhausted");
                n.creatures_died = n
                    .creatures_died
                    .checked_add(1)
                    .capacity("virtual death history exhausted");
                if !self.object(r.card).is_token() {
                    n.zone_change_turn_history.record_nontoken_death(controller);
                    let count = &mut n.nontoken_creatures_died;
                    *count = count
                        .checked_add(1)
                        .capacity("virtual nontoken creature death history exhausted");
                }
                n.non_zombie_creature_died |= non_zombie;
                n.zone_change_turn_history
                    .death_names
                    .record(CharacteristicWorld::name(self, r.card));
                n.zone_change_turn_history
                    .controlled_non_skeleton_creature_died[controller.index()] |= non_skeleton;
            }
            if before_zone == Zone::Graveyard && zone != Zone::Graveyard && was_card {
                let count = &mut n.graveyard_left[owner.index()];
                *count = count
                    .checked_add(1)
                    .capacity("projected graveyard departure history exhausted");
            }
            if before_zone == Zone::Battlefield {
                n.record_cost_departure(controller, kinds, artifact_subtypes, requested, zone);
            }
            n.project_nonbattlefield_move(*r, zone, meld.map(|entry| entry.front_cards[0]));
            if let Some(entry) = meld {
                // The companion follows the chosen event. It does not
                // receive another replacement, death, or life gain.
                debug_assert_eq!(n.object(entry.companion.card).zone, Zone::Outside);
                n.project_nonbattlefield_move(entry.companion, zone, Some(entry.front_cards[1]));
            }
            match completion {
                Some(CostMoveCompletion::GainLife(player, amount)) => {
                    gains.push((player, u16::from(amount)))
                }
                Some(CostMoveCompletion::CreateToken(token)) => tokens.push(token),
                None => {}
            }
        }
        n.refresh_control_projection();
        n.prune_source_linked_projection();
        n.refresh_designation_projection();
        n.visit_projected_life_gains(&gains, &mut |next| {
            if tokens.is_empty() {
                return next.visit_linked_returns(emit);
            }
            auto_tap::limits::manual_only();
            let sources = self.projected_event_game().freeze_token_sources();
            let projected = next.projected_event_game();
            let complete = std::cell::Cell::new(false);
            projected.visit_projected_event(
                &|game| {
                    complete.set(game.project_death_replacement_tokens(
                        &tokens,
                        &sources,
                        MAX_DEPARTURES,
                    ));
                },
                &mut |game| {
                    complete.get()
                        && game.state.pending == Pending::Priority
                        && game.state.replacements.is_none()
                        && game.state.entry_batch.is_none()
                        && game.state.transform_choices.is_none()
                        && game.outcome().is_none()
                        && next.after_projected_tokens(game).visit_linked_returns(emit)
                },
            )
        })
    }
    pub(super) fn project_nonbattlefield_move(
        &mut self,
        before: ObjectRef,
        zone: Zone,
        meld_front: Option<Card>,
    ) -> ObjectRef {
        let index = self.departing_index(before);
        self.project_resource_nonbattlefield_move(index, before, zone, meld_front)
    }

    fn departing_index(&mut self, before: ObjectRef) -> usize {
        debug_assert_eq!(self.reference(before.card), before);
        let index = self.resource_by_id[before.card as usize];
        if index < self.resources.len() {
            return index;
        }
        // An Outside component normally has no funding resource.
        let index = self.resources.len();
        self.push_resource(Resource {
            id: before.card,
            object: self.game.state.objects[before.card as usize],
            attacking: false,
        });
        index
    }

    pub(super) fn project_resource_nonbattlefield_move(
        &mut self,
        index: usize,
        before: ObjectRef,
        zone: Zone,
        meld_front: Option<Card>,
    ) -> ObjectRef {
        // An intervening event may already have transformed a component.
        // Take this world's row, leaving the original game untouched.
        let merge = if self
            .roles()
            .and_then(|r| r.merged_permanent(before))
            .is_some()
        {
            self.prepare_entry_projection();
            self.entry_projection
                .as_mut()
                .or_rollback("entry projection")
                .roles
                .take_merged_permanent(before)
        } else {
            None
        };
        // A card-only replacement applies beneath a token without changing
        // the token's death or the number of permanent departures.
        let card_zone = if zone == Zone::Graveyard
            && merge.is_some()
            && self.object(before.card).is_token()
            && self.static_sources().iter().any(|&id| {
                let provider = self.object(id);
                let object = self.object(before.card);
                provider.zone == Zone::Battlefield
                    && provider.card.zone_replacement().is_some_and(|rule| {
                        zone_replacements::opponent_graveyard_card_matches(
                            rule,
                            provider.controller,
                            object.owner,
                            object.controller,
                            object.zone,
                            true,
                        )
                    })
                    && self.printed_abilities_available(id)
            }) {
            Zone::Exile
        } else {
            zone
        };
        let primary = if merge.as_ref().is_some_and(|row| !row.anchor().token) {
            card_zone
        } else {
            zone
        };
        let after = self.project_component(index, before, primary, meld_front, merge.as_ref());
        // Mutate stores a flat list, including the anchor. Components
        // cannot themselves denote separate merged permanents.
        if let Some(row) = merge {
            for part in &row.components {
                if part.object != before {
                    let i = self.departing_index(part.object);
                    self.project_component(
                        i,
                        part.object,
                        if part.token { zone } else { card_zone },
                        Some(part.card.front_face()),
                        None,
                    );
                }
            }
        }
        after
    }
    fn project_component(
        &mut self,
        index: usize,
        before: ObjectRef,
        primary: Zone,
        meld_front: Option<Card>,
        merge: Option<&mutate::MergedPermanent>,
    ) -> ObjectRef {
        // The mask describes the top, while the anchor resumes its
        // own identity below. The projection consumes the mask either way.
        let face_down_physical = if merge.is_none() {
            self.projected_face_down_physical(before)
        } else {
            None
        };
        // This already selects either the payment's current layers or the
        // live game. A missing projected row can mean the copy has expired.
        let physical_copy = self
            .temporary_copy_rows_state()
            .as_ref()
            .and_then(|rows| rows.iter().find(|row| row.object == before))
            .map(|row| (row.physical_card, row.physical_kind));
        let resource = &mut self.resources[index];
        let object = &mut resource.object;
        let from = object.zone;
        let graveyard_arrival = from != Zone::Graveyard && primary == Zone::Graveyard;
        let owner = object.owner;
        Self::set_projected_zone_and_controller(
            &mut self.controlled_permanents,
            object,
            primary,
            owner,
        );
        object.generation = object
            .generation
            .checked_add(1)
            .capacity("virtual generation exhausted");
        // Departure facts retain the old face. The new object has its
        // physical identity even when the melded permanent was a copy.
        if let Some(row) = merge {
            object.card = row.anchor().card;
            object.copy_kind = row.original_kind;
        } else if let Some((card, kind)) = physical_copy {
            object.card = card;
            object.copy_kind = kind;
        }
        if let Some(front) = meld_front {
            object.card = front;
        } else if let Some(physical) = face_down_physical {
            object.card = physical.front_face();
        } else if !object.is_token() && !object.is_spell_copy() {
            object.card = object.card.front_face();
        }
        object.counters = InitialCounters::default();
        object.growth = Stats::default();
        object.attached_to = None;
        object.attached_to_player = None;
        object.summoning_sick = false;
        object.tapped = false;
        object.damage = 0;
        object.damaged_this_turn = false;
        object.damage_dealt_this_turn = DamageDealtThisTurn::None;
        object.targeted_this_turn_by = 0;
        object.exerted_this_turn = false;
        object.incarnation_history = IncarnationHistory::EMPTY;
        object.deathtouch_since_sba = false;
        object.gained_keywords = Keywords::NONE;
        object.text_changes = Default::default();
        object.used_abilities = 0;
        object.loyalty_usage = LoyaltyUsage::UNUSED;
        object.flashback = false;
        object.entered_from_cast_spell = false;
        object.entered_kicked = false;
        object.cast_marker = None;
        object.class_level = 1;
        resource.attacking = false;
        let after = ObjectRef {
            card: before.card,
            generation: object.generation,
        };
        if let Some(projection) = &mut self.entry_projection {
            projection
                .manifested
                .retain(|(source, _)| *source != before);
        }
        live_counters::set(&mut self.named_counters, before, None);
        self.project_copy_departure(before, after, from, merge);
        if graveyard_arrival {
            let card = &self.resources[index].object;
            if card.is_card() && CharacteristicWorld::kinds(self, after.card) & 1 != 0 {
                let owner = card.owner;
                self.zone_change_turn_history
                    .record_creature_card_arrival(owner);
            }
        }
        after
    }
    pub(super) fn visit_projected_life_gains(
        &self,
        gains: &[(Player, u16)],
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        if gains.is_empty() {
            return emit(self);
        }
        if gains.len() > MAX_DEPARTURES {
            return false;
        }
        let mut next = self.clone();
        for &(player, base) in gains {
            let amount = match life_gain::projected_gain(&next, player, i128::from(base)) {
                Some(life_gain::LifeGainAmount::Gain(amount)) => amount,
                Some(life_gain::LifeGainAmount::Lose(_)) => {
                    return self.visit_projected_life_gain_events(gains, emit);
                }
                None => return false,
            };
            if amount > 0 {
                let life = if player == next.actor {
                    &mut next.life
                } else {
                    &mut next.other_life
                };
                *life = life
                    .checked_add(amount)
                    .capacity("projected life total exhausted");
                let gained = &mut next.life_gained[player.index()];
                *gained = gained
                    .checked_add(amount as u128)
                    .capacity("life gained this turn representation exhausted");
            }
        }
        emit(&next)
    }
    pub(super) fn set_cost_counter_prefix(&mut self, selected: &[(ObjectRef, CounterKind)]) {
        if let Some(c) = &mut self.cast_costs {
            c.counters = selected.into();
        }
    }
    /// Ordered payment starts after the mana ability window (CR 601.2g–h).
    /// An activation without tap contributions has to supply its entire
    /// locked total in mana. Spells can acquire convoke, improvise or delve
    /// from the very costs being paid, so keep their existing proofs.
    fn ordered_activation_total(&self) -> Option<u128> {
        let cost = self.cast_costs.as_ref()?.mana?;
        (matches!(self.purpose, mana_lots::Purpose::Activation(_))
            && !self.has_contributions()
            && self.has_ordered_convoke())
        .then(|| u128::from(cost.generic) + cost.colored.into_iter().map(u128::from).sum::<u128>())
    }

    /// Plain life payments and a locked mana bill do not compete for
    /// resources after mana activations. All fees remain separate choices
    /// at commitment, but any order has the same affordability proof.
    fn independent_life_completion(&self, c: &CostContext) -> Option<bool> {
        if !matches!(self.purpose, mana_lots::Purpose::Spell(_))
            || auto_tap::limits::active()
            || c.clauses.len() > usize::from(u16::MAX) + 1
        {
            return None;
        }
        let mut life = 0i128;
        let mut mana = false;
        let mut fee = None;
        let mut uniform = true;
        for row in &c.clauses {
            if row.paid {
                continue;
            }
            match row.clause {
                CastCostClause::Mana => mana = true,
                CastCostClause::Life(amount) | CastCostClause::AlternativeLife(amount) => {
                    uniform &= *fee.get_or_insert(amount) == amount;
                    life += i128::from(amount);
                }
                _ => return None,
            }
        }
        if life == 0 || self.has_contributions() {
            return None;
        }
        if !ordinary_mana::independent_life_payments(self, c.actor, self.life > life) {
            // Equal fees have a predictable nonlethal prefix. Project that
            // prefix once, leaving the potentially lethal payment and any
            // later costs to the ordinary replacement and transform logic.
            if !uniform
                || self.life <= 0
                || !ordinary_mana::independent_life_payments(self, c.actor, true)
            {
                return None;
            }
            let fee = i128::from(fee?);
            let count = (self.life - 1) / fee;
            // Keep the same proof after each committed fee. Replaying
            // every loss for every next slot would duplicate projected
            // worlds once the unpaid list drops below the planner limit.
            if count == 0 {
                return None;
            }
            let mut remaining = c.unpaid();
            let prefix = fee * count;
            if !life_loss::cost_payment_allowed(self, c.life_cost_kind, prefix) {
                return Some(false);
            }
            let mut skip = count;
            remaining.retain(|&i| {
                if skip == 0 || matches!(c.clauses[i].clause, CastCostClause::Mana) {
                    return true;
                }
                skip -= 1;
                false
            });
            let mut next = self.clone();
            next.pay_ordinary_projected_life(c.actor, prefix);
            let mut later = c.clone();
            later.active = c
                .active
                .filter(|&i| matches!(c.clauses[usize::from(i)].clause, CastCostClause::Mana));
            return Some(next.complete_cost_rows(&later, &remaining));
        }
        Some(
            self.life >= life
                && life_loss::cost_payment_allowed(self, c.life_cost_kind, life)
                && (!mana || self.mana_clause_payable(c)),
        )
    }

    pub(in crate::engine) fn cost_completion(&self) -> bool {
        // Completion may project this whole world, even for one named row.
        legality_work::charge(self.resource_by_id.len());
        let Some(context) = &self.cast_costs else {
            return true;
        };
        // Only the caller may activate more mana abilities. Do not walk
        // every material subset at a node where this pool is too small.
        // Count even restricted mana in case a later cost makes it usable.
        if self
            .ordered_activation_total()
            .is_some_and(|needed| self.mana.into_iter().fold(0u128, u128::saturating_add) < needed)
        {
            return false;
        }
        if let Some(payable) = self.independent_life_completion(context) {
            return payable;
        }
        self.complete_cost_rows(context, &context.unpaid())
    }

    #[cfg(feature = "test-support")]
    /// A linked permanent may return when the player pays a nonmana cost.
    /// That return is too late to tap. A sacrifice or other departure during
    /// a mana activation can instead return a live producer, so require every
    /// available mana ability to leave the battlefield intact.
    pub(super) fn linked_activation_shortfall(&self) -> bool {
        let Some(needed) = self.ordered_activation_total() else {
            return false;
        };
        !self.has_ability_removal_except_chosen_land_types()
            && !self.tap_life_cost_can_be_replaced(true)
            && !returned_auras::has_rows(self)
            && self.fixed_payment_inventory(|a| {
                Self::tap_mana_cost(a, true) && matches!(a.program, [Instruction::AddMana(_)])
            })
            && self.static_sources().iter().all(|&id| {
                self.object(id).zone != Zone::Battlefield || self.fixed_tap_characteristics(id)
            })
            && self
                .mana_upper_until(needed, self.tap_mana_effects_upper(false), false)
                .0
                < needed
    }
    fn casualty_eligible(
        &self,
        actor: Player,
        row: &CasualtyDeclaration,
        resource: &Resource,
    ) -> bool {
        resource.object.zone == Zone::Battlefield
            && resource.object.controller == actor
            && CharacteristicWorld::kinds(self, resource.id) & 1 != 0
            && self.power(resource.id) >= row.minimum_power()
            && !self.sacrifice_payment_prohibited(resource.id)
    }
    fn conspire_candidate(&self, actor: Player, colors: u8, index: usize) -> bool {
        let resource = &self.resources[index];
        resource.object.zone == Zone::Battlefield
            && resource.object.controller == actor
            && !resource.object.tapped
            && CharacteristicWorld::kinds(self, resource.id) & 1 != 0
            && CharacteristicWorld::colors(self, resource.id) & colors != 0
    }
    fn complete_conspire_clause(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        current: &CostContext,
        later: &CostContext,
        remaining: &[usize],
        instance: u16,
    ) -> bool {
        let colors = CharacteristicWorld::colors(self, current.source.card);
        let mut complete = |[first, second]: [usize; 2]| {
            let mut next = self.clone();
            next.resources[first].object.tapped = true;
            next.resources[second].object.tapped = true;
            accept(&next, later, remaining)
        };
        if let Some(objects) = current.conspire[usize::from(instance)].objects {
            // A selected pair is one exact payment, not a prefix to enumerate.
            // Resource insertion order differs from public object/action order.
            if objects[0].card >= objects[1].card {
                return false;
            }
            let mut pair = [0; 2];
            for (index, object) in objects.iter().enumerate() {
                let Some(resource) = self
                    .resources
                    .iter()
                    .position(|r| r.id == object.card && r.object.generation == object.generation)
                else {
                    return false;
                };
                if !self.conspire_candidate(current.actor, colors, resource) {
                    return false;
                }
                pair[index] = resource;
            }
            return complete(pair);
        }
        let mut eligible = (0..self.resources.len())
            .filter(|&i| self.conspire_candidate(current.actor, colors, i));
        let (Some(a), Some(b)) = (eligible.next(), eligible.next()) else {
            return false;
        };
        complete([a, b])
    }
    fn combined_evidence_deficit(&self, c: &CostContext, remaining: &[usize]) -> bool {
        let Some(printed) = c.additional.and_then(evidence::threshold) else {
            return false;
        };
        if !self.game.state.exile_links.is_empty() {
            return false;
        }
        let mut alternative = None;
        let mut includes_printed = false;
        for &i in remaining {
            match c.clauses[i].clause {
                CastCostClause::Mana => {}
                CastCostClause::OriginEvidence(n) => alternative = Some(n),
                CastCostClause::Additional => includes_printed = true,
                _ => return false,
            }
        }
        let Some(alternative) = alternative.filter(|_| includes_printed) else {
            return false;
        };
        // In this packet neither evidence nor mana contributors can add a
        // graveyard card. Ignore prohibitions for a conservative upper bound.
        let mut spent = legality_work::table(false, self.resource_by_id.len());
        for paid in &c.paid_evidence {
            spent[paid.card as usize] = true;
        }
        let available = self
            .resources
            .iter()
            .filter(|resource| {
                let object = &resource.object;
                let reference = self.reference(resource.id);
                object.zone == Zone::Graveyard
                    && object.owner == c.actor
                    && object.is_card()
                    && reference != c.source
                    && !spent[reference.card as usize]
            })
            .map(|resource| u128::from(resource.object.card.fixed_mana_value()))
            .sum::<u128>();
        available < u128::from(printed) + u128::from(alternative)
    }

    /// Here the mana window is closed. Graveyard exile cannot itself
    /// produce mana or release a source's linked cards. An uncertain
    /// contributor makes the bound inconclusive.
    fn escape_mana_bound(&self, c: &CostContext, reserve: Option<u16>) -> Option<bool> {
        let cost = c.mana?;
        // Ordinary, untagged mana remains spendable regardless of which cards
        // leave the graveyard or which other spending permissions are lost.
        if !c.delve_selected
            && !self.purpose.treasure_only()
            && convoke::payable(
                mana_lots::ordinary(self.mana, &self.lots),
                cost.colored,
                cost.generic,
                &[0; 32],
            )
        {
            return Some(true);
        }
        let mana_lots::Purpose::Spell(spell) = self.purpose else {
            return None;
        };
        // Copy expiry and face changes can introduce providers not present
        // on the current face. Allow every substitution in that case.
        let uncertain = self.mismatched_bound_source()
            || self.temporary_copy_rows_state().is_some()
            || self.entry_projection.is_some();
        if self.escape_contribution_deficit(c.actor, spell, cost, reserve, uncertain) {
            return Some(false);
        }
        if uncertain {
            return None;
        }
        // With only this graveyard payment left alongside Mana, exiling
        // cards does not change printed battlefield providers, their control,
        // spell types or eligible lots in this world. Check actual providers
        // (including the controller), not potential grants to another player.
        if let Some(reserve) = reserve
            && spell.color_payment_source.is_none()
            && spell.linked_mana_source.is_none()
            && self.controls().is_none()
            && self.game.state.temporary_controls.is_none()
            && self.fixed_escape_payment_layers()
        {
            return Some(self.mana_clause_with_reserve(c, reserve));
        }
        None
    }

    /// With controller, copy and face changes excluded, the type and color
    /// layers read battlefield identities, attachments, counters, choices and
    /// timestamps. Neither graveyard exile nor tapping for mana changes those
    /// inputs. The same holds for ability removal by an attachment, loyalty
    /// counters, land types or a resolved effect on an exact permanent.
    ///
    /// Live removal can depend on a subtype earned from the graveyard or
    /// from tapping. An animation can also depend on a helper's tap state.
    /// In either case retain the ordered search. Changes to power, toughness
    /// or keywords alone do not affect the matching of contributors or lots.
    fn fixed_escape_payment_layers(&self) -> bool {
        let Some(roles) = self.roles() else {
            return true;
        };
        if roles
            .animations
            .iter()
            .any(|row| row.while_source_tapped.is_some())
        {
            return false;
        }
        let provides = |source: ObjectRef, predicate: fn(&StaticAbilityFragment) -> bool| {
            self.object(source.card).zone == Zone::Battlefield
                && self.reference(source.card) == source
                && self
                    .definition(source.card)
                    .static_fragments()
                    .any(predicate)
        };
        let live_removal = roles.ability_removal_sources.iter().any(|&source| {
            provides(source, |fragment| {
                matches!(fragment, StaticAbilityFragment::RemoveLiveAbilities(_))
            })
        });
        !live_removal
            || !roles.ability_timestamps.iter().any(|row| {
                provides(row.source, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::SourceGraveyardAllTypes { .. }
                            | StaticAbilityFragment::SourceTappedCreatureTypes(_)
                    )
                })
            })
    }

    fn escape_contribution_deficit(
        &self,
        actor: Player,
        spell: mana_lots::Source,
        cost: ManaCost,
        reserve: Option<u16>,
        uncertain: bool,
    ) -> bool {
        // Allow every applicable printed grant, including suppressed ones,
        // and both controllers whenever control can change. No ability needs
        // to be active now to contribute to this upper bound.
        let changing_control =
            uncertain || self.controls().is_some() || self.game.state.temporary_controls.is_some();
        let potential = |object: &Object| {
            object.zone == Zone::Battlefield && (changing_control || object.controller == actor)
        };
        let mut convoke = uncertain || spell.card.has_convoke();
        let mut improvise = spell.card.has_improvise() || self.activation_tap_payment.is_some();
        let mut delve = uncertain || spell.card.has_delve();
        let mut flexible = uncertain
            || spell.spend_any_mana
            || spell.spend_any_color
            || spell.foreign_stash
            || spell.opposing_ice_exile
            || spell.color_payment_source.is_some()
            || spell.linked_mana_source.is_some();
        for &id in self.static_sources() {
            let source = self.object(id);
            if !potential(source) {
                continue;
            }
            convoke |= convoke::provides_convoke(self.definition(id), &spell);
            for fragment in source.card.static_fragments() {
                match fragment {
                    StaticAbilityFragment::SpellDelve(_) => delve = true,
                    StaticAbilityFragment::SpellImprovise(_) => improvise = true,
                    StaticAbilityFragment::SpendManaAsAnyColor
                    | StaticAbilityFragment::SpendAnyManaForCreatures
                    | StaticAbilityFragment::SpendAnyColorForSpellKinds(_)
                    | StaticAbilityFragment::SpendAnyColorForSpellSubtype(_) => flexible = true,
                    _ => {}
                }
            }
        }
        // Each untapped permanent can contribute at most one symbol.
        // Ignore its type and colors. Other costs can untap it or discard
        // new delve cards, so relax those two limits when they remain.
        let taps = if convoke || improvise {
            self.resources
                .iter()
                .filter(|r| {
                    potential(&r.object) && (!r.object.tapped || reserve.is_none() || uncertain)
                })
                .count() as u128
        } else {
            0
        };
        let delvers = if !delve {
            0
        } else if let Some(reserve) = reserve {
            let cards = self
                .resources
                .iter()
                .filter(|r| {
                    r.object.zone == Zone::Graveyard
                        && r.object.owner == actor
                        && r.object.is_card()
                })
                .count();
            cards.saturating_sub(usize::from(reserve)) as u128
        } else {
            u128::from(cost.generic)
        };
        // Count even restricted lots. Only convoke can help a color deficit.
        let pool = self.mana.into_iter().fold(0u128, u128::saturating_add);
        let colored = cost.colored.into_iter().map(u128::from).sum::<u128>();
        let deficit = if flexible {
            colored.saturating_sub(pool)
        } else {
            cost.colored
                .into_iter()
                .zip(self.mana)
                .map(|(need, have)| u128::from(need).saturating_sub(have))
                .sum()
        };
        let colored_helpers = if convoke { taps } else { 0 };
        pool.saturating_add(taps + delvers) < colored + u128::from(cost.generic)
            || deficit > colored_helpers
    }

    /// When mana and the escape group are independent, every legal prefix
    /// extends iff enough distinct cards remain. No subsets need projection.
    fn independent_escape_completion(&self, c: &CostContext, remaining: &[usize]) -> Option<bool> {
        let mut amount = None;
        let mut mana = false;
        let mut competing = false;
        for &i in remaining {
            match c.clauses[i].clause {
                CastCostClause::Escape(n) => amount = Some(n),
                CastCostClause::Mana => mana = true,
                _ => competing = true,
            }
        }
        let amount = amount?;
        // Other costs can create new fuel (e.g. by discarding), and a
        // battlefield departure can reveal a previously absent contributor.
        // Use only the negative mana bound, and only if no linked return,
        // copy expiry or face change can add definitions to the inventory.
        if competing
            && (!mana
                || !self.game.state.exile_links.is_empty()
                || self.game.state.bound_sources.is_some()
                || self.entry_projection.is_some()
                || self.copy_recipes.is_some()
                || self.temporary_copy_rows_state().is_some())
        {
            return None;
        }
        if mana && !self.escape_mana_bound(c, (!competing).then_some(amount))? {
            return Some(false);
        }
        if competing {
            return None;
        }
        let selected = &c.escape_exiles;
        if selected.len() > usize::from(amount) || self.graveyard_exiles_prohibited() {
            return Some(false);
        }
        let mut selected_ids = linear::IdSet::default();
        for &object in selected {
            if !selected_ids.insert(linear::identity(Some(object))) {
                return Some(false);
            }
        }
        let mut available = 0;
        let mut prefix = 0;
        for resource in &self.resources {
            let o = &resource.object;
            if o.zone != Zone::Graveyard || o.owner != c.actor || !o.is_card() {
                continue;
            }
            let object = ObjectRef {
                card: resource.id,
                generation: o.generation,
            };
            if object == c.source {
                continue;
            }
            available += 1;
            prefix += usize::from(selected_ids.contains(linear::identity(Some(object))));
            if available >= usize::from(amount) && prefix == selected.len() {
                return Some(true);
            }
        }
        Some(false)
    }

    fn complete_cost_rows(&self, c: &CostContext, remaining: &[usize]) -> bool {
        if remaining.len() > MAX_COST_CLAUSES {
            return false;
        }
        let mut world = std::borrow::Cow::Borrowed(self);
        let mut context = std::borrow::Cow::Borrowed(c);
        let mut rows = remaining.to_vec();
        while !rows.is_empty() {
            let mut successor = None;
            let advanced = world.complete_cost_row(&context, &rows, &mut |next, later, rest| {
                if !rest.is_empty() {
                    successor = Some((next.clone(), later.clone(), rest.to_vec()));
                }
                true
            });
            if !advanced {
                return false;
            }
            let Some((next, later, rest)) = successor else {
                return true;
            };
            debug_assert!(rest.len() < rows.len());
            world = std::borrow::Cow::Owned(next);
            context = std::borrow::Cow::Owned(later);
            rows = rest;
        }
        true
    }
    fn complete_cost_row(
        &self,
        c: &CostContext,
        remaining: &[usize],
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
    ) -> bool {
        let spell_card = match self.purpose {
            mana_lots::Purpose::Spell(spell) => Some(spell.card),
            _ => None,
        };
        let sacrifice_count_x = c.activation_sacrifice_x
            || spell_card.is_some_and(|card| {
                card.additional_cost()
                    .is_some_and(|spec| spec.kind == EffectChoiceKind::SacrificeXPermanents)
            });
        if auto_tap::limits::active() {
            auto_tap::limits::charge();
            if remaining.len() > 2
                || remaining.iter().any(|&i| {
                    !auto_tap::limits::simple_clause(
                        c.clauses[i].clause,
                        c.additional,
                        spell_card,
                        sacrifice_count_x,
                    )
                })
            {
                auto_tap::limits::hand_off();
            }
        }
        if remaining.is_empty() {
            return true;
        }
        if self.combined_evidence_deficit(c, remaining) {
            return false;
        }
        if let Some(completes) = self.independent_escape_completion(c, remaining) {
            return completes;
        }
        // With only Teamwork and Mana left, these inner costs merely tap
        // contributors. They cannot add mana or restore/change a type, color,
        // provider or mana-type permission. The current Hall test is therefore
        // an upper bound before any teammates are spent. Each subsequent
        // choice is checked against its live power.
        // Other costs may remove suppression or return providers, so they must
        // keep the general path even when mana is not currently payable.
        if remaining
            .iter()
            .any(|&i| matches!(c.clauses[i].clause, CastCostClause::Teamwork(_)))
            && remaining
                .iter()
                .any(|&i| c.clauses[i].clause == CastCostClause::Mana)
            && remaining.iter().all(|&i| {
                matches!(
                    c.clauses[i].clause,
                    CastCostClause::Teamwork(_) | CastCostClause::Mana
                )
            })
            && !self.mana_clause_payable(c)
        {
            return false;
        }
        // Respect a clause the player has begun. Otherwise use one order,
        // leaving mana until material choices are known. Untapping requires
        // that the taps for mana have already occurred.
        // Pay with delve before sacrificing its provider when the existing
        // graveyard suffices. Do not try both orders.
        let keep_delve = c
            .additional
            .is_some_and(|cost| matches!(cost.kind, EffectChoiceKind::Sacrifice))
            && remaining
                .iter()
                .any(|&i| c.clauses[i].clause == CastCostClause::Mana)
            && self.delve_available()
            && self.mana_clause_payable(c);
        // With ordinary mana and no other clauses, chosen discard identities
        // cannot affect the price. Prove mana first, even for large hands.
        let independent_discard = c
            .additional
            .is_some_and(|spec| matches!(spec.kind, EffectChoiceKind::DiscardXCards(Some(_))))
            && !self.has_contributions()
            && remaining.iter().all(|&i| {
                matches!(
                    c.clauses[i].clause,
                    CastCostClause::Additional | CastCostClause::Mana
                )
            });
        let Some((position, &index)) = remaining
            .iter()
            .enumerate()
            .filter(|(_, i)| c.active.is_none_or(|active| usize::from(active) == **i))
            .min_by_key(|(_, i)| match c.clauses[**i].clause {
                CastCostClause::Additional
                    if keep_delve || sacrifice_count_x || independent_discard =>
                {
                    4
                }
                CastCostClause::Additional
                    if c.additional.is_some_and(|a| {
                        matches!(
                            a.kind,
                            EffectChoiceKind::UntapCreatures(_) | EffectChoiceKind::ProcessExiled
                        )
                    }) =>
                {
                    4
                }
                CastCostClause::Behold(_) | CastCostClause::RevealHandSubtype(_) => 0,
                CastCostClause::Mana => 3,
                CastCostClause::Escape(_)
                | CastCostClause::CraftSource
                | CastCostClause::OriginEvidence(_) => 2,
                _ => 1,
            })
        else {
            return false;
        };
        let clause = c.clauses[index].clause;
        let mut rest = remaining.to_vec();
        rest.remove(position);
        let mut later = c.clone();
        later.active = None;
        if matches!(
            c.clauses[index].clause,
            CastCostClause::Additional
                | CastCostClause::OriginCounters(_)
                | CastCostClause::OriginEvidence(_)
        ) {
            later.selected.clear();
            later.exact = false;
            later.counters.clear();
        }
        match c.clauses[index].clause {
            CastCostClause::OriginCounters(amount) => {
                let requirement = EffectChoiceKind::RemoveCreatureCounters(amount)
                    .counter_requirement(Some(c.source))
                    .or_rollback("complete cost row");
                if self.complete_counter_cost(accept, c, &later, &rest, requirement) {
                    return true;
                }
            }
            CastCostClause::Teamwork(minimum) => {
                if self.complete_teamwork_clause(accept, c, &later, &rest, minimum) {
                    return true;
                }
            }
            CastCostClause::Blight { amount, selected } => {
                for (slot, resource) in self.resources.iter().enumerate() {
                    let reference = self.reference(resource.id);
                    if selected.is_some_and(|wanted| wanted != reference) {
                        continue;
                    }
                    if self.visit_blight_cost_projection(slot, u32::from(amount), &mut |next| {
                        accept(next, &later, &rest)
                    }) {
                        return true;
                    }
                }
            }
            CastCostClause::Mana => {
                if self.complete_convoke_clause(accept, c, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::Life(amount) | CastCostClause::AlternativeLife(amount) => {
                if (amount == 0 || self.life >= i128::from(amount))
                    && life_loss::cost_payment_allowed(self, c.life_cost_kind, i128::from(amount))
                    && self.visit_life_payment(self.actor, i128::from(amount), &[], &mut |next| {
                        accept(next, &later, &rest)
                    })
                {
                    return true;
                }
            }
            clause @ (CastCostClause::Behold(subtype)
            | CastCostClause::RevealHandSubtype(subtype)) => {
                let allow_battlefield = matches!(clause, CastCostClause::Behold(_));
                if hand_choices::visit_subtype_witnesses(
                    self,
                    c.actor,
                    subtype,
                    &[c.source],
                    allow_battlefield,
                    None,
                    |_| true,
                ) && accept(self, &later, &rest)
                {
                    return true;
                }
            }
            CastCostClause::Conspire(instance) => {
                if self.complete_conspire_clause(accept, c, &later, &rest, instance) {
                    return true;
                }
            }
            CastCostClause::Casualty(instance) => {
                let row = &c.casualty[usize::from(instance)];
                let candidates = match row.sacrifice {
                    Some(r) => self
                        .resources
                        .get(self.resource_by_id[r.card as usize])
                        .map_or(&[][..], std::slice::from_ref),
                    None => self.resources.as_slice(),
                };
                for resource in candidates {
                    let r = self.reference(resource.id);
                    if row.sacrifice.is_some_and(|wanted| wanted != r)
                        || !self.casualty_eligible(c.actor, row, resource)
                    {
                        continue;
                    }
                    if self
                        .cost_departures(&[r], Zone::Graveyard, &mut |w| accept(w, &later, &rest))
                    {
                        return true;
                    }
                }
            }
            CastCostClause::Harmonize(object) => {
                if harmonize::contribution(self, c.actor, object).is_some()
                    && let Some(index) = self.resources.iter().position(|r| {
                        r.id == object.card && r.object.generation == object.generation
                    })
                {
                    let mut next = self.clone();
                    next.resources[index].object.tapped = true;
                    if accept(&next, &later, &rest) {
                        return true;
                    }
                }
            }
            CastCostClause::Mill(cards) => {
                // A projected life payment may already have exiled some
                // cards. Count physical cards still in the library without
                // moving them or checking any hidden characteristics.
                let required = usize::from(cards);
                let available = self.game.state.players[c.actor.index()]
                    .library
                    .iter()
                    .rev()
                    .filter(|&&id| {
                        let object = self.object(id);
                        object.zone == Zone::Library && object.is_card()
                    })
                    .take(required)
                    .count();
                if available == required && accept(self, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::SacrificeSource => {
                if self.reference(c.source.card) == c.source
                    && self.object(c.source.card).zone == Zone::Battlefield
                    && self.object(c.source.card).controller == c.actor
                    && !self.sacrifice_payment_prohibited(c.source.card)
                    && self.cost_departures(&[c.source], Zone::Graveyard, &mut |world| {
                        accept(world, &later, &rest)
                    })
                {
                    return true;
                }
            }
            CastCostClause::CraftSource => {
                if self.reference(c.source.card) == c.source
                    && self.object(c.source.card).zone == Zone::Battlefield
                    && self.cost_departures(&[c.source], Zone::Exile, &mut |world| {
                        accept(world, &later, &rest)
                    })
                {
                    return true;
                }
            }
            CastCostClause::SneakReturn(selected) => {
                for attack in &self.game.state.attackers {
                    let object = self.game.object_ref(attack.card);
                    if selected.is_none_or(|wanted| wanted == object)
                        && self.cost_object(sneak::COST, object, c.source)
                        && self.cost_departures(&[object], Zone::Hand, &mut |world| {
                            accept(world, &later, &rest)
                        })
                    {
                        return true;
                    }
                }
            }
            CastCostClause::WebSlingingReturn(selected) => {
                for resource in &self.resources {
                    let object = self.reference(resource.id);
                    if selected.is_none_or(|wanted| wanted == object)
                        && self.cost_object(web_slinging::RETURN_COST, object, c.source)
                        && (rest.is_empty()
                            || self.cost_departures(&[object], Zone::Hand, &mut |world| {
                                accept(world, &later, &rest)
                            }))
                    {
                        return true;
                    }
                }
            }
            CastCostClause::BeamMeUpReturn(selected, provider) => {
                for resource in &self.resources {
                    let object = self.reference(resource.id);
                    if selected.is_none_or(|wanted| wanted == object)
                        && Some(object) != provider
                        && !self.beam_return_prohibited(object)
                        && self.cost_object(web_slinging::BEAM_RETURN_COST, object, c.source)
                        && (rest.is_empty()
                            || self.cost_departures(&[object], Zone::Hand, &mut |world| {
                                accept(world, &later, &rest)
                            }))
                    {
                        return true;
                    }
                }
            }
            CastCostClause::OriginDiscard(_)
            | CastCostClause::OriginDiscardNamed { .. }
            | CastCostClause::PrintedDiscard { .. }
            | CastCostClause::OriginSacrificeCreature(_)
            | CastCostClause::OriginGraveyardExile { .. } => {
                let (cost, selected) = clause
                    .origin_object_payment()
                    .or_rollback("origin object payment");
                let mut payment = c.clone();
                payment.additional = Some(cost);
                payment.selected = selected.into_iter().collect();
                payment.exact = selected.is_some();
                if self.complete_additional(accept, &payment, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::OriginForage => {
                if self.complete_origin_forage(accept, c, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::Escape(amount) => {
                let mut payment = c.clone();
                payment.additional = Some(escape::exile_cost(amount));
                payment.selected.clone_from(&c.escape_exiles);
                payment.exact = payment.selected.len() == usize::from(amount);
                if self.complete_additional(accept, &payment, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::OriginEvidence(threshold) => {
                let mut payment = c.clone();
                payment.additional = Some(evidence::cost(threshold));
                if c.active.is_none() {
                    payment.selected.clear();
                    payment.exact = false;
                }
                if self.complete_additional(accept, &payment, &later, &rest) {
                    return true;
                }
            }
            CastCostClause::Additional => {
                if self.complete_additional(accept, c, &later, &rest) {
                    return true;
                }
            }
        }
        false
    }
    pub(in crate::engine) fn set_teamwork_prefix(&mut self, selected: &[ObjectRef], exact: bool) {
        let c = self
            .cast_costs
            .as_mut()
            .or_rollback("teamwork cost context");
        c.teammates = selected.into();
        c.teamwork_exact = exact;
    }
    fn complete_teamwork_clause(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        c: &CostContext,
        later: &CostContext,
        rest: &[usize],
        minimum: u16,
    ) -> bool {
        let eligible = |r: ObjectRef| {
            let o = self.object(r.card);
            self.reference(r.card) == r
                && o.zone == Zone::Battlefield
                && o.controller == c.actor
                && !o.tapped
                && CharacteristicWorld::kinds(self, r.card) & 1 != 0
        };
        if !c.teammates.iter().all(|&r| eligible(r)) {
            return false;
        }
        let mut next = self.clone();
        let mut sum = saddle::PowerSum::default();
        let mut selected = legality_work::table(false, self.resource_by_id.len());
        for &r in &c.teammates {
            if std::mem::replace(&mut selected[r.card as usize], true) {
                return false;
            }
            let i = self.resource_by_id[r.card as usize];
            let Some(row) = next.resources.get_mut(i) else {
                return false;
            };
            row.object.tapped = true;
            sum.add(self.power(r.card));
        }
        if !c.teamwork_exact {
            for (i, resource) in self.resources.iter().enumerate() {
                if sum.enough(minimum) {
                    break;
                }
                let r = self.reference(resource.id);
                if selected[r.card as usize] || !eligible(r) {
                    continue;
                }
                let power = self.power(r.card);
                if power > 0 {
                    sum.add(power);
                    next.resources[i].object.tapped = true;
                }
            }
        }
        sum.enough(minimum) && accept(&next, later, rest)
    }
    pub(super) fn has_ordered_convoke(&self) -> bool {
        self.cast_costs.as_ref().is_some_and(|c| {
            c.clauses
                .iter()
                .any(|r| !r.paid && r.clause == CastCostClause::Mana)
        })
    }
    /// A deliberately narrow negative bound across future mana-source moves.
    /// Unknown providers and non-tap mutations retain the complete search.
    pub(super) fn pure_tap_teamwork_deficit(&self, goal: &FundingGoal) -> bool {
        let Some(c) = &self.cast_costs else {
            return false;
        };
        let mut minimum = None;
        for row in c.clauses.iter().filter(|row| !row.paid) {
            match row.clause {
                CastCostClause::Teamwork(n) => minimum = Some(minimum.unwrap_or(0).max(n)),
                CastCostClause::Mana => (),
                _ => return false,
            }
        }
        let Some(minimum) = minimum else {
            return false;
        };
        let mut upper = saddle::PowerSum::default();
        for resource in &self.resources {
            let o = &resource.object;
            if o.zone == Zone::Battlefield
                && o.controller == c.actor
                && !o.tapped
                && CharacteristicWorld::kinds(self, resource.id) & 1 != 0
            {
                let power = self.power(resource.id);
                if power > 0 {
                    upper.add(power);
                }
            }
        }
        if upper.enough(minimum) {
            return false;
        }
        if goal.source.is_some()
            || goal.reserve.is_some()
            || self.entry_projection.is_some()
            || self.controls().is_some()
            || self.payment_source.is_some()
            || self.cost_group.is_some()
            || !self.sacrifice_group.is_empty()
            || self.game.state.borrowed_links.is_some()
            || !self.game.state.exile_links.is_empty()
        {
            return false;
        }
        if self
            .roles()
            .is_some_and(|r| !r.base_stats.is_empty() || !r.live_static.is_empty())
        {
            return false;
        }
        // Inspect every resource and every immutable mana activation, including
        // hidden/nonbattlefield/unavailable routes. Pure taps cannot introduce
        // a new route, recipient, incarnation or counter configuration.
        for resource in &self.resources {
            let card = resource.object.card;
            if self
                .mana_activations(resource.id)
                .any(|(_, a, borrowed, acquired, granted)| {
                    borrowed.is_some()
                        || acquired.is_some()
                        || granted.is_some()
                        || !Self::only_tap_mana(a)
                })
                || CharacteristicWorld::granted_mana(self, resource.id)
                    .iter()
                    .any(|g| g.sacrifice)
            {
                return false;
            }
            if resource.object.zone != Zone::Battlefield {
                continue;
            }
            if card.static_fragments().any(|f| {
                !matches!(
                    f,
                    crate::cards::StaticAbilityFragment::Changeling
                        | crate::cards::StaticAbilityFragment::AttachmentStats(_)
                        | crate::cards::StaticAbilityFragment::AttachmentKeywords(_)
                        | crate::cards::StaticAbilityFragment::AttachmentTrigger(_)
                        | crate::cards::StaticAbilityFragment::SpellImprovise(_)
                        | crate::cards::StaticAbilityFragment::TapMana {
                            condition: None,
                            ..
                        }
                        | crate::cards::StaticAbilityFragment::NoMaximumHandSize
                        | crate::cards::StaticAbilityFragment::PlayersNoMaximumHandSize
                        | crate::cards::StaticAbilityFragment::MaximumHandSize(_)
                        | crate::cards::StaticAbilityFragment::AdjustMaximumHandSize { .. }
                        | crate::cards::StaticAbilityFragment::SpendAnyManaForCreatures
                        | crate::cards::StaticAbilityFragment::SpendAnyColorForSpellKinds(_)
                        | crate::cards::StaticAbilityFragment::SpendAnyColorForSpellSubtype(_)
                )
            }) {
                return false;
            }
        }
        // Ordinary Teamwork keeps its mana in FundingGoal rather than an ordered
        // Mana row. Fixed attachment bonuses/keywords/trigger grants do not
        // change from pure tap/AddMana moves; no attachment can move here.
        // In this flat class base exceptions, fixed animation/base values,
        // counters, growth, choices and copy layers remain immutable. No mana
        // step changes turn/combat/attachment state. Further taps can only
        // remove a candidate from this exact positive-power upper sum.
        true
    }
    pub(super) fn only_tap_mana(a: &ActivatedAbility) -> bool {
        Self::tap_mana_cost(a, false) && matches!(a.program, [Instruction::AddMana(_)])
    }
    pub(super) fn tap_mana_cost(a: &ActivatedAbility, allow_life: bool) -> bool {
        let c = a.cost;
        a.origin == ActivationOrigin::Battlefield
            && c.tap
            && !c.sacrifice
            && !c.exile_self
            && !c.discard
            && (allow_life || c.life == 0)
            && c.remove.is_none()
            && c.loyalty.is_none()
            && c.additional.is_none()
            && !a.exhaust
            && !a.once_per_turn
    }
    fn mana_clause_payable(&self, c: &CostContext) -> bool {
        self.mana_clause_with_reserve(c, 0)
    }
    fn mana_clause_with_reserve(&self, c: &CostContext, reserve: u16) -> bool {
        if c.delve_selected && !self.delve_available() {
            return false;
        }
        let Some(cost) = c.mana else {
            return false;
        };
        let purpose = self.live_mana_purpose().with_required(cost.colored);
        let mut masks = self.contribution_masks(c.tap_payment_used);
        // Delve draws on exactly the same pool of other cards as escape.
        // Reserve the entire group, including any selected prefix. A short
        // graveyard fails the independent count check as well.
        if reserve > 0 && self.delve_available() {
            masks[0] = masks[0].saturating_sub(u64::from(reserve));
        }
        convoke::payable_in(
            self,
            c.actor,
            purpose,
            mana_lots::available(self.mana, &self.lots, purpose),
            &self.lots,
            cost.colored,
            cost.generic,
            &masks,
        )
    }
    fn complete_convoke_clause(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        c: &CostContext,
        later: &CostContext,
        rest: &[usize],
    ) -> bool {
        // The fixed color masks account for all eligible contributions.
        // Concrete contributor choices are validated when submitted.
        self.mana_clause_payable(c) && accept(self, later, rest)
    }
    pub(super) fn mark_mana_clause_paid(&mut self) {
        if let Some(c) = &mut self.cast_costs {
            for row in &mut c.clauses {
                if row.clause == CastCostClause::Mana {
                    row.paid = true;
                }
            }
            c.active = None;
        }
    }
    pub(in crate::engine) fn project_convoker(
        &mut self,
        object: ObjectRef,
        contribution: ConvokeContribution,
    ) -> bool {
        let Some(index) = self
            .resources
            .iter()
            .position(|r| r.id == object.card && r.object.generation == object.generation)
        else {
            return false;
        };
        let r = &self.resources[index];
        if r.object.zone != Zone::Battlefield
            || r.object.controller != self.actor
            || r.object.tapped
            || CharacteristicWorld::kinds(self, object.card) & 1 == 0
        {
            return false;
        }
        let colors = CharacteristicWorld::colors(self, object.card);
        let Some(c) = &mut self.cast_costs else {
            return false;
        };
        let Some(cost) = &mut c.mana else {
            return false;
        };
        if !contribution.apply(colors, cost) {
            return false;
        }
        self.resources[index].object.tapped = true;
        true
    }
    pub(in crate::engine) fn project_improviser(&mut self, object: ObjectRef) -> bool {
        if !self.improvise_available() || !improvise::eligible(self, self.actor, object) {
            return false;
        }
        self.project_generic_tapper(object)
    }
    pub(in crate::engine) fn project_substituter(&mut self, object: ObjectRef) -> bool {
        let Some(payment) = self.activation_tap_payment else {
            return false;
        };
        if !self.cast_costs.as_ref().is_some_and(|context| {
            (context.tap_payment_used as u64) < payment.cap()
                && payment.eligible(self, self.actor, object)
        }) || !self.project_generic_tapper(object)
        {
            return false;
        }
        self.cast_costs
            .as_mut()
            .or_rollback("declared costs")
            .tap_payment_used += 1;
        true
    }
    fn project_generic_tapper(&mut self, object: ObjectRef) -> bool {
        let Some(index) = self
            .resources
            .iter()
            .position(|r| r.id == object.card && r.object.generation == object.generation)
        else {
            return false;
        };
        let Some(cost) = self.cast_costs.as_mut().and_then(|c| c.mana.as_mut()) else {
            return false;
        };
        let Some(generic) = cost.generic.checked_sub(1) else {
            return false;
        };
        cost.generic = generic;
        self.resources[index].object.tapped = true;
        true
    }
    pub(in crate::engine) fn project_delver(&mut self, object: ObjectRef) -> bool {
        if !self.delve_available()
            || !delve::eligible(self, self.actor, object, self.payment_source)
        {
            return false;
        }
        let Some(context) = self.cast_costs.as_mut() else {
            return false;
        };
        let Some(cost) = context.mana.as_mut() else {
            return false;
        };
        let Some(remaining) = cost.generic.checked_sub(1) else {
            return false;
        };
        cost.generic = remaining;
        context.delve_selected = true;
        let mut projected = None;
        self.cost_departures(&[object], Zone::Exile, &mut |next| {
            projected = Some(next.clone());
            true
        });
        if let Some(next) = projected {
            *self = next;
            true
        } else {
            false
        }
    }
    fn complete_origin_forage(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        current: &CostContext,
        later: &CostContext,
        remaining: &[usize],
    ) -> bool {
        let mut payment = current.clone();
        payment.additional = Some(AdditionalCost {
            kind: EffectChoiceKind::Forage,
            filter: forage::food_cost().filter,
        });
        payment.selected.clear();
        payment.exact = false;
        if let Some(choice) = &current.origin_forage {
            payment.selected.clone_from(&choice.selected);
            payment.exact = choice.complete();
        }
        let chosen_route = current
            .origin_forage
            .as_ref()
            .and_then(|choice| choice.route);
        [ForageRoute::Food, ForageRoute::ExileThree]
            .into_iter()
            .any(|route| {
                if chosen_route.is_some_and(|chosen| chosen != route) {
                    return false;
                }
                payment.forage = Some(route);
                self.complete_additional(accept, &payment, later, remaining)
            })
    }

    fn complete_additional(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        c: &CostContext,
        later: &CostContext,
        remaining: &[usize],
    ) -> bool {
        let Some(mut spec) = c.additional else {
            // A mana alternative can waive a printed cost after its row was
            // added. Skip just this row so the planner still checks the mana.
            return accept(self, later, remaining);
        };
        if spec.kind == EffectChoiceKind::ProcessExiled {
            // Pay the opaque exile selection after other costs. Funding needs
            // only public zone membership and ownership, never a hidden face.
            return remaining.is_empty()
                && (0..self.game.state.objects.len()).any(|id| {
                    let object = self.object(id as CardId);
                    object.zone == Zone::Exile
                        && object.owner == c.actor.other()
                        && object.is_card()
                });
        }
        if let EffectChoiceKind::UntapCreatures(amount) = spec.kind {
            // This activation cost is chosen last, after mana and the printed
            // source tap. Its entries are independent since all untap together.
            if !remaining.is_empty() {
                return false;
            }
            let source_tapped = c.source_tap_reserved.then(|| {
                let mut next = self.clone();
                if let Some(source) = next.resources.iter_mut().find(|resource| {
                    resource.id == c.source.card
                        && resource.object.generation == c.source.generation
                }) {
                    source.object.tapped = true;
                }
                next
            });
            let world = source_tapped.as_ref().unwrap_or(self);
            let amount = usize::from(amount.get());
            return world
                .resources
                .iter()
                .filter(|resource| {
                    resource.object.zone == Zone::Battlefield
                        && resource.object.controller == c.actor
                        && resource.object.tapped
                        && self.game.additional_candidate_in_world(
                            world,
                            spec,
                            c.actor,
                            (c.source, c.words),
                            world.reference(resource.id),
                            additional_costs::CandidatePurpose::FundingPreview,
                        )
                })
                .take(amount)
                .count()
                == amount;
        }
        if spec.kind == EffectChoiceKind::DiscardRandomCard {
            // Check one guaranteed contribution without choosing a card or
            // sampling the RNG. Escape and delve need a card in the graveyard,
            // and evidence can use at most the lowest guaranteed mana value.
            let mut hand = self.resources.iter().filter(|r| {
                r.object.zone == Zone::Hand
                    && r.object.owner == c.actor
                    && r.object.is_card()
                    && self.reference(r.id) != c.source
            });
            if remaining.is_empty() {
                return hand.next().is_some();
            }
            // Check the type-specific replacement once for the entire hand.
            // Owner-wide replacements affect every candidate equally and
            // are applied by cost_departures to the single projected discard.
            let exile_spells = self.static_sources().iter().any(|&id| {
                let source = self.object(id);
                source.zone == Zone::Battlefield
                    && source.card.zone_replacement()
                        == Some(ZoneReplacementRule::ExileInstantSorceryCards)
                    && self.printed_abilities_available(id)
            });
            let exile_creatures = self.static_sources().iter().any(|&id| {
                let source = self.object(id);
                source.zone == Zone::Battlefield
                    && source.controller != c.actor
                    && source.card.zone_replacement()
                        == Some(ZoneReplacementRule::ExileOpponentCreatureCards)
                    && self.printed_abilities_available(id)
            });
            let exile_cycling = self.static_sources().iter().any(|&id| {
                let source = self.object(id);
                source.zone == Zone::Battlefield
                    && source.controller == c.actor
                    && source.card.zone_replacement()
                        == Some(ZoneReplacementRule::ExileControllerGraveyardCyclingCards)
                    && self.printed_abilities_available(id)
            });
            let choose_discard = || {
                hand.min_by_key(|r| {
                    let card = r.object.card;
                    let replaced = matches!(
                        card.zone_replacement(),
                        Some(
                            ZoneReplacementRule::RevealShuffleSelf
                                | ZoneReplacementRule::ExileSelfInsteadOfGraveyard
                        )
                    ) || (exile_spells && card.kind_mask() & 12 != 0)
                        || (exile_creatures && card.kind_mask() & crate::cards::CREATURE_KIND != 0)
                        || (exile_cycling && zone_replacements::has_available_cycling(self, r.id))
                        || zone_replacements::discard_with_madness(card)
                        || zone_replacements::discard_with_granted_madness(self, r.id);
                    (!replaced, card.fixed_mana_value())
                })
            };
            let Some(discard) = ability_evaluation::during_visit(self, choose_discard) else {
                return false;
            };
            return self.cost_departures(
                &[self.reference(discard.id)],
                Zone::Graveyard,
                &mut |world| accept(world, later, remaining),
            );
        }
        if spec.kind == EffectChoiceKind::DiscardHand {
            // The last clause always discards the current hand as one batch.
            // No later cost observes a projected world. In particular there
            // is no material selection or limit on the size of this hand.
            if remaining.is_empty() {
                return true;
            }
            // Only project departures if another ordered clause needs them.
            let hand = self
                .resources
                .iter()
                .filter_map(|resource| {
                    (resource.object.zone == Zone::Hand
                        && resource.object.owner == c.actor
                        && resource.object.is_card())
                    .then_some(self.reference(resource.id))
                })
                .collect::<Vec<_>>();
            return self.cost_departures(&hand, Zone::Graveyard, &mut |world| {
                accept(world, later, remaining)
            });
        }
        if let Some(life) = spec.kind.additional_life_payment() {
            if !c.exact
                && (life == 0 || self.life >= i128::from(life))
                && life_loss::cost_payment_allowed(self, c.life_cost_kind, i128::from(life))
                && self.visit_life_payment(self.actor, i128::from(life), &[], &mut |next| {
                    accept(next, later, remaining)
                })
            {
                return true;
            }
            if c.additional_life {
                return false;
            }
            let Some(kind) = spec.kind.alternative_object_payment() else {
                return false;
            };
            spec.kind = kind;
        }
        if let EffectChoiceKind::BlightCost(amount) = spec.kind.payment_kind() {
            // Match the declaration once. A payment names exactly one object,
            // while an unfinished proposal can still choose its subject.
            let selected = match c.selected.as_slice() {
                [] if !c.exact => None,
                [object] => Some(*object),
                _ => return false,
            };
            return self.resources.iter().enumerate().any(|(slot, resource)| {
                let object = self.reference(resource.id);
                selected.is_none_or(|selected| selected == object)
                    && self.cost_object(spec, object, c.source)
                    && self.visit_blight_cost_projection(slot, amount, &mut |next| {
                        accept(next, later, remaining)
                    })
            });
        }
        let collecting_evidence = evidence::threshold(spec).is_some();
        let mut amount = 1usize;
        let mut destination = Zone::Graveyard;
        let mut weight_minimum = None;
        let mut counters = None;
        let mut any_graveyard = false;
        match spec.kind.payment_kind() {
            EffectChoiceKind::SacrificeRange { minimum } => {
                amount = c.selected.len().max(usize::from(minimum));
            }
            EffectChoiceKind::ExileGraveyardRange { minimum } => {
                destination = Zone::Exile;
                amount = c.selected.len().max(usize::from(minimum));
            }
            EffectChoiceKind::ExilePermanentsForTargetManaValue { minimum } => {
                let Some(minimum) = minimum else {
                    return false;
                };
                destination = Zone::Exile;
                weight_minimum = Some((u128::from(minimum), CostWeight::LiveManaValue));
            }
            EffectChoiceKind::Forage | EffectChoiceKind::ForageOrBlack => match c.forage {
                Some(ForageRoute::Black) => return accept(self, later, remaining),
                Some(ForageRoute::Food) => spec = forage::food_cost(),
                Some(ForageRoute::ExileThree) => {
                    amount = 3;
                    destination = Zone::Exile;
                    spec.kind = EffectChoiceKind::ExileGraveyard;
                    any_graveyard = true;
                }
                None => return false,
            },
            EffectChoiceKind::CollectEvidence(n) => {
                weight_minimum = Some((u128::from(n), CostWeight::PrintedManaValue));
                destination = Zone::Exile;
                spec.kind = EffectChoiceKind::ExileGraveyard;
                any_graveyard = true;
            }
            EffectChoiceKind::ExileGraveyardSymbols { color, minimum } => {
                weight_minimum = Some((u128::from(minimum), CostWeight::ManaSymbols(color)));
                destination = Zone::Exile;
            }
            EffectChoiceKind::RemoveCreatureCounters(_)
            | EffectChoiceKind::RemoveCreatureCounter(_)
            | EffectChoiceKind::RemoveOnePermanentCounter { .. }
            | EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            | EffectChoiceKind::RemovePermanentCounters { .. }
            | EffectChoiceKind::RemoveOtherPermanentCounters { .. } => {
                counters = spec.kind.counter_requirement(Some(c.source));
            }
            EffectChoiceKind::BeholdMany(n) | EffectChoiceKind::SacrificeDifferentNames(n) => {
                amount = usize::from(n)
            }
            EffectChoiceKind::SacrificePermanents(n) | EffectChoiceKind::TapPermanents(n) => {
                amount = n as usize;
            }
            EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::BeholdAndExile
            | EffectChoiceKind::ExileControlled
            | EffectChoiceKind::ExileFromHand
            | EffectChoiceKind::ExileControlledOrGraveyard => destination = Zone::Exile,
            EffectChoiceKind::ExileCraftNonlands(n) => {
                destination = Zone::Exile;
                amount = usize::from(n);
            }
            EffectChoiceKind::ExileCraftMaterials(materials) => {
                destination = Zone::Exile;
                amount = materials.minimum();
            }
            EffectChoiceKind::ExileHandCardsOfColor { count, .. } => {
                destination = Zone::Exile;
                amount = count as usize;
            }
            EffectChoiceKind::ExileGraveyardCards(n) => {
                destination = Zone::Exile;
                amount = n as usize;
            }
            EffectChoiceKind::ExileSourceAndOtherPermanents { count: n, .. } => {
                destination = Zone::Exile;
                amount = usize::from(n);
            }
            kind @ (EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))) => {
                amount = kind.discard_group_size().or_rollback("discard group size")
            }
            EffectChoiceKind::ReturnUnblockedAttacker | EffectChoiceKind::ReturnToHand => {
                destination = Zone::Hand
            }
            EffectChoiceKind::ReturnSnowLands(count)
            | EffectChoiceKind::ReturnBasicLands(count)
            | EffectChoiceKind::ReturnLands(count) => {
                destination = Zone::Hand;
                amount = count as usize;
            }
            EffectChoiceKind::Behold
            | EffectChoiceKind::ChooseControlledOrWarpedCreature
            | EffectChoiceKind::ChooseControlledOrRevealCreature
            | EffectChoiceKind::RevealCreatureCard
            | EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeAttachedEquipment
            | EffectChoiceKind::SacrificeAttachedPermanent
            | EffectChoiceKind::SacrificeOrDiscard { .. }
            | EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary => {}
            _ => return false,
        }
        if let Some(requirement) = counters {
            return self.complete_counter_cost(accept, c, later, remaining, requirement);
        }
        if any_graveyard {
            spec.filter = SacrificeFilter::ANY;
        }
        // A printed cost can already own a specific permanent while a
        // different clause (e.g. forage) still needs its own witness.
        let mut spent = legality_work::table(false, self.resource_by_id.len());
        if collecting_evidence {
            for r in &c.paid_evidence {
                spent[r.card as usize] = true;
            }
        }
        if matches!(c.forage, Some(ForageRoute::Food | ForageRoute::ExileThree)) {
            for r in &later.selected {
                spent[r.card as usize] = true;
            }
        }
        let sacrifice_query = spec
            .in_zone(Zone::Battlefield)
            .kind
            .sacrifices_permanent_as_cost()
            .then(|| characteristic_query::CharacteristicQuery::in_world(self));
        let mut candidates = self
            .resources
            .iter()
            .filter_map(|v| {
                let r = self.reference(v.id);
                (self.cost_object_with_query(spec, r, c.source, sacrifice_query.as_ref())
                    && (!any_graveyard
                        || r != c.source && !self.graveyard_exile_prohibited(r.card))
                    && !spent[r.card as usize]
                    && !(c.source_tap_reserved
                        && r == c.source
                        && matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))))
                .then_some(r)
            })
            .collect::<Vec<_>>();
        if !c.exact && matches!(spec.kind, EffectChoiceKind::ExileGraveyardCards(_)) {
            // Preserve printed graveyard type requirements whenever enough
            // other cards are available. Check this one prefix in the new world.
            let protected = self
                .static_sources()
                .iter()
                .filter(|&&id| {
                    self.object(id).zone == Zone::Battlefield
                        && self.object(id).controller == c.actor
                })
                .flat_map(|&id| self.definition(id).static_ability_groups())
                .flat_map(|g| g.fragments)
                .fold(0u16, |kinds, f| match f {
                    StaticAbilityFragment::SourceGraveyardAllTypes { kind, .. } => kinds | kind,
                    _ => kinds,
                });
            if protected != 0 {
                linear::order(&mut candidates, |r| {
                    u128::from(self.object(r.card).card.kind_mask() & protected != 0)
                });
            }
        }
        // A later evidence cost can use a discard. Keep a large card for
        // that cost when paying a smaller evidence threshold first.
        if !c.exact
            && remaining
                .iter()
                .any(|&i| matches!(c.clauses[i].clause, CastCostClause::OriginEvidence(_)))
        {
            let mana_value =
                |r: &ObjectRef| u128::from(self.object(r.card).card.fixed_mana_value());
            if let Some((threshold, CostWeight::PrintedManaValue)) = weight_minimum {
                linear::order(&mut candidates, |r| {
                    let value = mana_value(r);
                    if value > threshold {
                        value
                    } else {
                        threshold - value
                    }
                });
            } else if destination == Zone::Graveyard {
                linear::order(&mut candidates, |r| u128::MAX - mana_value(r));
            }
        }
        // Keep unblocked attackers available for sneak, as well as
        // counter bearers and convoke contributors for later clauses.
        if !c.exact
            && amount == 1
            && !candidates.is_empty()
            && matches!(spec.kind.payment_kind(), EffectChoiceKind::Sacrifice)
        {
            let counters = remaining
                .iter()
                .any(|&i| matches!(c.clauses[i].clause, CastCostClause::OriginCounters(_)));
            let convoke = match (self.purpose, c.mana) {
                (mana_lots::Purpose::Spell(spell), Some(cost))
                    if remaining
                        .iter()
                        .any(|&i| c.clauses[i].clause == CastCostClause::Mana)
                        && convoke::spell_potential(self, &spell) =>
                {
                    let required = cost
                        .colored
                        .iter()
                        .take(5)
                        .enumerate()
                        .fold(0u8, |mask, (color, &n)| mask | (u8::from(n != 0) << color));
                    Some((spell, required))
                }
                _ => None,
            };
            let sneak = remaining
                .iter()
                .any(|&i| matches!(c.clauses[i].clause, CastCostClause::SneakReturn(_)));
            if counters || convoke.is_some() || sneak {
                let (best, _) = candidates
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, r)| {
                        let held = if counters {
                            self.counter_amounts(r.card).total()
                        } else {
                            0
                        };
                        let roles = convoke.map(|(spell, required)| {
                            let card = self.definition(r.card);
                            (
                                convoke::provides_convoke(card, &spell),
                                card.colors() & required != 0,
                            )
                        });
                        (sneak && self.unblocked[r.card as usize], held, roles)
                    })
                    .or_rollback("complete additional");
                candidates.swap(0, best);
            }
        }
        let mut eligible = legality_work::table(None, self.resource_by_id.len());
        for &r in &candidates {
            eligible[r.card as usize] = Some(r);
        }
        for &r in &c.selected {
            if eligible[r.card as usize].take() != Some(r) {
                return false;
            }
        }
        if let Some((minimum, weight)) = weight_minimum {
            let available = if c.exact { &c.selected } else { &candidates };
            let enough = available
                .iter()
                .map(|r| cost_weight(self, *r, weight))
                .sum::<u128>()
                >= minimum;
            if !enough || spec.kind.uses_target_mana_value() && available.is_empty() {
                return false;
            }
            // When nothing follows, the entire witness set is itself one valid
            // group. Individual subset orders cannot improve a monotone bound.
            if spec.kind.uses_target_mana_value() && remaining.is_empty() {
                return true;
            }
        }
        // A count of distinct unrestricted payers rejects a short hand
        // immediately, including while pricing a scalar X.
        let counted_group = spec.kind.discard_group_size().is_some()
            || matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::TapPermanents(_)
                    | EffectChoiceKind::SacrificePermanents(_)
                    | EffectChoiceKind::ExileGraveyardCards(_)
            );
        if counted_group && candidates.len() < amount {
            return false;
        }
        if matches!(spec.kind, EffectChoiceKind::DiscardTwoIncludingSubtype(_)) {
            // A complete choice is constrained to its own cards. Otherwise
            // the unset slot can still use any eligible subtype witness.
            let possible: &[ObjectRef] = if c.exact || c.selected.len() >= amount {
                &c.selected
            } else {
                &candidates
            };
            if !additional_costs::discard_group_matches(self, spec.kind, possible) {
                return false;
            }
        }
        // An already funded, independent mana clause leaves only an exact
        // group count, even when the selected discard has many cards.
        let only_paid_mana = spec.kind.discard_group_size().is_some()
            && matches!(remaining, [i] if c.clauses[*i].clause == CastCostClause::Mana)
            && !c.delve_selected
            && (self.lots.is_empty()
                && !self.purpose.treasure_only()
                && c.mana
                    .is_some_and(|cost| payable(self.mana, cost.colored, u64::from(cost.generic)))
                || matches!(spec.kind, EffectChoiceKind::DiscardXCards(Some(_)))
                    && !self.has_contributions()
                    && self.mana_clause_payable(c));
        if (remaining.is_empty() || only_paid_mana) && counted_group {
            return c.selected.len() <= amount && (!c.exact || c.selected.len() == amount);
        }
        if remaining.is_empty() && collecting_evidence {
            // The eligible mana values already met the threshold above. No other
            // clause can require a particular subset of those objects.
            return true;
        }
        let mut selected = c.selected.clone();
        self.complete_object_choices(
            accept,
            c,
            later,
            remaining,
            spec,
            destination,
            amount,
            weight_minimum,
            &candidates,
            &mut selected,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn complete_object_choices(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        c: &CostContext,
        later: &CostContext,
        remaining: &[usize],
        spec: AdditionalCost,
        destination: Zone,
        amount: usize,
        weight_minimum: Option<(u128, CostWeight)>,
        candidates: &[ObjectRef],
        selected: &mut Vec<ObjectRef>,
    ) -> bool {
        let craft_materials = spec.kind.craft_materials();
        if !additional_costs::named_exile_group_matches(self, spec.kind, selected)
            || craft_materials.is_some_and(|m| !craft::material_group_matches(self, m, selected))
        {
            return false;
        }
        let mut used = legality_work::table(false, self.resource_by_id.len());
        let distinct = matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::SacrificeDifferentNames(_)
        );
        if distinct && (amount > MAX_DEPARTURES || selected.len() > amount) {
            return false;
        }
        let mut names = Vec::new();
        let parts = |r: ObjectRef| {
            self.name(r.card)
                .split(" // ")
                .filter(|n| !n.is_empty())
                .map(crate::card_names::comparison_key)
        };
        for &r in selected.iter() {
            if std::mem::replace(&mut used[r.card as usize], true) {
                return false;
            }
            if distinct {
                if parts(r).any(|name| legality_work::rows(&names).contains(&name)) {
                    return false;
                }
                names.extend(parts(r));
            }
        }
        let mut value = weight_minimum.map_or(0, |(_, weight)| {
            selected
                .iter()
                .map(|&r| cost_weight(self, r, weight))
                .sum::<u128>()
        });
        let enough = |count: usize, value: u128| {
            weight_minimum.map_or_else(
                || craft_materials.map_or(count == amount, |m| m.accepts(count)),
                |(minimum, _)| {
                    value >= minimum && (!spec.kind.uses_target_mana_value() || count > 0)
                },
            )
        };
        if !c.exact {
            for &r in candidates {
                if enough(selected.len(), value) {
                    break;
                }
                if used[r.card as usize]
                    || distinct && parts(r).any(|name| legality_work::rows(&names).contains(&name))
                {
                    continue;
                }
                selected.push(r);
                if !additional_costs::named_exile_group_matches(self, spec.kind, selected)
                    || !additional_costs::discard_group_matches(self, spec.kind, selected)
                    || craft_materials.is_some_and(|m| {
                        matches!(m, crate::cards::CraftMaterials::DistinctSubtypes(_))
                            && !craft::material_group_matches(self, m, selected)
                    })
                {
                    selected.pop();
                    continue;
                }
                if distinct {
                    names.extend(parts(r));
                }
                if let Some((_, weight)) = weight_minimum {
                    value += cost_weight(self, r, weight);
                }
            }
        }
        if enough(selected.len(), value) {
            if remaining.is_empty() {
                return true;
            }
            #[cfg(feature = "test-support")]
            if matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::ExileGraveyardCards(_)
            ) {
                TEST_GRAVEYARD_GROUP_PROJECTIONS.with(|n| n.set(n.get() + 1));
            } else if craft_materials.is_some() {
                TEST_CRAFT_GROUP_PROJECTIONS.set(TEST_CRAFT_GROUP_PROJECTIONS.get() + 1);
            }
            let success = if matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::Behold
                    | EffectChoiceKind::BeholdMany(_)
                    | EffectChoiceKind::ChooseControlledOrWarpedCreature
                    | EffectChoiceKind::ChooseControlledOrRevealCreature
                    | EffectChoiceKind::RevealCreatureCard
            ) {
                accept(self, later, remaining)
            } else if matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_)) {
                let mut next = self.clone();
                for r in selected.iter() {
                    let i = next.resource_by_id[r.card as usize];
                    next.resources[i].object.tapped = true;
                }
                accept(&next, later, remaining)
            } else if matches!(
                spec.kind,
                EffectChoiceKind::ExileSourceAndNamed { .. }
                    | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                    | EffectChoiceKind::ExileSourceAndNamedArtifacts(_)
            ) {
                let mut batch = selected.clone();
                batch.push(c.source);
                self.cost_departures(&batch, destination, &mut |w| accept(w, later, remaining))
            } else if c.additional.and_then(evidence::threshold).is_some() {
                let mut later = later.clone();
                later.paid_evidence.extend_from_slice(selected);
                self.cost_departures(selected, destination, &mut |w| accept(w, &later, remaining))
            } else {
                self.cost_departures(selected, destination, &mut |w| accept(w, later, remaining))
            };
            if success {
                return true;
            }
        }
        false
    }
    fn complete_counter_cost(
        &self,
        accept: &mut dyn FnMut(&Self, &CostContext, &[usize]) -> bool,
        c: &CostContext,
        later: &CostContext,
        remaining: &[usize],
        requirement: CounterCostRequirement,
    ) -> bool {
        let Some(needed) = (requirement.amount as usize).checked_sub(c.counters.len()) else {
            return false;
        };
        if !c.source_counter_reservation.is_empty()
            && !self
                .counter_amounts(c.source.card)
                .contains(&c.source_counter_reservation)
        {
            return false;
        }
        let Some(mut paid) = self.selected_counter_counts(requirement, &c.counters) else {
            return false;
        };
        if paid.is_empty() {
            paid = legality_work::table(Counters::default(), self.resource_by_id.len());
        }
        let mut covered = 0u128;
        let mut left = needed as u64;
        let mut deferred = Vec::new();
        let preserve_power = remaining
            .iter()
            .any(|&i| matches!(c.clauses[i].clause, CastCostClause::Casualty(_)));
        let reserve_creatures = remaining
            .iter()
            .any(|&i| matches!(c.clauses[i].clause, CastCostClause::OriginCounters(_)));
        let named = live_counters::Index::new(&self.named_counters, paid.len());
        let kinds = requirement.kind.as_slice();
        let kinds = if kinds.is_empty() {
            &CounterKind::ALL[..]
        } else {
            kinds
        };
        for resource in &self.resources {
            let object = self.reference(resource.id);
            if !additional_costs::counter_cost_bearer(self, self.actor, object, requirement) {
                continue;
            }
            let id = resource.id as usize;
            let counts = named.amounts(object, resource.object.counters);
            if !counts.has_any() && paid[id].is_empty() {
                continue;
            }
            let defer = reserve_creatures && self.kinds(resource) & 1 != 0;
            for &kind in kinds {
                let prefix = paid[id].get(kind);
                covered += u128::from(prefix);
                let reserved = if object == c.source {
                    c.source_counter_reservation.get(kind)
                } else {
                    0
                };
                let available = counts.get(kind).saturating_sub(reserved);
                let Some(extra) = available.checked_sub(prefix) else {
                    return false;
                };
                if extra != 0 && left != 0 {
                    if defer || preserve_power && kind == CounterKind::PlusOne {
                        deferred.push((id, kind, extra));
                    } else {
                        let take = left.min(extra);
                        left -= take;
                        paid[id].add(kind, take);
                    }
                }
            }
        }
        // Preserve creature counters for a pending creature-only cost where possible.
        for (id, kind, extra) in deferred {
            if left == 0 {
                break;
            }
            let take = left.min(extra);
            left -= take;
            paid[id].add(kind, take);
        }
        if covered != c.counters.len() as u128 || left != 0 {
            return false;
        }
        if remaining.is_empty() {
            return true;
        }
        if let [i] = remaining
            && later.clauses[*i].clause == CastCostClause::Mana
            && let Some(cost) = later.mana
        {
            // Unrestricted, correctly colored mana can always pay the locked cost.
            // A subsequent cost with alternative contributors/conditions can otherwise
            // distinguish different distributions among these exact permanents.
            if !later.delve_selected
                && !self.purpose.treasure_only()
                && self.lots.is_empty()
                && payable(self.mana, cost.colored, u64::from(cost.generic))
            {
                return true;
            }
            let total_needed = u128::from(cost.generic)
                + cost.colored.iter().map(|&n| u128::from(n)).sum::<u128>();
            if self.mana.iter().sum::<u128>() < total_needed
                && self.activation_tap_payment.is_none()
                && !self.convoke
                && !matches!(self.purpose, mana_lots::Purpose::Spell(spell)
                    if convoke::cost_potential(self, &spell) || delve::potential(self, spell.card))
            {
                return false;
            }
        }
        let mut next = self.clone();
        next.project_counter_payments(&paid);
        accept(&next, later, remaining)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Complete mana abilities before testing the orders of the remaining costs.
    pub(in crate::engine) fn preview_ordered_activation_cost(
        &self,
        goal: FundingGoal,
        spec: AdditionalCost,
        craft: bool,
    ) -> bool {
        let Some((source, ability, _, definition, ..)) = goal.source.as_ref() else {
            return false;
        };
        let purpose = self.funding_purpose(&goal);
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(purpose);
        let mana_closed = world.cast_costs.as_ref().is_some_and(|c| c.mana_closed);
        let additional = (!matches!(spec.kind, EffectChoiceKind::MillCards(_))).then_some(spec);
        world.install_cost_context(Some(Box::new(CostContext {
            delve_selected: false,
            tap_payment_used: 0,
            mana_closed,
            actor: goal.actor,
            life_cost_kind: goal.activation_life_cost_kind(),
            source: *source,
            words: self.announced_cost_words(*source),
            source_tap_reserved: goal.reserves_source_tap(*source),
            activation_sacrifice_x: false,
            source_counter_reservation: Counters::default(),
            clauses: std::iter::once(CastCostClause::Mana)
                .chain(craft.then_some(CastCostClause::CraftSource))
                .chain(CastCostClause::activation_discard(spec.kind))
                .chain(CastCostClause::activation_mill(
                    definition.activation(*ability).cost,
                ))
                .chain(additional.map(|_| CastCostClause::Additional))
                .map(|clause| CastCostRow {
                    clause,
                    paid: false,
                })
                .collect(),
            active: None,
            casualty: Default::default(),
            conspire: Default::default(),
            additional,
            additional_life: false,
            forage: None,
            origin_forage: None,
            paid_evidence: Default::default(),
            escape_exiles: Default::default(),
            selected: Default::default(),
            exact: false,
            counters: Default::default(),
            mana: Some(ManaCost {
                colored: goal.required,
                generic: goal.generic,
            }),
            teammates: Default::default(),
            teamwork_exact: false,
        })));
        if spec.kind.additional_life_payment().is_some() && goal.nonmana_activation() {
            return world.nonmana_obligations_payable(&goal) && world.cost_completion();
        }
        world.reachable(&goal)
    }
    pub(in crate::engine) fn teamwork_proposal_fundable(&self, a: &Announcement) -> bool {
        if self.announcement_requires_target_payment(a) {
            return a
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(a, cost));
        }
        a.cost_options().any(|cost| {
            let mut choice = a.clone();
            choice.cost = Some(cost);
            let goal = self.funding_goal(&choice);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                convoke::item_potential(self, &choice.item),
            );
            world.set_purpose(self.purpose_for_item(&choice.item));
            world.set_cost_context(Some(&choice));
            world.reachable(&goal)
        })
    }
    pub(in crate::engine) fn teamwork_prefix_fundable(
        &self,
        selected: &[ObjectRef],
        exact: bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        world.set_teamwork_prefix(selected, exact);
        world.cost_completion()
    }
    pub(in crate::engine) fn blight_subject_fundable(&self, object: ObjectRef) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        let Some(costs) = world.cast_costs.as_mut() else {
            return false;
        };
        let Some(active) = costs.active else {
            return false;
        };
        let row = &mut costs.clauses[usize::from(active)];
        let CastCostClause::Blight { amount, .. } = row.clause else {
            return false;
        };
        row.clause = CastCostClause::Blight {
            amount,
            selected: Some(object),
        };
        world.cost_completion()
    }
    pub(in crate::engine) fn cast_cost_world(&self, a: &Announcement) -> FundingState<'_> {
        let goal = FundingGoal {
            actor: a.item.controller,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let mut world = FundingState::from_game_with_convoke(
            self,
            &goal,
            convoke::item_potential(self, &a.item),
        );
        world.set_purpose(self.purpose_for_item(&a.item));
        world.set_tap_payment(a.tap_payment());
        world.set_cost_context(Some(a));
        world
    }
    pub(in crate::engine) fn visit_cast_cost_clauses(
        &self,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(costs) = a.cast_costs.as_ref() else {
            return false;
        };
        let world = self.cast_cost_world(a);
        let independent = world
            .cast_costs
            .as_ref()
            .and_then(|c| world.independent_life_completion(c));
        if independent == Some(false) {
            return false;
        }
        for (index, row) in legality_work::rows(&costs.clauses).iter().enumerate() {
            if row.paid {
                continue;
            }
            if independent.is_none() {
                let mut choice = world.clone();
                let Some(context) = choice.cast_costs.as_mut() else {
                    return false;
                };
                context.active = Some(index as u16);
                if !choice.cost_completion() {
                    continue;
                }
            }
            if emit(Action::ChooseCastCost {
                clause: index as u16,
            }) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn visit_escape_exiles(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        let Some(costs) = world.cast_costs.as_ref() else {
            return false;
        };
        let independent = world.independent_escape_completion(costs, &costs.unpaid());
        if independent == Some(false) || self.graveyard_exiles_prohibited() {
            return false;
        }
        let mut paid = linear::IdSet::default();
        for &r in &costs.escape_exiles {
            paid.insert(linear::identity(Some(r)));
        }
        for (id, card) in self.state.objects.iter().enumerate() {
            if card.zone != Zone::Graveyard || card.owner != a.item.controller || !card.is_card() {
                continue;
            }
            let object = self.object_ref(id as CardId);
            let Some(costs) = world.cast_costs.as_mut() else {
                return false;
            };
            if object == costs.source
                || paid.contains(linear::identity(Some(object)))
                || proposed.is_some_and(
                    |a| !matches!(a,Action::ChooseAdditionalCost{object:o} if *o==object),
                )
            {
                continue;
            }
            let completes = independent.unwrap_or_else(|| {
                world
                    .cast_costs
                    .as_mut()
                    .or_rollback("declared costs")
                    .escape_exiles
                    .push(object);
                let completes = world.cost_completion();
                world
                    .cast_costs
                    .as_mut()
                    .or_rollback("declared costs")
                    .escape_exiles
                    .pop();
                completes
            });
            if completes && emit(Action::ChooseAdditionalCost { object }) {
                return true;
            }
        }
        false
    }

    pub(in crate::engine) fn visit_compound_cost_choices(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let costs = a.cast_costs.as_ref()?;
        let active = usize::from(costs.active?);
        let clause = costs.clauses[active].clause;
        let printed = a.printed_additional_cost()?;
        let mill = match (a.item.kind, printed.kind) {
            (StackKind::Spell, EffectChoiceKind::SacrificeAndDiscardCard) => false,
            (StackKind::ActivatedAbility { .. }, EffectChoiceKind::MillAndDiscard(_)) => true,
            _ => return None,
        };
        let (spec, zone) = match clause {
            CastCostClause::Additional if mill => (printed, Zone::Hand),
            CastCostClause::Additional => (printed, Zone::Battlefield),
            CastCostClause::PrintedDiscard { .. } if !mill => {
                (clause.origin_object_payment()?.0, Zone::Hand)
            }
            _ => return None,
        };
        let source = a.item.source?.object;
        let query = self.characteristic_query();
        let eligible = |object: ObjectRef| {
            self.state
                .objects
                .get(object.card as usize)
                .is_some_and(|live| {
                    live.zone == zone
                        && self.additional_candidate_in_world(
                            &query,
                            spec,
                            a.item.controller,
                            (source, a.item.words()),
                            object,
                            additional_costs::CandidatePurpose::Announcement,
                        )
                })
        };
        let exact = match proposed {
            Some(Action::ChooseAdditionalCost { object }) if eligible(*object) => Some(*object),
            Some(_) => return Some(false),
            None => None,
        };
        let mut world = self.cast_cost_world(a);
        let context = world.cast_costs.as_ref()?;
        // With the mana window closed and any unpaid mana already floated,
        // the hand and battlefield payments occupy disjoint zones. A mill
        // activation can only sacrifice its own source, if still unpaid.
        // Exclude life replacements that could consume the same library.
        // The stable-world check below rules out changes to cost permissions
        // and linked returns. One completion then witnesses every discard.
        let independent = exact.is_none()
            && context.mana_closed
            && if mill {
                printed.filter == SacrificeFilter::ANY && !world.life_replacement_possible
            } else {
                printed.filter == SacrificeFilter::CREATURE
            }
            && legality_work::rows(&context.clauses).iter().all(|row| {
                row.paid
                    || match row.clause {
                        CastCostClause::Mana => {
                            !context.delve_selected
                                && !world.purpose.treasure_only()
                                && context.mana.is_some_and(|cost| {
                                    payable(
                                        mana_lots::ordinary(world.mana, &world.lots),
                                        cost.colored,
                                        u64::from(cost.generic),
                                    )
                                })
                        }
                        CastCostClause::Additional => true,
                        CastCostClause::PrintedDiscard { .. } => !mill,
                        CastCostClause::Life(_)
                        | CastCostClause::Mill(_)
                        | CastCostClause::SacrificeSource => mill,
                        _ => false,
                    }
            })
            && world.cost_witnesses_stable(context, false);
        if independent && !world.cost_completion() {
            return Some(false);
        }
        let mut complete = |object| {
            if independent {
                return true;
            }
            let context = world.cast_costs.as_mut().or_rollback("compound cost");
            if clause == CastCostClause::Additional {
                context.selected.clear();
                context.selected.push(object);
                context.exact = true;
            } else {
                context.clauses[active].clause = clause.with_origin_object(object);
            }
            world.cost_completion()
        };
        if let Some(object) = exact {
            return Some(complete(object) && emit(Action::ChooseAdditionalCost { object }));
        }
        let mut projections = 0;
        Some(self.state.objects.rows().enumerate().any(|(id, _)| {
            let object = self.object_ref(id as CardId);
            if !eligible(object) {
                return false;
            }
            if !independent {
                if projections == additional_costs::MAX_COST_GROUP_PROJECTIONS {
                    legality_work::remaining_actions_manual();
                }
                projections += 1;
            }
            complete(object) && emit(Action::ChooseAdditionalCost { object })
        }))
    }

    pub(in crate::engine) fn visit_origin_object_cost(
        &self,
        clause: CastCostClause,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut choice = self.cast_cost_world(a);
        let (payment, _) = match clause.origin_object_payment() {
            Some(value) => value,
            None => return false,
        };
        let source = match a.item.source {
            Some(value) => value,
            None => return false,
        }
        .object;
        for id in 0..self.state.objects.len() {
            let object = self.object_ref(id as CardId);
            if proposed
                .is_some_and(|a| !matches!(a, Action::ChooseAdditionalCost{object:r} if *r==object))
            {
                continue;
            }
            if !self.additional_candidate(payment, a.item.controller, source, object) {
                continue;
            }
            let Some(costs) = choice.cast_costs.as_mut() else {
                return false;
            };
            let active = usize::from(match costs.active {
                Some(value) => value,
                None => return false,
            });
            costs.clauses[active].clause = clause.with_origin_object(object);
            if choice.cost_completion() && emit(Action::ChooseAdditionalCost { object }) {
                return true;
            }
        }
        false
    }

    pub(in crate::engine) fn visit_sneak_return_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut choice = self.cast_cost_world(a);
        for attack in &self.state.attackers {
            let object = self.object_ref(attack.card);
            if proposed
                .is_some_and(|a| !matches!(a, Action::PaySneakReturn{object:r} if *r==object))
            {
                continue;
            }
            let Some(costs) = choice.cast_costs.as_mut() else {
                return false;
            };
            let active = usize::from(match costs.active {
                Some(value) => value,
                None => return false,
            });
            costs.clauses[active].clause = CastCostClause::SneakReturn(Some(object));
            if choice.cost_completion() && emit(Action::PaySneakReturn { object }) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn visit_web_slinging_return_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(announcement) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut choice = self.cast_cost_world(announcement);
        for (id, permanent) in self.state.objects.iter().enumerate() {
            if permanent.zone != Zone::Battlefield || !permanent.tapped {
                continue;
            }
            let object = self.object_ref(id as CardId);
            if proposed
                .is_some_and(|a| !matches!(a, Action::PayWebSlingingReturn{object:r} if *r==object))
            {
                continue;
            }
            let Some(costs) = choice.cast_costs.as_mut() else {
                return false;
            };
            let active = usize::from(match costs.active {
                Some(value) => value,
                None => return false,
            });
            costs.clauses[active].clause = CastCostClause::WebSlingingReturn(Some(object));
            if choice.cost_completion() && emit(Action::PayWebSlingingReturn { object }) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn visit_beam_me_up_return_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(announcement) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut choice = self.cast_cost_world(announcement);
        for (id, permanent) in self.state.objects.iter().enumerate() {
            if permanent.zone != Zone::Battlefield {
                continue;
            }
            let object = self.object_ref(id as CardId);
            if proposed
                .is_some_and(|a| !matches!(a, Action::PayBeamMeUpReturn{object:r} if *r==object))
            {
                continue;
            }
            let Some(costs) = choice.cast_costs.as_ref() else {
                return false;
            };
            let active = usize::from(match costs.active {
                Some(value) => value,
                None => return false,
            });
            let provider = match costs.clauses[active].clause {
                CastCostClause::BeamMeUpReturn(_, provider) => provider,
                _ => unreachable!("pending Beam Me Up return cost"),
            };
            if Some(object) == provider || choice.beam_return_prohibited(object) {
                continue;
            }
            let Some(costs) = choice.cast_costs.as_mut() else {
                return false;
            };
            costs.clauses[active].clause = CastCostClause::BeamMeUpReturn(Some(object), provider);
            if choice.cost_completion() && emit(Action::PayBeamMeUpReturn { object }) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn visit_conspire_payments(
        &self,
        proposed: Option<&Action>,
        skip: &std::cell::Cell<usize>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Pending::ConspirePayment { instance, .. } = self.state.pending else {
            return false;
        };
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let world = self.cast_cost_world(a);
        let colors = CharacteristicWorld::colors(
            &world,
            match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .id,
        );
        let mut candidates: Vec<_> = (0..world.resources.len())
            .filter(|&index| world.conspire_candidate(a.item.controller, colors, index))
            .map(|index| world.reference(world.resources[index].id))
            .collect();
        // If the only other cost is ordinary floating mana, tapping a
        // particular pair cannot affect the price. Prove it once, then each
        // sorted suffix is exactly a row of legal choices.
        let Some(ctx) = world.cast_costs.as_ref() else {
            return false;
        };
        let independent = ctx.clauses.iter().all(|row| {
            row.paid
                || row.clause == CastCostClause::Conspire(instance)
                || (row.clause == CastCostClause::Mana
                    && world.lots.is_empty()
                    && !world.has_contributions())
        });
        if independent && !world.cost_completion() {
            return false;
        }
        let mut check = |objects: [ObjectRef; 2]| {
            if !independent {
                // Interacting costs need an exact check. Reserve a full copy
                // before constructing it, including when no choice is emitted.
                legality_work::charge(
                    world
                        .resources
                        .len()
                        .saturating_add(world.lots.len())
                        .saturating_add(1),
                );
                let mut choice = world.clone();
                choice
                    .cast_costs
                    .as_mut()
                    .or_rollback("declared costs")
                    .conspire[usize::from(instance)]
                .objects = Some(objects);
                if !choice.cost_completion() {
                    return false;
                }
            }
            emit(Action::PayConspire { objects })
        };
        if let Some(action) = proposed {
            let Action::PayConspire { objects } = action else {
                return false;
            };
            return objects[0].card < objects[1].card
                && objects
                    .iter()
                    .all(|candidate| candidates.contains(candidate))
                && check(*objects);
        }
        linear::order(&mut candidates, |object| u128::from(object.card));
        for (at, &first) in candidates.iter().enumerate() {
            let row = &candidates[at + 1..];
            if independent && skip.get() >= row.len() {
                skip.set(skip.get() - row.len());
                continue;
            }
            if row.iter().any(|&second| check([first, second])) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn visit_casualty_payments(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let instance = match self.state.pending {
            Pending::CasualtyPayment { instance, .. } => instance,
            _ => return false,
        };
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        let idx = usize::from(instance);
        let mut check = |object: ObjectRef| {
            let Some(&slot) = world.resource_by_id.get(object.card as usize) else {
                return false;
            };
            let Some(resource) = world.resources.get(slot) else {
                return false;
            };
            let costs = world.cast_costs.as_ref().or_rollback("declared costs");
            if resource.object.generation != object.generation
                || !world.casualty_eligible(costs.actor, &costs.casualty[idx], resource)
            {
                return false;
            }
            world
                .cast_costs
                .as_mut()
                .or_rollback("declared costs")
                .casualty[idx]
                .sacrifice = Some(object);
            world.cost_completion() && emit(Action::PayCasualty { object })
        };
        if let Some(action) = proposed {
            return matches!(action,Action::PayCasualty{object} if check(*object));
        }
        for id in 0..self.state.objects.len() {
            if check(self.object_ref(id as CardId)) {
                return true;
            }
        }
        false
    }
    pub(in crate::engine) fn cast_cost_object_fundable(&self, object: ObjectRef) -> bool {
        let Some(a) = self
            .state
            .announcing
            .as_ref()
            .filter(|a| a.cast_costs.as_ref().is_some_and(|c| c.mana_closed))
        else {
            return true;
        };
        let mut world = self.cast_cost_world(a);
        let Some(c) = world.cast_costs.as_mut() else {
            return false;
        };
        c.selected = vec![object].into();
        c.exact = true;
        world.cost_completion()
    }
    pub(in crate::engine) fn cast_cost_group_fundable(
        &self,
        selected: &[ObjectRef],
        exact: bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        let Some(c) = world.cast_costs.as_mut() else {
            return false;
        };
        if let Some(origin) = &mut c.origin_forage {
            origin.selected = selected.into();
        } else {
            c.selected = selected.into();
            c.exact = exact;
        }
        world.cost_completion()
    }
    pub(in crate::engine) fn cast_cost_counters_fundable(
        &self,
        selected: &[(ObjectRef, CounterKind)],
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let mut world = self.cast_cost_world(a);
        match world.cast_costs.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .counters = selected.into();
        world.cost_completion()
    }
    pub(in crate::engine) fn conspire_intent_fundable(&self, pay: bool) -> bool {
        let mut a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .clone();
        let row = match match a.conspire.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .iter_mut()
        .find(|r| !r.declared)
        {
            Some(value) => value,
            None => return false,
        };
        row.pay = pay;
        row.declared = true;
        a.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        if a.cast_costs.is_none() {
            a.cast_costs = Some(Box::default());
            a.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        }
        if a.item.cast.is_some_and(|c| c.method.is_harmonize()) {
            return self.any_harmonizer_fundable(&a);
        }
        a.cost
            .into_iter()
            .chain(a.cost_options().filter(|_| a.cost.is_none()))
            .any(|cost| {
                let mut choice = a.clone();
                choice.cost = Some(cost);
                let goal = self.funding_goal(&choice);
                let mut world = FundingState::from_game_with_convoke(
                    self,
                    &goal,
                    convoke::item_potential(self, &choice.item),
                );
                world.set_purpose(self.purpose_for_item(&choice.item));
                world.set_cost_context(Some(&choice));
                world.reachable(&goal)
            })
    }
    pub(in crate::engine) fn casualty_intent_fundable(&self, pay: bool) -> bool {
        let mut a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .clone();
        let row = match match a.casualty.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .iter_mut()
        .find(|r| !r.declared)
        {
            Some(value) => value,
            None => return false,
        };
        row.pay = pay;
        row.declared = true;
        self.casualty_declaration_fundable(a)
    }

    pub(in crate::engine) fn casualty_x_fundable(&self, value: u32) -> bool {
        let mut a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .clone();
        a.choose_casualty_x(value);
        self.casualty_declaration_fundable(a)
    }

    fn casualty_declaration_fundable(&self, mut a: Announcement) -> bool {
        a.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        if a.cast_costs.is_none() {
            a.cast_costs = Some(Box::default());
            a.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        }
        if a.item.cast.is_some_and(|c| c.method.is_harmonize()) {
            return self.any_harmonizer_fundable(&a);
        }
        a.cost_options().any(|cost| {
            let mut choice = a.clone();
            choice.cost = Some(cost);
            let goal = self.funding_goal(&choice);
            let mut world = FundingState::from_game_with_convoke(
                self,
                &goal,
                convoke::item_potential(self, &choice.item),
            );
            world.set_purpose(self.purpose_for_item(&choice.item));
            world.set_cost_context(Some(&choice));
            world.reachable(&goal)
        })
    }
    /// Preview declarations that are still optional; fixed declarations stay fixed.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn preview_optional_cast_costs(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        source: ObjectRef,
        additional: Option<AdditionalCost>,
        route: Option<ForageRoute>,
        selected: &[ObjectRef],
        exact: bool,
        counters: &[(ObjectRef, CounterKind)],
        extra: &[CastCostClause],
    ) -> Option<bool> {
        let mana_lots::Purpose::Spell(spell) = purpose else {
            return None;
        };
        let printed_discard =
            additional.and_then(|cost| CastCostClause::compound_spell_discard(cost.kind));
        let current = self.state.announcing.as_ref().filter(|a| {
            a.item.kind == StackKind::Spell
                && a.item.controller == goal.actor
                && a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card
                    == spell.card
                && (printed_discard.is_none()
                    || a.item
                        .source
                        .is_some_and(|identity| identity.object == source))
        });
        let additional = additional.and_then(|spec| {
            if matches!(spec.kind, EffectChoiceKind::OptionalBeholdType(_)) {
                current.and_then(Announcement::additional_cost)
            } else {
                Some(spec)
            }
        });
        let ordered_material_mana = printed_discard.is_some()
            || additional.is_some_and(|s| {
                matches!(
                    s.kind.payment_kind(),
                    EffectChoiceKind::BeholdMany(_)
                        | EffectChoiceKind::BeholdAndExile
                        | EffectChoiceKind::ChooseControlledOrWarpedCreature
                        | EffectChoiceKind::ChooseControlledOrRevealCreature
                        | EffectChoiceKind::RevealCreatureCard
                        | EffectChoiceKind::ProcessExiled
                )
            });
        let ordered_additional = ordered_material_mana
            || delve::potential(self, spell.card)
            || additional.is_some_and(|a| {
                a.kind.additional_life_payment().is_some()
                    || matches!(a.kind.payment_kind(), EffectChoiceKind::BlightCost(_))
            })
            || additional.is_some()
                && (convoke::spell_potential(self, &spell)
                    || improvise::potential(self, spell.card)
                    || delve::potential(self, spell.card));
        if !ordered_additional
            && extra.is_empty()
            && current.is_none_or(|a| {
                a.casualty.is_none() && a.conspire.is_none() && a.cast_costs.is_none()
            })
            && !self.has_casualty(goal.actor, spell.card)
        {
            return None;
        }
        let grants = current
            .and_then(|a| a.casualty.as_deref())
            .cloned()
            .unwrap_or_else(|| self.casualty_grants(goal.actor, spell.card, source).into());
        if !ordered_additional
            && grants.is_empty()
            && extra.is_empty()
            && current.is_none_or(|a| a.cast_costs.is_none())
        {
            return None;
        }
        // An undeclared optional cost can be declined. Explicit choices
        // remain binding. Never enumerate subsets of casualty grants.
        let mut grants = grants;
        for row in &mut grants {
            if !row.declared {
                row.declared = true;
                row.pay = false;
            }
        }
        let casualty = &grants;
        let routes = if additional.is_some_and(forage::is_forage_cost) && route.is_none() {
            let mut v = vec![Some(ForageRoute::ExileThree), Some(ForageRoute::Food)];
            if additional.is_some_and(|s| s.kind == EffectChoiceKind::ForageOrBlack) {
                v.push(Some(ForageRoute::Black));
            }
            v
        } else {
            vec![route]
        };
        Some({
            routes.iter().any(|&chosen_route| {
                let mut attempt = goal.clone();
                if chosen_route == Some(ForageRoute::Black) && route.is_none() {
                    attempt.required[2] = attempt.required[2]
                        .checked_add(1)
                        .capacity("forage mana exhausted");
                }
                let mut clauses = casualty
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.pay && !r.paid)
                    .map(|(i, _)| CastCostRow {
                        clause: CastCostClause::Casualty(i as u16),
                        paid: false,
                    })
                    .collect::<Vec<_>>();
                if let Some(rows) = current.and_then(|a| a.conspire.as_deref()) {
                    clauses.extend(
                        rows.iter()
                            .enumerate()
                            .filter(|(_, r)| r.pay && !r.paid)
                            .map(|(i, _)| CastCostRow {
                                clause: CastCostClause::Conspire(i as u16),
                                paid: false,
                            }),
                    );
                    if rows.iter().any(|r| r.pay) {
                        clauses.push(CastCostRow {
                            clause: CastCostClause::Mana,
                            paid: false,
                        });
                    }
                }
                if let Some(a) = current
                    && a.item.cast.is_some_and(|c| c.teamwork == Some(true))
                {
                    clauses.push(CastCostRow {
                        clause: CastCostClause::Teamwork(
                            spell.card.teamwork().or_rollback("teamwork").minimum,
                        ),
                        paid: false,
                    });
                }
                if let Some(clause) = printed_discard {
                    clauses.push(CastCostRow {
                        clause,
                        paid: false,
                    });
                }
                if additional.is_some() {
                    clauses.push(CastCostRow {
                        clause: CastCostClause::Additional,
                        paid: false,
                    });
                }
                if ordered_material_mana
                    || convoke::spell_potential(self, &spell)
                    || improvise::potential(self, spell.card)
                    || delve::potential(self, spell.card)
                {
                    clauses.push(CastCostRow {
                        clause: CastCostClause::Mana,
                        paid: false,
                    });
                }
                for &clause in extra {
                    if !legality_work::rows(&clauses)
                        .iter()
                        .any(|r| r.clause == clause)
                    {
                        clauses.push(CastCostRow {
                            clause,
                            paid: false,
                        });
                    }
                }
                let context = CostContext {
                    delve_selected: false,
                    tap_payment_used: 0,
                    mana_closed: current
                        .and_then(|a| a.cast_costs.as_ref())
                        .is_some_and(|c| c.mana_closed),
                    teammates: current
                        .and_then(|a| a.cast_costs.as_ref())
                        .map_or_else(Default::default, |c| c.teammates.as_slice().into()),
                    teamwork_exact: false,
                    actor: goal.actor,
                    life_cost_kind: life_loss::CostKind::SpellOrNonmanaActivation,
                    mana: (extra.contains(&CastCostClause::Mana)
                        || ordered_material_mana
                        || current.is_some_and(|a| {
                            a.conspire
                                .as_deref()
                                .is_some_and(|rows| rows.iter().any(|r| r.pay))
                        })
                        || convoke::spell_potential(self, &spell)
                        || improvise::potential(self, spell.card)
                        || delve::potential(self, spell.card))
                    .then_some(ManaCost {
                        colored: attempt.required,
                        generic: attempt.generic,
                    }),
                    source,
                    words: self.announced_cost_words(source),
                    source_tap_reserved: false,
                    activation_sacrifice_x: false,
                    source_counter_reservation: Counters::default(),
                    clauses: clauses.into(),
                    active: None,
                    casualty: casualty.clone(),
                    conspire: current
                        .and_then(|a| a.conspire.as_deref())
                        .cloned()
                        .unwrap_or_default(),
                    additional,
                    additional_life: current.is_some_and(|a| a.additional_life),
                    forage: chosen_route,
                    origin_forage: None,
                    paid_evidence: Default::default(),
                    escape_exiles: Default::default(),
                    selected: selected.into(),
                    exact,
                    counters: counters.into(),
                };
                let mut world = FundingState::from_game_with_convoke(
                    self,
                    &attempt,
                    convoke::spell_potential(self, &spell),
                );
                world.set_purpose(purpose);
                world.install_cost_context(Some(Box::new(context)));
                world.reachable(&attempt)
            })
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn cost_weight(world: &FundingState<'_>, object: ObjectRef, kind: CostWeight) -> u128 {
    u128::from(match kind {
        CostWeight::PrintedManaValue => world.object(object.card).card.fixed_mana_value(),
        CostWeight::LiveManaValue => CharacteristicWorld::mana_value(world, object.card),
        CostWeight::ManaSymbols(color) => {
            world.object(object.card).card.mana_symbols_of_color(color)
        }
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(in crate::engine) fn can_fund_symbol_cost_group(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        spec: AdditionalCost,
        source: ObjectRef,
        selected: &[ObjectRef],
    ) -> bool {
        let mut world = FundingState::from_game(self, &goal);
        world.set_purpose(purpose);
        let mana_closed = world.cast_costs.as_ref().is_some_and(|c| c.mana_closed);
        world.install_cost_context(Some(Box::new(CostContext {
            delve_selected: false,
            tap_payment_used: 0,
            mana_closed,
            actor: goal.actor,
            life_cost_kind: goal.life_cost_kind(purpose),
            source,
            words: self.announced_cost_words(source),
            source_tap_reserved: goal.reserves_source_tap(source),
            activation_sacrifice_x: false,
            source_counter_reservation: Counters::default(),
            clauses: vec![
                CastCostRow {
                    clause: CastCostClause::Additional,
                    paid: false,
                },
                CastCostRow {
                    clause: CastCostClause::Mana,
                    paid: false,
                },
            ]
            .into(),
            active: None,
            casualty: Default::default(),
            conspire: Default::default(),
            additional: Some(spec),
            additional_life: false,
            forage: None,
            origin_forage: None,
            paid_evidence: Default::default(),
            escape_exiles: Default::default(),
            selected: selected.into(),
            exact: false,
            counters: Default::default(),
            mana: Some(ManaCost {
                colored: goal.required,
                generic: goal.generic,
            }),
            teammates: Default::default(),
            teamwork_exact: false,
        })));
        world.reachable(&goal)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    /// Enumerate the exact pre-SBA counter worlds produced by paying a blight cost.
    fn visit_blight_cost_projection(
        &self,
        slot: usize,
        amount: u32,
        emit: &mut dyn FnMut(&Self) -> bool,
    ) -> bool {
        // Both callers already have the projected row. Looking it up by
        // scanning the same table per land made an impossible blight quadratic.
        #[cfg(feature = "test-support")]
        TEST_BLIGHT_SUBJECT_ROWS.set(TEST_BLIGHT_SUBJECT_ROWS.get() + 1);
        let row = &self.resources[slot];
        let subject = self.reference(row.id);
        if row.object.zone != Zone::Battlefield
            || row.object.generation != subject.generation
            || row.object.controller != self.actor
            || CharacteristicWorld::kinds(self, subject.card) & 1 == 0
        {
            return false;
        }
        if amount == 0 {
            return emit(self);
        }
        if replacements::counter_kind_prohibited(self, subject, CounterKind::MinusOne) {
            return false;
        }
        let placement = replacements::CounterPlacement {
            placed_by: self.actor,
            object: subject,
            card: row.object.card,
            owner: row.object.owner,
            controller: row.object.controller,
            protector: CharacteristicWorld::battle_protector(self, subject),
            subtypes: self.subtypes(subject.card),
            kind: CharacteristicWorld::kinds(self, subject.card),
            power: characteristic_query::CharacteristicQuery::in_world(self)
                .stats(subject.card)
                .power,
            amount: Counters::of(CounterKind::MinusOne, u64::from(amount)),
            effect: false,
            entry_index: None,
            phyrexian_life: 0,
            private: false,
        };
        replacements::counter_outcomes(
            self,
            &placement,
            &mut Vec::new(),
            &|placement| placement.clone(),
            &mut |placed| {
                let mut next = self.clone();
                let mut counters =
                    CharacteristicWorld::counter_amounts(&next, subject.card).to_owned();
                for kind in CounterKind::ALL {
                    counters.add(kind, placed.get(kind));
                }
                let resource = &mut next.resources[slot];
                resource.object.counters = counters.hot();
                live_counters::set(&mut next.named_counters, subject, counters.into_named());
                emit(&next)
            },
        )
    }
}
