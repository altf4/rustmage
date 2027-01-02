//! Frozen public event facts, recorded even before an observing permanent exists.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{CastFilter, CreatureCastQualifier, StaticAbilityFragment, TriggeredAbility};
use std::sync::Arc;

/// The previous actual turn's spell counts, limited to the supported thresholds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PreviousTurnCasts {
    #[default]
    NoPreviousTurn,
    NeitherPlayerCast,
    NonzeroWithAtMostOneEach,
    APlayerCastAtLeastTwo,
}

impl PreviousTurnCasts {
    pub(super) fn from_completed_turn(counts: [u64; 2]) -> Self {
        match counts {
            [0, 0] => Self::NeitherPlayerCast,
            [0..=1, 0..=1] => Self::NonzeroWithAtMostOneEach,
            _ => Self::APlayerCastAtLeastTwo,
        }
    }
}

/// Cumulative history. An arriving card need not still be in the graveyard.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct ZoneChangeTurnHistory {
    pub(super) creature_card_arrivals: [u64; 2],
    land_cards_entered_graveyard: [bool; 2],
    pub(super) artifact_permanent_arrivals: u64,
    pub(super) artifact_sacrifices: [bool; 2],
    pub(super) clue_sacrifices: [u64; 2],
    pub(super) permanent_put_into_graveyard: bool,
    pub(super) owned_permanent_graveyard_types: [u16; 2],
    pub(super) controlled_nontoken_creature_deaths: [u64; 2],
    pub(super) controlled_non_skeleton_creature_died: [bool; 2],
    pub(super) death_names: DeathNames,
    pub(super) artifact_entries: [u64; 2],
    pub(super) planeswalker_entered: [bool; 2],
    pub(super) removed_named_counters: [u128; 2],
    pub(super) graveyard_permanent_named_counters: u128,
}

