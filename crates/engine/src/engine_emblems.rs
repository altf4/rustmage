//! Command-zone emblem objects share immutable definitions and the owned arena.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryEmblemLink {
    pub source: ObjectRef,
    pub emblem: ObjectRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability_origin: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl entries::EntryMove {
    pub(super) fn emblem_on_entry(
        &self,
        preview: impl FnOnce(&Self) -> Option<ObjectView>,
    ) -> Option<Card> {
        if self.skipped || self.destination != Zone::Battlefield || self.face_down.is_some() {
            return None;
        }
        let factory = self
            .intrinsic_entry_card()?
            .linked_exile_emblem_as_enters()?;
        preview(&self.replacement_preview())
            .is_none_or(|view| view.printed_abilities_available())
            .then_some(factory)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    #[cfg(feature = "test-support")]
    pub(super) fn create_emblem(&mut self, controller: Player, factory: Card) {
        self.create_emblem_object(controller, factory, TextChanges::default());
    }

    pub(super) fn create_emblem_object(
        &mut self,
        controller: Player,
        factory: Card,
        words: TextChanges,
    ) -> ObjectRef {
        assert!(factory.is_emblem());
        let id = self.create_command_object(controller, factory);
        // The creating ability defines the emblem's text (CR 114.3). The
        // resulting object retains these words independently of its source.
        self.state.objects[id as usize].text_changes = words;
        // Emblems provide abilities without entering the battlefield.
        self.register_battlefield_providers(id);
        let emblem = self.object_ref(id);
        if factory.static_fragments().any(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::EmblemCastOwnGraveyardInstantSorcery
            )
        }) {
            self.grant_emblem_graveyard_casts(controller, emblem);
        }
        emblem
    }

    pub(super) fn create_linked_entry_emblem(&mut self, source: ObjectRef, factory: Card) {
        let ability_origin = self.copy_ability_origin(source);
        let controller = self.state.objects[source.card as usize].controller;
        let emblem = self.create_emblem_object(controller, factory, self.text_at(source));
        self.state
            .linked_choices
            .get_or_insert_default()
            .entry_emblems
            .push(EntryEmblemLink {
                source,
                emblem,
                ability_origin,
            });
    }

    pub(super) fn linked_exile_emblem_controller(&self, emblem: ObjectRef) -> Option<Player> {
        let object = &self.state.objects[emblem.card as usize];
        (object.generation == emblem.generation
            && object.zone == Zone::Command
            && object.card.is_emblem()
            && object.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::EmblemPlaySourceExilesAnyColor
                )
            }))
        .then_some(object.controller)
    }

    pub(super) fn grant_remembered_exiles_to_entry_emblem(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        if item.linked_activation_cohort().is_some() {
            return;
        }
        let Some(link) = self.state.linked_choices.as_ref().and_then(|choices| {
            choices
                .entry_emblems
                .iter()
                .find(|link| {
                    link.source == source.object
                        && link.ability_origin == item.source_ability_origin
                })
                .copied()
        }) else {
            return;
        };
        let Some(player) = self.linked_exile_emblem_controller(link.emblem) else {
            return;
        };
        for object in self.state.active_resolution().milled.clone() {
            if self.state.objects[object.card as usize].is_card()
                && !self.exiled_face_down(object)
                && let Some(permission) = self.grant_exile_play_permission_with_expiry(
                    player,
                    object,
                    Some(link.emblem),
                    ExilePlayExpiry::WhileSourceEmblem,
                )
            {
                permission.spend_any_color = true;
            }
        }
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
        });
        id
    }
}
