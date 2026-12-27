//! Manual fixed-output mana activations which select one sacrifice after a
//! payment has already been opened. The ordinary allocator cannot select it.
use super::*;

// Whole-world checks have a constant allowance independent of the number of
// controlled permanents. A raw cost choice projects only the named object.
const MAX_PROJECTED_CHOICES: usize = 16;

fn selected_sacrifice(
    definition: Card,
    index: u16,
    ability: &ActivatedAbility,
) -> Option<(AdditionalCost, Mana)> {
    let spec = ability.cost.additional?;
    let [Instruction::AddMana(ManaProduction::Fixed(production))] = ability.program else {
        return None;
    };
    (spec.kind == EffectChoiceKind::Sacrifice
        && ability.origin == ActivationOrigin::Battlefield
        && ability.guard == ActivationGuard::Always
        && ability.targets == TargetPlan::NONE
        && ability.cost
            == (ActivationCost {
                additional: Some(spec),
                ..ActivationCost::ZERO
            })
        && !ability.sorcery
        && !ability.has_use_limit()
        && !definition.grants_activation(index)
        && !definition.self_granted_activation_template(index)
        && !definition.legacy_subtype_mana_activation(index)
        && definition.activation_snow_cost(index) == 0
        && definition.activation_put_counter(index).is_none())
    .then_some((spec, *production))
}

impl FundingState<'_> {
    pub(super) fn visit_selected_sacrifice_mana(
        &self,
        goal: &FundingGoal,
        announcement: &Announcement,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if !self.mana_window_open(goal) {
            return false;
        }
        let only = match proposed {
            None => None,
            Some(Action::AnnounceMana { card, ability, .. }) => Some((*card, *ability)),
            Some(_) => return false,
        };
        ability_evaluation::during_visit(self, || {
            let mut checked = 0;
            let mut visit = |(resource, entry): (usize, &Resource), checked: &mut usize| {
                let object = &entry.object;
                if object.zone != Zone::Battlefield || object.controller != goal.actor {
                    return false;
                }
                object
                    .card
                    .activations()
                    .iter()
                    .enumerate()
                    .any(|(index, ability)| {
                        let index = index as u16;
                        if only.is_some_and(|(_, wanted)| wanted != index) {
                            return false;
                        }
                        let Some((spec, production)) =
                            selected_sacrifice(object.card, index, ability)
                        else {
                            return false;
                        };
                        let action = Action::AnnounceMana {
                            card: entry.id,
                            ability: index,
                            counter_payment: Counters::default(),
                            production,
                        };
                        if proposed.is_some_and(|wanted| *wanted != action) {
                            return false;
                        }
                        if *checked == MAX_PROJECTED_CHOICES {
                            legality_work::remaining_actions_manual();
                        }
                        *checked += 1;
                        if self.named_activation_generic_increase(entry.id) != 0
                            || self.mana_activation_life_increase(entry.id) != 0
                            || !self.game.activation_cost_available(
                                entry.id,
                                ability,
                                usize::from(index),
                                goal.actor,
                                false,
                            )
                        {
                            return false;
                        }
                        let source = self.reference(entry.id);
                        let item = self.game.activation_item(goal.actor, entry.id, index);
                        if item.mana_activation_key().is_some_and(|key| {
                            legality_work::rows(&self.game.active_mana_activation_keys())
                                .contains(&key)
                        }) {
                            return false;
                        }
                        let query = characteristic_query::CharacteristicQuery::in_world(self);
                        // This is an existence witness only. Applying the action
                        // opens the ordinary additional-cost prompt for the player.
                        let witness = self.resources.iter().find_map(|candidate| {
                            if candidate.object.zone != Zone::Battlefield
                                || candidate.object.controller != goal.actor
                            {
                                return None;
                            }
                            let object = self.reference(candidate.id);
                            (!goal.reserve.is_some_and(|(reserved, _)| reserved == object)
                                && self.cost_object_with_query(spec, object, source, Some(&query))
                                && !self.zone_move_prevented(object, Zone::Graveyard))
                            .then_some(object)
                        });
                        witness.is_some_and(|object| {
                            self.selected_sacrifice_preserves_payment(
                                goal,
                                announcement,
                                resource,
                                index,
                                spec,
                                production,
                                object,
                            ) && emit(action)
                        })
                    })
            };
            if let Some((card, _)) = only {
                let Some(&resource) = self.resource_by_id.get(card as usize) else {
                    return false;
                };
                return self
                    .resources
                    .get(resource)
                    .is_some_and(|entry| visit((resource, entry), &mut checked));
            }
            self.resources
                .iter()
                .enumerate()
                .any(|row| visit(row, &mut checked))
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "The exact cost and parent goal are independent"
    )]
    fn selected_sacrifice_preserves_payment(
        &self,
        goal: &FundingGoal,
        parent: &Announcement,
        resource: usize,
        ability: u16,
        spec: AdditionalCost,
        production: Mana,
        object: ObjectRef,
    ) -> bool {
        let source = self.resources[resource].id;
        let step = FundingMove {
            resource,
            proof: 0,
            ability: Some(ability),
            mana_activation_life_increase: 0,
            grantor: None,
            borrowed: None,
            self_grant: None,
            payment: [0; 6],
            counters: Counters::default(),
            production,
            quality: mana_lots::quality_from_world(self, ManaProduction::Fixed(production), source)
                .map(|quality| quality.with_definition(self.definition(source))),
            allocation: Vec::new(),
            external: Some(ExternalManaCost {
                selection: additional_costs::ManaCostObjects::One(object),
                kind: spec.kind,
                exact: true,
            }),
            frozen: None,
            output: None,
        };
        self.visit_applied(&step, &mut |next| {
            next.reference(object.card) != object
                && next.reachable_with_evidence(goal, parent.evidence.as_ref().map(|e| e.threshold))
        })
    }
}

impl Game {
    pub(in crate::engine) fn visit_nested_sacrifice_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let parent = &self
            .state
            .mana_announcement_stack
            .as_deref()?
            .last()?
            .announcement;
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return None;
        };
        let source = a.item.source?;
        let (spec, production) =
            selected_sacrifice(source.card, ability, source.card.activation(ability))?;
        if a.production != Some(production) || a.additional_cost() != Some(spec) {
            return None;
        }
        let goal = self.funding_goal(parent);
        let world = self.paid_mana_parent_world(a);
        let resource = world.resource_by_id[source.id as usize];
        if resource >= world.resources.len() {
            return Some(false);
        }
        let done = ability_evaluation::during_visit(&world, || {
            let query = characteristic_query::CharacteristicQuery::in_world(&world);
            let mut checked = 0;
            let mut visit = |object| {
                if !world.cost_object_with_query(spec, object, source.object, Some(&query))
                    || world.zone_move_prevented(object, Zone::Graveyard)
                {
                    return false;
                }
                if checked == MAX_PROJECTED_CHOICES {
                    legality_work::remaining_actions_manual();
                }
                checked += 1;
                world.selected_sacrifice_preserves_payment(
                    &goal, parent, resource, ability, spec, production, object,
                ) && emit(Action::ChooseAdditionalCost { object })
            };
            if let Some(action) = proposed {
                return matches!(*action, Action::ChooseAdditionalCost { object }
                    if (object.card as usize) < self.state.objects.len() && visit(object));
            }
            world.resources.iter().any(|entry| {
                entry.object.zone == Zone::Battlefield
                    && entry.object.controller == goal.actor
                    && visit(world.reference(entry.id))
            })
        });
        Some(done)
    }
}
