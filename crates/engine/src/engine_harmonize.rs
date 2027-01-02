//! Shared Harmonize cost facts for the real and speculative payment worlds.
use super::*;
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn kicker_x_minimum(&self) -> Option<u32> {
        self.item.cast.filter(|cast| cast.kicker_count() > 0)?;
        self.item.source?.card.kicker_x_minimum()
    }
    pub(super) fn payment_x_symbols(&self) -> u32 {
        let additional_x = u32::from(self.kicker_x_minimum().is_some())
            + u32::from(matches!(
                self.spell_waterbend_additional(),
                Some(crate::cards::WaterbendAdditional::RequiredX)
            ));
        let card = self.item.source.or_rollback("object-backed cost").card;
        if self
            .item
            .cast
            .is_some_and(|cast| matches!(cast.method, CastMethod::BeamMeUpGranted(_)))
        {
            return crate::cards::mana_symbols::printed_cost(card.info().mana_cost)
                .map_or(0, |cost| cost.x_symbols)
                + additional_x;
        }
        if self.source_mana_alternative().is_some()
            && !self
                .item
                .cast
                .is_some_and(|cast| cast.face == CastFace::Bestow)
        {
            return self.item.surge_payment_symbols().unwrap_or(0) + additional_x;
        }
        let base_x = match self.item.cast.map(|cast| cast.method) {
            Some(CastMethod::Madness) => self.resolution_cast_x_symbols,
            Some(CastMethod::Flashback) if card.flashback_uses_counter_x() => 0,
            Some(CastMethod::Harmonize) => u32::from(card.harmonize_x_symbols()),
            Some(CastMethod::Foretell) => {
                if let Some(face) = &self.foretold_face {
                    // Once X has been chosen the reduced face cost already
                    // includes it. The initial declaration still needs its domain.
                    if self.item.x.is_some() {
                        0
                    } else {
                        face.x_symbols()
                    }
                } else {
                    u32::from(card.foretell_x_symbols())
                }
            }
            Some(CastMethod::Cleave) => {
                u32::from(card.cleave().or_rollback("printed cleave cost").x_symbols)
            }
            Some(
                CastMethod::Sneak
                | CastMethod::Escape
                | CastMethod::Blitz
                | CastMethod::Dash
                | CastMethod::Overload
                | CastMethod::LinkedExileWaterbend
                | CastMethod::Mayhem
                | CastMethod::WebSlinging
                | CastMethod::BeamMeUp
                | CastMethod::GrantedZeroFlashback,
            ) => 0,
            Some(CastMethod::Warp) => u32::from(self.warp_spec().x_symbols),
            Some(CastMethod::GrantedHarmonize) => {
                crate::cards::mana_symbols::printed_cost(card.info().mana_cost)
                    .map_or(0, |cost| cost.x_symbols)
            }
            _ => u32::from(card.x_symbols()),
        };
        base_x + additional_x
    }
}

