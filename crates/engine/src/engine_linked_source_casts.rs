//! Source-linked casting permissions preserve exact objects and ability acquisition.
use super::*;
use crate::cards::StaticAbilityFragment;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LinkedExilePaidUse {
    Allowance(u64),
    ControlledAllowance(u64),
    Collection {
        ability_origin: Option<u64>,
    },
    SpellOnce {
        ability_origin: Option<u64>,
    },
    Class {
        ability_origin: Option<u64>,
        minimum_class_level: u8,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LinkedFreeCastUseView {
    pub source: ObjectRef,
    pub ability_origin: Option<u64>,
    pub player: Player,
    pub turn: u32,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LinkedFreeCastApprovalView {
    pub usage: LinkedFreeCastUseView,
    pub stack_id: u64,
}
/// Receipt for the selected exact provider, with its entry effect frozen at proposal.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LinkedExilePaidCast {
    pub source: ObjectRef,
    pub entry_counter: Option<CounterKind>,
    pub grants_flash: bool,
    pub spend_any_mana: bool,
    pub life_instead_of_mana: bool,
    pub free: bool,
    pub exile_on_graveyard: bool,
    pub usage: Option<LinkedExilePaidUse>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum LinkedAlternative {
    Paid(LinkedExilePaidCast),
    RemoveCounters(u16),
}

impl LinkedAlternative {
    fn terms(self) -> (Option<LinkedExilePaidCast>, Option<u16>) {
        match self {
            Self::Paid(grant) => (Some(grant), None),
            Self::RemoveCounters(amount) => (None, Some(amount)),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn live_linked_source(&self, player: Player, source: ObjectRef) -> Option<(Card, Option<u64>)> {
        let provider = self.state.objects.get(source.card as usize)?;
        (provider.zone == Zone::Battlefield
            && provider.controller == player
            && self.object_ref(source.card) == source)
            .then(|| (provider.card, self.copy_ability_origin(source)))
    }

    fn linked_source_definition(
        &self,
        player: Player,
        source: ObjectRef,
        card: CardId,
        this_turn: bool,
    ) -> Option<Card> {
        let (definition, origin) = self.live_linked_source(player, source)?;
        let exiled = self.state.objects.get(card as usize)?;
        if exiled.zone != Zone::Exile || !exiled.is_card() {
            return None;
        }
        self.any_exile_link(self.object_ref(card), Some(source), |link| {
            link.ability_origin == origin
                && link.acquired_link_cohort.is_none()
                && (!this_turn || link.exiled_turn == self.state.turn)
        })
        .then_some(definition)
    }
    pub(super) fn has_linked_life_play_permission(&self, player: Player, card: CardId) -> bool {
        self.has_own_turn_linked_permission(player, card, &|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::PlayLinkedExileOnOwnTurnForLife
            )
        })
    }

    pub(super) fn has_linked_play_permission(&self, player: Player, card: CardId) -> bool {
        let opponent_lost_life = self.state.players[player.other().index()].life_lost_this_turn > 0;
        self.has_own_turn_linked_permission(player, card, &|fragment| match fragment {
            StaticAbilityFragment::PlayLinkedExileOnOwnTurn => true,
            StaticAbilityFragment::PlayLinkedExileOnOwnTurnAfterOpponentLifeLoss => {
                opponent_lost_life && !self.exiled_face_down(self.object_ref(card))
            }
            _ => false,
        })
    }

    fn has_own_turn_linked_permission(
        &self,
        player: Player,
        card: CardId,
        permission: &dyn Fn(&StaticAbilityFragment) -> bool,
    ) -> bool {
        if self.state.active != player
            || !self
                .state
                .objects
                .get(card as usize)
                .is_some_and(|object| object.zone == Zone::Exile && object.is_card())
        {
            return false;
        }
        let exact = self.object_ref(card);
        self.any_exile_link(exact, None, |link| {
            link.acquired_link_cohort.is_none()
                && self
                    .live_linked_source(player, link.source)
                    .is_some_and(|(_, origin)| origin == link.ability_origin)
                && self.active_rule_fragment(link.source.card, permission)
        })
    }

    pub(super) fn visit_once_linked_plays(
        &self,
        player: Player,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(links) = self.state.linked_choices.as_ref() else {
            return false;
        };
        // Resolving a blind proposal up front charges a second scan of the
        // links. Match its public marker only where the menu already reads it.
        enum Request {
            All,
            Known(ObjectRef, CardId),
            Blind(ObjectRef, u64),
        }
        let requested = match proposed {
            None => Request::All,
            Some(
                Action::AttemptHiddenLinkedPlay { source, marker }
                | Action::AttemptHiddenLinkedDisguise { source, marker }
                | Action::AttemptHiddenLinkedMorph { source, marker },
            ) => Request::Blind(*source, *marker),
            Some(Action::AnnounceLinkedFree { card, source, .. }) => Request::Known(*source, *card),
            Some(
                Action::PlayLinkedFreeLand { object, source, .. }
                | Action::PlayLinkedPaidLand { object, source, .. },
            ) => Request::Known(*source, object.card),
            // Revealed paid spells use the per-card linked casting visitor.
            Some(_) => return false,
        };
        let mut proposal = None;
        let mut public_play_available = None;
        for link in &links.links {
            let source = link.source;
            let object = link.exiled;
            let wanted_marker = match requested {
                Request::All => None,
                Request::Known(s, card) if s == source && card == object.card => None,
                Request::Blind(s, marker) if s == source => Some(marker),
                _ => continue,
            };
            if link.acquired_link_cohort.is_some()
                || self.state.objects[object.card as usize].zone != Zone::Exile
                || self.object_ref(object.card) != object
                || !self
                    .live_linked_source(player, source)
                    .is_some_and(|(_, origin)| origin == link.ability_origin)
            {
                continue;
            }
            let class =
                cast_origins::linked_class_play_level(self, player, source, link.ability_origin)
                    .is_some();
            let free = player == self.state.active
                && self.active_rule_fragment(source.card, |f| {
                    matches!(f, StaticAbilityFragment::PlayLinkedExileFreeOnceOnOwnTurn)
                })
                && !self.linked_free_used(source, player, link.ability_origin);
            if wanted_marker.is_none()
                && self.is_exact_face_up_exile_card(object)
                && self.active_rule_fragment(source.card, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::PlayLinkedExileWithOneSpellEachTurn
                    )
                })
                && self.visit_linked_paid_lands(player, source, object, emit)
            {
                return true;
            }
            if !class && !free {
                continue;
            }
            if self.can_view_hideaway(player, object) {
                if wanted_marker.is_some() {
                    continue;
                }
                if class {
                    // Paid spells are enumerated by the regular linked casting routes.
                    if self.visit_linked_paid_lands(player, source, object, emit) {
                        return true;
                    }
                    continue;
                }
                let mut visit =
                    |game: &Game| game.visit_revealed_linked_play(player, source, object, emit);
                let offered = if self.exiled_face_down(object) {
                    proposal
                        .get_or_insert_with(|| self.clone())
                        .with_exile_face_up(object, visit)
                } else {
                    visit(self)
                };
                if offered {
                    return true;
                }
            } else if !matches!(requested, Request::Known(..))
                && *public_play_available.get_or_insert_with(|| {
                    self.can_play_land_now(player)
                        || (!self.casting_prohibited_for(player)
                            && !self.nonhand_cast_prohibited(player))
                })
                && let Some(marker) = self.face_down_exile_marker(object)
                && wanted_marker.is_none_or(|wanted| wanted == marker)
            {
                if emit(Action::AttemptHiddenLinkedPlay { source, marker }) {
                    return true;
                }
                // The controller must choose whether to propose a face-down spell
                // before seeing the card. Only public restrictions may gate this action.
                if class
                    && !self.casting_prohibited_for(player)
                    && !self.nonhand_cast_prohibited(player)
                {
                    let proposal = proposal.get_or_insert_with(|| self.clone());
                    if proposal.can_propose_blind_face_down(player, object, FaceDownCause::Disguise)
                        && emit(Action::AttemptHiddenLinkedDisguise { source, marker })
                    {
                        return true;
                    }
                    if proposal.can_propose_blind_face_down(player, object, FaceDownCause::Morph)
                        && emit(Action::AttemptHiddenLinkedMorph { source, marker })
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn can_propose_blind_face_down(
        &mut self,
        player: Player,
        object: ObjectRef,
        cause: FaceDownCause,
    ) -> bool {
        let anonymous = cause.definition();
        if !self
            .spell_cast_timing(
                player,
                object,
                anonymous,
                self.linked_play_sorcery_timing(player),
                false,
                &[],
            )
            .available()
        {
            return false;
        }
        // The projection retains the pile's public origin and permission. Mask the
        // printing even for nested funding queries, which can model zone changes.
        let index = object.card as usize;
        let physical = std::mem::replace(&mut self.state.objects[index].card, anonymous);
        let fundable = self.face_down_spell_fundable(player, object.card, anonymous, 0);
        self.state.objects[index].card = physical;
        fundable
    }

    fn linked_play_sorcery_timing(&self, player: Player) -> bool {
        player == self.state.active
            && matches!(self.state.step, Step::Main1 | Step::Main2)
            && self.state.stack.is_empty()
    }

    /// Preserve the front-face actions (and their wire format) for each grant.
    /// Back faces reuse exactly the same permission costs at commitment.
    pub(super) fn permitted_land_play(
        object: ObjectRef,
        permission: LandPlayPermission,
        face: CastFace,
    ) -> Action {
        if face == CastFace::Back {
            return Action::PlayPermittedLandBack { object, permission };
        }
        debug_assert_eq!(face, CastFace::Normal);
        match permission {
            LandPlayPermission::GraveyardType { source } => Action::PlayGraveyardPermanent {
                card: object.card,
                permission: source,
                permanent_type: PermanentType::Land,
            },
            LandPlayPermission::GraveyardSource { source, kind } => {
                Action::PlaySourceGraveyardLand {
                    card: object.card,
                    source,
                    play_kind: kind,
                }
            }
            LandPlayPermission::CollectedExile { source } => {
                Action::PlayCollectedExileLand { object, source }
            }
            LandPlayPermission::ExileAllowance { allowance } => {
                Action::PlayExileAllowanceLand { object, allowance }
            }
            LandPlayPermission::TaxedExile => Action::PlayTaxedExileLand { object },
        }
    }

    pub(super) fn visit_permitted_exile_lands(
        &self,
        player: Player,
        object: ObjectRef,
        permission: LandPlayPermission,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let physical = self.state.objects[object.card as usize].card;
        (physical.is_land()
            && self.can_play_land_now(player)
            && emit(Self::permitted_land_play(
                object,
                permission,
                CastFace::Normal,
            )))
            || (self.can_play_modal_land_back(player, physical)
                && emit(Self::permitted_land_play(
                    object,
                    permission,
                    CastFace::Back,
                )))
    }

    pub(super) fn can_play_modal_land_back(&self, player: Player, physical: Card) -> bool {
        !physical.transforming_double_face()
            && physical.back_face().is_some_and(|back| back.is_land())
            && self.can_play_land_now(player)
    }
    pub(super) fn can_play_land_now(&self, player: Player) -> bool {
        self.linked_play_sorcery_timing(player)
            && (!self.state.land_played
                || self
                    .continuous_land_plays(player)
                    .checked_add(self.state.players[player.index()].extra_land_plays_granted)
                    .capacity("land allowance exhausted")
                    > self.state.continuous_land_plays_used)
    }

    fn visit_linked_paid_lands(
        &self,
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if !self.can_play_land_now(player) {
            return false;
        }
        let physical = self.state.objects[object.card as usize].card;
        [CastFace::Normal, CastFace::Back].into_iter().any(|face| {
            (face == CastFace::Normal || !physical.transforming_double_face())
                && face.definition(physical).is_some_and(|d| d.is_land())
                && emit(Action::PlayLinkedPaidLand {
                    object,
                    source,
                    face,
                })
        })
    }

    pub(super) fn visit_revealed_linked_play(
        &self,
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let sorcery = self.linked_play_sorcery_timing(player);
        let card = object.card;
        let physical = self.state.objects[card as usize].card;
        if cast_origins::linked_class_play_level(
            self,
            player,
            source,
            self.copy_ability_origin(source),
        )
        .is_some()
        {
            if self.visit_linked_paid_lands(player, source, object, emit) {
                return true;
            }
            if self.casting_prohibited_for(player) || self.nonhand_cast_prohibited(player) {
                return false;
            }
            if self.visit_linked_alternatives(player, object, source, false, emit) {
                return true;
            }
            let exile_zero = self.exile_zero_providers(player);
            let alternatives = self.source_cast_alternatives(player);
            for face in CastFace::paid_choices(physical) {
                if let Some(grant) = self.linked_paid_permission(player, source, object, face)
                    && self.visit_linked_paid_face(
                        player,
                        object,
                        face,
                        sorcery,
                        grant,
                        &exile_zero,
                        &alternatives,
                        emit,
                    )
                {
                    return true;
                }
            }
            return false;
        }
        for face in CastFace::choices(physical) {
            let Some(definition) = face.definition(physical) else {
                continue;
            };
            if definition.is_land() {
                if self.can_play_land_now(player)
                    && (face == CastFace::Normal
                        || face == CastFace::Back && !physical.transforming_double_face())
                    && emit(Action::PlayLinkedFreeLand {
                        object,
                        source,
                        face,
                    })
                {
                    return true;
                }
                continue;
            }
            if self.casting_prohibited_for(player) || self.nonhand_cast_prohibited(player) {
                continue;
            }
            for flash_surcharge in [false, true] {
                if self.permitted_exile_free_cast_available(
                    player,
                    card,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(Action::AnnounceLinkedFree {
                    card,
                    source,
                    face,
                    flash_surcharge,
                }) {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn hidden_linked_object(&self, source: ObjectRef, marker: u64) -> Option<ObjectRef> {
        self.state
            .linked_choices
            .as_ref()?
            .links
            .iter()
            .find(|link| {
                link.source == source && self.face_down_exile_marker(link.exiled) == Some(marker)
            })
            .map(|link| link.exiled)
    }

    pub(super) fn attempt_hidden_linked_play(
        &mut self,
        player: Player,
        source: ObjectRef,
        marker: u64,
        face_down: Option<CastMethod>,
    ) {
        // Each hand/upkeep instruction exiles a single card in a publicly
        // distinguishable pile (CR 406.4). Only its opaque marker is offered.
        let object = self
            .hidden_linked_object(source, marker)
            .or_rollback("approved blind proposal");
        if let Some(method) = face_down {
            // Query the exact permission without publishing the hidden identity.
            // Unlike a face-up proposal, CR 406.3a leaves this card face down.
            let permission = self.with_exile_face_up(object, |game| {
                game.permitted_linked_alternative(player, object, source, method)
            });
            if let Some(permission) = permission {
                self.start_permitted_linked_alternative(player, object, method, permission);
            }
            return;
        }
        if self.with_exile_face_up(object, |game| {
            game.visit_revealed_linked_play(player, source, object, &mut |_| true)
        }) {
            self.reveal_hideaway_object(object);
            self.state.pending = Pending::RevealedLinkedPlay {
                player,
                source,
                object,
            };
        } else {
            // An impossible proposal is reversed. Both players saw the card.
            self.remember_face_down_exile(object, 0b11, None);
        }
    }

    pub(super) fn commit_once_linked_land(
        &mut self,
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
    ) {
        let usage = LinkedFreeCastUseView {
            source,
            ability_origin: self.copy_ability_origin(source),
            player,
            turn: self.state.turn,
        };
        self.state
            .linked_choices
            .get_or_insert_default()
            .free_cast_uses
            .push(usage);
        self.reveal_hideaway_object(object);
        self.state.pending = Pending::Priority;
    }

    fn linked_free_cast_limit(
        &self,
        player: Player,
        source: ObjectRef,
        card: CardId,
    ) -> Option<u64> {
        let definition = self.linked_source_definition(player, source, card, true)?;
        let origin = self.copy_ability_origin(source);
        if self.linked_free_used(source, player, origin) {
            return None;
        }
        let subtypes = definition
            .static_fragments()
            .find_map(|fragment| {
                let StaticAbilityFragment::LinkedExileFreeCastBySubtypeUnion(types) = fragment else {
                    return None;
                };
                self.continuous_fragment_available(source.card, |fragment| {
                    matches!(fragment, StaticAbilityFragment::LinkedExileFreeCastBySubtypeUnion(t) if t == types)
                })
                .then_some(*types)
            })?;
        Some(
            self.state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, o)| {
                    o.zone == Zone::Battlefield
                        && o.controller == player
                        && subtypes.iter().any(|t| self.has_subtype(*id as CardId, t))
                })
                .count() as u64,
        )
    }
    pub(super) fn linked_counter_permission(
        &self,
        player: Player,
        source: ObjectRef,
        card: CardId,
        face: CastFace,
    ) -> Option<u16> {
        let spell = face.definition(self.state.objects.get(card as usize)?.card)?;
        self.linked_counter_spell_permission(player, source, card, spell)
    }

    fn linked_counter_spell_permission(
        &self,
        player: Player,
        source: ObjectRef,
        card: CardId,
        spell: Card,
    ) -> Option<u16> {
        let definition = self.linked_source_definition(player, source, card, false)?;
        let exiled = &self.state.objects[card as usize];
        if self.state.active != player || exiled.owner != player || !spell.is_creature() {
            return None;
        }
        definition
            .static_fragments()
            .find_map(|fragment| {
                let StaticAbilityFragment::LinkedExileCreatureCounterCasting(amount) = fragment else {
                    return None;
                };
                self.continuous_fragment_available(source.card, |fragment| {
                    matches!(fragment, StaticAbilityFragment::LinkedExileCreatureCounterCasting(n) if n == amount)
                })
                .then_some(*amount)
            })
    }
    pub(super) fn linked_paid_permission(
        &self,
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
        face: CastFace,
    ) -> Option<LinkedExilePaidCast> {
        let physical = self.state.objects.get(object.card as usize)?.card;
        self.linked_paid_spell_permission(player, source, object, face.definition(physical)?)
    }

    fn linked_paid_spell_permission(
        &self,
        player: Player,
        source: ObjectRef,
        object: ObjectRef,
        spell: Card,
    ) -> Option<LinkedExilePaidCast> {
        if self.object_ref(object.card) != object
            || spell.is_land()
            || matches!(spell.effect(), Effect::Unsupported)
        {
            return None;
        }
        if self.player_collected_exile(player, object)
            && self.source_play_available(player, source, SourcePlayKind::CollectedExile)
        {
            return Some(LinkedExilePaidCast {
                source,
                entry_counter: None,
                grants_flash: false,
                spend_any_mana: false,
                life_instead_of_mana: false,
                free: false,
                exile_on_graveyard: false,
                usage: Some(LinkedExilePaidUse::Collection {
                    ability_origin: self.copy_ability_origin(source),
                }),
            });
        }
        let provider = self.linked_source_definition(player, source, object.card, false)?;
        let origin = self.copy_ability_origin(source);
        if self.can_view_hideaway(player, object)
            && let Some(level) = cast_origins::linked_class_play_level(self, player, source, origin)
        {
            return Some(LinkedExilePaidCast {
                source,
                entry_counter: None,
                grants_flash: false,
                spend_any_mana: false,
                life_instead_of_mana: false,
                free: false,
                exile_on_graveyard: false,
                usage: Some(LinkedExilePaidUse::Class {
                    ability_origin: origin,
                    minimum_class_level: level,
                }),
            });
        }
        let exiled = &self.state.objects[object.card as usize];
        provider.static_fragments().find_map(|fragment| {
            let permission = match *fragment {
                StaticAbilityFragment::LinkedExilePaidCast {
                    filter,
                    entry_counter,
                } if exiled.owner == player
                    && self.proposed_spell_matches(player, object, spell, filter) =>
                {
                    LinkedExilePaidCast {
                        source,
                        entry_counter,
                        grants_flash: false,
                        spend_any_mana: false,
                        life_instead_of_mana: false,
                        free: false,
                        exile_on_graveyard: false,
                        usage: None,
                    }
                }
                StaticAbilityFragment::LinkedExilePaidCastAnyOwner(filter)
                    if self.proposed_spell_matches(player, object, spell, filter) =>
                {
                    LinkedExilePaidCast {
                        source,
                        entry_counter: None,
                        grants_flash: false,
                        spend_any_mana: false,
                        life_instead_of_mana: false,
                        free: false,
                        exile_on_graveyard: false,
                        usage: None,
                    }
                }
                StaticAbilityFragment::PlayLinkedExileWithOneSpellEachTurn
                    if self.is_exact_face_up_exile_card(object)
                        && !self.linked_paid_spell_used(source, player, origin) =>
                {
                    LinkedExilePaidCast {
                        source,
                        entry_counter: None,
                        grants_flash: false,
                        spend_any_mana: false,
                        life_instead_of_mana: false,
                        free: false,
                        exile_on_graveyard: false,
                        usage: Some(LinkedExilePaidUse::SpellOnce {
                            ability_origin: origin,
                        }),
                    }
                }
                StaticAbilityFragment::LinkedExilePaidCastOnOwnTurnWithFlash
                    if self.state.active == player =>
                {
                    LinkedExilePaidCast {
                        source,
                        entry_counter: None,
                        grants_flash: true,
                        spend_any_mana: true,
                        life_instead_of_mana: false,
                        free: false,
                        exile_on_graveyard: false,
                        usage: None,
                    }
                }
                _ => return None,
            };
            self.continuous_fragment_available(source.card, |found| std::ptr::eq(found, fragment))
                .then_some(permission)
        })
    }
    pub(super) fn visit_linked_source_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        exile_zero: &[ObjectRef],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = self.object_ref(card);
        let Some(choices) = self.state.linked_choices.as_ref() else {
            return false;
        };
        if choices.links.is_empty() && choices.collected_exiles.is_empty() {
            return false;
        }
        let index = ability_evaluation::exile_index(self);
        let all;
        let providers = if let Some(index) = &index
            && !self.player_collected_exile(player, object)
        {
            let Some(row) = index.grants(object) else {
                return false;
            };
            row.providers.as_slice()
        } else {
            // Collection can grant a play from an unrelated static source.
            all = ability_world::CharacteristicWorld::static_source_candidates(self);
            all.as_slice()
        };
        for &id in providers {
            let source = self.object_ref(id);
            if let Some(limit) = self.linked_free_cast_limit(player, source, card) {
                let physical = self.state.objects[card as usize].card;
                for face in CastFace::choices(self.state.objects[card as usize].card) {
                    let Some(definition) = face.definition(physical) else {
                        continue;
                    };
                    if definition.is_land() || definition.fixed_mana_value() > limit {
                        continue;
                    }
                    for flash_surcharge in [false, true] {
                        if self.permitted_exile_free_cast_available(
                            player,
                            card,
                            face,
                            sorcery,
                            flash_surcharge,
                        ) && emit(Action::AnnounceLinkedFree {
                            card,
                            source,
                            face,
                            flash_surcharge,
                        }) {
                            return true;
                        }
                    }
                }
            }
            if self.visit_linked_alternatives(player, object, source, true, emit) {
                return true;
            }
            for face in CastFace::paid_choices(self.state.objects[card as usize].card) {
                if let Some(permission) = self.linked_paid_permission(player, source, object, face)
                    && self.visit_linked_paid_face(
                        player,
                        object,
                        face,
                        sorcery,
                        permission,
                        exile_zero,
                        cast_alternatives,
                        emit,
                    )
                {
                    return true;
                }
                let Some(amount) = self.linked_counter_permission(player, source, card, face)
                else {
                    continue;
                };
                if self.visit_exile_zero_face(
                    player,
                    object,
                    face,
                    sorcery,
                    ExileZeroOrigin::LinkedCounters { source },
                    exile_zero,
                    emit,
                ) || self.visit_paid_cast_alternative_face(
                    player,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::LinkedExileCounters { source },
                    cast_alternatives,
                    emit,
                ) {
                    return true;
                }
                for flash_surcharge in [false, true] {
                    if self.permitted_cast_with_origin_cost(
                        player,
                        card,
                        CastMethod::LinkedExileCounterCost,
                        face,
                        sorcery,
                        flash_surcharge,
                        Some(amount),
                    ) && emit(Action::AnnounceLinkedExileCounterCost {
                        card,
                        source,
                        face,
                        flash_surcharge,
                    }) {
                        return true;
                    }
                }
            }
        }
        false
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "One selected face and its independent payment alternatives"
    )]
    fn visit_linked_paid_face(
        &self,
        player: Player,
        object: ObjectRef,
        face: CastFace,
        sorcery: bool,
        permission: LinkedExilePaidCast,
        exile_zero: &[ObjectRef],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let card = object.card;
        let source = permission.source;
        if face == CastFace::Normal
            && self.exile_blitz_available(player, card, sorcery, permission)
            && emit(Action::AnnounceLinkedAlternative {
                object,
                source,
                method: CastMethod::Blitz,
            })
        {
            return true;
        }
        if self.visit_exile_zero_face(
            player,
            object,
            face,
            sorcery,
            ExileZeroOrigin::LinkedPaid { source },
            exile_zero,
            emit,
        ) || self.visit_paid_cast_alternative_face(
            player,
            card,
            face,
            sorcery,
            PaidCastOrigin::LinkedExilePaid { object, source },
            cast_alternatives,
            emit,
        ) {
            return true;
        }
        for flash_surcharge in [false, true] {
            if self.permitted_paid_exile_cast(
                player,
                card,
                face,
                sorcery,
                flash_surcharge,
                permission,
            ) && emit(Action::AnnounceLinkedPaid {
                object,
                source,
                face,
                flash_surcharge,
            }) {
                return true;
            }
        }
        false
    }
    fn linked_alternative_permission(
        &self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        method: CastMethod,
    ) -> Option<LinkedAlternative> {
        let spell = match method {
            CastMethod::Disguise | CastMethod::Morph => {
                self.face_down_cast_definition(object.card, method)?
            }
            CastMethod::Sneak => self.state.objects.get(object.card as usize)?.card,
            _ => return None,
        };
        self.linked_paid_spell_permission(player, source, object, spell)
            .map(LinkedAlternative::Paid)
            .or_else(|| {
                self.linked_counter_spell_permission(player, source, object.card, spell)
                    .map(LinkedAlternative::RemoveCounters)
            })
    }

    fn visit_linked_alternatives(
        &self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        allow_disguise: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let card = object.card;
        let sneak = self.sneak_window(player, card).then_some(CastMethod::Sneak);
        for method in FaceDownCause::CAST_METHODS
            .into_iter()
            .filter(|_| allow_disguise)
            .chain(sneak)
        {
            if self
                .permitted_linked_alternative(player, object, source, method)
                .is_some()
                && emit(Action::AnnounceLinkedAlternative {
                    object,
                    source,
                    method,
                })
            {
                return true;
            }
        }
        false
    }

    fn permitted_linked_alternative(
        &self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        method: CastMethod,
    ) -> Option<LinkedAlternative> {
        let permission = self.linked_alternative_permission(player, object, source, method)?;
        self.paid_exile_alternative_available(player, object, method, permission)
            .then_some(permission)
    }

    pub(super) fn paid_exile_alternative_available(
        &self,
        player: Player,
        object: ObjectRef,
        method: CastMethod,
        permission: LinkedAlternative,
    ) -> bool {
        let (paid, counters) = permission.terms();
        self.permitted_cast_with_alternative(
            player,
            object.card,
            method,
            CastFace::Normal,
            self.linked_play_sorcery_timing(player),
            false,
            counters,
            None,
            None,
            false,
            cast_permissions::OriginAlternative {
                linked_exile_paid: paid,
                ..Default::default()
            },
        )
    }

    pub(super) fn start_linked_alternative(
        &mut self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        method: CastMethod,
    ) {
        if method == CastMethod::Blitz {
            let permission = self
                .linked_paid_permission(player, source, object, CastFace::Normal)
                .or_rollback("approved linked Blitz");
            self.start_blitz_cast(player, object.card, Some(permission));
            return;
        }
        let permission = self
            .linked_alternative_permission(player, object, source, method)
            .or_rollback("approved linked casting permission");
        self.start_permitted_linked_alternative(player, object, method, permission);
    }

    pub(super) fn start_permitted_linked_alternative(
        &mut self,
        player: Player,
        object: ObjectRef,
        method: CastMethod,
        permission: LinkedAlternative,
    ) {
        let mut item = match method {
            CastMethod::Disguise | CastMethod::Morph => {
                let mut item = self.cast_face_down_item(player, object.card, method);
                item.cast.as_mut().or_rollback("cast record").method = method;
                item
            }
            CastMethod::Sneak => {
                let mut item = self.cast_item(player, object.card, [0; 6]);
                Self::configure_sneak(&mut item);
                item
            }
            _ => unreachable!("approved linked alternative"),
        };
        let (paid, counters) = permission.terms();
        self.select_linked_paid_cast(&mut item, paid);
        self.open_payment_announcement_configured(item, Counters::default(), None, counters, |a| {
            a.limited_cast_permission = paid
                .map(LimitedCastPermission::LinkedExilePaid)
                .map(Box::new);
        });
    }

    pub(super) fn configure_linked_paid_cast(
        item: &mut SpellView,
        permission: Option<LinkedExilePaidCast>,
    ) {
        let cast = item.cast.as_mut().or_rollback("paid spell");
        cast.spend_any_mana = permission.is_some_and(|grant| grant.spend_any_mana);
        cast.color_payment_source = permission.and_then(|grant| match grant.usage {
            Some(LinkedExilePaidUse::Class {
                ability_origin,
                minimum_class_level,
            }) => Some(CastColorPaymentSource::LinkedClass {
                object: grant.source,
                ability_origin,
                minimum_class_level,
            }),
            Some(LinkedExilePaidUse::Collection { ability_origin }) => {
                Some(CastColorPaymentSource::Collection {
                    object: grant.source,
                    ability_origin,
                })
            }
            Some(LinkedExilePaidUse::ControlledAllowance(allowance)) => {
                Some(CastColorPaymentSource::ControlledAllowance {
                    object: grant.source,
                    allowance,
                })
            }
            _ => None,
        });
        cast.exile_on_graveyard = permission.is_some_and(|grant| grant.exile_on_graveyard);
        cast.stash_origin = false;
    }

    pub(super) fn select_linked_paid_cast(
        &mut self,
        item: &mut SpellView,
        permission: Option<LinkedExilePaidCast>,
    ) {
        Self::configure_linked_paid_cast(item, permission);
        if let Some(data) = &mut self.state.linked_choices {
            data.play_approvals.retain(|row| row.0 != item.id);
        }
    }

    pub(super) fn start_linked_paid_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
        source: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
    ) {
        let permission = self
            .linked_paid_permission(player, source, object, face)
            .or_rollback("approved exact linked permission");
        self.start_selected_paid_exile_cast(player, object, face, flash_surcharge, permission);
    }

    pub(super) fn permitted_paid_exile_cast(
        &self,
        player: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        flash_surcharge: bool,
        permission: LinkedExilePaidCast,
    ) -> bool {
        self.permitted_cast_with_alternative(
            player,
            card,
            if permission.free {
                CastMethod::Free
            } else if permission.life_instead_of_mana {
                CastMethod::ExileLife
            } else {
                CastMethod::Normal
            },
            face,
            sorcery,
            flash_surcharge,
            None,
            None,
            None,
            permission.free,
            cast_permissions::OriginAlternative {
                linked_exile_paid: Some(permission),
                ..Default::default()
            },
        )
    }

    pub(super) fn start_selected_paid_exile_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
        permission: LinkedExilePaidCast,
    ) {
        let mut item = self.cast_item(player, object.card, [0; 6]);
        self.set_cast_face(&mut item, face);
        self.select_linked_paid_cast(&mut item, Some(permission));
        if permission.free {
            Self::configure_exile_free_cast(&mut item, flash_surcharge);
        } else if permission.life_instead_of_mana {
            Self::configure_mana_value_life_cast(&mut item, CastMethod::ExileLife, flash_surcharge);
        } else {
            item.cast
                .as_mut()
                .or_rollback("cast record")
                .flash_surcharge = flash_surcharge;
        }
        self.open_payment_announcement_configured(item, Counters::default(), None, None, |a| {
            a.limited_cast_permission =
                Some(Box::new(LimitedCastPermission::LinkedExilePaid(permission)));
        });
    }

    pub(super) fn start_linked_free_cast(
        &mut self,
        player: Player,
        card: CardId,
        source: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
    ) {
        let usage = LinkedFreeCastUseView {
            source,
            ability_origin: self.copy_ability_origin(source),
            player,
            turn: self.state.turn,
        };
        self.reveal_hideaway_object(self.object_ref(card));
        let mut item = self.cast_item(player, card, [0; 6]);
        self.set_cast_face(&mut item, face);
        Self::configure_exile_free_cast(&mut item, flash_surcharge);
        let data = self.state.linked_choices.get_or_insert_default();
        data.play_approvals.retain(|row| row.0 != item.id);
        data.free_cast_approvals.push(LinkedFreeCastApprovalView {
            usage,
            stack_id: item.id,
        });
        self.open_payment_announcement(item, Counters::default(), None);
    }
    pub(super) fn start_linked_counter_cast(
        &mut self,
        player: Player,
        card: CardId,
        source: ObjectRef,
        face: CastFace,
        flash_surcharge: bool,
    ) {
        let amount = self
            .linked_counter_permission(player, source, card, face)
            .or_rollback("approved linked alternative");
        let mut item = self.cast_item(player, card, [0; 6]);
        self.set_cast_face(&mut item, face);
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .flash_surcharge = flash_surcharge;
        item.cast.as_mut().or_rollback("cast record").method = CastMethod::LinkedExileCounterCost;
        if let Some(data) = &mut self.state.linked_choices {
            data.play_approvals.retain(|row| row.0 != item.id);
        }
        self.open_payment_announcement_with_origin_rules(
            item,
            Counters::default(),
            None,
            Some(amount),
            None,
            None,
        );
    }
    pub(super) fn commit_linked_free_cast(&mut self, item: &SpellView) {
        let Some(data) = &mut self.state.linked_choices else {
            return;
        };
        if let Some(index) = data
            .free_cast_approvals
            .iter()
            .position(|r| r.stack_id == item.id)
        {
            let approval = data.free_cast_approvals.remove(index);
            data.free_cast_uses.push(approval.usage);
        }
    }
}
