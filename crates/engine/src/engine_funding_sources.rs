//! Each source may need a whole-world query. Do that once for equivalent
//! producers. Keep separate modes and available capacity for every physical
//! source. If independence is unclear, examine a fixed number individually.
//! Excess interactive sources must be used at priority, before declaration.
use super::*;

pub(super) const MAX_CLASSES: usize = 64;
pub(super) const MAX_GRANTS: usize = 16;

/// A structural upper bound for the immutable priority board. Count even
/// tapped, suppressed and conditional producers, including grant templates
/// on another permanent. A particular activation may reserve one of these
/// sources, but that cannot be used to rule it out for another activation.
pub(super) fn no_mana_producers(game: &Game) -> bool {
    let state = &game.state;
    // Leave copied, inherited and externally granted abilities, as well as
    // type-changing effects and projected departures, to the full planner.
    if state.copy_recipes.is_some()
        || state.temporary_copies.is_some()
        || state.manifest.is_some()
        || state.borrowed_links.is_some()
        || state.borrowed_slots.is_some()
        || state.graveyard_borrowing.is_some()
        || state.temporary_abilities.is_some()
        || state.self_granted_abilities.is_some()
        || state.roles.as_ref().is_some_and(|roles| {
            !roles.source_linked_effects.is_empty()
                || !roles.basic_land_types.is_empty()
                || !roles.characteristic_sources.is_empty()
                || !roles.animations.is_empty()
                || roles.merged.is_some()
                || !roles.melded_permanents.is_empty()
        })
        || returned_auras::has_rows(game)
        || inherited_activations::has_provider(game)
    {
        return false;
    }
    for (id, object) in state.objects.rows().enumerate() {
        // Match the payer's off-board resources in from_game_with_convoke.
        // A hidden card's identity must not change work or truncate a menu.
        match object.zone {
            Zone::Battlefield => {}
            Zone::Hand if object.owner == state.priority => {}
            Zone::Graveyard if object.owner == state.priority && object.is_card() => {}
            Zone::Command => return false,
            _ => continue,
        }
        let card = object.card;
        if object.zone == Zone::Battlefield
            && (card.mana_color().is_some()
                || card.printed_intrinsic_mana_colors().next().is_some()
                || card.borrows_activations()
                || game.current_kinds(id as CardId) & crate::cards::LAND_KIND != 0
                || card.static_fragments().any(|f| {
                    matches!(
                        f,
                        StaticAbilityFragment::TapMana { .. }
                            | StaticAbilityFragment::AttachmentMana { .. }
                            | StaticAbilityFragment::AttachmentManaActivation(_)
                    )
                }))
        {
            return false;
        }
        if legality_work::rows(card.activations())
            .iter()
            .any(|ability| {
                (object.zone == Zone::Battlefield || ability.source_zone() == object.zone)
                    && ability.mana_production().is_some()
            })
        {
            return false;
        }
    }
    true
}

pub(super) struct SourceClasses {
    independent: bool,
    basic: bool,
    involved: Vec<bool>,
    first: Vec<usize>,
}

impl SourceClasses {
    pub(super) fn new(
        world: &FundingState<'_>,
        goal: &FundingGoal,
        active: &[mana_announcements::ManaActivationKey],
    ) -> Self {
        let state = &world.game.state;
        // A static ability that changes only stats or combat keywords
        // cannot create a producer or distinguish two identical, unguarded
        // fixed outputs. Keep other providers and attachments conservative.
        use crate::cards::StaticAbilityFragment as F;
        let providers = world.static_sources();
        let neutral = providers.iter().all(|&id| {
            let groups = world.definition(id).static_ability_groups();
            !groups.is_empty()
                && groups
                    .iter()
                    .all(|g| g.fragments.iter().all(|f| matches!(f, F::DeathBaronLord)))
        });
        let basic = goal.source.is_none()
            && goal.reserve.is_none()
            && world.cast_costs.is_none()
            && world.entry_projection.is_none()
            && world.cost_group.is_none()
            && world.sacrifice_group.is_empty()
            && !world.has_contributions()
            && world.contributors.is_none()
            && world.watched_sources.is_empty()
            && world.required_face_up.is_none()
            && state.roles.as_ref().is_none_or(|r| {
                r.basic_land_types.is_empty()
                    && r.animations.is_empty()
                    && r.creature_types.is_empty()
                    && r.keyword_effects.is_empty()
                    && r.resolved_ability_modifications.is_empty()
                    && r.merged.is_none()
                    && r.melded_permanents.is_empty()
                    && r.harnessed.is_empty()
            })
            && world.copy_recipes.is_none()
            && state.temporary_copies.is_none()
            && state.self_granted_abilities.is_none()
            && state.manifest.is_none()
            && state.attack_enlist.is_none()
            && (neutral
                || (providers.len() <= MAX_GRANTS
                    && providers.iter().all(|&id| {
                        // Choosing a basic type changes only the provider. Keep
                        // its own modes distinct, and never extend the bounded
                        // source prefix by grouping additional basic lands.
                        if world.object(id).attached_to.is_some() {
                            return true;
                        }
                        let mut fragments = world.definition(id).static_fragments();
                        world.resources.len() <= MAX_CLASSES
                            && matches!(fragments.next(), Some(F::ChosenBasicLandType))
                            && fragments.next().is_none()
                    })));
        let independent = basic
            && neutral
            && state.zone_rules.is_none()
            && state.death_exile_replacements.is_none()
            && state.exile_links.is_empty()
            && state.temporary_abilities.is_none()
            && state.controls.is_none()
            && state.entry_values.is_none()
            && state.named_counters.is_none()
            && state.mana_announcement_stack.is_none()
            && !world.life_replacement_possible;
        let mut involved = Vec::new();
        if basic {
            // An unrelated Aura need not prevent sharing basic land proofs.
            // No endpoint of a grant, attachment or active ability can be shared.
            involved = legality_work::table(false, world.resource_by_id.len());
            if let Some(roles) = &state.roles {
                for grant in legality_work::rows(&roles.source_linked_effects) {
                    involved[grant.source.card as usize] = true;
                    involved[grant.recipient.card as usize] = true;
                }
            }
            for r in &world.resources {
                if let Some(target) = r.object.attached_to {
                    involved[target.card as usize] = true;
                    involved[r.id as usize] = true;
                }
            }
            for key in active {
                involved[key.source.card as usize] = true;
            }
        }
        Self {
            independent,
            basic,
            involved,
            first: Vec::new(),
        }
    }

