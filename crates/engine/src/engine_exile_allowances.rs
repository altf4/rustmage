//! A finite number of committed plays from a remembered batch or current linked exiles.
use super::*;
use crate::cards::CastFilter;
use linked_source_casts::{LinkedExilePaidCast, LinkedExilePaidUse};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AllowedUse {
    InstantSorcery,
    Play,
    CastThenExile,
    AnyTypeCastThenExile,
    FreeCreature,
}

/// A finite right to commit eligible spells or lands from these exiled cards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaidExileAllowance {
    pub id: u64,
    pub resolution: u64,
    pub source: ObjectRef,
    pub player: Player,
    /// The original public incarnations for a fixed batch, or the current face-up linked exiles.
    pub objects: Vec<ObjectRef>,
    pub expiry: ExilePlayExpiry,
    pub remaining: u16,
    /// Spells played this way cost life equal to their mana value instead of their mana cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub life_instead_of_mana: bool,
    /// Only creature spells cast without paying their mana cost use this allowance.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub free_creature: bool,
    /// Authorize all legal spell faces and land plays through this allowance.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub allow_all_card_types: bool,
    /// The spell announced through this particular allowance is exiled instead of going to graveyard.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cast_then_exile: bool,
    /// Allow eligible mana to pay for any type of mana on this exact cast route.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spend_any_mana: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LinkedCohort {
    ability_origin: Option<u64>,
    acquisition: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ExileAllowance {
    pub view: PaidExileAllowance,
    linked: Option<LinkedCohort>,
}

impl ExileAllowance {
    fn linked_objects<'a>(
        &'a self,
        game: &'a Game,
        linked: LinkedCohort,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        game.iter_linked_exile_for_cohort(
            self.view.source,
            linked.ability_origin,
            linked.acquisition,
        )
    }

    fn contains(&self, game: &Game, object: ObjectRef) -> bool {
        match self.linked {
            Some(linked) => self
                .linked_objects(game, linked)
                .any(|candidate| candidate == object),
            None => ability_evaluation::exile_index(game).map_or_else(
                || {
                    legality_work::relation_reads(self.view.objects.len());
                    legality_work::rows(&self.view.objects).contains(&object)
                },
                |index| index.allowance(object, self.view.id),
            ),
        }
    }

    fn observation(&self, game: &Game) -> PaidExileAllowance {
        let mut view = self.view.clone();
        if let Some(linked) = self.linked {
            view.objects = self
                .linked_objects(game, linked)
                .filter(|&object| game.is_exact_face_up_exile_card(object))
                .collect();
        }
        view
    }
}

impl Game {
    pub(super) fn grant_remembered_exile_allowance(
        &mut self,
        item: &SpellView,
        allowed_use: AllowedUse,
        expiry: ExilePlayExpiry,
        remaining: u16,
        life_instead_of_mana: bool,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let mut objects = std::mem::take(&mut self.state.active_resolution_mut().milled);
        objects.retain(|&object| self.is_exact_face_up_exile_card(object));
        if objects.is_empty()
            || remaining == 0
            || expiry == ExilePlayExpiry::WhileSourceControlled
                && !(self.object_ref(source.id) == source.object
                    && self.on_battlefield(source.id)
                    && self.state.objects[source.id as usize].controller == item.controller)
        {
            return;
        }
        let id = self.next_stack_id();
        self.state
            .linked_choices
            .get_or_insert_default()
            .paid_exile_allowances
            .push(ExileAllowance {
                view: PaidExileAllowance {
                    id,
                    resolution: item.id,
                    source: source.object,
                    player: item.controller,
                    objects: objects.into(),
                    expiry,
                    remaining,
                    life_instead_of_mana,
                    free_creature: allowed_use == AllowedUse::FreeCreature,
                    allow_all_card_types: allowed_use == AllowedUse::Play,
                    cast_then_exile: matches!(
                        allowed_use,
                        AllowedUse::CastThenExile | AllowedUse::AnyTypeCastThenExile
                    ),
                    spend_any_mana: allowed_use == AllowedUse::AnyTypeCastThenExile,
                },
                linked: None,
            });
    }

    pub(super) fn grant_linked_exile_free_creature_allowance(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        let id = self.next_stack_id();
        let expiry = ExilePlayExpiry::Turn(self.state.turn);
        self.state
            .linked_choices
            .get_or_insert_default()
            .paid_exile_allowances
            .push(ExileAllowance {
                view: PaidExileAllowance {
                    id,
                    resolution: item.id,
                    source: source.object,
                    player: item.controller,
                    objects: Vec::new(),
                    expiry,
                    remaining: 1,
                    life_instead_of_mana: false,
                    free_creature: true,
                    allow_all_card_types: false,
                    cast_then_exile: false,
                    spend_any_mana: false,
                },
                linked: Some(LinkedCohort {
                    ability_origin: item.source_ability_origin,
                    acquisition: item.linked_activation_cohort(),
                }),
            });
    }

