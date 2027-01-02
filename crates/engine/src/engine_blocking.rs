//! Pairwise evasion and incremental blocker declarations.
use super::*;
use crate::cards::StaticAbilityFragment;
use combat_restrictions::BlockTaxes;

// New bundles beyond this width must wait for an earlier bundle to finish.
// This is independent of total army size. Each slot is one actual blocker.
pub(super) const OPEN_SLOTS: usize = 6;
const PAIR_PROBES: usize = 192;

/// Index the picked pairs once per menu or declaration proof. The owned
/// declaration remains the original ordered pair list.
#[derive(Default)]
pub(super) struct BlockSelections {
    counts: linear::IdMap<usize>,
    pairs: linear::IdSet,
}
impl BlockSelections {
    fn pair(blocker: CardId, attacker: CardId) -> u128 {
        (u128::from(blocker) << CardId::BITS) | u128::from(attacker)
    }
    pub(super) fn from_pairs(pairs: &[(CardId, CardId)]) -> Self {
        let mut selection = Self::default();
        for &(blocker, attacker) in pairs {
            *selection.counts.entry(u128::from(blocker)) += 1;
            selection.pairs.insert(Self::pair(blocker, attacker));
        }
        selection
    }
    pub(super) fn distinct_count(&self) -> usize {
        self.counts.values().len()
    }
    pub(super) fn used(&self, blocker: CardId) -> usize {
        self.counts
            .get(u128::from(blocker))
            .copied()
            .unwrap_or_default()
    }
    pub(super) fn contains(&self, blocker: CardId, attacker: CardId) -> bool {
        self.pairs.contains(Self::pair(blocker, attacker))
    }
}

#[derive(Clone, Copy)]
pub(super) struct BlockPrefix<'a> {
    pub pairs: &'a [(CardId, CardId)],
    pub selected: &'a BlockSelections,
    pub taxes: &'a BlockTaxes,
    pub cost: u32,
}

#[derive(Clone, Copy)]
struct BlockCandidate {
    id: CardId,
    capacity: usize,
    cost: usize,
}

/// Match the open menace slots using a fixed table. A creature may fill
/// at most one slot for any single attacker. Each extra slot can cover a
/// different attacker, without charging twice for that creature.
fn cover_block_slots(
    slots: &[CardId],
    available: &[BlockCandidate],
    can_block: impl Fn(CardId, CardId) -> bool,
) -> Option<usize> {
    if slots.len() > OPEN_SLOTS
        || slots.len()
            > available
                .iter()
                .map(|b| b.capacity.min(slots.len()))
                .sum::<usize>()
    {
        return None;
    }
    if slots.is_empty() {
        return Some(0);
    }
    let n = available.len().min(PAIR_PROBES / slots.len());
    if let Some(first) = available.first()
        && available
            .iter()
            .all(|b| b.capacity == 1 && b.cost == first.cost)
    {
        // Hall's condition is cheaper for uniform, capacity-one choices.
        let mut count = [0usize; 1 << OPEN_SLOTS];
        for candidate in &available[..n] {
            let mut mask = 0;
            for (slot, &attacker) in slots.iter().enumerate() {
                if can_block(candidate.id, attacker) {
                    mask |= 1 << slot;
                }
            }
            count[mask] += 1;
        }
        let size = 1 << slots.len();
        for bit in 0..slots.len() {
            for mask in 0..size {
                if mask & (1 << bit) != 0 {
                    count[mask] += count[mask ^ (1 << bit)];
                }
            }
        }
        return (n < available.len()
            || (1..size).all(|mask| n - count[size - 1 - mask] >= mask.count_ones() as usize))
        .then_some(
            first
                .cost
                .checked_mul(slots.len())
                .capacity("block tax exhausted"),
        );
    }

    let size = 1usize << slots.len();
    let mut best = [usize::MAX; 1 << OPEN_SLOTS];
    best[0] = 0;
    // Which slots share an attacker is independent of the blocker. Build
    // this table once, after the six-slot bound above.
    let mut conflicts = [0usize; OPEN_SLOTS];
    for (i, &attacker) in slots.iter().enumerate() {
        for (j, &other) in legality_work::rows(&slots[..i]).iter().enumerate() {
            if attacker == other {
                conflicts[i] |= 1 << j;
            }
        }
    }
    for candidate in &available[..n] {
        let mut eligible = 0usize;
        for (i, &attacker) in slots.iter().enumerate() {
            if can_block(candidate.id, attacker) {
                eligible |= 1 << i;
            }
        }
        if eligible == 0 {
            continue;
        }
        // Only the open slots participate (at most six). Each choice spends
        // this blocker once and covers at most one slot of each attacker.
        let mut choices = [0usize; 1 << OPEN_SLOTS];
        let mut count = 0;
        let mut mask = eligible;
        while mask != 0 {
            if mask.count_ones() as usize <= candidate.capacity
                && (0..slots.len()).all(|i| mask & (1 << i) == 0 || mask & conflicts[i] == 0)
            {
                choices[count] = mask;
                count += 1;
            }
            mask = (mask - 1) & eligible;
        }
        legality_work::charge(size * count);
        for occupied in (0..size).rev() {
            if best[occupied] == usize::MAX {
                continue;
            }
            let cost = best[occupied]
                .checked_add(candidate.cost)
                .capacity("block tax exhausted");
            for &choice in &choices[..count] {
                if occupied & choice == 0 {
                    let next = occupied | choice;
                    best[next] = best[next].min(cost);
                }
            }
        }
    }
    // The rest of a large cohort is only considered at actual declaration.
    // Zero is a conservative cost lower bound for those unseen completions.
    if n < available.len() {
        Some(0)
    } else {
        (best[size - 1] != usize::MAX).then_some(best[size - 1])
    }
}

#[cfg(feature = "test-support")]
thread_local! {
    static PAIR_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static STATIC_BLOCK_RULE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_block_pair_checks() -> usize {
        PAIR_CHECKS.replace(0)
    }

    pub fn take_static_block_rule_rows() -> usize {
        STATIC_BLOCK_RULE_ROWS.replace(0)
    }
}

