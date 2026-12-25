//! Jump-start is a graveyard permission with an additional discard cost.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn jump_start_color_counts(&self, actor: Player) -> u8 {
        let mut counts = 0;
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.zone != Zone::Battlefield || source.controller != actor {
                continue;
            }
            for fragment in source
                .card
                .static_ability_groups()
                .iter()
                .flat_map(|group| group.fragments)
            {
                if let StaticAbilityFragment::GrantGraveyardJumpStartForColorCount(count) =
                    *fragment
                    && count <= 5
                    && counts & (1 << count) == 0
                    && self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment))
                {
                    counts |= 1 << count;
                }
            }
        }
        counts
    }

    fn jump_start_definition(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        counts: u8,
    ) -> Option<Card> {
        let object = &self.state.objects[card as usize];
        if object.zone != Zone::Graveyard || object.owner != actor || !object.is_card() {
            return None;
        }
        // CR 601.3e considers the proposed spell's characteristics and the
        // continuous ability that grants permission to those characteristics.
        face.definition(object.card).filter(|definition| {
            definition.kind_mask() & (4 | 8) != 0
                && counts & (1 << definition.colors().count_ones()) != 0
                && !matches!(definition.effect(), Effect::Unsupported)
        })
    }

    pub(super) fn jump_start_face_available(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
    ) -> bool {
        self.jump_start_definition(actor, card, face, self.jump_start_color_counts(actor))
            .is_some()
    }

    pub(super) fn visit_jump_start_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        counts: u8,
        cast_alternatives: &[PaidCastAlternative],
        mut emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        if counts == 0 {
            return false;
        }
        let object = self.object_ref(card);
        for face in CastFace::choices(self.state.objects[card as usize].card) {
            let Some(definition) = self.jump_start_definition(actor, card, face, counts) else {
                continue;
            };
            if self.visit_paid_cast_alternative_face(
                actor,
                card,
                face,
                sorcery,
                PaidCastOrigin::JumpStart,
                cast_alternatives,
                &mut emit,
            ) {
                return true;
            }
            let normal = !definition.info().mana_cost.is_empty();
            let free = self.filtered_free_cast_available(actor, definition);
            for (method, available) in [(CastMethod::Normal, normal), (CastMethod::Free, free)] {
                if !available {
                    continue;
                }
                for flash_surcharge in [false, true] {
                    if self.permitted_cast_with_alternative(
                        actor,
                        card,
                        method,
                        face,
                        sorcery,
                        flash_surcharge,
                        None,
                        None,
                        None,
                        false,
                        cast_permissions::OriginAlternative {
                            origin_discard: true,
                            ..Default::default()
                        },
                    ) && emit(Action::AnnounceJumpStart {
                        object,
                        face,
                        method,
                        flash_surcharge,
                    }) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn start_jump_start(
        &mut self,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
    ) {
        let mut item = self.cast_item(actor, object.card, [0; 6]);
        self.set_cast_face(&mut item, face);
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = method;
        cast.flash_surcharge = flash_surcharge;
        if method == CastMethod::Free {
            Self::set_fixed_alternative_x(&mut item);
        }
        self.state.objects[object.card as usize].flashback = true;
        self.open_payment_announcement_configured(item, Counters::default(), None, None, |a| {
            a.add_origin_discard_cost();
        });
    }
}
