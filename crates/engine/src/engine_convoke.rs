//! Convoke: exact matching, a closed mana window, and atomic tap costs.
use super::*;
use crate::cards::{ARTIFACT_KIND, CREATURE_KIND, StaticAbilityFragment, nonland_permanent};

pub use rustmage_actions::ConvokeContribution;

/// The primary prompt for a shared contributor selection. Other live methods
/// remain available in the same menu. Ordinary payment has no selection.
#[derive(Clone, Copy)]
pub(super) enum ContributorKind {
    Convoke,
    Improvise,
    Delve,
    Tap(waterbend::TapPaymentKind),
}

impl ContributorKind {
    pub(super) fn open(self, a: &mut Announcement, cost: ManaCost) -> Pending {
        assert!(a.convoke.is_none(), "contributor selection already open");
        a.convoke = Some(Box::new(ConvokeSelection::new(cost)));
        let player = a.item.controller;
        match self {
            Self::Convoke => Pending::Convoke { player },
            Self::Improvise => Pending::Improvise { player },
            Self::Delve => Pending::Delve { player },
            Self::Tap(waterbend::TapPaymentKind::Waterbend(_)) => Pending::Waterbend { player },
            Self::Tap(waterbend::TapPaymentKind::Creatures) => {
                Pending::CreatureTapPayment { player }
            }
        }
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
    pub selected: legality_work::Rows<ConvokePaymentView>,
    pub improvised: legality_work::Rows<ObjectRef>,
    /// Waterbend and other capped tap substitutions use their own receipt.
    pub substituted: legality_work::Rows<ObjectRef>,
    /// Exact graveyard cards reserved for the same locked mana payment.
    pub delved: legality_work::Rows<ObjectRef>,
    pub remaining: ManaCost,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ConvokeSelection {
    pub(super) fn new(remaining: ManaCost) -> Self {
        Self {
            selected: Default::default(),
            improvised: Default::default(),
            substituted: Default::default(),
            delved: Default::default(),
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

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn payable(pool: [u128; 6], required: Mana, generic: u32, masks: &[u64; 32]) -> bool {
    (funding::planner::linked_planner().convoke_payable)(pool, required, generic, masks)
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
        needs[mask] = needs[mask ^ (1 << i)] + u64::try_from(deficit).capacity("payable in");
        let unmatched =
            u128::from(needs[mask]).saturating_sub(u128::from(subset[31] - subset[31 ^ mask]));
        if unmatched > flexible {
            return false;
        }
    }
    true
}

/// Candidate and live grants have different meanings during a payment. A
/// public, suppressed provider may reactivate; only a live grant pays costs.
#[derive(Clone, Copy, Default)]
struct Grants {
    creature: bool,
    noncreature: bool,
    artifact: bool,
    from_exile: bool,
    may_gain_artifact: bool,
}

impl Grants {
    fn record(
        &mut self,
        fragment: &StaticAbilityFragment,
        potential: bool,
        active: impl FnOnce() -> bool,
    ) {
        use StaticAbilityFragment::*;
        let slot = match fragment {
            ConvokeCreatureSpells => &mut self.creature,
            ConvokeNoncreatureSpells => &mut self.noncreature,
            ConvokeArtifactSpells => &mut self.artifact,
            ConvokeSpellsFromExile => &mut self.from_exile,
            ControlledNonlandPermanentsAreArtifacts if potential => &mut self.may_gain_artifact,
            _ => return,
        };
        if !*slot && (potential || active()) {
            *slot = true;
        }
    }

    fn covers(self, kinds: u16, from_exile: bool) -> bool {
        (self.creature && kinds & CREATURE_KIND != 0)
            || (self.noncreature && kinds & CREATURE_KIND == 0)
            || (self.artifact
                && (kinds & ARTIFACT_KIND != 0
                    || self.may_gain_artifact && nonland_permanent(kinds)))
            || (self.from_exile && from_exile)
    }
}

/// Classify each visible provider once for an immutable board or payment
/// projection. A grant can be a candidate even when its current controller
/// differs, or when the ability is suppressed in the current world.
#[derive(Clone, Copy, Default)]
pub(super) struct GrantIndex {
    potential: Grants,
    active: [Grants; 2],
}

impl GrantIndex {
    pub(super) fn collect<W: ability_world::CharacteristicWorld + ?Sized>(world: &W) -> Self {
        let mut index = Self::default();
        for &id in world.static_sources() {
            let object = world.object(id);
            if object.zone != Zone::Battlefield || world.face_down(id) {
                continue;
            }
            for fragment in object.card.static_fragments() {
                index.potential.record(fragment, true, || true);
                index.active[object.controller.index()].record(fragment, false, || {
                    world.fragment_available(id, |candidate| std::ptr::eq(fragment, candidate))
                });
            }
        }
        for link in &world.game().state.exile_links {
            let id = link.exiled.card;
            if link.return_zone == Zone::Battlefield
                && world.object(id).zone == Zone::Exile
                && world.reference(id) == link.exiled
                && !world.game().exiled_face_down(link.exiled)
            {
                for fragment in world.definition(id).static_fragments() {
                    index.potential.record(fragment, true, || true);
                }
            }
        }
        index
    }
}

/// Conservative for the escape bound and sacrifice ordering. Retain a provider
/// that can grant convoke if the spell gains artifact during payment.
pub(super) fn provides_convoke(provider: Card, spell: &mana_lots::Source) -> bool {
    let mut grants = Grants {
        may_gain_artifact: true,
        ..Grants::default()
    };
    for fragment in provider.static_fragments() {
        grants.record(fragment, true, || true);
    }
    grants.covers(spell.kinds, spell.cast_from_exile)
}

/// Include public returning providers. Hidden cards never affect the observable
/// payment phases. The actual grant is evaluated again in the payment world.
fn potential_for<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    card: Card,
    kinds: u16,
    from_exile: bool,
) -> bool {
    card.has_convoke()
        || ability_evaluation::convoke_grants(world)
            .potential
            .covers(kinds, from_exile)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    card: Card,
    from_exile: bool,
) -> bool {
    potential_for(world, card, card.kind_mask(), from_exile)
}

pub(super) fn spell_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    spell: &mana_lots::Source,
) -> bool {
    potential_for(world, spell.card, spell.kinds, spell.cast_from_exile)
}

fn available_for<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: Card,
    kinds: u16,
    from_exile: bool,
) -> bool {
    if card.has_convoke() {
        return true;
    }
    let grants = ability_evaluation::convoke_grants(world).active[player.index()];
    let effective = if grants.artifact {
        characteristic_layers::add_nonland_permanent_artifact(world, player, kinds)
    } else {
        kinds
    };
    grants.covers(effective, from_exile)
}

#[cfg(feature = "test-support")]
pub fn available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: Card,
    from_exile: bool,
) -> bool {
    available_for(world, player, card, card.kind_mask(), from_exile)
}

