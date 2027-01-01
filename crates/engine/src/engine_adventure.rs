//! One physical card, immutable chosen spell traits and exact Adventure exile rights.
use super::*;

pub(super) fn graveyard_instant_sorcery_adventure_count<'a>(
    owner: Player,
    objects: impl Iterator<Item = &'a Object>,
) -> usize {
    objects
        .filter(|object| {
            object.zone == Zone::Graveyard
                && object.owner == owner
                && object.is_card()
                && (object.card.kind_mask() & (4 | 8) != 0
                    || object.card.adventure_spell().is_some())
        })
        .count()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AdventurePermission {
    pub object: ObjectRef,
    pub card: Card,
    pub player: Player,
}
/// Public chosen spell facts; immutable metadata is borrowed, never stored per object.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct SpellCharacteristicsView {
    pub id: u64,
    pub object: ObjectRef,
    pub physical_card: Card,
    pub face: CastFace,
    pub name: &'static str,
    pub mana_cost: &'static str,
    pub mana_value: u64,
    pub type_line: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_creature_types: Option<&'static [&'static str]>,
    pub colors: u8,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct AdventureState {
    pub permissions: legality_work::Rows<AdventurePermission>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl AdventureState {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.permissions.len() * std::mem::size_of::<AdventurePermission>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn is_adventurer_card(&self, id: CardId, object: &Object) -> bool {
        object.is_card()
            // CR 406.3a: permission to look does not confer characteristics.
            && (object.zone != Zone::Exile
                || !self.exiled_face_down(ObjectRef {
                    card: id,
                    generation: object.generation,
                }))
            && object.card.adventure_spell().is_some()
    }

    pub fn spell_characteristics(&self) -> Vec<SpellCharacteristicsView> {
        self.state
            .stack
            .iter()
            .chain(self.state.announcing.iter().map(|a| &a.item))
            .chain(self.state.resolving.iter().map(|r| &r.item))
            .filter(|s| s.kind == StackKind::Spell)
            .filter_map(|s| {
                let source = s.source?;
                let info = source.card.info();
                let added = self.cast_added_creature_types(source.object);
                Some(SpellCharacteristicsView {
                    id: s.id,
                    object: source.object,
                    physical_card: s.cast.and_then(|c| c.physical_card).unwrap_or(source.card),
                    face: s.cast.map_or(CastFace::Normal, |c| c.face),
                    name: info.name,
                    mana_cost: info.mana_cost,
                    mana_value: s.mana_value(),
                    type_line: info.type_line,
                    additional_creature_types: (!added.is_empty()).then_some(added),
                    colors: characteristic_layers::stack_colors(self, source.id, source.card),
                })
            })
            .collect()
    }
    pub(super) fn can_play_adventure(&self, player: Player, id: CardId) -> bool {
        self.state.adventures.as_ref().is_some_and(|rights| {
            rights.permissions.iter().any(|r| {
                r.player == player
                    && r.object.card == id
                    && r.object == self.object_ref(id)
                    && self.state.objects[id as usize].zone == Zone::Exile
            })
        })
    }
    pub(super) fn forget_adventure(&mut self, object: ObjectRef) {
        if let Some(rights) = self.state.adventures.as_mut() {
            rights.permissions.retain(|r| r.object != object);
            if rights.permissions.is_empty() {
                self.state.adventures = None;
            }
        }
    }
    /// A popped/resolving packet still owns the last stack characteristics.
    pub(super) fn chosen_spell_before(&self, item: &SpellView) -> ObjectView {
        let source = item.source.or_rollback("adventure spell has a source");
        let mut before = self.object_view(source.id);
        if before.zone == Zone::Stack && before.reference == source.object {
            // Use live spell grants at departure. After a packet is popped,
            // an inset spell may already read as the physical card again.
            if before.card != source.card {
                before.keywords = self.characteristic_query().proposed_spell_keywords(
                    item.controller,
                    source.card,
                    source.facts.granted_subtypes,
                );
            }
            before.card = source.card;
            before.name = source.card.name();
            before.source_mana_value = item.mana_value();
            before.kinds = characteristic_layers::add_nonland_permanent_artifact(
                self,
                item.controller,
                self.spell_face_kinds(source.object, source.card),
            );
            before.colors = characteristic_layers::stack_colors(self, source.id, source.card);
            before.power = 0;
            before.toughness = 0;
        }
        before
    }
    pub(super) fn move_adventure_spell(
        &mut self,
        item: &SpellView,
        destination: Zone,
    ) -> ZoneChange {
        let before = self.chosen_spell_before(item);
        let event = self.transition_object(before, destination, false);
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
        event
    }
    pub(super) fn finish_adventure(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if self.state.objects[source.id as usize].zone != Zone::Stack
            || self.object_ref(source.id) != source.object
        {
            return;
        }
        let event = self.move_adventure_spell(item, Zone::Exile);
        // The spell copy is exiled too, but it ceases to exist at the next
        // state-based check. Only the physical card can be played from exile.
        let exiled = &self.state.objects[source.id as usize];
        if event.moved && event.destination == Zone::Exile && exiled.is_card() {
            let card = exiled.card;
            self.state
                .adventures
                .get_or_insert_with(|| Box::new(AdventureState::default()))
                .permissions
                .push(AdventurePermission {
                    object: event.after,
                    card,
                    player: item.controller,
                });
        }
    }
    pub(super) fn finish_omen(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        if self.state.objects[source.id as usize].zone != Zone::Stack
            || self.object_ref(source.id) != source.object
        {
            return;
        }
        let before = self.chosen_spell_before(item);
        let event = self.transition_object_under_control(
            before,
            Zone::Graveyard,
            false,
            Counters::default(),
            None,
            true,
        );
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
    }
    /// Real stack and announcement packets carry the chosen immutable definition.
    pub(super) fn effective_spell_card(&self, id: CardId) -> Card {
        let object = &self.state.objects[id as usize];
        // An allocated spell copy already stores the chosen face. Its source
        // facts can be queried before its packet is inserted into the stack.
        if object.copy_kind == CopyKind::Spell {
            return object.card;
        }
        self.effective_spell_packet(id)
            .and_then(|item| item.source)
            .map_or(object.card, |source| source.card)
    }
    pub(super) fn effective_spell_packet(&self, id: CardId) -> Option<&SpellView> {
        let matches = |item: &&SpellView| {
            item.kind == StackKind::Spell && item.source.is_some_and(|source| source.id == id)
        };
        if let Some(item) = self.state.announcing.iter().map(|a| &a.item).find(matches) {
            return Some(item);
        }
        let stacked = if let Some(slot) = ability_evaluation::stack_spell_slot(self, id) {
            legality_work::stack_spell_batch_rows(1);
            slot.and_then(|index| self.state.stack.get(index))
        } else {
            self.state.stack.iter().find(|item| {
                legality_work::stack_spell_batch_rows(1);
                matches(item)
            })
        };
        stacked.or_else(|| {
            self.state
                .mana_announcement_stack
                .iter()
                .flat_map(|frames| frames.iter().map(|frame| &frame.announcement.item))
                .chain(self.state.resolving.iter().map(|r| &r.item))
                .find(matches)
        })
    }
    pub(super) fn alternate_cast_available(
        &self,
        actor: Player,
        id: CardId,
        sorcery: bool,
        face: CastFace,
    ) -> bool {
        let object = &self.state.objects[id as usize];
        let definition = match face {
            CastFace::Adventure => object.card.adventure_spell(),
            CastFace::Omen => object.card.omen_spell(),
            _ => unreachable!("alternate spell face"),
        };
        let Some(definition) = definition else {
            return false;
        };
        if self.spell_origin_prohibited(actor, id, definition)
            || !self.spell_creature_type_limit_allows(actor, definition, || {
                subtypes::initial_subtypes(self, id)
            })
        {
            return false;
        }
        let rule_origin = match object.zone {
            Zone::Library => Some(self.can_cast_library_face(actor, id, definition)),
            Zone::Graveyard => Some(self.has_graveyard_cast_face(actor, id, face)),
            _ => None,
        };
        if let Some(allowed) = rule_origin {
            return allowed
                && self.permitted_cast_available(
                    actor,
                    id,
                    CastMethod::Normal,
                    face,
                    sorcery,
                    false,
                );
        }
        // Adventure's own permission is normal-only. Another generic permission
        // remains independently usable; never deny by an "on adventure" flag.
        let generic_exile =
            object.zone == Zone::Exile && self.can_cast_exiled_face(actor, id, face, definition);
        if object.zone != Zone::Hand && !generic_exile {
            return false;
        }
        if self.cast_requires_target_payment(actor, definition)
            || definition.has_target_cost_modifier()
            || definition.explicit_additional_mana().is_some()
            || definition.has_kicker()
            || !sorcery && definition.as_though_flash_maximum_x().is_some()
        {
            return self.permitted_cast_available(
                actor,
                id,
                CastMethod::Normal,
                face,
                sorcery,
                false,
            );
        }
        if !sorcery
            && !definition.is_instant()
            && !definition.info().keywords.contains(Keywords::FLASH)
            && !self.cast_timing_granted(actor, self.object_ref(id), definition)
        {
            return false;
        }
        let plan = match definition.effect() {
            Effect::Spell(p, _) | Effect::Aura(p) => p,
            _ => return false,
        };
        if !self.cast_definition_targets_available(plan, actor, self.object_ref(id), definition) {
            return false;
        }
        if definition.x_symbols() > 0 {
            return !self
                .scalar_x_intervals_for_definition(actor, id, definition)
                .is_empty();
        }
        definition.cost_options().any(|cost| {
            self.spell_total_for_definition(actor, id, cost, definition)
                .is_some_and(|total| {
                    self.spell_can_fund_total_for_definition(actor, id, total, None, definition)
                })
        })
    }
}
