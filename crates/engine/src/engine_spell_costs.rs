//! Reductions and the total cost locked before mana abilities/payment.
use super::*;
use crate::cards::{CastFilter, SpellReductionAmount, StaticAbilityFragment};
use ability_world::CharacteristicWorld;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct StaticSpellTaxes {
    noncreature: u64,
    per_prior_spell: u64,
    chosen_kinds: KindSpellTaxes,
    players: [SpellTaxes; 2],
}

#[derive(Default)]
struct SpellTaxes {
    creature: u64,
    noncreature: u64,
    graveyard_or_exile: u64,
    off_turn: u64,
    /// Each distinct mask contributes once, even on a spell with several of its kinds.
    kinds: KindSpellTaxes,
    named: NamedAmounts,
    reductions: NamedAmounts,
    /// Sorted thresholds and their cumulative costs.
    at_mana_value: Vec<(u64, u64)>,
}

#[derive(Default)]
struct KindSpellTaxes(HashMap<u16, u64>);

impl KindSpellTaxes {
    fn amount_mut(&mut self, kinds: u16) -> &mut u64 {
        self.0.entry(kinds).or_default()
    }

    fn tax_matching_kinds(&self, kinds: u16) -> u64 {
        legality_work::charge(self.0.len());
        legality_work::static_spell_tax_rows(self.0.len());
        self.0
            .iter()
            .filter(|&(&mask, _)| kinds & mask != 0)
            .fold(0u64, |total, (_, &amount)| total.saturating_add(amount))
    }
}

