//! Non-targeted owned entry selections; link only successful exile incarnations.
use super::*;
use crate::cards::SearchFilter;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Preparation {
    pub done: bool,
    pub selection_closed: bool,
    pub selected: legality_work::Rows<ObjectRef>,
    pub exiled: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Preparation {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + (self.selected.len() + self.exiled.len()) * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryExileChoiceView {
    pub entrant: ObjectRef,
    pub maximum: u32,
    pub selected: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
}
struct Selection {
    filter: SearchFilter,
    maximum: u32,
    optional: bool,
}

fn selection(movement: &entries::EntryMove) -> Option<Selection> {
    let card = movement.intrinsic_entry_card()?;
    let extras = crate::cards::authored::rules(card)?.extras;
    if let Some(filter) = extras.entry_link_graveyard_exile {
        return Some(Selection {
            filter,
            maximum: 1,
            optional: false,
        });
    }
    let counters = extras.entry_exile_counters?;
    Some(Selection {
        filter: counters.filter,
        maximum: movement.x,
        optional: true,
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn needs_exile(m: &entries::EntryMove) -> bool {
    m.destination == Zone::Battlefield
        && m.before.zone != Zone::Battlefield
        && !m.skipped
        && m.face_down.is_none()
        && selection(m).is_some()
        && m.exile_preparation.as_ref().is_none_or(|p| !p.done)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn filter_matches<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    filter: SearchFilter,
    id: CardId,
) -> bool {
    linear::evaluate(
        filter,
        |filter| match filter {
            SearchFilter::AnyOf(filters) => linear::Term::Any(filters),
            SearchFilter::AllOf(filters) => linear::Term::All(filters),
            _ => linear::Term::Leaf,
        },
        |filter| match filter {
            SearchFilter::Historic => world.historic(id),
            SearchFilter::NonSubtype(subtype) => {
                !world.subtypes(id).has(world.definition(id), subtype)
            }
            SearchFilter::NoAbilities if world.reference(id) == world.game().object_ref(id) => {
                !world.game().object_has_rules_abilities(id)
            }
            _ => filter.matches(world.definition(id)),
        },
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn current_entry_exile_index(&self) -> Option<usize> {
        self.state
            .entry_batch
            .as_ref()?
            .moves
            .iter()
            .enumerate()
            .filter(|(_, m)| needs_exile(m))
            .min_by_key(|(i, m)| (m.controller != self.state.active, *i))
            .map(|(i, _)| i)
    }
    pub(super) fn can_finish_entry_exile(&self) -> bool {
        self.current_entry_exile_index()
            .and_then(|index| selection(&self.state.entry_batch.as_ref()?.moves[index]))
            .is_some_and(|spec| spec.optional)
    }

    pub(super) fn entry_exile_candidates(&self) -> Vec<ObjectRef> {
        let Some(index) = self.current_entry_exile_index() else {
            return Vec::new();
        };
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let m = &batch.moves[index];
        let selected = m
            .exile_preparation
            .as_ref()
            .map_or(&[][..], |p| p.selected.as_slice());
        let spec = selection(m).or_rollback("entry exile selection");
        if selected.len() >= spec.maximum as usize {
            return Vec::new();
        }
        let mut reserved = linear::IdSet::default();
        for other in &batch.moves {
            if !other.skipped && other.destination == Zone::Battlefield {
                reserved.insert(linear::identity(Some(other.before.reference)));
            }
            if let Some(prep) = &other.exile_preparation {
                for &reference in &prep.selected {
                    reserved.insert(linear::identity(Some(reference)));
                }
            }
        }
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                let object = self.object_ref(id as CardId);
                (o.zone == Zone::Graveyard
                    && o.owner == m.controller
                    && o.is_card()
                    && filter_matches(self, spec.filter, id as CardId)
                    && !reserved.contains(linear::identity(Some(object))))
                .then_some(object)
            })
            .collect()
    }
    pub(super) fn advance_entry_exiles(&mut self) -> bool {
        loop {
            let Some(index) = self.current_entry_exile_index() else {
                return false;
            };
            if !self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .moves[index]
                .exile_preparation
                .as_ref()
                .is_some_and(|p| p.selection_closed)
                && !self.entry_exile_candidates().is_empty()
            {
                self.state.pending = Pending::EntryExile {
                    player: self
                        .state
                        .entry_batch
                        .as_ref()
                        .or_rollback("entry batch")
                        .moves[index]
                        .controller,
                };
                return true;
            }
            self.finish_entry_exile();
        }
    }
    pub(super) fn choose_entry_exile(&mut self, object: ObjectRef) {
        let index = self
            .current_entry_exile_index()
            .or_rollback("current entry exile index");
        self.state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index]
            .exile_preparation
            .get_or_insert_default()
            .selected
            .push(object);
    }
    pub(super) fn finish_entry_exile(&mut self) {
        let index = self
            .current_entry_exile_index()
            .or_rollback("current entry exile index");
        let selected = self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves[index]
            .exile_preparation
            .as_ref()
            .map_or_else(Vec::new, |p| p.selected.to_vec());
        let ids = selected
            .iter()
            .filter(|r| {
                self.object_ref(r.card) == **r
                    && self.state.objects[r.card as usize].zone == Zone::Graveyard
            })
            .map(|r| r.card)
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let exiled = events
            .iter()
            .filter(|e| e.was_card && e.moved && e.destination == Zone::Exile)
            .map(|e| e.after)
            .collect();
        let prep = self
            .state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index]
            .exile_preparation
            .get_or_insert_default();
        prep.done = true;
        prep.exiled = exiled;
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn entry_exile_view(&self, viewer: Player) -> Option<EntryExileChoiceView> {
        if !matches!(self.state.pending, Pending::EntryExile { .. }) {
            return None;
        }
        let m = &self.state.entry_batch.as_ref()?.moves[self.current_entry_exile_index()?];
        if !entries::visible_mask(m, self.information_mask(viewer), &self.state.known_hand) {
            return None;
        }
        Some(EntryExileChoiceView {
            entrant: m.before.reference,
            maximum: selection(m)?.maximum,
            selected: m
                .exile_preparation
                .as_ref()
                .map_or_else(Vec::new, |p| p.selected.to_vec()),
            candidates: self.choice_hint(|| self.entry_exile_candidates()),
        })
    }
}