/// One immutable visit may compare the same attacker with every blocker.
/// Auras and Equipment modify both its characteristics and the rules for
/// that pair. Use one entry per exact bearer for the entire visit.
#[derive(Default)]
struct AttackerEvasion {
    keywords: std::cell::OnceCell<Keywords>,
    stats: std::cell::OnceCell<Stats>,
    alone: bool,
    attacker_at_most: Option<i128>,
    blocker_at_least: Option<i128>,
    forbidden: Vec<&'static [TargetPredicate]>,
}

impl AttackerEvasion {
    fn include(&mut self, fragment: &StaticAbilityFragment) {
        match *fragment {
            StaticAbilityFragment::AttachedCreatureUnblockableWhileAttackingAlone => {
                self.alone = true;
            }
            StaticAbilityFragment::AttachedCreatureUnblockableWithPowerAtMost(maximum) => {
                self.attacker_at_most = self.attacker_at_most.max(Some(maximum));
            }
            StaticAbilityFragment::AttachedCannotBeBlockedByPowerAtLeast(minimum) => {
                let bound = self.blocker_at_least.get_or_insert(minimum);
                *bound = (*bound).min(minimum);
            }
            // These are fixed printed predicate lists. Copies of the same
            // effect never increase the number of tests per blocker.
            StaticAbilityFragment::AttachedForbiddenBlocker(predicates)
                if !legality_work::rows(&self.forbidden).contains(&predicates) =>
            {
                self.forbidden.push(predicates);
            }
            _ => {}
        }
    }

    fn forbids(&self, game: &Game, attacker: CardId, blocker: CardId) -> bool {
        self.alone && game.state.attackers.len() == 1 && game.state.attackers[0].card == attacker
            || self.attacker_at_most.is_some_and(|maximum| {
                self.stats.get_or_init(|| game.stats(attacker)).power <= maximum
            })
            || self
                .blocker_at_least
                .is_some_and(|minimum| game.stats(blocker).power >= minimum)
            || legality_work::rows(&self.forbidden)
                .iter()
                .any(|predicates| game.forbidden_blocker_matches(attacker, blocker, predicates))
    }
}

pub(super) struct StaticBlockRules {
    counter_evasion: [bool; 2],
    odd_blockers_only: [bool; 2],
    additional_blocks: [usize; 2],
    attached_flying_only: linear::IdSet,
    evasion: linear::IdMap<AttackerEvasion>,
    granted_intimidate: linear::IdSet,
    pair_sources: Vec<CardId>,
}

impl StaticBlockRules {
    pub(super) fn new(game: &Game) -> Self {
        use StaticAbilityFragment::*;
        let mut rules = Self {
            counter_evasion: [false; 2],
            odd_blockers_only: [false; 2],
            additional_blocks: [0; 2],
            attached_flying_only: linear::IdSet::default(),
            evasion: linear::IdMap::default(),
            granted_intimidate: linear::IdSet::default(),
            pair_sources: Vec::new(),
        };
        for attack in legality_work::rows(&game.state.attackers) {
            rules
                .evasion
                .entry(linear::identity(Some(game.object_ref(attack.card))));
        }
        let query = std::cell::LazyCell::new(|| game.characteristic_query());
        let mut checked_intimidate = linear::IdSet::default();
        // A single spell can grant an ability to the entire battlefield. Read
        // the metered grant rows once for this visit, regardless of pair count.
        if let Some(grants) = &game.state.self_granted_abilities {
            #[cfg(feature = "test-support")]
            STATIC_BLOCK_RULE_ROWS.set(STATIC_BLOCK_RULE_ROWS.get().saturating_add(grants.len()));
            for grant in grants.iter() {
                if grant.kind == SelfGrantedAbilityKind::Intimidate
                    && grant
                        .expires_turn
                        .is_none_or(|turn| turn == game.state.turn)
                    && query.self_grant_available(grant.recipient, grant.timestamp)
                {
                    rules
                        .granted_intimidate
                        .insert(linear::identity(Some(grant.recipient)));
                }
            }
        }
        for &source in legality_work::rows(&game.state.static_sources) {
            #[cfg(feature = "test-support")]
            STATIC_BLOCK_RULE_ROWS.set(STATIC_BLOCK_RULE_ROWS.get().saturating_add(1));
            let object = &game.state.objects[source as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            // One controller total per immutable visit, shared by the menu,
            // requirement witnesses and the exact raw declaration check.
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                if let Some(bearer) = object.attached_to
                    && query.continuous_group_available(game.object_ref(source), index, group)
                {
                    let evasion = rules.evasion.entry(linear::identity(Some(bearer)));
                    for fragment in group.fragments {
                        evasion.include(fragment);
                        // Several Auras can share a bearer. Inspect its surviving
                        // layer-six grants once, even if every grant was removed.
                        if matches!(fragment, AttachedIntimidate)
                            && checked_intimidate.insert(linear::identity(Some(bearer)))
                            && query.has_attached_intimidate(bearer)
                        {
                            rules
                                .granted_intimidate
                                .insert(linear::identity(Some(bearer)));
                        }
                    }
                }
                for fragment in group.fragments {
                    if let ControlledAdditionalBlocks(extra) = *fragment
                        && query.continuous_group_available(game.object_ref(source), index, group)
                    {
                        let total = &mut rules.additional_blocks[object.controller.index()];
                        *total = total.saturating_add(usize::from(extra));
                    }
                }
            }
            let counter_evasion = |fragment: &StaticAbilityFragment| {
                matches!(
                    fragment,
                    ControlledCreaturesWithPlusOneCountersCannotBeBlocked
                )
            };
            let present = &mut rules.counter_evasion[object.controller.index()];
            if !*present && game.active_rule_fragment(source, counter_evasion) {
                *present = true;
            }
            if let Some(bearer) = object.attached_to
                && game.active_rule_fragment(source, |fragment| {
                    matches!(fragment, AttachedCanBlockOnlyFlying)
                })
            {
                rules
                    .attached_flying_only
                    .insert(linear::identity(Some(bearer)));
            }
            let opposing_rule = &mut rules.odd_blockers_only[object.controller.other().index()];
            if !*opposing_rule
                && game.active_rule_fragment(source, |fragment| {
                    matches!(fragment, OpponentBlockersMustHaveOddManaValue)
                })
            {
                *opposing_rule = true;
            }
            if object.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    SubtypeCannotBeBlockedBySubtype { .. }
                        | ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(_)
                        | ControlledCreaturesCannotBeBlockedByPower { .. }
                        | ControlledSubtypeCannotBeBlockedByKeyword { .. }
                        | ControlledSubtypesBlockedOnlyByGroup(_)
                        | ControlledSubtypeCannotBeBlockedBySubtype { .. }
                )
            }) {
                rules.pair_sources.push(source);
            }
        }
        rules
    }
}

