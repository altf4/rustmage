//! Lifetime and per-turn choose-once histories are cold owned state, keyed by incarnation.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ModalHistoryView {
    pub object: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub activated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borrowed_slot: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_link_cohort: Option<u64>,
    pub modes: Vec<u16>,
    /// Absent for lifetime histories; otherwise the exact actual turn of selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<u32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Key {
    object: ObjectRef,
    definition: Card,
    ability: u16,
    activated: bool,
    origin: Option<u64>,
    borrowed_slot: Option<u64>,
    acquired_link_cohort: Option<u64>,
    per_turn: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<ModalHistoryView>>;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn key(item: &SpellView) -> Option<Key> {
    let (definition, ability, activated, program) = match item.kind {
        StackKind::TriggeredAbility { ability } => {
            let definition = item.trigger_definition();
            (
                definition,
                ability,
                false,
                definition.triggers()[usize::from(ability)].program,
            )
        }
        StackKind::ActivatedAbility { ability } => {
            let definition = item.source?.card;
            (
                definition,
                ability,
                true,
                definition.activation(ability).program,
            )
        }
        _ => return None,
    };
    let per_turn = match program.first() {
        Some(Instruction::Modal {
            selection: ModeSelection::Once,
            ..
        }) => false,
        Some(Instruction::Modal {
            selection: ModeSelection::OncePerTurn,
            ..
        }) => true,
        _ => return None,
    };
    Some(Key {
        object: item.source?.object,
        definition,
        ability,
        activated,
        origin: item.source_ability_origin,
        borrowed_slot: item.borrowed_slot,
        // Activated instances already have a distinct borrowed slot.
        acquired_link_cohort: if activated {
            None
        } else {
            item.acquired_link_cohort
        },
        per_turn,
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ModalHistoryView {
    fn key(&self) -> Key {
        Key {
            object: self.object,
            definition: self.definition,
            ability: self.ability,
            activated: self.activated,
            origin: self.origin,
            borrowed_slot: self.borrowed_slot,
            acquired_link_cohort: self.acquired_link_cohort,
            per_turn: self.turn.is_some(),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<ModalHistoryView>>()
            + rows.len() * std::mem::size_of::<ModalHistoryView>()
            + rows
                .iter()
                .map(|r| r.modes.len() * std::mem::size_of::<u16>())
                .sum::<usize>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn modal_choice_unused(&self, item: &SpellView, index: usize) -> bool {
        let Some(key) = key(item) else { return true };
        !self.state.modal_history.as_ref().is_some_and(|rows| {
            rows.iter().any(|row| {
                row.key() == key
                    && row.turn.is_none_or(|turn| turn == self.state.turn)
                    && row.modes.contains(&(index as u16))
            })
        })
    }
    pub(super) fn record_modal_choice(&mut self, key: Key, mode: u16) {
        let turn = key.per_turn.then_some(self.state.turn);
        let rows = self
            .state
            .modal_history
            .get_or_insert_with(Default::default);
        if let Some(row) = rows.iter_mut().find(|row| row.key() == key) {
            if row.turn != turn {
                row.modes.clear();
                row.turn = turn;
            }
            match row.modes.binary_search(&mode) {
                Ok(_) => unreachable!("validated unused modal choice"),
                Err(index) => {
                    row.modes
                        .try_reserve(1)
                        .capacity("modal choice history allocation exhausted");
                    row.modes.insert(index, mode);
                }
            }
        } else {
            rows.try_reserve(1)
                .capacity("modal history allocation exhausted");
            rows.push(ModalHistoryView {
                object: key.object,
                definition: key.definition,
                ability: key.ability,
                activated: key.activated,
                origin: key.origin,
                borrowed_slot: key.borrowed_slot,
                acquired_link_cohort: key.acquired_link_cohort,
                modes: vec![mode],
                turn,
            });
        }
    }
    pub(super) fn prune_modal_history(&mut self) {
        let Some(rows) = &self.state.modal_history else {
            return;
        };
        let needed = |row: &ModalHistoryView| {
            if row.turn.is_some_and(|turn| turn != self.state.turn) {
                return false;
            }
            let object = &self.state.objects[row.object.card as usize];
            let origin_zone = if row.activated {
                row.definition.activation(row.ability).source_zone()
            } else {
                Zone::Battlefield
            };
            // Phasing preserves the permanent's incarnation and prior choices.
            ((object.zone == origin_zone
                || (origin_zone == Zone::Battlefield && object.zone == Zone::PhasedOut))
                && self.object_ref(row.object.card) == row.object
                && row
                    .origin
                    .is_none_or(|origin| self.retains_ability_origin(row.object, origin))
                && row.acquired_link_cohort.is_none_or(|cohort| {
                    self.state.borrowed_links.as_ref().is_some_and(|links| {
                        links.iter().any(|link| {
                            link.source == row.object
                                && link.chosen_cohort == Some(cohort)
                                && self.object_ref(link.exiled.card) == link.exiled
                                && self.state.objects[link.exiled.card as usize].zone == Zone::Exile
                        })
                    })
                }))
                || self
                    .state
                    .stack
                    .iter()
                    .chain(&self.state.pending_triggers)
                    .chain(&self.state.ordering_triggers)
                    .chain(self.state.announcing.iter().map(|a| &a.item))
                    .chain(self.state.resolving.iter().map(|r| &r.item))
                    .any(|item| key(item) == Some(row.key()))
        };
        if rows.iter().all(&needed) {
            return;
        }
        let retained: Vec<_> = rows.iter().filter(|row| needed(row)).cloned().collect();
        self.state.modal_history = (!retained.is_empty()).then(|| SharedVec::from(retained));
    }
}
