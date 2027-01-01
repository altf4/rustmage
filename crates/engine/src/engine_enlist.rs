//! Enlist is an optional attack cost and a linked, untargeted trigger.
use super::ability_world::CharacteristicWorld;
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EnlistSlot {
    source: ObjectView,
    ability: usize,
    contributor: Option<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AttackEnlist {
    slots: legality_work::Rows<EnlistSlot>,
    next: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AttackEnlist {
    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.slots.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EnlistChoiceView {
    pub attacker: ObjectRef,
}

fn eligible_contributor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    reference: ObjectRef,
) -> bool {
    let object = world.object(reference.card);
    object.zone == Zone::Battlefield
        && object.generation == reference.generation
        && object.controller == player
        && !object.tapped
        && world.kinds(reference.card) & 1 != 0
        && (!object.summoning_sick
            || characteristic_query::CharacteristicQuery::in_world(world)
                .keywords(reference.card)
                .contains(Keywords::HASTE))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn begin_attack_declaration(&mut self, player: Player) {
        let may_enlist = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card));
        let may_exert = self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_attack_exert(attack.card));
        if !may_enlist && !may_exert && !self.attack_payment_required() {
            self.finish_attack_declaration(player, false);
            return;
        }

        // If funding is later aborted, undo the turn-based taps, the optional
        // cost declarations and all resulting packets with the same checkpoint.
        self.begin_combat_rollback(player);
        self.tap_selected_attackers();
        self.refresh_continuous_designations();

        if !may_exert || !self.begin_attack_exert(player) {
            self.begin_attack_enlist(player);
        }
    }

    pub(super) fn begin_attack_enlist(&mut self, player: Player) {
        if self
            .state
            .selected_attackers
            .iter()
            .any(|attack| self.has_enlist(attack.card))
        {
            let slots: Vec<_> = self
                .state
                .selected_attackers
                .iter()
                .filter(|a| self.has_enlist(a.card))
                .flat_map(|a| {
                    let source = self.object_view(a.card);
                    source
                        .trigger_templates()
                        .filter(move |(_, ability)| {
                            ability.condition.event() == TriggerCondition::EnlistBonus
                        })
                        .filter_map(move |(ability, _)| {
                            if !source.printed_abilities_available()
                                || (ability < granted_abilities::ACQUIRED_TRIGGER_INDEX
                                    && (!entry_modes::trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    ) || !rooms::printed_trigger_available(
                                        &source,
                                        source.card,
                                        ability,
                                    )))
                            {
                                return None;
                            }
                            Some(EnlistSlot {
                                source: source.clone(),
                                ability,
                                contributor: None,
                            })
                        })
                })
                .collect();
            if !slots.is_empty() {
                self.state.attack_enlist = Some(Box::new(AttackEnlist {
                    slots: slots.into(),
                    next: 0,
                }));
                self.state.pending = Pending::Enlist { player };
                return;
            }
        }
        self.begin_attack_payment_or_commit(player);
    }

    fn has_enlist(&self, id: CardId) -> bool {
        self.has_trigger(id, |a| a.condition.event() == TriggerCondition::EnlistBonus)
    }

    pub(super) fn enlist_choice_view(&self) -> Option<EnlistChoiceView> {
        let Pending::Enlist { .. } = self.state.pending else {
            return None;
        };
        let enlist = self.state.attack_enlist.as_ref()?;
        Some(EnlistChoiceView {
            attacker: enlist.slots[enlist.next].source.reference,
        })
    }

    pub(super) fn visit_enlist_actions(
        &self,
        player: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let enlist = self
            .state
            .attack_enlist
            .as_ref()
            .filter(|e| e.next < e.slots.len())
            .or_rollback("attack enlist");
        if emit(Action::ChooseEnlist { contributor: None }) {
            return true;
        }
        let tax = self.selected_attack_tax();
        for index in 0..self.state.objects.len() {
            let reference = self.object_ref(index as CardId);
            if self
                .state
                .selected_attackers
                .iter()
                .any(|attack| attack.card == reference.card)
                || enlist
                    .slots
                    .iter()
                    .any(|slot| slot.contributor == Some(reference))
                || !eligible_contributor(self, player, reference)
            {
                continue;
            }
            if tax != 0 {
                let mut preview = self.clone();
                let enlist = preview
                    .state
                    .attack_enlist
                    .as_mut()
                    .or_rollback("attack enlist");
                enlist.slots[enlist.next].contributor = Some(reference);
                if !preview.combat_tax_fundable(player, tax) {
                    continue;
                }
            }
            if emit(Action::ChooseEnlist {
                contributor: Some(reference),
            }) {
                return true;
            }
        }
        false
    }

    pub(super) fn choose_enlist(&mut self, player: Player, contributor: Option<ObjectRef>) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("attack enlist");
        enlist.slots[enlist.next].contributor = contributor;
        enlist.next += 1;
        if enlist.next == enlist.slots.len() {
            self.begin_attack_payment_or_commit(player);
        }
    }

    fn begin_attack_payment_or_commit(&mut self, player: Player) {
        let generic = self.selected_attack_tax();
        if generic == 0 && self.attack_returns_due() == 0 {
            self.pay_enlist_contributors(player);
            self.state.cast_rollback = None;
            self.finish_attack_declaration(player, true);
        } else {
            let attackers = self
                .state
                .selected_attackers
                .iter()
                .map(|a| self.object_ref(a.card))
                .collect();
            self.start_combat_payment(player, generic, CombatDeclaration::Attack(attackers));
        }
    }

    pub(super) fn enlist_contributors(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .attack_enlist
            .iter()
            .flat_map(|enlist| enlist.slots.iter().filter_map(|slot| slot.contributor))
    }

    pub(super) fn enlist_payable_in<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        player: Player,
    ) -> bool {
        self.enlist_contributors()
            .all(|object| eligible_contributor(world, player, object))
    }

    pub(super) fn pay_one_enlist_contributor(&mut self, player: Player, contributor: ObjectRef) {
        let enlist = self
            .state
            .attack_enlist
            .as_mut()
            .or_rollback("enlist payment");
        let slot = (&mut enlist.slots)
            .into_iter()
            .find(|slot| slot.contributor == Some(contributor))
            .or_rollback("announced contributor");
        slot.contributor = None;
        let slot = slot.clone();
        self.pay_enlist_slot(player, slot, contributor);
    }

    pub(super) fn pay_enlist_contributors(&mut self, player: Player) {
        assert!(self.enlist_payable_in(self, player));
        let Some(enlist) = self.state.attack_enlist.take() else {
            return;
        };
        for slot in enlist.slots {
            let Some(contributor) = slot.contributor else {
                continue;
            };
            self.pay_enlist_slot(player, slot, contributor);
        }
    }

    fn pay_enlist_slot(&mut self, player: Player, mut slot: EnlistSlot, contributor: ObjectRef) {
        self.tap_objects_as(player, &[contributor.card]);
        // The linked bonus exists even if subsequent mana funding removed
        // the original ability. A surviving source uses its live controller.
        let source_id = slot.source.reference.card;
        let live_source = (self.on_battlefield(source_id)
            && self.object_ref(source_id) == slot.source.reference)
            .then(|| self.object_view(source_id));
        if let Some(source) = &live_source {
            slot.source.controller = source.controller;
        }
        if self.queue_trigger(&slot.source, slot.ability) {
            let power = self.stats(contributor.card).power;
            self.state.pending_trigger_mut().event_object = Some(Box::new(EventObjectView {
                object: contributor,
                facts: EventObjectFacts::ChosenCostCreaturePower(power),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            }));
        }
        if let Some(source) = live_source {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::SelfEnlists {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }

    pub(super) fn resolve_enlist_bonus(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object {
            let power = self.chosen_cost_creature_power(item);
            self.state.objects[source.id as usize].growth += Stats {
                power,
                toughness: 0,
            };
        }
    }
}
