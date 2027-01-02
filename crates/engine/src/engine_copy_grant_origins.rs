//! Copy acquisition and external grant identity are distinct from static-effect
//! timestamps. Track providers that have copied or dispatched a static grant.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProvidedAbility {
    /// The printed provider still grants its original ability. Its ordinary
    /// attachment timestamp distinguishes actual changes of bearer.
    Printed,
    Suppressed,
    Acquired(u64),
}

impl ProvidedAbility {
    fn origin(self) -> Option<u64> {
        match self {
            Self::Acquired(origin) => Some(origin),
            Self::Printed | Self::Suppressed => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GrantOrigin {
    source: ObjectRef,
    ability: ProvidedAbility,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<GrantOrigin>>;

/// Copy acquisition identities do not change while one entry batch queues
/// its observers. Build the sparse index only when a granted trigger needs it.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct BatchOrigins {
    acquired: std::cell::OnceCell<linear::IdMap<u64>>,
}

impl BatchOrigins {
    pub(super) fn get(&self, game: &Game, source: ObjectRef) -> Option<u64> {
        let rows = game.state.copy_grant_origins.as_ref()?;
        self.acquired
            .get_or_init(|| {
                let mut index = linear::IdMap::default();
                for row in rows {
                    if let Some(origin) = row.ability.origin() {
                        *index.entry(linear::identity(Some(row.source))) = origin;
                    }
                }
                index
            })
            .get(linear::identity(Some(source)))
            .copied()
    }
}

/// Only newly used providers enter the shared snapshot rows. During one
/// acquisition, defer the append until every observer has used the frozen
/// grant cohort. Printed providers have no copy origin to expose in between.
#[derive(Default)]
pub(super) struct BatchProviders(std::cell::RefCell<Vec<ObjectRef>>);

impl BatchProviders {
    pub(super) fn remember(&self, source: ObjectRef) {
        self.0.borrow_mut().push(source);
    }

    pub(super) fn finish(&self, game: &mut Game) {
        let mut pending = self.0.borrow_mut();
        if pending.is_empty() {
            return;
        }
        let mut seen = linear::IdSet::default();
        if let Some(rows) = &game.state.copy_grant_origins {
            for row in rows {
                seen.insert(linear::identity(Some(row.source)));
            }
        }
        legality_work::charge(pending.len());
        let new = pending.drain(..).filter_map(|source| {
            seen.insert(linear::identity(Some(source)))
                .then_some(GrantOrigin {
                    source,
                    ability: ProvidedAbility::Printed,
                })
        });
        game.state
            .copy_grant_origins
            .get_or_insert_default()
            .extend(new);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<GrantOrigin>>() + rows.len() * std::mem::size_of::<GrantOrigin>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn has_live_program_grant(&self, source: ObjectRef) -> bool {
        program_grant_active(self, source)
    }
    pub(super) fn copied_grant_origin(&self, source: ObjectRef) -> Option<u64> {
        self.state
            .copy_grant_origins
            .as_ref()?
            .iter()
            .find(|row| row.source == source)?
            .ability
            .origin()
    }
    pub(super) fn retains_provided_origin(&self, origin: u64) -> bool {
        self.state
            .copy_grant_origins
            .as_ref()
            .is_some_and(|rows| rows.iter().any(|row| row.ability.origin() == Some(origin)))
    }
    pub(super) fn remember_static_trigger_provider(&mut self, source: ObjectRef) {
        if self.on_battlefield(source.card) && self.object_ref(source.card) == source {
            let rows = self.state.copy_grant_origins.get_or_insert_default();
            if !rows.iter().any(|row| row.source == source) {
                rows.push(GrantOrigin {
                    source,
                    ability: ProvidedAbility::Printed,
                });
            }
        }
    }
    /// New copy, restored printed text, or an actual new attachment grants a
    /// new recipient instance. A pure object timestamp change does not.
    pub(super) fn renew_copy_grant_origin(&mut self, source: ObjectRef, track: bool) {
        let previous = self
            .state
            .copy_grant_origins
            .as_ref()
            .and_then(|rows| rows.iter().find(|row| row.source == source))
            .map(|row| row.ability);
        if !track && previous.is_none() {
            return;
        }
        let ability = if !self.has_live_program_grant(source) {
            ProvidedAbility::Suppressed
        } else if !track && previous == Some(ProvidedAbility::Printed) {
            return;
        } else {
            ProvidedAbility::Acquired(self.next_role_timestamp())
        };
        let rows = self.state.copy_grant_origins.get_or_insert_default();
        if let Some(row) = rows.iter_mut().find(|row| row.source == source) {
            row.ability = ability;
        } else {
            rows.push(GrantOrigin { source, ability });
        }
    }
    pub(super) fn refresh_copy_grant_availability(&mut self) {
        self.refresh_graveyard_borrowing();
        let Some(rows) = &self.state.copy_grant_origins else {
            return;
        };
        let changed: Vec<_> = rows
            .iter()
            .filter(|row| {
                let object = &self.state.objects[row.source.card as usize];
                // Phasing a bearer and its Equipment together preserves their
                // attachment and ability history (CR 702.26d/g/j).
                !(object.zone == Zone::PhasedOut && object.phased_out_indirectly)
                    && (row.ability != ProvidedAbility::Suppressed)
                        != self.has_live_program_grant(row.source)
            })
            .map(|row| row.source)
            .collect();
        for source in changed {
            self.renew_copy_grant_origin(source, false);
        }
    }
    pub(super) fn forget_copy_grant_origin(&mut self, source: ObjectRef) {
        if let Some(rows) = &mut self.state.copy_grant_origins {
            rows.retain(|row| row.source != source);
            if rows.is_empty() {
                self.state.copy_grant_origins = None;
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn program_grant_active<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
) -> bool {
    use crate::cards::StaticAbilityFragment as F;
    if world.object(source.card).zone != Zone::Battlefield || world.reference(source.card) != source
    {
        return false;
    }
    let mut printed = None;
    world
        .definition(source.card)
        .static_ability_groups()
        .iter()
        .filter(|group| entry_modes::group_enabled(world, source, group))
        .flat_map(|group| group.fragments)
        .any(|fragment| {
            if let F::SourceCelebrationCreatureForm { activation, .. } = *fragment {
                return world.source_activation_template_available(source.card, activation);
            }
            if let F::HarnessedTrigger(_) = fragment {
                return world.harnessed(source.card)
                    && world.printed_abilities_available(source.card);
            }
            (matches!(fragment, F::SourceEntryModeActivation { mode, .. }
                if entry_modes::active_mode(world, source) == Some(*mode))
                || matches!(
                    fragment,
                    F::AttachmentTrigger(_)
                        | F::AttachmentConditionalTrigger { .. }
                        | F::SourceConditionalWard { .. }
                        | F::ConditionalWard { .. }
                        | F::CounterBearingPermanentWard { .. }
                        | F::ControlledPermanentWard { .. }
                        | F::OwnTurnSourceAndKindCreatureWard { .. }
                        | F::ControlledTransformedKeywordsAndWard { .. }
                        | F::ControlledCreatureTrigger { .. }
                        | F::OwnedCommanderCreatureTrigger { .. }
                        | F::ControlledCreatureSubtypeEntryTrigger { .. }
                        | F::ControlledCreatureSubtypeAttackTrigger { .. }
                        | F::OpposingCreatureTargetTrigger { .. }
                        | F::ControlledArtifactCreatureTrigger { .. }
                        | F::OtherEnchantmentStepTrigger(_)
                        | F::OtherControlledColoredCreatureTapTrigger { .. }
                        | F::ControlledSubtypeCastTrigger { .. }
                        | F::SourceMaxSpeedActivation(_)
                        | F::SourceConditionalActivation { .. }
                        | F::AttachmentActivation { .. }
                        | F::AttachmentConditionalActivation { .. }
                        | F::ControlledPlaneswalkerActivation(_)
                        | F::ControlledArtifactFood(_)
                        | F::OtherCreaturesFood(_)
                        | F::ControlledArtifactActivation(_)
                        | F::ControlledLandActivation(_)
                        | F::GraveyardArtifactActivation(_)
                        | F::GraveyardCreatureScavenge(_)
                        | F::HandCreatureActivation(_)
                        | F::ControlledCreatureActivation(_)
                        | F::ControlledCreatureKeywordActivation { .. }
                        | F::ControlledSubtypeActivation { .. }
                        | F::SubtypeActivation { .. }
                        | F::ControlledNontokenCreatureActivation(_)
                        | F::ControlledFaceDownCreatureActivation(_)
                        | F::OtherControlledSubtypeTapManaActivation { .. }
                        | F::ControlledPlaneswalkerAttackLimit
                        | F::GrantInstantSorceryStorm { .. }
                        | F::CascadeFromHand { .. }
                        | F::HandMiracle { .. }
                ))
                && *printed.get_or_insert_with(|| world.printed_abilities_available(source.card))
        })
}