impl Game {
    fn intimidate_forbids_block(&self, attacker: CardId, blocker: CardId) -> bool {
        self.current_kinds(blocker) & crate::cards::ARTIFACT_KIND == 0
            && ability_world::CharacteristicWorld::colors(self, attacker)
                & ability_world::CharacteristicWorld::colors(self, blocker)
                == 0
    }

    fn source_forbids_block(
        &self,
        attacker: CardId,
        blocker: CardId,
        attacker_stats: &std::cell::OnceCell<Stats>,
    ) -> bool {
        if self.active_rule_fragment(blocker, |fragment| match *fragment {
            StaticAbilityFragment::CannotBlockArtifactCreatures => {
                self.current_kinds(attacker) & crate::cards::ARTIFACT_KIND != 0
            }
            StaticAbilityFragment::CannotBlockAttackersWithPowerAtLeast(minimum) => {
                attacker_stats.get_or_init(|| self.stats(attacker)).power >= minimum
            }
            StaticAbilityFragment::CannotBlockAttackersWithPowerAtMost(maximum) => {
                attacker_stats.get_or_init(|| self.stats(attacker)).power <= maximum
            }
            _ => false,
        }) {
            return true;
        }
        self.state.objects[attacker as usize]
            .card
            .static_fragments()
            .any(|fragment| {
                let active = || {
                    self.continuous_fragment_available(attacker, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    })
                };
                match *fragment {
                    StaticAbilityFragment::Landwalk(kind) => {
                        let kind = self.state.objects[attacker as usize]
                            .text_changes
                            .land_type(kind);
                        active()
                            && self.count_filter_in_world(
                                self,
                                crate::cards::CountFilter {
                                    subtype: Some(kind.name()),
                                    ..crate::cards::CountFilter::controlled(crate::cards::LAND_KIND)
                                },
                                self.object_ref(attacker),
                                self.state.objects[blocker as usize].controller,
                            ) > 0
                    }
                    StaticAbilityFragment::Intimidate => {
                        active() && self.intimidate_forbids_block(attacker, blocker)
                    }
                    StaticAbilityFragment::CannotBeBlockedAfterHistoricCast => {
                        let controller = self.state.objects[attacker as usize].controller;
                        self.state.players[controller.index()]
                            .turn_facts
                            .historic_spell_cast
                            && active()
                    }
                    StaticAbilityFragment::CannotBeBlockedIfSourcePowerAtMost(maximum) => {
                        active()
                            && attacker_stats.get_or_init(|| self.stats(attacker)).power <= maximum
                    }
                    StaticAbilityFragment::CannotBeBlockedByNamelessCreatures => {
                        active()
                            && ability_world::CharacteristicWorld::name(self, blocker).is_empty()
                    }
                    StaticAbilityFragment::CannotBeBlockedByEnchantedOrEnchantmentCreatures => {
                        active() && self.is_enchanted_or_enchantment(blocker)
                    }
                    StaticAbilityFragment::CannotBeBlockedByArtifactCreatures => {
                        active() && self.current_kinds(blocker) & 16 != 0
                    }
                    StaticAbilityFragment::CannotBeBlockedByCreaturesWithKeyword(keyword) => {
                        active() && self.keywords(blocker).contains(keyword)
                    }
                    StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(colors) => {
                        let colors = self.state.objects[attacker as usize]
                            .text_changes
                            .colors(colors);
                        active()
                            && ability_world::CharacteristicWorld::colors(self, blocker) & colors
                                != 0
                    }
                    StaticAbilityFragment::ForbiddenBlocker(predicates) => {
                        active() && self.forbidden_blocker_matches(attacker, blocker, predicates)
                    }
                    StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(subtype) => {
                        active() && !self.has_subtype(blocker, subtype)
                    }
                    _ => false,
                }
            })
    }

    fn static_creature_block_forbidden(
        &self,
        attacker: CardId,
        blocker: CardId,
        attacker_keywords: Keywords,
        attacker_stats: &std::cell::OnceCell<Stats>,
        rules: &StaticBlockRules,
    ) -> bool {
        let controller = self.state.objects[attacker as usize].controller;
        if (rules.counter_evasion[controller.index()]
            && self.counter_count(attacker, CounterKind::PlusOne) != 0)
            || (rules
                .granted_intimidate
                .contains(linear::identity(Some(self.object_ref(attacker))))
                && self.intimidate_forbids_block(attacker, blocker))
            || (!attacker_keywords.contains(Keywords::FLYING)
                && rules
                    .attached_flying_only
                    .contains(linear::identity(Some(self.object_ref(blocker)))))
        {
            return true;
        }
        let blocker_power = std::cell::OnceCell::new();
        legality_work::rows(&rules.pair_sources).iter().copied().any(|source| {
            let controlled = self.state.objects[source as usize].controller == controller;
            self.active_rule_fragment(source, |fragment| match *fragment {
                    StaticAbilityFragment::SubtypeCannotBeBlockedBySubtype {
                        attacker: attacker_type,
                        blocker: blocker_type,
                    } => self.has_subtype(attacker, attacker_type) && self.has_subtype(blocker, blocker_type),
                    _ if !controlled => false,
                    StaticAbilityFragment::ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(maximum) => {
                        let stats = attacker_stats.get_or_init(|| self.stats(attacker));
                        stats.power <= maximum || stats.toughness <= maximum
                    }
                    StaticAbilityFragment::ControlledCreaturesCannotBeBlockedByPower {
                        attacker_maximum,
                        blocker_minimum,
                    } => {
                        attacker_stats.get_or_init(|| self.stats(attacker)).power <= attacker_maximum
                            && *blocker_power.get_or_init(|| self.stats(blocker).power)
                                >= blocker_minimum
                    }
                    StaticAbilityFragment::ControlledSubtypeCannotBeBlockedByKeyword { subtype, blocker_keyword } => {
                        self.has_subtype(attacker, subtype) && self.keywords(blocker).contains(blocker_keyword)
                    }
                    StaticAbilityFragment::ControlledSubtypesBlockedOnlyByGroup(types) => {
                        let member = |id| types.iter().any(|subtype| self.has_subtype(id, subtype));
                        member(attacker) && !member(blocker)
                    }
                    StaticAbilityFragment::ControlledSubtypeCannotBeBlockedBySubtype {
                        attacker: attacker_type,
                        blocker: blocker_type,
                    } => self.has_subtype(attacker, attacker_type) && self.has_subtype(blocker, blocker_type),
                    _ => false,
                })
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn combat_pair_excluded_by_subtype(&self, source: CardId, other: CardId) -> bool {
        self.active_rule_fragment(source, |fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::CanOnlyBlockOrBeBlockedBySubtype(subtype)
                    if !self.has_subtype(other, subtype)
            )
        })
    }

    pub(super) fn allow_additional_blocks(
        &mut self,
        item: &SpellView,
        subject: Subject,
        additional: Option<u16>,
    ) {
        for id in self.permanent_subjects(item, subject) {
            if !self.on_battlefield(id) {
                continue;
            }
            let recipient = self.object_ref(id);
            let rows = &mut self
                .state
                .combat_rules
                .get_or_insert_with(Default::default)
                .extra_blocks;
            let extra = additional.map(u64::from);
            match rows.binary_search_by_key(&recipient, |row| row.0) {
                Ok(index) => {
                    rows[index].1 = rows[index].1.zip(extra).map(|(a, b)| a.saturating_add(b));
                }
                Err(index) => rows.insert(index, (recipient, extra)),
            }
        }
    }
    pub(super) fn blocker_capacity(&self, blocker: CardId) -> usize {
        let object = self.object_ref(blocker);
        let limit = usize::MAX;
        let mut slots = 1usize;
        // Eligibility (including the live creature type) is checked separately.
        if !self.state.static_sources.is_empty() {
            let controller = self.state.objects[blocker as usize].controller;
            slots = slots.saturating_add(
                ability_evaluation::static_block_rules(self).additional_blocks[controller.index()],
            );
        }
        if let Some(rules) = &self.state.combat_rules
            && let Ok(i) = rules
                .extra_blocks
                .binary_search_by_key(&object, |row| row.0)
        {
            let Some(add) = rules.extra_blocks[i].1 else {
                return limit;
            };
            slots = slots.saturating_add(usize::try_from(add).unwrap_or(limit));
        }
        for fragment in ability_world::CharacteristicWorld::recipe(self, blocker)
            .definition
            .static_fragments()
        {
            let extra = match *fragment {
                StaticAbilityFragment::BlockAdditionalAttackers(extra) => extra,
                StaticAbilityFragment::BlockAdditionalAttackersWhen { amount, condition }
                    if self.step_guard(
                        crate::cards::StepGuard::at_least(condition, 1),
                        self.state.objects[blocker as usize].controller,
                        object,
                        self.state.objects[blocker as usize].tapped,
                    ) =>
                {
                    Some(amount)
                }
                _ => continue,
            };
            if self.continuous_fragment_available(blocker, |active| std::ptr::eq(active, fragment))
            {
                let Some(extra) = extra else {
                    return limit;
                };
                slots = slots.saturating_add(usize::from(extra));
            }
        }
        if !self.state.attachment_sources.is_empty() {
            for id in ability_evaluation::attached_objects(self, object) {
                for fragment in ability_world::CharacteristicWorld::recipe(self, id)
                    .definition
                    .static_fragments()
                {
                    if let StaticAbilityFragment::AttachedAdditionalBlocks(extra) = *fragment
                        && self.continuous_fragment_available(id, |active| {
                            std::ptr::eq(active, fragment)
                        })
                    {
                        slots = slots.saturating_add(usize::from(extra));
                    }
                }
            }
        }
        slots
    }

    pub(super) fn can_be_blocker(&self, id: CardId) -> bool {
        self.can_be_blocker_with(id, || self.stats(id))
    }

    pub(super) fn can_be_blocker_with(
        &self,
        id: CardId,
        read_stats: impl FnOnce() -> Stats,
    ) -> bool {
        self.state.objects.get(id as usize).is_some_and(|b| {
            let rules = self.state.combat_rules.as_ref();
            let stats = std::cell::LazyCell::new(read_stats);
            b.zone == Zone::Battlefield
                && b.controller == self.state.active.other()
                && !rules.is_some_and(|rules| {
                    rules.cannot_block_this_turn[b.controller.index()]
                        || ((rules.blocker_colors_prohibited_this_turn != 0
                            || rules.monocolored_cannot_block_this_turn)
                            && {
                                let colors = ability_world::CharacteristicWorld::colors(self, id);
                                colors & rules.blocker_colors_prohibited_this_turn != 0
                                    || (rules.monocolored_cannot_block_this_turn
                                        && colors.count_ones() == 1)
                            })
                        || rules
                            .blocker_subtypes_prohibited_this_turn
                            .iter()
                            .any(|subtype| self.has_subtype(id, subtype))
                        || ability_evaluation::cannot_block(self, id)
                })
                && self.is_creature(id)
                && self.current_kinds(id) & crate::cards::BATTLE_KIND == 0
                && !b.tapped
                && (self.state.static_sources.is_empty()
                    || !ability_evaluation::static_block_rules(self).odd_blockers_only
                        [b.controller.index()]
                    || !self.object_mana_value(id).is_multiple_of(2))
                && rules
                    .and_then(|rules| {
                        rules.blocker_power_ceiling_by_controller_this_turn[b.controller.index()]
                    })
                    .is_none_or(|ceiling| {
                        stats.power > i128::try_from(ceiling).unwrap_or(i128::MAX)
                    })
                && !rules.is_some_and(|rules| {
                    rules.greater_toughness_cannot_block_this_turn && stats.toughness > stats.power
                })
                && !self.combat_restricted(id, false)
        })
    }

    pub(super) fn can_block_pair(&self, blocker: CardId, attacker: CardId) -> bool {
        self.can_be_blocker(blocker) && self.can_block_eligible_pair(blocker, attacker)
    }

    /// The caller already checked blocker eligibility in this same immutable world.
    pub(super) fn can_block_eligible_pair(&self, blocker: CardId, attacker: CardId) -> bool {
        #[cfg(feature = "test-support")]
        PAIR_CHECKS.set(PAIR_CHECKS.get() + 1);
        let Some(b) = self.state.objects.get(blocker as usize) else {
            return false;
        };
        let Some(a) = self.state.objects.get(attacker as usize) else {
            return false;
        };
        if a.zone != Zone::Battlefield
            || a.controller != self.state.active
            || !self.is_creature(attacker)
            || self.independent_block_restriction(attacker, blocker, a.controller)
        {
            return false;
        }
        let rules = ability_evaluation::static_block_rules(self);
        let unregistered = AttackerEvasion::default();
        let evasion = rules
            .evasion
            .get(linear::identity(Some(self.object_ref(attacker))))
            .unwrap_or(&unregistered);
        let keywords = *evasion.keywords.get_or_init(|| self.keywords(attacker));
        if self.state.objects[attacker as usize]
            .card
            .static_fragments()
            .any(|fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesWithLessPower
                ) && self.continuous_fragment_available(attacker, |candidate| {
                    std::ptr::eq(candidate, fragment)
                })
            })
            && self.stats(blocker).power < evasion.stats.get_or_init(|| self.stats(attacker)).power
        {
            return false;
        }
        if self.flying_block_forbidden(blocker, attacker)
            || self.source_forbids_block(attacker, blocker, &evasion.stats)
            || self.combat_pair_excluded_by_subtype(attacker, blocker)
            || self.combat_pair_excluded_by_subtype(blocker, attacker)
            || self.static_creature_block_forbidden(
                attacker,
                blocker,
                keywords,
                &evasion.stats,
                &rules,
            )
            || self.blocker_subtype_excluded(attacker, blocker)
            || self.live_static_forbids_block(blocker, attacker)
            || evasion.forbids(self, attacker, blocker)
            || self.blocker_power_forbidden(attacker, blocker)
            || self.blocker_color_forbidden(attacker, blocker)
            || self.state.combat_rules.as_ref().is_some_and(|rules| {
                rules
                    .blocker_keyword_requirements
                    .get(attacker as usize)
                    .and_then(|row| *row)
                    .is_some_and(|row| {
                        row.attacker == self.object_ref(attacker)
                            && (!self.keywords(blocker).contains(row.keywords)
                                || row.nonartifact_colors != 0
                                    && self.current_kinds(blocker) & 16 == 0
                                    && ability_world::CharacteristicWorld::colors(self, blocker)
                                        & row.nonartifact_colors
                                        != row.nonartifact_colors)
                    })
            })
            || keywords.contains(Keywords::CANT_BE_BLOCKED)
            || keywords.contains(Keywords::ONLY_HASTE_BLOCKERS)
                && !self.keywords(blocker).contains(Keywords::HASTE)
            || keywords.protects_from_controller(
                ability_world::CharacteristicWorld::colors(self, blocker),
                self.current_kinds(blocker),
                a.controller != b.controller,
                || self.object_mana_value(blocker) % 2 == 1,
            )
            || ability_world::CharacteristicWorld::protection_exception(self, attacker)
                .is_some_and(|allowed| allowed != self.object_mana_value(blocker))
            || ability_world::CharacteristicWorld::protections_from_source(
                self,
                attacker,
                || {
                    Some((
                        ability_world::CharacteristicWorld::colors(self, blocker),
                        self.current_kinds(blocker),
                        b.controller,
                    ))
                },
                |subtype| self.has_subtype(blocker, subtype),
            )
            .any()
            || keywords.contains(Keywords::NO_HUMAN_BLOCKERS) && self.has_subtype(blocker, "Human")
            || keywords.contains(Keywords::NO_TOKEN_BLOCKERS) && b.is_token()
            || keywords.intersects(Keywords::FLYING.union(Keywords::ONLY_FLYING_OR_REACH_BLOCKERS))
                && !self
                    .keywords(blocker)
                    .intersects(Keywords::FLYING.union(Keywords::REACH))
                && !b.card.static_fragments().any(|fragment| {
                    let StaticAbilityFragment::CanBlockSubtypeAsThoughReach(subtype) = *fragment
                    else {
                        return false;
                    };
                    self.continuous_fragment_available(blocker, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    }) && self.has_subtype(attacker, subtype)
                })
        {
            return false;
        }
        if !keywords.contains(Keywords::FLYING) {
            let flying_only = |fragment: &StaticAbilityFragment| {
                matches!(fragment, StaticAbilityFragment::CanBlockOnlyFlying)
            };
            if b.card.static_fragments().any(flying_only)
                && self.continuous_fragment_available(blocker, flying_only)
            {
                return false;
            }
        }
        let power_rules = Keywords::SKULK
            .union(Keywords::NO_GREATER_POWER_BLOCKERS)
            .union(Keywords::NO_POWER_LE_TWO_BLOCKERS)
            .union(Keywords::NO_POWER_GE_THREE_BLOCKERS);
        if keywords.intersects(power_rules) {
            let power = self.stats(blocker).power;
            if keywords.intersects(Keywords::SKULK.union(Keywords::NO_GREATER_POWER_BLOCKERS))
                && power > evasion.stats.get_or_init(|| self.stats(attacker)).power
                || keywords.contains(Keywords::NO_POWER_LE_TWO_BLOCKERS) && power <= 2
                || keywords.contains(Keywords::NO_POWER_GE_THREE_BLOCKERS) && power >= 3
            {
                return false;
            }
        }
        true
    }

    fn blocker_power_forbidden(&self, attacker: CardId, blocker: CardId) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            let attacker = self.object_ref(attacker);
            rules.blocker_power_limits.iter().any(|limit| {
                limit.attacker == attacker && self.stats(blocker).power >= i128::from(limit.minimum)
            }) || rules
                .blocker_power_ceilings
                .iter()
                .any(|&(object, maximum)| {
                    object == attacker && self.stats(blocker).power <= i128::from(maximum)
                })
        }) || self.active_rule_fragment(attacker, |fragment| match *fragment {
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(minimum) => {
                self.stats(blocker).power >= minimum
            }
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerBelow(value) => {
                self.stats(blocker).power
                    < self.stat_value(
                        value,
                        self.object_ref(attacker),
                        self.state.objects[attacker as usize].controller,
                    )
            }
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtMost(maximum) => {
                self.stats(blocker).power <= maximum
            }
            _ => false,
        })
    }

    fn independent_block_restriction(
        &self,
        attacker: CardId,
        blocker: CardId,
        controller: Player,
    ) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            rules.controlled_creatures_unblockable[controller.index()]
                || rules
                    .blocker_restrictions
                    .get(attacker as usize)
                    .and_then(Option::as_ref)
                    .is_some_and(|row| {
                        row.attacker == self.object_ref(attacker)
                            && (row
                                .excluded_blockers
                                .binary_search(&self.object_ref(blocker))
                                .is_ok()
                                || row
                                    .required_subtypes
                                    .iter()
                                    .any(|subtype| !self.has_subtype(blocker, subtype)))
                    })
        })
    }

    fn blocker_color_forbidden(&self, attacker: CardId, blocker: CardId) -> bool {
        self.state.combat_rules.as_ref().is_some_and(|rules| {
            let attacker = self.object_ref(attacker);
            rules.blocker_color_prohibitions.iter().any(|row| {
                row.attacker == attacker
                    && row.colors & ability_world::CharacteristicWorld::colors(self, blocker) != 0
            })
        })
    }

    pub(super) fn attacker_at_most_one_blocker(&self, attacker: CardId) -> bool {
        if has_attacker_keyword(self, attacker, Keywords::MAX_ONE_BLOCKER) {
            return true;
        }
        let controller = self.state.objects[attacker as usize].controller;
        let power = std::cell::OnceCell::new();
        self.state.static_sources.iter().copied().any(|source| {
            self.state.objects[source as usize].controller == controller
                && self.active_rule_fragment(source, |fragment| {
                    matches!(
                        *fragment,
                        StaticAbilityFragment::ControlledCreaturesWithPowerAtLeastMaxOneBlocker(minimum)
                            if *power.get_or_init(|| self.stats(attacker).power) >= minimum
                    )
                })
        })
    }

    pub(super) fn minimum_blockers(&self, attacker: CardId) -> usize {
        if has_attacker_keyword(self, attacker, Keywords::MIN_THREE_BLOCKERS) {
            3
        } else if has_attacker_keyword(self, attacker, Keywords::MENACE) {
            let controller = self.state.objects[attacker as usize].controller;
            if self.state.static_sources.iter().copied().any(|source| {
                self.state.objects[source as usize].controller == controller
                    && self.active_rule_fragment(source, |fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::ControlledMenaceRequiresThreeBlockers
                        )
                    })
            }) {
                3
            } else {
                2
            }
        } else {
            1
        }
    }

    pub(super) fn complete_block_minimum(&self, attacker: CardId) -> usize {
        let minimum = self.minimum_blockers(attacker);
        ability_evaluation::static_combat_requirements(self)
            .all_defenders(attacker)
            .map_or(minimum, |defenders| minimum.max(defenders.len()))
    }

    // All-or-none groups can be much larger than the fixed menace table.
    // During a menu visit, reserve the unselected pairs of each started group
    // so ordinary blocks cannot spend those defenders' last slots or mana.
    pub(super) fn reserved_block_pairs(&self, selected: &BlockSelections) -> Vec<(CardId, CardId)> {
        let rules = ability_evaluation::static_combat_requirements(self);
        let mut started = linear::IdSet::default();
        let mut reserved = Vec::new();
        for &(_, attacker) in &self.state.selected_blocks {
            if let Some(defenders) = rules.all_defenders(attacker)
                && started.insert(attacker)
            {
                for &id in legality_work::rows(defenders) {
                    if !selected.contains(id, attacker) {
                        reserved.push((id, attacker));
                    }
                }
            }
        }
        reserved
    }

    fn all_blocks_complete(&self) -> bool {
        let rules = ability_evaluation::static_combat_requirements(self);
        let mut counts = linear::IdMap::<usize>::default();
        let mut missing = 0;
        for &(_, attacker) in &self.state.selected_blocks {
            if let Some(defenders) = rules.all_defenders(attacker) {
                let count = counts.entry(u128::from(attacker));
                if *count == 0 {
                    missing += defenders.len();
                }
                *count += 1;
                missing -= 1;
            }
        }
        missing == 0
    }

    /// All first pairs for this attacker have the same completion proof.
    pub(super) fn can_start_all_blocks(
        &self,
        attacker: CardId,
        defenders: &[CardId],
        prefix: BlockPrefix<'_>,
        fundable: &mut dyn FnMut(u32) -> bool,
    ) -> bool {
        if defenders.len() < self.minimum_blockers(attacker)
            || defenders.len() > 1 && self.attacker_at_most_one_blocker(attacker)
            || defenders.len() == 1 && self.combat_requires_company(defenders[0])
        {
            return false;
        }
        let BlockPrefix {
            pairs,
            selected,
            taxes,
            mut cost,
        } = prefix;
        let mut pairs = legality_work::rows(pairs).to_vec();
        let mut available = Vec::new();
        for &id in legality_work::rows(defenders) {
            let used = selected.used(id);
            let capacity = self.blocker_capacity(id);
            if used >= capacity || !self.can_block_pair(id, attacker) {
                return false;
            }
            if used == 0 {
                cost = cost
                    .checked_add(taxes.for_blocker(id))
                    .capacity("block tax exhausted");
            }
            pairs.push((id, attacker));
            if used + 1 < capacity {
                available.push(BlockCandidate {
                    id,
                    capacity: capacity - used - 1,
                    cost: 0,
                });
            }
        }
        let needs: Vec<_> = self.open_slots().collect();
        if !needs.is_empty()
            && cover_block_slots(&needs, &available, |id, target| {
                !selected.contains(id, target) && self.can_block_pair(id, target)
            })
            .is_none()
        {
            return false;
        }
        fundable(cost) && self.block_requirements_preserved(&pairs, None, taxes, cost, fundable)
    }

    fn open_slots(&self) -> impl Iterator<Item = CardId> + '_ {
        self.state
            .combat_rules
            .as_deref()
            .into_iter()
            .flat_map(|r| r.unfilled_blocks.iter().copied().flatten())
    }

    fn block_slots_with(&self, attacker: CardId) -> Option<[Option<CardId>; OPEN_SLOTS]> {
        let mut slots = self
            .state
            .combat_rules
            .as_ref()
            .map_or([None; OPEN_SLOTS], |r| r.unfilled_blocks);
        if ability_evaluation::static_combat_requirements(self)
            .all_defenders(attacker)
            .is_some()
        {
            return Some(slots);
        }
        let occupied = self
            .state
            .selected_blocks
            .iter()
            .any(|&(_, a)| a == attacker);
        let one = self.attacker_at_most_one_blocker(attacker);
        if occupied {
            if one {
                return None;
            }
            if let Some(slot) = slots.iter_mut().find(|s| **s == Some(attacker)) {
                *slot = None;
            }
        } else {
            let minimum = self.minimum_blockers(attacker);
            if minimum > 1 && one {
                return None;
            }
            for _ in 1..minimum {
                *slots.iter_mut().find(|slot| slot.is_none())? = Some(attacker);
            }
        }
        Some(slots)
    }

    pub(super) fn record_block(&mut self, blocker: CardId, attacker: CardId) {
        let slots = self
            .block_slots_with(attacker)
            .or_rollback("validated block");
        if self.state.combat_rules.is_some() || slots.iter().any(Option::is_some) {
            self.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .unfilled_blocks = slots;
        }
        self.state.selected_blocks.push((blocker, attacker));
    }

    pub(super) fn clear_block_declaration(&mut self) {
        self.state.selected_blocks.clear();
        if let Some(rules) = &mut self.state.combat_rules {
            rules.unfilled_blocks.fill(None);
        }
    }

    pub(super) fn selected_blockers(&self) -> Vec<CardId> {
        let mut seen = linear::IdSet::default();
        self.state
            .selected_blocks
            .iter()
            .filter_map(|&(blocker, _)| seen.insert(blocker).then_some(blocker))
            .collect()
    }

    fn sole_blocker_needs_company(&self) -> bool {
        self.state
            .selected_blocks
            .first()
            .is_some_and(|&(first, _)| {
                self.state
                    .selected_blocks
                    .iter()
                    .all(|&(blocker, _)| blocker == first)
                    && self.combat_requires_company(first)
            })
    }

    pub(super) fn blocks_complete(&self, taxes: &BlockTaxes) -> bool {
        self.open_slots().next().is_none()
            && self.all_blocks_complete()
            && !self.sole_blocker_needs_company()
            && self.block_requirements_complete(taxes)
    }

    pub(super) fn can_restart_blocks(&self, taxes: &BlockTaxes) -> bool {
        !self.state.selected_blocks.is_empty()
            && (taxes.any()
                || self.open_slots().next().is_some()
                || !self.all_blocks_complete()
                || self.sole_blocker_needs_company()
                || !self.block_requirements_complete(taxes))
    }
}

