//! Exact source-owned permissions for one play during each of its controller's turns.
use super::outside_choices::Selection;
use super::*;
use crate::cards::{PERMANENT_KINDS, StaticAbilityFragment};

pub use rustmage_actions::SourcePlayKind;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait SourcePlayRules: Sized {
    fn matches(self, fragment: &StaticAbilityFragment) -> bool;
    fn consumed_on_cast_commit(self) -> bool;
    fn accepts(self, definition: Card) -> bool;
    fn accepts_kinds(self, definition: Card, kinds: u16) -> bool;
    fn player_scope(self, player: Player) -> Option<Player>;
}
impl SourcePlayRules for SourcePlayKind {
    fn matches(self, fragment: &StaticAbilityFragment) -> bool {
        matches!(
            (self, fragment),
            (
                Self::GraveyardArtifactCreatureFinality,
                StaticAbilityFragment::CastArtifactCreatureFromGraveyardOnceEachTurnWithFinality
            ) | (
                Self::GraveyardOrOutsidePermanent,
                StaticAbilityFragment::PlayPermanentFromGraveyardOrOutsideOnceEachTurn
            ) | (
                Self::GraveyardAuraOrEquipment,
                StaticAbilityFragment::CastAuraOrEquipmentFromGraveyardOnceEachOwnTurn
            ) | (
                Self::FilteredGraveyardPlay,
                StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn { .. }
            ) | (
                Self::GraveyardCastSacrificeCreature,
                StaticAbilityFragment::CastFromGraveyardOnceEachOwnTurnBySacrificingCreature(_)
            ) | (
                Self::CollectedExile,
                StaticAbilityFragment::PlayCollectedExileOnceEachTurn
            ) | (
                Self::LinkedExileSpellOnce,
                StaticAbilityFragment::PlayLinkedExileWithOneSpellEachTurn
            )
        )
    }

    fn consumed_on_cast_commit(self) -> bool {
        matches!(
            self,
            Self::FilteredGraveyardPlay
                | Self::GraveyardCastSacrificeCreature
                | Self::CollectedExile
                | Self::LinkedExileSpellOnce
        )
    }

    fn accepts(self, definition: Card) -> bool {
        self.accepts_kinds(definition, definition.kind_mask())
    }

    fn accepts_kinds(self, definition: Card, kinds: u16) -> bool {
        match self {
            Self::GraveyardArtifactCreatureFinality => kinds & (1 | 16) == (1 | 16),
            Self::GraveyardOrOutsidePermanent => kinds & PERMANENT_KINDS != 0,
            Self::GraveyardAuraOrEquipment => {
                definition.has_subtype("Aura") || definition.has_subtype("Equipment")
            }
            Self::CollectedExile => true,
            Self::FilteredGraveyardPlay
            | Self::GraveyardCastSacrificeCreature
            | Self::LinkedExileSpellOnce => false,
        }
    }

