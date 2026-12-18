//! Reductions and the total cost locked before mana abilities/payment.
use super::*;
use crate::cards::{CastFilter, SpellReductionAmount, StaticAbilityFragment};
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) struct SpellCostTraits {
    subtypes: GrantedSubtypes,
    kicked: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellCostTraits {
    pub(super) fn from_purpose(source: &mana_lots::Source) -> Self {
        Self {
            subtypes: source.subtypes,
            kicked: source.kicked,
        }
    }
    pub(super) fn from_item(item: &SpellView) -> Self {
        Self {
            subtypes: item.source.expect("spell source").facts.granted_subtypes,
            kicked: item.cast.is_some_and(|cast| cast.kicker_count() > 0),
        }
    }
}

/// Keep stacked reductions wide, including the amount that can spill into generic.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(crate) struct SpellCostReduction {
    generic: u64,
    colored: [u64; 6],
    matching: [u64; 5],
}

impl SpellCostReduction {
    fn apply(self, base: [u32; 6], raw_generic: u64) -> Option<ManaCost> {
        let mut generic_reduction = self.generic;
        let mut colored = base;
        // This order gives the least payable total (CR 601.2f).
        for (cost, reduction) in colored.iter_mut().zip(self.matching) {
            *cost -= u64::from(*cost).min(reduction) as u32;
        }
        if self.colored != [0; 6] {
            for (cost, reduction) in colored.iter_mut().zip(self.colored) {
                let used = u64::from(*cost).min(reduction);
                generic_reduction = generic_reduction.saturating_add(reduction - used);
                *cost -= used as u32;
            }
        }
        Some(ManaCost {
            colored,
            generic: u32::try_from(raw_generic.saturating_sub(generic_reduction)).ok()?,
        })
    }

    pub(crate) fn apply_to_printed(self, cost: ManaCost) -> ManaCost {
        self.apply(cost.colored, u64::from(cost.generic))
            .expect("a reduced printed cost fits its original representation")
    }
}

