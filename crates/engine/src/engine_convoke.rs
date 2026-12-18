//! Convoke: exact matching, a closed mana window, and atomic tap costs.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConvokeContribution {
    Generic,
    White,
    Blue,
    Black,
    Red,
    Green,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ConvokeContribution {
    fn color(self) -> Option<usize> {
        match self {
            Self::Generic => None,
            Self::White => Some(0),
            Self::Blue => Some(1),
            Self::Black => Some(2),
            Self::Red => Some(3),
            Self::Green => Some(4),
        }
    }
    pub(super) fn apply(self, colors: u8, cost: &mut ManaCost) -> bool {
        if let Some(i) = self.color() {
            if colors & (1 << i) == 0 || cost.colored[i] == 0 {
                return false;
            }
            cost.colored[i] -= 1;
        } else {
            if cost.generic == 0 {
                return false;
            }
            cost.generic -= 1;
        }
        true
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn contributions() -> [ConvokeContribution; 6] {
    [
        ConvokeContribution::Generic,
        ConvokeContribution::White,
        ConvokeContribution::Blue,
        ConvokeContribution::Black,
        ConvokeContribution::Red,
        ConvokeContribution::Green,
    ]
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConvokePaymentView {
    pub object: ObjectRef,
    pub contribution: ConvokeContribution,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ConvokeSelection {
    pub selected: Vec<ConvokePaymentView>,
    pub improvised: Vec<ObjectRef>,
    /// Waterbend and other capped tap substitutions use their own receipt.
    pub substituted: Vec<ObjectRef>,
    /// Exact graveyard cards reserved for the same locked mana payment.
    pub delved: Vec<ObjectRef>,
    pub remaining: ManaCost,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ConvokeSelection {
    pub(super) fn new(remaining: ManaCost) -> Self {
        Self {
            selected: Vec::new(),
            improvised: Vec::new(),
            substituted: Vec::new(),
            delved: Vec::new(),
            remaining,
        }
    }

    pub(super) fn objects(&self) -> Vec<ObjectRef> {
        self.selected
            .iter()
            .map(|s| s.object)
            .chain(self.improvised.iter().copied())
            .chain(self.substituted.iter().copied())
            .collect()
    }
    pub(super) fn contains(&self, r: ObjectRef) -> bool {
        self.selected.iter().any(|s| s.object == r)
            || self.improvised.contains(&r)
            || self.substituted.contains(&r)
            || self.delved.contains(&r)
    }
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.selected.len() * std::mem::size_of::<ConvokePaymentView>()
            + self.improvised.len() * std::mem::size_of::<ObjectRef>()
            + self.substituted.len() * std::mem::size_of::<ObjectRef>()
            + self.delved.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConvokeChoiceView {
    pub spell: ObjectRef,
    pub selected: Vec<ConvokePaymentView>,
    pub remaining: ManaCost,
    pub can_pay: bool,
}

/// Hall's theorem on the five-color bipartite matching problem. Only 32 masks
/// exist, so neither creature subsets nor numeric mana units are enumerated.
/// Real mana covers matching requirements first; exchanges preserve feasibility.
/// Colorless creatures pay generic only; required {C} always consumes real mana.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn payable(pool: [u128; 6], required: Mana, generic: u32, masks: &[u64; 32]) -> bool {
    if pool[5] < u128::from(required[5]) {
        return false;
    }
    let deficits: [u64; 5] = std::array::from_fn(|i| {
        u64::try_from(u128::from(required[i]).saturating_sub(pool[i])).unwrap()
    });
    let mut subset = *masks;
    for bit in 0..5 {
        for mask in 0..32 {
            if mask & (1 << bit) != 0 {
                subset[mask] += subset[mask ^ (1 << bit)];
            }
        }
    }
    let total = subset[31];
    let mut needs = [0u64; 32];
    for mask in 1usize..32 {
        let i = mask.trailing_zeros() as usize;
        needs[mask] = needs[mask ^ (1 << i)] + deficits[i];
        if needs[mask] > total - subset[31 ^ mask] {
            return false;
        }
    }
    let mut left = u128::from(generic).saturating_sub(u128::from(total - needs[31]));
    for i in 0..6 {
        let spare = pool[i].saturating_sub(u128::from(required[i]));
        if spare >= left {
            return true;
        }
        left -= spare;
    }
    left == 0
}
/// Mana-type substitution applies to mana, never to a creature's convoke color.
/// Treat actual mana as universal matching resources; Hall deficits still enforce
/// colored creature contributions and {C} still cannot be paid by convoking.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[allow(
    clippy::too_many_arguments,
    reason = "Convoke planning combines an independent mana pool, conditioned lots, and available creature assignments"
)]
pub(super) fn payable_in<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
    pool: [u128; 6],
    lots: &[mana_lots::Lot],
    required: Mana,
    generic: u32,
    masks: &[u64; 32],
) -> bool {
    let any_type = cast_origins::spends_any_type(world, player, purpose);
    let all_colors = any_type || cast_origins::spends_any_color(world, player, purpose);
    let snow_colors = !all_colors
        && required[..5] != [0; 5]
        && cast_origins::spends_snow_as_any_color(world, player, purpose);
    if let Some(supply) = payment_symbols::Supply::eligible(pool, lots, purpose) {
        let adjusted =
            cast_origins::payment_requirements(world, player, purpose, required, generic);
        return supply.payable(
            payment_symbols::Cost::adjusted(required, adjusted, 0, snow_colors),
            Some(masks),
        );
    }
    if !all_colors && !snow_colors {
        return payable(pool, required, generic, masks);
    }
    let colorless = u128::from(required[5]);
    if !any_type && pool[5] < colorless {
        return false;
    }
    let mana = pool.into_iter().fold(0u128, u128::saturating_add);
    if mana < colorless {
        return false;
    }
    let (ordinary, flexible) = if all_colors {
        ([0; 6], mana - colorless)
    } else {
        let snow = mana_lots::available_snow(lots, purpose);
        let ordinary = std::array::from_fn::<_, 6, _>(|i| pool[i] - snow[i]);
        let reserved = colorless.saturating_sub(ordinary[5]);
        (
            ordinary,
            snow.into_iter().fold(0u128, u128::saturating_add) - reserved,
        )
    };
    let mut subset = *masks;
    for bit in 0..5 {
        for mask in 0..32 {
            if mask & (1 << bit) != 0 {
                subset[mask] += subset[mask ^ (1 << bit)];
            }
        }
    }
    let creatures = u128::from(subset[31]);
    let total = required.into_iter().map(u128::from).sum::<u128>() + u128::from(generic);
    if mana.saturating_add(creatures) < total {
        return false;
    }
    let mut needs = [0u64; 32];
    for mask in 1usize..32 {
        let i = mask.trailing_zeros() as usize;
        let deficit = u128::from(required[i]).saturating_sub(ordinary[i]);
        needs[mask] = needs[mask ^ (1 << i)] + u64::try_from(deficit).unwrap();
        let unmatched =
            u128::from(needs[mask]).saturating_sub(u128::from(subset[31] - subset[31 ^ mask]));
        if unmatched > flexible {
            return false;
        }
    }
    true
}

fn grants_convoke(fragment: &StaticAbilityFragment, spell: Card, from_exile: bool) -> bool {
    match fragment {
        StaticAbilityFragment::ConvokeCreatureSpells => spell.is_creature(),
        StaticAbilityFragment::ConvokeNoncreatureSpells => !spell.is_creature(),
        StaticAbilityFragment::ConvokeSpellsFromExile => from_exile,
        _ => false,
    }
}

pub(super) fn provides_convoke(provider: Card, spell: Card, from_exile: bool) -> bool {
    provider
        .static_ability_groups()
        .iter()
        .flat_map(|group| group.fragments)
        .any(|fragment| grants_convoke(fragment, spell, from_exile))
}

/// Public battlefield providers can regain abilities during payment; a public
/// linked exile can return one. Hidden cards without such a route must not alter
/// either speculative funding or the observable announcement/payment phases.
/// Actual eligibility is always evaluated again in that world's current state.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    card: Card,
    from_exile: bool,
) -> bool {
    card.has_convoke()
        || world.static_sources().iter().any(|&id| {
            world.object(id).zone == Zone::Battlefield
                && !world.face_down(id)
                && provides_convoke(world.definition(id), card, from_exile)
        })
        || world.game().state.exile_links.iter().any(|link| {
            let id = link.exiled.card;
            link.return_zone == Zone::Battlefield
                && world.object(id).zone == Zone::Exile
                && world.reference(id) == link.exiled
                && !world.game().exiled_face_down(link.exiled)
                && provides_convoke(world.definition(id), card, from_exile)
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: Card,
    from_exile: bool,
) -> bool {
    card.has_convoke()
        || world.static_sources().iter().any(|&id| {
            let object = world.object(id);
            object.zone == Zone::Battlefield
                && object.controller == player
                && provides_convoke(world.definition(id), card, from_exile)
                && world
                    .fragment_available(id, |fragment| grants_convoke(fragment, card, from_exile))
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn cost_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    card: Card,
    from_exile: bool,
) -> bool {
    potential(world, card, from_exile) || improvise::potential(world, card)
}
fn from_exile(item: &SpellView) -> bool {
    item.cast.is_some_and(|cast| cast.origin == Zone::Exile)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    item: &SpellView,
) -> bool {
    item.source
        .is_some_and(|source| potential(world, source.card, from_exile(item)))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_cost_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    item: &SpellView,
) -> bool {
    item.source
        .is_some_and(|source| cost_potential(world, source.card, from_exile(item)))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn item_convoke(&self, item: &SpellView) -> bool {
        item.kind == StackKind::Spell
            && item
                .source
                .is_some_and(|s| available(self, item.controller, s.card, from_exile(item)))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn convoke_eligible(&self, p: Player, r: ObjectRef) -> bool {
        self.state.objects.get(r.card as usize).is_some_and(|o| {
            o.generation == r.generation
                && o.controller == p
                && o.zone == Zone::Battlefield
                && self.object_kinds(r.card, o) & 1 != 0
                && !o.tapped
        })
    }
    pub fn convoke_choice(&self) -> Option<ConvokeChoiceView> {
        if !matches!(
            self.state.pending,
            Pending::Convoke { .. }
                | Pending::Improvise { .. }
                | Pending::Delve { .. }
                | Pending::Waterbend { .. }
        ) {
            return None;
        }
        let a = self.state.announcing.as_ref()?;
        let f = a.convoke.as_ref()?;
        if !self.item_convoke(&a.item) {
            return None;
        }
        let pool = self.available_mana(a.item.controller, self.purpose_for_item(&a.item));
        let can_pay = self.mana_payment_domain().is_some()
            && payable_in(
                self,
                a.item.controller,
                self.purpose_for_item(&a.item),
                pool.map(u128::from),
                self.mana_lots(a.item.controller),
                f.remaining.colored,
                f.remaining.generic,
                &[0; 32],
            );
        Some(ConvokeChoiceView {
            spell: a
                .item
                .source
                .expect("cost announcement has object source")
                .object,
            selected: f.selected.clone(),
            remaining: f.remaining,
            can_pay,
        })
    }
    pub(super) fn begin_convoke(&mut self) {
        self.begin_contributors(false);
    }
    pub(super) fn begin_improvise(&mut self) {
        self.begin_contributors(true);
    }
    pub(super) fn begin_delve(&mut self) {
        self.begin_contributors(false);
        if let Pending::Convoke { player } = self.state.pending {
            self.state.pending = Pending::Delve { player };
        }
    }
    fn begin_contributors(&mut self, artifact: bool) {
        let a = self.state.announcing.as_mut().unwrap();
        assert!(a.item.kind == StackKind::Spell && a.convoke.is_none());
        a.initialize_cast_costs(artifact);
        a.convoke = Some(Box::new(ConvokeSelection::new(
            a.total_cost.expect("locked total"),
        )));
        self.state.pending = if let Some(c) = &mut a.cast_costs {
            c.mana_closed = true;
            Pending::CastCosts {
                player: a.item.controller,
            }
        } else if artifact {
            Pending::Improvise {
                player: a.item.controller,
            }
        } else {
            Pending::Convoke {
                player: a.item.controller,
            }
        };
    }
    pub(super) fn choose_convoker(&mut self, object: ObjectRef, contribution: ConvokeContribution) {
        let colors = ability_world::CharacteristicWorld::colors(self, object.card);
        let f = self
            .state
            .announcing
            .as_mut()
            .unwrap()
            .convoke
            .as_mut()
            .unwrap();
        assert!(contribution.apply(colors, &mut f.remaining));
        f.selected.push(ConvokePaymentView {
            object,
            contribution,
        });
        // Selecting contributors reserves the whole mana-payment group. Commit
        // all their taps together when that cost is paid, before any later cost.
    }
    pub(super) fn visit_convoke_actions(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let a = self.state.announcing.as_ref().unwrap();
        let f = a.convoke.as_ref().unwrap();
        if !self.tap_contributors_valid(a) {
            return false;
        }
        let mut done = false;
        if let Some(domain) = self.mana_payment_domain() {
            domain.representatives(|payment| {
                if !done {
                    done = emit(Action::PayCosts { payment });
                }
            });
        }
        if done {
            return true;
        }
        let tap_payment = a.tap_payment();
        for id in 0..self.state.objects.len() {
            let object = self.object_ref(id as CardId);
            if f.contains(object) {
                continue;
            }
            if self.item_delve(&a.item)
                && delve::eligible(
                    self,
                    a.item.controller,
                    object,
                    a.item.source.map(|s| s.object),
                )
                && self.delver_fundable(object)
                && emit(Action::ChooseDelver { object })
            {
                return true;
            }
            if let Some(payment) = tap_payment
                && (f.substituted.len() as u64) < payment.cap()
                && payment.eligible(self, a.item.controller, object)
                && self.activation_tap_fundable(a, f, payment, object)
                && emit(match payment.kind {
                    waterbend::TapPaymentKind::Waterbend(_) => Action::ChooseWaterbender { object },
                    waterbend::TapPaymentKind::Creatures => {
                        Action::ChooseCreatureTapPayment { object }
                    }
                })
            {
                return true;
            }
            if a.item.kind == StackKind::Spell
                && self.item_convoke(&a.item)
                && self.convoke_eligible(a.item.controller, object)
            {
                for contribution in contributions() {
                    if self.contributor_fundable(object, Some(contribution))
                        && emit(Action::ChooseConvoker {
                            object,
                            contribution,
                        })
                    {
                        return true;
                    }
                }
            }
            if self.item_improvise(&a.item)
                && improvise::eligible(self, a.item.controller, object)
                && self.contributor_fundable(object, None)
                && emit(Action::ChooseImproviser { object })
            {
                return true;
            }
        }
        false
    }
    fn activation_tap_fundable(
        &self,
        a: &Announcement,
        f: &ConvokeSelection,
        payment: waterbend::TapPayment,
        object: ObjectRef,
    ) -> bool {
        if a.cast_costs.is_some() {
            let mut choice = self.cast_cost_world(a);
            return choice.project_substituter(object) && choice.cost_completion();
        }
        let Some(generic) = f.remaining.generic.checked_sub(1) else {
            return false;
        };
        let masks = self.remaining_contribution_masks(a, f, object, Some(payment));
        convoke::payable_in(
            self,
            a.item.controller,
            self.purpose_for_item(&a.item),
            self.available_mana(a.item.controller, self.purpose_for_item(&a.item))
                .map(u128::from),
            self.mana_lots(a.item.controller),
            f.remaining.colored,
            generic,
            &masks,
        )
    }
    fn contributor_fundable(
        &self,
        object: ObjectRef,
        contribution: Option<ConvokeContribution>,
    ) -> bool {
        let a = self.state.announcing.as_ref().unwrap();
        let f = a.convoke.as_ref().unwrap();
        if a.cast_costs.is_some() {
            let mut choice = self.cast_cost_world(a);
            return (if let Some(c) = contribution {
                choice.project_convoker(object, c)
            } else {
                choice.project_improviser(object)
            }) && choice.cost_completion();
        }
        let mut cost = f.remaining;
        let colors = ability_world::CharacteristicWorld::colors(self, object.card);
        if !contribution
            .unwrap_or(ConvokeContribution::Generic)
            .apply(colors, &mut cost)
        {
            return false;
        }
        let masks = self.remaining_contribution_masks(a, f, object, None);
        convoke::payable_in(
            self,
            a.item.controller,
            self.purpose_for_item(&a.item),
            self.available_mana(a.item.controller, self.purpose_for_item(&a.item))
                .map(u128::from),
            self.mana_lots(a.item.controller),
            cost.colored,
            cost.generic,
            &masks,
        )
    }

    fn remaining_contribution_masks(
        &self,
        a: &Announcement,
        f: &ConvokeSelection,
        object: ObjectRef,
        selected_substitution: Option<waterbend::TapPayment>,
    ) -> [u64; 32] {
        let mut excluded = f.objects();
        excluded.push(object);
        let ordinary = (self.item_convoke(&a.item), self.item_improvise(&a.item));
        let mut masks =
            improvise::masks(self, a.item.controller, ordinary.0, ordinary.1, &excluded);
        if let Some(payment) = selected_substitution.or_else(|| a.tap_payment()) {
            payment.add_exclusive_masks(
                self,
                a.item.controller,
                &mut masks,
                ordinary,
                &excluded,
                f.substituted.len() + usize::from(selected_substitution.is_some()),
            );
        }
        if self.item_delve(&a.item) {
            masks[0] += delve::count(
                self,
                a.item.controller,
                a.item.source.map(|s| s.object),
                &f.delved,
            );
        }
        masks
    }
}
