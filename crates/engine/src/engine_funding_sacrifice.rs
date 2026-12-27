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
    fn matches_sacrifice_filter(
        &self,
        spec: AdditionalCost,
        source: ObjectRef,
        object: ObjectRef,
    ) -> bool {
        let candidate = self.object(object.card);
        let filter = spec.filter;
        self.reference(object.card) == object
            && candidate.zone == Zone::Battlefield
            && candidate.controller == self.actor
            && (!filter.source_only || source == object)
            && (!filter.other || source != object)
            && filter
                .subtype
                .is_none_or(|subtype| self.subtypes(object.card).has(candidate.card, subtype))
            && filter.matches_kinds_and_token(
                CharacteristicWorld::kinds(self, object.card),
                candidate.is_token(),
            )
    }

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
            let mut projected = 0;
            let mut visit = |(resource, entry): (usize, &Resource)| {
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
                        if checked == MAX_PROJECTED_CHOICES {
                            legality_work::remaining_actions_manual();
                        }
                        checked += 1;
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
                        let item = self.game.activation_packet(goal.actor, entry.id, index);
                        if item.mana_activation_key().is_some_and(|key| {
                            legality_work::rows(&self.game.active_mana_activation_keys())
                                .contains(&key)
                        }) {
                            return false;
                        }
                        // Each candidate is one exact, separately selectable
                        // cost. Prefer self and cap whole-world checks even if
                        // all structurally eligible costs would strand payment.
                        let mut witness = |object| {
                            if !self.matches_sacrifice_filter(spec, source, object)
                                || goal.reserve.is_some_and(|(reserved, _)| reserved == object)
                            {
                                return false;
                            }
                            if projected == MAX_PROJECTED_CHOICES {
                                if proposed.is_none() {
                                    legality_work::remaining_actions_manual();
                                }
                                return false;
                            }
                            projected += 1;
                            self.selected_sacrifice_preserves_payment(
                                goal,
                                announcement,
                                resource,
                                index,
                                spec,
                                production,
                                object,
                            )
                        };
                        (witness(source)
                            || self.resources.iter().any(|candidate| {
                                candidate.id != entry.id && witness(self.reference(candidate.id))
                            }))
                            && emit(action)
                    })
            };
            if let Some((card, _)) = only {
                let Some(&resource) = self.resource_by_id.get(card as usize) else {
                    return false;
                };
                return self
                    .resources
                    .get(resource)
                    .is_some_and(|entry| visit((resource, entry)));
            }
            self.resources.iter().enumerate().any(visit)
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
            let mut checked = 0;
            let mut visit = |object| {
                if !world.matches_sacrifice_filter(spec, source.object, object) {
                    return false;
                }
                // The exact projection includes the full prohibition and
                // replacement queries, even when it rejects the candidate.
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
