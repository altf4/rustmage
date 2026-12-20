//! Exact hand/discard incarnations and independent ordinary paid exile permissions.
use super::*;
use crate::cards::ExileCastColor;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn exile_hand_draw(&mut self, item: &SpellView) {
        let player = item.controller;
        let cards: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.zone == Zone::Hand && object.owner == player && object.is_card()
            })
            .map(|(index, _)| index as CardId)
            .collect();
        let amount = cards.len() as u128;
        let events = self.move_objects_raw(&cards, Zone::Exile);
        self.state.resolving.as_mut().unwrap().milled = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .map(|event| event.after)
            .collect();
        self.finish_zone_events(&events, &[]);
        self.draw_many(player, amount);
    }

    pub(super) fn grant_exiled_result_any_color_play(
        &mut self,
        player: Player,
        cast_only: bool,
        expiry: ExilePlayExpiry,
    ) {
        let cards = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled);
        for card in cards {
            if let Some(permission) =
                self.grant_exile_play_permission_with_expiry(player, card, None, expiry)
            {
                permission.spend_any_color = true;
                permission.cast_only = cast_only;
            }
        }
    }

    pub(super) fn grant_exiled_result_play(
        &mut self,
        player: Player,
        next_turn: bool,
        free_cast_subtype: Option<&'static str>,
    ) {
        let expiry = if next_turn {
            ExilePlayExpiry::EndOfNextTurn
        } else {
            ExilePlayExpiry::Turn(self.state.turn)
        };
        self.grant_remembered_exile_permission(player, expiry, false, false, free_cast_subtype);
    }

    pub(super) fn grant_remembered_exile_permission(
        &mut self,
        player: Player,
        expiry: ExilePlayExpiry,
        cast_only: bool,
        spend_any_mana: bool,
        free_cast_subtype: Option<&'static str>,
    ) {
        let objects = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled);
        for object in objects {
            let beneficiary = if expiry == ExilePlayExpiry::WhileExiledAfterCastingSpell {
                self.state.objects[object.card as usize].owner
            } else {
                player
            };
            if let Some(permission) =
                self.grant_exile_play_permission_with_expiry(beneficiary, object, None, expiry)
            {
                permission.cast_only = cast_only;
                permission.spend_any_mana = spend_any_mana;
                permission.free_cast_subtype = free_cast_subtype;
            }
        }
    }

    pub(super) fn grant_remembered_exile_cast_color(
        &mut self,
        player: Player,
        condition: ExileCastColor,
    ) {
        let objects = std::mem::take(&mut self.state.resolving.as_mut().unwrap().milled);
        let expiry = ExilePlayExpiry::Turn(self.state.turn);
        for object in objects {
            if let ExileCastColor::ExiledCard(color) = condition
                && (self.object_ref(object.card) != object
                    || ability_world::CharacteristicWorld::colors(self, object.card)
                        & (1 << color.index())
                        == 0)
            {
                continue;
            }
            if let Some(permission) =
                self.grant_exile_play_permission_with_expiry(player, object, None, expiry)
            {
                permission.cast_only = true;
                match condition {
                    ExileCastColor::ExiledCard(_) => {}
                    ExileCastColor::Spell(color) => permission.spell_color = Some(color),
                    ExileCastColor::SpellColorCount(count) => {
                        permission.spell_color_count = Some(count)
                    }
                }
            }
        }
    }

    pub(super) fn discarded_play_object(&self, item: &SpellView) -> Option<ObjectRef> {
        let reference = item.reflexive_subject.as_ref()?.object;
        let object = self.state.objects.get(reference.card as usize)?;
        (self.object_ref(reference.card) == reference
            && object.zone == Zone::Graveyard
            && object.owner == item.controller
            && object.is_card())
        .then_some(reference)
    }

    pub(super) fn complete_optional_discard_exile_play(&mut self) {
        let resolution = self.state.resolving.as_ref().unwrap();
        let Some(Instruction::MayExileDiscardedPlay { next_turn }) =
            resolution.program.get(resolution.pc.saturating_sub(1))
        else {
            return;
        };
        let (item, next_turn) = (resolution.item.clone(), *next_turn);
        let Some(object) = self.discarded_play_object(&item) else {
            return;
        };
        let events = self.move_objects_raw(&[object.card], Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission(item.controller, event.after, next_turn);
            }
        }
        self.finish_zone_events(&events, &[]);
    }
}
