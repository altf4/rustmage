//! Mana value life alternatives for an exact exile permission or the live library top.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Capture the selected route and spell face before setting X and life cost.
    /// Another permission's "cast this way" modifiers belong only to that route.
    pub(super) fn configure_mana_value_life_cast(
        item: &mut SpellView,
        method: CastMethod,
        flash_surcharge: bool,
    ) {
        debug_assert!(method.pays_life_for_mana_value());
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = method;
        cast.flash_surcharge = flash_surcharge;
        cast.spend_any_mana = false;
        cast.exile_on_graveyard = false;
        cast.stash_origin = false;
        if item
            .source
            .or_rollback("cast spell has source")
            .card
            .x_symbols()
            > 0
        {
            item.x = Some(0);
        }
    }
    pub(super) fn has_exile_life_permission(&self, player: Player, card: CardId) -> bool {
        self.state.objects[card as usize].zone == Zone::Exile
            && (ability_evaluation::exile_permissions_for(self, card)
                .iter()
                .any(|row| {
                    row.life_instead_of_mana
                        && row.player == player
                        && row.object == self.object_ref(card)
                        && row.expiry.active(self.state.turn)
                })
                || self.has_linked_life_play_permission(player, card))
    }
    pub(super) fn visit_exile_life_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        self.has_exile_life_permission(player, card)
            && self.visit_mana_value_life_casts(player, card, CastMethod::ExileLife, sorcery, emit)
    }
    pub(super) fn visit_mana_value_life_casts(
        &self,
        player: Player,
        card: CardId,
        method: CastMethod,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if object.is_token() {
            return false;
        }
        for face in CastFace::choices(object.card) {
            let definition = face.definition(object.card);
            if !definition.is_some_and(|d| !d.is_land()) {
                continue;
            }
            for flash_surcharge in [false, true] {
                if self.permitted_cast_available(
                    player,
                    card,
                    method,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(match method {
                    CastMethod::ExileLife => Action::AnnounceExileLife {
                        card,
                        face,
                        flash_surcharge,
                    },
                    CastMethod::LibraryLife => Action::AnnounceLibraryLife {
                        card,
                        face,
                        flash_surcharge,
                    },
                    _ => unreachable!("mana value life route"),
                }) {
                    return true;
                }
            }
        }
        false
    }
}
