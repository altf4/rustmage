//! Card copies created outside the stack, then cast through ordinary declarations.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// CR707.12: the copy is neither a token nor an already-copied spell.
    /// Normal announcements of this public object count as casting spells.
    pub(super) fn allocate_card_copy(&mut self, definition: Card, controller: Player) -> ObjectRef {
        self.allocate_card_copy_in_zone(definition, controller, Zone::Exile)
    }
    pub(super) fn allocate_card_copy_in_zone(
        &mut self,
        definition: Card,
        controller: Player,
        zone: Zone,
    ) -> ObjectRef {
        assert!(!definition.is_token() && !definition.is_emblem());
        assert!(matches!(
            zone,
            Zone::Hand | Zone::Graveyard | Zone::Exile | Zone::Command
        ));
        let (id, generation) = self.replay_frozen_mana_copy_slot().unwrap_or_else(|| {
            self.state.free_tokens.pop().map_or_else(
                || {
                    (
                        CardId::try_from(self.state.objects.len())
                            .capacity("object slots exhausted"),
                        0,
                    )
                },
                |id| (id, self.state.objects[id as usize].generation),
            )
        });
        self.record_cast_mana_allocation(id, generation);
        let object = Object {
            card: definition,
            copy_kind: CopyKind::Card,
            owner: controller,
            controller,
            zone,
            generation,
            phased_out_under: None,
            phased_out_indirectly: false,
            tapped: false,
            summoning_sick: false,
            flashback: false,
            entered_from_cast_spell: false,
            entered_kicked: false,
            cast_marker: None,
            damage: 0,
            damaged_this_turn: false,
            damage_dealt_this_turn: DamageDealtThisTurn::None,
            targeted_this_turn_by: 0,
            exerted_this_turn: false,
            incarnation_history: IncarnationHistory::EMPTY,
            deathtouch_since_sba: false,
            growth: Stats::default(),
            gained_keywords: Keywords::NONE,
            text_changes: Default::default(),
            counters: InitialCounters::default(),
            used_abilities: 0,
            loyalty_usage: LoyaltyUsage::UNUSED,
            class_level: 1,
            attached_to: None,
            attached_to_player: None,
        };
        if id as usize == self.state.objects.len() {
            self.state
                .objects
                .try_reserve(1)
                .capacity("card copy allocation exhausted");
            self.state.objects.push(object);
        } else {
            self.state.objects[id as usize] = object;
        }
        if zone == Zone::Graveyard {
            self.register_entry_observer(id);
        }
        self.object_ref(id)
    }
    /// Ceasing is not a zone change. A successfully cast copy remains on the stack.
    pub(super) fn cease_card_copy(&mut self, reference: ObjectRef) {
        let Some(object) = self.state.objects.get(reference.card as usize) else {
            return;
        };
        if object.generation != reference.generation
            || !matches!(object.copy_kind, CopyKind::Card | CopyKind::Spell)
            || matches!(object.zone, Zone::Stack | Zone::Outside)
        {
            return;
        }
        if object.zone == Zone::Library {
            self.state.players[object.owner.index()]
                .library
                .retain(|&id| id != reference.card);
        }
        if self.state.objects[reference.card as usize].zone == Zone::Graveyard {
            self.unregister_graveyard_sources(reference.card);
        }
        self.state
            .exile_permissions
            .retain(|p| p.object != reference);
        self.state
            .exile_links
            .retain(|link| link.exiled != reference);
        self.state.known_hand.retain(|r| *r != reference);
        self.clear_copy_recipe(reference);
        self.set_counters(reference.card, Counters::default());
        let object = &mut self.state.objects[reference.card as usize];
        object.zone = Zone::Outside;
        object.generation = object
            .generation
            .checked_add(1)
            .capacity("object generation exhausted");
        self.state.free_tokens.push(reference.card);
    }
}
