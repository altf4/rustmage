//! Resolution-owned parity choice and one frozen, untargeted zone-change batch.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ManaValueParity {
    Odd,
    Even,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaValueParity {
    pub(super) fn matches(self, value: u64) -> bool {
        (value % 2 == 1) == (self == Self::Odd)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn choose_mana_value_parity(&mut self, parity: ManaValueParity) {
        let resolution = self.state.resolving.as_ref().unwrap();
        let source = resolution.item.source;
        let instruction = resolution.program[resolution.pc - 1];
        let other = instruction == Instruction::ChooseManaValueParityDestroyOthers;
        let exile = instruction == Instruction::ChooseManaValueParityExileCreatures;
        // The source need not remain. Exclude only its captured incarnation,
        // then freeze eligibility and indestructibility before any departure.
        let ids: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                self.on_battlefield(id)
                    && (!other || source.is_none_or(|source| self.object_ref(id) != source.object))
                    && self.is_creature(id)
                    && parity.matches(self.object_mana_value(id))
                    && (exile || !self.keywords(id).contains(Keywords::INDESTRUCTIBLE))
            })
            .collect();
        let (events, sources) = if exile {
            (self.move_objects_raw(&ids, Zone::Exile), Vec::new())
        } else {
            self.destroy_ids_batch(ids)
        };
        self.state.resolving.as_mut().unwrap().moved_count = Some(
            u64::try_from(
                events
                    .iter()
                    .filter(|event| event.moved && event.sacrificed_by.is_none())
                    .count(),
            )
            .capacity("parity movement count exhausted"),
        );
        self.finish_zone_events(&events, &sources);
        self.run_program();
    }
}