/// Names borne by every creature that died so far. A single ordinary name
/// needs no allocation, and two disjoint names settle every future query.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum DeathNames {
    #[default]
    NoDeaths,
    One(&'static str),
    Several(Arc<[&'static str]>),
    NoCommonName,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DeathNames {
    pub(super) fn record(&mut self, name: &'static str) {
        use crate::card_names::same_name;
        match self {
            Self::NoDeaths if name.is_empty() => *self = Self::NoCommonName,
            Self::NoDeaths if !name.contains(" // ") => *self = Self::One(name),
            Self::NoDeaths => {
                *self = Self::from_names(name.split(" // ").filter(|part| !part.is_empty()))
            }
            Self::One(first) if !same_name(first, name) => *self = Self::NoCommonName,
            Self::Several(names) => {
                *self = Self::from_names(names.iter().copied().filter(|part| same_name(part, name)))
            }
            _ => {}
        }
    }

    fn from_names(mut names: impl Iterator<Item = &'static str>) -> Self {
        let Some(first) = names.next() else {
            return Self::NoCommonName;
        };
        let Some(second) = names.next() else {
            return Self::One(first);
        };
        Self::Several([first, second].into_iter().chain(names).collect())
    }

    pub(super) fn shared(&self) -> &[&'static str] {
        match self {
            Self::NoDeaths | Self::NoCommonName => &[],
            Self::One(name) => std::slice::from_ref(name),
            Self::Several(names) => names,
        }
    }

    pub(super) fn creature_not_named_died(&self, name: &str) -> bool {
        !matches!(self, Self::NoDeaths)
            && !self
                .shared()
                .iter()
                .any(|shared| crate::card_names::same_name(shared, name))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ZoneChangeTurnHistory {
    pub(super) fn record_battlefield_departure(
        &mut self,
        owner: Player,
        kinds: u16,
        destination: Zone,
    ) {
        if destination == Zone::Graveyard {
            self.permanent_put_into_graveyard = true;
            self.owned_permanent_graveyard_types[owner.index()] |= kinds;
        }
    }

    pub(super) fn record_artifact_entry(&mut self, controller: Player, amount: u64) {
        let count = &mut self.artifact_entries[controller.index()];
        *count = count
            .checked_add(amount)
            .capacity("artifact entry history exhausted");
    }

    pub(super) fn record_creature_card_arrival(&mut self, owner: Player) {
        let count = &mut self.creature_card_arrivals[owner.index()];
        *count = count
            .checked_add(1)
            .capacity("creature card arrival history exhausted");
    }

    pub(super) fn record_nontoken_death(&mut self, controller: Player) {
        let deaths = &mut self.controlled_nontoken_creature_deaths[controller.index()];
        *deaths = deaths
            .checked_add(1)
            .capacity("controlled nontoken death history exhausted");
    }

    pub(super) fn record_artifact_sacrifice(&mut self, payer: Player, clue: bool) {
        self.artifact_sacrifices[payer.index()] = true;
        if clue {
            let count = &mut self.clue_sacrifices[payer.index()];
            *count = count
                .checked_add(1)
                .capacity("Clue sacrifice history exhausted");
        }
    }

    pub(super) fn record_artifact_permanent_arrival(&mut self) {
        self.artifact_permanent_arrivals = self
            .artifact_permanent_arrivals
            .checked_add(1)
            .capacity("artifact permanent arrival history exhausted");
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct PlayerDamageTurn<'a> {
    pub(super) sources: &'a [ObjectRef],
    pub(super) received_noncombat: bool,
    pub(super) received_noncombat_amount: u128,
    pub(super) received_total: u128,
    pub(super) dealt_by_color: &'a [u128; 5],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PirateCombatDamage {
    #[default]
    None,
    One(ObjectRef),
    Two([ObjectRef; 2]),
    AtLeastThree,
}
impl PirateCombatDamage {
    fn record(&mut self, source: ObjectRef) {
        *self = match *self {
            Self::None => Self::One(source),
            Self::One(first) if first != source => Self::Two([first, source]),
            Self::Two(prior) if !prior.contains(&source) => Self::AtLeastThree,
            prior => prior,
        };
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TurnEventHistory {
    pub(super) previous_creature_entries: [PreviousCreatureEntries; 2],
    zone_changes: ZoneChangeTurnHistory,
    pub(super) damage_sources: [legality_work::Rows<ObjectRef>; 2],
    pub(super) damage_to_players: legality_work::Rows<PlayerDamageHistoryView>,
    pirate_combat_damage: Option<Box<[PirateCombatDamage; 2]>>,
    pub(super) noncombat_damage_received: [u128; 2],
    activated_permanents: legality_work::Rows<ObjectRef>,
    /// Only permanents with at least three committed loyalty activations.
    repeated_loyalty: legality_work::Rows<(ObjectRef, u64)>,
    /// Public names of completed casts, including spells that already left the stack.
    pub(super) cast_names: legality_work::Rows<(Player, &'static str)>,
    declared_blockers: legality_work::Rows<ObjectRef>,
    combat_blockers: legality_work::Rows<ObjectRef>,
    /// All this turn's declared pairs, including participants removed from combat.
    /// Only the suffix starting at combat_block_start belongs to the current combat.
    combat_block_pairs: legality_work::Rows<(ObjectRef, ObjectRef)>,
    combat_block_start: usize,
    pub(super) zombie_block_opponents: legality_work::Rows<ObjectRef>,
    plus_one_counter_recipients: [bool; 2],
    plus_one_counters_put_on_controlled_creatures: [u128; 2],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TurnEventHistory {
    pub(super) fn set_projected_cost_events(
        &mut self,
        zone_changes: ZoneChangeTurnHistory,
        plus_one_counter_recipients: [bool; 2],
    ) {
        self.zone_changes = zone_changes;
        self.plus_one_counter_recipients = plus_one_counter_recipients;
    }

    pub(super) fn normalize_inert_artifact_entries(
        before: Option<&Self>,
        after: &mut Option<Arc<Self>>,
    ) {
        let Some(history) = after else {
            return;
        };
        Arc::make_mut(history).zone_changes.artifact_entries =
            before.map_or([0; 2], |history| history.zone_changes.artifact_entries);
        if before.is_none() && **history == Self::default() {
            *after = None;
        }
    }

    pub(super) fn owned_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match &self.zone_changes.death_names {
                DeathNames::Several(names) => std::mem::size_of_val(names.as_ref()),
                _ => 0,
            }
            + self
                .damage_sources
                .iter()
                .map(|rows| std::mem::size_of_val(rows.as_slice()))
                .sum::<usize>()
            + std::mem::size_of_val(self.damage_to_players.as_slice())
            + self
                .pirate_combat_damage
                .as_deref()
                .map_or(0, std::mem::size_of_val)
            + std::mem::size_of_val(self.activated_permanents.as_slice())
            + std::mem::size_of_val(self.repeated_loyalty.as_slice())
            + std::mem::size_of_val(self.cast_names.as_slice())
            + std::mem::size_of_val(self.declared_blockers.as_slice())
            + std::mem::size_of_val(self.combat_blockers.as_slice())
            + std::mem::size_of_val(self.combat_block_pairs.as_slice())
            + std::mem::size_of_val(self.zombie_block_opponents.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn opponent_cast_spell_with_any_color(
        &self,
        player: Player,
        colors: &[crate::cards::ChoiceColor],
    ) -> bool {
        let cast = self.state.players[player.other().index()]
            .turn_facts
            .cast_spell_colors;
        colors.iter().any(|color| cast & (1 << color.index()) != 0)
    }

    pub(super) fn turn_event_history_mut(&mut self) -> &mut TurnEventHistory {
        Arc::make_mut(
            self.state
                .turn_event_history
                .get_or_insert_with(Default::default),
        )
    }

    pub(super) fn zone_change_turn_history(&self) -> ZoneChangeTurnHistory {
        self.state
            .turn_event_history
            .as_ref()
            .map_or(ZoneChangeTurnHistory::default(), |history| {
                history.zone_changes.clone()
            })
    }

    pub(super) fn land_cards_entered_graveyard_this_turn(&self) -> [bool; 2] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or([false; 2], |history| {
                history.zone_changes.land_cards_entered_graveyard
            })
    }

    pub(super) fn record_land_card_graveyard_arrivals(&mut self, owners: [bool; 2]) {
        self.turn_event_history_mut()
            .zone_changes
            .land_cards_entered_graveyard = owners;
    }

    pub(super) fn record_artifact_sacrifice(&mut self, payer: Player, clue: bool) {
        if clue || !self.zone_change_turn_history().artifact_sacrifices[payer.index()] {
            self.turn_event_history_mut()
                .zone_changes
                .record_artifact_sacrifice(payer, clue);
        }
    }

    pub(super) fn record_named_counter_removal(&mut self, controller: Player, kinds: u128) {
        if kinds != 0
            && self.zone_change_turn_history().removed_named_counters[controller.index()] & kinds
                != kinds
        {
            self.turn_event_history_mut()
                .zone_changes
                .removed_named_counters[controller.index()] |= kinds;
        }
    }

    pub(super) fn record_nontoken_death(&mut self, controller: Player) {
        self.turn_event_history_mut()
            .zone_changes
            .record_nontoken_death(controller);
    }

    pub(super) fn record_graveyard_arrival(&mut self, id: CardId, before: &ObjectView) {
        let card = &self.state.objects[id as usize];
        let owner = card.owner;
        let creature_card =
            before.zone != Zone::Graveyard && card.is_card() && self.is_creature(id);
        let permanent = before.zone == Zone::Battlefield;
        let artifact_permanent = permanent && before.kinds & 16 != 0;
        if creature_card || permanent {
            let history = &mut self.turn_event_history_mut().zone_changes;
            if permanent {
                history.record_battlefield_departure(owner, before.kinds, Zone::Graveyard);
                if before.is_creature() {
                    history.death_names.record(before.name());
                }
                history.graveyard_permanent_named_counters |=
                    CounterAmounts::from(&before.counters).named_mask();
                let non_skeleton_death =
                    &mut history.controlled_non_skeleton_creature_died[before.controller.index()];
                if !*non_skeleton_death && before.is_creature() {
                    *non_skeleton_death = !before.has_subtype("Skeleton");
                }
            }
            if creature_card {
                history.record_creature_card_arrival(owner);
            }
            if artifact_permanent {
                history.record_artifact_permanent_arrival();
            }
        }
    }

    pub(super) fn plus_one_counter_recipients(&self) -> [bool; 2] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or([false; 2], |history| history.plus_one_counter_recipients)
    }

    pub(super) fn record_plus_one_counter_recipient(&mut self, player: Player) {
        if !self.plus_one_counter_recipients()[player.index()] {
            self.turn_event_history_mut().plus_one_counter_recipients[player.index()] = true;
        }
    }

    pub(super) fn plus_one_counters_put_on_controlled_creatures(&self, player: Player) -> u128 {
        self.state.turn_event_history.as_ref().map_or(0, |history| {
            history.plus_one_counters_put_on_controlled_creatures[player.index()]
        })
    }

    pub(super) fn record_plus_one_counters_put_on_controlled_creature(
        &mut self,
        player: Player,
        amount: u64,
    ) {
        let total = &mut self
            .turn_event_history_mut()
            .plus_one_counters_put_on_controlled_creatures[player.index()];
        *total = total
            .checked_add(u128::from(amount))
            .capacity("controlled creature counter placement total exhausted");
    }

    pub(super) fn record_repeated_loyalty_use(&mut self, source: ObjectRef) {
        let rows = &mut self.turn_event_history_mut().repeated_loyalty;
        match rows.search_ordered_key(&source, |row| row.0) {
            Ok(index) => {
                rows[index].1 = rows[index]
                    .1
                    .checked_add(1)
                    .capacity("loyalty use count exhausted");
            }
            Err(index) => rows.insert(index, (source, 3)),
        }
    }

    pub(super) fn repeated_loyalty_uses(&self, source: ObjectRef) -> u64 {
        self.state
            .turn_event_history
            .as_ref()
            .and_then(|history| {
                let rows = &history.repeated_loyalty;
                rows.search_ordered_key(&source, |row| row.0)
                    .ok()
                    .map(|index| rows[index].1)
            })
            .or_rollback("repeated loyalty count missing for incarnation")
    }

    pub(super) fn record_permanent_activation(&mut self, object: ObjectRef) {
        if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
            return;
        }
        let position = self
            .state
            .turn_event_history
            .as_ref()
            .map_or(Err(0), |history| {
                history.activated_permanents.binary_search(&object)
            });
        if let Err(position) = position {
            self.turn_event_history_mut()
                .activated_permanents
                .insert(position, object);
        }
    }

    pub(super) fn permanent_activated_this_turn(&self, object: ObjectRef) -> bool {
        self.state
            .turn_event_history
            .as_ref()
            .is_some_and(|history| {
                ability_evaluation::activated(self, object, &history.activated_permanents)
            })
    }

    pub(super) fn record_declared_blockers(&mut self, blockers: &[CardId]) {
        if blockers.is_empty() {
            return;
        }
        // A player can submit blockers in any order. Inserting them into
        // the middle one at a time can move the entire history per blocker.
        let mut announced: Vec<_> = blockers.iter().map(|&id| self.object_ref(id)).collect();
        linear::order(&mut announced, |&object| linear::identity(Some(object)));
        announced.dedup();
        let pairs: Vec<_> = self
            .state
            .selected_blocks
            .iter()
            .map(|&(blocker, attacker)| (self.object_ref(blocker), self.object_ref(attacker)))
            .collect();
        let history = self.turn_event_history_mut();
        history.combat_block_start = history.combat_block_pairs.len();
        if history.combat_block_pairs.is_empty() {
            history.combat_block_pairs = pairs.into();
        } else {
            history.combat_block_pairs.extend(pairs);
        }
        history.declared_blockers.extend(announced.iter().copied());
        linear::order(&mut history.declared_blockers, |&object| {
            linear::identity(Some(object))
        });
        history.declared_blockers.dedup();
        history.combat_blockers = announced.into();
    }

    pub(super) fn declared_block_this_combat(&self, object: ObjectRef) -> bool {
        self.state
            .turn_event_history
            .as_ref()
            .is_some_and(|history| {
                ability_evaluation::blocked_this_combat(self, object, &history.combat_blockers)
            })
    }

    pub(super) fn finish_declared_block_combat(&mut self) {
        if let Some(history) = &mut self.state.turn_event_history
            && !history.combat_blockers.is_empty()
        {
            let history = Arc::make_mut(history);
            history.combat_blockers.clear();
            history.combat_block_start = history.combat_block_pairs.len();
        }
    }

    pub(super) fn declared_block_pairs_this_turn(&self) -> &[(ObjectRef, ObjectRef)] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or(&[], |history| history.combat_block_pairs.as_slice())
    }

    pub(super) fn creatures_blocked_by_this_turn(
        &self,
        blockers: impl IntoIterator<Item = ObjectRef>,
    ) -> Vec<CardId> {
        let mut declared = linear::IdSet::default();
        for blocker in blockers {
            declared.insert(linear::identity(Some(blocker)));
        }
        if declared.len() == 0 {
            return Vec::new();
        }
        let pairs = self.declared_block_pairs_this_turn();
        legality_work::relation_reads(pairs.len());
        ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            let mut seen = linear::IdSet::default();
            pairs
                .iter()
                .filter_map(|&(blocker, attacker)| {
                    (declared.contains(linear::identity(Some(blocker)))
                        && self.on_battlefield(attacker.card)
                        && self.object_ref(attacker.card) == attacker
                        && seen.insert(attacker.card)
                        && query.kinds(attacker.card) & crate::cards::CREATURE_KIND != 0)
                        .then_some(attacker.card)
                })
                .collect()
        })
    }

    pub(super) fn grant_trample_to_creatures_blocked_by_target(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        // The spell may already have destroyed the blocker, so read the original
        // exact target rather than looking for that card among the live blockers.
        let Some(blocker) = item.targets.first().and_then(|target| target.object) else {
            return;
        };
        let Some(history) = &self.state.turn_event_history else {
            return;
        };
        let recipients: Vec<_> = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            let pairs = &history.combat_block_pairs[history.combat_block_start..];
            legality_work::relation_reads(pairs.len());
            pairs
                .iter()
                .filter_map(|&(prior, attacker)| {
                    (prior == blocker
                        && self.on_battlefield(attacker.card)
                        && self.object_ref(attacker.card) == attacker
                        && query.kinds(attacker.card) & crate::cards::CREATURE_KIND != 0)
                        .then_some(attacker.card)
                })
                .collect()
        });
        self.grant_keyword_effects(&recipients, source.object, Keywords::TRAMPLE);
    }

    pub(super) fn record_zombie_block_opponents(&mut self) {
        if self.state.selected_blocks.is_empty() {
            return;
        }
        let opponents = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            let mut zombies = linear::IdMap::default();
            let mut is_zombie = |id: CardId| {
                let key = u128::from(id);
                zombies.get(key).copied().unwrap_or_else(|| {
                    let matches = query.subtypes(id).has(query.definition(id), "Zombie");
                    *zombies.entry(key) = matches;
                    matches
                })
            };
            let mut opponents = Vec::new();
            for &(blocker, attacker) in &self.state.selected_blocks {
                if is_zombie(blocker) {
                    opponents.push(query.object_ref(attacker));
                }
                if is_zombie(attacker) {
                    opponents.push(query.object_ref(blocker));
                }
            }
            opponents
        });
        if !opponents.is_empty() {
            let rows = &mut self.turn_event_history_mut().zombie_block_opponents;
            rows.extend(opponents);
            linear::order(rows, |&object| linear::identity(Some(object)));
            rows.dedup();
        }
    }

    pub(super) fn has_zombie_block_opponent_this_turn(&self, object: ObjectRef) -> bool {
        self.state
            .turn_event_history
            .as_ref()
            .is_some_and(|history| {
                ability_evaluation::zombie_block_opponent(
                    self,
                    object,
                    &history.zombie_block_opponents,
                )
            })
    }

    pub(super) fn declared_blockers_this_turn(&self) -> &[ObjectRef] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or(&[], |history| history.declared_blockers.as_slice())
    }

    pub(super) fn permanent_attacked_or_blocked_this_turn(&self, object: ObjectRef) -> bool {
        ability_evaluation::attacked(self, object) || self.permanent_blocked_this_turn(object)
    }

    pub(super) fn permanent_blocked_this_turn(&self, object: ObjectRef) -> bool {
        self.state
            .turn_event_history
            .as_ref()
            .is_some_and(|history| {
                ability_evaluation::blocked(self, object, &history.declared_blockers)
            })
    }

    pub(super) fn damage_to_players_this_turn(&self) -> &[PlayerDamageHistoryView] {
        self.state
            .turn_event_history
            .as_ref()
            .map_or(&[], |history| history.damage_to_players.as_slice())
    }

    pub(super) fn damage_to_player_this_turn(&self, source: ObjectRef, player: Player) -> u128 {
        let rows = self.damage_to_players_this_turn();
        rows.binary_search_by_key(&(source, player), |row| (row.source, row.recipient))
            .map_or(0, |index| rows[index].amount)
    }

    pub(super) fn combat_damage_from_three_pirates(&self, player: Player) -> bool {
        self.state
            .turn_event_history
            .as_ref()
            .is_some_and(|history| {
                history
                    .pirate_combat_damage
                    .as_ref()
                    .is_some_and(|recipients| {
                        recipients[player.index()] == PirateCombatDamage::AtLeastThree
                    })
            })
    }

    pub(super) fn record_damage_this_turn(&mut self, event: &DamageEvent) {
        let source = event.source;
        let controller = source.controller.index();
        let position = self
            .state
            .turn_event_history
            .as_ref()
            .map_or(Err(0), |history| {
                history.damage_sources[controller].binary_search(&source.reference)
            });
        let recipient = match event.target {
            Target::Player(player) if source.facts.battlefield || !event.combat => Some(player),
            _ => None,
        };
        if position.is_ok() && recipient.is_none() {
            return;
        }
        let history = self.turn_event_history_mut();
        if let Err(position) = position {
            history.damage_sources[controller].insert(position, source.reference);
        }
        if let Some(recipient) = recipient {
            let amount = event.amount.unsigned_abs();
            if source.facts.battlefield {
                event_counter_core::add_player_damage(
                    &mut history.damage_to_players,
                    source.reference,
                    recipient,
                    amount,
                );
            }
            if event.combat
                && source.facts.battlefield
                && source
                    .facts
                    .granted_subtypes
                    .has(source.facts.card, "Pirate")
            {
                history
                    .pirate_combat_damage
                    .get_or_insert_with(Default::default)[recipient.index()]
                .record(source.reference);
            }
            if !event.combat {
                let receipt = &mut history.noncombat_damage_received[recipient.index()];
                *receipt = receipt
                    .checked_add(amount)
                    .capacity("noncombat damage total exhausted");
            }
        }
    }

    pub(super) fn damage_turn_facts(&self, player: Player) -> PlayerDamageTurn<'_> {
        let seat = player.index();
        let state = &self.state.players[seat];
        let history = self.state.turn_event_history.as_deref();
        let received_noncombat_amount =
            history.map_or(0, |history| history.noncombat_damage_received[seat]);
        PlayerDamageTurn {
            sources: history.map_or(&[], |history| history.damage_sources[seat].as_slice()),
            received_noncombat: received_noncombat_amount != 0,
            received_noncombat_amount,
            received_total: state.damage_received_this_turn,
            dealt_by_color: &state.noncombat_damage_dealt_by_color_this_turn,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TurnFactsView {
    /// A permanent actually left under this player's pre-event control.
    #[serde(skip_serializing_if = "is_false")]
    pub permanent_left_battlefield: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub permanent_returned_to_your_hand: bool,
    pub artifact_entered: bool,
    pub hero_entered: bool,
    pub hero_attacked: bool,
    /// Counts begun combat phases, capped at two.
    #[serde(skip_serializing_if = "is_zero")]
    pub combat_phases_started: u8,
    /// Counts begun main phases, capped after the second.
    #[serde(skip_serializing_if = "is_zero")]
    pub main_phases_started: u8,
    #[serde(skip_serializing_if = "is_zero_kinds")]
    pub cast_card_kinds: u16,
    /// This player completed a historic spell cast during the current turn.
    #[serde(skip_serializing_if = "is_false")]
    pub historic_spell_cast: bool,
    /// Card types of noncreature spells at the time they were cast this turn.
    #[serde(skip_serializing_if = "is_zero_kinds")]
    pub noncreature_spell_kinds: u16,
    /// Union of the effective colors of spells this player finished casting.
    #[serde(skip_serializing_if = "is_zero")]
    pub cast_spell_colors: u8,
    /// Human and legendary creature casts, each capped at two.
    #[serde(skip_serializing_if = "no_qualified_creature_casts")]
    pub qualified_creature_casts: [u8; 2],
    /// Committed casts of flying non-Lemur creature spells, capped at two.
    #[serde(skip_serializing_if = "is_zero")]
    pub flying_non_lemur_creature_casts: u8,
    /// Committed kicked casts this turn, capped after the second.
    #[serde(skip_serializing_if = "is_zero")]
    pub kicked_casts: u8,
    /// Actual committed activation history, retained even before a provider enters.
    #[serde(skip_serializing_if = "is_false")]
    pub exhaust_activated_this_turn: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub artifact_activated_this_turn: bool,
    /// A nonempty coin-flip batch has taken place for this player this turn.
    #[serde(skip_serializing_if = "is_false")]
    pub coin_flipped_this_turn: bool,
    /// This player completed an Investigate action, regardless of its token result.
    #[serde(skip_serializing_if = "is_false")]
    pub investigated: bool,
    /// Actual spells or land plays outside this player's hand.
    #[serde(skip_serializing_if = "is_false")]
    pub played_from_outside_own_hand: bool,
    /// This player cast a card or played a land card from exile.
    #[serde(skip_serializing_if = "is_false")]
    pub played_card_from_exile: bool,
    /// A committed spell, excluding lands and special actions, from this player's hand.
    #[serde(skip_serializing_if = "is_false")]
    pub cast_spell_from_own_hand: bool,
    /// Actual stack mana value, including the chosen face and X.
    #[serde(skip_serializing_if = "is_false")]
    pub cast_mana_value_at_least_four: bool,
    /// A face-down permanent entered under this player's control or they turned one face up.
    #[serde(skip_serializing_if = "is_false")]
    pub face_down_entry_or_turn_up: bool,
    /// An exact face-down object entered as a creature under this player's control.
    #[serde(skip_serializing_if = "is_false")]
    pub face_down_creature_entered: bool,
    /// Bending completed this turn, in air, earth, fire, water bit order.
    #[serde(skip_serializing_if = "is_zero")]
    pub bent_elements: u8,
}

fn no_qualified_creature_casts(counts: &[u8; 2]) -> bool {
    *counts == [0; 2]
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TurnFactsView {
    pub(super) fn qualified_creature_cast_count(self, qualifier: CreatureCastQualifier) -> u8 {
        match qualifier {
            CreatureCastQualifier::FlyingNonLemur => self.flying_non_lemur_creature_casts,
            _ => self.qualified_creature_casts[qualifier.index()],
        }
    }

    pub(super) fn record_qualified_creature_cast(
        &mut self,
        card: Card,
        traits: programs::SpellCastTraits,
    ) {
        for qualifier in CreatureCastQualifier::ALL {
            let count = match qualifier {
                CreatureCastQualifier::FlyingNonLemur => &mut self.flying_non_lemur_creature_casts,
                _ => &mut self.qualified_creature_casts[qualifier.index()],
            };
            if *count < 2 && traits.matches_qualifier(qualifier, card) {
                *count += 1;
            }
        }
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_zero(value: &u8) -> bool {
    *value == 0
}

fn is_zero_kinds(value: &u16) -> bool {
    *value == 0
}

/// Frozen at declaration, before any per-attacker triggered-ability callbacks.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub(super) struct AttackPowerEvent {
    pub previous_maximum: Option<i128>,
    pub total: i128,
    pub greatest_attacker: Option<i128>,
}

/// Keep the immutable face and the uncommon effective subtype overrides.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CreatureTypeCast {
    object: ObjectRef,
    controller: Player,
    card: Card,
    subtypes: Option<Box<GrantedSubtypes>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn creature_type_cast_bytes(rows: &Option<SharedVec<CreatureTypeCast>>) -> usize {
    rows.as_ref().map_or(0, |rows| {
        rows.len() * std::mem::size_of::<CreatureTypeCast>()
            + rows.iter().filter(|row| row.subtypes.is_some()).count()
                * std::mem::size_of::<GrantedSubtypes>()
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn is_first_other_creature_type_cast(
        &self,
        caster: Player,
        source: ObjectRef,
        subtype: &str,
        spell: Card,
        spell_subtypes: GrantedSubtypes,
    ) -> bool {
        spell_subtypes.has(spell, subtype)
            && !self
                .state
                .creature_type_casts
                .iter()
                .flat_map(|casts| casts.iter())
                .any(|cast| {
                    cast.controller == caster
                    // Spell-to-permanent entry advances this physical object's
                    // generation exactly once. Blink/recast has a new source.
                    && !(cast.object.card == source.card
                        && cast.object.generation.checked_add(1) == Some(source.generation))
                    && cast.subtypes.as_deref().copied().unwrap_or_default().has(cast.card, subtype)
                })
    }

    pub(super) fn spells_cast_with_creature_type(&self, player: Player, subtype: &str) -> u64 {
        self.state
            .creature_type_casts
            .iter()
            .flat_map(|casts| casts.iter())
            .filter(|cast| {
                cast.controller == player
                    && cast
                        .subtypes
                        .as_deref()
                        .copied()
                        .unwrap_or_default()
                        .has(cast.card, subtype)
            })
            .count() as u64
    }

    pub(super) fn record_creature_type_cast(
        &mut self,
        event: &CastPaymentEvent,
        kinds: u16,
        subtypes: GrantedSubtypes,
    ) {
        // Only creatures and kindred spells can have a creature type.
        if kinds & (1 | 128) != 0 {
            self.state
                .creature_type_casts
                .get_or_insert_default()
                .push(CreatureTypeCast {
                    object: event.object,
                    controller: event.controller,
                    card: event.card,
                    subtypes: (subtypes != GrantedSubtypes::default()).then(|| Box::new(subtypes)),
                });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn guard_uses_facts(guard: StepGuard) -> bool {
    matches!(
        guard,
        StepGuard::PermanentLeftBattlefieldThisTurn
            | StepGuard::ArtifactEnteredThisTurn
            | StepGuard::EquipmentOrSpacecraftEnteredThisTurn
            | StepGuard::HeroEnteredOrAttackedThisTurn
            | StepGuard::PlayedFromOutsideOwnHandThisTurn
            | StepGuard::NoCardPlayedFromExileThisTurn
            | StepGuard::CastNoncreatureSpellThisTurn
            | StepGuard::NoSpellCastFromOwnHandThisTurn
            | StepGuard::CastManaValueAtLeastFourThisTurn
            | StepGuard::FirstCombatPhase
            | StepGuard::SecondMainPhase
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn condition_uses_facts(condition: TriggerCondition) -> bool {
    condition
        .clauses()
        .take_while(|c| !matches!(c, TriggerCondition::CopiedTemplate(_)))
        .any(|clause| match clause {
            TriggerCondition::SpellCast {
                filter: CastFilter::FirstQualifiedCreature(_) | CastFilter::FirstKicked,
                ..
            }
            | TriggerCondition::BendsYou
            | TriggerCondition::FirstInvestigateThisTurn => true,
            TriggerCondition::When { guard, .. }
            | TriggerCondition::InterveningIf { guard, .. } => guard_uses_facts(guard),
            _ => false,
        })
}
fn trigger_uses_facts(ability: &TriggeredAbility) -> bool {
    condition_uses_facts(ability.condition)
        || ability.program.iter().any(|i| {
            matches!(
                i,
                Instruction::Draw(_, AmountValue::CastCardTypeCount)
                    | Instruction::SkipIfFaceDownEntryOrTurnUp(_)
            )
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn land_entered_after_another_this_turn(&self, player: Player) -> bool {
        self.state.players[player.index()].lands_entered_this_turn >= 2
    }

    pub(super) fn record_entry_turn_facts(&mut self, events: &[ZoneChange]) {
        if !events
            .iter()
            .any(|e| e.moved && e.destination == Zone::Battlefield)
        {
            return;
        }
        // Every simultaneous newcomer/provider/attachment is installed already.
        self.refresh_controllers();
        let mut facts = [TurnFactsView::default(); 2];
        let mut entered_types = [subtypes::CreatureTypeSet::default(); 2];
        let mut artifact_entries = [0u64; 2];
        let mut planeswalker_entered = [false; 2];
        for event in events {
            if !event.moved
                || event.destination != Zone::Battlefield
                || self.object_ref(event.after.card) != event.after
                || !self.on_battlefield(event.after.card)
            {
                continue;
            }
            let id = event.after.card;
            let object = &self.state.objects[id as usize];
            let controller = object.controller;
            let subtypes = self.granted_subtypes(id);
            let zombie = subtypes.has(object.card, "Zombie");
            let kinds = self.current_kinds(id);
            planeswalker_entered[controller.index()] |=
                kinds & crate::cards::PLANESWALKER_KIND != 0;
            let (creature_types, entered_creature_types) = if kinds & (1 | 128) != 0 {
                entry_history::EntryCreatureTypes::capture(object.card, subtypes)
            } else {
                Default::default()
            };
            facts[controller.index()].hero_entered |= subtypes.has(object.card, "Hero");
            // Registration predates the full simultaneous entry. Freeze the
            // actual controller now that continuous control has settled.
            if let Some(entry) = self
                .state
                .entered_this_turn
                .as_mut()
                .and_then(|rows| rows.iter_mut().find(|entry| entry.object == event.after))
            {
                entry.controller = controller;
                entry.zombie = zombie;
                entry.creature_types = creature_types;
                entry.equipment_or_spacecraft = subtypes.has(object.card, "Equipment")
                    || subtypes.has(object.card, "Spacecraft");
            }
            let face_down = self.is_face_down(event.after);
            facts[controller.index()].face_down_entry_or_turn_up |= face_down;
            facts[controller.index()].face_down_creature_entered |= face_down && kinds & 1 != 0;
            entered_types[controller.index()].union(entered_creature_types);
            if kinds & 16 != 0 {
                facts[controller.index()].artifact_entered = true;
                artifact_entries[controller.index()] += 1;
            }
            if kinds & 2 != 0 {
                let count = &mut self.state.players[controller.index()].lands_entered_this_turn;
                *count = count
                    .checked_add(1)
                    .capacity("land entry history exhausted");
            }
        }
        if entered_types.iter().any(|types| !types.is_empty()) {
            let history = std::sync::Arc::make_mut(
                self.state
                    .entered_creature_types
                    .get_or_insert_with(Default::default),
            );
            for (record, new) in history.iter_mut().zip(entered_types) {
                record.union(new);
            }
        }
        for controller in [Player::P0, Player::P1] {
            let seat = controller.index();
            let count = artifact_entries[seat];
            if count != 0 || planeswalker_entered[seat] {
                let history = &mut self.turn_event_history_mut().zone_changes;
                if count != 0 {
                    history.record_artifact_entry(controller, count);
                }
                history.planeswalker_entered[seat] |= planeswalker_entered[seat];
            }
        }
        for (player, event) in self.state.players.iter_mut().zip(facts) {
            player.turn_facts.artifact_entered |= event.artifact_entered;
            player.turn_facts.hero_entered |= event.hero_entered;
            player.turn_facts.face_down_entry_or_turn_up |= event.face_down_entry_or_turn_up;
            player.turn_facts.face_down_creature_entered |= event.face_down_creature_entered;
        }
    }
    pub(super) fn subtype_entered_under_control(&self, player: Player, types: &[&str]) -> bool {
        self.state
            .entered_creature_types
            .as_ref()
            .is_some_and(|rows| {
                types
                    .iter()
                    .any(|subtype| rows[player.index()].contains(subtype))
            })
    }
    pub(super) fn record_attack_turn_facts(
        &mut self,
        actor: Player,
        declared: &[AttackDeclaration],
    ) -> AttackPowerEvent {
        let mut total = 0i128;
        let mut greatest_attacker: Option<i128> = None;
        ability_evaluation::during_visit(self, || {
            let query =
                std::cell::LazyCell::new(|| self.characteristic_query().with_contributor_index());
            for attack in declared
                .iter()
                .filter(|attack| self.is_creature(attack.card))
            {
                let power = query.stats(attack.card).power;
                total = total
                    .checked_add(power)
                    .capacity("declared attack power representation exhausted");
                greatest_attacker =
                    Some(greatest_attacker.map_or(power, |greatest| greatest.max(power)));
            }
        });
        let previous_maximum =
            self.state.players[actor.index()].greatest_declared_attack_power_this_turn;
        if !declared.is_empty() {
            self.state.players[actor.index()].greatest_declared_attack_power_this_turn =
                Some(previous_maximum.map_or(total, |prior| prior.max(total)));
        }
        self.record_declared_attack_history(actor, declared);
        // CR508.1f/k/m: inspect characteristics at the actual attack event, after taps.
        let hero = declared.iter().any(|attack| {
            self.on_battlefield(attack.card)
                && self.state.objects[attack.card as usize].controller == actor
                && self.state.attackers.iter().any(|a| a.card == attack.card)
                && self.has_subtype(attack.card, "Hero")
        });
        self.state.players[actor.index()].turn_facts.hero_attacked |= hero;
        AttackPowerEvent {
            previous_maximum,
            total,
            greatest_attacker,
        }
    }
    // Check only public permanents, during the observation's existing object pass.
    // Suppression does not hide a publicly known definition.
    pub(super) fn observes_turn_facts(&self, id: CardId, card: Card) -> bool {
        self.has_trigger(id, trigger_uses_facts)
            || card.static_fragments().any(|fragment| match fragment {
                StaticAbilityFragment::CannotBeBlockedAfterHistoricCast => true,
                StaticAbilityFragment::KeywordGrant(grant)
                | StaticAbilityFragment::StaticRuleGrant(grant) => {
                    grant.condition == Some(StatValue::ArtifactEnteredThisTurn)
                }
                StaticAbilityFragment::CostReduction(rule) => {
                    matches!(
                        rule.filter,
                        CastFilter::FirstQualifiedCreature(_) | CastFilter::FirstKicked
                    )
                }
                _ => false,
            })
    }

    // Old queued packets keep the facts visible after their source leaves or changes controller.
    pub(super) fn turn_facts_public(&self) -> bool {
        self.state.players.iter().any(|p| {
            p.turn_facts.exhaust_activated_this_turn
                || p.turn_facts.artifact_activated_this_turn
                || p.turn_facts.coin_flipped_this_turn
                || p.turn_facts.bent_elements != 0
        }) || self
            .state
            .stack
            .iter()
            .chain(&self.state.pending_triggers)
            .chain(&self.state.ordering_triggers)
            .chain(self.state.resolving.iter().map(|r| &r.item))
            .chain(self.state.announcing.iter().map(|a| &a.item))
            .any(|item| match item.kind {
                StackKind::TriggeredAbility { ability } => item
                    .trigger_definition()
                    .triggers()
                    .get(usize::from(ability))
                    .is_some_and(trigger_uses_facts),
                _ => false,
            })
    }
}
