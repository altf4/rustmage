//! Creation instructions are carried through replacement and actual entry results.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TokenInstructions {
    pub item: SpellView,
    pub keywords: Keywords,
    pub permanent_keywords: bool,
    pub death_trigger: Option<u16>,
    pub attack: TokenAttack,
    pub cleanup: TokenCleanup,
    pub post_entry_counters_from_source: Option<CounterKind>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TokenAttack {
    None,
    DefendingPlayer,
    ChooseDefender,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenCleanup {
    None,
    NextUpkeepSacrifice,
    EndCombatSacrifice,
    NextEndStepSacrifice,
    OwnEndStepSacrifice,
    NextOwnTurnEndStepSacrifice,
    NextEndStepDestroy,
    NextEndStepExile { ability: u16 },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn create_linked_exile_attacking_copies(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        // CR607.3: copied exile triggers can link multiple cards. Copy EACH,
        // rather than selecting one as the upstream Java implementation does.
        let recipes = self
            .state
            .exile_links
            .iter()
            .filter(|link| {
                link.source == source.object
                    && link.ability_origin == item.source_ability_origin
                    && self.object_ref(link.exiled.card) == link.exiled
                    && self.state.objects[link.exiled.card as usize].zone == Zone::Exile
                    && self.state.objects[link.exiled.card as usize].is_card()
            })
            .map(|link| {
                CopyRecipe::new(
                    self.state.objects[link.exiled.card as usize]
                        .card
                        .front_face(),
                )
            })
            .collect();
        self.stage_linked_attacking_recipes(item, recipes);
    }
}
