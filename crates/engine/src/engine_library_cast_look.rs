//! Public and private library casting offers with exact remainder handling.
use super::*;
use crate::cards::LibrarySelectionFilter;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LibraryCastLook {
    player: Player,
    greatest_power: i128,
    public: bool,
    objects: legality_work::Rows<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LibraryCastLook {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.objects.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct LibraryCastLookView {
    pub player: Player,
    /// Every card in this casting offer was revealed to both players.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub public: bool,
    /// Zero when the offer uses a bound other than attacking power.
    pub greatest_attacking_power: i128,
    pub cards: Vec<ObjectView>,
}
#[derive(Clone, Copy)]
enum LibraryCastMode {
    PrivateCast,
    PrivatePlayOrHand,
    PublicCast,
    PublicSpellOrHand,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn cast_library_by_attacking_power(&mut self, item: &SpellView, amount: u16) {
        let player = item.controller;
        let greatest_power = self
            .state
            .attackers
            .iter()
            .filter(|a| {
                self.on_battlefield(a.card)
                    && self.is_creature(a.card)
                    && self.state.objects[a.card as usize].controller == player
            })
            .map(|a| self.stats(a.card).power)
            .max()
            .unwrap_or(0);
        self.offer_library_cast_look(
            player,
            u128::from(amount),
            power_ceiling(greatest_power),
            greatest_power,
            0,
            LibraryCastMode::PrivateCast,
        );
    }

    pub(super) fn cast_library_by_source_power(
        &mut self,
        item: &SpellView,
        amount: u16,
        spell_kinds: u16,
    ) {
        let power = self.signed_source_power(item);
        self.offer_library_cast_look(
            item.controller,
            u128::from(amount),
            power_ceiling(power),
            0,
            spell_kinds,
            LibraryCastMode::PrivateCast,
        );
    }

    pub(super) fn cast_library_top_free(
        &mut self,
        player: Player,
        amount: u128,
        exclusive_maximum: Option<u64>,
    ) -> bool {
        if amount == 0 || self.state.players[player.index()].library.is_empty() {
            return false;
        }
        self.offer_library_cast_look(
            player,
            amount,
            exclusive_maximum,
            0,
            0,
            LibraryCastMode::PrivateCast,
        );
        true
    }

    pub(super) fn reveal_library_top_may_cast_free_up_to(
        &mut self,
        player: Player,
        amount: u128,
    ) -> bool {
        if amount == 0 || self.top_library_card(player).is_none() {
            return false;
        }
        let exclusive_maximum = u64::try_from(amount).ok().and_then(|mv| mv.checked_add(1));
        self.offer_library_cast_look(
            player,
            amount,
            exclusive_maximum,
            0,
            0,
            LibraryCastMode::PublicCast,
        );
        true
    }

    pub(super) fn look_library_top_play_free_else_hand(
        &mut self,
        player: Player,
        maximum: u128,
    ) -> bool {
        if self.top_library_card(player).is_none() {
            return false;
        }
        let exclusive_maximum = u64::try_from(maximum)
            .ok()
            .and_then(|amount| amount.checked_add(1));
        self.offer_library_cast_look(
            player,
            1,
            exclusive_maximum,
            0,
            0,
            LibraryCastMode::PrivatePlayOrHand,
        );
        true
    }

    pub(super) fn reveal_library_top_spell_below_mana_value_else_hand(
        &mut self,
        player: Player,
        exclusive_maximum: Option<u64>,
    ) -> bool {
        if self.top_library_card(player).is_none() {
            return false;
        }
        self.offer_library_cast_look(
            player,
            1,
            exclusive_maximum,
            0,
            0,
            LibraryCastMode::PublicSpellOrHand,
        );
        if self.has_revealed_library_cast(player) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    fn offer_library_cast_look(
        &mut self,
        player: Player,
        amount: u128,
        maximum_mana_value: Option<u64>,
        greatest_power: i128,
        spell_kinds: u16,
        mode: LibraryCastMode,
    ) {
        let uncast_to_hand = matches!(
            mode,
            LibraryCastMode::PrivatePlayOrHand | LibraryCastMode::PublicSpellOrHand
        );
        let public = matches!(
            mode,
            LibraryCastMode::PublicCast | LibraryCastMode::PublicSpellOrHand
        );
        let objects = self.remember_library_cast_look(player, amount, greatest_power, public);
        self.offer_resolution_casts(ResolutionFreeCasts {
            uncast_to_hand,
            spell_kinds,
            maximum_mana_value,
            allow_lands: matches!(mode, LibraryCastMode::PrivatePlayOrHand),
            ..ResolutionFreeCasts::new(player, Zone::Library, objects, Some(1))
        });
    }

    fn remember_library_cast_look(
        &mut self,
        player: Player,
        amount: u128,
        greatest_power: i128,
        public: bool,
    ) -> Vec<ObjectRef> {
        let objects: Vec<_> = exile::top_library_cards(self, player, amount)
            .into_iter()
            .map(|id| self.object_ref(id))
            .collect();
        if public && let Some(&top) = objects.first() {
            self.remember_library_top(player, top);
            for object in &objects {
                self.record_zone_reveal(
                    self.state.objects[object.card as usize].card,
                    player,
                    Zone::Library,
                );
            }
        }
        self.state
            .linked_choices
            .get_or_insert_default()
            .library_cast = Some(Box::new(LibraryCastLook {
            player,
            greatest_power,
            public,
            objects: objects.clone().into(),
        }));
        objects
    }

    pub(super) fn reveal_target_library_cast_free_else_graveyard(
        &mut self,
        player: Player,
        owner: Player,
        cards: u16,
        casts: u16,
        spell_kinds: u16,
    ) -> bool {
        if cards == 0 || self.top_library_card(owner).is_none() {
            return false;
        }
        let objects = self.remember_library_cast_look(owner, u128::from(cards), 0, true);
        self.offer_resolution_casts(ResolutionFreeCasts {
            spell_kinds,
            ..ResolutionFreeCasts::new(player, Zone::Library, objects, Some(casts))
        });
        if self.has_revealed_library_cast(player) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    fn has_revealed_library_cast(&self, player: Player) -> bool {
        self.visit_resolution_casts(player, &mut |action| {
            matches!(action, Action::CastRevealedDuringResolution { .. })
        })
    }

    pub(super) fn reveal_library_top_play_free_else_exile(&mut self, player: Player) -> bool {
        let Some(id) = self.top_library_card(player) else {
            return false;
        };
        let object = self.object_ref(id);
        self.remember_library_top(player, object);
        self.record_zone_reveal(self.state.objects[id as usize].card, player, Zone::Library);
        self.state
            .linked_choices
            .get_or_insert_default()
            .library_cast = Some(Box::new(LibraryCastLook {
            player,
            greatest_power: 0,
            public: true,
            objects: vec![object].into(),
        }));
        self.offer_exact_free_cast(player, object, Zone::Library, None);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("revealed library play")
            .allow_lands = true;
        if self.visit_resolution_casts(player, &mut |action| {
            action != Action::FinishResolutionCasts
        }) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    pub(super) fn finish_committed_library_top_play(&mut self) -> bool {
        if self
            .state
            .resolution_free_casts
            .as_ref()
            .is_some_and(|offer| {
                if offer.origin != Zone::Library {
                    return false;
                }
                let instruction = self.resolution_cast_instruction();
                if matches!(
                    instruction,
                    Some(Instruction::RevealTargetLibraryCastFreeElseGraveyard { .. })
                ) {
                    return !self.has_revealed_library_cast(offer.player);
                }
                offer.remaining.is_empty()
                    && (offer.uncast_to_hand
                        || instruction == Some(Instruction::RevealLibraryTopPlayFreeElseExile))
            })
        {
            self.finish_resolution_free_casts();
            true
        } else {
            false
        }
    }

    pub(super) fn revealed_library_owner(&self) -> Player {
        self.state
            .linked_choices
            .as_ref()
            .and_then(|choices| choices.library_cast.as_ref())
            .or_rollback("revealed exact library")
            .player
    }

    pub(super) fn move_unplayed_library_cards(
        &mut self,
        player: Player,
        remaining: &[ObjectRef],
        destination: Zone,
    ) {
        let revealed = self
            .state
            .linked_choices
            .as_ref()
            .and_then(|choices| choices.library_cast.as_ref())
            .is_some_and(|looked| looked.public);
        let ids: Vec<_> = remaining
            .iter()
            .filter(|&&object| {
                self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Library
                    && self.state.objects[object.card as usize].owner == player
            })
            .map(|object| object.card)
            .collect();
        // The exact reveal remains visible if this batch suspends for a
        // replacement choice. Clear it when all its movements are committed.
        let events = if ids.is_empty() {
            Vec::new()
        } else {
            self.move_objects_raw(&ids, destination)
        };
        if let Some(choices) = &mut self.state.linked_choices {
            choices.library_cast = None;
        }
        if revealed && destination == Zone::Hand {
            for event in &events {
                if event.moved && event.destination == Zone::Hand {
                    self.remember_public_hand(event.after);
                }
            }
        }
        if !events.is_empty() {
            self.finish_zone_events(&events, &[]);
        }
    }

    pub(super) fn public_library_cast_contains(&self, object: ObjectRef) -> bool {
        self.state
            .linked_choices
            .as_ref()
            .and_then(|choices| choices.library_cast.as_ref())
            .is_some_and(|looked| looked.public && looked.objects.contains(&object))
    }

    pub(super) fn finish_library_cast_look(&mut self) {
        let Some(looked) = self
            .state
            .linked_choices
            .as_mut()
            .and_then(|s| s.library_cast.take())
        else {
            return;
        };
        let mut bottom = looked
            .objects
            .into_iter()
            .filter(|&r| {
                self.object_ref(r.card) == r
                    && self.state.objects[r.card as usize].zone == Zone::Library
                    && self.state.objects[r.card as usize].owner == looked.player
            })
            .collect::<Vec<_>>();
        if bottom.is_empty() {
            return;
        }
        if self.state.players[looked.player.index()].library.len() == 1 {
            let only = bottom[0];
            if looked.public {
                self.remember_library_top(looked.player, only);
            } else {
                self.remember_private_library_top(looked.player, looked.player, only);
            }
            return;
        }
        self.state.rng.shuffle(&mut bottom);
        self.forget_library_top(looked.player);
        self.library_top_changed(looked.player);
        // The shuffle produces physical bottom-to-top order. The shared
        // placement helper takes the reverse, beginning with the uppermost.
        bottom.reverse();
        self.place_library_bottom(looked.player, &bottom);
    }
    pub(super) fn library_cast_look_view(&self, viewer: Player) -> Option<LibraryCastLookView> {
        let looked = self.state.linked_choices.as_ref()?.library_cast.as_ref()?;
        if !looked.public && !self.shares_information(viewer, looked.player) {
            return None;
        }
        Some(LibraryCastLookView {
            player: looked.player,
            public: looked.public,
            greatest_attacking_power: looked.greatest_power,
            cards: looked
                .objects
                .iter()
                .filter(|&&r| {
                    self.object_ref(r.card) == r
                        && self.state.objects[r.card as usize].zone == Zone::Library
                })
                .map(|r| self.object_view(r.card))
                .collect(),
        })
    }
}

// Offers compare face mana value to an exclusive bound; even a zero-cost spell
// is above a negative power, and every representable face is at most u64::MAX.
fn power_ceiling(power: i128) -> Option<u64> {
    if power < 0 {
        Some(0)
    } else {
        u64::try_from(power).ok().and_then(|n| n.checked_add(1))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn reveal_library_until_cast(
        &mut self,
        item: &SpellView,
        filter: LibrarySelectionFilter,
    ) -> bool {
        let owner = item.controller;
        let chosen = self.source_chosen_creature_type(item);
        let library = &self.state.players[owner.index()].library;
        let hit = library
            .iter()
            .rev()
            .position(|&id| self.library_selection_matches(filter, id, chosen));
        let count = hit.map_or(library.len(), |position| position + 1);
        let objects: Vec<_> = library
            .iter()
            .rev()
            .take(count)
            .map(|&id| self.object_ref(id))
            .collect();
        let Some(&top) = objects.first() else {
            return false;
        };
        self.remember_library_top(owner, top);
        for object in &objects {
            self.record_zone_reveal(
                self.state.objects[object.card as usize].card,
                owner,
                Zone::Library,
            );
        }
        let eligible = hit.map(|position| objects[position]);
        self.state
            .linked_choices
            .get_or_insert_default()
            .library_cast = Some(Box::new(LibraryCastLook {
            player: owner,
            greatest_power: 0,
            public: true,
            objects: objects.into(),
        }));
        if let Some(object) = eligible {
            self.offer_exact_free_cast(owner, object, Zone::Library, None);
            true
        } else {
            false
        }
    }
}
