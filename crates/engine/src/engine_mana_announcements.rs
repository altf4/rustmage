//! Cold nested mana payment frames. Production and delayed registrations resolve
//! immediately. Reflexive triggers wait for priority after the enclosing payment.
use super::*;
use crate::cards::ManaFollowup;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ManaAnnouncement {
    pub announcement: Announcement,
    pub pending: Pending,
    pub(super) quality: Option<(ObjectRef, mana_lots::Quality)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ManaAnnouncementView {
    pub item: SpellView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library_top_cast_permission: Option<LibraryTopCastPermission>,
    pub group: Option<u16>,
    pub cost: Option<ManaCost>,
    pub counters: Option<Counters>,
    pub payment: Option<Mana>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn suspend_mana_announcement(&mut self) {
        let Some(announcement) = self.state.announcing.take() else {
            return;
        };
        assert!(matches!(
            self.state.pending,
            Pending::PayCosts { .. } | Pending::Evidence { .. }
        ));
        let quality = self
            .state
            .mana_lots
            .as_mut()
            .and_then(|m| m.announcement_quality.take());
        let pending = self.state.pending.clone();
        let frames = self.state.mana_announcement_stack.get_or_insert_default();
        frames
            .try_reserve(1)
            .capacity("nested mana payment allocation exhausted");
        frames.push(ManaAnnouncement {
            announcement,
            pending,
            quality,
        });
    }
    pub(super) fn restore_mana_announcement(&mut self) -> bool {
        let Some(frames) = self.state.mana_announcement_stack.as_mut() else {
            return false;
        };
        let frame = frames.pop().or_rollback("nonempty mana payment stack");
        if frames.is_empty() {
            self.state.mana_announcement_stack = None;
        }
        if let Some(quality) = frame.quality {
            self.state
                .mana_lots
                .get_or_insert_default()
                .announcement_quality = Some(quality);
        }
        self.state.announcing = Some(frame.announcement);
        self.state.pending = frame.pending;
        true
    }
    pub(super) fn remove_mana_time_counter(&mut self, source: ObjectRef) -> bool {
        if !self.on_battlefield(source.card)
            || self.object_ref(source.card) != source
            || self.counter_count(source.card, CounterKind::Time) == 0
        {
            return false;
        }
        self.pay_counters(source.card, &Counters::of(CounterKind::Time, 1));
        true
    }
    pub(super) fn committed_mana_followups(&mut self, item: &SpellView) {
        self.committed_activation_observers(item);
        let Some((_, program)) = item.program() else {
            return;
        };
        let program = program
            .strip_prefix(&[Instruction::ExertCost])
            .unwrap_or(program);
        match program {
            [Instruction::AddMana(_), Instruction::Reflexive { ability }] => {
                self.queue_reflexive(item, *ability, None);
            }
            [
                Instruction::AddMana(_),
                Instruction::CopyNextInstantSorcery { ability }
                | Instruction::CopyNextSpell { ability },
            ] => {
                self.register_delayed_stack_trigger(item, *ability);
            }
            _ => {
                let (Some(source), Some(followup)) =
                    (item.source, ManaFollowup::from_program(program))
                else {
                    return;
                };
                match followup {
                    ManaFollowup::DamageController(amount) => {
                        let event = DamageEvent {
                            source: self.program_damage_source(item),
                            target: Target::Player(item.controller),
                            amount: i128::from(amount),
                            combat: false,
                            preventable: true,
                        };
                        self.begin_cast_mana_damage();
                        self.apply_mana_damage(event);
                    }
                    ManaFollowup::LoseLifeEach(amount) => {
                        self.lose_life_simultaneously_from_mana(i128::from(amount));
                    }
                    ManaFollowup::GainLife(amount) => {
                        self.record_mana_gain_followup(amount);
                        self.gain_life_from_mana_ability(item.controller, i128::from(amount));
                    }
                    ManaFollowup::GainLifeIfControlsAny { filters, amount } => {
                        use ability_world::CharacteristicWorld;
                        if self.controls_any_permanent_matching(item.controller, filters) {
                            self.record_mana_gain_followup(u16::from(amount));
                            self.gain_life_from_mana_ability(item.controller, i128::from(amount));
                        }
                    }
                    ManaFollowup::SacrificeWithoutCounter(kind) => {
                        if self.counter_count(source.id, kind) == 0
                            && self.exact_source_can_sacrifice(item)
                        {
                            // The ability itself causes this sacrifice, even inside another payment.
                            self.record_cast_mana_sacrifice();
                            self.sacrifice_batch_caused(
                                &[(item.controller, source.id)],
                                Some(item.controller),
                                false,
                            );
                        }
                    }
                    ManaFollowup::RemoveTime => {
                        if self.remove_mana_time_counter(source.object) {
                            self.record_cast_mana_time_removal(source.object);
                        }
                    }
                    ManaFollowup::Place { kind, amount } => {
                        if self.on_battlefield(source.id)
                            && self.object_ref(source.id) == source.object
                        {
                            self.effect_counter_by(
                                source.id,
                                kind,
                                u64::from(amount),
                                item.controller,
                                replacements::ResumeMode::ManaEffects,
                            );
                        }
                    }
                }
            }
        }
    }
    pub(super) fn mana_announcement_views(&self, viewer: Player) -> Vec<ManaAnnouncementView> {
        self.state
            .mana_announcement_stack
            .as_ref()
            .into_iter()
            .flat_map(|v| v.iter())
            .map(|frame| {
                let a = &frame.announcement;
                let owns = self.shares_information(viewer, a.item.controller);
                let mut item = a.item.observation_copy(self, viewer);
                if !owns {
                    item.redact_uncommitted_targets();
                }
                let goal = owns.then(|| self.funding_goal(a));
                ManaAnnouncementView {
                    item,
                    library_top_cast_permission: a.library_top_cast_permission(),
                    group: owns.then_some(a.group),
                    cost: goal.map(|g| ManaCost {
                        colored: g.required,
                        generic: g.generic,
                    }),
                    counters: owns.then(|| a.counter_payment.clone()),
                    payment: owns.then_some(a.payment).flatten(),
                }
            })
            .collect()
    }
    pub(super) fn mana_announcement_bytes(&self) -> usize {
        self.state
            .mana_announcement_stack
            .as_ref()
            .map_or(0, |frames| {
                std::mem::size_of::<Vec<ManaAnnouncement>>()
                    + frames
                        .iter()
                        .map(|f| {
                            let a = &f.announcement;
                            std::mem::size_of::<ManaAnnouncement>()
                                + f.pending.owned_bytes()
                                + a.item.owned_bytes()
                                + a.counter_payment.owned_bytes()
                                + a.foretold_face.as_ref().map_or(0, |cost| cost.bytes())
                                + a.spell_order_costs
                                    .as_deref()
                                    .map_or(0, std::mem::size_of_val)
                                + a.mana_output.as_ref().map_or(0, |o| o.bytes())
                                + a.activation_choice.as_ref().map_or(0, |_| {
                                    std::mem::size_of::<targeting::ActivationCostChoice>()
                                })
                                + a.limited_cast_permission
                                    .as_ref()
                                    .map_or(0, |_| std::mem::size_of::<LimitedCastPermission>())
                                + casualty::bytes(&a.casualty)
                                + conspire::bytes(&a.conspire)
                                + a.cast_costs.as_ref().map_or(0, |c| c.bytes())
                                + a.defiler_selection.as_ref().map_or(0, |cost| cost.bytes())
                                + a.convoke.as_ref().map_or(0, |v| v.bytes())
                                + a.activation_reductions.as_ref().map_or(0, |v| v.bytes())
                                + a.evidence.as_ref().map_or(0, |v| v.bytes())
                                + a.forage.as_ref().map_or(0, |v| v.bytes())
                                + a.additional_group.as_ref().map_or(0, |v| {
                                    std::mem::size_of::<Vec<ObjectRef>>()
                                        + v.len() * std::mem::size_of::<ObjectRef>()
                                })
                                + a.creature_counter_cost.as_ref().map_or(0, |v| {
                                    std::mem::size_of::<Vec<(ObjectRef, CounterKind)>>()
                                        + v.len() * std::mem::size_of::<(ObjectRef, CounterKind)>()
                                })
                        })
                        .sum::<usize>()
            })
    }
}

/// An activated instance, independent of its mutable characteristics or costs.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ManaActivationKey {
    pub source: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    pub borrowed_slot: Option<u64>,
    pub self_grant: Option<u64>,
    pub source_origin: Option<u64>,
    pub grant: Option<(ObjectRef, Card, Option<u64>)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn began_artifact_activation(&self) -> bool {
        !self.is_copy
            && matches!(self.kind, StackKind::ActivatedAbility { .. })
            && self.activation_began_as_artifact
    }

    pub(super) fn mana_activation_key(&self) -> Option<ManaActivationKey> {
        let StackKind::ActivatedAbility { ability } = self.kind else {
            return None;
        };
        let source = self.source?;
        Some(ManaActivationKey {
            source: source.object,
            definition: source.card,
            ability,
            borrowed_slot: self.borrowed_slot,
            self_grant: self
                .self_granted_activation
                .as_ref()
                .map(|row| row.grant_timestamp),
            source_origin: self.source_ability_origin,
            grant: self
                .attachment_trigger
                .as_ref()
                .map(|row| (row.grantor, row.granting_card, row.origin)),
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn active_mana_activation_keys(&self) -> Vec<ManaActivationKey> {
        self.state
            .announcing
            .iter()
            .chain(
                self.state
                    .mana_announcement_stack
                    .iter()
                    .flat_map(|rows| rows.iter().map(|row| &row.announcement)),
            )
            .filter(|row| row.production.is_some())
            .filter_map(|row| row.item.mana_activation_key())
            .collect()
    }
}
