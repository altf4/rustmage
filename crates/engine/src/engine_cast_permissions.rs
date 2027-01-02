//! Exact, owned graveyard permissions and hand-only alternative casting costs.
use super::*;
use crate::cards::{CastFilter, StaticAbilityFragment};
use std::collections::HashSet;

pub(super) type SourceCastNameBans = HashSet<&'static str>;

impl Object {
    // CR 702.102a. Only an offer from the caster's own hand can add the
    // fused face. Each route still checks the proposed spell's eligibility.
    fn fused_face(&self, actor: Player) -> Option<CastFace> {
        (self.zone == Zone::Hand && self.owner == actor && self.card.fuse_faces().is_some())
            .then_some(CastFace::Fused)
    }

    pub(super) fn cast_faces(&self, actor: Player) -> impl Iterator<Item = CastFace> + use<> {
        CastFace::choices(self.card).chain(self.fused_face(actor))
    }

    pub(super) fn paid_cast_faces(&self, actor: Player) -> impl Iterator<Item = CastFace> + use<> {
        CastFace::paid_choices(self.card).chain(self.fused_face(actor))
    }
}

#[cfg(feature = "test-support")]
thread_local! {
    static LEGENDARY_CAST_SCAN_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_legendary_cast_scan_rows() -> usize {
        LEGENDARY_CAST_SCAN_ROWS.replace(0)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(super) struct OriginAlternative {
    pub granted_warp: Option<ManaCost>,
    pub exile_play_surcharge: u32,
    pub mana_base: Option<ManaCost>,
    pub printed_mana_alternative: bool,
    pub treasure_mana_only: bool,
    pub evidence_threshold: Option<u64>,
    pub graveyard_exile: Option<u8>,
    pub emerge: Option<emerge::Donor>,
    pub linked_exile_paid: Option<linked_source_casts::LinkedExilePaidCast>,
    pub paid_graveyard: Option<PaidGraveyardCastPermission>,
    pub library_top: Option<LibraryTopCastPermission>,
    pub graveyard_source: Option<source_permissions::GraveyardSourcePlay>,
    pub origin_discard: bool,
    pub exact_paid_resolution_offer: bool,
    pub limited_free_library_top: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GraveyardCastPermissionView {
    pub object: ObjectRef,
    pub player: Player,
    pub kind: GraveyardCastKind,
    /// None until the player begins their next actual turn.
    pub expires_turn: Option<u32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl GraveyardCastPermissionView {
    pub(super) fn available_at(&self, turn: u32) -> bool {
        self.expires_turn.is_none_or(|expires| expires >= turn)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<GraveyardCastPermissionView>>;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<GraveyardCastPermissionView>>()
            + rows.len() * std::mem::size_of::<GraveyardCastPermissionView>()
    })
}
#[derive(Clone, Copy, Default)]
pub(super) struct StaticCastRestrictions {
    permanent: bool,
    pub nonhand: bool,
    library: bool,
    graveyard: bool,
    noncreature_graveyard_or_exile: bool,
    noncreature_count: bool,
    minimum_mana_value: u64,
    odd_mana_values_only: bool,
}

#[derive(Clone, Copy)]
pub(super) enum NoncreatureCastLimit {
    Unlimited,
    Forbidden,
    Maximum(u64),
}

impl NoncreatureCastLimit {
    fn allows(self, value: u64) -> bool {
        match self {
            Self::Unlimited => true,
            Self::Forbidden => false,
            Self::Maximum(maximum) => value <= maximum,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn own_turn_free_hand_cast(fragment: &StaticAbilityFragment) -> bool {
    matches!(
        fragment,
        StaticAbilityFragment::OwnTurnFreeHandInstantSorcery
            | StaticAbilityFragment::OwnTurnFreeHandOrLibraryTop
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn creature_count_free_hand_cast(fragment: &StaticAbilityFragment) -> bool {
    matches!(
        fragment,
        StaticAbilityFragment::FreeHandCastAtMostControlledCreatures
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn free_hand_cast(fragment: &StaticAbilityFragment) -> bool {
    matches!(fragment, StaticAbilityFragment::FreeHandCast)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn noncreature_casting_prohibited_for(&self, actor: Player) -> bool {
        if self.state.noncreature_casting_prohibited
            || self.has_timed_noncreature_cast_prohibition(actor)
            || matches!(
                self.noncreature_cast_limit(actor),
                NoncreatureCastLimit::Forbidden
            )
        {
            return true;
        }
        let player = &self.state.players[actor.index()];
        player.spells_cast_this_turn > player.creature_spells_cast_this_turn
            && self.static_cast_restrictions(actor).noncreature_count
    }

    pub(super) fn static_cast_restrictions(&self, actor: Player) -> StaticCastRestrictions {
        use StaticAbilityFragment::{
            CastFromGraveyardOrLibraryProhibited, CastFromGraveyardProhibited,
            ControllerCannotCastPermanentSpells, NoncreatureGraveyardOrExileCastsProhibited,
            NoncreatureSpellCastLimit, OpponentNonhandCastProhibited,
            OpponentSpellMinimumManaValue, OpponentSpellsMustHaveOddManaValue,
        };

        ability_evaluation::static_cast_restrictions(self, actor, || {
            let player = &self.state.players[actor.index()];
            let count = player
                .spells_cast_this_turn
                .saturating_sub(player.creature_spells_cast_this_turn);
            let mut restrictions = StaticCastRestrictions::default();
            for &source in legality_work::rows(&self.state.static_sources) {
                legality_work::relation_reads(1);
                let provider = &self.state.objects[source as usize];
                if provider.controller == actor {
                    restrictions.permanent = restrictions.permanent
                        || self.active_rule_fragment(source, |fragment| {
                            matches!(fragment, ControllerCannotCastPermanentSpells)
                        });
                } else {
                    restrictions.nonhand = restrictions.nonhand
                        || self.active_rule_fragment(source, |fragment| {
                            matches!(fragment, OpponentNonhandCastProhibited)
                        });
                    restrictions.odd_mana_values_only = restrictions.odd_mana_values_only
                        || self.active_rule_fragment(source, |fragment| {
                            matches!(fragment, OpponentSpellsMustHaveOddManaValue)
                        });
                    for &fragment in provider.card.static_fragments() {
                        if let OpponentSpellMinimumManaValue(minimum) = fragment
                            && minimum > restrictions.minimum_mana_value
                            && self.active_rule_fragment(source, |candidate| {
                                matches!(*candidate, OpponentSpellMinimumManaValue(value) if value == minimum)
                            })
                        {
                            restrictions.minimum_mana_value = minimum;
                        }
                    }
                }
                restrictions.library = restrictions.library
                    || self.active_rule_fragment(source, |fragment| {
                        matches!(fragment, CastFromGraveyardOrLibraryProhibited)
                    });
                restrictions.graveyard = restrictions.library
                    || restrictions.graveyard
                    || self.active_rule_fragment(source, |fragment| {
                        matches!(fragment, CastFromGraveyardProhibited)
                    });
                restrictions.noncreature_graveyard_or_exile = restrictions
                    .noncreature_graveyard_or_exile
                    || self.active_rule_fragment(source, |fragment| {
                        matches!(fragment, NoncreatureGraveyardOrExileCastsProhibited)
                    });
                restrictions.noncreature_count = restrictions.noncreature_count
                    || count > 0 && self.active_rule_fragment(source, |fragment| {
                        matches!(*fragment, NoncreatureSpellCastLimit(maximum) if count >= maximum.get())
                    });
            }
            restrictions
        })
    }

    fn noncreature_cast_limit(&self, actor: Player) -> NoncreatureCastLimit {
        use StaticAbilityFragment::{
            ControllerCannotCastNoncreatureSpells, EmblemOpponentsCannotCastNoncreatureSpells,
            OpponentNoncreatureSpellManaValueLimitedByLands,
        };
        ability_evaluation::noncreature_cast_limit(self, actor, || {
            let mut limited_by_lands = false;
            for &source in legality_work::rows(&self.state.static_sources) {
                let provider = &self.state.objects[source as usize];
                if provider.controller == actor {
                    if self.active_rule_fragment(source, |f| {
                        matches!(f, ControllerCannotCastNoncreatureSpells)
                    }) {
                        return NoncreatureCastLimit::Forbidden;
                    }
                } else {
                    if provider.zone == Zone::Command
                        && provider.card.is_emblem()
                        && provider
                            .card
                            .static_fragments()
                            .any(|f| matches!(f, EmblemOpponentsCannotCastNoncreatureSpells))
                    {
                        return NoncreatureCastLimit::Forbidden;
                    }
                    limited_by_lands = limited_by_lands
                        || self.active_rule_fragment(source, |f| {
                            matches!(f, OpponentNoncreatureSpellManaValueLimitedByLands)
                        });
                }
            }
            if !limited_by_lands {
                return NoncreatureCastLimit::Unlimited;
            }
            legality_work::charge(self.state.objects.len());
            let lands = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|&(id, permanent)| {
                    permanent.zone == Zone::Battlefield
                        && permanent.controller == actor
                        && self.current_kinds(id as CardId) & 2 != 0
                })
                .count();
            NoncreatureCastLimit::Maximum(u64::try_from(lands).capacity("controlled land count"))
        })
    }

    pub(super) fn spell_kind_and_value_allowed(
        &self,
        actor: Player,
        kinds: u16,
        value: u64,
    ) -> bool {
        let restrictions = self.static_cast_restrictions(actor);
        value >= restrictions.minimum_mana_value
            && (!restrictions.odd_mana_values_only || !value.is_multiple_of(2))
            && (kinds & 1 != 0 || self.noncreature_cast_limit(actor).allows(value))
    }

    pub(super) fn spell_cast_requires_odd_mana_value(&self, actor: Player) -> bool {
        self.static_cast_restrictions(actor).odd_mana_values_only
    }

    /// Use the transforming spell's physical front for mana value only.
    fn spell_mana_value_face(&self, object: ObjectRef, definition: Card) -> Card {
        let physical = self.state.objects[object.card as usize].card;
        if physical.transforming_double_face()
            && CastFace::Back.definition(physical) == Some(definition)
        {
            physical
        } else {
            definition
        }
    }

    pub(super) fn chosen_cast_value_allowed(&self, item: &SpellView) -> bool {
        if item.kind != StackKind::Spell || item.is_copy {
            return true;
        }
        item.source.is_none_or(|source| {
            self.spell_kind_and_value_allowed(
                item.controller,
                self.spell_face_kinds(source.object, source.card),
                item.mana_value(),
            )
        })
    }

    /// Admissible printed X bounds. Variable payments and discounts do not
    /// change the proposed spell's printed mana value.
    pub(super) fn cast_x_bounds(
        &self,
        actor: Player,
        object: ObjectRef,
        definition: Card,
    ) -> Option<(u32, u32)> {
        let restrictions = self.static_cast_restrictions(actor);
        let minimum_value = restrictions.minimum_mana_value;
        let limit = match self.noncreature_cast_limit(actor) {
            NoncreatureCastLimit::Unlimited => NoncreatureCastLimit::Unlimited,
            _ if self.spell_face_kinds(object, definition) & 1 != 0 => {
                NoncreatureCastLimit::Unlimited
            }
            NoncreatureCastLimit::Forbidden => return None,
            limit => limit,
        };
        if minimum_value == 0
            && !restrictions.odd_mana_values_only
            && matches!(limit, NoncreatureCastLimit::Unlimited)
        {
            return Some((0, u32::MAX));
        }

        let mana_face = self.spell_mana_value_face(object, definition);
        let fixed = mana_face.fixed_mana_value();
        let symbols = u64::from(mana_face.x_symbols());
        if restrictions.odd_mana_values_only && symbols.is_multiple_of(2) && fixed.is_multiple_of(2)
        {
            return None;
        }
        if symbols == 0 {
            return (minimum_value <= fixed && limit.allows(fixed)).then_some((0, u32::MAX));
        }
        let minimum = u32::try_from(minimum_value.saturating_sub(fixed).div_ceil(symbols)).ok()?;
        let maximum = match limit {
            NoncreatureCastLimit::Maximum(value) => {
                u32::try_from(value.checked_sub(fixed)? / symbols).unwrap_or(u32::MAX)
            }
            _ => u32::MAX,
        };
        (minimum <= maximum).then_some((minimum, maximum))
    }

    /// Check origin and the minimum possible announced spell characteristics.
    pub(super) fn spell_origin_prohibited(
        &self,
        actor: Player,
        card: CardId,
        definition: Card,
    ) -> bool {
        let object = self.object_ref(card);
        // CR 205.4e restricts the proposed face. Once a legal proposal put the
        // spell on the stack, the same query also runs inside cost payment.
        if self.state.objects[card as usize].zone != Zone::Stack
            && self.spell_face_legendary(object, definition)
            && self.spell_face_kinds(object, definition) & (4 | 8) != 0
            && !self.controls_legendary_spell_enabler(actor)
        {
            return true;
        }
        if self.cast_x_bounds(actor, object, definition).is_none() {
            return true;
        }
        let prohibited_kinds = self.prohibited_spell_kinds(actor);
        if prohibited_kinds != 0
            && self.spell_face_kinds_for(actor, self.object_ref(card), definition)
                & prohibited_kinds
                != 0
        {
            return true;
        }
        let proposed_name = || {
            self.copy_recipe(self.object_ref(card))
                .and_then(|recipe| recipe.overrides?.name)
                .unwrap_or_else(|| definition.name())
        };
        let linked = self
            .state
            .linked_choices
            .as_ref()
            .filter(|state| !state.links.is_empty() || !state.ability_exile_links.is_empty());
        let timed_names = self.state.roles.as_ref().is_some_and(|roles| {
            roles.owner_cast_prohibitions.is_some()
                || roles.prohibited_opponent_cast_names.is_some()
        });
        if (timed_names || linked.is_some() || self.state.entry_values.is_some()) && {
            let prohibited = ability_evaluation::source_cast_name_bans(self, actor, || {
                self.source_cast_name_bans(actor, linked.map(Box::as_ref))
            });
            !prohibited.is_empty()
                && linear::name_keys(proposed_name()).any(|key| prohibited.contains(key))
        } {
            return true;
        }
        let prohibited = self.prohibited_cast_values(actor);
        if !prohibited.is_empty()
            && definition.x_symbols() == 0
            && prohibited.contains(&definition.fixed_mana_value())
        {
            return true;
        }
        let static_restrictions = self.static_cast_restrictions(actor);
        if static_restrictions.permanent
            && self.spell_face_kinds_for(actor, object, definition) & crate::cards::PERMANENT_KINDS
                != 0
        {
            return true;
        }
        let origin = self.spell_origin(card);
        // A permission to cast from another zone cannot override the printed
        // restriction. This also checks the recorded origin during payment.
        if definition.fuse_faces().is_some()
            && (origin != Zone::Hand || self.state.objects[card as usize].owner != actor)
        {
            return true;
        }
        if origin != Zone::Graveyard && definition.has_aftermath() {
            return true;
        }
        if origin == Zone::Hand && self.hand_play_prohibited(actor) {
            return true;
        }
        if (origin != Zone::Hand || self.state.objects[card as usize].owner != actor)
            && self.nonhand_cast_prohibited(actor)
        {
            return true;
        }
        if (origin == Zone::Library && static_restrictions.library)
            || (origin == Zone::Graveyard && static_restrictions.graveyard)
        {
            return true;
        }
        let restricted_origin = matches!(origin, Zone::Graveyard | Zone::Exile);
        let restricted = self.noncreature_casting_prohibited_for(actor);
        if (!restricted_origin && !restricted) || self.spell_face_kinds(object, definition) & 1 != 0
        {
            return false;
        }
        restricted || static_restrictions.noncreature_graveyard_or_exile
    }
    fn source_cast_name_bans(
        &self,
        actor: Player,
        linked: Option<&linked_choices::ChoiceState>,
    ) -> SourceCastNameBans {
        let mut names = SourceCastNameBans::new();
        // Collect timed and source-dependent restrictions once per actor and
        // visit. Check the proposed spell face, independent of who owns it.
        if let Some(roles) = &self.state.roles {
            if let Some(bans) = &roles.owner_cast_prohibitions {
                for row in bans {
                    legality_work::relation_reads(1);
                    if row.player == actor {
                        names.extend(linear::name_keys(row.name));
                    }
                }
            }
            if let Some(bans) = &roles.prohibited_opponent_cast_names {
                for &(controller, name) in bans {
                    legality_work::relation_reads(1);
                    if controller != actor {
                        names.extend(linear::name_keys(name.as_str()));
                    }
                }
            }
        }
        if let Some(rows) = &self.state.entry_values {
            for row in rows.iter() {
                let EntryChoiceValue::CardName(name) = row.value else {
                    continue;
                };
                legality_work::relation_reads(1);
                let id = row.object.card;
                let source = &self.state.objects[id as usize];
                if source.zone == Zone::Battlefield
                    && source.controller != actor
                    && self.object_ref(id) == row.object
                    && row.origin == self.copy_ability_origin(row.object)
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::OpponentCannotCastChosenName
                        )
                    })
                {
                    names.extend(linear::name_keys(name.as_str()));
                }
            }
        }
        let Some(state) = linked else {
            return names;
        };
        let ordinary_links = state.links.iter().map(|link| (None, link));
        let ability_links = state
            .ability_exile_links
            .iter()
            .map(|row| (Some(row.link), &row.exile));
        for (ability_link, link) in ordinary_links.chain(ability_links) {
            legality_work::relation_reads(1);
            let source = link.source;
            if self.state.objects[source.card as usize].controller != actor
                && link.acquired_link_cohort.is_none()
                && self.object_ref(source.card) == source
                && self.is_exact_face_up_exile_card(link.exiled)
                && self.copy_ability_origin(source) == link.ability_origin
                && self.active_rule_fragment(source.card, |fragment| {
                    match (fragment, ability_link) {
                        (StaticAbilityFragment::OpponentCannotCastLinkedNames, None) => true,
                        (
                            StaticAbilityFragment::OpponentCannotCastAbilityLinkedNames(expected),
                            Some(actual),
                        ) => *expected == actual,
                        _ => false,
                    }
                })
            {
                names.extend(linear::name_keys(self.object_name(link.exiled.card)));
            }
        }
        names
    }

    fn controls_legendary_spell_enabler(&self, actor: Player) -> bool {
        ability_evaluation::legendary_cast_enabler(self, actor, || {
            self.state
                .objects
                .iter()
                .enumerate()
                .any(|(index, object)| {
                    #[cfg(feature = "test-support")]
                    LEGENDARY_CAST_SCAN_ROWS.set(LEGENDARY_CAST_SCAN_ROWS.get().saturating_add(1));
                    legality_work::relation_reads(1);
                    let id = index as CardId;
                    object.zone == Zone::Battlefield
                        && object.controller == actor
                        && ability_world::CharacteristicWorld::legendary(self, id)
                        && self.current_kinds(id) & (1 | crate::cards::PLANESWALKER_KIND) != 0
                })
        })
    }

    pub(super) fn spell_cast_requirements_hold(
        &self,
        actor: Player,
        id: CardId,
        definition: Card,
    ) -> bool {
        let guard = definition.self_cast_guard();
        if guard != StepGuard::Always
            && !self.step_guard(
                guard,
                actor,
                self.object_ref(id),
                self.state.objects[id as usize].tapped,
            )
        {
            return false;
        }
        if definition.cast_after_first_three_turns()
            && actor == self.state.active
            && (1..=3).contains(&self.state.players[actor.index()].turns_started)
        {
            return false;
        }
        let minimum = usize::from(definition.cast_graveyard_minimum());
        if minimum == 0 {
            return true;
        }
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(index, object)| {
                *index != id as usize
                    && object.owner == actor
                    && object.zone == Zone::Graveyard
                    && !object.is_token()
                    && !object.is_spell_copy()
            })
            .take(minimum)
            .count()
            >= minimum
    }

    /// Each unused permission and whether it covers all hand and library-top
    /// spells. The narrower alternative covers only instants and sorceries in hand.
    pub(super) fn limited_free_hand_permissions(&self, player: Player) -> Vec<(ObjectRef, bool)> {
        if player != self.state.active {
            return Vec::new();
        }
        let used = self
            .state
            .used_free_hand_permissions
            .as_deref()
            .map_or_else(linear::IdSet::default, |rows| linear::IdSet::objects(rows));
        legality_work::rows(&self.state.static_sources)
            .iter()
            .filter_map(|&id| {
                let object = &self.state.objects[id as usize];
                let reference = self.object_ref(id);
                if object.controller != player
                    || object.zone != Zone::Battlefield
                    || !object.card.static_fragments().any(own_turn_free_hand_cast)
                    || used.contains(linear::identity(Some(reference)))
                {
                    return None;
                }
                let hand_or_top = self.active_rule_fragment(id, |fragment| {
                    matches!(fragment, StaticAbilityFragment::OwnTurnFreeHandOrLibraryTop)
                });
                (hand_or_top
                    || self.active_rule_fragment(id, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::OwnTurnFreeHandInstantSorcery
                        )
                    }))
                .then_some((reference, hand_or_top))
            })
            .collect()
    }
    pub(super) fn visit_limited_free_casts(
        &self,
        player: Player,
        id: CardId,
        sorcery: bool,
        permissions: &[(ObjectRef, bool)],
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let card = &self.state.objects[id as usize];
        let from_top = card.zone == Zone::Library && self.top_library_card(player) == Some(id);
        if permissions.is_empty() || !card.is_card() || (card.zone != Zone::Hand && !from_top) {
            return false;
        }
        for face in card.cast_faces(player) {
            let Some(definition) = face.definition(card.card).filter(|d| !d.is_land()) else {
                continue;
            };
            let narrow = !from_top && CastFilter::InstantSorcery.matches(definition);
            if !narrow && !permissions.iter().any(|&(_, hand_or_top)| hand_or_top) {
                continue;
            }
            for flash_surcharge in [false, true] {
                if !self.permitted_cast_with_alternative(
                    player,
                    id,
                    CastMethod::Free,
                    face,
                    sorcery,
                    flash_surcharge,
                    None,
                    None,
                    None,
                    false,
                    OriginAlternative {
                        limited_free_library_top: from_top,
                        ..OriginAlternative::default()
                    },
                ) {
                    continue;
                }
                for &(permission, hand_or_top) in permissions {
                    if (hand_or_top || narrow)
                        && emit(Action::AnnounceFreeFromPermission {
                            card: id,
                            face,
                            flash_surcharge,
                            permission,
                        })
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn use_free_hand_permission(&mut self, permission: ObjectRef) {
        let used = self
            .state
            .used_free_hand_permissions
            .get_or_insert_default();
        assert!(!used.contains(&permission));
        used.push(permission);
    }
    pub(super) fn free_hand_cast_available(&self, player: Player) -> bool {
        self.state.static_sources.iter().any(|&id| {
            let object = &self.state.objects[id as usize];
            object.controller == player
                && object.card.static_fragments().any(free_hand_cast)
                && match object.zone {
                    Zone::Battlefield => self.printed_abilities_available(id),
                    Zone::Command => object.card.is_emblem(),
                    _ => false,
                }
        })
    }
    /// Evaluate against the selected spell face at announcement, before any
    /// additional cost can remove creatures. A free X spell has X equal to zero.
    pub(super) fn creature_count_free_hand_cast_available(
        &self,
        player: Player,
        definition: Card,
    ) -> bool {
        let count = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, object)| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && self.is_creature(*id as CardId)
            })
            .count();
        if u128::from(definition.fixed_mana_value()) > count as u128 {
            return false;
        }
        self.state.static_sources.iter().any(|&id| {
            let object = &self.state.objects[id as usize];
            object.zone == Zone::Battlefield
                && object.controller == player
                && object
                    .card
                    .static_fragments()
                    .any(creature_count_free_hand_cast)
                && self.continuous_fragment_available(id, creature_count_free_hand_cast)
        })
    }
    pub(super) fn has_graveyard_cast(
        &self,
        player: Player,
        card: CardId,
        kind: GraveyardCastKind,
    ) -> bool {
        self.has_graveyard_cast_with_definition(
            player,
            card,
            kind,
            self.state.objects[card as usize].card,
        )
    }

    pub(super) fn has_graveyard_cast_with_definition(
        &self,
        player: Player,
        card: CardId,
        kind: GraveyardCastKind,
        spell: Card,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        object.zone == Zone::Graveyard
            && object.owner == player
            && object.is_card()
            && (kind != GraveyardCastKind::Play
                || !cast_origins::graveyard_land_plays_prohibited(self, player)
                    && !ability_world::CharacteristicWorld::direct_entry_prohibited(self, card))
            && ((kind == GraveyardCastKind::Cast && spell.has_aftermath())
                || (kind == GraveyardCastKind::Play
                    && object.card.is_land()
                    && object.card.has_mayhem_land()
                    && self.discarded_to_graveyard_this_turn(card))
                || (kind == GraveyardCastKind::Cast
                    && self.turn_graveyard_spells_and_exile_cards(player))
                || (kind == GraveyardCastKind::Cast
                    && !spell.is_land()
                    && spell.has_cycling()
                    && cast_origins::has_graveyard_origin(self, player, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::CastCyclingSpellsFromGraveyard
                        )
                    }))
                || (kind == GraveyardCastKind::Cast
                    && !spell.is_land()
                    && crate::cards::CastFilter::Permanent.matches(spell)
                    && cast_origins::emblem_permanent_graveyard_origin_available(self, player))
                || (kind == GraveyardCastKind::Cast
                    && object.card.static_fragments().any(|fragment| {
                        matches!(*fragment, StaticAbilityFragment::SelfGraveyardCastIf(condition)
                            if self.stat_value(condition, self.object_ref(card), player) != 0)
                    }))
                || (matches!(kind, GraveyardCastKind::Cast | GraveyardCastKind::Play)
                    && self.state.active == player
                    && cast_origins::has_graveyard_origin(self, player, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::PlayFromGraveyardDuringOwnTurn
                        )
                    }))
                || self
                    .state
                    .graveyard_cast_permissions
                    .as_ref()
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.player == player
                                && row.object == self.object_ref(card)
                                && (row.kind == kind
                                    || (kind == GraveyardCastKind::Cast
                                        && matches!(
                                            row.kind,
                                            GraveyardCastKind::Play | GraveyardCastKind::SelfCast
                                        )))
                                && row.available_at(self.state.turn)
                        })
                    }))
    }
    pub(super) fn has_graveyard_cast_face(
        &self,
        player: Player,
        card: CardId,
        face: CastFace,
    ) -> bool {
        face.definition(self.state.objects[card as usize].card)
            .is_some_and(|spell| {
                self.has_graveyard_cast_with_definition(
                    player,
                    card,
                    GraveyardCastKind::Cast,
                    spell,
                )
            })
            || (face == CastFace::Adventure
                && self.has_graveyard_cast(player, card, GraveyardCastKind::Adventure))
    }
    pub(super) fn ordinary_cast_face_origin_allowed(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        definition: Card,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        match object.zone {
            Zone::Hand => object.owner == actor,
            Zone::Exile => {
                self.can_play_exiled(actor, card)
                    || self.can_cast_exiled_face(actor, card, face, definition)
            }
            Zone::Graveyard => self.has_graveyard_cast_face(actor, card, face),
            Zone::Library => self.can_cast_library_face(actor, card, definition),
            _ => false,
        }
    }

    pub(super) fn visit_split_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if !object.is_card() || !object.card.is_supported() {
            return false;
        }
        object.cast_faces(actor).any(|face| {
            let Some(half) = face.split_half() else {
                return false;
            };
            let definition = face.definition(object.card).or_rollback("split half");
            self.ordinary_cast_face_origin_allowed(actor, card, face, definition)
                && [false, true].into_iter().any(|flash_surcharge| {
                    self.permitted_cast_available(
                        actor,
                        card,
                        CastMethod::Normal,
                        face,
                        sorcery,
                        flash_surcharge,
                    ) && emit(Action::AnnounceSplit {
                        card,
                        half,
                        method: CastMethod::Normal,
                        flash_surcharge,
                    })
                })
        })
    }

    /// Only the printed or self-granted cost, independent of external flashback grants.
    pub(super) fn self_flashback_available(&self, actor: Player, card: CardId) -> bool {
        let object = &self.state.objects[card as usize];
        object.zone == Zone::Graveyard
            && object.owner == actor
            && object.is_card()
            && object.card.flashback_cost().is_some()
            && object.card.flashback_condition().is_none_or(|condition| {
                self.stat_value(condition, self.object_ref(card), actor) != 0
            })
    }

    pub(super) fn visit_granted_flashback_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        allow_surcharge: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        CastFace::choices(self.state.objects[card as usize].card).any(|face| {
            self.visit_granted_flashback_face(player, card, face, sorcery, allow_surcharge, emit)
        })
    }

    pub(super) fn visit_granted_flashback_face(
        &self,
        player: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        allow_surcharge: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let other_face = face != CastFace::Normal && face.split_half().is_none();
        let object = &self.state.objects[card as usize];
        let Some(definition) = face.definition(object.card) else {
            return false;
        };
        if object.zone != Zone::Graveyard
            || object.owner != player
            || !object.is_card()
            || definition.kind_mask() & (4 | 8) == 0
        {
            return false;
        }
        let mut printed =
            !other_face && self.has_graveyard_cast(player, card, GraveyardCastKind::Flashback);
        let zero =
            !other_face && self.has_graveyard_cast(player, card, GraveyardCastKind::FlashbackZero);
        let mut fixed = Vec::new();
        {
            // Continuous grants see the spell being proposed (CR 601.3e).
            let own_turn = self.state.active == player;
            for &source in &self.state.static_sources {
                let provider = &self.state.objects[source as usize];
                if provider.zone != Zone::Battlefield || provider.controller != player {
                    continue;
                }
                for fragment in provider.card.static_fragments() {
                    let available = || {
                        self.continuous_fragment_available(source, |candidate| {
                            std::ptr::eq(fragment, candidate)
                        })
                    };
                    match *fragment {
                        StaticAbilityFragment::GraveyardInstantSorceryFlashback
                            if !printed && available() =>
                        {
                            printed = true;
                        }
                        StaticAbilityFragment::OwnTurnGraveyardFlashbackExceptSubtype(subtype)
                            if own_turn
                                && !printed
                                && !definition.has_subtype(subtype)
                                && available() =>
                        {
                            printed = true;
                        }
                        StaticAbilityFragment::OwnTurnGraveyardSubtypeFlashback {
                            subtype,
                            cost,
                        } if own_turn
                            && !other_face
                            && definition.has_subtype(subtype)
                            && !(zero && cost == ManaCost::ZERO)
                            && available() =>
                        {
                            fixed.push(cost);
                        }
                        _ => {}
                    }
                }
            }
        }
        let methods = printed
            .then_some(CastMethod::GrantedFlashback)
            .into_iter()
            .chain(zero.then_some(CastMethod::GrantedZeroFlashback))
            .chain(
                linear::distinct_costs(fixed)
                    .into_iter()
                    .map(CastMethod::GrantedFixedFlashback),
            );
        for method in methods {
            for flash_surcharge in [false, true] {
                if (allow_surcharge || !flash_surcharge)
                    && self.permitted_cast_available(
                        player,
                        card,
                        method,
                        face,
                        sorcery,
                        flash_surcharge,
                    )
                    && emit(if let Some(half) = face.split_half() {
                        Action::AnnounceSplit {
                            card,
                            half,
                            method,
                            flash_surcharge,
                        }
                    } else {
                        match method {
                            CastMethod::GrantedFlashback if other_face => {
                                Action::AnnounceFaceFlashback {
                                    card,
                                    face,
                                    flash_surcharge,
                                }
                            }
                            CastMethod::GrantedZeroFlashback => {
                                Action::AnnounceGrantedZeroFlashback {
                                    card,
                                    flash_surcharge,
                                }
                            }
                            CastMethod::GrantedFixedFlashback(cost) => {
                                Action::AnnounceGrantedFixedFlashback {
                                    card,
                                    cost,
                                    flash_surcharge,
                                }
                            }
                            _ => Action::AnnounceGrantedFlashback {
                                card,
                                flash_surcharge,
                            },
                        }
                    })
                {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn grant_graveyard_cast(&mut self, item: &SpellView, kind: GraveyardCastKind) {
        for bound in &item.targets {
            if !self.same_target_object(*bound) {
                continue;
            }
            let Target::Card(card) = bound.target else {
                continue;
            };
            if self.state.objects[card as usize].zone != Zone::Graveyard {
                continue;
            }
            self.grant_graveyard_permission(item.controller, self.object_ref(card), kind);
        }
    }
    pub(super) fn grant_graveyard_permission(
        &mut self,
        player: Player,
        object: ObjectRef,
        kind: GraveyardCastKind,
    ) {
        self.grant_graveyard_permission_until(player, object, kind, Some(self.state.turn));
    }
    pub(super) fn grant_source_graveyard_cast(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        self.grant_graveyard_permission(
            item.controller,
            source.object,
            GraveyardCastKind::SelfCast,
        );
    }
    fn grant_graveyard_permission_until(
        &mut self,
        player: Player,
        object: ObjectRef,
        kind: GraveyardCastKind,
        expires_turn: Option<u32>,
    ) {
        let card = &self.state.objects[object.card as usize];
        if self.object_ref(object.card) != object || card.zone != Zone::Graveyard || !card.is_card()
        {
            return;
        }
        if kind == GraveyardCastKind::Adventure
            && (card.owner != player || card.card.adventure_spell().is_none())
        {
            return;
        }
        if kind == GraveyardCastKind::SelfCast && card.owner != player {
            return;
        }
        let row = GraveyardCastPermissionView {
            object,
            player,
            kind,
            expires_turn,
        };
        let rows = self
            .state
            .graveyard_cast_permissions
            .get_or_insert_with(Default::default);
        if !rows.contains(&row) {
            rows.try_reserve(1)
                .capacity("graveyard casting permission allocation exhausted");
            rows.push(row);
        }
    }
    pub(super) fn grant_departed_adventure_until_next_turn(&mut self, item: &SpellView) {
        let Some(movement) = item.source_move.as_ref().filter(|movement| {
            movement.origin == Zone::Battlefield && movement.destination == Zone::Graveyard
        }) else {
            return;
        };
        for object in movement.objects_after() {
            self.grant_graveyard_permission_until(
                item.controller,
                object,
                GraveyardCastKind::Adventure,
                None,
            );
        }
    }
    pub(super) fn grant_milled_play(&mut self, player: Player) {
        let milled = self.state.active_resolution().milled.clone();
        for object in milled {
            if self.object_ref(object.card) != object {
                continue;
            }
            match self.state.objects[object.card as usize].zone {
                Zone::Graveyard => {
                    self.grant_graveyard_permission(player, object, GraveyardCastKind::Play)
                }
                Zone::Exile => self.grant_exile_play_permission(player, object, false),
                _ => (),
            }
        }
    }
    pub(super) fn forget_graveyard_cast_permission(&mut self, object: ObjectRef) {
        if let Some(rows) = &mut self.state.graveyard_cast_permissions {
            rows.retain(|row| row.object != object);
            if rows.is_empty() {
                self.state.graveyard_cast_permissions = None;
            }
        }
    }
    pub(super) fn begin_graveyard_cast_permission_turn(&mut self) {
        if let Some(rows) = &mut self.state.graveyard_cast_permissions {
            for row in rows
                .iter_mut()
                .filter(|row| row.player == self.state.active)
            {
                row.expires_turn.get_or_insert(self.state.turn);
            }
        }
    }
    pub(super) fn expire_graveyard_cast_permissions(&mut self) {
        if let Some(rows) = &mut self.state.graveyard_cast_permissions {
            rows.retain(|row| {
                row.expires_turn
                    .is_none_or(|expires| expires > self.state.turn)
            });
            if rows.is_empty() {
                self.state.graveyard_cast_permissions = None;
            }
        }
    }
    pub(super) fn set_cast_face(&self, item: &mut SpellView, face: CastFace) {
        if face == CastFace::Normal {
            return;
        }
        let physical =
            self.state.objects[item.source.or_rollback("cast spell has source").id as usize].card;
        let definition = face
            .definition(physical)
            .or_rollback("validated spell face");
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.face = face;
        cast.physical_card = Some(physical);
        item.set_source_definition(definition);
        item.source_keywords = definition.info().keywords;
        item.source
            .as_mut()
            .or_rollback("spell source exists")
            .facts
            .card = definition;
        item.source
            .as_mut()
            .or_rollback("spell source exists")
            .facts
            .colors = definition.colors();
        item.source
            .as_mut()
            .or_rollback("spell source exists")
            .facts
            .kinds = definition.kind_mask();
        let facts = &mut item
            .source
            .as_mut()
            .or_rollback("spell source exists")
            .facts;
        facts.power = match (face, definition.effect()) {
            (CastFace::Prototype, Effect::Creature(power, _)) => i128::from(power),
            _ => 0,
        };
    }
    pub(super) fn permitted_cast_available(
        &self,
        actor: Player,
        card: CardId,
        method: CastMethod,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
    ) -> bool {
        self.permitted_cast_with_origin_cost(
            actor,
            card,
            method,
            face,
            sorcery,
            flash_surcharge,
            None,
        )
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "Mana alternative and mandatory origin cost are independent"
    )]
    pub(super) fn permitted_cast_with_origin_cost(
        &self,
        actor: Player,
        card: CardId,
        method: CastMethod,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
        origin_counter_cost: Option<u16>,
    ) -> bool {
        self.permitted_cast_with_origin_rules(
            actor,
            card,
            method,
            face,
            sorcery,
            flash_surcharge,
            origin_counter_cost,
            None,
            None,
            false,
        )
    }
    pub(super) fn permitted_exile_free_cast_available(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
    ) -> bool {
        self.permitted_cast_with_origin_rules(
            actor,
            card,
            CastMethod::Free,
            face,
            sorcery,
            flash_surcharge,
            None,
            None,
            None,
            true,
        )
    }
    pub(super) fn permitted_free_additional_origin_cast(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if object.zone != Zone::Graveyard || object.owner != actor || !object.is_card() {
            return false;
        }
        if !object.card.has_self_graveyard_additional_cost()
            || object.card.self_graveyard_alternative_mana().is_some()
        {
            return false;
        }
        self.permitted_cast_with_origin_rules(
            actor,
            card,
            CastMethod::Free,
            face,
            sorcery,
            flash_surcharge,
            None,
            Some(object.card),
            None,
            false,
        )
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "Independent origin permission selects its own cost modifiers"
    )]
    pub(super) fn permitted_cast_with_origin_rules(
        &self,
        actor: Player,
        card: CardId,
        method: CastMethod,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
        origin_counter_cost: Option<u16>,
        origin_additional_cost: Option<Card>,
        origin_life_cost: Option<u32>,
        independent_free: bool,
    ) -> bool {
        self.permitted_cast_with_alternative(
            actor,
            card,
            method,
            face,
            sorcery,
            flash_surcharge,
            origin_counter_cost,
            origin_additional_cost,
            origin_life_cost,
            independent_free,
            OriginAlternative::default(),
        )
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "The selected alternative, additional origin costs and timing are independent"
    )]
    pub(super) fn permitted_cast_with_alternative(
        &self,
        actor: Player,
        card: CardId,
        method: CastMethod,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
        origin_counter_cost: Option<u16>,
        origin_additional_cost: Option<Card>,
        origin_life_cost: Option<u32>,
        independent_free: bool,
        alternative: OriginAlternative,
    ) -> bool {
        let OriginAlternative {
            granted_warp,
            exile_play_surcharge,
            mana_base,
            printed_mana_alternative,
            treasure_mana_only,
            evidence_threshold,
            graveyard_exile,
            emerge,
            linked_exile_paid,
            paid_graveyard,
            library_top,
            graveyard_source,
            origin_discard,
            exact_paid_resolution_offer,
            limited_free_library_top,
        } = alternative;
        let object = &self.state.objects[card as usize];
        // Checking a paid route does not also authorize an ordinary or free
        // cast of the Aura. The bestow cost is inseparable from that face.
        if face == CastFace::Bestow
            && (!printed_mana_alternative
                || !object
                    .card
                    .bestow()
                    .is_some_and(|(_, cost)| mana_base == Some(cost)))
        {
            return false;
        }
        let intrinsic_alternative = if method == CastMethod::GraveyardAdditionalCosts {
            object.card.self_graveyard_alternative_mana()
        } else {
            None
        };
        if intrinsic_alternative.is_some() && mana_base.is_some() {
            return false;
        }
        let mana_base = intrinsic_alternative.or(mana_base);
        let source_alternative = method.allows_printed_alternative() && mana_base.is_some();
        if method == CastMethod::Flashback && !self.self_flashback_available(actor, card) {
            return false;
        }
        if method == CastMethod::GraveyardAdditionalCosts
            && (object.zone != Zone::Graveyard
                || object.owner != actor
                || !object.is_card()
                || (intrinsic_alternative.is_none()
                    && !object.card.has_self_graveyard_additional_cost())
                || object
                    .card
                    .guarded_graveyard_alternative()
                    .is_some_and(|rule| {
                        self.stat_value(rule.condition, self.object_ref(card), actor) == 0
                    }))
        {
            return false;
        }
        if method == CastMethod::BeamMeUp
            && (object.zone != Zone::Graveyard
                || object.owner != actor
                || !object.is_card()
                || face != CastFace::Normal
                || object.card.beam_me_up_cost() != mana_base)
        {
            return false;
        }
        if let CastMethod::BeamMeUpGranted(provider) = method
            && (object.zone != Zone::Graveyard
                || object.owner != actor
                || !object.is_card()
                || !self.beam_grant_sources(actor).contains(&provider))
        {
            return false;
        }
        if method == CastMethod::Disturb
            && (object.zone != Zone::Graveyard
                || object.owner != actor
                || !object.is_card()
                || !object.card.transforming_double_face()
                || object.card.disturb_cost().is_none()
                || face != CastFace::Back)
        {
            return false;
        }
        if face == CastFace::Back
            && method != CastMethod::Disturb
            && object.card.transforming_double_face()
            && !self
                .state
                .resolution_free_casts
                .as_ref()
                .is_some_and(|casts| {
                    casts.siege_transformed
                        && casts.player == actor
                        && ability_evaluation::resolution_offers(self, self.object_ref(card))
                })
        {
            return false;
        }
        let definition = if method.is_face_down() {
            if face != CastFace::Normal {
                return false;
            }
            self.face_down_cast_definition(card, method)
        } else {
            face.definition(object.card)
        };
        let Some(definition) = definition.filter(|definition| !definition.is_land()) else {
            return false;
        };
        if method == CastMethod::Dash && definition.dash_cost().is_none() {
            return false;
        }
        if method == CastMethod::Mutate
            && !definition
                .mutate_spec()
                .is_some_and(|spec| mana_base.is_some_and(|cost| spec.costs.contains(&cost)))
        {
            return false;
        }
        if matches!(
            method,
            CastMethod::GrantedFlashback | CastMethod::GrantedEscape(_)
        ) && definition.info().mana_cost.is_empty()
        {
            return false;
        }
        if matches!(method, CastMethod::BeamMeUpGranted(_))
            && (definition.kind_mask() & 12 == 0
                || !mana_base.is_some_and(|cost| {
                    crate::cards::mana_symbols::printed_cost(definition.info().mana_cost)
                        .is_some_and(|printed| printed.options.contains(&cost))
                }))
        {
            return false;
        }
        let foretold_face = if method == CastMethod::Foretell {
            let Some(granted) = self.foretold_face_cost(self.object_ref(card), face, definition)
            else {
                return false;
            };
            granted
        } else {
            None
        };
        if method.is_mayhem()
            && (object.owner != actor
                || !self.discarded_to_graveyard_this_turn(card)
                || match method {
                    CastMethod::Mayhem => definition.mayhem_cost_options().is_none(),
                    CastMethod::GrantedMayhem => crate::cards::mana_symbols::granted_cost(
                        definition,
                        definition.info().mana_cost,
                    )
                    .is_none(),
                    _ => unreachable!("Mayhem method"),
                })
        {
            return false;
        }
        if method == CastMethod::GrantedHarmonize
            && (!self.has_graveyard_cast(actor, card, GraveyardCastKind::Harmonize)
                || crate::cards::mana_symbols::printed_cost(definition.info().mana_cost).is_none())
        {
            return false;
        }
        if self.spell_origin_prohibited(actor, card, definition)
            || !self.spell_cast_requirements_hold(actor, card, definition)
        {
            return false;
        }
        if flash_surcharge && definition.flash_surcharge().is_none() {
            return false;
        }
        let timing = self.spell_cast_timing(
            actor,
            self.object_ref(card),
            definition,
            sorcery,
            method == CastMethod::Sneak
                || flash_surcharge
                || linked_exile_paid.is_some_and(|grant| grant.grants_flash),
            paid_graveyard.map_or(&[], |permission| permission.additional_types),
        );
        if !timing.available()
            && !definition
                .behold_cast()
                .is_some_and(|spec| spec.grants_flash)
        {
            return false;
        }
        let mut item =
            self.cast_preview(actor, card, object.zone, self.object_ref(card), 0, [0; 6]);
        if method.is_face_down() {
            let Some(source) = item.source.as_mut() else {
                return false;
            };
            source.card = definition;
            source.facts.card = definition;
            source.facts.kinds = definition.kind_mask();
            source.facts.colors = definition.colors();
            source.facts.power = match definition.effect() {
                Effect::Creature(power, _) => i128::from(power),
                _ => unreachable!("face-down spell is a creature"),
            };
            source.facts.granted_subtypes = GrantedSubtypes::default();
            item.source_keywords = definition.info().keywords;
        } else {
            self.set_cast_face(&mut item, face);
        }
        let Some(cast) = item.cast.as_mut() else {
            return false;
        };
        cast.method = method;
        cast.treasure_mana_only = treasure_mana_only;
        cast.printed_mana_alternative = mana_base.filter(|_| printed_mana_alternative);
        if method == CastMethod::Sneak {
            Self::configure_sneak(&mut item);
        }
        let warp =
            (method == CastMethod::Warp).then(|| warp::configure_cast(&mut item, granted_warp));
        match item.cast.as_mut() {
            Some(value) => value,
            None => return false,
        }
        .flash_surcharge = flash_surcharge;
        if independent_free {
            Self::configure_exile_free_cast(&mut item, flash_surcharge);
        }
        if exact_paid_resolution_offer {
            self.configure_paid_resolution_offer(&mut item);
        }
        // Selecting a linked counter cost also selects its permission. Do
        // not inherit spending privileges from a separate exile grant.
        if linked_exile_paid.is_some()
            || object.zone == Zone::Exile && origin_counter_cost.is_some()
            || source_alternative && method == CastMethod::LinkedExileCounterCost
        {
            Self::configure_linked_paid_cast(&mut item, linked_exile_paid);
        }
        if let Some(permission) = paid_graveyard {
            item.add_cast_creature_types(permission.additional_types);
        }
        if !self.spell_creature_type_limit_allows(actor, definition, || {
            let mut types = if method.is_face_down() {
                GrantedSubtypes::default()
            } else {
                subtypes::initial_subtypes(self, card)
            };
            if let Some(permission) = paid_graveyard {
                types.add_creature_types(permission.additional_types);
            }
            types
        }) {
            return false;
        }
        if method == CastMethod::Airbend {
            Self::configure_airbend_cast(&mut item, flash_surcharge);
        }
        if method == CastMethod::Foretell {
            Self::configure_foretold_cast(&mut item, flash_surcharge, foretold_face.is_some());
        }
        if method == CastMethod::LinkedExileWaterbend {
            Self::configure_linked_waterbend_cast(&mut item, flash_surcharge);
        }
        if method.pays_life_for_mana_value() {
            Self::configure_mana_value_life_cast(&mut item, method, flash_surcharge);
        }
        if exile_play_surcharge > 0 {
            Self::configure_taxed_exile_cast(&mut item, exile_play_surcharge);
        }
        if method == CastMethod::Overload && definition.overload().is_none() {
            return false;
        }
        let cleave = if method == CastMethod::Cleave {
            let Some(spec) = definition.cleave() else {
                return false;
            };
            Some(spec)
        } else {
            None
        };
        let flashback_counter_x =
            method == CastMethod::Flashback && definition.flashback_uses_counter_x();
        let resolution_cast_x_symbols = self.resolution_cast_x_symbols(&item);
        let alternative_x = item.surge_payment_symbols().is_some_and(|n| n > 0)
            || face == CastFace::Bestow && definition.x_symbols() > 0;
        let fixed_x = source_alternative && !alternative_x
            || cleave.is_some_and(|spec| spec.x_symbols == 0)
            || method == CastMethod::Overload
            || method == CastMethod::Madness && resolution_cast_x_symbols == 0
            || matches!(
                method,
                CastMethod::Airbend
                    | CastMethod::LinkedExileWaterbend
                    | CastMethod::Free
                    | CastMethod::Plot
                    | CastMethod::Disturb
                    | CastMethod::Flashback
                    | CastMethod::Escape
                    | CastMethod::GrantedZeroFlashback
                    | CastMethod::GrantedFixedFlashback(_)
                    | CastMethod::Harmonize
                    | CastMethod::Mayhem
                    | CastMethod::WebSlinging
                    | CastMethod::Mutate
                    | CastMethod::Blitz
                    | CastMethod::Dash
                    | CastMethod::BeamMeUp
                    | CastMethod::Miracle
                    | CastMethod::ResolutionAlternative
            );
        if fixed_x
            && !flashback_counter_x
            && definition.x_symbols() > 0
            && (method != CastMethod::Harmonize || definition.harmonize_x_symbols() == 0)
        {
            item.x = Some(0);
        }
        let scalar_x = warp.map_or_else(
            || {
                definition.x_symbols() > 0
                    && !matches!(
                        method,
                        CastMethod::LinkedExileCounterCost
                            | CastMethod::ExileLife
                            | CastMethod::LibraryLife
                            | CastMethod::Airbend
                            | CastMethod::LinkedExileWaterbend
                            | CastMethod::Free
                            | CastMethod::Plot
                            | CastMethod::Foretell
                            | CastMethod::Disturb
                            | CastMethod::Flashback
                            | CastMethod::Escape
                            | CastMethod::GrantedZeroFlashback
                            | CastMethod::GrantedFixedFlashback(_)
                            | CastMethod::Harmonize
                            | CastMethod::GrantedHarmonize
                            | CastMethod::GrantedMayhem
                            | CastMethod::Mayhem
                            | CastMethod::Miracle
                            | CastMethod::ResolutionAlternative
                            | CastMethod::Madness
                            | CastMethod::Sneak
                            | CastMethod::WebSlinging
                            | CastMethod::Mutate
                            | CastMethod::Blitz
                            | CastMethod::Dash
                            | CastMethod::Overload
                            | CastMethod::BeamMeUp
                    )
            },
            |spec| spec.x_symbols > 0,
        );
        let waterbend_x =
            definition.waterbend_additional() == Some(crate::cards::WaterbendAdditional::RequiredX);
        let foretell_x = method == CastMethod::Foretell
            && foretold_face.as_ref().map_or_else(
                || definition.foretell_x_symbols() > 0,
                |face| face.x_symbols() > 0,
            );
        let scalar_x = alternative_x
            || foretell_x
            || flashback_counter_x
            || waterbend_x
            || resolution_cast_x_symbols > 0
            || cleave.is_some_and(|spec| spec.x_symbols > 0)
            || cleave.is_none()
                && (!source_alternative || matches!(method, CastMethod::BeamMeUpGranted(_)))
                && scalar_x;
        let chooses_scalar_x = scalar_x
            || (!source_alternative
                && definition.x_symbols() > 0
                && matches!(
                    method,
                    CastMethod::LinkedExileCounterCost | CastMethod::GrantedMayhem
                ));
        let prohibited = self.prohibited_cast_values(actor);
        if !prohibited.is_empty()
            && !chooses_scalar_x
            && !definition.spell_sacrifice_mana_value_x()
            && prohibited.contains(&item.mana_value())
        {
            return false;
        }
        if !chooses_scalar_x && !self.chosen_cast_value_allowed(&item) {
            return false;
        }
        let declared_x = item.x;
        let available = |plan| {
            // A free spell or another fixed alternative already has a value
            // for X. Its mana-value parity is not a future choice.
            if let Some(x) = declared_x {
                self.cast_targets_at_x(plan, actor, self.object_ref(card), definition, x)
            } else {
                self.cast_definition_targets_available(
                    plan,
                    actor,
                    self.object_ref(card),
                    definition,
                )
            }
        };
        let fixed_x = item.x.unwrap_or(0);
        let mode_plan = |plan: TargetPlan| {
            if chooses_scalar_x {
                plan
            } else {
                plan.bind_chosen_x_target_value(fixed_x)
            }
        };
        let teamwork = definition.teamwork().is_some();
        let kicker_changes_targets = definition.kicked_targets().is_some();
        let bargain_changes_targets = definition.bargain_targets().is_some();
        if !teamwork && !kicker_changes_targets && !bargain_changes_targets {
            let targets_available = match definition.effect() {
                Effect::Modal(modes) => modes.iter().enumerate().any(|(index, mode)| {
                    self.item_mode_eligible(&item, index) && available(mode_plan(mode.targets))
                }),
                Effect::Spell(plan, _) | Effect::Aura(plan)
                    if chooses_scalar_x && plan.has_chosen_x_target_value() =>
                {
                    available(plan)
                }
                _ => available(self.target_spec(&item)),
            };
            if !targets_available
                && !definition
                    .gift()
                    .is_some_and(|gift| available(gift.promised_targets))
            {
                return false;
            }
        }
        if object.zone == Zone::Library
            && library_top.is_none()
            && !limited_free_library_top
            && method != CastMethod::LibraryLife
            && self.state.resolving.is_none()
            && !scalar_x
            && !cast_origins::foreign_library_top(self, actor, card)
            && !cast_origins::library_spell_value_permission(
                self,
                actor,
                definition,
                item.mana_value(),
            )
        {
            return false;
        }
        let origin_graveyard_generic_increase =
            self.graveyard_cast_increase(&item, origin_additional_cost);
        // A variable printed alternative may have fewer X symbols than
        // the normal cost. Test its own funded domain on the proposal below.
        if scalar_x
            && !alternative_x
            && resolution_cast_x_symbols == 0
            && !method.is_escape()
            && method != CastMethod::Foretell
            && !flashback_counter_x
            && cleave.is_none()
            && timing.maximum_x().is_none()
            && !definition.has_kicker()
            && definition.spectacle_cost().is_none()
            && !waterbend_x
            && definition.explicit_additional_mana().is_none()
            && !self.has_defiler_offer(actor, card, definition)
            && !self.cast_requires_target_payment(actor, definition)
            && origin_life_cost.is_none()
            && warp.is_none()
            && exile_play_surcharge == 0
            && origin_graveyard_generic_increase == 0
            && linked_exile_paid.is_none()
            && paid_graveyard.is_none()
            && library_top.is_none()
            && graveyard_source.is_none()
            && !(object.zone == Zone::Library && flash_surcharge)
        {
            return !self
                .scalar_x_intervals_for_definition(actor, card, definition)
                .is_empty();
        }
        let mut a = Announcement {
            behold_required: !timing.available(),
            maximum_timing_x: timing.maximum_x(),
            equip_zero_available: false,
            cycling_zero_mana_available: false,
            exhaust_reuse_authorized: false,
            activation_cost_route: ActivationCostRoute::Printed,
            activation_discount: 0,
            generic_cost_increase: origin_graveyard_generic_increase,
            activation_choice: None,
            mana_output: None,
            activation_reductions: None,
            spell_order_costs: None,
            foretold_face,
            zero_cast_provider: None,
            limited_cast_permission: linked_exile_paid
                .map(LimitedCastPermission::LinkedExilePaid)
                .or_else(|| library_top.map(LimitedCastPermission::LibraryTop))
                .or_else(|| graveyard_source.map(LimitedCastPermission::GraveyardSource))
                .map(Box::new),
            origin_counter_cost,
            origin_additional_cost,
            origin_alternative_cost: granted_warp
                .or(mana_base)
                .or_else(|| self.origin_alternative_cost_for(&item)),
            resolution_cast_x_symbols,
            resolution_madness_card: self.resolution_madness_card(&item),
            spectacle_cost: self.spectacle_cost_for(&item),
            item,
            spec: TargetSpec::NONE,
            plan: TargetPlan::Single(TargetSpec::NONE),
            group: 0,
            trigger: false,
            payment: None,
            cost: None,
            total_cost: None,
            counter_payment: Counters::default(),
            attempt_id: 0,
            pay_window: true,
            production: None,
            additional: None,
            additional_life: false,
            defiler_selection: None,
            additional_group_complete: false,
            additional_group: None,
            creature_counter_cost: None,
            forage: None,
            casualty: None,
            conspire: None,
            cast_costs: None,
            evidence: None,
            convoke: None,
            harmonizer: None,
            harmonize_discount: 0,
            additional_paid: false,
        };
        if let Some(permission) = paid_graveyard {
            a.set_paid_graveyard_cast_permission(permission);
        }
        a.plan = self.target_spec(&a.item);
        if method.is_escape() {
            a.add_escape_cost();
        }
        if origin_discard {
            a.add_origin_discard_cost();
        }
        if let Some(kinds) = graveyard_exile {
            a.add_origin_graveyard_exile(kinds);
        }
        if let Some(donor) = emerge {
            a.add_emerge_cost(donor);
        }
        if let Some(threshold) = evidence_threshold {
            a.add_origin_evidence_cost(threshold);
        }
        // The blitz cost and the permission can each require life. Keep them
        // as separate costs, in the same order as the committed announcement.
        let blitz_life = if method == CastMethod::Blitz {
            let Some(spec) = definition.blitz_spec() else {
                return false;
            };
            a.add_origin_life_cost(spec.life);
            spec.life > 0
        } else {
            false
        };
        let life = warp
            .map(|spec| spec.life)
            .filter(|&life| life != 0)
            .or(origin_life_cost);
        if let Some(life) = life {
            a.add_origin_life_cost(life);
        }
        if matches!(
            method,
            CastMethod::GraveyardAdditionalCosts
                | CastMethod::Escape
                | CastMethod::GrantedEscape(_)
                | CastMethod::LinkedExileCounterCost
                | CastMethod::WebSlinging
                | CastMethod::BeamMeUp
                | CastMethod::BeamMeUpGranted(_)
        ) || origin_counter_cost.is_some() && object.zone == Zone::Exile
            || origin_additional_cost.is_some()
            || blitz_life
            || life.is_some() && warp.is_none()
            || origin_discard
            || graveyard_exile.is_some()
            || library_top
                .and_then(LibraryTopCastPermission::counter_cost)
                .is_some()
            || graveyard_source
                .is_some_and(|play| play.kind == SourcePlayKind::GraveyardCastSacrificeCreature)
        {
            a.initialize_cast_costs(convoke::item_cost_potential(self, &a.item));
        }
        if chooses_scalar_x {
            return !self
                .scalar_x_intervals_with_announcement(actor, card, definition, Some(&a))
                .is_empty();
        }
        if teamwork {
            return self.teamwork_intent_fundable(&a, false)
                || self.teamwork_intent_fundable(&a, true);
        }
        let fundable = |choice: &Announcement| {
            if choice.spell_card_count_x() && choice.item.x.is_none() {
                return self.card_count_spell_x_fundable(choice, 0);
            }
            if choice.spell_sacrifice_mana_value_x() && choice.item.x.is_none() {
                return self.visit_sacrifice_value_x(choice, |_| true);
            }
            if bargain_changes_targets {
                return self.bargain_choice_fundable(choice, None)
                    || self
                        .bargain_witness(actor, self.object_ref(card))
                        .is_some_and(|r| self.bargain_choice_fundable(choice, Some(r)));
            }
            if kicker_changes_targets {
                return definition
                    .kicker_selections()
                    .any(|slots| self.kicker_choice_fundable(choice, slots));
            }
            if choice.independent_additional_mana().is_some() {
                return choice
                    .cost_options()
                    .enumerate()
                    .any(|(index, _)| self.announcement_cost_choice_fundable(choice, index));
            }
            choice
                .cost_options()
                .any(|cost| self.announcement_cost_fundable(choice, cost))
        };
        if let Some(modes) = a.item.modes() {
            return modes.iter().enumerate().any(|(index, mode)| {
                let plan = mode_plan(mode.targets);
                if !self.item_mode_eligible(&a.item, index)
                    || !kicker_changes_targets && !bargain_changes_targets && !available(plan)
                {
                    return false;
                }
                let mut choice = a.clone();
                choice.item.mode = Some(u16::try_from(index).capacity("mode index"));
                choice.plan = plan;
                fundable(&choice)
            });
        }
        fundable(&a)
    }
}
