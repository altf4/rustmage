//! Resolution-limited optional abilities and next-turn hand-play prohibitions.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn optional_use_controller(
        opening: Option<&Instruction>,
        controller: Player,
    ) -> Option<Player> {
        (!matches!(opening, Some(Instruction::MayOncePerAbilityEachTurn { .. })))
            .then_some(controller)
    }

    fn optional_use_key(item: &SpellView) -> TriggerUse {
        let StackKind::TriggeredAbility { ability } = item.kind else {
            panic!("optional once-per-turn use requires a triggered ability")
        };
        let controller = Self::optional_use_controller(
            item.triggered_ability().program.first(),
            item.controller,
        );
        let grant = item
            .attachment_trigger
            .as_deref()
            .filter(|grant| grant.granted);
        TriggerUse {
            source: item
                .source
                .or_rollback("triggered ability has source")
                .object,
            ability,
            origin: item.source_ability_origin,
            acquired_link_cohort: item.acquired_link_cohort,
            grantor: grant.map(|grant| grant.grantor),
            static_origin: grant.and_then(|grant| grant.static_origin),
            controller,
            per_ability_optional: controller.is_none(),
        }
    }
    pub(super) fn optional_ability_used(&self, item: &SpellView) -> bool {
        self.state
            .triggered_this_turn
            .contains(&Self::optional_use_key(item))
    }
    pub(super) fn record_optional_ability_use(&mut self, item: &SpellView) {
        let key = Self::optional_use_key(item);
        if !self.state.triggered_this_turn.contains(&key) {
            self.state.triggered_this_turn.push(key);
        }
    }
    pub(super) fn hand_play_prohibited(&self, player: Player) -> bool {
        self.state
            .hand_play_bans
            .as_ref()
            .is_some_and(|bans| !bans.is_empty())
            || cast_origins::has_fragment(self, player, |fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::ControllerHandPlayProhibited
                )
            })
    }
    pub(super) fn resolve_memory_vessel(&mut self, item: &SpellView) {
        // A copy can resolve for a nonactive player. Both effects last until
        // the next actual turn of the player controlling this stack item.
        let controller = item.controller;
        let ids = [Player::P0, Player::P1]
            .into_iter()
            .flat_map(|player| exile::top_library_cards(self, player, 7))
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        for event in &events {
            if event.moved && event.destination == Zone::Exile {
                self.grant_exile_play_permission_with_expiry(
                    event.before.owner,
                    event.after,
                    None,
                    ExilePlayExpiry::StartOfNextTurn(controller),
                );
            }
        }
        self.state
            .hand_play_bans
            .get_or_insert_default()
            .push(controller);
        self.finish_zone_events(&events, &[]);
    }
}
