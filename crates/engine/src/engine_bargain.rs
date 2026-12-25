//! Optional exact bargain resource declaration. Funding is pure and reserves the
//! selected permanent against sacrifice-producing mana abilities.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) const COST: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Sacrifice,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 0,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: true,
        subtype: None,
    },
};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn bargain_cost_fundable(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        sacrifice: Option<ObjectRef>,
    ) -> bool {
        if let Some(object) = sacrifice
            && !self.additional_candidate(COST, actor, self.object_ref(card), object)
        {
            return false;
        }
        let definition = self.effective_spell_card(card);
        let discount = if sacrifice.is_some() {
            definition.bargain_reduction()
        } else {
            0
        };
        let Some(cost) = self.spell_total_with_reductions(
            actor,
            card,
            cost,
            definition,
            definition.fixed_mana_value(),
            0,
            ManaCost {
                colored: [0; 6],
                generic: discount,
            },
            0,
        ) else {
            return false;
        };
        self.can_fund_for(
            FundingGoal {
                actor,
                required: cost.colored,
                generic: cost.generic,
                source: None,
                reserve: sacrifice.map(|r| (r, COST)),
            },
            self.spell_mana_purpose_for_card(actor, card, self.effective_spell_card(card)),
        )
    }
    pub(super) fn initial_bargain_fundable(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
    ) -> bool {
        self.bargain_cost_fundable(actor, card, cost, None)
            || self
                .bargain_witness(actor, self.object_ref(card))
                .is_some_and(|object| self.bargain_cost_fundable(actor, card, cost, Some(object)))
    }
    /// Select one legal material before pricing the spell. Prefer objects
    /// which do not themselves have printed mana abilities.
    pub(super) fn bargain_witness(&self, actor: Player, source: ObjectRef) -> Option<ObjectRef> {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.controller == actor && o.zone == Zone::Battlefield)
            .filter_map(|(id, o)| {
                let r = self.object_ref(id as CardId);
                self.additional_candidate(COST, actor, source, r)
                    .then_some((r, o.card))
            })
            .min_by_key(|(_, card)| {
                card.activations()
                    .iter()
                    .any(|a| a.mana_production().is_some())
            })
            .map(|(r, _)| r)
    }
    pub(super) fn visit_bargain_choices(
        &self,
        a: &Announcement,
        mut emit: impl FnMut(Option<ObjectRef>) -> bool,
    ) -> bool {
        std::iter::once(None)
            .chain((0..self.state.objects.len()).map(|id| Some(self.object_ref(id as CardId))))
            .any(|sacrifice| self.bargain_choice_fundable(a, sacrifice) && emit(sacrifice))
    }

    pub(super) fn bargain_choice_fundable(
        &self,
        a: &Announcement,
        sacrifice: Option<ObjectRef>,
    ) -> bool {
        let Some(source) = a.item.source else {
            return false;
        };
        let changes_targets = source.card.bargain_targets().is_some();
        if changes_targets
            || a.source_mana_alternative().is_some()
            || self.item_has_defiler_offer(&a.item)
            || a.has_ordered_origin_payment()
            || a.has_ordered_life_cost()
            || self.announcement_requires_target_payment(a)
            || a.item.cast.is_some_and(|cast| cast.method.is_harmonize())
            || source.card.behold_cast().is_some()
        {
            if sacrifice.is_some_and(|object| {
                !self.additional_candidate(COST, a.item.controller, source.object, object)
            }) {
                return false;
            }
            let mut proposal = a.clone();
            match proposal.item.cast.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .bargain = Some(sacrifice.is_some());
            proposal.additional = sacrifice;
            if changes_targets {
                proposal.plan = self.target_spec(&proposal.item);
                // Targets are declared before the reserved permanent is sacrificed.
                if !self.cast_definition_targets_available(
                    proposal.plan,
                    proposal.item.controller,
                    source.object,
                    source.card,
                ) {
                    return false;
                }
            }
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        a.cost_options()
            .any(|cost| self.bargain_cost_fundable(a.item.controller, source.id, cost, sacrifice))
    }

    pub(super) fn choose_bargain(&mut self, sacrifice: Option<ObjectRef>) {
        let a = self.state.active_announcement_mut();
        a.item.cast.as_mut().or_rollback("cast record").bargain = Some(sacrifice.is_some());
        a.additional = sacrifice;
        if a.item
            .source
            .or_rollback("object source")
            .card
            .bargain_targets()
            .is_some()
        {
            let item = a.item.clone();
            let plan = self.target_spec(&item);
            self.state.active_announcement_mut().plan = plan;
        }
        self.continue_announcement_choices(false);
    }
}
