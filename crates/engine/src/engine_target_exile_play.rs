//! Exact-object target exile and independent owner/controller play permissions.
use super::*;
use std::num::NonZeroU32;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) enum Beneficiary {
    Controller,
    OwnerFreeCast,
    Owner {
        opponent_surcharge: Option<NonZeroU32>,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn airbend_targets(&mut self, item: &SpellView) {
        let ids: Vec<_> = item
            .targets
            .iter()
            .copied()
            .filter(|&t| self.same_target_object(t))
            .filter_map(|t| match t.target {
                Target::Card(id) | Target::Spell(id) => Some(id),
                Target::Stack(_) => self
                    .bound_stack_item(&t)
                    .filter(|victim| victim.kind == StackKind::Spell)
                    .and_then(|victim| victim.source.map(|source| source.id)),
                _ => None,
            })
            .collect();
        self.airbend_objects(item.controller, &ids);
    }
    pub(super) fn airbend_objects(&mut self, actor: Player, ids: &[CardId]) {
        let events = self.move_objects_raw(ids, Zone::Exile);
        for event in &events {
            if event.moved
                && event.destination == Zone::Exile
                && !event.before.is_token()
                && !self.state.objects[event.after.card as usize].is_spell_copy()
            {
                for exiled in event.objects_after() {
                    self.grant_airbend_permission(event.before.owner, exiled);
                }
            }
        }
        self.finish_zone_events(&events, &[]);
        if events
            .iter()
            .any(|event| event.moved && event.destination == Zone::Exile)
        {
            self.record_bend(actor, bending::BendKind::Air);
        }
    }

    /// Airbend the current creature set as one simultaneous zone-change batch.
    /// The exception is an exact incarnation, never a reused card ID.
    pub(super) fn airbend_other_creatures(&mut self, actor: Player, exception: Option<ObjectRef>) {
        let ids: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.state.objects[id as usize].zone == Zone::Battlefield
                    && self.current_kinds(id) & 1 != 0
                    && exception != Some(self.object_ref(id))
            })
            .collect();
        self.airbend_objects(actor, &ids);
    }

    pub(super) fn exile_targets_play(
        &mut self,
        item: &SpellView,
        expiry: ExilePlayExpiry,
        beneficiary: Beneficiary,
        include_top: bool,
    ) {
        let mut ids: Vec<_> = item
            .targets
            .iter()
            .filter(|&&t| self.same_target_object(t))
            .filter_map(|t| {
                if let Target::Card(id) = t.target {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
        if include_top && let Some(top) = self.top_library_card(item.controller) {
            ids.push(top);
        }
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let moved = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .count();
        self.state.active_resolution_mut().moved_count =
            Some(u64::try_from(moved).capacity("exiled card count exhausted"));
        for event in &events {
            if event.moved
                && event.destination == Zone::Exile
                && !event.before.is_token()
                && !self.state.objects[event.after.card as usize].is_spell_copy()
            {
                for exiled in event.objects_after() {
                    let (player, surcharge) = match beneficiary {
                        Beneficiary::Controller => (item.controller, None),
                        Beneficiary::OwnerFreeCast => {
                            let owner = self.state.objects[exiled.card as usize].owner;
                            self.grant_exile_free_permission(owner, exiled);
                            continue;
                        }
                        Beneficiary::Owner { opponent_surcharge } => {
                            let owner = self.state.objects[exiled.card as usize].owner;
                            (
                                owner,
                                opponent_surcharge.filter(|_| owner != item.controller),
                            )
                        }
                    };
                    if let Some(permission) =
                        self.grant_exile_play_permission_with_expiry(player, exiled, None, expiry)
                    {
                        permission.play_surcharge = surcharge;
                    }
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }
}