    pub(super) fn paid_exile_allowance_views(&self) -> Vec<PaidExileAllowance> {
        self.state
            .linked_choices
            .as_ref()
            .map_or_else(Vec::new, |state| {
                state
                    .paid_exile_allowances
                    .iter()
                    .map(|grant| grant.observation(self))
                    .collect()
            })
    }

    pub(super) fn is_exact_face_up_exile_card(&self, reference: ObjectRef) -> bool {
        self.state
            .objects
            .get(reference.card as usize)
            .is_some_and(|card| {
                card.generation == reference.generation
                    && card.zone == Zone::Exile
                    && card.is_card()
                    && !self.exiled_face_down(reference)
            })
    }

    pub(super) fn exile_allowance_permission(
        &self,
        player: Player,
        object: ObjectRef,
        face: CastFace,
        allowance: u64,
    ) -> Option<LinkedExilePaidCast> {
        let grant = self.exile_allowance_grant(player, object, allowance)?;
        let physical = self.state.objects[object.card as usize].card;
        Self::exile_allowance_cast_receipt(grant, physical, face)
    }

    fn exile_allowance_grant(
        &self,
        player: Player,
        object: ObjectRef,
        allowance: u64,
    ) -> Option<&PaidExileAllowance> {
        if !self.is_exact_face_up_exile_card(object) {
            return None;
        }
        let grant = self
            .state
            .linked_choices
            .as_ref()?
            .paid_exile_allowances
            .iter()
            .find(|grant| {
                grant.view.player == player
                    && grant.view.id == allowance
                    && grant.view.expiry.active(self.state.turn)
                    && grant.contains(self, object)
            })?;
        Some(&grant.view)
    }

    // Check the proposed spell, which can differ from the front face.
    fn exile_allowance_alternative(
        &self,
        grant: &PaidExileAllowance,
        object: ObjectRef,
        method: CastMethod,
    ) -> Option<LinkedExilePaidCast> {
        if grant.free_creature || grant.life_instead_of_mana {
            return None;
        }
        let spell = match method {
            CastMethod::Disguise | CastMethod::Morph => {
                self.face_down_cast_definition(object.card, method)?
            }
            CastMethod::Sneak if self.sneak_window(grant.player, object.card) => {
                self.state.objects[object.card as usize].card
            }
            _ => return None,
        };
        Self::exile_allowance_cast_receipt(grant, spell, CastFace::Normal)
    }

    pub(super) fn start_exile_allowance_alternative(
        &mut self,
        player: Player,
        object: ObjectRef,
        allowance: u64,
        method: CastMethod,
    ) {
        let permission = self
            .exile_allowance_grant(player, object, allowance)
            .and_then(|grant| self.exile_allowance_alternative(grant, object, method))
            .or_rollback("approved exact exile alternative");
        self.start_permitted_linked_alternative(
            player,
            object,
            method,
            linked_source_casts::LinkedAlternative::Paid(permission),
        );
    }

    fn exile_allowance_cast_receipt(
        grant: &PaidExileAllowance,
        physical: Card,
        face: CastFace,
    ) -> Option<LinkedExilePaidCast> {
        let spell = face.definition(physical)?;
        let permitted_face = if grant.free_creature {
            face != CastFace::Prototype && CastFilter::Creature.matches(spell)
        } else {
            grant.allow_all_card_types
                || grant.cast_then_exile
                || CastFilter::InstantSorcery.matches(spell)
        };
        if spell.is_land() || !permitted_face || matches!(spell.effect(), Effect::Unsupported) {
            return None;
        }
        Some(LinkedExilePaidCast {
            source: grant.source,
            entry_counter: None,
            grants_flash: false,
            spend_any_mana: grant.spend_any_mana,
            life_instead_of_mana: grant.life_instead_of_mana,
            free: grant.free_creature,
            exile_on_graveyard: grant.cast_then_exile,
            usage: Some(if grant.expiry == ExilePlayExpiry::WhileSourceControlled {
                LinkedExilePaidUse::ControlledAllowance(grant.id)
            } else {
                LinkedExilePaidUse::Allowance(grant.id)
            }),
        })
    }

