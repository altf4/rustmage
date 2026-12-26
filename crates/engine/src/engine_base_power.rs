//! Effective base-power consumers use the same layer boundary as ordinary stats.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Compute the spell's live keyword, without copying a continuous grant
    /// into its copiable values or ability packet. The spell may currently be
    /// resolving; it remains on the stack until its resolution finishes.
    pub(super) fn spell_has_split_second(&self, spell: &SpellView) -> bool {
        let Some(source) = spell.source else {
            return false;
        };
        spell.kind == StackKind::Spell
            && self
                .state
                .objects
                .get(source.id as usize)
                .is_some_and(|object| {
                    object.zone == Zone::Stack && object.generation == source.object.generation
                })
            && self.keywords(source.id).contains(Keywords::SPLIT_SECOND)
    }

    pub(super) fn spell_with_current_abilities(
        &self,
        item: &SpellView,
        viewer: Player,
    ) -> SpellView {
        let mut view = item.observation_copy(self, viewer);
        view.split_second = self.spell_has_split_second(item);
        if self.spell_has_rebound(item) {
            view.source_keywords = view.source_keywords.union(Keywords::REBOUND);
        }
        view
    }
    /// Active rule restrictions are sampled live, including during resolution.
    pub(super) fn nonmana_actions_prohibited(&self) -> bool {
        let combat = matches!(
            self.state.step,
            Step::BeginCombat
                | Step::Attackers
                | Step::Blockers
                | Step::FirstStrikeDamage
                | Step::CombatDamage
                | Step::EndCombat
        );
        if combat
            && self.state.static_sources.iter().copied().any(|id| {
                let source = &self.state.objects[id as usize];
                self.on_battlefield(id)
                    && source.card.static_ability_groups().iter().any(|g| {
                        g.fragments.iter().any(|f| {
                            matches!(
                                f,
                                crate::cards::StaticAbilityFragment::NoSpellsOrNonmanaDuringCombat
                            )
                        })
                    })
                    && self.continuous_fragment_available(id, |f| {
                        matches!(
                            f,
                            crate::cards::StaticAbilityFragment::NoSpellsOrNonmanaDuringCombat
                        )
                    })
            })
        {
            return true;
        }
        self.state
            .stack
            .iter()
            .any(|spell| self.spell_has_split_second(spell))
            || self
                .state
                .resolving
                .as_ref()
                .is_some_and(|r| self.spell_has_split_second(&r.item))
    }
    pub(super) fn casting_prohibited_for(&self, actor: Player) -> bool {
        use crate::cards::StaticAbilityFragment::{
            ControllerOwnTurnSpellCastLimit, OpponentSorceryTimingOnly,
            OpponentsWhoAttackedControllerOrPlaneswalkerCannotCast, SpellCastLimit,
        };

        if self.state.casting_prohibited
            || self.state.spell_allowance_until_cleanup[actor.index()] == Some(0)
        {
            return true;
        }
        let attacked = self.attacked_player_or_planeswalker_controllers(actor);
        let cast_count = self.state.players[actor.index()].spells_cast_this_turn;
        self.nonmana_actions_prohibited()
            || self.state.static_sources.iter().any(|&id| {
                let object = &self.state.objects[id as usize];
                if object.zone != Zone::Battlefield {
                    return false;
                }
                self.active_rule_fragment(id, |fragment| match *fragment {
                    SpellCastLimit(maximum) => cast_count >= maximum,
                    ControllerOwnTurnSpellCastLimit(maximum) => {
                        actor == object.controller
                            && (actor != self.state.active || cast_count >= maximum)
                    }
                    OpponentSorceryTimingOnly => {
                        actor != object.controller && !self.has_true_sorcery_timing(actor)
                    }
                    OpponentsWhoAttackedControllerOrPlaneswalkerCannotCast => {
                        actor != object.controller
                            && attacked & (1 << object.controller.index()) != 0
                    }
                    _ => false,
                }) || (object.controller != actor
                    && object.controller == self.state.active
                    && object.card.static_cast_restriction() & 1 != 0
                    && self.printed_abilities_available(id))
            })
    }
    pub(super) fn spell_creature_type_limit_allows(
        &self,
        actor: Player,
        definition: Card,
        initial_subtypes: impl Fn() -> GrantedSubtypes,
    ) -> bool {
        use crate::cards::StaticAbilityFragment::SpellCastLimitExceptCreatureType;

        let cast_count = self.state.players[actor.index()].spells_cast_this_turn;
        if cast_count == 0 {
            return true;
        }
        let mut proposed = None;
        !self.state.static_sources.iter().any(|&id| {
            self.on_battlefield(id)
                && self.state.objects[id as usize]
                    .card
                    .static_ability_groups()
                    .iter()
                    .flat_map(|group| group.fragments)
                    .any(|fragment| {
                        let SpellCastLimitExceptCreatureType { maximum, subtype } = *fragment
                        else {
                            return false;
                        };
                        if cast_count < maximum.get() {
                            return false;
                        }
                        let proposed = proposed.get_or_insert_with(|| {
                            subtypes::spell_subtypes(self, actor, definition, initial_subtypes())
                        });
                        !proposed.has(definition, subtype)
                            && self.continuous_fragment_available(id, |other| {
                                std::ptr::eq(other, fragment)
                            })
                            && cast_count
                                .saturating_sub(self.spells_cast_with_creature_type(actor, subtype))
                                >= maximum.get()
                    })
        })
    }

    pub(super) fn put_power_excess_counters(&mut self, item: &SpellView, filter: CreatureFilter) {
        let Some(source) = item.source else {
            return;
        };
        // Capture the entire simultaneous batch before any counter replacement
        // or placement can change a later recipient's characteristics.
        let changes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, _)| {
                let id = index as CardId;
                if !self.creature_matches(filter, item.controller, source.object, id) {
                    return None;
                }
                let (base, current) = self.layered_stats(id);
                if current.power <= base.power {
                    return None;
                }
                let amount = current
                    .power
                    .checked_sub(base.power)
                    .capacity("power difference exhausted");
                let amount = u64::try_from(amount).capacity("counter amount exhausted");
                let counters = Counters::of(CounterKind::PlusOne, amount);
                Some((self.object_ref(id), counters))
            })
            .collect();
        self.effect_counters(changes, replacements::ResumeMode::Program);
    }
}
