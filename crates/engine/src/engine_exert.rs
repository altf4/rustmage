//! Exact-incarnation exert costs and next-untap obligations (CR701.43).
use super::ability_world::CharacteristicWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExertionView {
    pub object: ObjectRef,
    /// The player who exerted it, independent of subsequent control changes.
    pub player: Player,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<ExertionView>>;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<ExertionView>>() + rows.len() * std::mem::size_of::<ExertionView>()
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exert_source(&mut self, object: ObjectRef, player: Player) {
        let observers = self.exert_observers(player);
        self.commit_exertion(object, player, &observers);
    }

    pub(super) fn exert_observers(&self, player: Player) -> Vec<(ObjectView, usize)> {
        let observes = |ability: &crate::cards::TriggeredAbility| {
            !ability.condition.is_granted()
                && ability.condition.event() == crate::cards::TriggerCondition::CreatureExertedByYou
        };
        ability_evaluation::during_visit(self, || {
            let mut observers = Vec::new();
            for &id in &self.state.attack_sources {
                if self.on_battlefield(id)
                    && self.state.objects[id as usize].controller == player
                    && self.has_trigger(id, observes)
                {
                    let source = self.object_view(id);
                    for (index, _) in source
                        .trigger_templates()
                        .filter(|(_, ability)| observes(ability))
                    {
                        observers.push((source.clone(), index));
                    }
                }
            }
            observers
        })
    }

    pub(super) fn commit_exertion(
        &mut self,
        object: ObjectRef,
        player: Player,
        observers: &[(ObjectView, usize)],
    ) {
        assert!(
            self.on_battlefield(object.card) && self.object_ref(object.card) == object,
            "exert is a cost of the exact live permanent"
        );
        self.state.objects[object.card as usize]
            .turn_history
            .record_exertion();
        let rows = self
            .state
            .exertions
            .get_or_insert_with(|| Vec::new().into());
        // Repeated exertions for the same next step overlap, not stack across
        // future turns. Keep rows canonical for deterministic observations.
        if let Err(index) =
            rows.binary_search_by_key(&(object, player), |row| (row.object, row.player))
        {
            rows.try_reserve(1).capacity("exertion capacity exhausted");
            rows.insert(index, ExertionView { object, player });
        }
        if !observers.is_empty() && self.is_creature(object.card) {
            for (source, index) in observers {
                if self.queue_trigger(source, *index) {
                    let packet = self.state.pending_trigger_mut();
                    packet.event_player = Some(player);
                    packet.refer_objects([object]);
                }
            }
        }
    }

    pub(super) fn forget_exertions(&mut self, object: ObjectRef) {
        if let Some(rows) = &mut self.state.exertions
            && rows.iter().any(|row| row.object == object)
        {
            rows.retain(|row| row.object != object);
            if rows.is_empty() {
                self.state.exertions = None;
            }
        }
    }

    pub(super) fn expire_exertions(&mut self, player: Player) {
        if let Some(rows) = &mut self.state.exertions
            && rows.iter().any(|row| row.player == player)
        {
            rows.retain(|row| row.player != player);
            if rows.is_empty() {
                self.state.exertions = None;
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttackExertSlot {
    source: ObjectView,
    line: u16,
    trigger: Option<u16>,
    due: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttackExert {
    slots: legality_work::Rows<AttackExertSlot>,
    next: usize,
}

impl AttackExert {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.slots.as_slice())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AttackExertChoiceView {
    pub attacker: ObjectRef,
    pub ability_line: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn has_attack_exert(&self, id: CardId) -> bool {
        self.state.objects[id as usize]
            .card
            .static_fragments()
            .any(|fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::AttackExert { .. }
                        | crate::cards::StaticAbilityFragment::AttackExertOncePerTurn { .. }
                )
            })
    }

    pub(super) fn begin_attack_exert(&mut self, player: Player) -> bool {
        use crate::cards::StaticAbilityFragment::{AttackExert, AttackExertOncePerTurn};
        let slots = ability_evaluation::during_visit(self, || {
            let world = self.characteristic_query();
            let mut slots = Vec::new();
            for attack in self.state.selected_attackers.iter() {
                if !self.has_attack_exert(attack.card) {
                    continue;
                }
                let source = self.object_ref(attack.card);
                let exerted = self.state.objects[attack.card as usize]
                    .turn_history
                    .exerted();
                for (index, group) in world
                    .object(attack.card)
                    .card
                    .static_ability_groups()
                    .iter()
                    .enumerate()
                {
                    for &fragment in group.fragments {
                        let trigger = match fragment {
                            AttackExert { trigger } => trigger,
                            AttackExertOncePerTurn { trigger } if !exerted => trigger,
                            _ => continue,
                        };
                        if world.continuous_group_available(source, index, group) {
                            slots.push(AttackExertSlot {
                                source: world.object_view(attack.card),
                                line: group.line,
                                trigger,
                                due: false,
                            });
                        }
                    }
                }
            }
            slots
        });
        if slots.is_empty() {
            return false;
        }
        self.state.attack_exert = Some(Box::new(exert::AttackExert {
            slots: slots.into(),
            next: 0,
        }));
        self.state.pending = Pending::AttackExert { player };
        true
    }

    pub(super) fn attack_exert_choice_view(&self) -> Option<AttackExertChoiceView> {
        let Pending::AttackExert { .. } = self.state.pending else {
            return None;
        };
        let exert = self.state.attack_exert.as_ref()?;
        let slot = &exert.slots[exert.next];
        Some(AttackExertChoiceView {
            attacker: slot.source.reference,
            ability_line: slot.line,
        })
    }

    pub(super) fn choose_attack_exert(&mut self, player: Player, paid: bool) {
        let exert = self
            .state
            .attack_exert
            .as_mut()
            .or_rollback("optional attack exert");
        // Announce optional attack costs before committing any exert (CR 508.1g–j).
        exert.slots[exert.next].due = paid;
        exert.next += 1;
        if exert.next == exert.slots.len() {
            self.begin_attack_enlist(player);
        }
    }

    pub(super) fn unpaid_attack_exertions(&self) -> impl Iterator<Item = (ObjectRef, u16)> + '_ {
        self.state.attack_exert.iter().flat_map(|exert| {
            exert
                .slots
                .iter()
                .filter(|slot| slot.due)
                .map(|slot| (slot.source.reference, slot.line))
        })
    }

    pub(super) fn chosen_attack_exertions(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.unpaid_attack_exertions().map(|(object, _)| object)
    }

    pub(super) fn pay_one_attack_exertion(
        &mut self,
        player: Player,
        attacker: ObjectRef,
        line: u16,
    ) {
        let exert = self
            .state
            .attack_exert
            .as_mut()
            .or_rollback("attack exertion");
        let slot = (&mut exert.slots)
            .into_iter()
            .find(|slot| slot.due && slot.source.reference == attacker && slot.line == line)
            .or_rollback("announced exertion");
        slot.due = false;
        let slot = slot.clone();
        let observers = self.exert_observers(player);
        self.pay_exert_slot(player, slot, &observers);
    }

    pub(super) fn attack_exertions_payable_in<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
    ) -> bool {
        self.chosen_attack_exertions().all(|reference| {
            let object = world.object(reference.card);
            object.zone == Zone::Battlefield && object.generation == reference.generation
        })
    }

    pub(super) fn pay_attack_exertions(&mut self, player: Player) {
        assert!(self.attack_exertions_payable_in(self));
        let Some(exert) = self.state.attack_exert.take() else {
            return;
        };
        if !exert.slots.iter().any(|slot| slot.due) {
            return;
        }
        let observers = self.exert_observers(player);
        for slot in exert.slots.into_iter().filter(|slot| slot.due) {
            self.pay_exert_slot(player, slot, &observers);
        }
    }

    fn pay_exert_slot(
        &mut self,
        player: Player,
        slot: AttackExertSlot,
        observers: &[(ObjectView, usize)],
    ) {
        // CR 508.1j comes before 508.1k. A changed controller or type
        // can remove the permanent from the attack, but it can still be exerted.
        let object = slot.source.reference;
        self.commit_exertion(object, player, observers);

        let Some(trigger) = slot.trigger else {
            return;
        };
        let chosen_origin = slot
            .source
            .temporary_copy
            .as_ref()
            .map(|copy| copy.active_origin);
        if self.state.objects[object.card as usize].card != slot.source.card
            || self.copy_ability_origin(object) != chosen_origin
        {
            // A locked cost survives loss of its template. The linked
            // trigger still needs the same live ability acquisition.
            return;
        }
        let source = self.object_view(object.card);
        if self.queue_trigger(&source, usize::from(trigger)) {
            let packet = self.state.pending_trigger_mut();
            packet.event_player = Some(player);
            packet.refer_objects([object]);
        }
    }
}
