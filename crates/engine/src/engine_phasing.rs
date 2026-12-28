//! CR 702.26: phasing changes a permanent's status, never its incarnation.
use super::source_linked_effects::{self, SourceLinkedEffectKind};
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PhaseInHold {
    recipients: legality_work::Rows<ObjectRef>,
    controller: Player,
    created_on_turn: u32,
}

impl PhaseInHold {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.recipients.len() * std::mem::size_of::<ObjectRef>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Phase out one simultaneous group. Attached permanents phase out
    /// indirectly even when they also match the direct effect.
    pub(super) fn phase_out_batch(&mut self, direct: &[CardId]) {
        if direct.is_empty() {
            return;
        }
        let len = self.state.objects.len();
        let mut affected = legality_work::table(false, len);
        let mut indirect = legality_work::table(false, len);
        for &id in direct {
            if self.on_battlefield(id) {
                affected[id as usize] = true;
            }
        }
        // Attachment chains are short; this only scans after a phasing event.
        let mut changed = true;
        while changed {
            changed = false;
            for (index, object) in self.state.objects.iter().enumerate() {
                if object.zone != Zone::Battlefield {
                    continue;
                }
                let Some(host) = object.attached_to else {
                    continue;
                };
                if !affected.get(host.card as usize).copied().unwrap_or(false)
                    || self.object_ref(host.card) != host
                {
                    continue;
                }
                if !affected[index] {
                    affected[index] = true;
                    changed = true;
                }
                indirect[index] = true;
            }
        }
        if !affected.iter().any(|&value| value) {
            return;
        }
        let before: Vec<_> = affected
            .iter()
            .enumerate()
            .filter(|row| *row.1)
            .map(|(id, _)| self.object_view(id as CardId))
            .collect();
        let phased = before.iter().collect::<Vec<_>>();
        self.capture_phased_object_facts(&phased);
        self.capture_phased_copy_recipes(&phased);
        if !next_entry_copies::rows(self).is_empty() {
            for &view in &phased {
                self.capture_next_entry_copy_departure(view);
            }
        }
        self.capture_source_quantities(&before);
        for source in &before {
            self.capture_stat_subject_battlefield_power(source);
            self.capture_waiting_source_types(source, true);
        }
        let control_watch = self.freeze_control_watch();
        let phased_defenders: Vec<_> = affected
            .iter()
            .enumerate()
            .filter(|row| *row.1)
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        // CR 702.26f ends durations that require the phased source to exist.
        self.forget_phased_source_effects(&phased_defenders);
        self.expire_source_control_grants(&phased_defenders);
        self.end_controlled_exile_allowances(&phased_defenders);
        self.end_waiting_source_control(&phased_defenders, None);
        self.end_phased_source_animations(&phased_defenders);
        self.end_linked_hand_size_effects(&phased_defenders);
        for (index, object) in self.state.objects.iter_mut().enumerate() {
            if affected[index] {
                object.zone = Zone::PhasedOut;
                object.phased_out_under = Some(object.controller);
                object.phased_out_indirectly = indirect[index];
            }
        }
        // The same creatures cease to be combatants without leaving the
        // battlefield or firing any departure/attachment triggers.
        self.state
            .attackers
            .retain(|row| !affected[row.card as usize]);
        self.state.blocking.retain(|&id| !affected[id as usize]);
        self.state.blocks.retain(|&(blocker, attacker)| {
            !affected[blocker as usize] && !affected[attacker as usize]
        });
        self.state
            .selected_attackers
            .retain(|row| !affected[row.card as usize]);
        for attack in self
            .state
            .attackers
            .iter_mut()
            .chain(&mut self.state.selected_attackers)
        {
            if matches!(attack.defender, Some(CombatDefender::Planeswalker(r) | CombatDefender::Battle(r)) if phased_defenders.contains(&r))
            {
                attack.defender = None;
            }
        }
        self.state.selected_blocks.retain(|&(blocker, attacker)| {
            !affected[blocker as usize] && !affected[attacker as usize]
        });
        self.state
            .first_strikers
            .retain(|&id| !affected[id as usize]);
        self.suspend_phased_attachment_copies(&affected);
        // Source-bound copy effects cannot resume after their phased-out source
        // ceased to exist for the duration condition (CR 702.26f).
        self.prune_source_bound_copies();
        // Phased control sources cease to apply in layer two immediately,
        // although neither they nor their attachments change zones.
        self.refresh_controllers_after(Some(control_watch));
    }