impl Game {
    fn minimum_blocking_company(
        &self,
        blocker: CardId,
        attacker: CardId,
        available: &[BlockCandidate],
        selected: &BlockSelections,
    ) -> Option<usize> {
        let other = legality_work::rows(available)
            .iter()
            .filter(|candidate| candidate.id != blocker);
        let lower_bound = other.clone().map(|candidate| candidate.cost).min()?;
        let mut best = None;
        let mut queries = 0;
        for (i, attack) in legality_work::rows(&self.state.attackers)
            .iter()
            .enumerate()
        {
            // A minimum or a restriction can inspect the whole board even
            // when no blocker could fill the bundle and we skip every pair.
            if i == PAIR_PROBES {
                return Some(lower_bound);
            }
            // The prospective lone blocker must be able to join every
            // all-defenders group that might supply its company.
            if let Some(defenders) =
                ability_evaluation::static_combat_requirements(self).all_defenders(attack.card)
            {
                if defenders.len() > 1
                    && self.blocker_capacity(blocker) > 1
                    && self.can_block_pair(blocker, attack.card)
                    && !self.attacker_at_most_one_blocker(attack.card)
                    && defenders.len() >= self.minimum_blockers(attack.card)
                    && defenders
                        .iter()
                        .all(|&id| self.can_block_pair(id, attack.card))
                {
                    let cost = other.clone().map(|candidate| candidate.cost).sum();
                    best = Some(best.map_or(cost, |previous: usize| previous.min(cost)));
                }
                continue;
            }
            let one = self.attacker_at_most_one_blocker(attack.card);
            let needed = if attack.card == attacker
                || self
                    .state
                    .selected_blocks
                    .iter()
                    .any(|&(_, current)| current == attack.card)
            {
                if one {
                    continue;
                }
                1
            } else {
                self.minimum_blockers(attack.card)
            };
            if one && needed > 1 || available.len() < needed {
                continue;
            }
            let mut cheapest = [usize::MAX; OPEN_SLOTS];
            for candidate in other.clone() {
                if queries == PAIR_PROBES {
                    return Some(lower_bound);
                }
                queries += 1;
                if !selected.contains(candidate.id, attack.card)
                    && self.can_block_pair(candidate.id, attack.card)
                {
                    let mut price = candidate.cost;
                    legality_work::charge(needed);
                    for slot in &mut cheapest[..needed] {
                        if price < *slot {
                            std::mem::swap(slot, &mut price);
                        }
                    }
                    if cheapest[needed - 1] == 0 {
                        break;
                    }
                }
            }
            if cheapest[needed - 1] != usize::MAX {
                let cost = legality_work::rows(&cheapest[..needed])
                    .iter()
                    .copied()
                    .try_fold(0usize, usize::checked_add)
                    .capacity("blocker company tax exhausted");
                best = Some(best.map_or(cost, |previous: usize| previous.min(cost)));
            }
            if best == Some(0) {
                break;
            }
        }
        best
    }

