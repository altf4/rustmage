//! Printed Blitz pays an alternative mana cost and can additionally cost life.
use super::*;
use crate::cards::{BlitzSpec, GraveyardCastKind};
use linked_source_casts::LinkedExilePaidCast;

pub(super) trait BlitzCard {
    fn blitz_spec(self) -> Option<BlitzSpec>;
}

impl BlitzCard for Card {
    fn blitz_spec(self) -> Option<BlitzSpec> {
        crate::cards::authored::rules(self)?.extras.blitz.copied()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_blitz_cast(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if !matches!(
            object.zone,
            Zone::Hand | Zone::Graveyard | Zone::Exile | Zone::Library
        ) || !object.is_card()
        {
            return false;
        }
        let Some(spec) = object.card.blitz_spec() else {
            return false;
        };
        let authorized = match object.zone {
            Zone::Hand => object.owner == actor,
            Zone::Graveyard => {
                object.owner == actor
                    && (spec.from_graveyard
                        || self.has_graveyard_cast(actor, card, GraveyardCastKind::Cast))
            }
            Zone::Exile => {
                self.can_cast_exiled_independently(actor, card)
                    || self.has_color_filtered_exile_permission(actor, card, Some(object.card))
            }
            Zone::Library => self.can_cast_library_top(actor, card),
            _ => false,
        };
        authorized
            && self.blitz_cast_fundable(actor, card, sorcery, spec, None)
            && emit(Action::AnnounceBlitz {
                object: self.object_ref(card),
            })
    }

    pub(super) fn exile_blitz_available(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        approval: LinkedExilePaidCast,
    ) -> bool {
        self.state.objects[card as usize]
            .card
            .blitz_spec()
            .is_some_and(|spec| {
                self.blitz_cast_fundable(actor, card, sorcery, spec, Some(approval))
            })
    }

    fn blitz_cast_fundable(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        spec: BlitzSpec,
        approval: Option<LinkedExilePaidCast>,
    ) -> bool {
        self.permitted_cast_with_alternative(
            actor,
            card,
            CastMethod::Blitz,
            CastFace::Normal,
            sorcery,
            false,
            None,
            None,
            (spec.life > 0).then_some(spec.life),
            false,
            cast_permissions::OriginAlternative {
                linked_exile_paid: approval,
                ..Default::default()
            },
        )
    }

    pub(super) fn start_blitz_with_origin(
        &mut self,
        actor: Player,
        object: ObjectRef,
        origin: PaidCastOrigin,
        flash_surcharge: bool,
    ) {
        let spec = self.state.objects[object.card as usize]
            .card
            .blitz_spec()
            .expect("approved Blitz alternative");
        self.start_paid_cast_alternative(
            actor,
            object.card,
            CastFace::Normal,
            PaidCastAlternative::Blitz(spec),
            flash_surcharge,
            origin,
        );
    }

    pub(super) fn start_blitz_cast(
        &mut self,
        actor: Player,
        card: CardId,
        approval: Option<LinkedExilePaidCast>,
    ) {
        let spec = self.state.objects[card as usize]
            .card
            .blitz_spec()
            .expect("Blitz announcement requires a printed cost");
        let mut item = self.cast_item(actor, card, [0; 6]);
        item.cast.as_mut().expect("Blitz cast").method = CastMethod::Blitz;
        if item.source.expect("Blitz source").card.x_symbols() > 0 {
            item.x = Some(0);
        }
        if let Some(approval) = approval {
            self.select_linked_paid_cast(&mut item, Some(approval));
        }
        self.open_payment_announcement_configured(item, Counters::default(), None, None, |a| {
            if spec.life > 0 {
                a.add_origin_life_cost(spec.life);
            }
            a.limited_cast_permission =
                approval.map(|receipt| Box::new(LimitedCastPermission::LinkedExilePaid(receipt)));
        });
    }
}