    fn player_scope(self, player: Player) -> Option<Player> {
        matches!(self, Self::CollectedExile | Self::LinkedExileSpellOnce).then_some(player)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourcePlayUse {
    pub source: ObjectRef,
    pub kind: SourcePlayKind,
    pub turn: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<Player>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability_origin: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GraveyardSourcePlay {
    pub source: ObjectRef,
    pub kind: SourcePlayKind,
    pub maximum_mana_value: Option<u64>,
    pub grant: Option<(Card, u16)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExiledCopyGrant {
    pub recipient: ObjectRef,
    pub template: Card,
    pub ability: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OutsidePlay {
    pub player: Player,
    pub source: Option<ObjectRef>,
    pub selection: Selection,
    pub object: ObjectRef,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exile_until_nonland_grant_copy_cast(&mut self, item: &SpellView, ability: u16) {
        let Some(recipient) = self.exile_until_first_nonland(item.controller) else {
            return;
        };
        let template = item.trigger_definition();
        let rules = template.activation(ability);
        assert!(template.self_granted_activation_template(ability));
        assert!(matches!(
            rules.cost.additional,
            Some(crate::cards::AdditionalCost {
                kind: crate::cards::EffectChoiceKind::ExileFromHand,
                ..
            })
        ));
        assert!(matches!(
            rules.program,
            [Instruction::CopyExiledSourceOfferPaidCast]
        ));
        self.state
            .exiled_copy_grants
            .get_or_insert_default()
            .push(ExiledCopyGrant {
                recipient,
                template,
                ability,
            });
    }

    fn exiled_copy_packet(&self, row: ExiledCopyGrant, actor: Player) -> SpellView {
        let mut item = self.activation_packet(actor, row.recipient.card, row.ability);
        item.set_source_definition(row.template);
        // CR 707.12 and 608.2h: the ability uses the card's last copiable
        // characteristics even if the source leaves exile before resolution.
        item.source_copy_recipe = Some(Box::new(self.copiable_recipe(row.recipient)));
        item
    }

    pub(super) fn visit_exiled_copy_grants(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let requested = match proposed {
            Some(Action::AnnounceExiledCopyGrant { source }) => Some(*source),
            Some(_) => return false,
            None => None,
        };
        if self.state.active != actor
            || self.nonmana_actions_prohibited()
            || ability_evaluation::enchanted_nonmana_nonloyalty_prohibited(self, actor)
        {
            return false;
        }
        let Some(rows) = self.state.exiled_copy_grants.as_ref() else {
            return false;
        };
        for &row in rows.iter() {
            if requested.is_some_and(|object| object != row.recipient) {
                continue;
            }
            let id = row.recipient.card;
            if self.object_ref(id) != row.recipient
                || self.state.objects[id as usize].zone != Zone::Exile
                || self.state.objects[id as usize].owner != actor
                || self.named_activation_prohibited(id)
                || ability_world::CharacteristicWorld::activation_prohibited(self, actor, id)
            {
                continue;
            }
            let item = self.exiled_copy_packet(row, actor);
            if self.initial_activation_packet_target_fundable(&item, &Counters::default())
                && emit(Action::AnnounceExiledCopyGrant {
                    source: row.recipient,
                })
            {
                return true;
            }
        }
        false
    }

    pub(super) fn announce_exiled_copy_grant(&mut self, actor: Player, source: ObjectRef) {
        let row = *self
            .state
            .exiled_copy_grants
            .as_ref()
            .or_rollback("exiled copy grants")
            .iter()
            .find(|row| row.recipient == source)
            .or_rollback("announce exiled copy grant");
        let mut item = self.exiled_copy_packet(row, actor);
        item.id = self.next_stack_id();
        self.state.passes = 0;
        self.open_payment_announcement(item, Counters::default(), None);
    }

    pub(super) fn copy_exiled_source_offer_paid_cast(&mut self, item: &SpellView) -> bool {
        let Some(recipe) = item.source_copy_recipe.as_ref() else {
            return false;
        };
        let recipe = **recipe;
        let copy = self.allocate_card_copy(recipe.definition, item.controller);
        self.set_copy_recipe(copy, recipe);
        self.offer_cards_paid_cast(item.controller, Zone::Exile, vec![copy], Some(1));
        true
    }
    pub(super) fn source_play_available(
        &self,
        actor: Player,
        source: ObjectRef,
        kind: SourcePlayKind,
    ) -> bool {
        let player = kind.player_scope(actor);
        let ability_origin = player.and_then(|_| self.copy_ability_origin(source));
        if player.is_none() && self.state.active != actor
            || self.object_ref(source.card) != source
            || self.state.source_play_uses.as_ref().is_some_and(|uses| {
                uses.iter().any(|row| {
                    row.source == source
                        && row.kind == kind
                        && row.player == player
                        && row.ability_origin == ability_origin
                        && row.turn == self.state.turn
                })
            })
        {
            return false;
        }
        let object = &self.state.objects[source.card as usize];
        if object.zone != Zone::Battlefield
            || object.controller != actor
            || self.is_face_down(source)
        {
            return false;
        }
        let definition = self.copiable_recipe(source).definition;
        if definition != object.card {
            // A Clone-like copy keeps its physical card identity. The copied
            // definition may have this static permission even when the
            // printed static-source index does not contain this object.
            return self.printed_abilities_available(source.card)
                && definition
                    .static_fragments()
                    .any(|fragment| kind.matches(fragment));
        }
        definition.static_fragments().any(|fragment| {
            kind.matches(fragment)
                && self.continuous_fragment_available(source.card, |found| {
                    std::ptr::eq(found, fragment)
                })
        })
    }

    pub(super) fn source_play_sources(
        &self,
        actor: Player,
        kind: SourcePlayKind,
        requested: Option<ObjectRef>,
    ) -> Vec<ObjectRef> {
        let copied = self
            .state
            .copy_recipes
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter().map(|row| row.object.card));
        let mut sources = Vec::new();
        let mut seen = linear::IdSet::default();
        for id in self.state.static_sources.iter().copied().chain(copied) {
            legality_work::relation_reads(1);
            if requested.is_some_and(|r| r != self.object_ref(id)) || !seen.insert(id) {
                continue;
            }
            let source = self.object_ref(id);
            if self.source_play_available(actor, source, kind) {
                sources.push(source);
            }
        }
        sources
    }

    pub(super) fn use_source_play(
        &mut self,
        actor: Player,
        source: ObjectRef,
        kind: SourcePlayKind,
    ) {
        let origin = kind
            .player_scope(actor)
            .and_then(|_| self.copy_ability_origin(source));
        self.use_source_play_with_origin(actor, source, kind, origin);
    }

    pub(super) fn use_source_play_with_origin(
        &mut self,
        actor: Player,
        source: ObjectRef,
        kind: SourcePlayKind,
        ability_origin: Option<u64>,
    ) {
        let turn = self.state.turn;
        let player = kind.player_scope(actor);
        let uses = self.state.source_play_uses.get_or_insert_default();
        uses.retain(|row| row.turn == turn);
        assert!(!uses.iter().any(|row| row.source == source
            && row.kind == kind
            && row.player == player
            && row.ability_origin == ability_origin));
        uses.push(SourcePlayUse {
            source,
            kind,
            turn,
            player,
            ability_origin,
        });
    }

    fn filtered_graveyard_play(
        &self,
        source: ObjectRef,
    ) -> (
        Card,
        crate::cards::CastFilter,
        Option<u64>,
        bool,
        Option<u16>,
    ) {
        let definition = self.copiable_recipe(source).definition;
        let (spells, maximum, lands, grant) = definition
            .static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
                    spells,
                    maximum_mana_value,
                    lands,
                    granted_trigger,
                } => Some((spells, maximum_mana_value, lands, granted_trigger)),
                _ => None,
            })
            .or_rollback("exact graveyard play source");
        (definition, spells, maximum, lands, grant)
    }

    pub(super) fn graveyard_source_play(&self, source: ObjectRef) -> GraveyardSourcePlay {
        let (definition, _, maximum_mana_value, _, grant) = self.filtered_graveyard_play(source);
        GraveyardSourcePlay {
            source,
            kind: SourcePlayKind::FilteredGraveyardPlay,
            maximum_mana_value,
            grant: grant.map(|ability| (definition, ability)),
        }
    }

    pub(super) fn deferred_graveyard_source_play(
        &self,
        source: ObjectRef,
        kind: SourcePlayKind,
    ) -> Option<GraveyardSourcePlay> {
        match kind {
            SourcePlayKind::FilteredGraveyardPlay => Some(self.graveyard_source_play(source)),
            SourcePlayKind::GraveyardCastSacrificeCreature => Some(GraveyardSourcePlay {
                source,
                kind,
                maximum_mana_value: None,
                grant: None,
            }),
            _ => None,
        }
    }

    pub(super) fn source_graveyard_play_accepts(
        &self,
        actor: Player,
        source: ObjectRef,
        kind: SourcePlayKind,
        object: ObjectRef,
        definition: Card,
    ) -> bool {
        let (spells, maximum, lands) = match kind {
            SourcePlayKind::FilteredGraveyardPlay => {
                let (_, spells, maximum, lands, _) = self.filtered_graveyard_play(source);
                (spells, maximum, lands)
            }
            SourcePlayKind::GraveyardCastSacrificeCreature => {
                let provider = self.copiable_recipe(source).definition;
                let spells = match provider
                    .static_fragments()
                    .find_map(|fragment| match *fragment {
                        StaticAbilityFragment::CastFromGraveyardOnceEachOwnTurnBySacrificingCreature(
                            filter,
                        ) => Some(filter),
                        _ => None,
                    })
                     { Some(value) => value, None => return false };
                (spells, None, false)
            }
            _ => {
                return kind.accepts_kinds(
                    definition,
                    self.spell_face_kinds_for(actor, object, definition),
                );
            }
        };
        if definition.is_land() {
            return lands;
        }
        maximum.is_none_or(|maximum| definition.fixed_mana_value() <= maximum)
            && self.proposed_spell_matches(actor, object, definition, spells)
    }

    pub(super) fn record_source_cast_finality(&mut self, item: &SpellView, kind: SourcePlayKind) {
        if kind == SourcePlayKind::GraveyardArtifactCreatureFinality {
            self.record_cast_entry_counters(
                item.source.or_rollback("cast permanent").object,
                CounterKind::Finality,
                1,
            );
        }
    }

    pub(super) fn grant_graveyard_source_play_trigger(
        &mut self,
        recipient: ObjectRef,
        controller: Player,
        play: GraveyardSourcePlay,
    ) {
        if let Some((definition, ability)) = play.grant {
            self.grant_trigger_to_entering_object(
                recipient,
                play.source,
                definition,
                controller,
                ability,
            );
        }
    }

    pub(super) fn visit_source_graveyard_plays(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        sorcery: bool,
        casting_prohibited: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let requested = match Self::priority_origin(proposed) {
            Some(PaidCastOrigin::SourcePlay {
                source,
                kind,
                outside: false,
            }) => Some((source, kind)),
            Some(_) => return false,
            None => None,
        };
        let graveyard = std::cell::OnceCell::new();
        for kind in [
            SourcePlayKind::GraveyardArtifactCreatureFinality,
            SourcePlayKind::GraveyardOrOutsidePermanent,
            SourcePlayKind::GraveyardAuraOrEquipment,
            SourcePlayKind::FilteredGraveyardPlay,
            SourcePlayKind::GraveyardCastSacrificeCreature,
        ] {
            if requested.is_some_and(|(_, wanted)| wanted != kind) {
                continue;
            }
            for source in self.source_play_sources(actor, kind, requested.map(|p| p.0)) {
                let cards =
                    graveyard.get_or_init(|| self.priority_graveyard_cards(actor, proposed));
                if cards.is_empty() {
                    return false;
                }
                for &card in legality_work::rows(cards) {
                    let object = &self.state.objects[card as usize];
                    if matches!(
                        kind,
                        SourcePlayKind::FilteredGraveyardPlay
                            | SourcePlayKind::GraveyardOrOutsidePermanent
                            | SourcePlayKind::GraveyardArtifactCreatureFinality
                    ) && !casting_prohibited
                    {
                        for method in manifest::FaceDownCause::CAST_METHODS {
                            if let Some(definition) = self.face_down_cast_definition(card, method)
                                && (sorcery
                                    || self.cast_timing_granted(
                                        actor,
                                        self.object_ref(card),
                                        definition,
                                    ))
                                && self.source_graveyard_play_accepts(
                                    actor,
                                    source,
                                    kind,
                                    self.object_ref(card),
                                    definition,
                                )
                                && self.face_down_spell_fundable(actor, card, definition, 0)
                                && emit(match method {
                                    CastMethod::Disguise => {
                                        Action::AnnounceSourceGraveyardDisguise {
                                            card,
                                            source,
                                            play_kind: kind,
                                        }
                                    }
                                    CastMethod::Morph => Action::AnnounceSourceGraveyardMorph {
                                        card,
                                        source,
                                        play_kind: kind,
                                    },
                                    _ => unreachable!("face-down casting method"),
                                })
                            {
                                return true;
                            }
                        }
                    }
                    for face in CastFace::paid_choices(object.card) {
                        let Some(definition) = face.definition(object.card) else {
                            continue;
                        };
                        if (face == CastFace::Back && object.card.transforming_double_face())
                            || !self.source_graveyard_play_accepts(
                                actor,
                                source,
                                kind,
                                self.object_ref(card),
                                definition,
                            )
                        {
                            continue;
                        }
                        if definition.is_land() {
                            if matches!(
                                kind,
                                SourcePlayKind::GraveyardOrOutsidePermanent
                                    | SourcePlayKind::FilteredGraveyardPlay
                            ) && matches!(face, CastFace::Normal | CastFace::Back)
                                && !ability_world::CharacteristicWorld::direct_entry_prohibited(
                                    self, card,
                                )
                                && sorcery
                                && self.can_play_land_now(actor)
                                && !cast_origins::graveyard_land_plays_prohibited(self, actor)
                                && emit(Self::permitted_land_play(
                                    self.object_ref(card),
                                    LandPlayPermission::GraveyardSource { source, kind },
                                    face,
                                ))
                            {
                                return true;
                            }
                        } else if !casting_prohibited {
                            if self.visit_paid_cast_alternative_face(
                                actor,
                                card,
                                face,
                                sorcery,
                                PaidCastOrigin::SourcePlay {
                                    source,
                                    kind,
                                    outside: false,
                                },
                                cast_alternatives,
                                emit,
                            ) {
                                return true;
                            }
                            let graveyard_source =
                                self.deferred_graveyard_source_play(source, kind);
                            if face == CastFace::Normal
                                && self.sneak_window(actor, card)
                                && self.permitted_cast_with_alternative(
                                    actor,
                                    card,
                                    CastMethod::Sneak,
                                    face,
                                    sorcery,
                                    false,
                                    None,
                                    None,
                                    None,
                                    false,
                                    cast_permissions::OriginAlternative {
                                        graveyard_source,
                                        ..Default::default()
                                    },
                                )
                                && emit(Action::AnnounceSneak {
                                    card,
                                    permission: Some(SneakPermission::Source { source, kind }),
                                })
                            {
                                return true;
                            }
                            for flash_surcharge in [false, true] {
                                if self.permitted_cast_with_alternative(
                                    actor,
                                    card,
                                    CastMethod::Normal,
                                    face,
                                    sorcery,
                                    flash_surcharge,
                                    None,
                                    None,
                                    None,
                                    false,
                                    cast_permissions::OriginAlternative {
                                        graveyard_source,
                                        ..Default::default()
                                    },
                                ) && emit(Action::AnnounceSourceGraveyard {
                                    card,
                                    source,
                                    play_kind: kind,
                                    face,
                                    flash_surcharge,
                                }) {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }

    pub(super) fn visit_source_outside_plays(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        casting_prohibited: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let (grant, selected) = match proposed {
            Some(Action::SelectGrantedOutsidePlay { selection }) => (None, Some(*selection)),
            Some(Action::SelectOutsideSourcePlay { source, selection }) => {
                (Some(*source), Some(*selection))
            }
            Some(_) => return false,
            None => (None, None),
        };
        if self.decision_controller(actor) != actor {
            return false;
        }
        let Some(outside) = self.state.outside_game.as_ref() else {
            return false;
        };
        if grant.is_none() && outside.plays_remaining[actor.index()] != 0 {
            let mut proposal = self.clone();
            for selection in outside.candidates(actor) {
                if selected.is_some_and(|requested| requested != selection) {
                    continue;
                }
                proposal.select_outside_source_play(actor, None, selection);
                let legal = proposal
                    .visit_selected_outside_source_play(cast_alternatives, &mut |action| {
                        action != Action::CancelOutsideSourcePlay
                    });
                proposal.cancel_outside_source_play();
                if legal && emit(Action::SelectGrantedOutsidePlay { selection }) {
                    return true;
                }
            }
        }
        if proposed.is_some() && grant.is_none() {
            return false;
        }
        let kind = SourcePlayKind::GraveyardOrOutsidePermanent;
        for source in self.source_play_sources(actor, kind, grant) {
            for selection in outside.candidates(actor) {
                if selected.is_some_and(|requested| requested != selection) {
                    continue;
                }
                let card = outside.card(actor, selection);
                let can_land = (card.is_land() && self.can_play_land_now(actor))
                    || self.can_play_modal_land_back(actor, card);
                let can_spell = !casting_prohibited
                    && (card.disguise_spec().is_some()
                        || card.morph_spec().is_some()
                        || CastFace::paid_choices(card).any(|face| {
                            face.definition(card)
                                .is_some_and(|d| !d.is_land() && kind.accepts(d))
                        }));
                if (can_land || can_spell)
                    && emit(Action::SelectOutsideSourcePlay { source, selection })
                {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn select_outside_source_play(
        &mut self,
        actor: Player,
        source: Option<ObjectRef>,
        selection: Selection,
    ) {
        let card = self
            .state
            .outside_game
            .as_ref()
            .or_rollback("outside game")
            .card(actor, selection);
        let object = self.allocate_outside_play_object(actor, card);
        self.state.outside_play = Some(OutsidePlay {
            player: actor,
            source,
            selection,
            object,
        });
        self.state.pending = Pending::OutsideSourcePlay { player: actor };
    }

    pub(super) fn visit_selected_outside_source_play(
        &self,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if emit(Action::CancelOutsideSourcePlay) {
            return true;
        }
        let Some(offer) = self.state.outside_play.as_ref() else {
            return false;
        };
        let actor = offer.player;
        let card = offer.object.card;
        let definition = self.state.objects[card as usize].card;
        let sorcery = self.state.active == actor
            && matches!(self.state.step, Step::Main1 | Step::Main2)
            && self.state.stack.is_empty();
        if definition.is_land()
            && self.can_play_land_now(actor)
            && emit(Action::PlaySelectedOutsideLand)
        {
            return true;
        }
        if self.can_play_modal_land_back(actor, definition) && emit(Action::PlayLandBack { card }) {
            return true;
        }
        if self.casting_prohibited_for(actor) || self.nonhand_cast_prohibited(actor) {
            return false;
        }
        // Both Wish and The Holodeck allow the proposed face-down creature.
        for method in manifest::FaceDownCause::CAST_METHODS {
            if self.permitted_cast_available(actor, card, method, CastFace::Normal, sorcery, false)
                && emit(match method {
                    CastMethod::Disguise => Action::AnnounceDisguise { card },
                    CastMethod::Morph => Action::AnnounceMorph { card },
                    _ => unreachable!("face-down casting method"),
                })
            {
                return true;
            }
        }
        if (offer.source.is_none()
            || SourcePlayKind::GraveyardOrOutsidePermanent.accepts(definition))
            && self.sneak_window(actor, card)
            && self.permitted_cast_available(
                actor,
                card,
                CastMethod::Sneak,
                CastFace::Normal,
                sorcery,
                false,
            )
            && emit(Action::AnnounceSneak {
                card,
                permission: None,
            })
        {
            return true;
        }
        if offer.source.is_none()
            && definition.blitz_spec().is_some()
            && self.permitted_cast_available(
                actor,
                card,
                CastMethod::Blitz,
                CastFace::Normal,
                sorcery,
                false,
            )
            && emit(Action::AnnounceBlitz {
                object: offer.object,
            })
        {
            return true;
        }
        for face in CastFace::paid_choices(definition) {
            if !face.definition(definition).is_some_and(|d| {
                !d.is_land()
                    && (offer.source.is_none()
                        || SourcePlayKind::GraveyardOrOutsidePermanent.accepts(d))
            }) || (face == CastFace::Back && definition.transforming_double_face())
            {
                continue;
            }
            if self.visit_paid_cast_alternative_face(
                actor,
                card,
                face,
                sorcery,
                offer
                    .source
                    .map_or(PaidCastOrigin::GrantedOutsidePlay, |source| {
                        PaidCastOrigin::SourcePlay {
                            source,
                            kind: SourcePlayKind::GraveyardOrOutsidePermanent,
                            outside: true,
                        }
                    }),
                cast_alternatives,
                emit,
            ) {
                return true;
            }
            for flash_surcharge in [false, true] {
                if self.permitted_cast_available(
                    actor,
                    card,
                    CastMethod::Normal,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(if offer.source.is_some() {
                    Action::AnnounceSelectedOutsidePermanent {
                        face,
                        flash_surcharge,
                    }
                } else {
                    Action::AnnounceSelectedOutsideSpell {
                        face,
                        flash_surcharge,
                    }
                }) {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn cancel_outside_source_play(&mut self) {
        let offer = self.state.outside_play.take().or_rollback("outside play");
        assert_eq!(offer.object.card as usize + 1, self.state.objects.len());
        self.state.objects.pop();
        self.state.pending = Pending::Priority;
    }

    pub(super) fn commit_outside_face_down(&mut self, method: CastMethod) -> CardId {
        // The face-down spell could be any of the known candidates for this method.
        let cause = manifest::FaceDownCause::for_cast(method).or_rollback("face-down method");
        // Preserve public knowledge of unrelated outside cards.
        let p = self
            .state
            .outside_play
            .as_ref()
            .or_rollback("outside play")
            .player
            .index();
        let outside = self.state.outside_game.as_mut().or_rollback("outside game");
        let pool = &outside.pools[p];
        outside.known[p].retain(|&index| !cause.can_cast(pool[usize::from(index)]));
        self.commit_outside_source_play()
    }

    pub(super) fn commit_outside_source_play(&mut self) -> CardId {
        let offer = self.state.outside_play.take().or_rollback("outside play");
        let card = self
            .state
            .outside_game
            .as_mut()
            .or_rollback("outside game")
            .take_card(offer.player, offer.selection, false);
        assert_eq!(self.state.objects[offer.object.card as usize].card, card);
        if let Some(source) = offer.source {
            self.use_source_play(
                offer.player,
                source,
                SourcePlayKind::GraveyardOrOutsidePermanent,
            );
        } else {
            self.state
                .outside_game
                .as_mut()
                .or_rollback("outside game")
                .plays_remaining[offer.player.index()] -= 1;
        }
        self.state.pending = Pending::Priority;
        offer.object.card
    }
}
