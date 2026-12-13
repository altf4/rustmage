//! Command-zone emblem objects share immutable definitions and the owned arena.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn create_emblem(&mut self, controller: Player, factory: Card) {
        assert!(factory.is_emblem());
        let id = self.create_command_object(controller, factory);
        // Emblems provide abilities without entering the battlefield.
        self.register_battlefield_providers(id);
    }

    pub(super) fn create_command_object(&mut self, controller: Player, factory: Card) -> CardId {
        let id = CardId::try_from(self.state.objects.len()).capacity("object slots exhausted");
        self.state.objects.push(Object {
            copy_kind: CopyKind::None,
            card: factory,
            owner: controller,
            controller,
            zone: Zone::Command,
            generation: 0,
            phased_out_under: None,
            phased_out_indirectly: false,
            tapped: false,
            summoning_sick: false,
            flashback: false,
            entered_from_cast_spell: false,
            cast_for_warp: false,
            cast_for_blitz: false,
            cast_for_impending: false,
            damage: 0,
            damaged_this_turn: false,
            dealt_damage_this_turn: false,
            targeted_this_turn_by: 0,
            dealt_damage_this_incarnation: false,
            dealt_combat_damage_this_incarnation: false,
            deathtouch_since_sba: false,
            growth: Stats::default(),
            gained_keywords: Keywords::NONE,
            counters: InitialCounters::default(),
            used_abilities: 0,
            loyalty_usage: LoyaltyUsage::UNUSED,
            class_level: 1,
            attached_to: None,
            attached_to_player: None,
        });
        id
    }
}
