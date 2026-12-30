//! Live and until-cleanup replacements for battlefield-to-graveyard moves.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::ZoneReplacementRule;

pub(super) fn live_damage_exile(
    world: &impl CharacteristicWorld,
    history: Option<&SharedVec<event_counter_core::PermanentDamageRecord>>,
    recipient: ObjectRef,
) -> bool {
    let Some(history) = history else {
        return false;
    };
    let players = history
        .iter()
        .filter(|row| row.view.recipient == recipient)
        .fold(0, |mask, row| mask | row.view.source_controllers);
    players != 0
        && world.static_source_candidates().into_iter().any(|id| {
            let source = world.object(id);
            if source.zone != Zone::Battlefield {
                return false;
            }
            let matches = match world.recipe(id).definition.zone_replacement() {
                Some(ZoneReplacementRule::ExileCreatureDamagedByController) => {
                    players & (1 << source.controller.index()) != 0
                }
                Some(ZoneReplacementRule::ExileCreatureDamagedBySource) => {
                    let reference = world.reference(id);
                    history
                        .iter()
                        .any(|row| row.view.recipient == recipient && row.view.source == reference)
                }
                _ => false,
            };
            matches && world.printed_abilities_available(id)
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExileDeathReplacementView {
    pub object: ObjectRef,
    /// Historical effect source; leaving does not revoke the replacement.
    pub source: ObjectRef,
    pub source_card: Card,
    pub source_controller: Player,
    /// The wording names this damage source, beyond creator provenance.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub source_referred: bool,
    pub expires_turn: u32,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_damage_death_exile(&mut self, event: &DamageEvent) {
        if !event.source.exile_damaged_if_dies_this_turn {
            return;
        }
        let Target::Card(id) = event.target else {
            return;
        };
        if !self.on_battlefield(id)
            || (event.source.exile_damaged_creatures_only && !self.is_creature(id))
        {
            return;
        }
        let row = ExileDeathReplacementView {
            object: self.object_ref(id),
            source: event.source.reference,
            source_card: event.source.facts.card,
            source_controller: event.source.controller,
            source_referred: true,
            expires_turn: self.state.turn,
        };
        self.state
            .death_exile_replacements
            .get_or_insert_default()
            .push(row);
    }

    fn register_exile_for_recipient(&mut self, item: &SpellView, object: ObjectRef) {
        let Some(source) = item.source else { return };
        let rule = ExileDeathReplacementView {
            object,
            source: source.object,
            source_card: item.trigger_definition(),
            source_controller: item.controller,
            source_referred: false,
            expires_turn: self.state.turn,
        };
        self.state
            .death_exile_replacements
            .get_or_insert_default()
            .push(rule);
    }

    pub(super) fn register_exile_if_dies(&mut self, item: &SpellView) {
        for bound in &item.targets {
            if let Target::Card(id) = bound.target
                && self.same_target_object(*bound)
                && self.on_battlefield(id)
            {
                self.register_exile_for_recipient(item, self.object_ref(id));
            }
        }
    }

    pub(super) fn remove_keywords_and_exile_damaged_creatures_if_they_die(
        &mut self,
        item: &SpellView,
        keywords: Keywords,
    ) {
        let Some(source) = item.source else { return };
        // The damage receipt already filters for positive, post-replacement
        // hits and checks creature status at the time of damage. An original
        // target or a fresh incarnation cannot substitute for that recipient.
        let recipients = self
            .state
            .active_resolution_mut()
            .facts
            .as_mut()
            .and_then(|facts| facts.damage.as_mut())
            .filter(|damage| damage.record == crate::cards::DamageRecord::Creatures)
            .and_then(|damage| damage.permanents.take())
            .unwrap_or_default();
        let mut ids = Vec::new();
        for object in recipients {
            if self.on_battlefield(object.card) && self.object_ref(object.card) == object {
                self.register_exile_for_recipient(item, object);
                ids.push(object.card);
            }
        }
        self.remove_group_keywords(source.object, ids, keywords, None);
    }

    pub(super) fn opponent_death_exile_applies(&self, controller: Player, kinds: u16) -> bool {
        kinds & 1 != 0
            && self.state.players[controller.other().index()].exile_opposing_creature_deaths
    }

    pub(super) fn death_exile_destination(&self, before: &ObjectView, requested: Zone) -> Zone {
        if before.zone == Zone::Battlefield
            && requested == Zone::Graveyard
            && (before.counters.get(CounterKind::Finality) > 0
                || self.opponent_death_exile_applies(before.controller, before.kinds)
                || self
                    .state
                    .death_exile_replacements
                    .as_ref()
                    .is_some_and(|rules| {
                        rules.iter().any(|rule| {
                            rule.object == before.reference && rule.expires_turn == self.state.turn
                        })
                    }))
        {
            // Every currently admitted rule has the same mandatory destination.
            // Applying one makes all other would-die rules inapplicable; source
            // ordering cannot change the final event or leave an intermediate GY.
            Zone::Exile
        } else {
            requested
        }
    }

    pub(super) fn death_exile_bytes(&self) -> usize {
        self.state
            .death_exile_replacements
            .as_ref()
            .map_or(0, |rules| {
                std::mem::size_of::<Vec<ExileDeathReplacementView>>()
                    + rules.len() * std::mem::size_of::<ExileDeathReplacementView>()
            })
    }
}
