//! Owned paid casting permissions for this turn.
use super::ability_world::CharacteristicWorld;
use super::*;

#[derive(Clone, Copy)]
pub(super) enum PaidGraveyardGrant {
    Creature {
        entry_counter: Option<CounterKind>,
        additional_types: &'static [&'static str],
        repeat_with_forage: bool,
    },
    InstantSorceryAnyGraveyard,
    EmblemOwnGraveyardInstantSorcery,
    OwnGraveyardSpellSubtype(&'static str),
    ExactCard {
        object: ObjectRef,
        own_creature_target_surcharge: u32,
        play_tapped: bool,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PaidGraveyardCastPermission {
    pub id: u64,
    pub source: ObjectRef,
    pub player: Player,
    pub turn: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_counter: Option<CounterKind>,
    pub additional_types: &'static [&'static str],
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repeat_with_forage: bool,
    /// Covers both owners' graveyards. The selected route redirects the spell to exile.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub instant_sorcery_any_graveyard: bool,
    /// Persistent permission from the exact command emblem; only the owner's graveyard.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub emblem_own_graveyard_instant_sorcery: bool,
    /// A repeated ordinary cast of a qualifying spell from this player's graveyard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_subtype: Option<&'static str>,
    /// An exact targeted card the player owns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_card: Option<ObjectRef>,
    /// Authorizes a land play as well as a cast. Only this route makes the permanent enter tapped.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub play_tapped: bool,
    /// Allows an ordinary spell cast or land play of this exact card.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ordinary_play: bool,
    /// Generic increase on this cast route unless the spell targets a creature its caster controls.
    #[serde(skip_serializing_if = "crate::engine::is_zero_u32")]
    pub own_creature_target_surcharge: u32,
}

impl PaidGraveyardCastPermission {
    pub(super) fn exact_card_id(&self) -> CardId {
        self.exact_card.or_rollback("exact graveyard play").card
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn own_creature_target_surcharge(&self) -> u32 {
        match self.limited_cast_permission.as_deref() {
            Some(LimitedCastPermission::PaidGraveyard(grant)) => {
                grant.own_creature_target_surcharge
            }
            _ => 0,
        }
    }

    pub(super) fn set_paid_graveyard_cast_permission(
        &mut self,
        permission: PaidGraveyardCastPermission,
    ) {
        self.limited_cast_permission =
            Some(Box::new(LimitedCastPermission::PaidGraveyard(permission)));
        if permission.play_tapped {
            self.item
                .cast
                .as_mut()
                .or_rollback("paid spell")
                .permission_enters_tapped = true;
        } else if permission.instant_sorcery_any_graveyard
            || permission.emblem_own_graveyard_instant_sorcery
            || (permission.exact_card.is_some() && !permission.ordinary_play)
        {
            self.item
                .cast
                .as_mut()
                .or_rollback("paid spell")
                .exile_on_graveyard = true;
        }
        if permission.repeat_with_forage {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::OriginForage);
        }
    }
}

impl Game {
    pub(super) fn grant_legendary_graveyard_play_this_turn(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let cohort: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let card = index as CardId;
                (object.zone == Zone::Graveyard
                    && object.owner == item.controller
                    && object.is_card()
                    && self.legendary(card))
                .then(|| self.object_ref(card))
            })
            .collect();
        if cohort.is_empty() {
            return;
        }
        let previous = self
            .state
            .linked_choices
            .as_ref()
            .and_then(|data| data.ordinary_graveyard_plays.clone());
        let mut retained = previous.iter().flat_map(|rows| rows.iter()).peekable();
        let mut merged = Vec::new();
        let mut changed = false;
        // Both inputs are already ordered by CardId. Replace a stale
        // incarnation in place and keep the IDs of overlapping live grants.
        for object in cohort {
            while let Some(row) = retained.next_if(|row| row.exact_card_id() < object.card) {
                merged.push(*row);
            }
            if let Some(row) = retained.next_if(|row| row.exact_card_id() == object.card)
                && row.exact_card == Some(object)
            {
                merged.push(*row);
                continue;
            }
            changed = true;
            merged.push(PaidGraveyardCastPermission {
                id: self.next_stack_id(),
                source: source.object,
                player: item.controller,
                turn: self.state.turn,
                entry_counter: None,
                additional_types: &[],
                repeat_with_forage: false,
                instant_sorcery_any_graveyard: false,
                emblem_own_graveyard_instant_sorcery: false,
                spell_subtype: None,
                exact_card: Some(object),
                play_tapped: false,
                ordinary_play: true,
                own_creature_target_surcharge: 0,
            });
        }
        if changed {
            merged.extend(retained.copied());
            self.state
                .linked_choices
                .get_or_insert_default()
                .ordinary_graveyard_plays = Some(merged.into());
        }
    }

    fn paid_graveyard_grants_for(
        &self,
        object: ObjectRef,
    ) -> impl Iterator<Item = &PaidGraveyardCastPermission> {
        self.state.linked_choices.iter().flat_map(move |data| {
            data.graveyard_paid_permissions
                .iter()
                .chain(ability_evaluation::ordinary_graveyard_play(self, object))
        })
    }

    pub(super) fn grant_paid_graveyard_cast_this_turn(
        &mut self,
        item: &SpellView,
        grant: PaidGraveyardGrant,
    ) {
        let Some(source) = item.source else { return };
        self.grant_paid_graveyard_cast(item.controller, source.object, grant);
    }

    pub(super) fn grant_emblem_graveyard_casts(&mut self, player: Player, emblem: ObjectRef) {
        self.grant_paid_graveyard_cast(
            player,
            emblem,
            PaidGraveyardGrant::EmblemOwnGraveyardInstantSorcery,
        );
    }

    fn grant_paid_graveyard_cast(
        &mut self,
        player: Player,
        source: ObjectRef,
        grant: PaidGraveyardGrant,
    ) {
        let spell_subtype = match grant {
            PaidGraveyardGrant::OwnGraveyardSpellSubtype(subtype) => Some(subtype),
            _ => None,
        };
        if spell_subtype.is_some()
            && self.state.linked_choices.as_ref().is_some_and(|data| {
                data.graveyard_paid_permissions.iter().any(|row| {
                    row.player == player
                        && row.turn == self.state.turn
                        && row.spell_subtype == spell_subtype
                })
            })
        {
            return;
        }
        let (entry_counter, additional_types, repeat_with_forage) = match grant {
            PaidGraveyardGrant::Creature {
                entry_counter,
                additional_types,
                repeat_with_forage,
            } => (entry_counter, additional_types, repeat_with_forage),
            PaidGraveyardGrant::InstantSorceryAnyGraveyard
            | PaidGraveyardGrant::EmblemOwnGraveyardInstantSorcery
            | PaidGraveyardGrant::OwnGraveyardSpellSubtype(_)
            | PaidGraveyardGrant::ExactCard { .. } => (None, &[][..], false),
        };
        assert!(
            additional_types
                .iter()
                .all(|subtype| crate::cards::is_creature_type(subtype))
        );
        let id = self.next_stack_id();
        let permission = PaidGraveyardCastPermission {
            id,
            source,
            player,
            turn: self.state.turn,
            entry_counter,
            additional_types,
            repeat_with_forage,
            instant_sorcery_any_graveyard: matches!(
                grant,
                PaidGraveyardGrant::InstantSorceryAnyGraveyard
            ),
            emblem_own_graveyard_instant_sorcery: matches!(
                grant,
                PaidGraveyardGrant::EmblemOwnGraveyardInstantSorcery
            ),
            spell_subtype,
            exact_card: match grant {
                PaidGraveyardGrant::ExactCard { object, .. } => Some(object),
                _ => None,
            },
            play_tapped: matches!(
                grant,
                PaidGraveyardGrant::ExactCard {
                    play_tapped: true,
                    ..
                }
            ),
            ordinary_play: false,
            own_creature_target_surcharge: match grant {
                PaidGraveyardGrant::ExactCard {
                    own_creature_target_surcharge,
                    ..
                } => own_creature_target_surcharge,
                _ => 0,
            },
        };
        self.state
            .linked_choices
            .get_or_insert_default()
            .graveyard_paid_permissions
            .push(permission);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn paid_graveyard_permission(
        &self,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        permission: u64,
    ) -> Option<PaidGraveyardCastPermission> {
        let card = self.state.objects.get(object.card as usize)?;
        if self.object_ref(object.card) != object || card.zone != Zone::Graveyard || !card.is_card()
        {
            return None;
        }
        let definition = self.paid_graveyard_spell_definition(object, face, method)?;
        if matches!(definition.effect(), Effect::Unsupported) {
            return None;
        }
        self.paid_graveyard_grants_for(object).copied().find(|row| {
            row.player == actor
                && row.id == permission
                && self.paid_graveyard_grant_active(row)
                && self.paid_graveyard_grant_allows(row, actor, object, face, definition)
        })
    }

    pub(super) fn paid_graveyard_grant_active(&self, row: &PaidGraveyardCastPermission) -> bool {
        if row.emblem_own_graveyard_instant_sorcery {
            self.state
                .objects
                .get(row.source.card as usize)
                .is_some_and(|emblem| {
                    emblem.zone == Zone::Command
                        && emblem.card.is_emblem()
                        && emblem.controller == row.player
                        && emblem.generation == row.source.generation
                })
        } else {
            row.turn == self.state.turn
        }
    }

    fn paid_graveyard_grant_allows(
        &self,
        row: &PaidGraveyardCastPermission,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        definition: Card,
    ) -> bool {
        let card = &self.state.objects[object.card as usize];
        let own = card.owner == actor;
        if let Some(exact) = row.exact_card {
            exact == object
                && own
                && !definition.is_land()
                && (!(row.play_tapped || row.ordinary_play)
                    || face != CastFace::Back
                    || !card.card.transforming_double_face())
        } else if row.instant_sorcery_any_graveyard || row.emblem_own_graveyard_instant_sorcery {
            (row.instant_sorcery_any_graveyard || own)
                && crate::cards::CastFilter::InstantSorcery.matches(definition)
        } else if let Some(subtype) = row.spell_subtype {
            own && !definition.is_land()
                && self.proposed_spell_has_subtype(actor, object, definition, subtype)
        } else {
            own && definition.is_creature()
        }
    }

    fn paid_graveyard_spell_definition(
        &self,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
    ) -> Option<Card> {
        let card = self.state.objects[object.card as usize].card;
        if method.is_face_down() {
            return (face == CastFace::Normal)
                .then(|| self.face_down_cast_definition(object.card, method))
                .flatten();
        }
        face.definition(card)
    }

    pub(super) fn visit_paid_graveyard_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let state = &self.state.objects[card as usize];
        let object = self.object_ref(card);
        if !state.is_card() {
            return false;
        }
        for &row in self.paid_graveyard_grants_for(object) {
            if row.player != actor
                || !self.paid_graveyard_grant_active(&row)
                || (!row.instant_sorcery_any_graveyard && state.owner != actor)
            {
                continue;
            }
            for method in manifest::FaceDownCause::CAST_METHODS {
                if let Some(definition) =
                    self.paid_graveyard_spell_definition(object, CastFace::Normal, method)
                    && !matches!(definition.effect(), Effect::Unsupported)
                    && self.paid_graveyard_grant_allows(
                        &row,
                        actor,
                        object,
                        CastFace::Normal,
                        definition,
                    )
                    && self.visit_paid_graveyard_method(
                        actor,
                        object,
                        CastFace::Normal,
                        method,
                        false,
                        sorcery,
                        row,
                        emit,
                    )
                {
                    return true;
                }
            }
            for face in CastFace::paid_choices(state.card) {
                let Some(definition) = face.definition(state.card) else {
                    continue;
                };
                if matches!(definition.effect(), Effect::Unsupported)
                    || !self.paid_graveyard_grant_allows(&row, actor, object, face, definition)
                {
                    continue;
                }
                if self.visit_paid_cast_alternative_face(
                    actor,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::GraveyardPaid {
                        object,
                        permission: row.id,
                    },
                    cast_alternatives,
                    emit,
                ) {
                    return true;
                }
                let free = self.turn_or_filtered_free_cast_available(actor, card, definition);
                let costs = [
                    (CastMethod::Normal, false),
                    (CastMethod::Normal, true),
                    (CastMethod::Sneak, false),
                    (CastMethod::Free, false),
                    (CastMethod::Free, true),
                ];
                for (method, flash_surcharge) in costs {
                    if method == CastMethod::Free && !free {
                        continue;
                    }
                    if method == CastMethod::Sneak
                        && (face != CastFace::Normal
                            || self.state.active != actor
                            || self.state.step != Step::Blockers
                            || !self.has_sneak_cost(actor, card))
                    {
                        continue;
                    }
                    if self.visit_paid_graveyard_method(
                        actor,
                        object,
                        face,
                        method,
                        flash_surcharge,
                        sorcery,
                        row,
                        emit,
                    ) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn visit_paid_graveyard_method(
        &self,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        sorcery: bool,
        permission: PaidGraveyardCastPermission,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        self.permitted_cast_with_alternative(
            actor,
            object.card,
            method,
            face,
            sorcery,
            flash_surcharge,
            None,
            None,
            None,
            false,
            cast_permissions::OriginAlternative {
                paid_graveyard: Some(permission),
                ..Default::default()
            },
        ) && emit(Action::AnnounceGraveyardPaid {
            object,
            permission: permission.id,
            face,
            method,
            flash_surcharge,
        })
    }

    pub(super) fn start_paid_graveyard_cast(
        &mut self,
        actor: Player,
        object: ObjectRef,
        permission: u64,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
    ) {
        let permission = self
            .paid_graveyard_permission(actor, object, face, method, permission)
            .or_rollback("selected paid graveyard cast permission");
        let mut item = if method.is_face_down() {
            self.cast_face_down_item(actor, object.card, method)
        } else {
            self.cast_item(actor, object.card, [0; 6])
        };
        self.set_cast_face(&mut item, face);
        item.cast.as_mut().or_rollback("cast record").method = method;
        if method == CastMethod::Sneak {
            Self::configure_sneak(&mut item);
        } else if method == CastMethod::Free
            && item.source.or_rollback("object source").card.x_symbols() > 0
        {
            item.x = Some(0);
        }
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .flash_surcharge = flash_surcharge;
        self.apply_paid_graveyard_spell_types(&mut item, permission);
        self.open_payment_announcement_configured(item, Counters::default(), None, None, |a| {
            a.set_paid_graveyard_cast_permission(permission);
        });
    }

    pub(super) fn consume_paid_graveyard_permission(
        &mut self,
        item: &SpellView,
        permission: PaidGraveyardCastPermission,
    ) {
        if !permission.repeat_with_forage
            && !permission.instant_sorcery_any_graveyard
            && !permission.emblem_own_graveyard_instant_sorcery
            && permission.spell_subtype.is_none()
        {
            self.remove_paid_graveyard_permission(permission);
        }
        if let Some(kind) = permission.entry_counter {
            self.record_cast_entry_counters(item.source.or_rollback("paid spell").object, kind, 1);
        }
    }

    pub(super) fn visit_granted_graveyard_lands(
        &self,
        actor: Player,
        card: CardId,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = self.object_ref(card);
        let definition = self.state.objects[card as usize].card;
        let mut grants = self.paid_graveyard_grants_for(object).peekable();
        if grants.peek().is_none() || cast_origins::graveyard_land_plays_prohibited(self, actor) {
            return false;
        }
        for grant in grants {
            if !(grant.play_tapped || grant.ordinary_play)
                || grant.exact_card != Some(object)
                || grant.player != actor
                || grant.turn != self.state.turn
                || !self.can_play_land_now(actor)
                || ability_world::CharacteristicWorld::direct_entry_prohibited(self, card)
            {
                continue;
            }
            for face in [CastFace::Normal, CastFace::Back] {
                if (face != CastFace::Back || !definition.transforming_double_face())
                    && face.definition(definition).is_some_and(Card::is_land)
                    && emit(Action::PlayGrantedGraveyardLand {
                        object,
                        permission: grant.id,
                        face,
                    })
                {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn consume_graveyard_land_grant(&mut self, object: ObjectRef, id: u64) -> bool {
        let permission = self
            .paid_graveyard_grants_for(object)
            .copied()
            .find(|row| row.id == id && row.exact_card == Some(object))
            .or_rollback("retained graveyard land grant");
        // An ordinary grant lasts for this incarnation even if a replacement
        // keeps the attempted land play in the graveyard.
        if !permission.ordinary_play {
            self.remove_paid_graveyard_permission(permission);
        }
        permission.play_tapped
    }

    fn remove_paid_graveyard_permission(&mut self, permission: PaidGraveyardCastPermission) {
        let data = self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice");
        if permission.ordinary_play {
            let rows = data
                .ordinary_graveyard_plays
                .as_mut()
                .or_rollback("exact graveyard plays");
            let position = rows
                .binary_search_by_key(
                    &permission.exact_card_id(),
                    PaidGraveyardCastPermission::exact_card_id,
                )
                .ok()
                .or_rollback("retained exact graveyard play");
            assert_eq!(rows.remove(position), permission);
            if rows.is_empty() {
                data.ordinary_graveyard_plays = None;
            }
        } else {
            let position = data
                .graveyard_paid_permissions
                .iter()
                .position(|row| *row == permission)
                .or_rollback("retained paid graveyard grant");
            data.graveyard_paid_permissions.remove(position);
        }
    }

    pub(super) fn expire_paid_graveyard_permissions(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            data.graveyard_paid_permissions
                .retain(|row| row.emblem_own_graveyard_instant_sorcery);
            data.ordinary_graveyard_plays = None;
        }
    }
}
