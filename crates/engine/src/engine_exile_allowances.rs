//! One successful cast from an exact cohort exiled by a single resolution.
use super::*;
use crate::cards::CastFilter;
use linked_source_casts::LinkedExilePaidCast;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ExileAllowanceKind {
    InstantOrSorcery,
    ArtifactWithAffinity,
}

impl ExileAllowanceKind {
    fn ordinary(&self) -> bool {
        *self == Self::InstantOrSorcery
    }

    fn filter(self) -> CastFilter {
        match self {
            Self::InstantOrSorcery => CastFilter::InstantSorcery,
            Self::ArtifactWithAffinity => CastFilter::Artifact,
        }
    }
}

/// A source-independent right to commit one eligible spell from this exile batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaidExileAllowance {
    pub id: u64,
    pub resolution: u64,
    pub source: ObjectRef,
    pub player: Player,
    /// The original public exile incarnations, including any that have since left exile.
    pub objects: Vec<ObjectRef>,
    pub expiry: ExilePlayExpiry,
    #[serde(skip_serializing_if = "ExileAllowanceKind::ordinary")]
    pub kind: ExileAllowanceKind,
}

impl Game {
    pub(super) fn grant_remembered_exile_spell_allowance(
        &mut self,
        item: &SpellView,
        kind: ExileAllowanceKind,
    ) {
        let Some(source) = item.source else {
            return;
        };
        let mut objects = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled);
        objects.retain(|&object| self.is_exact_face_up_exile_card(object));
        if objects.is_empty() {
            return;
        }
        let id = self.next_stack_id();
        let expiry = match kind {
            ExileAllowanceKind::InstantOrSorcery => ExilePlayExpiry::EndOfNextTurn,
            ExileAllowanceKind::ArtifactWithAffinity => ExilePlayExpiry::Turn(self.state.turn),
        };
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
                kind,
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
        if spell.is_land() || matches!(spell.effect(), Effect::Unsupported) {
            return None;
        }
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
                    && grant.kind.filter().matches(spell)
            })?;
        Some(LinkedExilePaidCast {
            source: grant.source,
            entry_counter: None,
            grants_flash: false,
            spend_any_mana: false,
            artifact_affinity: grant.kind == ExileAllowanceKind::ArtifactWithAffinity,
            allowance: Some(grant.id),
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
                if self.visit_exile_zero_face(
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
        grants.remove(index);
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
}
