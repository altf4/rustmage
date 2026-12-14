//! A finite number of committed plays from an exact cohort exiled by a single resolution.
use super::*;
use crate::cards::CastFilter;
use linked_source_casts::{LinkedExilePaidCast, LinkedExilePaidUse};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AllowedUse {
    InstantSorcery,
    Play,
    CastThenExile,
    FreeCreature,
}

/// A source-independent right to commit eligible spells or lands from this exile batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaidExileAllowance {
    pub id: u64,
    pub resolution: u64,
    pub source: ObjectRef,
    pub player: Player,
    /// The original public exile incarnations, including any that have since left exile.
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
        let mut objects = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled);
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
            .push(PaidExileAllowance {
                id,
                resolution: item.id,
                source: source.object,
                player: item.controller,
                objects,
                expiry,
                remaining,
                life_instead_of_mana,
                free_creature: allowed_use == AllowedUse::FreeCreature,
                allow_all_card_types: allowed_use == AllowedUse::Play,
                cast_then_exile: allowed_use == AllowedUse::CastThenExile,
            });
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
        if !self.is_exact_face_up_exile_card(object) {
            return None;
        }
        let spell = face.definition(self.state.objects[object.card as usize].card)?;
        let grant = self
            .state
            .linked_choices
            .as_ref()?
            .paid_exile_allowances
            .iter()
            .find(|grant| {
                grant.player == player
                    && grant.id == allowance
                    && grant.expiry.active(self.state.turn)
                    && grant.objects.contains(&object)
            })?;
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
            spend_any_mana: false,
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
        let object = self.object_ref(card);
        let physical = self.state.objects[card as usize].card;
        for grant in &data.paid_exile_allowances {
            if grant.player != player || !grant.objects.contains(&object) {
                continue;
            }
            let allowance = grant.id;
            for face in CastFace::choices(physical) {
                let Some(receipt) =
                    self.exile_allowance_permission(player, object, face, allowance)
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
        if !sorcery
            || !self.state.objects[card as usize].card.is_land()
            || self.state.land_played
                && self
                    .continuous_land_plays(player)
                    .checked_add(self.state.players[player.index()].extra_land_plays_granted)
                    .capacity("land allowance exhausted")
                    <= self.state.continuous_land_plays_used
        {
            return false;
        }
        let object = self.object_ref(card);
        self.is_exact_face_up_exile_card(object)
            && data
                .paid_exile_allowances
                .iter()
                .filter(|grant| {
                    grant.allow_all_card_types
                        && grant.player == player
                        && grant.expiry.active(self.state.turn)
                        && grant.objects.contains(&object)
                })
                .any(|grant| {
                    emit(Action::PlayExileAllowanceLand {
                        object,
                        allowance: grant.id,
                    })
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
            .expect("approved exact exile allowance");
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
            .expect("approved exact exile Blitz allowance");
        self.start_blitz_cast(player, object.card, Some(receipt));
    }

    pub(super) fn use_exile_allowance(&mut self, allowance: u64, player: Player) {
        let grants = &mut self
            .state
            .linked_choices
            .as_mut()
            .unwrap()
            .paid_exile_allowances;
        let index = grants
            .iter()
            .position(|grant| grant.id == allowance && grant.player == player)
            .expect("unspent approved exile allowance");
        let grant = &mut grants[index];
        grant.remaining -= 1;
        if grant.remaining == 0 {
            grants.remove(index);
        }
    }

    pub(super) fn end_controlled_exile_allowances(&mut self, sources: &[ObjectRef]) {
        if let Some(data) = &mut self.state.linked_choices {
            data.paid_exile_allowances.retain(|grant| {
                grant.expiry != ExilePlayExpiry::WhileSourceControlled
                    || !sources.contains(&grant.source)
            });
        }
    }

    pub(super) fn begin_exile_allowance_turn(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            for grant in &mut data.paid_exile_allowances {
                if grant.player == self.state.active {
                    grant.expiry.reach_next_turn(self.state.turn);
                }
            }
        }
    }

    pub(super) fn expire_exile_allowances(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            data.paid_exile_allowances
                .retain(|grant| !grant.expiry.ends_in_cleanup(self.state.turn));
        }
    }

    pub(super) fn expire_exile_allowances_at_end_step(&mut self) {
        if let Some(data) = &mut self.state.linked_choices {
            let boundary = ExilePlayExpiry::StartOfNextEndStep(self.state.active);
            data.paid_exile_allowances
                .retain(|grant| grant.expiry != boundary);
        }
    }
}
