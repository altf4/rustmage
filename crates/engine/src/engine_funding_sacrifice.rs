//! Manual fixed-output mana activations which select a sacrifice after
//! payment has opened. The allocator cannot select it.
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
        && (spec.filter == SacrificeFilter::CREATURE || spec.filter.has_subtype_requirements())
        && spec.filter.keywords == Keywords::NONE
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
        && !definition.activation_is_template(index)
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
            && self.matches_sacrifice_subtypes(object.card, candidate.card, filter)
            && filter.matches_kinds_and_token(
                CharacteristicWorld::kinds(self, object.card),
                candidate.is_token(),
            )
    }

    pub(super) fn visit_selected_sacrifice_mana(
        &self,
        goal: &FundingGoal,
        proposed: Option<&Action>,
        complete: &mut dyn FnMut(&Self) -> bool,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if !self.mana_window_open(goal) {
            return false;
        }
        let (only, exact) = match proposed {
            None => (None, None),
            Some(Action::AnnounceMana { card, ability, .. }) => (Some((*card, *ability)), None),
            Some(Action::AnnounceManaWithSacrifice {
                source,
                ability,
                sacrifice,
            }) => {
                if source.card as usize >= self.resource_by_id.len()
                    || sacrifice.card as usize >= self.resource_by_id.len()
                    || self.reference(source.card) != *source
                {
                    return false;
                }
                (Some((source.card, *ability)), Some(*sacrifice))
            }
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
                        let suggested = Action::AnnounceMana {
                            card: entry.id,
                            ability: index,
                            counter_payment: Counters::default(),
                            production,
                        };
                        if exact.is_none() && proposed.is_some_and(|wanted| *wanted != suggested) {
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
                        let spec = item.words().activation_additional_cost(spec);
                        let mut witness = |object| {
                            if !self.matches_sacrifice_filter(spec, source, object) {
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
                                resource, index, spec, production, object, complete,
                            )
                        };
                        if let Some(object) = exact {
                            // A raw action already names its proof. It never
                            // depends on finding that object in a bounded list.
                            return witness(object)
                                && emit(proposed.or_rollback("exact sacrifice action").clone());
                        }
                        let mut unreserved = |object| {
                            goal.reserve.is_none_or(|(reserved, _)| reserved != object)
                                && witness(object)
                        };
                        // Offer the simpler announcement when a bounded witness
                        // exists. Try tapped fodder before removing a ready tap.
                        (self.resources.iter().any(|candidate| {
                            candidate.object.tapped && unreserved(self.reference(candidate.id))
                        }) || (!object.tapped && unreserved(source))
                            || self.resources.iter().any(|candidate| {
                                candidate.id != entry.id
                                    && !candidate.object.tapped
                                    && unreserved(self.reference(candidate.id))
                            }))
                            && emit(suggested)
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

    fn selected_sacrifice_preserves_payment(
        &self,
        resource: usize,
        ability: u16,
        spec: AdditionalCost,
        production: Mana,
        object: ObjectRef,
        complete: &mut dyn FnMut(&Self) -> bool,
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
            next.reference(object.card) != object && complete(next)
        })
    }
}

impl Game {
    pub(in crate::engine) fn announce_mana_with_sacrifice(
        &mut self,
        actor: Player,
        source: ObjectRef,
        ability: u16,
        sacrifice: ObjectRef,
    ) {
        let definition = self.state.objects[source.card as usize].card;
        let (_, production) =
            selected_sacrifice(definition, ability, definition.activation(ability))
                .or_rollback("validated fixed sacrifice mana");
        let item = self.activation_item(actor, source.card, ability);
        self.open_payment_announcement(item, Counters::default(), Some(production));
        self.choose_additional_cost(sacrifice);
    }

    pub(in crate::engine) fn visit_nested_sacrifice_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let parent = self
            .state
            .mana_announcement_stack
            .as_deref()
            .and_then(|frames| frames.last())
            .map(|frame| &frame.announcement);
        let resume = a
            .mana_output
            .as_ref()
            .and_then(|output| output.resume.as_deref());
        if parent.is_none() && resume.is_none() {
            return None;
        }
        let StackKind::ActivatedAbility { ability } = a.item.kind else {
            return None;
        };
        let source = a.item.source?;
        let (spec, production) =
            selected_sacrifice(source.card, ability, source.card.activation(ability))?;
        let spec = a.item.words().activation_additional_cost(spec);
        if a.production != Some(production) || a.additional_cost() != Some(spec) {
            return None;
        }
        let goal = parent.map(|parent| self.funding_goal(parent));
        let mut complete = |next: &FundingState<'_>| match (parent, goal.as_ref(), resume) {
            (Some(parent), Some(goal), _) => {
                next.reachable_with_evidence(goal, parent.evidence.as_ref().map(|e| e.threshold))
            }
            (
                _,
                _,
                Some(pending @ (Pending::AttackPayment { .. } | Pending::BlockPayment { .. })),
            ) => self
                .guided_mana_goal(pending)
                .is_some_and(|goal| Self::combat_funding_reachable(next, &goal, &mut false)),
            (_, _, Some(pending)) => next.guided_mana_resume_fundable(pending),
            _ => false,
        };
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
                    resource,
                    ability,
                    spec,
                    production,
                    object,
                    &mut complete,
                ) && emit(Action::ChooseAdditionalCost { object })
            };
            if let Some(action) = proposed {
                return matches!(*action, Action::ChooseAdditionalCost { object }
                    if (object.card as usize) < self.state.objects.len() && visit(object));
            }
            world.resources.iter().any(|entry| {
                entry.object.zone == Zone::Battlefield
                    && entry.object.controller == a.item.controller
                    && visit(world.reference(entry.id))
            })
        });
        Some(done)
    }
}