#[derive(Default)]
struct NamedAmounts(HashMap<&'static str, NamedSpellAmounts>);

#[derive(Default)]
struct NamedSpellAmounts {
    total: u64,
    single_name: u64,
    /// Only a chosen multi-face name can match more than one of a proposed spell's keys.
    multi_face: HashMap<crate::CardName, u64>,
}

impl NamedAmounts {
    fn add_name(&mut self, chosen: crate::CardName, amount: u64) {
        let mut names = linear::name_keys(chosen.as_str());
        let Some(first) = names.next() else {
            return;
        };
        let mut keys = names.filter(|&key| key != first).peekable();
        let multi_face = keys.peek().is_some();
        let mut seen = HashSet::new();
        for key in std::iter::once(first).chain(keys) {
            if multi_face && !seen.insert(key) {
                continue;
            }
            let taxes = self.0.entry(key).or_default();
            taxes.total = taxes.total.saturating_add(amount);
            let total = if multi_face {
                taxes.multi_face.entry(chosen).or_default()
            } else {
                &mut taxes.single_name
            };
            *total = total.saturating_add(amount);
        }
    }

    fn matching(&self, game: &Game, object: ObjectRef, definition: Card) -> u64 {
        if self.0.is_empty() {
            return 0;
        }
        let name = game
            .copy_recipe(object)
            .and_then(|recipe| recipe.overrides?.name)
            .unwrap_or_else(|| definition.name());
        let mut names = linear::name_keys(name);
        let Some(first) = names.next() else {
            return 0;
        };
        let mut keys = names.filter(|&key| key != first).peekable();
        if keys.peek().is_none() {
            legality_work::static_spell_tax_rows(1);
            return self.0.get(first).map_or(0, |taxes| taxes.total);
        }

        let mut seen = HashSet::new();
        let mut counted = HashSet::new();
        let mut total = 0u64;
        for key in std::iter::once(first).chain(keys) {
            if !seen.insert(key) {
                continue;
            }
            legality_work::static_spell_tax_rows(1);
            if let Some(taxes) = self.0.get(key) {
                total = total.saturating_add(taxes.single_name);
                for (&chosen, &amount) in &taxes.multi_face {
                    legality_work::charge(1);
                    legality_work::static_spell_tax_rows(1);
                    if counted.insert(chosen) {
                        total = total.saturating_add(amount);
                    }
                }
            }
        }
        total
    }
}

impl SpellTaxes {
    fn finish_thresholds(&mut self) {
        linear::order(&mut self.at_mana_value, |&(minimum, _)| u128::from(minimum));
        let mut cumulative = 0u64;
        for (_, total) in &mut self.at_mana_value {
            cumulative = cumulative.saturating_add(*total);
            *total = cumulative;
        }
        self.at_mana_value.dedup_by(|next, current| {
            if next.0 == current.0 {
                current.1 = next.1;
                true
            } else {
                false
            }
        });
    }

    fn mana_value_tax(&self, value: u64) -> u64 {
        let limit = self.at_mana_value.partition_point(|&(minimum, _)| {
            legality_work::charge(1);
            legality_work::static_spell_tax_rows(1);
            minimum <= value
        });
        limit.checked_sub(1).map_or(0, |i| self.at_mana_value[i].1)
    }
}

fn static_spell_tax(fragment: &StaticAbilityFragment) -> bool {
    use StaticAbilityFragment::*;
    matches!(
        fragment,
        ControllerCreatureSpellTax(_)
            | ChosenCardTypeSpellTax(_)
            | EnchantedPlayerNamedSpellTax(_)
            | NoncreatureSpellTax(_)
            | OpponentGraveyardOrExileSpellTax(_)
            | OpponentNamedSpellTax(_)
            | NamedSpellReduction(_)
            | OpponentNoncreatureSpellTax(_)
            | OpponentNoncreatureSpellTaxAtManaValue { .. }
            | OpponentSpellKindTax { .. }
            | OpponentSpellTaxDuringOwnTurn(_)
            | SpellTaxPerPriorCast
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) struct SpellCostTraits {
    subtypes: GrantedSubtypes,
    kicked: bool,
    dashed: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellCostTraits {
    pub(super) fn from_purpose(source: &mana_lots::Source) -> Self {
        Self {
            subtypes: source.subtypes,
            kicked: source.kicked,
            dashed: source.dashed,
        }
    }
    pub(super) fn from_item(item: &SpellView) -> Self {
        Self {
            subtypes: item
                .source
                .or_rollback("spell source")
                .facts
                .granted_subtypes,
            kicked: item.cast.is_some_and(|cast| cast.kicker_count() > 0),
            dashed: item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Dash),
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
            .or_rollback("a reduced printed cost fits its original representation")
    }
}

// CR 601.2f. The caster can apply matching-only reductions before or
// after the ordinary reductions that can spill into generic. These two
// orders witness the least and greatest totals without permuting effects.
// A multicolor effect always stays together. No intermediate total is
// inferred merely because it falls between those endpoints.
impl SpellCostReduction {
    fn endpoint_costs(self, base: Mana, raw: u64) -> Vec<ManaCost> {
        let Some(least) = self.apply(base, raw) else {
            return Vec::new();
        };
        let spill = self
            .colored
            .into_iter()
            .zip(base)
            .fold(self.generic, |total, (n, required)| {
                total.saturating_add(n.saturating_sub(u64::from(required)))
            });
        match u32::try_from(raw.saturating_sub(spill)) {
            Ok(generic) if generic > least.generic => vec![least, ManaCost { generic, ..least }],
            _ => Vec::new(),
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
        let source = a.item.source.or_rollback("spell cost source");
        let matching = |definition: Card, self_only: bool| {
            definition.cost_reductions().any(|rule| {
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
        let mut order = Vec::new();
        match self.target_proposal_with_order(a, base, a.plan, None, true, extra, Some(&mut order))
        {
            Some(_) => order,
            None => Vec::new(),
        }
    }

    fn collect_static_spell_taxes(&self) -> StaticSpellTaxes {
        use StaticAbilityFragment::*;

        let mut taxes = StaticSpellTaxes::default();
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        for &id in legality_work::rows(&self.state.static_sources) {
            legality_work::relation_reads(1);
            legality_work::static_spell_tax_rows(1);
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            let source = self.object_ref(id);
            let controller = object.controller.index();
            let opponent = object.controller.other().index();
            let chosen_name = || match CharacteristicWorld::entry_value(self, source) {
                Some(EntryChoiceValue::CardName(chosen)) => Some(chosen),
                _ => None,
            };
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                if !group.fragments.iter().any(static_spell_tax)
                    || !query.continuous_group_available(source, index, group)
                {
                    continue;
                }
                for fragment in group.fragments.iter().filter(|rule| static_spell_tax(rule)) {
                    legality_work::charge(1);
                    legality_work::static_spell_tax_rows(1);
                    let (total, amount) = match *fragment {
                        ControllerCreatureSpellTax(amount) => {
                            (&mut taxes.players[controller].creature, u64::from(amount))
                        }
                        NoncreatureSpellTax(amount) => (&mut taxes.noncreature, u64::from(amount)),
                        OpponentNoncreatureSpellTax(amount) => {
                            (&mut taxes.players[opponent].noncreature, u64::from(amount))
                        }
                        OpponentSpellTaxDuringOwnTurn(amount) => {
                            (&mut taxes.players[opponent].off_turn, u64::from(amount))
                        }
                        OpponentGraveyardOrExileSpellTax(amount) => (
                            &mut taxes.players[opponent].graveyard_or_exile,
                            u64::from(amount),
                        ),
                        SpellTaxPerPriorCast => (&mut taxes.per_prior_spell, 1),
                        OpponentSpellKindTax { kinds, generic } => (
                            taxes.players[opponent].kinds.amount_mut(kinds),
                            u64::from(generic),
                        ),
                        ChosenCardTypeSpellTax(amount) => {
                            let Some(EntryChoiceValue::CardType(kind)) =
                                CharacteristicWorld::entry_value(self, source)
                            else {
                                continue;
                            };
                            (
                                taxes.chosen_kinds.amount_mut(kind.spell_mask()),
                                u64::from(amount),
                            )
                        }
                        NamedSpellReduction(amount) => {
                            if let Some(chosen) = chosen_name() {
                                taxes.players[controller]
                                    .reductions
                                    .add_name(chosen, u64::from(amount));
                            }
                            continue;
                        }
                        OpponentNamedSpellTax(amount) => {
                            if let Some(chosen) = chosen_name() {
                                taxes.players[opponent]
                                    .named
                                    .add_name(chosen, u64::from(amount));
                            }
                            continue;
                        }
                        EnchantedPlayerNamedSpellTax(amount) => {
                            if let Some(player) = object.attached_to_player
                                && let Some(chosen) = chosen_name()
                            {
                                taxes.players[player.index()]
                                    .named
                                    .add_name(chosen, u64::from(amount));
                            }
                            continue;
                        }
                        OpponentNoncreatureSpellTaxAtManaValue { minimum, generic } => {
                            taxes.players[opponent]
                                .at_mana_value
                                .push((minimum, u64::from(generic)));
                            continue;
                        }
                        _ => unreachable!("indexed spell tax fragment"),
                    };
                    *total = total.saturating_add(amount);
                }
            }
        }
        for player in &mut taxes.players {
            player.finish_thresholds();
        }
        taxes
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
        let object = self.object_ref(card);
        let kinds = self.spell_face_kinds_for(actor, object, definition);
        let taxes = ability_evaluation::spell_taxes(self, || self.collect_static_spell_taxes());
        let player = &taxes.players[actor.index()];
        let prior_spells = self.state.players[actor.index()].spells_cast_this_turn;
        let mut total = self
            .turn_spell_generic_cost_increase(actor)
            .saturating_add(taxes.per_prior_spell.saturating_mul(prior_spells));
        if kinds & crate::cards::CREATURE_KIND != 0 {
            total = total.saturating_add(player.creature);
        } else {
            total = total
                .saturating_add(taxes.noncreature)
                .saturating_add(player.noncreature)
                .saturating_add(player.mana_value_tax(mana_value));
            if let Some(roles) = &self.state.roles {
                total = total.saturating_add(
                    roles.opposing_noncreature_tax_until_next_turn[actor.other().index()],
                );
            }
        }
        if self.state.active != actor {
            total = total
                .saturating_add(player.off_turn)
                .saturating_add(u64::from(definition.off_turn_spell_surcharge()));
        }
        if player.graveyard_or_exile != 0
            && matches!(self.spell_origin(card), Zone::Graveyard | Zone::Exile)
        {
            total = total.saturating_add(player.graveyard_or_exile);
        }
        total = total.saturating_add(player.named.matching(self, object, definition));
        total
            .saturating_add(taxes.chosen_kinds.tax_matching_kinds(kinds))
            .saturating_add(player.kinds.tax_matching_kinds(kinds))
    }

    pub(super) fn visit_spell_tax_mana_value_thresholds(
        &self,
        actor: Player,
        source: ObjectRef,
        definition: Card,
        mut visit: impl FnMut(u64),
    ) {
        if self.spell_face_kinds_for(actor, source, definition) & crate::cards::CREATURE_KIND != 0 {
            return;
        }
        let taxes = ability_evaluation::spell_taxes(self, || self.collect_static_spell_taxes());
        for &(minimum, _) in legality_work::rows(&taxes.players[actor.index()].at_mana_value) {
            legality_work::static_spell_tax_rows(1);
            visit(minimum);
        }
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
        order: Option<&mut Vec<ManaCost>>,
    ) -> Option<ManaCost> {
        let raw = u64::from(base.generic)
            .checked_add(extra_generic)?
            .checked_add(self.spell_generic_tax_at_value(actor, id, definition, mana_value))?;
        let mut reduction =
            self.spell_reduction_with_traits(actor, id, mana_value, definition, traits);
        reduction.generic = reduction
            .generic
            .saturating_add(u64::from(discount.generic))
            .saturating_add(extra_reduction);
        for (total, amount) in reduction.colored.iter_mut().zip(discount.colored) {
            *total = total.saturating_add(u64::from(amount));
        }
        if let Some(order) = order {
            *order = reduction.endpoint_costs(base.colored, raw);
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
        let optional = u64::from(if evidence {
            a.item
                .source
                .or_rollback("cost announcement has object source")
                .card
                .evidence_reduction()
        } else {
            0
        }) + u64::from(if bargain {
            a.item
                .source
                .or_rollback("cost announcement has object source")
                .card
                .bargain_reduction()
        } else {
            0
        }) + a.cost_discount_count().map_or(0, |count| {
            let unit = a
                .item
                .source
                .or_rollback("spell source")
                .card
                .additional_cost()
                .and_then(|spec| spec.kind.generic_reduction_per_card())
                .or_rollback("declared discount cost");
            u64::from(count) * u64::from(unit)
        });
        optional.saturating_add(
            a.cast_costs
                .as_ref()
                .and_then(|cost| cost.emerge_mana_value)
                .unwrap_or(0),
        )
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
                    .or_rollback("printed harmonize mana cost");
            }
            if a.item.cast.is_some_and(|cast| cast.method.is_mayhem()) {
                return a.mayhem_cost_options().next().or_rollback("Mayhem cost");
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
                    .or_rollback("printed escape mana cost");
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
                    .or_rollback("selected alternative cost");
            }
            if a.item.cast.is_some_and(|c| c.method == CastMethod::Sneak) {
                return a.sneak_cost_options().next().or_rollback("Sneak cost");
            }
            if a.item
                .cast
                .is_some_and(|c| c.method == CastMethod::Harmonize)
            {
                return a
                    .item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card
                    .harmonize_cost()
                    .or_rollback("Harmonize cost");
            }
            if a.item.cast.is_some_and(|c| c.method.is_face_down()) {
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
                        | CastMethod::Dash
                        | CastMethod::Cleave
                        | CastMethod::Overload
                        | CastMethod::Escape
                        | CastMethod::Mutate
                        | CastMethod::Foretell
                        | CastMethod::Disturb
                        | CastMethod::GrantedFixedFlashback(_)
                )
            }) {
                return a
                    .fixed_alternative_cost()
                    .or_rollback("selected alternative cost");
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
                    .or_rollback("cost announcement has object source")
                    .card
                    .flashback_cost()
                    .or_rollback("flashback cost");
            }
            assert!(
                !a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card
                    .has_hybrid_cost(),
                "hybrid cost not chosen"
            );
            let (colored, generic) = a
                .item
                .source
                .or_rollback("cost announcement has object source")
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
                    .or_rollback("cost announcement has object source")
                    .card,
                a.item.cast.is_some_and(|c| c.flash_surcharge),
            );
        }
        if a.cost.is_none() {
            base =
                Self::with_tiered_mana(base, &a.item).or_rollback("validated selected Tiered cost");
            base.generic = base
                .generic
                .checked_add(a.behold_decline_generic())
                .and_then(|generic| generic.checked_add(a.exile_play_surcharge()))
                .and_then(|generic| generic.checked_add(a.generic_cost_increase))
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
                    .or_rollback("cost announcement has object source")
                    .card,
                a.item.cast.is_some_and(|c| c.offspring == Some(true)),
            ),
            a.item
                .source
                .or_rollback("cost announcement has object source")
                .card,
            a.item.cast.as_ref(),
        );
        a.apply_defiler_reductions(base)
    }
    pub(super) fn with_flash_surcharge(mut base: ManaCost, card: Card, pay: bool) -> ManaCost {
        if pay {
            let extra = card.flash_surcharge().or_rollback("flash surcharge recipe");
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
            Effect::Modal(modes) => self.any_cast_mode(actor, source, modes, |_| true),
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
        let a = self.state.active_announcement_mut();
        a.item
            .cast
            .as_mut()
            .or_rollback("cast record")
            .choose_kicker(slots, independent);
        if a.item
            .source
            .or_rollback("object source")
            .card
            .kicked_targets()
            .is_some()
        {
            let plan = self.target_spec(&self.state.active_announcement().item);
            self.state.active_announcement_mut().plan = plan;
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
        let source = proposal.item.source?;
        proposal
            .item
            .cast
            .as_mut()?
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
            let extra = card.offspring_cost().or_rollback("offspring recipe");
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
            match proposal.item.cast.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .offspring = Some(pay);
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        let card = match a.item.source {
            Some(value) => value,
            None => return false,
        }
        .card;
        if card.has_target_cost_modifier() || self.announcement_requires_target_payment(a) {
            return self.announcement_target_fundable(a, None, None, Some(pay), None, false);
        }
        a.cost_options().any(|cost| {
            self.spell_can_fund(
                a.item.controller,
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .id,
                Self::with_offspring_cost(
                    cost,
                    a.item
                        .source
                        .or_rollback("cost announcement has object source")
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
            card.cost_reductions().any(|rule| {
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
            dashed: false,
        }
    }

    fn spell_reduction_with_traits(
        &self,
        actor: Player,
        id: CardId,
        mana_value: u64,
        definition: Card,
        traits: SpellCostTraits,
    ) -> SpellCostReduction {
        if definition.cost_reductions().next().is_none()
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
            self.spell_reduction_in_world(&world, actor, id, mana_value, definition, traits)
        } else {
            self.spell_reduction_in_world(self, actor, id, mana_value, definition, traits)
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
    ) -> SpellCostReduction {
        let recipient = world.object(id);
        let kinds = characteristic_layers::add_nonland_permanent_artifact(
            world,
            actor,
            self.spell_face_kinds(world.reference(id), definition),
        );
        let subtypes = subtypes::spell_subtypes(world, actor, definition, traits.subtypes);
        let query =
            std::cell::LazyCell::new(|| characteristic_query::CharacteristicQuery::in_world(world));
        let stats = |id| query.stats(id);
        let spell_keywords = std::cell::OnceCell::new();
        let applies = |rule: &crate::cards::SpellReduction, source: CardId| {
            if matches!(rule.amount, SpellReductionAmount::Dash(_)) && !traits.dashed {
                return false;
            }
            let object = world.object(source);
            (match rule.filter {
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
                                    query.keywords(id)
                                }
                            },
                            |subtype| subtypes.has(definition, subtype),
                        )
                }
                CastFilter::CreaturePowerAtLeast(minimum) => {
                    kinds & 1 != 0 && stats(id).power >= i128::from(minimum)
                }
                CastFilter::CreaturePowerRange { minimum, maximum } => {
                    kinds & 1 != 0
                        && (i128::from(minimum)..=i128::from(maximum)).contains(&stats(id).power)
                }
                CastFilter::CreatureToughnessGreaterThanPower => {
                    definition.is_creature() && {
                        let value = stats(id);
                        value.toughness > value.power
                    }
                }
                _ => rule.filter.matches_with_color_words(
                    definition,
                    mana_value,
                    kinds,
                    |subtype| subtypes.has(definition, subtype),
                    |wanted| {
                        spell_keywords
                            .get_or_init(|| {
                                if recipient.zone == Zone::Stack && recipient.card == definition {
                                    query.keywords(id)
                                } else {
                                    query.proposed_spell_keywords(actor, definition, subtypes)
                                }
                            })
                            .intersects(object.text_changes.keywords(wanted))
                    },
                    || self.spell_face_legendary(world.reference(id), definition),
                    |mask| object.text_changes.colors(mask),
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
            SpellReductionAmount::SharedTypesWithLinkedExile => {
                let linked = self.linked_exile_card_types(
                    world,
                    world.reference(source),
                    world.ability_origin(source),
                    None,
                );
                u64::from((kinds & linked).count_ones())
            }
            SpellReductionAmount::FaceDownCreature(amount) => {
                if manifest::FaceDownCause::is_creature_spell_definition(definition) {
                    u64::from(amount)
                } else {
                    0
                }
            }
            SpellReductionAmount::Fixed(n) | SpellReductionAmount::Dash(n) => u64::from(n),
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
            crate::cards::SpellReductionAmount::SourcePower => {
                u64::try_from(stats(source).power.max(0)).unwrap_or(u64::MAX)
            }
            crate::cards::SpellReductionAmount::CreaturePower { filter, greatest } => {
                let query = characteristic_query::CharacteristicQuery::in_world(world)
                    .with_stat_provider_index();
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
        // Name choices are attached to exact battlefield objects. Use the
        // same per-visit index as generic increases, leaving the reduction
        // unapplied until the total includes X and additional costs.
        if self.state.entry_values.is_some() {
            let taxes = ability_evaluation::spell_taxes(self, || self.collect_static_spell_taxes());
            let named = &taxes.players[actor.index()].reductions;
            reduction.generic = reduction.generic.saturating_add(named.matching(
                self,
                self.object_ref(id),
                definition,
            ));
        }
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
        let mut include = |rule: &crate::cards::SpellReduction, source: CardId| {
            if let SpellReductionAmount::MatchingColors(colors) = rule.amount {
                for (sum, amount) in reduction.matching.iter_mut().zip(colors) {
                    *sum = sum.saturating_add(u64::from(amount));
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
            }
        };
        for rule in definition.cost_reductions() {
            if rule.source_only && applies(rule, id) {
                include(rule, id);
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
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let crate::cards::StaticAbilityFragment::CostReduction(rule) = fragment else {
                        continue;
                    };
                    if !rule.source_only
                        && (object.zone == Zone::Command
                            || query.continuous_group_available(
                                world.reference(source),
                                index,
                                group,
                            ))
                        && applies(rule, source)
                    {
                        include(rule, source);
                    }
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