    pub(super) fn visit_exile_allowance_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        exile_zero: &[ObjectRef],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(data) = &self.state.linked_choices else {
            return false;
        };
        if data.paid_exile_allowances.is_empty() {
            return false;
        }
        let object = self.object_ref(card);
        if !self.is_exact_face_up_exile_card(object) {
            return false;
        }
        let physical = self.state.objects[card as usize].card;
        for allowance in &data.paid_exile_allowances {
            let grant = &allowance.view;
            if grant.player != player
                || !grant.expiry.active(self.state.turn)
                || !allowance.contains(self, object)
            {
                continue;
            }
            let allowance = grant.id;
            for method in manifest::FaceDownCause::CAST_METHODS
                .into_iter()
                .chain([CastMethod::Sneak])
            {
                if let Some(permission) = self.exile_allowance_alternative(grant, object, method)
                    && self.paid_exile_alternative_available(
                        player,
                        object,
                        method,
                        linked_source_casts::LinkedAlternative::Paid(permission),
                    )
                    && emit(Action::AnnounceExileAllowanceAlternative {
                        object,
                        allowance,
                        method,
                    })
                {
                    return true;
                }
            }
            for face in CastFace::paid_choices(physical) {
                let Some(receipt) = Self::exile_allowance_cast_receipt(grant, physical, face)
                else {
                    continue;
                };
                if !grant.life_instead_of_mana
                    && !grant.free_creature
                    && face == CastFace::Normal
                    && self.exile_blitz_available(player, card, sorcery, receipt)
                    && emit(Action::AnnounceExileAllowanceBlitz { object, allowance })
                {
                    return true;
                }
                if !grant.life_instead_of_mana
                    && !grant.free_creature
                    && (self.visit_exile_zero_face(
                        player,
                        object,
                        face,
                        sorcery,
                        ExileZeroOrigin::Allowance { allowance },
                        exile_zero,
                        emit,
                    ) || self.visit_paid_cast_alternative_face(
                        player,
                        card,
                        face,
                        sorcery,
                        PaidCastOrigin::ExileAllowance { object, allowance },
                        cast_alternatives,
                        emit,
                    ))
                {
                    return true;
                }
                for flash_surcharge in [false, true] {
                    if self.permitted_paid_exile_cast(
                        player,
                        card,
                        face,
                        sorcery,
                        flash_surcharge,
                        receipt,
                    ) && emit(Action::AnnounceExileAllowance {
                        object,
                        allowance,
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

    pub(super) fn visit_exile_allowance_lands(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(data) = &self.state.linked_choices else {
            return false;
        };
        if !sorcery {
            return false;
        }
        let object = self.object_ref(card);
        self.is_exact_face_up_exile_card(object)
            && data
                .paid_exile_allowances
                .iter()
                .filter(|allowance| {
                    let grant = &allowance.view;
                    grant.allow_all_card_types
                        && grant.player == player
                        && grant.expiry.active(self.state.turn)
                        && allowance.contains(self, object)
                })
                .any(|allowance| {
                    let grant = &allowance.view;
                    self.visit_permitted_exile_lands(
                        player,
                        object,
                        LandPlayPermission::ExileAllowance {
                            allowance: grant.id,
                        },
                        emit,
                    )
                })
    }

    pub(super) fn start_exile_allowance_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
        allowance: u64,
        face: CastFace,
        flash_surcharge: bool,
    ) {
        let receipt = self
            .exile_allowance_permission(player, object, face, allowance)
            .or_rollback("approved exact exile allowance");
        self.start_selected_paid_exile_cast(player, object, face, flash_surcharge, receipt);
    }

    pub(super) fn start_exile_allowance_blitz(
        &mut self,
        player: Player,
        object: ObjectRef,
        allowance: u64,
    ) {
        let receipt = self
            .exile_allowance_permission(player, object, CastFace::Normal, allowance)
            .or_rollback("approved exact exile Blitz allowance");
        self.start_blitz_cast(player, object.card, Some(receipt));
    }

    pub(super) fn use_exile_allowance(&mut self, allowance: u64, player: Player) {
        let grants = &mut self
            .state
            .linked_choices
            .as_mut()
            .or_rollback("linked choice")
            .paid_exile_allowances;
        let index = grants
            .iter()
            .position(|grant| grant.view.id == allowance && grant.view.player == player)
            .or_rollback("unspent approved exile allowance");
        let grant = &mut grants[index].view;
        grant.remaining -= 1;
        if grant.remaining == 0 {
            grants.remove(index);
        }
    }

    pub(super) fn end_controlled_exile_allowances(&mut self, sources: &[ObjectRef]) {
        if let Some(data) = &mut self.state.linked_choices {
            data.paid_exile_allowances.retain(|grant| {
                grant.view.expiry != ExilePlayExpiry::WhileSourceControlled
                    || !sources.contains(&grant.view.source)
            });
        }
    }

    pub(super) fn begin_exile_allowance_turn(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            for grant in &mut data.paid_exile_allowances {
                let grant = &mut grant.view;
                if grant.player == self.state.active {
                    grant.expiry.reach_next_turn(self.state.turn);
                }
            }
        }
    }

    pub(super) fn expire_exile_allowances(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            data.paid_exile_allowances
                .retain(|grant| !grant.view.expiry.ends_in_cleanup(self.state.turn));
        }
    }

    pub(super) fn expire_exile_allowances_at_end_step(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            let boundary = ExilePlayExpiry::StartOfNextEndStep(self.state.active);
            data.paid_exile_allowances
                .retain(|grant| grant.view.expiry != boundary);
        }
    }
}