    pub(super) fn minimum_block_declaration_with(
        &self,
        blocker: CardId,
        attacker: CardId,
        prefix: BlockPrefix<'_>,
        fundable: &mut dyn FnMut(u32) -> bool,
    ) -> Option<u32> {
        let BlockPrefix {
            pairs: prefix,
            selected,
            taxes,
            cost: selected_cost,
        } = prefix;
        let is_new = selected.used(blocker) == 0;
        let selected_count = selected.distinct_count() + usize::from(is_new);
        let selected_cost = selected_cost
            .checked_add(if is_new {
                taxes.for_blocker(blocker)
            } else {
                0
            })
            .capacity("block tax exhausted");
        let needs: Vec<_> = self
            .block_slots_with(attacker)?
            .into_iter()
            .flatten()
            .collect();
        let company =
            selected_count == 1 && needs.is_empty() && self.combat_requires_company(blocker);
        if needs.is_empty() && !company {
            return self
                .block_requirements_preserved(
                    prefix,
                    Some((blocker, attacker)),
                    taxes,
                    selected_cost,
                    fundable,
                )
                .then_some(selected_cost);
        }
        legality_work::charge(self.state.objects.len());
        let available: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                if object.zone != Zone::Battlefield
                    || object.controller == self.state.active
                    || object.tapped
                {
                    return None;
                }
                let id = index as CardId;
                let used = selected.used(id) + usize::from(id == blocker);
                let capacity = self.blocker_capacity(id).checked_sub(used)?;
                (capacity != 0).then_some(BlockCandidate {
                    id,
                    capacity,
                    cost: if used == 0 {
                        taxes.for_blocker(id) as usize
                    } else {
                        0
                    },
                })
            })
            .collect();
        let extra = if company {
            self.minimum_blocking_company(blocker, attacker, &available, selected)?
        } else {
            cover_block_slots(&needs, &available, |id, target| {
                (id != blocker || target != attacker)
                    && !selected.contains(id, target)
                    && self.can_block_pair(id, target)
            })?
        };
        self.block_requirements_preserved(
            prefix,
            Some((blocker, attacker)),
            taxes,
            selected_cost,
            fundable,
        )
        .then(|| {
            selected_cost
                .checked_add(u32::try_from(extra).capacity("block tax exhausted"))
                .capacity("block tax exhausted")
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn enter_blocking(&mut self, entries: &[(ObjectRef, ObjectRef)]) {
        // CR 506.3e, 506.4c, 509.4. An attacker whose defender left is still
        // in combat, but an entering creature can't enter blocking it. A
        // successful entry adds a block relationship without a declaration.
        let defender = self.state.active.other();
        let first = self.state.blocks.len();
        let mut index = linear::IdIndex::default();
        for (i, row) in self.state.attackers.iter().enumerate() {
            if row.defender.is_some() && self.defending_player_for_attack(row.defender) == defender
            {
                index.insert(u128::from(row.card), i);
            }
        }
        let mut newly_blocked = Vec::new();
        for &(blocker, attacker) in entries {
            let Some(i) = index.get(u128::from(attacker.card)) else {
                continue;
            };
            if self.object_ref(attacker.card) != attacker
                || !self.on_battlefield(blocker.card)
                || self.object_ref(blocker.card) != blocker
                || self.state.objects[blocker.card as usize].controller != defender
                || !self.is_creature(blocker.card)
                || self.current_kinds(blocker.card) & crate::cards::BATTLE_KIND != 0
            {
                continue;
            }
            self.state.blocking.push(blocker.card);
            self.state.blocks.push((blocker.card, attacker.card));
            if !self.state.attackers[i].blocked {
                newly_blocked.push(attacker.card);
                self.state.attackers[i].blocked = true;
            }
        }
        if self.state.blocks.len() > first {
            self.block_relationship_triggers(defender, first, &newly_blocked, false);
        }
    }

    pub(super) fn finish_block_declaration(&mut self, actor: Player) {
        let declared = self.selected_blockers();
        self.record_declared_blockers(&declared);
        self.record_zombie_block_opponents();
        self.state.blocking.extend(declared.iter().copied());
        let first_new_block = self.state.blocks.len();
        self.state.blocks.append(&mut self.state.selected_blocks);
        self.declared_block_turn_callbacks(&declared);
        self.attachment_block_triggers(actor);
        self.self_block_triggers(&declared, first_new_block);
        self.opponent_blocker_triggers(actor, &declared);
        let mut newly_blocked = Vec::new();
        let mut blocked = legality_work::table(false, self.state.objects.len());
        for &(_, a) in &self.state.blocks {
            blocked[a as usize] = true;
        }
        for attacker in &mut self.state.attackers {
            let blocked = blocked[attacker.card as usize];
            if blocked && !attacker.blocked {
                newly_blocked.push(attacker.card);
            }
            attacker.blocked |= blocked;
        }
        self.block_relationship_triggers(actor, first_new_block, &newly_blocked, true);
        self.unblocked_declaration_triggers(actor);
        self.give_priority();
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn has_attacker_keyword(game: &Game, id: CardId, keyword: Keywords) -> bool {
    game.keywords(id).contains(keyword)
}
