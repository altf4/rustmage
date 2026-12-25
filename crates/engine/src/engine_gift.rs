//! Non-targeted Gift declarations and exact owned cast/entry provenance.
use super::*;
use crate::cards::GiftKind;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GiftDeclaration {
    Declined,
    Promised { beneficiary: Player },
}

/// A paid promise belongs to this cast and its actual public entry, not a CardId.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GiftContext {
    pub source: ObjectRef,
    pub caster: Player,
    pub beneficiary: Player,
    pub kind: GiftKind,
    pub entry: Option<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn gift_context(&self) -> Option<GiftContext> {
        if let Some(context) = &self.gift {
            return Some(**context);
        }
        let Some(GiftDeclaration::Promised { beneficiary }) = self.cast?.gift else {
            return None;
        };
        let source = self.source?;
        Some(GiftContext {
            source: source.object,
            caster: self.controller,
            beneficiary,
            kind: source.card.gift()?.kind,
            entry: None,
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn return_targeted_spells_to_hand(&mut self, item: &SpellView) {
        for bound in &item.targets {
            if let Some(victim) = self.bound_stack_item(bound).cloned() {
                // A return is not a counter; uncounterable spells remain valid.
                if victim
                    .cast
                    .is_some_and(|c| matches!(c.face, CastFace::Adventure | CastFace::Omen))
                {
                    self.move_adventure_spell(&victim, Zone::Hand);
                } else {
                    if let Some(source) = victim.source {
                        self.move_object(source.id, Zone::Hand);
                    }
                }
            }
        }
    }
    pub(super) fn give_gift(&mut self, item: &SpellView) {
        let Some(context) = item.gift_context() else {
            return;
        };
        // Giving the gift is a resolution event even if the payload is replaced
        // or the beneficiary cannot receive it (CR 702.174c).
        let givers: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && self.has_trigger(*id as CardId, |ability| {
                        ability.condition.event() == TriggerCondition::GiftGiven
                    })
            })
            .map(|(id, _)| id as CardId)
            .collect();
        for id in givers {
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::GiftGiven {
                    self.queue_trigger(&source, index);
                }
            }
        }
        match context.kind {
            GiftKind::Card => self.draw_many(context.beneficiary, 1),
            GiftKind::Food | GiftKind::Treasure | GiftKind::TappedFish => {
                let spec = item
                    .source
                    .or_rollback("gift spell has source")
                    .card
                    .gift()
                    .or_rollback("complete Gift recipe");
                self.create_tokens(
                    context.beneficiary,
                    spec.token.or_rollback("Gift token factory"),
                    1,
                    context.kind == GiftKind::TappedFish,
                );
            }
        }
    }
    pub(super) fn gift_choice_fundable(
        &self,
        announcement: &Announcement,
        beneficiary: Option<Player>,
    ) -> bool {
        if beneficiary == Some(announcement.item.controller) {
            return false;
        }
        let mut proposal = announcement.clone();
        match proposal.item.cast.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .gift = Some(match beneficiary {
            None => GiftDeclaration::Declined,
            Some(beneficiary) => GiftDeclaration::Promised { beneficiary },
        });
        let plan = self.target_spec(&proposal.item);
        proposal.plan = plan;
        if !self.targets_available(
            plan,
            proposal.item.controller,
            proposal.item.target_source(),
        ) {
            return false;
        }
        if self.item_has_defiler_offer(&proposal.item) {
            return proposal
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(&proposal, cost));
        }
        self.announcement_target_fundable(&proposal, Some(plan), None, None, None, false)
    }

    pub(super) fn choose_gift(&mut self, beneficiary: Option<Player>) {
        let announcement = self.state.active_announcement_mut();
        announcement
            .item
            .cast
            .as_mut()
            .or_rollback("cast record")
            .gift = Some(match beneficiary {
            None => GiftDeclaration::Declined,
            Some(beneficiary) => GiftDeclaration::Promised { beneficiary },
        });
        // Declaration precedes targets: select the entire promised/declined plan.
        announcement.plan = announcement
            .item
            .program()
            .map_or(TargetPlan::NONE, |p| p.0);
        announcement.group = 0;
        self.continue_announcement_choices(false);
    }
}