    /// A typed mass effect such as The City's chapter I uses live types at
    /// resolution and phases the selected permanents simultaneously.
    pub(super) fn phase_out_all(&mut self, kinds: u16) {
        let direct: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| self.on_battlefield(id) && self.current_kinds(id) & kinds != 0)
            .collect();
        self.phase_out_batch(&direct);
    }

    pub(super) fn finish_phase_out_selection(&mut self) {
        let resolving = self.state.active_resolution_mut();
        let choice = resolving.choice.take().or_rollback("pending choice");
        let player = resolving.item.controller;
        let direct: Vec<_> = choice.selected[player.index()]
            .iter()
            .copied()
            .filter(|reference| self.object_ref(reference.card) == *reference)
            .map(|reference| reference.card)
            .collect();
        self.phase_out_batch(&direct);
    }

    pub(super) fn phase_out_target_while_source_controlled(&mut self, item: &SpellView) {
        let direct = self.keyword_subjects(item, Subject::Targets);
        assert!(
            direct.len() <= 1,
            "phase-in prohibition requires a single target"
        );
        // Record the duration while the recipient still exists. Even if the
        // source cannot establish the duration, the target still phases out.
        self.resolve_source_linked_effect(item, SourceLinkedEffectKind::PreventPhaseIn);
        self.phase_out_batch(&direct);
    }

    pub(super) fn phase_out_target_player_creatures_until_next_turn_end(
        &mut self,
        item: &SpellView,
    ) {
        let Some(player) = self.program_players(PlayerSet::Targeted, item).next() else {
            return;
        };
        let direct: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && self.is_creature(*id as CardId)
            })
            .map(|(id, _)| id as CardId)
            .collect();
        if direct.is_empty() {
            return;
        }
        let hold = PhaseInHold {
            recipients: direct.iter().map(|&id| self.object_ref(id)).collect(),
            controller: item.controller,
            created_on_turn: self.state.turn,
        };
        self.state
            .roles
            .get_or_insert_default()
            .phase_in_holds
            .get_or_insert_default()
            .push(hold);
        self.phase_out_batch(&direct);
    }

    pub(super) fn expire_phase_in_holds_at_cleanup(&mut self) {
        let Some(roles) = &mut self.state.roles else {
            return;
        };
        if let Some(holds) = &mut roles.phase_in_holds {
            let active = self.state.active;
            let turn = self.state.turn;
            holds.retain(|row| row.controller != active || row.created_on_turn == turn);
            if holds.is_empty() {
                roles.phase_in_holds = None;
            }
        }
    }

    fn phase_in_prohibited_for(&self, recipient: ObjectRef) -> bool {
        self.state.roles.as_ref().is_some_and(|roles| {
            roles.phase_in_holds.as_ref().is_some_and(|holds| {
                holds
                    .iter()
                    .any(|hold| hold.recipients.contains(&recipient))
            }) || roles.source_linked_effects.iter().any(|row| {
                row.kind == SourceLinkedEffectKind::PreventPhaseIn
                    && row.recipient == recipient
                    && source_linked_effects::active(self, row)
            })
        })
    }

    fn phase_in_prohibited(&self) -> bool {
        self.state.static_sources.iter().copied().any(|id| {
            self.on_battlefield(id)
                && self.state.objects[id as usize]
                    .card
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(fragment, StaticAbilityFragment::PermanentsCantPhaseIn)
                        })
                    })
                && self.continuous_fragment_available(id, |fragment| {
                    matches!(fragment, StaticAbilityFragment::PermanentsCantPhaseIn)
                })
        })
    }

    /// CR 502.1: run before that player's ordinary untaps. A phased-out
    /// attachment returns with its host, independent of its own controller.
    pub(super) fn phase_in_for_untap(&mut self, active: Player) {
        // Ordinary games never allocate phasing scratch state at turn start.
        if !self
            .state
            .objects
            .iter()
            .any(|object| object.zone == Zone::PhasedOut)
        {
            return;
        }
        if self.phase_in_prohibited() {
            return;
        }
        let len = self.state.objects.len();
        let mut returning = legality_work::table(false, len);
        for (id, object) in self.state.objects.iter().enumerate() {
            returning[id] = object.zone == Zone::PhasedOut
                && !object.phased_out_indirectly
                && object.phased_out_under == Some(active)
                && !self.phase_in_prohibited_for(self.object_ref(id as CardId));
        }
        let mut changed = true;
        while changed {
            changed = false;
            for (id, object) in self.state.objects.iter().enumerate() {
                if object.zone != Zone::PhasedOut || !object.phased_out_indirectly || returning[id]
                {
                    continue;
                }
                let Some(host) = object.attached_to else {
                    continue;
                };
                if returning.get(host.card as usize).copied().unwrap_or(false)
                    && self.object_ref(host.card) == host
                {
                    returning[id] = true;
                    changed = true;
                }
            }
        }
        let stale_direct_attachments: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                if !returning[id] || object.phased_out_indirectly {
                    return None;
                }
                let host = object.attached_to?;
                let same_battlefield_incarnation = self
                    .state
                    .objects
                    .get(host.card as usize)
                    .is_some_and(|recipient| {
                        matches!(recipient.zone, Zone::Battlefield | Zone::PhasedOut)
                            && recipient.generation == host.generation
                    });
                (!same_battlefield_incarnation).then(|| self.object_ref(id as CardId))
            })
            .collect();
        for (id, object) in self.state.objects.iter_mut().enumerate() {
            if returning[id] {
                object.zone = Zone::Battlefield;
                object.phased_out_under = None;
                object.phased_out_indirectly = false;
                if object.controller == active {
                    object.summoning_sick = false;
                }
            }
        }
        // CR 702.26i/j: a directly phased attachment whose old host left the
        // battlefield returns unattached, without an attachment event.
        for attachment in stale_direct_attachments {
            self.unattach(attachment);
        }
        if returning.iter().any(|&value| value) {
            self.resume_phased_attachment_copies();
            // Duration-based control effects may have expired while their
            // recipient was treated as nonexistent.
            self.refresh_controllers_after(None);
        }
    }
}