pub(super) fn spell_available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    spell: &mana_lots::Source,
) -> bool {
    available_for(
        world,
        player,
        spell.card,
        spell.kinds,
        spell.cast_from_exile,
    )
}

pub(super) fn cost_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    spell: &mana_lots::Source,
) -> bool {
    spell_potential(world, spell) || improvise::potential(world, spell.card)
}
fn from_exile(item: &SpellView) -> bool {
    item.cast.is_some_and(|cast| cast.origin == Zone::Exile)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    item: &SpellView,
) -> bool {
    item.source.is_some_and(|source| {
        let kinds = world.game().spell_face_kinds(source.object, source.card);
        potential_for(world, source.card, kinds, from_exile(item))
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_cost_potential<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    item: &SpellView,
) -> bool {
    item_potential(world, item)
        || item
            .source
            .is_some_and(|source| improvise::potential(world, source.card))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn item_convoke(&self, item: &SpellView) -> bool {
        item.kind == StackKind::Spell
            && item.source.is_some_and(|source| {
                let kinds = self.spell_face_kinds(source.object, source.card);
                available_for(self, item.controller, source.card, kinds, from_exile(item))
            })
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
        self.choice_hint(|| {
            if !self.item_convoke(&a.item) {
                return None;
            }
            let purpose = self
                .purpose_for_item(&a.item)
                .with_required(f.remaining.colored);
            let pool = self.available_mana(a.item.controller, purpose);
            let can_pay = self.mana_payment_domain().is_some()
                && payable_in(
                    self,
                    a.item.controller,
                    purpose,
                    pool.map(u128::from),
                    self.mana_lots(a.item.controller),
                    f.remaining.colored,
                    f.remaining.generic,
                    &[0; 32],
                );
            Some(ConvokeChoiceView {
                spell: a.item.source?.object,
                selected: f.selected.to_vec(),
                remaining: f.remaining,
                can_pay,
            })
        })
    }

    /// Earlier clauses can remove or restore grants. Resolve them only when
    /// paying Mana, preserving the primary prompt order for mixed methods.
    pub(super) fn open_mana_clause(&self, a: &mut Announcement) -> Pending {
        let kind = if self.item_convoke(&a.item) {
            ContributorKind::Convoke
        } else if self.item_improvise(&a.item) {
            ContributorKind::Improvise
        } else if self.item_delve(&a.item) {
            ContributorKind::Delve
        } else if let Some(payment) = a.tap_payment() {
            ContributorKind::Tap(payment.kind)
        } else {
            return Pending::PayCosts {
                player: a.item.controller,
            };
        };
        let cost = a.total_cost.or_rollback("locked mana cost");
        kind.open(a, cost)
    }

    pub(super) fn begin_contributors(&mut self, kind: ContributorKind) {
        let a = self
            .state
            .announcing
            .as_mut()
            .or_rollback("payment announcement");
        assert_eq!(a.item.kind, StackKind::Spell);
        a.initialize_cast_costs(matches!(kind, ContributorKind::Improvise));
        if a.cast_costs.is_some() {
            // Close the mana window now, but wait for the Mana clause to
            // create its selection. No objects have been reserved yet.
            self.begin_ordered_costs();
            return;
        }
        let cost = a.total_cost.or_rollback("locked mana cost");
        self.state.pending = kind.open(a, cost);
    }

    pub(super) fn choose_convoker(&mut self, object: ObjectRef, contribution: ConvokeContribution) {
        let colors = ability_world::CharacteristicWorld::colors(self, object.card);
        let f = self
            .state
            .announcing
            .as_mut()
            .or_rollback("active announcement")
            .convoke
            .as_mut()
            .or_rollback("convoke");
        assert!(contribution.apply(colors, &mut f.remaining));
        f.selected.push(ConvokePaymentView {
            object,
            contribution,
        });
        // Selecting contributors reserves the whole mana-payment group. Commit
        // all their taps together when that cost is paid, before any later cost.
    }
    pub(super) fn visit_convoke_actions(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        };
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
        // ContributorKind::open installs the selection. Even if a stale prompt
        // lacks it, keep the domain's validated payments above, and never
        // offer reservations that the announcement could not record.
        let Some(f) = &a.convoke else {
            return false;
        };
        // The ordinary contribution of an untapped permanent is determined by
        // its five-color mask (zero for generic-only). A limited substitution
        // counts separately only when no unlimited method can already use it.
        let actor = a.item.controller;
        let payment = a.tap_payment();
        let remaining_cap =
            payment.map_or(0, |p| p.cap().saturating_sub(f.substituted.len() as u64));
        let delving = self.item_delve(&a.item)
            && !ability_world::CharacteristicWorld::graveyard_exiles_prohibited(self);
        let convoking = self.item_convoke(&a.item);
        let improvising = self.item_improvise(&a.item);
        let mut selected = linear::IdSet::objects(&f.delved);
        for object in f.objects() {
            selected.insert(linear::identity(Some(object)));
        }
        #[derive(Clone, Copy)]
        struct Contributor {
            object: ObjectRef,
            delve: bool,
            convoke: bool,
            improvise: bool,
            substitute: bool,
            mask: usize,
        }
        let mut ordinary = [0u64; 32];
        let mut exclusive = 0u64;
        let mut candidates = Vec::new();
        for id in 0..self.state.objects.len() {
            let object = self.object_ref(id as CardId);
            if selected.contains(linear::identity(Some(object))) {
                continue;
            }
            let delve =
                delving && delve::is_material(self, actor, object, a.item.source.map(|s| s.object));
            let convoke = convoking && self.convoke_eligible(actor, object);
            let improvise = improvising && improvise::eligible(self, actor, object);
            let substitute =
                remaining_cap > 0 && payment.is_some_and(|p| p.eligible(self, actor, object));
            if !(delve || convoke || improvise || substitute) {
                continue;
            }
            let mask = if convoke {
                usize::from(ability_world::CharacteristicWorld::colors(self, object.card) & 31)
            } else {
                0
            };
            if delve || convoke || improvise {
                ordinary[mask] += 1;
            } else {
                exclusive += 1;
            }
            candidates.push(Contributor {
                object,
                delve,
                convoke,
                improvise,
                substitute,
                mask,
            });
        }
        // Other unpaid clauses may need a particular object, so only use
        // interchangeable totals for the mana clause alone. Mixed costs get a
        // fixed number of concrete witnesses per contribution type.
        let mixed = a.cast_costs.as_ref().is_some_and(|costs| {
            costs
                .clauses
                .iter()
                .any(|row| !row.paid && row.clause != CastCostClause::Mana)
        });
        let purpose = self
            .purpose_for_item(&a.item)
            .with_required(self.funding_goal(a).required);
        let pool = self.available_mana(actor, purpose).map(u128::from);
        let mut results = [[None; 33]; 9];
        let mut inspected = [0; 9];
        for row in candidates {
            let Contributor {
                object,
                delve,
                convoke,
                improvise,
                substitute,
                mask,
            } = row;
            let limited = !(delve || convoke || improvise);
            let class = if limited { 32 } else { mask };
            let mut offer = |slot: usize, kind: ConvokeContribution, action: Action| {
                let mut cost = f.remaining;
                if !kind.apply(mask as u8, &mut cost) {
                    return false;
                }
                // Count before narrowing so raw and indexed actions never disagree.
                if mixed {
                    if inspected[slot] >= 32 {
                        return false;
                    }
                    inspected[slot] += 1;
                }
                if proposed.is_some_and(|a| *a != action) {
                    return false;
                }
                let legal = if mixed {
                    let mut choice = self.cast_cost_world(a);
                    let valid = match action {
                        Action::ChooseDelver { .. } => choice.project_delver(object),
                        Action::ChooseConvoker { .. } => choice.project_convoker(object, kind),
                        Action::ChooseImproviser { .. } => choice.project_improviser(object),
                        _ => choice.project_substituter(object),
                    };
                    valid && choice.cost_completion()
                } else {
                    *results[slot][class].get_or_insert_with(|| {
                        let mut masks = ordinary;
                        if !limited {
                            masks[mask] -= 1;
                        }
                        let cap = remaining_cap
                            - u64::from(matches!(
                                action,
                                Action::ChooseWaterbender { .. }
                                    | Action::ChooseCreatureTapPayment { .. }
                            ));
                        masks[0] += cap.min(exclusive - u64::from(limited));
                        payable_in(
                            self,
                            actor,
                            purpose,
                            pool,
                            self.mana_lots(actor),
                            cost.colored,
                            cost.generic,
                            &masks,
                        )
                    })
                };
                legal && emit(action)
            };
            if delve
                && offer(
                    6,
                    ConvokeContribution::Generic,
                    Action::ChooseDelver { object },
                )
            {
                return true;
            }
            if substitute {
                let action = match match payment {
                    Some(value) => value,
                    None => return false,
                }
                .kind
                {
                    waterbend::TapPaymentKind::Waterbend(_) => Action::ChooseWaterbender { object },
                    waterbend::TapPaymentKind::Creatures => {
                        Action::ChooseCreatureTapPayment { object }
                    }
                };
                if offer(7, ConvokeContribution::Generic, action) {
                    return true;
                }
            }
            if convoke {
                for (slot, contribution) in contributions().into_iter().enumerate() {
                    if offer(
                        slot,
                        contribution,
                        Action::ChooseConvoker {
                            object,
                            contribution,
                        },
                    ) {
                        return true;
                    }
                }
            }
            if improvise
                && offer(
                    8,
                    ConvokeContribution::Generic,
                    Action::ChooseImproviser { object },
                )
            {
                return true;
            }
        }
        false
    }
}
