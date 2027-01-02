//! Batch milling and exact-incarnation, non-targeted recovery continuations.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn mill_count(&self, player: Player, amount: MillAmount, item: &SpellView) -> usize {
        match amount {
            MillAmount::RecipientGraveyard => self
                .state
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Graveyard && object.owner == player && object.is_card()
                })
                .count(),
            MillAmount::HalfLibraryRoundedUp => self.library_card_count(player).div_ceil(2),
            MillAmount::HalfLibraryRoundedDown => self.library_card_count(player) / 2,
            MillAmount::Amount(value) => {
                usize::try_from(self.item_amount(value, item)).unwrap_or(usize::MAX)
            }
        }
    }

    pub(super) fn mill_batch(
        &mut self,
        players: &[Player],
        amount: MillAmount,
        item: &SpellView,
    ) -> usize {
        // All counts and top cards are fixed before any player moves cards.
        self.mill_batch_with_counts(players, |game, player| {
            game.mill_count(player, amount, item)
        })
        .iter()
        .filter(|event| event.moved)
        .count()
    }

    pub(super) fn mill_public_mana_value(&mut self, player: Player, maximum: u16) -> i128 {
        self.mill_batch_up_to(&[player], usize::from(maximum))
            .iter()
            .filter(|event| event.moved && self.public_milled_object(event.after))
            .map(|event| i128::from(event.before.card.fixed_mana_value()))
            .sum()
    }

    /// CR 701.17c follows each exact arrival through public replacements. Keep
    /// the physical cards in mill order. The cast visitor checks the chosen
    /// face, including Adventures with an otherwise ineligible front.
    pub(super) fn offer_milled_spell_free(&mut self, player: Player, spell_kinds: u16) -> bool {
        let remaining: Vec<_> = ability_evaluation::during_visit(self, || {
            legality_work::rows(&self.state.active_resolution().milled)
                .iter()
                .copied()
                .filter(|&object| {
                    self.public_milled_object(object)
                        && matches!(
                            self.state.objects[object.card as usize].zone,
                            Zone::Graveyard | Zone::Exile
                        )
                })
                .collect()
        });
        if remaining.is_empty() {
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts {
            spell_kinds,
            additional_origin: Some(Zone::Exile),
            ..ResolutionFreeCasts::new(player, Zone::Graveyard, remaining, Some(1))
        });
        true
    }

    pub(super) fn milled_cards_share_type(&self) -> bool {
        let mut types = 0;
        match self.state.resolving.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .milled
        .iter()
        .copied()
        .filter(|&object| self.public_milled_object(object) && !self.exiled_face_down(object))
        .any(|object| {
            let kinds = self.current_kinds(object.card);
            let shared = types & kinds != 0;
            types |= kinds;
            shared
        })
    }

    pub(super) fn milled_nonlands_share_color(&self) -> bool {
        use ability_world::CharacteristicWorld;
        let Some(resolution) = self.state.resolving.as_ref() else {
            return false;
        };
        let world = self.characteristic_query();
        let mut seen_colors = 0;
        legality_work::rows(&resolution.milled)
            .iter()
            .any(|&object| {
                // CR 701.17c follows the exact result into a public zone. A
                // shuffled-back or face-down card cannot supply characteristics.
                if !self.public_milled_object(object)
                    || world.kinds(object.card) & crate::cards::LAND_KIND != 0
                {
                    return false;
                }
                let colors = world.colors(object.card);
                let shares = seen_colors & colors != 0;
                seen_colors |= colors;
                shares
            })
    }

    /// The rad-trigger continuation uses the exact committed destinations and
    /// public characteristics of this one mill event, including replacements.
    pub(super) fn mill_radiation(&mut self, player: Player, count: u64) -> u64 {
        let maximum = usize::try_from(count).unwrap_or(usize::MAX);
        let events = self.mill_batch_up_to(&[player], maximum);
        u64::try_from(
            events
                .iter()
                .filter(|event| {
                    event.moved
                        && self.public_milled_object(event.after)
                        && self
                            .state
                            .objects
                            .get(event.after.card as usize)
                            .is_some_and(|object| {
                                object.generation == event.after.generation
                                    && !object.is_token()
                                    && !object.is_spell_copy()
                                    && self.current_kinds(event.after.card) & 2 == 0
                            })
                })
                .count(),
        )
        .capacity("radiation mill count exhausted")
    }

    fn mill_batch_up_to(&mut self, players: &[Player], maximum: usize) -> Vec<ZoneChange> {
        self.mill_batch_with_counts(players, |_, _| maximum)
    }

    fn mill_batch_with_counts(
        &mut self,
        players: &[Player],
        maximum: impl Fn(&Self, Player) -> usize,
    ) -> Vec<ZoneChange> {
        let events = self.move_milled_cards(players, maximum);
        self.state.active_resolution_mut().milled = events
            .iter()
            .filter(|event| event.moved)
            .map(|event| event.after)
            .collect();
        self.capture_reflexive_zone_action(&events, roles::ReflexiveAction::Mill);
        self.finish_zone_events(&events, &[]);
        events
    }

    pub(super) fn mill_after_damage(&mut self, opponent: Player, amount: u128) {
        let maximum = usize::try_from(amount).unwrap_or(usize::MAX);
        self.mill_without_resolution_results(opponent, maximum);
    }

    /// Mills caused by replacement effects do not write to an instruction's result.
    pub(super) fn mill_without_resolution_results(&mut self, player: Player, maximum: usize) {
        let events = self.move_milled_cards(&[player], |_, _| maximum);
        self.finish_zone_events(&events, &[]);
    }

    fn move_milled_cards(
        &mut self,
        players: &[Player],
        maximum: impl Fn(&Self, Player) -> usize,
    ) -> Vec<ZoneChange> {
        let ids: Vec<_> = players
            .iter()
            .flat_map(|&player| {
                let count = self.replaced_mill_count(player, maximum(self, player));
                self.state.players[player.index()]
                    .library
                    .iter()
                    .rev()
                    .copied()
                    .filter(|&id| self.state.objects[id as usize].is_card())
                    .take(count)
            })
            .collect();
        self.move_objects_raw(&ids, Zone::Graveyard)
    }

    fn replaced_mill_count(&self, player: Player, count: usize) -> usize {
        if count == 0 {
            return 0;
        }
        // Each live additive replacement applies once. Additions commute, and
        // the library size bounds how many cards the resulting event can move.
        self.state.static_sources.iter().fold(count, |count, &id| {
            let source = &self.state.objects[id as usize];
            if source.controller == player {
                return count;
            }
            source
                .card
                .static_fragments()
                .fold(count, |count, fragment| match fragment {
                    StaticAbilityFragment::OpponentMillAdditional(additional)
                        if self.active_rule_fragment(id, |candidate| {
                            std::ptr::eq(candidate, fragment)
                        }) =>
                    {
                        count.saturating_add(usize::from(*additional))
                    }
                    _ => count,
                })
        })
    }

    pub(super) fn refill_empty_library_from_graveyard(
        &mut self,
        item: &SpellView,
        amount: u16,
    ) -> bool {
        if self.library_card_count(item.controller) != 0 {
            return false;
        }
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
        {
            self.move_object(source.id, Zone::Exile);
        }
        if amount == 0 {
            return false;
        }
        self.state.active_resolution_mut().milled = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.owner == item.controller
                    && object.zone == Zone::Graveyard
                    && object.is_card()
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.start_milled_selection(MilledSelectionSpec {
            filter: MilledFilter::Any,
            count: MilledCount::Range {
                minimum: amount,
                maximum: amount,
            },
            destination: MilledDestination::LibraryTop,
        })
    }

    pub(super) fn recover_milled(&mut self, object: Option<ObjectRef>) {
        // The legal-action visitor already checked membership, generation, zone,
        // ownership and quality. Declining consumes this choice, without targeting.
        if let Some(object) = object {
            let player = self.state.active_resolution().item.controller;
            self.move_milled_selection(player, &[object], MilledDestination::Hand);
            let resolution = self.state.active_resolution_mut();
            if let Instruction::RecoverMilled { skip, .. } = resolution.program[resolution.pc - 1] {
                resolution.pc += skip;
            }
        }
        self.run_program();
    }
}