    fn share(&self, r: &Resource) -> bool {
        if !self.basic
            || self.involved[r.id as usize]
            || r.attacking
            || !r.object.text_changes.is_empty()
        {
            return false;
        }
        let card = r.object.card;
        if card.is_basic_land() && card.activations().is_empty() && card.mana_color().is_some() {
            return true;
        }
        // Inspect every printed alternative, not just the selected ability.
        // A different guard or a second output could change the continuation.
        self.independent
            && card.activations().iter().enumerate().all(|(i, a)| {
                a.mana_production().is_none()
                    || (a.guard == ActivationGuard::Always
                        && !a.has_use_limit()
                        && !card.grants_activation(i as u16)
                        && ordinary_mana::activation(card, i as u16, a)
                        && matches!(
                            a.program,
                            [Instruction::AddMana(
                                ManaProduction::Fixed(_) | ManaProduction::Choice { .. }
                            )]
                        ))
            })
    }

    /// Use the same bounded prefix for a proposed tap, a listing and the
    /// affordability witness. Filtering the proposal first would let an
    /// unlisted source sneak through raw validation.
    pub(super) fn representative(
        &mut self,
        world: &FundingState<'_>,
        index: usize,
    ) -> Option<usize> {
        let r = &world.resources[index];
        if r.object.zone != Zone::Battlefield || r.object.controller != world.actor {
            return None;
        }
        let card = r.object.card;
        if self.independent
    // A permanent with no printed mana ability may be a Treasure
    // or a five-mana producer because of its current Aura.
    && !self.involved[r.id as usize]
            && (((card.mana_color().is_none()
                && card.printed_intrinsic_mana_colors().next().is_none())
                || r.object.tapped)
                && !card
                    .activations()
                    .iter()
                    .any(|a| (!r.object.tapped || !a.cost.tap) && a.mana_production().is_some()))
        {
            return None;
        }
        if self.share(r)
            && let Some(&first) = self.first.iter().find(|&&i| {
                let other = &world.resources[i];
                // The turn of entry and zone incarnation cannot affect the
                // intrinsic tap of an unmodified, noncreature basic land.
                let same = if card.is_basic_land()
                    && card.activations().is_empty()
                    && card.mana_color().is_some()
                {
                    other.object.card == card && other.object.tapped == r.object.tapped
                } else {
                    other.object == r.object
                };
                same && self.share(other)
            })
        {
            return Some(first);
        }
        if self.first.len() == MAX_CLASSES {
            return None;
        }
        self.first.push(index);
        Some(index)
    }
}

impl FundingMove {
    /// A second basic land type gives a dual land a grant from itself.
    /// Rebind both ends so tapping a copy never credits its exemplar.
    pub(super) fn for_copy(&self, resource: usize, first: ObjectRef, source: ObjectRef) -> Self {
        let mut step = self.clone();
        step.resource = resource;
        debug_assert!(step.self_grant.is_none() && step.frozen.is_none());
        if let Some(grantor) = &mut step.grantor {
            debug_assert_eq!(*grantor, first);
            *grantor = source;
        }
        if let Some(q) = &mut step.quality {
            debug_assert!(q.copy_source.is_none());
            q.producer = Some(source);
        }
        if let Some(output) = &mut step.output {
            output.instance.source = source;
            if let Some((giver, ..)) = &mut output.instance.grant {
                debug_assert_eq!(*giver, first);
                *giver = source;
            }
            output.quality = step.quality;
        }
        step
    }
}
