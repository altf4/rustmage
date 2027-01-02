//! Immutable as-though casting permissions, indexed with battlefield statics.
use super::*;
use crate::cards::{CastFilter, CountFilter, SelfCastTiming};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CastTiming {
    Unavailable,
    Unrestricted,
    AtMostX(u32),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastTiming {
    pub(super) fn available(self) -> bool {
        self != Self::Unavailable
    }
    pub(super) fn maximum_x(self) -> Option<u32> {
        match self {
            Self::AtMostX(maximum) => Some(maximum),
            _ => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn self_cast_timing_applies<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    condition: SelfCastTiming,
) -> bool {
    match condition {
        SelfCastTiming::AsThoughFlashAtMostX(_)
        | SelfCastTiming::AsThoughFlashWithGraveyardKinds { .. } => false,
        SelfCastTiming::ControlCreaturePowerAtLeast(minimum) => {
            world.controlled_creature_power_at_least(actor, None, minimum) > 0
        }
        SelfCastTiming::ControlPermanentColors(mask) => {
            (0..world.game().state.objects.len()).any(|index| {
                let id = index as CardId;
                let object = world.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == actor
                    && world.colors(id) & mask != 0
            })
        }
        SelfCastTiming::ControlSubtype(subtype)
        | SelfCastTiming::FlashWhileControlSubtype(subtype) => {
            (0..world.game().state.objects.len()).any(|id| {
                let id = id as CardId;
                let object = world.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == actor
                    && world.subtypes(id).has(world.definition(id), subtype)
            })
        }
        SelfCastTiming::FlashWhileControlKeyword(keyword) => {
            let query = characteristic_query::CharacteristicQuery::in_world(world);
            (0..world.game().state.objects.len()).any(|id| {
                let id = id as CardId;
                let object = world.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == actor
                    && query.keywords(id).contains(keyword)
            })
        }
        SelfCastTiming::FlashAfterCrime => {
            world.game().state.players[actor.index()].committed_crime_this_turn
        }
        SelfCastTiming::FlashWithGraveyardManaValues(minimum) => {
            let minimum = usize::from(minimum);
            let mut values = linear::IdSet::default();
            minimum == 0
                || (0..world.game().state.objects.len()).any(|id| {
                    let id = id as CardId;
                    let object = world.object(id);
                    object.zone == Zone::Graveyard
                        && object.owner == actor
                        && object.is_card()
                        && values.insert(world.mana_value(id))
                        && values.len() == minimum
                })
        }
        SelfCastTiming::AsThoughFlashWithGraveyardSubtype { subtype, minimum } => {
            let minimum = usize::from(minimum);
            (0..world.game().state.objects.len())
                .map(|id| id as CardId)
                .filter(|&id| {
                    let object = world.object(id);
                    object.zone == Zone::Graveyard
                        && object.owner == actor
                        && object.is_card()
                        && world.subtypes(id).has(world.definition(id), subtype)
                })
                .take(minimum)
                .count()
                == minimum
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Sorcery timing as a rule restriction, including actual priority and no
    /// suspended resolution. A separate permission to cast does not satisfy it.
    pub(super) fn has_true_sorcery_timing(&self, actor: Player) -> bool {
        self.state.active == actor
            && self.state.priority == actor
            && matches!(self.state.pending, Pending::Priority)
            && matches!(self.state.step, Step::Main1 | Step::Main2)
            && self.state.stack.is_empty()
            && self.state.resolving.is_none()
    }

    pub(super) fn cast_timing_granted(
        &self,
        actor: Player,
        object: ObjectRef,
        chosen: Card,
    ) -> bool {
        self.cast_timing_granted_with_types(actor, object, chosen, &[])
    }
    pub(super) fn cast_timing_granted_with_types(
        &self,
        actor: Player,
        object: ObjectRef,
        chosen: Card,
        additional_types: &[&str],
    ) -> bool {
        self.as_though_cast_timing(actor, object, chosen, additional_types)
            .available()
    }
    pub(super) fn spell_cast_timing(
        &self,
        actor: Player,
        object: ObjectRef,
        chosen: Card,
        sorcery: bool,
        route_grants_flash: bool,
        additional_types: &[&str],
    ) -> CastTiming {
        if sorcery
            || route_grants_flash
            || chosen.is_instant()
            || chosen.keywords().contains(Keywords::FLASH)
        {
            CastTiming::Unrestricted
        } else {
            self.as_though_cast_timing(actor, object, chosen, additional_types)
        }
    }
    fn active_static_cast_timing_filters(&self, actor: Player) -> std::rc::Rc<Vec<CastFilter>> {
        ability_evaluation::static_cast_timing_filters(self, actor, || {
            let mut filters = Vec::new();
            let mut active = linear::IdSet::default();
            // A definition's first eligible copy contributes its printed
            // filters in order. Earlier inactive copies leave it eligible.
            for &source in legality_work::rows(&self.state.static_sources) {
                legality_work::cast_timing_provider_row();
                let provider = &self.state.objects[source as usize];
                let definition = provider.card.index() as u128;
                if active.contains(definition)
                    || !self.on_battlefield(source)
                    || (provider.controller != actor
                        && !provider.card.cast_timing_grants_all_players())
                {
                    continue;
                }
                let mut grants = provider.card.cast_timing_grants();
                let Some(first) = grants.next() else { continue };
                if !self.printed_abilities_available(source)
                    || (provider.card.cast_timing_requires_opponent_spell()
                        && self.state.players[actor.other().index()].spells_cast_this_turn == 0)
                    || !self.step_guard(
                        provider.card.cast_timing_guard(),
                        actor,
                        self.object_ref(source),
                        provider.tapped,
                    )
                {
                    continue;
                }
                active.insert(definition);
                for &filter in std::iter::once(first).chain(grants) {
                    legality_work::charge(1);
                    filters.push(filter);
                }
            }
            filters
        })
    }

    fn as_though_cast_timing(
        &self,
        actor: Player,
        object: ObjectRef,
        chosen: Card,
        additional_types: &[&str],
    ) -> CastTiming {
        // CR 601.3b permits considering declaration choices before beginning a cast.
        // Keep an X-dependent permission conditional until the declaration is made.
        let own_timing = chosen.self_cast_timing();
        let effective_kinds =
            std::cell::LazyCell::new(|| self.spell_face_kinds_for(actor, object, chosen));
        let temporary_kinds = self.temporary_flash_kinds(actor);
        let legendary = std::cell::LazyCell::new(|| self.spell_face_legendary(object, chosen));
        let has_subtype = |subtype: &str| {
            additional_types.contains(&subtype)
                || self.proposed_spell_has_subtype(actor, object, chosen, subtype)
        };
        let own_timing_applies = own_timing.is_some_and(|condition| match condition {
            SelfCastTiming::AsThoughFlashWithGraveyardKinds { kinds, minimum } => {
                minimum == 0
                    || self.count_filter_in_world(
                        self,
                        CountFilter::in_your_graveyard(kinds),
                        object,
                        actor,
                    ) >= i128::from(minimum)
            }
            condition => self_cast_timing_applies(self, actor, condition),
        });
        if own_timing_applies
            || chosen.is_creature()
                && self
                    .state
                    .roles
                    .as_ref()
                    .is_some_and(|r| r.creature_flash_and_entry_counters[actor.index()] != 0)
            || (!chosen.is_land()
                && (temporary_kinds == u16::MAX
                    || temporary_kinds != 0 && temporary_kinds & *effective_kinds != 0))
            || (!chosen.is_land()
                && self
                    .temporary_flash_subtypes(actor.index())
                    .iter()
                    .copied()
                    .any(has_subtype))
            || legality_work::rows(&self.active_static_cast_timing_filters(actor))
                .iter()
                .any(|filter| {
                    filter.matches_characteristics_with_legendary(
                        chosen,
                        chosen.fixed_mana_value(),
                        *effective_kinds,
                        has_subtype,
                        |wanted| chosen.keywords().intersects(wanted),
                        || *legendary,
                    )
                })
        {
            CastTiming::Unrestricted
        } else if let Some(SelfCastTiming::AsThoughFlashAtMostX(maximum)) = own_timing {
            CastTiming::AtMostX(maximum)
        } else {
            CastTiming::Unavailable
        }
    }
    pub(super) fn announcement_timing_maximum_x(&self, announcement: &Announcement) -> Option<u32> {
        let item = &announcement.item;
        let cast = item.cast?;
        let source = item.source?;
        source.card.as_though_flash_maximum_x()?;
        let sorcery = self.state.active == item.controller
            && matches!(self.state.step, Step::Main1 | Step::Main2)
            && self.state.stack.is_empty();
        let independent_timing = self.state.resolving.is_some()
            || cast.method == CastMethod::Sneak
            || cast.flash_surcharge
            || matches!(
                announcement.limited_cast_permission.as_deref(),
                Some(LimitedCastPermission::LinkedExilePaid(grant)) if grant.grants_flash
            );
        self.spell_cast_timing(
            item.controller,
            source.object,
            source.card,
            sorcery,
            independent_timing,
            self.cast_added_creature_types(source.object),
        )
        .maximum_x()
    }
}
