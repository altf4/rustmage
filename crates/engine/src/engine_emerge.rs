//! Emerge fixes an exact creature and its generic reduction before paying mana.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;
use std::{cell::RefCell, rc::Rc};

const MAX_MENU_PROJECTIONS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Donor {
    pub(super) object: ObjectRef,
    pub(super) mana_value: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Declaration {
    object: ObjectRef,
    face: CastFace,
    origin: PaidCastOrigin,
    sacrifice: ObjectRef,
    flash_surcharge: bool,
}

#[derive(Default)]
struct ActionVisit {
    request: Option<Option<Declaration>>,
    donors: [Option<Rc<Vec<Donor>>>; 2],
    projections: usize,
}

thread_local! {
    static VISIT: RefCell<Option<ActionVisit>> = const { RefCell::new(None) };
}

pub(super) struct ActionScope(Option<ActionVisit>);

impl ActionScope {
    pub(super) fn enter(proposed: Option<&Action>) -> Self {
        let request = proposed.map(|action| match *action {
            Action::AnnounceEmerge {
                object,
                face,
                origin,
                sacrifice,
                flash_surcharge,
            } => Some(Declaration {
                object,
                face,
                origin,
                sacrifice,
                flash_surcharge,
            }),
            _ => None,
        });
        Self(VISIT.with(|visit| {
            visit.replace(Some(ActionVisit {
                request,
                ..ActionVisit::default()
            }))
        }))
    }
}

impl Drop for ActionScope {
    fn drop(&mut self) {
        VISIT.with(|visit| visit.replace(std::mem::take(&mut self.0)));
    }
}

pub(super) fn printed_cost(card: Card) -> Option<ManaCost> {
    card.static_fragments()
        .find_map(|fragment| match *fragment {
            StaticAbilityFragment::Emerge(mana) => Some(mana),
            _ => None,
        })
}

impl Game {
    fn emerge_donors(&self, actor: Player) -> Rc<Vec<Donor>> {
        if let Some(donors) = VISIT.with(|visit| {
            visit
                .borrow()
                .as_ref()
                .and_then(|state| state.donors[actor.index()].clone())
        }) {
            return donors;
        }
        let query = self.characteristic_query();
        let donors: Rc<Vec<Donor>> = Rc::new(
            legality_work::rows(&self.state.objects)
                .iter()
                .enumerate()
                .filter_map(|(id, permanent)| {
                    let id = id as CardId;
                    (permanent.zone == Zone::Battlefield
                        && permanent.controller == actor
                        && query.kinds(id) & crate::cards::CREATURE_KIND != 0)
                        .then(|| Donor {
                            object: self.object_ref(id),
                            mana_value: query.mana_value(id),
                        })
                })
                .collect(),
        );
        VISIT.with(|visit| {
            if let Some(visit) = visit.borrow_mut().as_mut() {
                visit.donors[actor.index()] = Some(Rc::clone(&donors));
            }
        });
        donors
    }

    fn emerge_donor(&self, actor: Player, object: ObjectRef) -> Option<Donor> {
        let permanent = self.state.objects.get(object.card as usize)?;
        (permanent.zone == Zone::Battlefield
            && permanent.controller == actor
            && self.object_ref(object.card) == object
            && self.is_creature(object.card))
        .then(|| Donor {
            object,
            mana_value: self.object_mana_value(object.card),
        })
    }

    pub(super) fn selected_emerge_alternative(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        sacrifice: ObjectRef,
    ) -> Option<PaidCastAlternative> {
        let mana = printed_cost(face.definition(self.state.objects.get(card as usize)?.card)?)?;
        let donor = self.emerge_donor(actor, sacrifice)?;
        Some(PaidCastAlternative::Emerge { mana, donor })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "The fixed cast permission and material are independent"
    )]
    pub(super) fn visit_emerge_alternatives(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        origin: PaidCastOrigin,
        definition: Card,
        terms: web_slinging::PaidCastTerms,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let Some(mana) = printed_cost(definition) else {
            return false;
        };
        let source = self.object_ref(card);
        let method = PaidCastAlternative::Printed(mana).method(origin);
        let available = |donor: Donor, flash_surcharge| {
            self.permitted_cast_with_alternative(
                actor,
                card,
                method,
                face,
                sorcery,
                flash_surcharge,
                terms.counters,
                terms.additional,
                terms.life,
                false,
                cast_permissions::OriginAlternative {
                    mana_base: Some(mana),
                    printed_mana_alternative: true,
                    emerge: Some(donor),
                    ..terms.alternative
                },
            )
        };
        let mut offer = |donor: Donor, flash_surcharge| {
            available(donor, flash_surcharge)
                && emit(Action::AnnounceEmerge {
                    object: source,
                    sacrifice: donor.object,
                    face,
                    flash_surcharge,
                    origin,
                })
        };
        if let Some(request) =
            VISIT.with(|visit| visit.borrow().as_ref().and_then(|state| state.request))
        {
            return request.is_some_and(|request| {
                request.object == source
                    && request.face == face
                    && request.origin == origin
                    && (!request.flash_surcharge
                        || definition.flash_surcharge().is_some()
                            && origin != PaidCastOrigin::PaidResolution)
                    && self
                        .emerge_donor(actor, request.sacrifice)
                        .is_some_and(|donor| offer(donor, request.flash_surcharge))
            });
        }
        for &donor in legality_work::rows(&self.emerge_donors(actor)) {
            for flash in [false, true] {
                if flash
                    && (definition.flash_surcharge().is_none()
                        || origin == PaidCastOrigin::PaidResolution)
                {
                    continue;
                }
                VISIT.with(|visit| {
                    if let Some(visit) = visit.borrow_mut().as_mut() {
                        if visit.projections == MAX_MENU_PROJECTIONS {
                            legality_work::remaining_actions_manual();
                        }
                        visit.projections += 1;
                    }
                });
                if offer(donor, flash) {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn mark_emerge_announcement(&mut self, item: &SpellView) {
        if item.kind == StackKind::Spell
            && let Some(source) = item.source
            && let Some(rollback) = self.state.cast_rollback.as_mut()
            && rollback.spell == source.id
            && printed_cost(source.card).is_some()
        {
            rollback.emerge_spell = Some(source.object);
        }
    }

    pub(super) fn clear_emerge_announcement(&mut self, item: &SpellView) {
        if item.kind == StackKind::Spell
            && let Some(rollback) = self.state.cast_rollback.as_mut()
            && item
                .source
                .is_some_and(|source| Some(source.object) == rollback.emerge_spell)
        {
            rollback.emerge_spell = None;
        }
    }

    pub(super) fn observe_emerge_sacrifices(&mut self, events: &[ZoneChange]) {
        let Some(cast) = self
            .state
            .cast_rollback
            .as_ref()
            .filter(|cast| cast.emerge_spell.is_some() && cast.replay.is_none())
        else {
            return;
        };
        let payer = cast.player;
        for event in events {
            if event.sacrificed_by != Some(payer) || event.before.controller != payer {
                continue;
            }
            for (index, trigger) in event.before.trigger_templates() {
                if trigger.condition.event() == TriggerCondition::SelfSacrificedDuringEmergeCast {
                    self.queue_trigger(&event.before, index);
                }
            }
        }
    }
}