/// Retain printed effect boundaries only while locking a concrete spell total.
/// Ordinary funding queries use the aggregate minimum without this allocation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct ReductionOrder {
    groups: Vec<(Option<(CardId, usize)>, [u64; 6], bool)>,
    pub(super) alternatives: Vec<ManaCost>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ReductionOrder {
    fn add(&mut self, key: Option<(CardId, usize)>, amounts: [u64; 6], matching_only: bool) {
        if amounts == [0; 6] {
            return;
        }
        if let Some((_, total, _)) = self
            .groups
            .iter_mut()
            .find(|(id, _, only)| *id == key && *only == matching_only)
        {
            for (slot, amount) in total.iter_mut().zip(amounts) {
                *slot = slot.saturating_add(amount);
            }
        } else {
            self.groups.push((key, amounts, matching_only));
        }
    }

    fn finish(&mut self, reduction: SpellCostReduction, base: Mana, raw: u64) {
        let Some(minimum) = reduction.apply(base, raw) else {
            return;
        };
        let mut disputed = base;
        let mut fixed_used = 0u64;
        for (index, cost) in disputed.iter_mut().enumerate() {
            if reduction.matching.get(index).copied().unwrap_or(0) == 0
                || reduction.colored[index] == 0
            {
                fixed_used += u64::from(*cost).min(reduction.colored[index]);
                *cost = 0;
            }
        }
        if disputed == [0; 6] || raw <= reduction.generic {
            return;
        }
        // Every ordinary reduction either pays a colored symbol or spills to generic.
        // Only applications which remove a disputed colored symbol can change the result.
        let mut effects = std::collections::BTreeMap::new();
        for &(_, mut amounts, only) in &self.groups {
            for (amount, cost) in amounts.iter_mut().zip(disputed) {
                if cost == 0 {
                    *amount = 0;
                }
            }
            if amounts != [0; 6] {
                *effects.entry((amounts, only)).or_insert(0usize) += 1;
            }
        }
        let (effects, remaining): (Vec<_>, Vec<_>) = effects.into_iter().unzip();
        let ordinary: u128 = reduction.colored.into_iter().map(u128::from).sum();
        let raw = u128::from(raw - reduction.generic);
        let mut work = vec![(disputed, remaining, fixed_used)];
        let mut visited = std::collections::HashSet::new();
        let mut totals = std::collections::BTreeSet::new();
        while let Some((cost, remaining, used)) = work.pop() {
            if !visited.insert((cost, remaining.clone(), used)) {
                continue;
            }
            let mut applied = false;
            for (index, &(amounts, only)) in effects.iter().enumerate() {
                if remaining[index] == 0 {
                    continue;
                }
                let mut next = cost;
                let mut removed = 0;
                for (slot, amount) in next.iter_mut().zip(amounts) {
                    let taken = amount.min(u64::from(*slot));
                    *slot -= taken as u32;
                    removed += taken;
                }
                if removed != 0 {
                    applied = true;
                    let mut counts = remaining.clone();
                    counts[index] -= 1;
                    work.push((next, counts, if only { used } else { used + removed }));
                }
            }
            if !applied {
                let generic = raw.saturating_sub(ordinary - u128::from(used));
                if let Ok(generic) = u32::try_from(generic) {
                    totals.insert(generic);
                }
            }
        }
        if totals.len() > 1 {
            self.alternatives = totals
                .into_iter()
                .map(|generic| ManaCost { generic, ..minimum })
                .collect();
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn spell_reduction_orders(
        &self,
        a: &Announcement,
        base: ManaCost,
        extra: u64,
    ) -> Vec<ManaCost> {
        let source = a.item.source.expect("spell cost source");
        let matching = |definition: Card, self_only: bool| {
            definition.cost_reductions().iter().any(|rule| {
                rule.source_only == self_only
                    && matches!(rule.amount, SpellReductionAmount::MatchingColors(_))
            })
        };
        if !matching(source.card, true)
            && !self.state.static_sources.iter().any(|&id| {
                let object = &self.state.objects[id as usize];
                object.controller == a.item.controller && matching(object.card, false)
            })
        {
            return Vec::new();
        }
        let mut order = ReductionOrder::default();
        match self.target_proposal_with_order(a, base, a.plan, None, true, extra, Some(&mut order))
        {
            Some(_) => order.alternatives,
            None => Vec::new(),
        }
    }

    pub(super) fn spell_generic_tax(&self, actor: Player, card: CardId, definition: Card) -> u64 {
        self.spell_generic_tax_at_value(actor, card, definition, definition.fixed_mana_value())
    }

    /// Compute the pre-reduction generic increase on the proposed spell.
    fn spell_generic_tax_at_value(
        &self,
        actor: Player,
        card: CardId,
        definition: Card,
        mana_value: u64,
    ) -> u64 {
        use crate::cards::StaticAbilityFragment::{
            ChosenCardTypeSpellTax, EnchantedPlayerNamedSpellTax, NoncreatureSpellTax,
            OpponentGraveyardOrExileSpellTax, OpponentNamedSpellTax, OpponentNoncreatureSpellTax,
            OpponentNoncreatureSpellTaxAtManaValue, OpponentSpellTaxDuringOwnTurn,
        };

        let object = self.object_ref(card);
        let kinds = self.spell_face_kinds_for(actor, object, definition);
        let graveyard_or_exile = matches!(self.spell_origin(card), Zone::Graveyard | Zone::Exile);
        let mut total = self.turn_spell_generic_cost_increase(actor);
        if kinds & 1 == 0
            && let Some(roles) = &self.state.roles
        {
            total = total.saturating_add(
                roles.opposing_noncreature_tax_until_next_turn[actor.other().index()],
            );
        }
        if self.state.active != actor {
            total = total.saturating_add(u64::from(definition.off_turn_spell_surcharge()));
        }
        let spell_name = || {
            self.copy_recipe(object)
                .and_then(|recipe| recipe.overrides?.name)
                .unwrap_or_else(|| definition.name())
        };
        // On the caster's turn a creature from neither taxed zone needs a
        // matching entry choice to have any additional provider-based tax.
        if self.state.active == actor
            && !graveyard_or_exile
            && kinds & 1 != 0
            && !self.state.entry_values.as_ref().is_some_and(|rows| {
                rows.iter().any(|row| match row.value {
                    EntryChoiceValue::CardType(kind) => kind.spell_mask() & kinds != 0,
                    EntryChoiceValue::CardName(chosen) => chosen.matches(spell_name()),
                    _ => false,
                })
            })
        {
            return total;
        }
        let mut query = None;
        for &id in &self.state.static_sources {
            if !self.on_battlefield(id) {
                continue;
            }
            let object = &self.state.objects[id as usize];
            let source = self.object_ref(id);
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                let amount = group
                    .fragments
                    .iter()
                    .filter_map(|fragment| match *fragment {
                        NoncreatureSpellTax(amount) if kinds & 1 == 0 => Some(amount),
                        OpponentSpellTaxDuringOwnTurn(amount)
                            if object.controller == self.state.active && object.controller != actor =>
                        {
                            Some(amount)
                        }
                        OpponentNoncreatureSpellTax(amount)
                            if kinds & 1 == 0 && object.controller != actor =>
                        {
                            Some(amount)
                        }
                        OpponentNoncreatureSpellTaxAtManaValue { minimum, generic }
                            if kinds & 1 == 0 && object.controller != actor && mana_value >= minimum => Some(generic),
                        OpponentGraveyardOrExileSpellTax(amount)
                            if graveyard_or_exile && object.controller != actor =>
                        {
                            Some(amount)
                        }
                        OpponentNamedSpellTax(amount) | EnchantedPlayerNamedSpellTax(amount)
                            if (if matches!(fragment, EnchantedPlayerNamedSpellTax(_)) { object.attached_to_player == Some(actor) } else { object.controller != actor })
                                && matches!(
                                    CharacteristicWorld::entry_value(self, source),
                                    Some(EntryChoiceValue::CardName(chosen)) if chosen.matches(spell_name())
                                ) =>
                        {
                            Some(amount)
                        }
                        ChosenCardTypeSpellTax(amount)
                            if matches!(
                                CharacteristicWorld::entry_value(self, source),
                                Some(EntryChoiceValue::CardType(kind)) if kind.spell_mask() & kinds != 0
                            ) =>
                        {
                            Some(amount)
                        }
                        _ => None,
                    })
                    .map(u64::from)
                    .fold(0, u64::saturating_add);
                if amount != 0
                    && query
                        .get_or_insert_with(|| self.characteristic_query())
                        .continuous_group_available(source, index, group)
                {
                    total = total.saturating_add(amount);
                }
            }
        }
        total
    }
    /// Keep increases and all reductions wide until the final payable total.
    #[allow(clippy::too_many_arguments)] // Keep the distinct cost components explicit.
    pub(super) fn spell_total_with_reductions(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        definition: Card,
        mana_value: u64,
        extra_generic: u64,
        discount: ManaCost,
        extra_reduction: u64,
    ) -> Option<ManaCost> {
        self.spell_total_with_reductions_and_types(
            actor,
            id,
            base,
            definition,
            mana_value,
            extra_generic,
            discount,
            extra_reduction,
            self.spell_cost_traits(id),
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spell_total_with_reductions_and_types(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        definition: Card,
        mana_value: u64,
        extra_generic: u64,
        discount: ManaCost,
        extra_reduction: u64,
        traits: SpellCostTraits,
        mut order: Option<&mut ReductionOrder>,
    ) -> Option<ManaCost> {
        let raw = u64::from(base.generic)
            .checked_add(extra_generic)?
            .checked_add(self.spell_generic_tax_at_value(actor, id, definition, mana_value))?;
        let mut reduction = self.spell_reduction_with_traits(
            actor,
            id,
            mana_value,
            definition,
            traits,
            order.as_deref_mut(),
        );
        reduction.generic = reduction
            .generic
            .saturating_add(u64::from(discount.generic))
            .saturating_add(extra_reduction);
        for (total, amount) in reduction.colored.iter_mut().zip(discount.colored) {
            *total = total.saturating_add(u64::from(amount));
        }
        if let Some(order) = order {
            order.add(None, discount.colored.map(u64::from), false);
            order.finish(reduction, base.colored, raw);
        }
        reduction.apply(base.colored, raw)
    }
    pub(super) fn spell_total_for_definition(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        definition: Card,
    ) -> Option<ManaCost> {
        self.spell_total_for_traits(actor, id, base, definition, self.spell_cost_traits(id))
    }
    pub(super) fn spell_total_for_traits(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
        definition: Card,
        traits: SpellCostTraits,
    ) -> Option<ManaCost> {
        self.spell_total_with_reductions_and_types(
            actor,
            id,
            base,
            definition,
            definition.fixed_mana_value(),
            0,
            ManaCost {
                colored: [0; 6],
                generic: 0,
            },
            0,
            traits,
            None,
        )
    }
    pub(super) fn spell_cost_option_available(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
    ) -> bool {
        self.spell_cost_option_available_for_definition(
            actor,
            card,
            cost,
            self.effective_spell_card(card),
        )
    }
    pub(super) fn spell_cost_option_available_for_definition(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        definition: Card,
    ) -> bool {
        let (colored, generic) = definition.cost();
        cost == ManaCost { colored, generic }
            || definition.cost_alternative_guard().is_none_or(|guard| {
                self.step_guard(
                    guard,
                    actor,
                    self.object_ref(card),
                    self.state.objects[card as usize].tapped,
                )
            })
    }
    pub(super) fn announcement_optional_reduction(a: &Announcement) -> u64 {
        let evidence = a.item.cast.is_some_and(|c| c.evidence == Some(true));
        let bargain = a.item.cast.is_some_and(|c| c.bargain == Some(true));
        u64::from(if evidence {
            a.item
                .source
                .expect("cost announcement has object source")
                .card
                .evidence_reduction()
        } else {
            0
        }) + u64::from(if bargain {
            a.item
                .source
                .expect("cost announcement has object source")
                .card
                .bargain_reduction()
        } else {
            0
        }) + a.cost_discount_count().map_or(0, |count| {
            let unit = a
                .item
                .source
                .expect("spell source")
                .card
                .additional_cost()
                .and_then(|spec| spec.kind.generic_reduction_per_card())
                .expect("declared discount cost");
            u64::from(count) * u64::from(unit)
        })
    }
    pub(super) fn announcement_base_cost(a: &Announcement) -> ManaCost {
        let mut base = a.cost.unwrap_or_else(|| {
            if let Some(cost) = a.source_mana_alternative() {
                return cost;
            }
            if let Some(cost) = a.waterbend_alternative() {
                return cost;
            }
            if a.item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::GrantedHarmonize)
            {
                return a
                    .fixed_alternative_cost()
                    .expect("printed harmonize mana cost");
            }
            if a.item.cast.is_some_and(|cast| cast.method.is_mayhem()) {
                return a.mayhem_cost_options().next().expect("Mayhem cost");
            }
            if a.item
                .cast
                .is_some_and(|cast| matches!(cast.method, CastMethod::GrantedEscape(_)))
            {
                // An unrelated alternative may be stored alongside the printed cost.
                // Only printed equivalents survive a grant, and a single equivalent
                // needs no explicit mana-choice action.
                return a
                    .cast_base_cost_for_index(0)
                    .expect("printed escape mana cost");
            }
            if a.item.cast.is_some_and(|c| {
                matches!(
                    c.method,
                    CastMethod::Miracle
                        | CastMethod::ResolutionAlternative
                        | CastMethod::Madness
                        | CastMethod::WebSlinging
                        | CastMethod::BeamMeUp
                        | CastMethod::BeamMeUpGranted(_)
                )
            }) {
                return a
                    .origin_alternative_cost
                    .expect("selected alternative cost");
            }
            if a.item.cast.is_some_and(|c| c.method == CastMethod::Sneak) {
                return a.sneak_cost_options().next().expect("Sneak cost");
            }
            if a.item
                .cast
                .is_some_and(|c| c.method == CastMethod::Harmonize)
            {
                return a
                    .item
                    .source
                    .expect("cost announcement has object source")
                    .card
                    .harmonize_cost()
                    .expect("Harmonize cost");
            }
            if a.item
                .cast
                .is_some_and(|c| c.method == CastMethod::Disguise)
            {
                return ManaCost {
                    colored: [0; 6],
                    generic: 3,
                };
            }
            if a.item.cast.is_some_and(|c| c.method == CastMethod::Warp) {
                return a.warp_spec().mana;
            }
            if a.item.cast.is_some_and(|cast| {
                matches!(
                    cast.method,
                    CastMethod::Airbend
                        | CastMethod::Blitz
                        | CastMethod::Cleave
                        | CastMethod::Escape
                        | CastMethod::Mutate
                        | CastMethod::Foretell
                        | CastMethod::Disturb
                        | CastMethod::GrantedFixedFlashback(_)
                )
            }) {
                return a
                    .fixed_alternative_cost()
                    .expect("selected alternative cost");
            }
            if a.item.cast.is_some_and(|c| {
                matches!(
                    c.method,
                    CastMethod::ExileLife
                        | CastMethod::LibraryLife
                        | CastMethod::Plot
                        | CastMethod::Free
                        | CastMethod::GrantedZeroFlashback
                )
            }) {
                return ManaCost::ZERO;
            }
            if a.item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Flashback)
            {
                return a
                    .item
                    .source
                    .expect("cost announcement has object source")
                    .card
                    .flashback_cost()
                    .unwrap();
            }
            assert!(
                !a.item
                    .source
                    .expect("cost announcement has object source")
                    .card
                    .has_hybrid_cost(),
                "hybrid cost not chosen"
            );
            let (colored, generic) = a
                .item
                .source
                .expect("cost announcement has object source")
                .card
                .cost();
            ManaCost { colored, generic }
        });
        // A selected hybrid equivalent already includes the declared surcharge.
        if a.cost.is_none() {
            base = Self::with_flash_surcharge(
                base,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                a.item.cast.is_some_and(|c| c.flash_surcharge),
            );
        }
        if a.cost.is_none() {
            base = Self::with_tiered_mana(base, &a.item).expect("validated selected Tiered cost");
            base.generic = base
                .generic
                .checked_add(a.behold_decline_generic())
                .and_then(|generic| generic.checked_add(a.exile_play_surcharge()))
                .and_then(|generic| generic.checked_add(a.fixed_waterbend_addition()))
                .capacity("spell generic cost exhausted");
        }
        if a.forage
            .as_ref()
            .is_some_and(|f| f.route == Some(ForageRoute::Black))
        {
            base.colored[2] = base.colored[2]
                .checked_add(1)
                .capacity("forage alternative mana cost exhausted");
        }
        let base = Self::with_kicker_cost(
            Self::with_offspring_cost(
                base,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .card,
                a.item.cast.is_some_and(|c| c.offspring == Some(true)),
            ),
            a.item
                .source
                .expect("cost announcement has object source")
                .card,
            a.item.cast.as_ref(),
        );
        a.apply_defiler_reductions(base)
    }
    pub(super) fn with_flash_surcharge(mut base: ManaCost, card: Card, pay: bool) -> ManaCost {
        if pay {
            let extra = card.flash_surcharge().expect("flash surcharge recipe");
            base.generic = base
                .generic
                .checked_add(extra.generic)
                .capacity("flash surcharge mana cost exhausted");
            for (amount, extra) in base.colored.iter_mut().zip(extra.colored) {
                *amount = amount
                    .checked_add(extra)
                    .capacity("flash surcharge mana cost exhausted");
            }
        }
        base
    }
    pub(super) fn flash_surcharge_cast_fundable(
        &self,
        actor: Player,
        card: CardId,
        flashback: bool,
    ) -> bool {
        let definition = self.state.objects[card as usize].card;
        if definition.explicit_additional_mana().is_some()
            || definition.waterbend_additional().is_some()
            || self.cast_requires_target_payment(actor, definition)
            || (self.state.objects[card as usize].zone == Zone::Library
                && definition.x_symbols() > 0)
        {
            let method = if flashback {
                CastMethod::Flashback
            } else {
                CastMethod::Normal
            };
            return self.permitted_cast_available(
                actor,
                card,
                method,
                CastFace::Normal,
                false,
                true,
            );
        }
        let source = self.object_ref(card);
        let available = match definition.effect() {
            Effect::Modal(modes) => modes.iter().enumerate().any(|(index, mode)| {
                self.spell_mode_eligible(actor, source, definition, index)
                    && self.cast_targets_available(mode.targets, actor, source)
            }),
            Effect::Spell(plan, _) | Effect::Aura(plan) => {
                self.cast_targets_available(plan, actor, self.object_ref(card))
            }
            _ => true,
        };
        if !available {
            return false;
        }
        let costs = if flashback {
            definition.flashback_cost_options()
        } else {
            definition.cost_options()
        };
        let impending_cost = (!flashback)
            .then(|| definition.impending_spec().map(|spec| spec.cost))
            .flatten();
        costs.chain(impending_cost).any(|cost| {
            let cost = Self::with_flash_surcharge(cost, definition, true);
            if definition.has_target_cost_modifier() {
                self.initial_target_cost_fundable(actor, card, cost)
            } else if definition.collect_evidence_cost().is_some() {
                self.evidence_cast_fundable(actor, card, cost, false)
                    || self.evidence_cast_fundable(actor, card, cost, true)
            } else if definition.has_bargain() {
                self.initial_bargain_fundable(actor, card, cost)
            } else {
                self.spell_can_fund(actor, card, cost)
            }
        })
    }
    pub(super) fn with_kicker_cost(
        mut base: ManaCost,
        card: Card,
        cast: Option<&CastInfo>,
    ) -> ManaCost {
        let Some(cast) = cast.filter(|cast| cast.kicker == Some(true)) else {
            return base;
        };
        let costs = card.independent_kicker_costs();
        let selected = cast.kicker_slots.unwrap_or(1);
        let ordinary = card.kicker_cost();
        let choices: &[ManaCost] = costs.as_ref().map_or(ordinary.as_slice(), |costs| costs);
        for (idx, extra) in choices.iter().enumerate() {
            if selected & (1 << idx) == 0 {
                continue;
            }
            base.generic = base
                .generic
                .checked_add(extra.generic)
                .capacity("kicker mana cost exhausted");
            for (amount, extra) in base.colored.iter_mut().zip(extra.colored) {
                *amount = amount
                    .checked_add(extra)
                    .capacity("kicker mana cost exhausted");
            }
        }
        base
    }

    pub(super) fn choose_kicker_costs(&mut self, slots: u8, independent: bool) {
        let a = self.state.announcing.as_mut().unwrap();
        a.item
            .cast
            .as_mut()
            .unwrap()
            .choose_kicker(slots, independent);
        if a.item.source.unwrap().card.kicked_targets().is_some() {
            let plan = self.target_spec(&self.state.announcing.as_ref().unwrap().item);
            self.state.announcing.as_mut().unwrap().plan = plan;
        }
        self.continue_announcement_choices(false);
    }

    pub(super) fn kicker_choice_fundable(&self, a: &Announcement, slots: u8) -> bool {
        let Some(proposal) = self.kicker_proposal(a, slots) else {
            return false;
        };
        proposal
            .cost_options()
            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }

    pub(super) fn kicker_proposal(&self, a: &Announcement, slots: u8) -> Option<Announcement> {
        let mut proposal = a.clone();
        let source = proposal
            .item
            .source
            .expect("cost announcement has object source");
        proposal
            .item
            .cast
            .as_mut()
            .unwrap()
            .choose_kicker(slots, source.card.independent_kicker_costs().is_some());
        if let Some(mode) = proposal.item.mode
            && source.card.unkicked_mode_count().is_some()
            && !self.item_mode_eligible(&proposal.item, usize::from(mode))
        {
            return None;
        }
        if source.card.kicked_targets().is_some() {
            proposal.plan = self.target_spec(&proposal.item);
            if !self.cast_definition_targets_available(
                proposal.plan,
                proposal.item.controller,
                source.object,
                source.card,
            ) {
                return None;
            }
        }
        Some(proposal)
    }
    pub(super) fn with_offspring_cost(mut base: ManaCost, card: Card, pay: bool) -> ManaCost {
        if pay {
            let extra = card.offspring_cost().expect("offspring recipe");
            base.generic = base
                .generic
                .checked_add(extra.generic)
                .capacity("offspring mana cost exhausted");
            for (amount, extra) in base.colored.iter_mut().zip(extra.colored) {
                *amount = amount
                    .checked_add(extra)
                    .capacity("offspring mana cost exhausted");
            }
        }
        base
    }
    pub(super) fn offspring_choice_fundable(&self, a: &Announcement, pay: bool) -> bool {
        if self.item_has_defiler_offer(&a.item)
            || a.source_mana_alternative().is_some()
            || a.independent_additional_mana().is_some()
            || a.has_ordered_origin_payment()
            || a.has_ordered_life_cost()
        {
            let mut proposal = a.clone();
            proposal.item.cast.as_mut().unwrap().offspring = Some(pay);
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        let card = a
            .item
            .source
            .expect("cost announcement has object source")
            .card;
        if card.has_target_cost_modifier() || self.announcement_requires_target_payment(a) {
            return self.announcement_target_fundable(a, None, None, Some(pay), None, false);
        }
        a.cost_options().any(|cost| {
            self.spell_can_fund(
                a.item.controller,
                a.item
                    .source
                    .expect("cost announcement has object source")
                    .id,
                Self::with_offspring_cost(
                    cost,
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .card,
                    pay,
                ),
            )
        })
    }
    /// Announced spells already occupy the stack; retain their actual cast origin.
    /// During nested mana abilities the enclosing announcement remains authoritative.
    pub(super) fn spell_origin(&self, id: CardId) -> Zone {
        let zone = self.state.objects[id as usize].zone;
        if zone != Zone::Stack {
            return zone;
        }
        let packet = self
            .state
            .announcing
            .iter()
            .map(|a| &a.item)
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|frames| frames.iter().map(|f| &f.announcement.item)),
            )
            .chain(self.state.stack.iter())
            .find(|s| s.kind == StackKind::Spell && s.source.is_some_and(|source| source.id == id));
        packet
            .and_then(|s| s.cast.map(|c| c.origin))
            .unwrap_or(zone)
    }
    fn spell_origin_is_nonhand(&self, actor: Player, id: CardId) -> bool {
        self.spell_origin(id) != Zone::Hand || self.state.objects[id as usize].owner != actor
    }
    pub(super) fn direct_spell_reduction(
        &self,
        actor: Player,
        id: CardId,
        has_generic: bool,
    ) -> SpellCostReduction {
        let definition = self.effective_spell_card(id);
        let has_colored_rule = |card: Card, source_only: bool| {
            card.cost_reductions().iter().any(|rule| {
                rule.source_only == source_only
                    && match rule.amount {
                        SpellReductionAmount::ColoredStat { .. }
                        | SpellReductionAmount::MatchingColors(_) => true,
                        SpellReductionAmount::Mana(mana) => mana.colored != [0; 6],
                        _ => false,
                    }
            })
        };
        if !has_generic
            && !has_colored_rule(definition, true)
            && !self.state.static_sources.iter().any(|&source| {
                let object = &self.state.objects[source as usize];
                object.controller == actor && has_colored_rule(object.card, false)
            })
        {
            return SpellCostReduction::default();
        }
        self.spell_reduction_with_traits(
            actor,
            id,
            definition.fixed_mana_value(),
            definition,
            self.spell_cost_traits(id),
            None,
        )
    }

    fn spell_cost_traits(&self, id: CardId) -> SpellCostTraits {
        if let Some(a) = self.state.announcing.as_ref()
            && a.item.kind == StackKind::Spell
            && a.item.source.is_some_and(|s| s.id == id)
        {
            return SpellCostTraits::from_item(&a.item);
        }
        let mut subtypes = GrantedSubtypes::default();
        if self.state.objects[id as usize].zone == Zone::Stack {
            subtypes.add_creature_types(self.cast_added_creature_types(self.object_ref(id)));
        }
        SpellCostTraits {
            subtypes,
            kicked: false,
        }
    }

    fn spell_reduction_with_traits(
        &self,
        actor: Player,
        id: CardId,
        mana_value: u64,
        definition: Card,
        traits: SpellCostTraits,
        order: Option<&mut ReductionOrder>,
    ) -> SpellCostReduction {
        if definition.cost_reductions().is_empty()
            && self.state.static_sources.is_empty()
            && self.affinity_grants(actor, definition) == 0
        {
            return SpellCostReduction {
                generic: self
                    .turn_spell_reduction(
                        actor,
                        definition,
                        self.spell_face_kinds(self.object_ref(id), definition),
                        traits.subtypes,
                    )
                    .saturating_add(self.paid_resolution_reduction(actor, id)),
                ..SpellCostReduction::default()
            };
        }
        if let Some(world) = self.cast_departure(self.object_ref(id), actor) {
            self.spell_reduction_in_world(&world, actor, id, mana_value, definition, traits, order)
        } else {
            self.spell_reduction_in_world(self, actor, id, mana_value, definition, traits, order)
        }
    }

    fn affinity_grants(&self, player: Player, definition: Card) -> u64 {
        if definition.is_creature() {
            return 0;
        }
        self.player_cast_grants_view(player.index())
            .map_or(0, |row| row.next_noncreature_artifact_affinity)
    }
    #[allow(clippy::too_many_arguments)]
    fn spell_reduction_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        actor: Player,
        id: CardId,
        mana_value: u64,
        definition: Card,
        traits: SpellCostTraits,
        mut order: Option<&mut ReductionOrder>,
    ) -> SpellCostReduction {
        let recipient = world.object(id);
        let kinds = characteristic_layers::add_nonland_permanent_artifact(
            world,
            actor,
            self.spell_face_kinds(world.reference(id), definition),
        );
        let subtypes = subtypes::spell_subtypes(world, actor, definition, traits.subtypes);
        let stats = |id| characteristic_query::CharacteristicQuery::in_world(world).stats(id);
        let spell_keywords = std::cell::OnceCell::new();
        let applies = |rule: &crate::cards::SpellReduction, source: CardId| {
            let object = world.object(source);
            (match rule.filter {
                CastFilter::Legendary => self.spell_face_legendary(world.reference(id), definition),
                CastFilter::SourceChosenCreatureType => {
                    matches!(world.entry_value(world.reference(source)), Some(EntryChoiceValue::CreatureType(typ)) if subtypes.has(definition, typ.name()))
                }
                CastFilter::SourceChosenCardType => world
                    .entry_value(world.reference(source))
                    .is_some_and(|choice| choice.chosen_spell_type_matches(kinds, definition)),
                CastFilter::Kicked => traits.kicked,
                CastFilter::FirstKicked => {
                    traits.kicked && self.state.players[actor.index()].turn_facts.kicked_casts == 0
                }
                CastFilter::FirstQualifiedCreature(qualifier) => {
                    self.state.players[actor.index()]
                        .turn_facts
                        .qualified_creature_cast_count(qualifier)
                        == 0
                        && qualifier.matches(
                            definition,
                            || {
                                if recipient.zone == Zone::Battlefield
                                    || recipient.card != definition
                                {
                                    definition.keywords()
                                } else {
                                    characteristic_query::CharacteristicQuery::in_world(world)
                                        .keywords(id)
                                }
                            },
                            |subtype| subtypes.has(definition, subtype),
                        )
                }
                CastFilter::CreaturePowerAtLeast(minimum) => {
                    kinds & 1 != 0 && stats(id).power >= i128::from(minimum)
                }
                CastFilter::CreatureToughnessGreaterThanPower => {
                    definition.is_creature() && {
                        let value = stats(id);
                        value.toughness > value.power
                    }
                }
                _ => rule.filter.matches_characteristics(
                    definition,
                    mana_value,
                    kinds,
                    |subtype| subtypes.has(definition, subtype),
                    |wanted| {
                        spell_keywords
                            .get_or_init(|| {
                                let query =
                                    characteristic_query::CharacteristicQuery::in_world(world);
                                if recipient.zone == Zone::Stack && recipient.card == definition {
                                    query.keywords(id)
                                } else {
                                    query.proposed_spell_keywords(actor, definition, subtypes)
                                }
                            })
                            .intersects(wanted)
                    },
                ),
            }) && match rule.turn {
                CostTurn::Any => true,
                CostTurn::Graveyard => {
                    self.spell_origin(id) == Zone::Graveyard && recipient.owner == actor
                }
                CostTurn::GraveyardOrExile => match self.spell_origin(id) {
                    Zone::Graveyard => recipient.owner == actor,
                    Zone::Exile => true,
                    _ => false,
                },
                CostTurn::NonHand => self.spell_origin_is_nonhand(actor, id),
                CostTurn::Own => self.state.active == actor,
                CostTurn::Other => self.state.active != actor,
            } && self.step_guard_in_world(
                world,
                rule.guard,
                actor,
                self.object_ref(source),
                object.tapped,
            )
        };
        let amount = |rule: &crate::cards::SpellReduction, source: CardId| match rule.amount {
            crate::cards::SpellReductionAmount::GraveyardInstantSorceryAdventure => {
                adventure::graveyard_instant_sorcery_adventure_count(
                    actor,
                    (0..self.state.objects.len()).map(|id| world.object(id as CardId)),
                ) as u64
            }
            crate::cards::SpellReductionAmount::CreaturePowerCount { minimum } => {
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, o)| {
                        o.zone == Zone::Battlefield
                            && o.controller == actor
                            && world.kinds(*id as CardId) & 1 != 0
                            && stats(*id as CardId).power >= i128::from(minimum)
                    })
                    .count() as u64
            }
            SpellReductionAmount::SharedTypesWithLinkedExile => {
                let linked = self.linked_exile_card_types(
                    world,
                    world.reference(source),
                    world.ability_origin(source),
                    None,
                );
                u64::from((kinds & linked).count_ones())
            }
            crate::cards::SpellReductionAmount::Fixed(n) => u64::from(n),
            SpellReductionAmount::MatchingColors(_) | SpellReductionAmount::Mana(_) => {
                unreachable!("vector-valued reduction")
            }
            crate::cards::SpellReductionAmount::Attackers { factor } => {
                u64::try_from(self.state.attacked_this_turn.len())
                    .unwrap_or(u64::MAX)
                    .saturating_mul(u64::from(factor))
            }
            crate::cards::SpellReductionAmount::EquippedPower => self.state.objects
                [source as usize]
                .attached_to
                .filter(|target| {
                    self.on_battlefield(target.card)
                        && self.object_ref(target.card) == *target
                        && world.kinds(target.card) & 1 != 0
                })
                .map_or(0, |target| {
                    u64::try_from(stats(target.card).power.max(0)).unwrap_or(u64::MAX)
                }),
            crate::cards::SpellReductionAmount::GreatestCreatureToughness => {
                let maximum = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == actor
                            && world.kinds(*id as CardId) & 1 != 0
                    })
                    .map(|(id, _)| stats(id as CardId).toughness)
                    .max()
                    .unwrap_or(0)
                    .max(0);
                u64::try_from(maximum).unwrap_or(u64::MAX)
            }
            SpellReductionAmount::TotalControlledCreatureToughness => {
                let total = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| {
                        let object = world.object(*id as CardId);
                        object.zone == Zone::Battlefield
                            && object.controller == actor
                            && world.kinds(*id as CardId) & 1 != 0
                    })
                    .map(|(id, _)| stats(id as CardId).toughness)
                    .fold(0i128, i128::saturating_add);
                u64::try_from(total.max(0)).unwrap_or(u64::MAX)
            }
            crate::cards::SpellReductionAmount::SourcePower => {
                u64::try_from(stats(source).power.max(0)).unwrap_or(u64::MAX)
            }
            crate::cards::SpellReductionAmount::CreaturePower { filter, greatest } => {
                let query = characteristic_query::CharacteristicQuery::in_world(world);
                let mut powers = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|&(id, _)| {
                        query.creature_matches(filter, actor, world.reference(source), id as CardId)
                    })
                    .map(|(id, _)| query.stats(id as CardId).power);
                // Sum signed values before clamping: negative-power creatures
                // reduce the total, but cannot create a negative discount.
                let value = if greatest {
                    powers.max().unwrap_or(0)
                } else {
                    powers
                        .try_fold(0i128, i128::checked_add)
                        .capacity("spell power aggregate exhausted")
                };
                u64::try_from(value.max(0)).unwrap_or(u64::MAX)
            }
            SpellReductionAmount::Stat { value, factor }
            | SpellReductionAmount::ColoredStat { value, factor, .. } => {
                // Widen before multiplying: raw X plus printed generic may exceed
                // u32 before a legal discount makes its payment representable.
                let n = self
                    .stat_value_in_world(world, value, world.reference(source), actor)
                    .max(0);
                u64::try_from(n)
                    .unwrap_or(u64::MAX)
                    .saturating_mul(u64::from(factor))
            }
        };
        // Raw scalar requirements fit u64; discounts above u64::MAX are
        // equivalent and impose no artificial reducer-count limit.
        let mut reduction = SpellCostReduction {
            generic: self
                .turn_spell_reduction(actor, definition, kinds, subtypes)
                .saturating_add(self.paid_resolution_reduction(actor, id)),
            ..SpellCostReduction::default()
        };
        let affinity_grants = self.affinity_grants(actor, definition);
        if affinity_grants != 0 {
            let artifacts = (0..self.state.objects.len())
                .map(|id| id as CardId)
                .filter(|&id| {
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.controller == actor
                        && world.kinds(id) & 16 != 0
                })
                .count() as u64;
            reduction.generic = reduction
                .generic
                .saturating_add(affinity_grants.saturating_mul(artifacts));
        }
        let mut include = |rule: &crate::cards::SpellReduction,
                           source: CardId,
                           card: Card,
                           index: usize| {
            let group = || {
                // Multiple color components printed on one line are applied together.
                let line = card.static_ability_groups().iter().position(|group| group.fragments.iter()
                    .any(|f| matches!(f, StaticAbilityFragment::CostReduction(slot, _) if usize::from(*slot) == index)));
                Some((
                    source,
                    line.unwrap_or(card.static_ability_groups().len() + index),
                ))
            };
            if let SpellReductionAmount::MatchingColors(colors) = rule.amount {
                for (sum, amount) in reduction.matching.iter_mut().zip(colors) {
                    *sum = sum.saturating_add(u64::from(amount));
                }
                if let Some(order) = order.as_deref_mut() {
                    let mut amounts = [0; 6];
                    for (slot, amount) in amounts.iter_mut().zip(colors) {
                        *slot = u64::from(amount);
                    }
                    order.add(group(), amounts, true);
                }
                return;
            }
            let (generic, colored) = match rule.amount {
                SpellReductionAmount::Mana(mana) => {
                    (u64::from(mana.generic), mana.colored.map(u64::from))
                }
                SpellReductionAmount::ColoredStat { color, .. } => {
                    let mut colored = [0; 6];
                    colored[color.index()] = amount(rule, source);
                    (0, colored)
                }
                _ => (amount(rule, source), [0; 6]),
            };
            reduction.generic = reduction.generic.saturating_add(generic);
            if colored != [0; 6] {
                for (sum, amount) in reduction.colored.iter_mut().zip(colored) {
                    *sum = sum.saturating_add(amount);
                }
                if let Some(order) = order.as_deref_mut() {
                    order.add(group(), colored, false);
                }
            }
        };
        for (index, rule) in definition.cost_reductions().iter().enumerate() {
            if rule.source_only && applies(rule, id) {
                include(rule, id, definition, index);
            }
        }
        for &source in &self.state.static_sources {
            let object = world.object(source);
            if object.controller != actor
                || !(object.zone == Zone::Battlefield
                    || object.zone == Zone::Command && object.card.is_emblem())
            {
                continue;
            }
            for (index, rule) in object.card.cost_reductions().iter().enumerate() {
                if rule.source_only || !world.fragment_available(source, |fragment| matches!(fragment,
                    crate::cards::StaticAbilityFragment::CostReduction(slot, _) if usize::from(*slot) == index)) { continue; }
                if applies(rule, source) {
                    include(rule, source, object.card, index);
                }
            }
        }
        reduction
    }
    pub(super) fn reduced_spell_cost(
        &self,
        actor: Player,
        id: CardId,
        base: ManaCost,
    ) -> Option<ManaCost> {
        self.spell_total_for_definition(actor, id, base, self.effective_spell_card(id))
    }
}
