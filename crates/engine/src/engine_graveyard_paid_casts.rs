//! Owned paid casting permissions for this turn.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum PaidGraveyardGrant {
    Creature {
        entry_counter: Option<CounterKind>,
        additional_types: &'static [&'static str],
        repeat_with_forage: bool,
    },
    InstantSorceryAnyGraveyard,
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
    /// An exact targeted card the player owns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_card: Option<ObjectRef>,
    /// Authorizes a land play as well as a cast. Only this route makes the permanent enter tapped.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub play_tapped: bool,
    /// Generic increase on this cast route unless the spell targets a creature its caster controls.
    #[serde(skip_serializing_if = "crate::engine::is_zero_u32")]
    pub own_creature_target_surcharge: u32,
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
                .expect("paid spell")
                .permission_enters_tapped = true;
        } else if permission.instant_sorcery_any_graveyard || permission.exact_card.is_some() {
            self.item
                .cast
                .as_mut()
                .expect("paid spell")
                .exile_on_graveyard = true;
        }
        if permission.repeat_with_forage {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::OriginForage);
        }
    }
}

impl Game {
    pub(super) fn grant_paid_graveyard_cast_this_turn(
        &mut self,
        item: &SpellView,
        grant: PaidGraveyardGrant,
    ) {
        let Some(source) = item.source else { return };
        let (entry_counter, additional_types, repeat_with_forage) = match grant {
            PaidGraveyardGrant::Creature {
                entry_counter,
                additional_types,
                repeat_with_forage,
            } => (entry_counter, additional_types, repeat_with_forage),
            PaidGraveyardGrant::InstantSorceryAnyGraveyard
            | PaidGraveyardGrant::ExactCard { .. } => (None, &[][..], false),
        };
        assert!(
            additional_types
                .iter()
                .all(|subtype| crate::cards::is_creature_type(subtype))
        );
        let id = self.next_stack_id();
        self.state
            .linked_choices
            .get_or_insert_default()
            .graveyard_paid_permissions
            .push(PaidGraveyardCastPermission {
                id,
                source: source.object,
                player: item.controller,
                turn: self.state.turn,
                entry_counter,
                additional_types,
                repeat_with_forage,
                instant_sorcery_any_graveyard: matches!(
                    grant,
                    PaidGraveyardGrant::InstantSorceryAnyGraveyard
                ),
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
                own_creature_target_surcharge: match grant {
                    PaidGraveyardGrant::ExactCard {
                        own_creature_target_surcharge,
                        ..
                    } => own_creature_target_surcharge,
                    _ => 0,
                },
            });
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
        self.state
            .linked_choices
            .as_ref()?
            .graveyard_paid_permissions
            .iter()
            .copied()
            .find(|row| {
                row.player == actor
                    && row.turn == self.state.turn
                    && row.id == permission
                    && if let Some(exact) = row.exact_card {
                        exact == object
                            && card.owner == actor
                            && !definition.is_land()
                            && (!row.play_tapped
                                || face != CastFace::Back
                                || !card.card.transforming_double_face())
                    } else if row.instant_sorcery_any_graveyard {
                        crate::cards::CastFilter::InstantSorcery.matches(definition)
                    } else {
                        card.owner == actor && definition.is_creature()
                    }
            })
    }

    fn paid_graveyard_spell_definition(
        &self,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
    ) -> Option<Card> {
        let card = self.state.objects[object.card as usize].card;
        if method == CastMethod::Disguise {
            return (face == CastFace::Normal)
                .then(|| self.disguise_cast_definition(object.card))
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
        let Some(data) = &self.state.linked_choices else {
            return false;
        };
        let state = &self.state.objects[card as usize];
        let object = self.object_ref(card);
        for row in &data.graveyard_paid_permissions {
            if row.player != actor
                || row.turn != self.state.turn
                || (!row.instant_sorcery_any_graveyard && state.owner != actor)
            {
                continue;
            }
            if let Some(permission) = self.paid_graveyard_permission(
                actor,
                object,
                CastFace::Normal,
                CastMethod::Disguise,
                row.id,
            ) && self.visit_paid_graveyard_method(
                actor,
                object,
                CastFace::Normal,
                CastMethod::Disguise,
                false,
                sorcery,
                permission,
                emit,
            ) {
                return true;
            }
            for face in CastFace::choices(state.card) {
                let Some(permission) =
                    self.paid_graveyard_permission(actor, object, face, CastMethod::Normal, row.id)
                else {
                    continue;
                };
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
                let free = (permission.repeat_with_forage || permission.play_tapped)
                    && self
                        .paid_graveyard_spell_definition(object, face, CastMethod::Normal)
                        .is_some_and(|definition| {
                            self.filtered_free_cast_available(actor, definition)
                                || self.turn_free_creature_available(actor, definition)
                        });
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
                        permission,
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
            .expect("selected paid graveyard cast permission");
        let mut item = if method == CastMethod::Disguise {
            self.cast_disguised_item(actor, object.card)
        } else {
            self.cast_item(actor, object.card, [0; 6])
        };
        self.set_cast_face(&mut item, face);
        item.cast.as_mut().unwrap().method = method;
        if method == CastMethod::Sneak {
            Self::configure_sneak(&mut item);
        } else if method == CastMethod::Free && item.source.unwrap().card.x_symbols() > 0 {
            item.x = Some(0);
        }
        item.cast.as_mut().unwrap().flash_surcharge = flash_surcharge;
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
        if !permission.repeat_with_forage && !permission.instant_sorcery_any_graveyard {
            let permissions = &mut self
                .state
                .linked_choices
                .as_mut()
                .unwrap()
                .graveyard_paid_permissions;
            let position = permissions
                .iter()
                .position(|row| *row == permission)
                .expect("retained paid graveyard grant");
            permissions.remove(position);
        }
        if let Some(kind) = permission.entry_counter {
            self.record_cast_entry_counters(item.source.expect("paid spell").object, kind, 1);
        }
    }

    pub(super) fn visit_granted_graveyard_lands(
        &self,
        actor: Player,
        card: CardId,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(data) = &self.state.linked_choices else {
            return false;
        };
        let object = self.object_ref(card);
        let definition = self.state.objects[card as usize].card;
        for grant in &data.graveyard_paid_permissions {
            if !grant.play_tapped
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

    pub(super) fn consume_graveyard_land_grant(&mut self, permission: u64) {
        self.state
            .linked_choices
            .as_mut()
            .unwrap()
            .graveyard_paid_permissions
            .retain(|row| row.id != permission);
    }

    pub(super) fn expire_paid_graveyard_permissions(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            data.graveyard_paid_permissions.clear();
        }
    }
}
