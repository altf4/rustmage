//! Resolution-only replacements retain an exact actual cast independently of its source.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DreamExileView {
    pub object: ObjectRef,
    pub player: Player,
    pub face: CastFace,
    pub resolving: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn mark_cast_dream_exile(&mut self, item: &SpellView) {
        let Some(event) = &item.cast_event else {
            return;
        };
        let Some(spell) = self.state.stack.iter().find(|s| {
            s.kind == StackKind::Spell
                && !s.is_copy
                && s.source.is_some_and(|source| source.object == event.object)
        }) else {
            return;
        };
        let mark = DreamExileView {
            object: spell.source.or_rollback("object source").object,
            player: spell.controller,
            face: spell.cast.map_or(CastFace::Normal, |c| c.face),
            resolving: false,
        };
        let rows = &mut self.state.zone_rules.get_or_insert_default().dream_exiles;
        if !rows.iter().any(|r| r.object == mark.object) {
            rows.push(mark);
        }
    }
    pub(super) fn dream_resolution_mark(&self, object: ObjectRef) -> Option<DreamExileView> {
        self.state
            .zone_rules
            .as_ref()?
            .dream_exiles
            .iter()
            .find(|r| r.object == object && r.resolving)
            .copied()
    }
    pub(super) fn forget_dream_exile(&mut self, object: ObjectRef) {
        if let Some(rules) = &mut self.state.zone_rules {
            rules.dream_exiles.retain(|r| r.object != object);
        }
    }
    pub(super) fn mark_dream_spell_resolving(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let Some(mark) = self.state.zone_rules.as_mut().and_then(|s| {
            s.dream_exiles
                .iter_mut()
                .find(|r| r.object == source.object)
        }) else {
            return false;
        };
        mark.resolving = true;
        mark.player = item.controller;
        mark.face = item.cast.map_or(CastFace::Normal, |c| c.face);
        true
    }
    pub(super) fn start_dream_free_cast(&mut self, player: Player) {
        let remaining = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.owner == player
                    && o.zone == Zone::Exile
                    && o.is_card()
                    && self.counter_count(*id as CardId, CounterKind::Dream) > 0
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.offer_resolution_casts(ResolutionFreeCasts::new(
            player,
            Zone::Exile,
            remaining,
            Some(1),
        ));
    }
    pub(super) fn complete_special_zone_move(
        &mut self,
        before: &ObjectView,
        object: ObjectRef,
        completion: zone_replacements::ZoneMoveCompletion,
        was_card: bool,
    ) -> Option<(Player, u8)> {
        match completion {
            // A replacement token is made per permanent, never per component.
            zone_replacements::ZoneMoveCompletion::ExileCreateToken(..)
            | zone_replacements::ZoneMoveCompletion::ExileForExtraTurn
            | zone_replacements::ZoneMoveCompletion::ExileCardComponents(None)
            | zone_replacements::ZoneMoveCompletion::SpellResolutionReturn(_) => {}
            zone_replacements::ZoneMoveCompletion::ExileCardComponents(Some(link)) => {
                self.link_exile_to_ability(link.source, link.ability_origin, object);
            }
            zone_replacements::ZoneMoveCompletion::Dream => {
                self.add_counter(object.card, CounterKind::Dream, 1)
            }
            zone_replacements::ZoneMoveCompletion::Rebound(player) => {
                if was_card {
                    self.schedule_rebound(before, object, player);
                }
            }
            zone_replacements::ZoneMoveCompletion::Plot => {
                if was_card {
                    self.remember_plotted(before.owner, object);
                }
            }
            zone_replacements::ZoneMoveCompletion::Adventure(player) => {
                let card = self.state.objects[object.card as usize].card;
                self.state
                    .adventures
                    .get_or_insert_default()
                    .permissions
                    .push(AdventurePermission {
                        object,
                        card,
                        player,
                    });
            }
            zone_replacements::ZoneMoveCompletion::LibraryBottom => {
                if was_card && self.top_library_card(before.owner) == Some(object.card) {
                    self.remember_library_top(before.owner, object);
                }
            }
            zone_replacements::ZoneMoveCompletion::RevealDiscardToLibraryTop => {
                if was_card {
                    self.record_zone_reveal(before.card, before.owner, before.zone);
                }
            }
            zone_replacements::ZoneMoveCompletion::Madness => {
                if was_card {
                    self.queue_madness_trigger(object);
                }
            }
            zone_replacements::ZoneMoveCompletion::GrantedMadness => {
                if was_card {
                    self.queue_granted_madness_trigger(before.owner, object, before.card);
                }
            }
            zone_replacements::ZoneMoveCompletion::LinkedGraveyardExile(replacement) => {
                if was_card {
                    self.link_exile_to_ability(
                        replacement.source,
                        replacement.ability_origin,
                        object,
                    );
                }
                return replacement.life_gain;
            }
            zone_replacements::ZoneMoveCompletion::ExileWithCounter(kind, amount) => {
                if was_card {
                    self.add_counter(object.card, kind, u64::from(amount));
                }
            }
        }
        None
    }
}
