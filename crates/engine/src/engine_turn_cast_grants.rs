//! Source-independent casting rules with cleanup or next-turn expiry.
use super::*;
use crate::cards::{CREATURE_KIND, CastFlashDuration, SORCERY_KIND, StaticAbilityFragment};

const RED_OR_GREEN: u8 = crate::cards::colors::RED | crate::cards::colors::GREEN;

impl PlayerCastGrantsView {
    fn matching_free_creature_sets(&self, colors: u8) -> u32 {
        let mut sets = self.next_free_creature_color_sets;
        let mut matched = 0;
        while sets != 0 {
            let mask = sets.trailing_zeros();
            if mask as u8 & colors != 0 {
                matched |= 1 << mask;
            }
            sets &= sets - 1;
        }
        matched
    }
}

fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

fn is_zero_u16(value: &u16) -> bool {
    *value == 0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PlayerCastGrantsView {
    pub artifact_generic_reduction: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub generic_cost_increase: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub next_spell_generic_reduction: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub next_instant_sorcery_generic_reduction: u64,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub face_down_generic_reduction: u64,
    pub next_red_or_green_creature_free: u64,
    /// Each bit is indexed by one substituted color mask. Grants with the
    /// same mask expire on the same spell and offer one identical action.
    #[serde(skip_serializing_if = "is_zero_u32")]
    pub next_free_creature_color_sets: u32,
    #[serde(skip_serializing_if = "is_false")]
    pub free_hand_cast: bool,
    pub next_spell_uncounterable: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub next_hand_instant_sorcery_return: bool,
    /// Spells currently controlled by this player cannot be countered.
    #[serde(skip_serializing_if = "is_false")]
    pub controlled_spells_uncounterable: bool,
    /// This turn's spells cast by the player cannot be countered if they match these kinds.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub cast_spell_uncounterable_kinds: u16,
    #[serde(skip_serializing_if = "is_false")]
    pub sorcery_flash: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub next_sorcery_flash: bool,
    /// All grants protect the same next creature spell, with one counter per grant.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub next_uncounterable_creature_flash_counters: u64,
    /// Spell kind mask permitted at instant timing until cleanup. All bits permit any spell.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub flash_until_cleanup: u16,
    /// Spell kind mask permitted at instant timing until this player next starts a turn.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub flash_until_next_turn: u16,
    /// Neither player may cast these spell kinds through the end of this player's next turn.
    /// When the establishing player next begins an actual turn, the mask moves to
    /// `spell_kinds_prohibited_this_turn`.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub spell_kinds_prohibited_until_end_of_next_turn: u16,
    /// Neither player may cast these spell kinds until cleanup on the establishing player's turn.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub spell_kinds_prohibited_this_turn: u16,
    /// This player will be prohibited from casting these spell kinds on their next own turn.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub own_spell_kinds_prohibited_next_turn: u16,
    /// This player is prohibited from casting these spell kinds through this cleanup.
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub own_spell_kinds_prohibited_this_turn: u16,
    /// Seats whose noncreature spells are prohibited until this player next starts a turn.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub noncreature_prohibited_players_until_next_turn: u8,
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub next_noncreature_artifact_affinity: u64,
    #[serde(skip_serializing_if = "is_false")]
    pub graveyard_spells_and_exile_cards: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub controlled_planeswalker_loyalty_twice: bool,
    /// Cumulative extra uses, including walkers acquired later this turn.
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub additional_planeswalker_loyalty_uses: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ColoredSpellReductionView {
    /// A spell qualifies if any of its colors match this mask.
    pub colors: u8,
    pub generic: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct KindSpellReductionView {
    pub kinds: u16,
    pub generic: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NextSubtypeSpellReductionView {
    pub subtype: &'static str,
    pub generic: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct PlayerTurnCastGrants {
    ordinary: PlayerCastGrantsView,
    colored: legality_work::Rows<ColoredSpellReductionView>,
    kinds: legality_work::Rows<KindSpellReductionView>,
    next_subtypes: legality_work::Rows<NextSubtypeSpellReductionView>,
    flash_subtypes: legality_work::Rows<&'static str>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Option<Box<[PlayerTurnCastGrants; 2]>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        std::mem::size_of::<[PlayerTurnCastGrants; 2]>()
            + rows
                .iter()
                .map(|row| {
                    row.colored.len() * std::mem::size_of::<ColoredSpellReductionView>()
                        + row.kinds.len() * std::mem::size_of::<KindSpellReductionView>()
                        + row.next_subtypes.len()
                            * std::mem::size_of::<NextSubtypeSpellReductionView>()
                        + row.flash_subtypes.len() * std::mem::size_of::<&'static str>()
                })
                .sum::<usize>()
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn player_turn_cast_grants_mut(&mut self, player: Player) -> &mut PlayerTurnCastGrants {
        &mut self
            .state
            .turn_cast_grants
            .get_or_insert_with(Default::default)[player.index()]
    }
    pub(super) fn player_cast_grants_view(&self, index: usize) -> Option<PlayerCastGrantsView> {
        self.state
            .turn_cast_grants
            .as_ref()
            .map(|rows| rows[index].ordinary)
            .filter(|row| *row != PlayerCastGrantsView::default())
    }
    pub(super) fn colored_spell_reductions_view(
        &self,
        index: usize,
    ) -> Vec<ColoredSpellReductionView> {
        self.state
            .turn_cast_grants
            .as_ref()
            .map_or_else(Vec::new, |rows| rows[index].colored.to_vec())
    }
    pub(super) fn kind_spell_reductions_view(&self, index: usize) -> Vec<KindSpellReductionView> {
        self.state
            .turn_cast_grants
            .as_ref()
            .map_or_else(Vec::new, |rows| rows[index].kinds.to_vec())
    }
    pub(super) fn grant_kind_spell_reduction(&mut self, player: Player, kinds: u16, amount: u32) {
        if amount == 0 || kinds == 0 {
            return;
        }
        let discounts = &mut self.player_turn_cast_grants_mut(player).kinds;
        let generic = u64::from(amount);
        match discounts.binary_search_by_key(&kinds, |grant| grant.kinds) {
            Ok(index) => {
                discounts[index].generic = discounts[index].generic.saturating_add(generic)
            }
            Err(index) => discounts.insert(index, KindSpellReductionView { kinds, generic }),
        }
    }
    pub(super) fn next_subtype_spell_reductions_view(
        &self,
        index: usize,
    ) -> Vec<NextSubtypeSpellReductionView> {
        self.state
            .turn_cast_grants
            .as_ref()
            .map_or_else(Vec::new, |rows| rows[index].next_subtypes.to_vec())
    }
    pub(super) fn reduce_next_subtype_spell_cost(
        &mut self,
        player: Player,
        subtype: &'static str,
        amount: u32,
    ) {
        if amount == 0 {
            return;
        }
        let grants = &mut self.player_turn_cast_grants_mut(player).next_subtypes;
        let generic = u64::from(amount);
        match grants.binary_search_by_key(&subtype, |row| row.subtype) {
            Ok(index) => grants[index].generic = grants[index].generic.saturating_add(generic),
            Err(index) => grants.insert(index, NextSubtypeSpellReductionView { subtype, generic }),
        }
    }
    pub(super) fn grant_free_hand_cast_this_turn(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .free_hand_cast = true;
    }

    pub(super) fn grant_next_hand_spell_return(&mut self, player: Player) {
        // Multiple active grants all apply to the same next cast.
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .next_hand_instant_sorcery_return = true;
    }

    pub(super) fn grant_next_spell_uncounterable(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .next_spell_uncounterable = true;
    }
    pub(super) fn grant_controlled_spells_uncounterable(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .controlled_spells_uncounterable = true;
    }
    pub(super) fn grant_spells_cast_uncounterable(&mut self, player: Player, kinds: u16) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .cast_spell_uncounterable_kinds |= kinds;
    }
    pub(super) fn grant_sorcery_flash_this_turn(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .sorcery_flash = true;
    }
    pub(super) fn grant_next_sorcery_flash(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .next_sorcery_flash = true;
    }
    pub(super) fn grant_next_creature_flash_uncounterable_and_entry_counter(
        &mut self,
        player: Player,
    ) {
        let count = &mut self
            .player_turn_cast_grants_mut(player)
            .ordinary
            .next_uncounterable_creature_flash_counters;
        *count = count
            .checked_add(1)
            .capacity("next creature counter grants exhausted");
    }
    pub(super) fn grant_cast_as_though_flash(
        &mut self,
        player: Player,
        kinds: u16,
        duration: CastFlashDuration,
    ) {
        let grants = &mut self.player_turn_cast_grants_mut(player).ordinary;
        let mask = match duration {
            CastFlashDuration::UntilCleanup => &mut grants.flash_until_cleanup,
            CastFlashDuration::UntilControllerNextTurn => &mut grants.flash_until_next_turn,
        };
        *mask |= if kinds == 0 { u16::MAX } else { kinds };
    }

    pub(super) fn grant_subtype_cast_as_though_flash_this_turn(
        &mut self,
        player: Player,
        subtype: &'static str,
    ) {
        let subtypes = &mut self.player_turn_cast_grants_mut(player).flash_subtypes;
        if !subtypes.contains(&subtype) {
            subtypes.push(subtype);
        }
    }

    pub(super) fn temporary_flash_subtypes(&self, index: usize) -> &[&'static str] {
        self.state
            .turn_cast_grants
            .as_ref()
            .map_or(&[], |rows| rows[index].flash_subtypes.as_slice())
    }

    pub(super) fn temporary_flash_kinds(&self, actor: Player) -> u16 {
        let Some(rows) = &self.state.turn_cast_grants else {
            return 0;
        };
        let grants = &rows[actor.index()].ordinary;
        let mut kinds = grants.flash_until_cleanup | grants.flash_until_next_turn;
        if grants.sorcery_flash || grants.next_sorcery_flash {
            kinds |= SORCERY_KIND;
        }
        if grants.next_uncounterable_creature_flash_counters != 0 {
            kinds |= CREATURE_KIND;
        }
        kinds
    }

    pub(super) fn prohibit_spell_kinds_until_end_of_next_turn(
        &mut self,
        controller: Player,
        kinds: u16,
    ) {
        if kinds != 0 {
            self.player_turn_cast_grants_mut(controller)
                .ordinary
                .spell_kinds_prohibited_until_end_of_next_turn |= kinds;
        }
    }

    pub(super) fn prohibit_spell_kinds_on_next_own_turn(&mut self, player: Player, kinds: u16) {
        if kinds != 0 {
            self.player_turn_cast_grants_mut(player)
                .ordinary
                .own_spell_kinds_prohibited_next_turn |= kinds;
        }
    }

    pub(super) fn prohibited_spell_kinds(&self, actor: Player) -> u16 {
        self.state.turn_cast_grants.as_ref().map_or(0, |rows| {
            rows.iter().fold(
                rows[actor.index()]
                    .ordinary
                    .own_spell_kinds_prohibited_this_turn,
                |kinds, row| {
                    kinds
                        | row.ordinary.spell_kinds_prohibited_until_end_of_next_turn
                        | row.ordinary.spell_kinds_prohibited_this_turn
                },
            )
        })
    }

    pub(super) fn prohibit_noncreature_casts_until_next_turn(
        &mut self,
        controller: Player,
        affected: u8,
    ) {
        if affected != 0 {
            self.player_turn_cast_grants_mut(controller)
                .ordinary
                .noncreature_prohibited_players_until_next_turn |= affected;
        }
    }

    pub(super) fn has_timed_noncreature_cast_prohibition(&self, actor: Player) -> bool {
        self.state.turn_cast_grants.as_ref().is_some_and(|rows| {
            rows.iter().any(|row| {
                row.ordinary.noncreature_prohibited_players_until_next_turn & (1 << actor.index())
                    != 0
            })
        })
    }

    pub(super) fn begin_turn_cast_rules(&mut self, player: Player) {
        if let Some(rows) = &mut self.state.turn_cast_grants {
            let row = &mut rows[player.index()];
            let grants = &mut row.ordinary;
            grants.flash_until_next_turn = 0;
            grants.noncreature_prohibited_players_until_next_turn = 0;
            grants.own_spell_kinds_prohibited_this_turn =
                std::mem::take(&mut grants.own_spell_kinds_prohibited_next_turn);
            grants.spell_kinds_prohibited_this_turn |=
                std::mem::take(&mut grants.spell_kinds_prohibited_until_end_of_next_turn);
            if rows
                .iter()
                .all(|row| *row == PlayerTurnCastGrants::default())
            {
                self.state.turn_cast_grants = None;
            }
        }
    }

    pub(super) fn expire_cleanup_cast_grants(&mut self) {
        if let Some(rows) = &mut self.state.turn_cast_grants {
            for row in rows.iter_mut() {
                *row = PlayerTurnCastGrants {
                    ordinary: PlayerCastGrantsView {
                        flash_until_next_turn: row.ordinary.flash_until_next_turn,
                        noncreature_prohibited_players_until_next_turn: row
                            .ordinary
                            .noncreature_prohibited_players_until_next_turn,
                        own_spell_kinds_prohibited_next_turn: row
                            .ordinary
                            .own_spell_kinds_prohibited_next_turn,
                        spell_kinds_prohibited_until_end_of_next_turn: row
                            .ordinary
                            .spell_kinds_prohibited_until_end_of_next_turn,
                        ..PlayerCastGrantsView::default()
                    },
                    ..PlayerTurnCastGrants::default()
                };
            }
            if rows
                .iter()
                .all(|row| *row == PlayerTurnCastGrants::default())
            {
                self.state.turn_cast_grants = None;
            }
        }
    }

    pub(super) fn grant_graveyard_spells_and_exile_cards(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .graveyard_spells_and_exile_cards = true;
        self.state.zone_rules.get_or_insert_default();
    }
    pub(super) fn allow_controlled_planeswalker_loyalty_twice(&mut self, player: Player) {
        self.player_turn_cast_grants_mut(player)
            .ordinary
            .controlled_planeswalker_loyalty_twice = true;
    }
    pub(super) fn add_planeswalker_loyalty_use(&mut self, player: Player) {
        let count = &mut self
            .player_turn_cast_grants_mut(player)
            .ordinary
            .additional_planeswalker_loyalty_uses;
        *count = count
            .checked_add(1)
            .capacity("extra loyalty permissions exhausted");
    }
    pub(super) fn turn_graveyard_spells_and_exile_cards(&self, player: Player) -> bool {
        self.player_cast_grants_view(player.index())
            .is_some_and(|grants| grants.graveyard_spells_and_exile_cards)
    }
    pub(super) fn turn_exiles_graveyard_card(&self, object: &Object) -> bool {
        object.is_card() && self.turn_graveyard_spells_and_exile_cards(object.owner)
    }
    /// Only a committed cast consumes these grants. A suspended card or a copy
    /// placed directly onto the stack never goes through this path.
    pub(super) fn consume_next_spell_grants(
        &mut self,
        player: Player,
        stack: Option<usize>,
        kinds: u16,
    ) {
        let Some(index) = stack else {
            return;
        };
        let Some(rows) = self.state.turn_cast_grants.as_mut() else {
            return;
        };
        let row = &mut rows[player.index()].ordinary;
        if kinds & SORCERY_KIND != 0 {
            row.next_sorcery_flash = false;
        }
        let counters = if kinds & CREATURE_KIND != 0 {
            std::mem::take(&mut row.next_uncounterable_creature_flash_counters)
        } else {
            0
        };
        if !std::mem::take(&mut row.next_spell_uncounterable) && counters == 0 {
            return;
        }
        let id = self.state.stack[index].id;
        if counters != 0 {
            let source = self.state.stack[index]
                .source
                .or_rollback("committed creature spell");
            self.record_cast_entry_counters(source.object, CounterKind::PlusOne, counters);
        }
        self.prune_uncounterable_spell_ids();
        self.mark_spell_uncounterable(id);
    }
    pub(super) fn mark_spell_uncounterable(&mut self, id: u64) {
        let ids = self.state.uncounterable_spell_ids.get_or_insert_default();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    /// Membership is independent of order. Scan the stack once, then keep
    /// the original grant order for both the live state and its projection.
    fn live_stack_ids(stack: &[SpellView]) -> linear::IdSet {
        let mut live = linear::IdSet::default();
        for item in stack {
            live.insert(item.id);
        }
        live
    }
    pub(super) fn prune_uncounterable_spell_ids(&mut self) {
        if let Some(ids) = &mut self.state.uncounterable_spell_ids {
            let live = Self::live_stack_ids(&self.state.stack);
            ids.retain(|id| live.contains(*id));
            if ids.is_empty() {
                self.state.uncounterable_spell_ids = None;
            }
        }
    }
    pub(super) fn uncounterable_spell_ids_view(&self) -> Vec<u64> {
        let Some(ids) = &self.state.uncounterable_spell_ids else {
            return Vec::new();
        };
        let live = Self::live_stack_ids(&self.state.stack);
        ids.iter()
            .copied()
            .filter(|id| live.contains(*id))
            .collect()
    }
    pub(super) fn increase_spell_generic_cost_this_turn(&mut self, player: Player, amount: u32) {
        if amount == 0 {
            return;
        }
        let cost = &mut self
            .player_turn_cast_grants_mut(player)
            .ordinary
            .generic_cost_increase;
        *cost = cost
            .checked_add(u64::from(amount))
            .capacity("turn spell cost increase exhausted");
    }

    pub(super) fn turn_spell_generic_cost_increase(&self, player: Player) -> u64 {
        self.state.turn_cast_grants.as_ref().map_or(0, |rows| {
            rows[player.index()].ordinary.generic_cost_increase
        })
    }

    pub(super) fn reduce_next_spell_cost(&mut self, player: Player, amount: u32) {
        if amount != 0 {
            let grants = &mut self.player_turn_cast_grants_mut(player).ordinary;
            grants.next_spell_generic_reduction = grants
                .next_spell_generic_reduction
                .saturating_add(u64::from(amount));
        }
    }

    pub(super) fn reduce_next_instant_sorcery_cost(&mut self, player: Player, amount: u128) {
        if amount != 0 {
            let grants = &mut self.player_turn_cast_grants_mut(player).ordinary;
            grants.next_instant_sorcery_generic_reduction = grants
                .next_instant_sorcery_generic_reduction
                .saturating_add(u64::try_from(amount).unwrap_or(u64::MAX));
        }
    }

    pub(super) fn grant_artifact_spell_reduction(&mut self, player: Player, amount: u32) {
        if amount == 0 {
            return;
        }
        let row = &mut self.player_turn_cast_grants_mut(player).ordinary;
        row.artifact_generic_reduction = row
            .artifact_generic_reduction
            .checked_add(u64::from(amount))
            .capacity("turn spell reduction exhausted");
    }
    pub(super) fn grant_face_down_spell_reduction(&mut self, player: Player, amount: u32) {
        if amount > 0 {
            let reduction = &mut self
                .player_turn_cast_grants_mut(player)
                .ordinary
                .face_down_generic_reduction;
            *reduction = reduction.saturating_add(u64::from(amount));
        }
    }
    pub(super) fn grant_colored_spell_reduction(
        &mut self,
        player: Player,
        colors: u8,
        amount: u128,
    ) {
        if amount == 0 {
            return;
        }
        assert!(colors != 0 && colors & !0b1_1111 == 0, "invalid color mask");
        let generic = u64::try_from(amount).unwrap_or(u64::MAX);
        let discounts = &mut self.player_turn_cast_grants_mut(player).colored;
        match discounts.binary_search_by_key(&colors, |row| row.colors) {
            Ok(index) => {
                discounts[index].generic = discounts[index].generic.saturating_add(generic);
            }
            Err(index) => discounts.insert(index, ColoredSpellReductionView { colors, generic }),
        }
    }
    pub(super) fn grant_next_noncreature_artifact_affinity(&mut self, player: Player) {
        let row = &mut self.player_turn_cast_grants_mut(player).ordinary;
        row.next_noncreature_artifact_affinity = row
            .next_noncreature_artifact_affinity
            .checked_add(1)
            .capacity("turn affinity grants exhausted");
    }
    pub(super) fn grant_next_creature_free(&mut self, player: Player, words: TextChanges) {
        let row = &mut self.player_turn_cast_grants_mut(player).ordinary;
        let colors = words.colors(RED_OR_GREEN);
        if colors != RED_OR_GREEN {
            row.next_free_creature_color_sets |= 1 << colors;
            return;
        }
        row.next_red_or_green_creature_free = row
            .next_red_or_green_creature_free
            .checked_add(1)
            .capacity("turn free-cast grants exhausted");
    }
    pub(super) fn turn_spell_reduction(
        &self,
        player: Player,
        card: Card,
        kinds: u16,
        subtypes: GrantedSubtypes,
    ) -> u64 {
        let Some(rows) = self.state.turn_cast_grants.as_ref() else {
            return 0;
        };
        let row = &rows[player.index()];
        let artifact = if kinds & 16 != 0 {
            row.ordinary.artifact_generic_reduction
        } else {
            0
        };
        let mut generic = artifact.saturating_add(row.ordinary.next_spell_generic_reduction);
        for grant in &row.next_subtypes {
            if subtypes.has(card, grant.subtype) {
                generic = generic.saturating_add(grant.generic);
            }
        }
        if kinds & (4 | 8) != 0 {
            generic = generic.saturating_add(row.ordinary.next_instant_sorcery_generic_reduction);
        }
        if row.ordinary.face_down_generic_reduction != 0
            && manifest::FaceDownCause::is_creature_spell_definition(card)
        {
            generic = generic.saturating_add(row.ordinary.face_down_generic_reduction);
        }
        for grant in &row.kinds {
            if grant.kinds & kinds != 0 {
                generic = generic.saturating_add(grant.generic);
            }
        }
        let colors = card.colors();
        row.colored
            .iter()
            .filter(|grant| colors & grant.colors != 0)
            .fold(generic, |total, grant| total.saturating_add(grant.generic))
    }
    pub(super) fn turn_free_creature_available(&self, player: Player, card: Card) -> bool {
        card.is_creature()
            && self
                .player_cast_grants_view(player.index())
                .is_some_and(|row| {
                    let colors = card.colors();
                    (colors & RED_OR_GREEN != 0 && row.next_red_or_green_creature_free > 0)
                        || row.matching_free_creature_sets(colors) != 0
                })
    }
    pub(super) fn consume_turn_cast_grants(
        &mut self,
        player: Player,
        card: Card,
        kinds: u16,
        subtypes: GrantedSubtypes,
        own_hand_spell: Option<usize>,
    ) {
        if let Some(rows) = self.state.turn_cast_grants.as_mut() {
            rows[player.index()]
                .next_subtypes
                .retain(|grant| !subtypes.has(card, grant.subtype));
            let row = &mut rows[player.index()].ordinary;
            row.next_spell_generic_reduction = 0;
            if kinds & (4 | 8) != 0 {
                row.next_instant_sorcery_generic_reduction = 0;
                if row.next_hand_instant_sorcery_return
                    && let Some(index) = own_hand_spell
                {
                    row.next_hand_instant_sorcery_return = false;
                    self.state.stack[index]
                        .cast
                        .as_mut()
                        .or_rollback("committed hand spell")
                        .return_to_hand_on_resolution = true;
                    // Rebound, adventure and omen may offer competing replacements.
                    self.state.zone_rules.get_or_insert_default();
                }
            }
            if card.is_creature() {
                let colors = card.colors();
                if colors & RED_OR_GREEN != 0 {
                    row.next_red_or_green_creature_free = 0;
                }
                row.next_free_creature_color_sets &= !row.matching_free_creature_sets(colors);
            }
            if !card.is_creature() {
                row.next_noncreature_artifact_affinity = 0;
            }
            if rows
                .iter()
                .all(|row| *row == PlayerTurnCastGrants::default())
            {
                self.state.turn_cast_grants = None;
            }
        }
    }
    /// Do not emit a second identical free announcement when a hand-only
    /// permission also qualifies this face. The first route keeps its index.
    pub(super) fn turn_or_filtered_free_cast_available(
        &self,
        player: Player,
        card: CardId,
        definition: Card,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        (object.zone == Zone::Hand
            && object.owner == player
            && object.is_card()
            && !definition.is_land()
            && self
                .player_cast_grants_view(player.index())
                .is_some_and(|grants| grants.free_hand_cast))
            || self.turn_free_creature_available(player, definition)
            || self.filtered_free_cast_available(player, definition)
    }

    pub(super) fn visit_turn_free_casts(
        &self,
        player: Player,
        card: CardId,
        sorcery: bool,
        free_hand_cast: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if object.is_token() {
            return false;
        }
        for face in object.cast_faces(player) {
            let Some(definition) = face.definition(object.card) else {
                continue;
            };
            if !self.turn_or_filtered_free_cast_available(player, card, definition) {
                continue;
            }
            let ordinary_origin = match object.zone {
                Zone::Hand => object.owner == player && object.is_card(),
                Zone::Exile => self.can_cast_exiled_face(player, card, face, definition),
                Zone::Library => self.can_cast_library_face(player, card, definition),
                Zone::Graveyard => self.has_graveyard_cast_face(player, card, face),
                _ => false,
            };
            let counter_cost =
                (object.zone == Zone::Graveyard && object.owner == player && object.is_card())
                    .then(|| definition.graveyard_counter_cost())
                    .flatten();
            for flash_surcharge in [false, true] {
                let ordinary_available = self.permitted_cast_available(
                    player,
                    card,
                    CastMethod::Free,
                    face,
                    sorcery,
                    flash_surcharge,
                );
                // The legacy hand loop emits the identical selected-face/surcharge
                // alternative with the same availability check, but only for a
                // nonland physical front. Do not discard a distinct back-face route.
                let legacy_hand_alternative =
                    object.zone == Zone::Hand && !object.card.is_land() && free_hand_cast;
                if ordinary_origin
                    && ordinary_available
                    && !legacy_hand_alternative
                    && emit(Action::AnnounceFree {
                        card,
                        face,
                        flash_surcharge,
                    })
                {
                    return true;
                }
                if let Some(amount) = counter_cost
                    && self.permitted_cast_with_origin_cost(
                        player,
                        card,
                        CastMethod::Free,
                        face,
                        sorcery,
                        flash_surcharge,
                        Some(amount),
                    )
                    && emit(Action::AnnounceFreeCounterGraveyard {
                        card,
                        face,
                        flash_surcharge,
                    })
                {
                    return true;
                }
                if self.permitted_free_additional_origin_cast(
                    player,
                    card,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(Action::AnnounceFreeGraveyardAdditionalCosts {
                    card,
                    face,
                    flash_surcharge,
                }) {
                    return true;
                }
                if player != self.state.active
                    || object.zone != Zone::Graveyard
                    || object.owner != player
                    || !ordinary_available
                {
                    continue;
                }
                for &id in &self.state.static_sources {
                    let provider = &self.state.objects[id as usize];
                    if provider.zone != Zone::Battlefield
                        || provider.controller != player
                        || !self.printed_abilities_available(id)
                        || !provider
                            .card
                            .static_fragments()
                            .any(|f| matches!(f, StaticAbilityFragment::GraveyardPermanentTypes))
                    {
                        continue;
                    }
                    // The permanent type belongs to the selected spell face, and the
                    // allowance belongs to this exact permission source incarnation.
                    let permission = self.object_ref(id);
                    let spent_types = self.spent_graveyard_types(permission);
                    let types =
                        self.spell_face_kinds_for(player, self.object_ref(card), definition)
                            & !spent_types;
                    for permanent_type in PermanentType::ALL {
                        if permanent_type == PermanentType::Land
                            || types & permanent_type.mask() == 0
                        {
                            continue;
                        }
                        if emit(Action::AnnounceFreeGraveyardPermanent {
                            card,
                            face,
                            flash_surcharge,
                            permission,
                            permanent_type,
                        }) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}
