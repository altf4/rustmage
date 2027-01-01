//! Public entry facts captured after all members of a simultaneous batch exist.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum EntryCreatureTypes {
    #[default]
    None,
    Printed(Card),
    Effective(std::sync::Arc<subtypes::CreatureTypeSet>),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryCreatureTypes {
    pub(super) fn capture(
        card: Card,
        effective: GrantedSubtypes,
    ) -> (Self, subtypes::CreatureTypeSet) {
        let types = effective.creature_type_set(card);
        let record = if types.is_empty() {
            Self::None
        } else if effective == GrantedSubtypes::default()
            || types == GrantedSubtypes::default().creature_type_set(card)
        {
            Self::Printed(card)
        } else {
            Self::Effective(types.into())
        };
        (record, types)
    }

    pub(super) fn contains(&self, subtype: &str) -> bool {
        match *self {
            Self::None => false,
            Self::Printed(card) => GrantedSubtypes::default().has(card, subtype),
            Self::Effective(ref types) => types.contains(subtype),
        }
    }

    pub(super) fn owned_bytes(&self) -> usize {
        match self {
            Self::Effective(types) => std::mem::size_of_val(&**types),
            _ => 0,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CreatureEntryHistoryView {
    pub object: ObjectRef,
    pub controller: Player,
}

/// The question "did another creature enter?" only needs to distinguish
/// zero, one exact incarnation, and at least two separate incarnations.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum PreviousCreatureEntries {
    #[default]
    None,
    Only(ObjectRef),
    Multiple,
}

impl PreviousCreatureEntries {
    pub(super) fn summarize(entries: &[CreatureEntryHistoryView]) -> [Self; 2] {
        let mut summary = [Self::None; 2];
        legality_work::charge(entries.len());
        for &entry in entries {
            let row = &mut summary[entry.controller.index()];
            *row = match *row {
                Self::None => Self::Only(entry.object),
                Self::Only(object) if object == entry.object => *row,
                _ => Self::Multiple,
            };
        }
        summary
    }

    pub(super) fn includes_another(self, source: ObjectRef) -> bool {
        match self {
            Self::None => false,
            Self::Only(object) => object != source,
            Self::Multiple => true,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn previous_creature_entries(&self) -> [PreviousCreatureEntries; 2] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or_else(Default::default, |events| events.previous_creature_entries)
    }

    pub(super) fn another_permanent_of_subtype_entered(
        &self,
        player: Player,
        source: ObjectRef,
        subtype: &str,
    ) -> bool {
        self.subtype_entered_under_control(player, &[subtype])
            && self
                .state
                .entered_this_turn
                .as_ref()
                .is_some_and(|entries| {
                    entries.iter().any(|entry| {
                        entry.controller == player
                            && entry.object != source
                            && entry.creature_types.contains(subtype)
                    })
                })
    }

    pub(super) fn record_creature_entry_history(&mut self, events: &[ZoneChange]) {
        for event in events {
            let object = event.after;
            if !event.moved
                || event.destination != Zone::Battlefield
                || !self.on_battlefield(object.card)
                || self.object_ref(object.card) != object
                || !self.is_creature(object.card)
            {
                continue;
            }
            let controller = self.state.objects[object.card as usize].controller;
            counter_placement_history::mark_creature_entry(
                &mut self.state.counter_placement_history,
                object,
            );
            self.state
                .creature_entry_history
                .get_or_insert_default()
                .push(CreatureEntryHistoryView { object, controller });
        }
    }
    pub(super) fn other_zombie_entries_this_turn(&self, item: &SpellView) -> u128 {
        self.state
            .entered_this_turn
            .iter()
            .flat_map(|entries| entries.iter())
            .filter(|entry| {
                entry.zombie
                    && entry.controller == item.controller
                    && Some(entry.object) != item.entering_object
            })
            .count() as u128
    }

    pub(super) fn creature_entries_this_turn(
        &self,
        player: Player,
        source: ObjectRef,
        other: bool,
    ) -> i128 {
        self.state
            .creature_entry_history
            .as_ref()
            .map_or(0, |entries| {
                entries
                    .iter()
                    .filter(|entry| {
                        entry.controller == player && (!other || entry.object != source)
                    })
                    .count() as i128
            })
    }
}
