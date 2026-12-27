//! Declared, ordered behold costs share the ordinary casting payment context.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct BeholdCostView {
    pub subtype: &'static str,
    pub candidates: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn needs_behold_type(&self) -> bool {
        self.item.kind == StackKind::Spell
            && self.item.cast.is_some_and(|c| !c.behold_type_declared)
            && self
                .item
                .source
                .and_then(|s| s.card.additional_cost())
                .is_some_and(|s| matches!(s.kind, EffectChoiceKind::OptionalBeholdType(_)))
    }
    pub(super) fn needs_behold(&self) -> bool {
        self.pay_window
            && self.item.kind == StackKind::Spell
            && match self.item.source {
                Some(value) => value,
                None => return false,
            }
            .card
            .behold_cast()
            .is_some()
            && self.item.cast.is_some_and(|cast| cast.beheld.is_none())
    }
    pub(super) fn behold_decline_generic(&self) -> u32 {
        self.item
            .cast
            .filter(|cast| cast.beheld == Some(false))
            .and_then(|_| self.item.source?.card.behold_cast())
            .map_or(0, |spec| spec.decline_generic)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Count available witnesses once across the controller's hand and
    /// battlefield. Only a type with enough distinct present witnesses
    /// warrants a complete cost check. Do not speculate about future entries.
    pub(super) fn visit_behold_types(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let wanted = match proposed {
            Some(Action::ChooseBeholdType { creature_type }) => Some(*creature_type),
            Some(_) => return false,
            None => None,
        };
        let mut offer = |creature_type| {
            wanted.is_none_or(|kind| kind == creature_type)
                && self.behold_type_fundable(creature_type)
                && emit(Action::ChooseBeholdType { creature_type })
        };
        if offer(None) {
            return true;
        }
        if wanted == Some(None) {
            return false;
        }
        let item = &match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .item;
        let Some(source) = item.source else {
            return false;
        };
        let EffectChoiceKind::OptionalBeholdType(amount) = match source.card.additional_cost() {
            Some(value) => value,
            None => return false,
        }
        .kind
        else {
            unreachable!("behold type payment")
        };
        let mut counts = legality_work::table(0usize, crate::CREATURE_TYPES.len());
        for (i, object) in self.state.objects.iter().enumerate() {
            if (object.zone == Zone::Hand && object.owner == item.controller
                || object.zone == Zone::Battlefield && object.controller == item.controller)
                && self.object_ref(i as CardId) != source.object
            {
                for kind in self
                    .granted_subtypes(i as CardId)
                    .creature_type_set(object.card)
                    .indices()
                {
                    counts[kind] += 1;
                }
            }
        }
        crate::CREATURE_TYPES.iter().zip(counts).any(|(name, n)| {
            n >= usize::from(amount)
                && offer(Some(
                    crate::cards::CreatureType::from_name(name).or_rollback("visit behold types"),
                ))
        })
    }

    pub(super) fn behold_type_fundable(&self, kind: Option<crate::cards::CreatureType>) -> bool {
        let mut a = match self.state.announcing.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .clone();
        let Some(cast) = a.item.cast.as_mut() else {
            return false;
        };
        cast.beheld_type = kind;
        cast.behold_type_declared = true;
        a.cost_options()
            .any(|cost| self.behold_announcement_fundable(&a, cost))
    }
    pub(super) fn choose_behold_type(&mut self, kind: Option<crate::cards::CreatureType>) {
        let cast = self
            .state
            .announcing
            .as_mut()
            .or_rollback("active announcement")
            .item
            .cast
            .as_mut()
            .or_rollback("cast record");
        cast.beheld_type = kind;
        cast.behold_type_declared = true;
        self.continue_announcement_choices(false);
    }
    pub(super) fn behold_announcement_fundable(&self, a: &Announcement, cost: ManaCost) -> bool {
        if self.announcement_requires_target_payment(a) {
            return self.target_payment_announcement_fundable(a, cost);
        }
        if a.item.mode.is_none()
            && let Some(modes) = a.item.modes()
        {
            return modes.iter().enumerate().any(|(index, mode)| {
                if !self.item_mode_eligible(&a.item, index) {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.item.mode = Some(u16::try_from(index).capacity("mode index"));
                proposal.plan = mode.targets;
                self.price_behold_mode(&proposal, cost)
            });
        }
        self.price_behold_mode(a, cost)
    }
    fn price_behold_mode(&self, a: &Announcement, cost: ManaCost) -> bool {
        let mut proposal = a.clone();
        if a.needs_bargain() {
            let Some(source) = a.item.source else {
                return false;
            };
            let sacrifice = (source.card.bargain_reduction() != 0)
                .then(|| self.bargain_witness(a.item.controller, source.object))
                .flatten();
            match proposal.item.cast.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .bargain = Some(sacrifice.is_some());
            proposal.additional = sacrifice;
        }
        if a.has_ordered_origin_payment() && a.needs_evidence() {
            match proposal.item.cast.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .evidence = Some(false);
        }
        proposal.cost = Some(cost);
        proposal
            .undeclared_forage_fundable(|declared| self.price_behold_cost(declared.clone()))
            .unwrap_or_else(|| self.price_behold_cost(proposal))
    }
    fn price_behold_cost(&self, mut proposal: Announcement) -> bool {
        proposal.cast_costs.get_or_insert_with(Default::default);
        proposal.initialize_cast_costs(convoke::item_cost_potential(self, &proposal.item));
        let plan = if proposal.plan == TargetPlan::NONE {
            self.target_spec(&proposal.item)
        } else {
            proposal.plan
        };
        let Some(total) = self.target_proposal_total(
            &proposal,
            Self::announcement_base_cost(&proposal),
            plan,
            None,
            false,
            Self::announcement_optional_reduction(&proposal),
        ) else {
            return false;
        };
        // This shared proposal funder installs the same complete cost context;
        // no Harmonize reduction is applied when its selected object is absent.
        self.harmonize_proposal_fundable(&proposal, None, total)
    }
    pub(super) fn behold_timing_required(&self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        item.kind == StackKind::Spell
            && source
                .card
                .behold_cast()
                .is_some_and(|spec| spec.grants_flash)
            && self.state.resolving.is_none()
            && !item
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Sneak || cast.flash_surcharge)
            && !source.card.is_instant()
            && !source.card.info().keywords.contains(Keywords::FLASH)
            && !self.cast_timing_granted_with_types(
                item.controller,
                source.object,
                source.card,
                self.cast_added_creature_types(source.object),
            )
            && !(self.state.active == item.controller
                && matches!(self.state.step, Step::Main1 | Step::Main2)
                && self.state.stack.is_empty())
    }
    pub(super) fn behold_intent_fundable(&self, a: &Announcement, pay: bool) -> bool {
        if !pay && a.behold_required {
            return false;
        }
        let mut proposal = a.clone();
        match proposal.item.cast.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .beheld = Some(pay);
        // Intent precedes the mana equivalent; preview all permitted equivalents.
        proposal.cost = None;
        proposal.initialize_cast_costs(convoke::item_cost_potential(self, &proposal.item));
        proposal
            .cost_options()
            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }
    pub(super) fn choose_cast_behold(&mut self, pay: bool) {
        self.state
            .active_announcement_mut()
            .item
            .cast
            .as_mut()
            .or_rollback("cast record")
            .beheld = Some(pay);
        self.continue_announcement_choices(false);
    }
    fn behold_cost_requirement(&self) -> (&'static str, bool) {
        let a = self.state.active_announcement();
        let costs = a.cast_costs.as_ref().or_rollback("declared costs");
        match costs.clauses[usize::from(costs.active.or_rollback("active"))].clause {
            CastCostClause::Behold(subtype) => (subtype, true),
            CastCostClause::RevealHandSubtype(subtype) => (subtype, false),
            _ => unreachable!("active behold cost"),
        }
    }
    pub(super) fn behold_cost_candidates(&self, proposed: Option<&Action>) -> Vec<ObjectRef> {
        let requested = match proposed {
            Some(Action::ChooseBeholdCost { object }) => Some(*object),
            Some(_) => return Vec::new(),
            None => None,
        };
        let a = self.state.active_announcement();
        let (subtype, allow_battlefield) = self.behold_cost_requirement();
        let mut candidates = Vec::new();
        hand_choices::visit_subtype_witnesses(
            self,
            a.item.controller,
            subtype,
            &[a.item.source.or_rollback("object source").object],
            allow_battlefield,
            requested,
            |object| {
                candidates.push(object);
                false
            },
        );
        candidates
    }
    pub(super) fn behold_cost_view(
        &self,
        viewer: Player,
        rows: &[Action],
    ) -> Option<BeholdCostView> {
        let Pending::BeholdCost { player } = self.state.pending else {
            return None;
        };
        self.shares_information(viewer, player)
            .then(|| BeholdCostView {
                subtype: self.behold_cost_requirement().0,
                candidates: Self::listed_objects(rows),
            })
    }
    pub(super) fn pay_behold_cost(&mut self, object: ObjectRef) {
        if self.state.objects[object.card as usize].zone == Zone::Hand {
            self.remember_public_hand(object);
        }
        let power_event = self
            .state
            .announcing
            .as_ref()
            .or_rollback("active announcement")
            .item
            .uses_chosen_cost_power()
            .then(|| self.chosen_cost_power_event(object));
        let a = self.state.active_announcement_mut();
        if let Some(event) = power_event {
            a.item.set_event_object(event);
        }
        let costs = a.cast_costs.as_mut().or_rollback("declared costs");
        let index = usize::from(costs.active.take().or_rollback("active"));
        costs.clauses[index].paid = true;
        self.finish_announcement();
    }
}
