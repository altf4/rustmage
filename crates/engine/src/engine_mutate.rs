//! Creature spells can merge into a live battlefield object (CR 702.140, 731).
//! Keep physical components separate from the copiable layer-one recipe.
//! A copy receives all abilities and the upper characteristics, but has no
//! physical components to split and starts with zero successful mutations.
use super::*;
use crate::cards::{TargetPredicate, TargetRule};

pub(super) const TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::WithoutSubtype("Human"),
    },
    predicate: &TargetPredicate::SameOwnerAsSource,
}));

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MutationPlacement {
    pub spell: ObjectRef,
    pub target: ObjectRef,
    pub player: Player,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Component {
    pub object: ObjectRef,
    pub card: Card,
    pub token: bool,
    pub face_down: bool,
    pub known_to: u8,
}

/// A face-up top leaves lower face-down components concealed. Preserve the
/// full copiable values for a later turn-up of the whole permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CoveredMerge {
    pub recipe: CopyRecipe,
    pub timestamp: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MergedPermanent {
    pub object: ObjectRef,
    pub original_kind: CopyKind,
    /// A runtime token's creation exceptions belong to its component, even
    /// when a later copy or a different top component covers them.
    pub anchor_recipe: Option<Box<CopyRecipe>>,
    /// Face-up mutators added below a face-down top. They still contribute
    /// abilities if another mutator covers the mask without turning it up.
    pub masked_recipe: Option<Box<CopyRecipe>>,
    pub covered: Option<Box<CoveredMerge>>,
    /// Top first. The original component keeps the battlefield object slot.
    pub components: legality_work::Rows<Component>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MergedPermanentView {
    pub object: ObjectRef,
    pub components: Vec<MergedComponentView>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MergedComponentView {
    pub object: ObjectRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    pub token: bool,
    pub face_down: bool,
}

pub(super) fn owned_bytes(rows: &Option<SharedVec<MergedPermanent>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<MergedPermanent>>()
            + std::mem::size_of_val(rows.as_slice())
            + rows
                .iter()
                .map(|m| {
                    std::mem::size_of_val(m.components.as_slice())
                        + m.anchor_recipe.as_deref().map_or(0, std::mem::size_of_val)
                        + m.masked_recipe.as_deref().map_or(0, std::mem::size_of_val)
                        + m.covered.as_deref().map_or(0, std::mem::size_of_val)
                })
                .sum::<usize>()
    })
}

pub(super) fn activation_bytes(rows: &Option<SharedVec<SharedVec<Card>>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<SharedVec<Card>>>()
            + std::mem::size_of_val(rows.as_slice())
            + rows
                .iter()
                .map(|m| std::mem::size_of::<Vec<Card>>() + std::mem::size_of_val(m.as_slice()))
                .sum::<usize>()
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl roles::RoleState {
    pub(super) fn merged_permanent(&self, object: ObjectRef) -> Option<&MergedPermanent> {
        self.merged
            .as_ref()?
            .iter()
            .find(|row| row.object == object)
    }
    pub(super) fn take_merged_permanent(&mut self, object: ObjectRef) -> Option<MergedPermanent> {
        let rows = self.merged.as_mut()?;
        let index = rows.iter().position(|row| row.object == object)?;
        let row = rows.remove(index);
        if rows.is_empty() {
            self.merged = None;
        }
        Some(row)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn merged_permanent(&self, object: ObjectRef) -> Option<&MergedPermanent> {
        self.state.roles.as_ref()?.merged_permanent(object)
    }

    pub(super) fn mutation_count(&self, object: ObjectRef) -> u64 {
        self.merged_permanent(object)
            .map_or(0, |row| (row.components.len() - 1) as u64)
    }

    // A face-down top uses its live manifest record. A covered component
    // retains the last known viewers after that record has been removed.
    fn manifest_viewers(&self, object: ObjectRef) -> Option<u8> {
        self.state
            .manifest
            .as_ref()?
            .permanents
            .iter()
            .find(|part| part.object == object)
            .map(|part| if part.known { 3 } else { part.known_to })
    }

    pub(super) fn remember_hidden_components(
        &mut self,
        mask: u8,
        include: impl Fn(ObjectRef, Player) -> bool,
    ) {
        let Some(rows) = self.state.roles.as_mut().and_then(|r| r.merged.as_mut()) else {
            return;
        };
        for row in rows.iter_mut() {
            if row.masked_recipe.is_none()
                && include(
                    row.object,
                    self.state.objects[row.object.card as usize].controller,
                )
            {
                for part in &mut row.components {
                    if part.face_down {
                        part.known_to |= mask;
                    }
                }
            }
        }
    }

    pub(super) fn merged_views(&self, viewer: Player) -> Vec<MergedPermanentView> {
        let Some(rows) = self
            .state
            .roles
            .as_ref()
            .and_then(|state| state.merged.as_ref())
        else {
            return Vec::new();
        };
        rows.iter()
            .map(|row| {
                let controller = self.state.objects[row.object.card as usize].controller;
                MergedPermanentView {
                    object: row.object,
                    components: row
                        .components
                        .iter()
                        .enumerate()
                        .map(|(index, part)| {
                            // The face-down registry describes the top face.
                            // Even when the slot belongs to a lower component,
                            // top-face knowledge cannot reveal that component.
                            let known = if index == 0 {
                                self.manifest_viewers(row.object).unwrap_or(part.known_to)
                            } else {
                                part.known_to
                            };
                            MergedComponentView {
                                object: part.object,
                                card: (!part.face_down
                                    || self.state.outcome.is_some()
                                    || known & (1 << viewer.index()) != 0
                                    || self.shares_information(viewer, controller))
                                .then_some(part.card),
                                token: part.token,
                                face_down: part.face_down,
                            }
                        })
                        .collect(),
                }
            })
            .collect()
    }

    fn add_mutation_abilities(
        &mut self,
        mut recipe: CopyRecipe,
        donor: Card,
        cohort: u64,
    ) -> CopyRecipe {
        recipe.exceptions.add_keywords = recipe.exceptions.add_keywords.union(donor.keywords());
        // Every trigger from the same component has a common origin. Distinct
        // components with the same name still provide distinct instances.
        recipe = self.recipe_with_triggers(
            recipe,
            donor
                .triggers()
                .iter()
                .enumerate()
                .filter(|(_, trigger)| copied_triggers::is_donor_trigger(trigger))
                .map(|(index, _)| CopiedTriggerTemplate {
                    definition: donor,
                    ability: u16::try_from(index).capacity("mutation trigger slot exhausted"),
                    kind: CopiedTriggerKind::Program,
                    cohort,
                }),
        );
        if donor.has_printed_activation(false) {
            let groups = self
                .state
                .roles
                .get_or_insert_default()
                .merge_activations
                .get_or_insert_default();
            let mut donors = recipe.merge_activations.map_or_else(Vec::new, |group| {
                groups[(group.get() - 1) as usize].to_vec()
            });
            donors.push(donor);
            let index = groups
                .iter()
                .position(|row| row.as_slice() == donors)
                .unwrap_or_else(|| {
                    groups.push(donors.into());
                    groups.len() - 1
                });
            recipe.merge_activations = std::num::NonZeroU32::new(
                u32::try_from(index + 1).capacity("mutation donor groups exhausted"),
            );
        }
        recipe
    }

    /// Only abilities of a lower component survive in the copiable values.
    /// Effects that granted them as part of a copy are already in layer one.
    fn lower_abilities(recipe: CopyRecipe) -> CopyExceptions {
        let old = recipe.exceptions;
        CopyExceptions {
            add_keywords: old
                .add_keywords
                .union(recipe.overrides.map_or(Keywords::NONE, |o| o.keywords)),
            add_toxic: old.add_toxic,
            sacrifice_abilities: old.sacrifice_abilities,
            sacrifice_only_abilities: old.sacrifice_only_abilities,
            conditional_sacrifice_abilities: old.conditional_sacrifice_abilities,
            retained_activation: old.retained_activation,
            equip_generic_reduction: old.equip_generic_reduction,
            construct_bonuses: old.construct_bonuses,
            ..CopyExceptions::NONE
        }
    }

    fn mutation_recipe(
        &mut self,
        previous: CopyRecipe,
        donor: CopyRecipe,
        on_top: bool,
        cohort: u64,
    ) -> CopyRecipe {
        let mut recipe = self.add_mutation_abilities(previous, donor.definition, cohort);
        if let Some(group) = donor.copied_trigger_group {
            let extra = self
                .state
                .copied_trigger_groups
                .as_ref()
                .or_rollback("copied trigger groups")[(group.get() - 1) as usize]
                .templates()
                .to_vec();
            recipe = self.recipe_with_triggers(recipe, extra);
        }
        if on_top {
            // Keep the lower card as the immutable provider of its original
            // printed abilities, including static abilities and their links.
            // A new upper component supplants previous type/name/size overrides.
            recipe.lower_subtype_cda_excluded |=
                recipe.copy_types().replace || recipe.replacement_subtype.is_some();
            recipe.lower_stat_cda_excluded |= recipe.copiable_base().is_some();
            recipe.exceptions = Self::lower_abilities(recipe).union(donor.exceptions);
            recipe.merged_top = Some(donor.definition);
            recipe.sampled_size = donor.sampled_size;
            recipe.color_override = donor.color_override;
            recipe.starting_loyalty = donor.starting_loyalty;
            recipe.replacement_subtype = donor.replacement_subtype;
            recipe.overrides = donor.overrides;
        } else {
            recipe.exceptions = recipe.exceptions.union(Self::lower_abilities(donor));
        }
        recipe
    }

    /// Merging is a later layer-one effect. If an earlier copy effect
    /// expires, the remaining layer must still include the merged components.
    fn mutate_earlier_copy_layers(
        &mut self,
        object: ObjectRef,
        donor: CopyRecipe,
        on_top: bool,
        cohort: u64,
        covered: Option<&CopyRecipe>,
    ) {
        let Some(mut row) = self.temporary_copy_row(object).cloned() else {
            return;
        };
        if let Some(&recipe) = covered {
            // The former top remains face down through every copy expiry.
            // Its physical identity for splitting lives in the merged anchor.
            row.physical_card = recipe.definition;
            row.original_recipe = Some(recipe);
            for layer in &mut row.layers {
                layer.value.recipe = recipe;
            }
        } else {
            let initial = row
                .original_recipe
                .unwrap_or_else(|| CopyRecipe::new(row.physical_card));
            row.original_recipe = Some(self.mutation_recipe(initial, donor, on_top, cohort));
            for layer in &mut row.layers {
                layer.value.recipe =
                    self.mutation_recipe(layer.value.recipe, donor, on_top, cohort);
            }
        }
        let stored = self
            .state
            .temporary_copies
            .as_mut()
            .or_rollback("temporary copies")
            .iter_mut()
            .find(|r| r.object == object)
            .or_rollback("mutate earlier copy layers");
        *stored = row;
    }

    pub(super) fn cover_merged_components(&mut self, object: ObjectRef) -> Option<CopyRecipe> {
        let row = self
            .state
            .roles
            .as_mut()
            .and_then(|state| state.merged.as_mut())
            .and_then(|rows| rows.iter_mut().find(|row| row.object == object))?;
        for part in &mut row.components {
            if !part.face_down {
                part.face_down = true;
                part.known_to = 0b11;
            }
        }
        // The next turn-up now turns every component face up. Restore the
        // layers masked at that merge without replacing any later copy.
        let covered = *row.covered.take()?;
        if let Some(copy) = self
            .state
            .temporary_copies
            .as_mut()
            .and_then(|rows| rows.iter_mut().find(|r| r.object == object))
        {
            copy.original_recipe = Some(covered.recipe);
            for layer in &mut copy.layers {
                if layer.value.origin < covered.timestamp {
                    layer.value.recipe = covered.recipe;
                }
            }
        }
        Some(covered.recipe)
    }

    pub(super) fn uncover_merged_components(
        &mut self,
        object: ObjectRef,
        definition: Card,
    ) -> Option<CopyRecipe> {
        let row = self
            .state
            .roles
            .as_mut()
            .and_then(|state| state.merged.as_mut())
            .and_then(|rows| rows.iter_mut().find(|row| row.object == object))?;
        for part in &mut row.components {
            part.face_down = false;
        }
        let mut recipe = *row.masked_recipe.take()?;
        recipe.definition = definition;
        Some(recipe)
    }

    pub(super) fn merge_mutating_spell(&mut self, on_top: bool) {
        let Pending::MutationPlacement { choice } = &self.state.pending else {
            unreachable!("placement belongs to one resolving spell")
        };
        let MutationPlacement { spell, target, .. } = **choice;
        let id = target.card;
        let object = &self.state.objects[id as usize];
        debug_assert_eq!(self.object_ref(id), target);
        debug_assert_eq!(self.object_ref(spell.card), spell);
        let control_watch = self.freeze_control_watch();
        let temporary = self.temporary_copy_row(target);
        let hidden = self.face_down_physical(target);
        let concealed_copy =
            hidden.and_then(|_| ability_evaluation::masked_copy_recipe(self, target).copied());
        // A fixed token's temporary mask marker is not a creation recipe.
        let original_kind = if hidden
            .is_some_and(|card| self.is_masked_fixed_token(target, card, concealed_copy.as_ref()))
        {
            CopyKind::None
        } else {
            temporary.map_or(object.copy_kind, |row| row.physical_kind)
        };
        let original = Component {
            object: target,
            card: hidden.unwrap_or_else(|| self.physical_definition(id)),
            token: object.is_token(),
            face_down: hidden.is_some(),
            known_to: self.manifest_viewers(target).unwrap_or_default(),
        };
        // Capture the original before applying the merge to earlier copy
        // layers. A subsequent merge must not replace this with the composite.
        let anchor_recipe = (original_kind == CopyKind::Token
            && self.merged_permanent(target).is_none())
        .then(|| {
            Box::new(
                temporary
                    .map_or_else(
                        || concealed_copy.or_else(|| self.copy_recipe(target)),
                        |row| row.original_recipe,
                    )
                    .unwrap_or_else(|| CopyRecipe::new(original.card)),
            )
        });
        let before = self.object_view(spell.card);
        let token = self.state.objects[spell.card as usize].is_spell_copy();
        let donor = self
            .copy_recipe(spell)
            .unwrap_or_else(|| CopyRecipe::new(before.card));
        let physical = before.card;
        let cohort = self.next_role_timestamp();
        let previous = self
            .merged_permanent(target)
            .and_then(|row| row.masked_recipe.as_deref())
            .copied()
            .or_else(|| self.copy_recipe(target))
            .unwrap_or_else(|| self.copiable_recipe(target));
        let recipe = self.mutation_recipe(previous, donor, on_top, cohort);
        // Keep the same mutation cohort and donor identity in both recipes.
        // The full recipe stays private until the whole merge turns up.
        let covered = if on_top && let Some(card) = hidden {
            Some(CoveredMerge {
                recipe: concealed_copy.unwrap_or(CopyRecipe {
                    definition: card,
                    ..previous
                }),
                timestamp: cohort,
            })
        } else {
            self.merged_permanent(target)
                .and_then(|row| row.covered.as_deref().copied())
        }
        .map(|mut covered| {
            covered.recipe = self.mutation_recipe(covered.recipe, donor, on_top, cohort);
            Box::new(covered)
        });
        // Turning up restores the copy and all lower mutators. Placing a
        // new top instead leaves the copy component face down (CR 731.2).
        if !on_top && let Some(copy) = concealed_copy {
            let revealed = self.mutation_recipe(copy, donor, false, cohort);
            let (_, stored) = self
                .state
                .manifest
                .as_mut()
                .and_then(|state| state.masked_copy_recipes.iter_mut().find(|r| r.0 == target))
                .or_rollback("concealed copy");
            *stored = revealed;
        }
        self.mutate_earlier_copy_layers(
            target,
            donor,
            on_top,
            cohort,
            (on_top && hidden.is_some()).then_some(&recipe),
        );
        // Continue effects on the spell onto the *same* permanent. No entry,
        // controller change, new control timestamp or target departure occurs.
        self.continue_stack_characteristics(&before, target, Zone::Battlefield);
        self.continue_cast_creature_types(spell, target, Zone::Battlefield);
        self.continue_entering_trigger_grants(spell, target, Zone::Battlefield);
        let event = self.commit_planned_zone_move(
            before,
            zone_replacements::Plan::unreplaced(Zone::Outside),
            false,
            Counters::default(),
            EntryIdentity::default(),
            ZoneObservers::default(),
        );
        debug_assert!(event.moved);
        let added = Component {
            object: event.after,
            card: physical,
            token,
            face_down: false,
            known_to: 3,
        };
        if token {
            self.state.objects[spell.card as usize].copy_kind = CopyKind::Token;
        }
        let rows = self
            .state
            .roles
            .get_or_insert_default()
            .merged
            .get_or_insert_default();
        let index = rows
            .iter()
            .position(|row| row.object == target)
            .unwrap_or_else(|| {
                rows.push(MergedPermanent {
                    object: target,
                    original_kind,
                    anchor_recipe,
                    masked_recipe: None,
                    covered: None,
                    components: vec![original].into(),
                });
                rows.len() - 1
            });
        let row = &mut rows[index];
        let masked = hidden.is_some() && !on_top;
        row.masked_recipe = masked.then(|| Box::new(recipe));
        row.covered = covered;
        if on_top {
            if hidden.is_some() {
                // The manifest record belongs to the previous top. The
                // physical slot can belong to an unseen lower component.
                row.components[0].known_to = original.known_to;
            }
            row.components.insert(0, added);
            self.state.objects[id as usize].copy_kind = if token {
                CopyKind::Token
            } else {
                CopyKind::Physical
            };
            if hidden.is_some() {
                self.take_face_down_physical(target);
            }
        } else {
            row.components.push(added);
        }
        self.state.zone_rules.get_or_insert_default();
        if !masked {
            self.set_copy_recipe(target, recipe);
        }
        self.register_chosen_link_triggers(id);
        self.refresh_controllers_after(Some(control_watch));
        self.refresh_combat_battle_types();
        self.queue_mutations(target);
        self.give_priority();
    }

    fn queue_mutations(&mut self, target: ObjectRef) {
        let controller = self.state.objects[target.card as usize].controller;
        for index in 0..self.state.objects.len() {
            let object = &self.state.objects[index];
            let id = index as CardId;
            if object.zone != Zone::Battlefield
                || object.controller != controller
                || !self.has_trigger(id, |a| match a.condition.event() {
                    TriggerCondition::SelfMutates => id == target.card,
                    TriggerCondition::ControlledCreatureMutates => true,
                    _ => false,
                })
            {
                continue;
            }
            let source = self.object_view(id);
            for (slot, ability) in source.trigger_templates() {
                match ability.condition.event() {
                    TriggerCondition::SelfMutates if source.reference == target => {}
                    TriggerCondition::ControlledCreatureMutates => {}
                    _ => continue,
                }
                let first = self.state.pending_triggers.len();
                if self.queue_trigger(&source, slot) {
                    for packet in &mut self.state.pending_triggers[first..] {
                        packet.set_event_object(EventObjectView {
                            object: target,
                            facts: EventObjectFacts::Identity,
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                    }
                }
            }
        }
    }
}

/// The remaining exact components in the current private ordering decision.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MergeOrderingChoice {
    pub permanent: ObjectRef,
    pub destination: Zone,
    pub player: Player,
    pub components: Vec<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MergeDepartureOrder {
    pub zone: Zone,
    /// Uppermost first for a graveyard, earliest timestamp first in exile.
    pub cards: Vec<ObjectRef>,
}

pub(super) fn arrivals<'a>(
    after: &'a ObjectRef,
    melded: Option<&'a [ObjectRef; 2]>,
    merged: Option<&'a Vec<ObjectRef>>,
) -> impl Iterator<Item = ObjectRef> + 'a {
    merged
        .map(Vec::as_slice)
        .or_else(|| melded.map(<[_; 2]>::as_slice))
        .unwrap_or_else(|| std::slice::from_ref(after))
        .iter()
        .copied()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl MergedPermanent {
    pub(super) fn has_double_faced_component(&self) -> bool {
        self.components.iter().any(|component| {
            // A copied token's physical faces belong to its original recipe,
            // independently of its printed-looking face or the current top.
            if component.object == self.object
                && let Some(recipe) = self.anchor_recipe.as_deref()
            {
                matches!(recipe.face_structure(), copies::CopyFaces::Double { .. })
            } else {
                component.card.other_face().is_some()
            }
        })
    }

    pub(super) fn anchor(&self) -> Component {
        *self
            .components
            .iter()
            .find(|part| part.object == self.object)
            .or_rollback("original component stays with the live object")
    }
    pub(super) fn physical_components(&self, meld: Option<meld::MeldEntry>) -> Vec<ObjectRef> {
        let mut cards: Vec<_> = self
            .components
            .iter()
            .filter(|part| !part.token)
            .map(|part| part.object)
            .collect();
        if let Some(meld) = meld {
            cards.push(meld.companion);
        }
        cards
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn take_merged_permanent(&mut self, object: ObjectRef) -> Option<MergedPermanent> {
        self.state.roles.as_mut()?.take_merged_permanent(object)
    }

    /// CR 731.2i. Only the original creature can be double-faced. The
    /// mutating spells in this pool are all single-faced creature cards.
    pub(super) fn turn_merged_component(&mut self, object: ObjectRef, other: Card) {
        if let Some(row) = self
            .state
            .roles
            .as_mut()
            .and_then(|state| state.merged.as_mut())
            .and_then(|rows| rows.iter_mut().find(|row| row.object == object))
        {
            let part = row
                .components
                .iter_mut()
                .find(|part| part.object == object)
                .or_rollback("original component stays with the live object");
            part.card = other;
            if let Some(recipe) = &mut row.anchor_recipe {
                assert_eq!(recipe.turn_face(), Some(other));
            }
        }
    }

    pub(super) fn forget_merge_departure_order(&mut self, object: ObjectRef) {
        if let Some(roles) = &mut self.state.roles {
            for row in &mut roles.merge_departure_orders {
                row.cards.retain(|&card| card != object);
            }
            roles
                .merge_departure_orders
                .retain(|row| row.cards.len() > 1);
        }
    }

    /// CR 731.3. Only the battlefield object generated a departure event.
    /// Each other component changes incarnation, without another replacement
    /// pass, and is found by any subsequent instruction tracking the event.
    pub(super) fn split_merged_permanent(
        &mut self,
        after: ObjectRef,
        row: MergedPermanent,
        meld: Option<meld::MeldEntry>,
        plan: &mut zone_replacements::Plan,
        library_insertion: Option<usize>,
    ) -> Box<Vec<ObjectRef>> {
        let destination = plan.card_destination();
        let mut cards = plan
            .merge_order
            .take()
            .unwrap_or_else(|| Box::new(row.physical_components(meld).into()));
        let mut insertion = library_insertion;
        // The library is stored bottom first. Insert the lowest first and
        // advance past the original slot when we reach it.
        for object in cards.iter_mut().rev() {
            if *object == row.object {
                *object = after;
            } else {
                *object = self.move_merged_component(*object, destination, insertion);
            }
            if let Some(next) = insertion.as_mut() {
                *next += 1;
            }
        }
        for part in row
            .components
            .iter()
            .filter(|p| p.token && p.object != row.object)
        {
            // Transient tokens cease during the next state-based action pass.
            self.move_merged_component(part.object, plan.destination, None);
        }
        if matches!(destination, Zone::Graveyard | Zone::Exile) && cards.len() > 1 {
            self.state
                .roles
                .get_or_insert_default()
                .merge_departure_orders
                .push(MergeDepartureOrder {
                    zone: destination,
                    cards: cards.as_ref().to_vec(),
                });
        }
        Box::new((*cards).into())
    }

    fn move_merged_component(
        &mut self,
        component: ObjectRef,
        destination: Zone,
        library_index: Option<usize>,
    ) -> ObjectRef {
        let before = self.object_view(component.card);
        assert_eq!(before.reference, component);
        assert_eq!(before.zone, Zone::Outside);
        let mut plan = zone_replacements::Plan::unreplaced(destination);
        plan.library_index = library_index;
        let event = self.commit_planned_zone_move(
            before,
            plan,
            false,
            Counters::default(),
            EntryIdentity::default(),
            ZoneObservers::default(),
        );
        assert!(event.moved, "component followed its merged permanent");
        event.after
    }
}