/// One untapped controlled creature may be tapped; its power is sampled as the
/// total spell cost is determined, before mana abilities or payment alter it.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn contribution<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    object: ObjectRef,
) -> Option<u64> {
    world.game().state.objects.get(object.card as usize)?;
    let permanent = world.object(object.card);
    if world.reference(object.card) != object
        || permanent.zone != Zone::Battlefield
        || permanent.controller != player
        || permanent.tapped
        || world.kinds(object.card) & 1 == 0
    {
        return None;
    }
    Some(u64::try_from(world.power(object.card).max(0)).unwrap_or(u64::MAX))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[cfg(feature = "test-support")]
pub(super) fn reduce(mut cost: ManaCost, amount: u32) -> ManaCost {
    cost.generic = cost.generic.saturating_sub(amount);
    cost
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn configure_harmonize_cast(&mut self, item: &mut SpellView, method: CastMethod) {
        let source = item.source.or_rollback("harmonize source");
        item.cast.as_mut().or_rollback("cast record").method = method;
        if method == CastMethod::Harmonize
            && source.card.harmonize_x_symbols() == 0
            && source.card.x_symbols() > 0
        {
            item.x = Some(0);
        }
        // Use the exact-object leave-stack exile replacement.
        self.state.objects[source.id as usize].flashback = true;
    }

    pub(super) fn harmonizer_discount(&self, item: &SpellView, object: ObjectRef) -> Option<u64> {
        let source = item.source?;
        if let Some(world) = self.cast_departure(source.object, item.controller) {
            contribution(&world, item.controller, object)
        } else {
            contribution(self, item.controller, object)
        }
    }

    pub(super) fn any_harmonizer_fundable(&self, a: &Announcement) -> bool {
        if self.harmonize_choice_fundable(a, None) {
            return true;
        }
        // Price one best contributor, without rebuilding the cast world or
        // funding the entire proposal once per creature.
        let player = a.item.controller;
        let Some(source) = a.item.source else {
            return false;
        };
        let departure = self.cast_departure(source.object, player);
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, _)| {
                let object = self.object_ref(id as CardId);
                let discount = if let Some(w) = &departure {
                    contribution(w, player, object)
                } else {
                    contribution(self, player, object)
                }?;
                Some((discount, object))
            })
            .max_by_key(|&(n, object)| (n, std::cmp::Reverse(object.card)))
            .is_some_and(|(_, r)| self.harmonize_choice_fundable(a, Some(r)))
    }
    pub(super) fn harmonize_choice_fundable(
        &self,
        a: &Announcement,
        object: Option<ObjectRef>,
    ) -> bool {
        let discount = match object {
            Some(reference) => match self.harmonizer_discount(&a.item, reference) {
                Some(power) => power,
                None => return false,
            },
            None => 0,
        };
        a.undeclared_forage_fundable(|declared| self.price_harmonize(declared, object, discount))
            .unwrap_or_else(|| self.price_harmonize(a, object, discount))
    }
    fn price_harmonize(&self, a: &Announcement, object: Option<ObjectRef>, discount: u64) -> bool {
        let Some(source) = a.item.source else {
            return false;
        };
        if self.announcement_requires_target_payment(a) {
            let mut proposal = a.clone();
            proposal.harmonizer = Some(object);
            return self.announcement_target_fundable(&proposal, None, None, None, None, false);
        }
        let base = Self::announcement_base_cost(a);
        let extra = Self::announcement_optional_reduction(a).saturating_add(discount);
        let x = a.item.x.unwrap_or(0);
        let total = if source.card.has_target_cost_modifier() {
            let plan = if a.plan == TargetPlan::NONE {
                self.target_spec(&a.item)
            } else {
                a.plan
            };
            self.target_proposal_total(a, base, plan, None, false, extra)
        } else {
            self.scalar_x_total_with_symbols(
                a.item.controller,
                source.id,
                base,
                x,
                source.card,
                a.payment_x_symbols(),
                &a.item.targets,
                extra,
            )
        };
        let Some(total) = total else {
            return false;
        };
        self.harmonize_proposal_fundable(a, object, total)
    }

    pub(super) fn visit_harmonize_actions(&self, emit: &mut impl FnMut(Action) -> bool) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        if self.harmonize_choice_fundable(a, None)
            && emit(Action::ChooseHarmonizer { object: None })
        {
            return true;
        }
        for id in 0..self.state.objects.len() {
            let reference = self.object_ref(id as CardId);
            if self.harmonize_choice_fundable(a, Some(reference))
                && emit(Action::ChooseHarmonizer {
                    object: Some(reference),
                })
            {
                return true;
            }
        }
        false
    }

    pub(super) fn choose_harmonizer(&mut self, object: Option<ObjectRef>) {
        let definition = self
            .state
            .announcing
            .as_ref()
            .or_rollback("active announcement")
            .item
            .source
            .or_rollback("cast announcement has source")
            .card;
        let can_improvise = improvise::potential(self, definition);
        let a = self.state.active_announcement_mut();
        a.harmonizer = Some(object);
        if let Some(reference) = object {
            a.add_cast_cost_clause(CastCostClause::Harmonize(reference));
            a.initialize_cast_costs(can_improvise);
        }
        self.continue_announcement_choices(false);
    }
}
