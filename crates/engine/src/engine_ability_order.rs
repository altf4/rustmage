//! Layer-six dependency order. This evaluates a frozen earlier-layer recipient
//! set; source abilities and resolution-created effects retain distinct origins.
use super::*;
use crate::cards::CreatureType;
use std::collections::BTreeMap;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SourceProtection {
    Any(&'static str),
    Creature(&'static str),
    Quality(crate::cards::ProtectionQuality),
    EachColorPreservingAuras,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SourceProtection {
    pub(super) fn from_fragment(fragment: &crate::cards::StaticAbilityFragment) -> Option<Self> {
        use crate::cards::StaticAbilityFragment as Fragment;
        match *fragment {
            Fragment::ProtectionFromSubtype(subtype) => Some(Self::Any(subtype)),
            Fragment::ProtectionFromCreatureSubtype(subtype) => Some(Self::Creature(subtype)),
            Fragment::ProtectionFrom(quality) => Some(Self::Quality(quality)),
            _ => None,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GrantedAbilityKind {
    ActivatedTemplate(u16),
    TriggeredTemplate(u16),
    ConditionalSelfDeathTemplate(u16),
    LinkedExileActivations,
    LinkedExileManaActivations,
    PlaneswalkerAttackLimit,
    EquippedCreatureDeathMultiplier,
    EquippedCreatureBonus,
    Intimidate,
    UntappedSelfKeywords(Keywords),
    LookAtLibraryTop,
    TargetTax(u32),
    ProtectionFrom(SourceProtection),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GrantedAbilityKey {
    pub source: ObjectRef,
    pub kind: GrantedAbilityKind,
    pub granting_card: Card,
    pub grantor_controller: Player,
    pub timestamp: u64,
    pub fragment: Option<(u16, u16)>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GrantedManaAbility {
    pub source: ObjectRef,
    pub production: ManaProduction,
    pub sacrifice: bool,
    /// Intrinsic to a basic land subtype, removable by a later type replacement.
    pub subtype_derived: bool,
    pub origin: Option<ManaGrantOrigin>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum ManaGrantOrigin {
    BasicLandType(u8),
    Static {
        line: u16,
        fragment: u16,
        timestamp: u64,
    },
    Resolved(u64),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LayerSixObject {
    pub printed: bool,
    pub printed_mana: bool,
    /// Track retained printed keywords separately from later independent grants.
    pub printed_keywords: Keywords,
    /// Prohibitions are external to the recipient and survive its ability loss.
    pub prohibited_keywords: Keywords,
    pub keywords: Keywords,
    /// Acquired keywords retained when a type effect removes rules-text abilities.
    pub granted_keywords: Keywords,
    /// Decayed's triggered instances are not redundant (CR113.2c/702.147).
    /// These ephemeral counts follow the same ordered effects as the keyword
    /// mask; interchangeable counters of a kind enter as one grant row.
    pub decayed_instances: usize,
    pub granted_decayed_instances: usize,
    pub riot_instances: usize,
    pub granted_riot_instances: usize,
    pub granted_toxic: u64,
    pub grants: legality_work::Rows<GrantedAbilityKey>,
    /// Independently acquired self-owned static/activated ability instances.
    pub self_grants: legality_work::Rows<u64>,
    pub mana: legality_work::Rows<GrantedManaAbility>,
    pub inherited: legality_work::Rows<super::BorrowedDescriptor>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LayerSixObject {
    fn prohibit_keywords(&mut self, keywords: Keywords) {
        let mask = removed_keywords(keywords);
        self.prohibited_keywords = self.prohibited_keywords.union(mask);
        self.printed_keywords = self.printed_keywords.without(mask);
        self.granted_keywords = self.granted_keywords.without(mask);
        self.keywords = self.keywords.without(mask);
    }

    fn grant_keywords(&mut self, keywords: Keywords) {
        let keywords = keywords.without(self.prohibited_keywords);
        self.keywords = self.keywords.union(keywords);
        self.granted_keywords = self.granted_keywords.union(keywords);
        if keywords.contains(Keywords::DECAYED) {
            self.decayed_instances = self
                .decayed_instances
                .checked_add(1)
                .capacity("Decayed ability instance count exhausted");
            self.granted_decayed_instances = self
                .granted_decayed_instances
                .checked_add(1)
                .capacity("acquired Decayed ability instance count exhausted");
        }
        if keywords.contains(Keywords::RIOT) {
            self.riot_instances = self
                .riot_instances
                .checked_add(1)
                .capacity("Riot ability instance count exhausted");
            self.granted_riot_instances = self
                .granted_riot_instances
                .checked_add(1)
                .capacity("acquired Riot ability instance count exhausted");
        }
    }
    fn clear_keywords(&mut self) {
        self.printed_keywords = Keywords::NONE;
        self.keywords = Keywords::NONE;
        self.granted_keywords = Keywords::NONE;
        self.decayed_instances = 0;
        self.granted_decayed_instances = 0;
        self.riot_instances = 0;
        self.granted_riot_instances = 0;
        self.granted_toxic = 0;
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GrantCondition {
    Always,
    Toxic,
    Keyword(Keywords),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl GrantCondition {
    fn applies<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
        object: &LayerSixObject,
    ) -> bool {
        match self {
            Self::Always => true,
            Self::Toxic => object.granted_toxic != 0 || intrinsic_toxic(world, id, object),
            Self::Keyword(keyword) => object.keywords.contains(*keyword),
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct LayerSixGrant {
    pub recipient: CardId,
    pub toxic: u32,
    pub condition: GrantCondition,
    pub keywords: Keywords,
    pub abilities: Vec<GrantedAbilityKey>,
    pub mana: Vec<GrantedManaAbility>,
}
/// Shared earlier-layer membership in this immutable characteristic world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Debug)]
pub(super) struct SharedAbilityRecipients {
    rows: Vec<CardId>,
    membership: Vec<bool>,
    meter_lands: bool,
}

impl SharedAbilityRecipients {
    pub(super) fn rows(&self) -> &[CardId] {
        legality_work::rows(&self.rows)
    }

    pub(super) fn new(object_count: usize, rows: Vec<CardId>, meter_lands: bool) -> Self {
        let mut membership = legality_work::table(false, object_count);
        legality_work::charge(rows.len());
        if meter_lands {
            legality_work::land_nonmana_rows(rows.len());
        }
        for &id in &rows {
            membership[id as usize] = true;
        }
        Self {
            rows,
            membership,
            meter_lands,
        }
    }

    fn contains(&self, id: CardId) -> bool {
        if self.meter_lands {
            legality_work::land_nonmana_rows(1);
        } else {
            legality_work::charge(1);
        }
        self.membership.get(id as usize).copied().unwrap_or(false)
    }
}

/// Membership is fixed before layer six. The number of distinct cohorts is
/// bounded by the creature type list, independent of the number of sources.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum KeywordCohort {
    Creatures,
    Attacking,
    WithCounter,
    Subtype {
        kind: CreatureType,
        creature_only: bool,
    },
}

// Share layer-four facts across the distinct predicates for one recipient.
// Most boards need no subtype lookup at all.
fn keyword_membership<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> impl Fn(KeywordCohort) -> bool {
    let creature = std::cell::LazyCell::new(move || world.kinds(id) & 1 != 0);
    let types = std::cell::LazyCell::new(move || (world.subtypes(id), world.definition(id)));
    move |cohort| match cohort {
        // A subtype alone can also match a noncreature Kindred permanent.
        KeywordCohort::Subtype {
            kind,
            creature_only,
        } => (!creature_only || *creature) && types.0.has(types.1, kind.name()),
        KeywordCohort::Creatures => *creature,
        KeywordCohort::Attacking => *creature && world.attacking(id),
        KeywordCohort::WithCounter => {
            *creature && world.counter_count(id, CounterKind::PlusOne) != 0
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) enum LayerSixAction {
    InheritActivations {
        line: u16,
        donors: Vec<CardId>,
        spend_any_color: bool,
        filter: inherited_activations::AbilityFilter,
    },
    Remove,
    RemoveLandNonmana(std::rc::Rc<SharedAbilityRecipients>),
    RemovePlayerCreatures(Player, std::rc::Rc<SharedAbilityRecipients>),
    RemoveKeywordsAndGrant {
        keywords: Keywords,
        grants: Vec<LayerSixGrant>,
    },
    /// Losing the land card type removes its subtype-derived abilities only.
    RemoveSubtypeMana,
    GrantSelf(u64),
    /// Apply the effect of an acquired static ability that is still present.
    SelfGrantedKeywords {
        source: CardId,
        acquisition: u64,
        keywords: Keywords,
    },
    SelfGrantedMana {
        acquisition: u64,
        mana: GrantedManaAbility,
        activation: Option<GrantedAbilityKey>,
    },
    AcquiredStaticKeywords {
        source: CardId,
        acquisition: GrantedAbilityKey,
        keywords: Keywords,
    },
    RemoveAndGrant(Vec<LayerSixGrant>),
    /// CR305.7 removes rules-text/copiable abilities, but not grants from other effects.
    RemovePrintedAndGrant(Vec<LayerSixGrant>),
    /// A standalone, non-counted keyword on controlled creatures with +1/+1 counters.
    PlusOneKeywords(crate::cards::CounterGrant),
    /// A keyword grant on one side, or a prohibition for all its creatures.
    CreatureKeywords {
        player: Player,
        cohort: KeywordCohort,
        keywords: Keywords,
        prohibit: bool,
        exclude: Option<CardId>,
    },
    SharedActivation {
        recipients: ActivationRecipients,
        grant: GrantedAbilityKey,
    },
    GrantEach(Vec<LayerSixGrant>),
    Grant {
        keywords: Keywords,
        abilities: Vec<GrantedAbilityKey>,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct LayerSixEffect {
    /// None for resolution-created effects, which survive their source's loss.
    pub provider: Option<CardId>,
    /// CR613.6: an effect that already started in an earlier layer continues.
    pub started_earlier: bool,
    pub timestamp: u64,
    pub recipients: Vec<CardId>,
    pub action: LayerSixAction,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct LayerSixResult {
    pub objects: legality_work::Rows<LayerSixObject>,
    pub shared_activations: Option<Box<SharedActivations>>,
    /// A static effect that starts in layer6 keeps its later-layer fragments.
    pub started: legality_work::Rows<bool>,
}

impl LayerSixResult {
    /// Check possession without expanding the providers or testing whether
    /// their nonmana activations can be paid for. The newest slot in each
    /// group suffices because ability loss clears an entire prefix.
    pub(super) fn has_shared_activation(&self, id: CardId, controller: Player) -> bool {
        self.shared_activations.as_ref().is_some_and(|shared| {
            let groups = &shared.groups[controller.index()];
            legality_work::charge(groups.len());
            groups
                .values()
                .any(|group| group.surviving(group.first_for(id)).next().is_some())
        })
    }
}

/// Keep one ordered list per printed nonmana template. An ability loss is
/// one cutoff across all such lists. Ordinary grant rows retain their position
/// between shared rows so a frozen view still has the exact layer-six order.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct SharedActivations {
    pub groups: [std::collections::BTreeMap<(Card, u16), SharedActivationGroup>; 2],
    next: usize,
    ordinary: legality_work::Rows<legality_work::Rows<usize>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug)]
pub(super) struct SharedActivationGroup {
    recipients: ActivationRecipients,
    pub rows: legality_work::Rows<(usize, GrantedAbilityKey)>,
    positions: linear::IdIndex,
    starts: legality_work::Rows<usize>,
}

impl SharedActivationGroup {
    pub(super) fn first_for(&self, id: CardId) -> usize {
        self.starts[id as usize]
    }

    pub(super) fn position(&self, source: ObjectRef) -> Option<usize> {
        self.positions.get(linear::identity(Some(source)))
    }

    /// Walk only the surviving suffix. Rows belonging to other recipients or
    /// erased by ability loss should cost nothing beyond a single lookup.
    pub(super) fn surviving(
        &self,
        first: usize,
    ) -> impl Iterator<Item = &(usize, GrantedAbilityKey)> {
        (0..self.rows.len())
            .rev()
            .map(|i| &self.rows[i])
            .take_while(move |(slot, _)| *slot >= first)
    }
}

impl SharedActivations {
    fn add(&mut self, recipients: ActivationRecipients, grant: GrantedAbilityKey) {
        let GrantedAbilityKind::ActivatedTemplate(index) = grant.kind else {
            unreachable!("shared activation template");
        };
        let group = self.groups[grant.grantor_controller.index()]
            .entry((grant.granting_card, index))
            .or_insert_with(|| SharedActivationGroup {
                recipients,
                rows: Default::default(),
                positions: Default::default(),
                starts: Default::default(),
            });
        group
            .positions
            .insert(linear::identity(Some(grant.source)), self.next);
        group.rows.push((self.next, grant));
        self.next += 1;
    }

    fn record_ordinary(&mut self, id: CardId, count: usize) {
        let positions = &mut self.ordinary[id as usize];
        legality_work::charge(count.saturating_sub(positions.len()));
        for _ in positions.len()..count {
            positions.push(self.next);
        }
    }

    pub(super) fn ordered_for<'a>(
        &'a self,
        id: CardId,
        actor: Player,
        ordinary: &'a [GrantedAbilityKey],
    ) -> Vec<(u128, &'a GrantedAbilityKey)> {
        let mut ordered: Vec<_> = ordinary
            .iter()
            .zip(&self.ordinary[id as usize])
            .map(|(grant, &slot)| ((slot as u128) << 1, grant))
            .collect();
        let groups = &self.groups[actor.index()];
        legality_work::charge(groups.len());
        for group in groups.values() {
            ordered.extend(
                group
                    .surviving(group.first_for(id))
                    .map(|(slot, grant)| (((*slot as u128) << 1) | 1, grant)),
            );
        }
        linear::order(&mut ordered, |&(slot, _)| slot);
        ordered
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug)]
pub(super) enum ActivationRecipients {
    ControlledCreatureSubtype(&'static str),
    GraveyardCreature,
}

impl ActivationRecipients {
    fn receives_shared_activation<W: ability_world::CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        id: CardId,
        seat: usize,
    ) -> bool {
        let object = world.object(id);
        match self {
            Self::ControlledCreatureSubtype(subtype) => {
                object.zone == Zone::Battlefield
                    && object.controller.index() == seat
                    && world.kinds(id) & crate::cards::CREATURE_KIND != 0
                    && world.subtypes(id).has(world.definition(id), subtype)
            }
            Self::GraveyardCreature => {
                object.zone == Zone::Graveyard
                    && object.owner.index() == seat
                    && object.is_card()
                    && world.kinds(id) & crate::cards::CREATURE_KIND != 0
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LayerSixEffect {
    fn shared_keywords(&self) -> bool {
        matches!(
            self.action,
            LayerSixAction::PlusOneKeywords(_) | LayerSixAction::CreatureKeywords { .. }
        )
    }

    fn active(&self, objects: &[LayerSixObject]) -> bool {
        self.started_earlier || self.provider.is_none_or(|id| objects[id as usize].printed)
    }

    fn shared_removal(&self) -> Option<(usize, &std::rc::Rc<SharedAbilityRecipients>)> {
        match &self.action {
            LayerSixAction::RemoveLandNonmana(lands) => Some((0, lands)),
            LayerSixAction::RemovePlayerCreatures(player, creatures) => {
                Some((1 + player.index(), creatures))
            }
            _ => None,
        }
    }

    pub(super) fn recipients(&self) -> &[CardId] {
        self.shared_removal()
            .map_or(&self.recipients, |(_, recipients)| &recipients.rows)
    }

    pub(super) fn contains_recipient(&self, id: CardId) -> bool {
        self.shared_removal().map_or_else(
            || self.recipients.contains(&id),
            |(_, rows)| rows.contains(id),
        )
    }

    fn grants(&self) -> &[LayerSixGrant] {
        match &self.action {
            LayerSixAction::GrantEach(rows)
            | LayerSixAction::RemoveAndGrant(rows)
            | LayerSixAction::RemovePrintedAndGrant(rows)
            | LayerSixAction::RemoveKeywordsAndGrant { grants: rows, .. } => rows,
            _ => &[],
        }
    }

    /// CR 613.8. Test the change in membership, including losing a
    /// qualifying ability. Merely granting another instance adds no dependency.
    fn changes_keyword_presence<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
        object: &LayerSixObject,
        keyword: Keywords,
    ) -> bool {
        let before = object.keywords;
        let mut after = before;
        if let LayerSixAction::CreatureKeywords {
            player,
            cohort,
            keywords,
            prohibit,
            exclude,
        } = self.action
            && exclude != Some(id)
            && world.object(id).zone == Zone::Battlefield
            && world.object(id).controller == player
            && keyword_membership(world, id)(cohort)
        {
            after = if prohibit {
                after.without(removed_keywords(keywords))
            } else {
                after.union(keywords)
            };
        }
        if let LayerSixAction::PlusOneKeywords(grant) = self.action
            && world.object(id).zone == Zone::Battlefield
            && let Some(keywords) = ability_evaluation::counter_keywords(
                world,
                world.reference(self.provider.or_rollback("counter keyword source")),
                id,
                grant,
            )
        {
            after = after.union(keywords);
        }
        if self.contains_recipient(id) {
            match self.action {
                LayerSixAction::Remove
                | LayerSixAction::RemoveLandNonmana(_)
                | LayerSixAction::RemovePlayerCreatures(..)
                | LayerSixAction::RemoveAndGrant(_) => after = Keywords::NONE,
                LayerSixAction::RemovePrintedAndGrant(_) => after = object.granted_keywords,
                LayerSixAction::RemoveKeywordsAndGrant { keywords, .. } => {
                    after = after.without(keywords)
                }
                LayerSixAction::Grant { keywords, .. }
                | LayerSixAction::AcquiredStaticKeywords { keywords, .. }
                | LayerSixAction::SelfGrantedKeywords { keywords, .. } => {
                    after = after.union(keywords)
                }
                _ => {}
            }
        }
        for row in self.grants() {
            if row.recipient == id && row.condition.applies(world, id, object) {
                after = after.union(row.keywords);
            }
        }
        after.without(object.prohibited_keywords).contains(keyword) != before.contains(keyword)
    }

    fn changes_toxic_presence<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
        object: &LayerSixObject,
    ) -> bool {
        let recipient = self.contains_recipient(id);
        let removes = recipient
            && matches!(
                self.action,
                LayerSixAction::Remove
                    | LayerSixAction::RemoveLandNonmana(_)
                    | LayerSixAction::RemovePlayerCreatures(..)
                    | LayerSixAction::RemoveAndGrant(_)
            );
        let removes_printed =
            removes || recipient && matches!(self.action, LayerSixAction::RemovePrintedAndGrant(_));
        let adds = self
            .grants()
            .iter()
            .any(|row| row.recipient == id && row.toxic > 0);
        if !removes_printed && !adds {
            return false;
        }
        let printed = intrinsic_toxic(world, id, object);
        let acquired = object.granted_toxic != 0;
        (printed || acquired) != (adds || printed && !removes_printed || acquired && !removes)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn intrinsic_toxic<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    object: &LayerSixObject,
) -> bool {
    if !object.printed || world.face_down(id) {
        return false;
    }
    let recipe = world.recipe(id);
    recipe.definition.printed_toxic() != 0 || recipe.exceptions.add_toxic != 0
}

/// Find a dependency-free component, with timestamp order ONLY inside an actual
/// cycle. In particular an older dependent outside a cycle must still wait.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn next_effect(pending: &[bool], dependencies: &[Vec<usize>], times: &[u64]) -> usize {
    // Iterative Kosaraju avoids a call-stack limit on large legal effect sets.
    let n = pending.len();
    let mut seen = legality_work::table(false, n);
    let mut finished = Vec::new();
    for root in 0..n {
        if !pending[root] || seen[root] {
            continue;
        }
        seen[root] = true;
        let mut stack = vec![(root, 0)];
        while let Some((node, edge)) = stack.last_mut() {
            if let Some(&next) = dependencies[*node].get(*edge) {
                *edge += 1;
                if !seen[next] {
                    seen[next] = true;
                    stack.push((next, 0));
                }
            } else {
                finished.push(*node);
                stack.pop();
            }
        }
    }
    let mut reverse = legality_work::table(Vec::new(), n);
    for (from, edges) in dependencies.iter().enumerate() {
        for &to in edges {
            reverse[to].push(from);
        }
    }
    let mut components = legality_work::table(usize::MAX, n);
    let mut count = 0;
    for root in finished.into_iter().rev() {
        if components[root] != usize::MAX {
            continue;
        }
        components[root] = count;
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            for &next in &reverse[node] {
                if components[next] == usize::MAX {
                    components[next] = count;
                    stack.push(next);
                }
            }
        }
        count += 1;
    }
    let mut waiting = legality_work::table(false, count);
    for (from, edges) in dependencies.iter().enumerate() {
        for &to in edges {
            if components[from] != components[to] {
                waiting[components[from]] = true;
            }
        }
    }
    (0..n)
        .filter(|&i| pending[i] && !waiting[components[i]])
        .min_by_key(|&i| (times[i], i))
        .or_rollback("nonempty dependency graph has a sink component")
}

// No other effect can change a qualifying keyword or toxic ability of an
// observed recipient. A row can still depend on an earlier row of its own
// effect, whose order is unchanged.
fn conditional_grants_are_disjoint(
    effects: &[LayerSixEffect],
    readers: &linear::IdMap<Option<usize>>,
) -> bool {
    effects.iter().enumerate().all(|(i, effect)| {
        let independent = |id: CardId| {
            readers
                .get(u128::from(id))
                .copied()
                .flatten()
                .is_none_or(|reader| reader == i)
        };
        match &effect.action {
            LayerSixAction::PlusOneKeywords(_) | LayerSixAction::CreatureKeywords { .. } => false,
            LayerSixAction::Grant { keywords, .. } if *keywords != Keywords::NONE => {
                legality_work::charge(effect.recipients.len());
                effect.recipients.iter().copied().all(independent)
            }
            LayerSixAction::GrantEach(rows) => {
                legality_work::charge(rows.len());
                rows.iter().all(|row| {
                    row.keywords == Keywords::NONE && row.toxic == 0 || independent(row.recipient)
                })
            }
            _ => true,
        }
    })
}

// Preserve timestamp order when effects cannot remove a provider or change
// another effect's qualifying abilities. An acquired keyword can wait until
// after its grant when no removal or conditional grant can observe the change.
fn independent_grants(
    effects: &[LayerSixEffect],
    objects: &[LayerSixObject],
) -> Option<std::vec::IntoIter<usize>> {
    let mut shared_removals = [None; 3];
    let mut exact_removals = linear::IdSet::default();
    let mut has_exact_removal = false;
    legality_work::layer_six_dependency_rows(effects.len());
    for effect in effects {
        if let Some((index, rows)) = effect.shared_removal() {
            if let Some(previous) = shared_removals[index]
                && !std::rc::Rc::ptr_eq(previous, rows)
            {
                return None;
            }
            shared_removals[index] = Some(rows);
        } else if matches!(
            effect.action,
            LayerSixAction::Remove
                | LayerSixAction::RemoveAndGrant(_)
                | LayerSixAction::RemovePrintedAndGrant(_)
        ) {
            // Disjoint Auras can remove abilities without changing which
            // providers survive. Test their combined recipient set once.
            has_exact_removal = true;
            legality_work::charge(effect.recipients.len());
            legality_work::layer_six_dependency_rows(effect.recipients.len());
            for &recipient in &effect.recipients {
                exact_removals.insert(recipient);
            }
        }
    }
    let shared_membership = |recipient| {
        shared_removals
            .iter()
            .flatten()
            .any(|rows| rows.contains(recipient))
    };
    let has_shared_removal = shared_removals.iter().any(Option::is_some);
    let mut order = Vec::new();
    let mut acquired = Vec::new();
    let mut conditional_readers = linear::IdMap::<Option<usize>>::default();
    let mut skipped_self_grants = false;
    let mut has_live_nonremover = false;
    for (i, effect) in effects.iter().enumerate() {
        legality_work::layer_six_dependency_rows(1);
        if !effect.active(objects)
            || !effect.started_earlier
                && has_exact_removal
                && effect
                    .provider
                    .is_some_and(|id| exact_removals.contains(id))
        {
            return None;
        }
        if !effect.started_earlier
            && let Some(provider) = effect.provider.filter(|&id| shared_membership(id))
        {
            // A shared keyword effect cannot start before the remover that
            // disables its provider. If a remover is itself suppressed,
            // its own check in this pass rejects the independent order.
            if effect.shared_keywords() {
                continue;
            }
            // Other printed grants may be omitted only for self-only
            // keywords when no other live effect could observe them.
            let LayerSixAction::GrantEach(rows) = &effect.action else {
                return None;
            };
            if has_live_nonremover
                || !shared_removals[1..]
                    .iter()
                    .flatten()
                    .any(|recipients| recipients.contains(provider))
            {
                return None;
            }
            legality_work::charge(rows.len());
            legality_work::layer_six_dependency_rows(rows.len());
            if !rows.iter().all(|row| {
                row.recipient == provider
                    && row.condition == GrantCondition::Always
                    && row.toxic == 0
                    && row.abilities.is_empty()
                    && row.mana.is_empty()
            }) {
                return None;
            }
            skipped_self_grants = true;
            continue;
        }
        if effect.shared_removal().is_none() {
            if skipped_self_grants {
                return None;
            }
            has_live_nonremover = true;
        }
        match &effect.action {
            LayerSixAction::Grant { .. }
            | LayerSixAction::GrantSelf(_)
            | LayerSixAction::SharedActivation { .. }
            | LayerSixAction::PlusOneKeywords(_)
            | LayerSixAction::CreatureKeywords { .. } => {}
            LayerSixAction::Remove
            | LayerSixAction::RemoveLandNonmana(_)
            | LayerSixAction::RemovePlayerCreatures(..) => {}
            LayerSixAction::RemoveAndGrant(rows) | LayerSixAction::RemovePrintedAndGrant(rows) => {
                legality_work::charge(rows.len());
                if rows
                    .iter()
                    .any(|row| row.condition != GrantCondition::Always)
                {
                    return None;
                }
            }
            LayerSixAction::GrantEach(rows) => {
                legality_work::charge(rows.len());
                for row in rows
                    .iter()
                    .filter(|row| row.condition != GrantCondition::Always)
                {
                    if !has_shared_removal || has_exact_removal || shared_membership(row.recipient)
                    {
                        return None;
                    }
                    let reader = conditional_readers.entry(u128::from(row.recipient));
                    if *reader.get_or_insert(i) != i {
                        return None;
                    }
                }
            }
            LayerSixAction::AcquiredStaticKeywords {
                source,
                acquisition,
                ..
            } => {
                if has_shared_removal || has_exact_removal {
                    return None;
                }
                acquired.push((i, *source, acquisition));
                continue;
            }
            _ => return None,
        }
        order.push(i);
    }
    if !conditional_readers.values().is_empty()
        && !conditional_grants_are_disjoint(effects, &conditional_readers)
    {
        return None;
    }
    linear::order(&mut order, |&i| u128::from(effects[i].timestamp));
    if !acquired.is_empty() {
        // Index each printed grant by provider, recipient and fragment.
        // Check the complete key (including generation and timestamp)
        // before treating the acquired keyword as certain to start.
        let key = |id: CardId, grant: &GrantedAbilityKey| {
            let (line, part) = grant.fragment?;
            Some(
                (u128::from(grant.source.card) << 64)
                    | (u128::from(id) << 32)
                    | (u128::from(line) << 16)
                    | u128::from(part),
            )
        };
        let mut grants = linear::IdMap::<Option<&GrantedAbilityKey>>::default();
        for effect in effects {
            for row in effect.grants() {
                for grant in &row.abilities {
                    if let Some(slot) = key(row.recipient, grant) {
                        *grants.entry(slot) = Some(grant);
                    }
                }
            }
        }
        for (i, source, grant) in acquired {
            if grants.get(key(source, grant)?).copied().flatten() != Some(grant) {
                return None;
            }
            order.push(i);
        }
    }
    Some(order.into_iter())
}

/// All members of a cohort gain the keyword at its first grant except,
/// possibly, that grant's own source. Only the first grant which reaches
/// that one exception can change membership again.
#[derive(Clone, Copy, Default)]
struct FirstKeywordGrant {
    first: Option<(usize, Option<CardId>)>,
    exception: Option<usize>,
}

impl FirstKeywordGrant {
    fn record(&mut self, slot: usize, exclude: Option<CardId>) {
        if let Some((_, Some(id))) = self.first {
            if exclude != Some(id) {
                self.exception.get_or_insert(slot);
            }
        } else if self.first.is_none() {
            self.first = Some((slot, exclude));
        }
    }

    fn for_recipient(self, id: CardId) -> Option<usize> {
        let (first, exclude) = self.first?;
        if exclude == Some(id) {
            self.exception
        } else {
            Some(first)
        }
    }
}

struct WatchedKeyword {
    keyword: Keywords,
    cohorts: BTreeMap<KeywordCohort, [FirstKeywordGrant; 2]>,
}

/// With only additive grants a single-keyword reader waits until the last
/// change in its qualifying recipients. After that, redundant grants cannot
/// delay it. Preserve the timestamp order of all newly released readers,
/// including where their visible abilities fall among unrelated grants.
fn independent_keyword_readers<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    effects: &[LayerSixEffect],
    objects: &[LayerSixObject],
) -> Option<Vec<usize>> {
    let mut watched = Keywords::NONE;
    let mut ordinary = Keywords::NONE;
    let mut changes = Vec::new();
    let mut shared = false;
    legality_work::layer_six_dependency_rows(effects.len());
    for effect in legality_work::rows(effects) {
        if !effect.active(objects) {
            return None;
        }
        match &effect.action {
            LayerSixAction::PlusOneKeywords(_)
            | LayerSixAction::CreatureKeywords {
                prohibit: false, ..
            } => shared = true,
            LayerSixAction::SharedActivation { .. } => {}
            LayerSixAction::GrantEach(rows) => {
                for row in legality_work::rows(rows) {
                    match row.condition {
                        GrantCondition::Always => {}
                        GrantCondition::Keyword(keyword) if keyword.is_single_keyword() => {
                            if !watched.contains(keyword) {
                                watched = watched.union(keyword);
                                changes.push(WatchedKeyword {
                                    keyword,
                                    cohorts: BTreeMap::new(),
                                });
                            }
                        }
                        _ => return None,
                    }
                    ordinary = ordinary.union(row.keywords);
                }
            }
            _ => return None,
        }
    }
    // A change from another reader or an ordinary, per-recipient effect
    // needs the full dependency calculation.
    if ordinary.intersects(watched) {
        return None;
    }
    let mut order: Vec<_> = (0..effects.len()).collect();
    linear::order(&mut order, |&i| u128::from(effects[i].timestamp));
    if !shared {
        return Some(order);
    }
    // There is at most one entry per keyword bit, independent of board size.
    for (slot, &i) in legality_work::rows(&order).iter().enumerate() {
        let effect = &effects[i];
        let (actor, keywords, exclude, cohort) = match effect.action {
            LayerSixAction::CreatureKeywords {
                player,
                cohort,
                keywords,
                exclude,
                ..
            } => (player, keywords, exclude, cohort),
            LayerSixAction::PlusOneKeywords(grant) => {
                let source = effect.provider.or_rollback("counter keyword source");
                let controller = world.object(source).controller;
                if grant.own_turn && world.game().state.active != controller {
                    continue;
                }
                (
                    controller,
                    grant.keywords,
                    grant.other.then_some(source),
                    KeywordCohort::WithCounter,
                )
            }
            _ => continue,
        };
        legality_work::charge(changes.len());
        for change in &mut changes {
            if keywords.contains(change.keyword) {
                change.cohorts.entry(cohort).or_default()[actor.index()].record(slot, exclude);
            }
        }
    }
    let mut position = legality_work::table(0u128, effects.len());
    for (slot, &i) in legality_work::rows(&order).iter().enumerate() {
        // Even positions retain the original timestamp order. An earlier
        // reader waiting on that position goes immediately after it.
        position[i] = (slot as u128) << 1;
        for row in legality_work::rows(effects[i].grants()) {
            let GrantCondition::Keyword(keyword) = row.condition else {
                continue;
            };
            let id = row.recipient;
            let object = &objects[id as usize];
            if object.keywords.contains(keyword)
                || object.prohibited_keywords.intersects(keyword)
                || world.object(id).zone != Zone::Battlefield
            {
                continue;
            }
            let change = legality_work::rows(&changes)
                .iter()
                .find(|row| row.keyword == keyword)?;
            let seat = world.object(id).controller.index();
            // A recipient may belong to several cohorts. Only its first
            // qualifying grant changes membership for this reader.
            legality_work::charge(change.cohorts.len());
            let qualifies = keyword_membership(world, id);
            let earliest = change
                .cohorts
                .iter()
                .filter_map(|(cohort, sides)| {
                    sides[seat].for_recipient(id).filter(|_| qualifies(*cohort))
                })
                .min();
            if let Some(first) = earliest {
                position[i] = position[i].max(((first as u128) << 1) | 1);
            }
        }
    }
    linear::order(&mut order, |&i| position[i]);
    Some(order)
}

/// Effects that already started in an earlier layer have no provider
/// dependency here. With only unconditional rows, their changes still
/// apply in timestamp order, including unconditional ability removal.
fn earlier_unconditional_effects(effects: &[LayerSixEffect]) -> Option<std::vec::IntoIter<usize>> {
    if !effects.iter().all(|effect| {
        legality_work::layer_six_dependency_rows(1);
        effect.started_earlier
            && match &effect.action {
                LayerSixAction::Remove | LayerSixAction::RemoveSubtypeMana => true,
                LayerSixAction::GrantEach(rows)
                | LayerSixAction::RemoveAndGrant(rows)
                | LayerSixAction::RemovePrintedAndGrant(rows) => rows
                    .iter()
                    .all(|row| row.condition == GrantCondition::Always),
                _ => false,
            }
    }) {
        return None;
    }
    let mut order: Vec<_> = (0..effects.len()).collect();
    linear::order(&mut order, |&i| u128::from(effects[i].timestamp));
    Some(order.into_iter())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_layer_six<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    mut objects: Vec<LayerSixObject>,
    effects: &[LayerSixEffect],
) -> LayerSixResult {
    let donors = inherited_activations::DonorInventories::new(world, effects);
    let donor_changes = |effect, donor, objects: &[LayerSixObject], filter| {
        donors.effect_changes_abilities(world, effect, donor, objects, filter)
    };
    let merged = inherited_activations::has_merged_activations(world);
    let mut inherited_slots = if donors.is_empty() && !merged {
        Vec::new()
    } else {
        world.borrowed_slots().to_vec()
    };
    if merged {
        inherited_activations::seed_merged_activations(world, &mut objects, &mut inherited_slots);
    }
    let retained_self_mana = if effects
        .iter()
        .any(|e| matches!(e.action, LayerSixAction::RemoveLandNonmana(_)))
    {
        let mut retained = linear::IdSet::default();
        if let Some(grants) = &world.game().state.self_granted_abilities {
            for row in grants.iter() {
                if row.kind.activation().is_some_and(|slot| {
                    row.granting_card
                        .activation(slot)
                        .mana_production()
                        .is_some()
                }) {
                    retained
                        .insert((u128::from(row.recipient.card) << 64) | u128::from(row.timestamp));
                }
            }
        }
        Some(retained)
    } else {
        None
    };
    let mut pending = legality_work::table(true, effects.len());
    let mut started = legality_work::table(false, effects.len());
    let times: Vec<_> = effects.iter().map(|e| e.timestamp).collect();
    let mut dependency_work = legality_work::table((0usize, 0usize), effects.len());
    let mut independent =
        independent_grants(effects, &objects).or_else(|| earlier_unconditional_effects(effects));
    let mut preceding_removals = [None; 3];
    let mut shared_keywords = false;
    let mut share_activations = false;
    let mut keyword_readers = false;
    let mut keyword_order = Vec::new();
    for (effect, work) in effects.iter().zip(&mut dependency_work) {
        shared_keywords |= effect.shared_keywords();
        let grants = effect.grants();
        let shared_membership = effect.shared_removal().is_some();
        let mut width = 1usize
            .saturating_add(if shared_membership {
                0
            } else {
                effect.recipients().len()
            })
            .saturating_add(grants.len());
        // Source and acquired-ability checks traverse disjoint recipient and
        // grant lists. Each conditional recipient and donor can inspect both.
        let mut probes = 1usize;
        share_activations |= matches!(effect.action, LayerSixAction::SharedActivation { .. });
        legality_work::charge(grants.len());
        for row in grants {
            width = width
                .saturating_add(row.abilities.len())
                .saturating_add(row.mana.len());
            keyword_readers |= matches!(row.condition, GrantCondition::Keyword(_));
            probes = probes.saturating_add(usize::from(row.condition != GrantCondition::Always));
        }
        if let LayerSixAction::Grant { abilities, .. } = &effect.action {
            width = width.saturating_add(abilities.len());
            legality_work::product(abilities.len(), effect.recipients().len());
        }
        if let LayerSixAction::InheritActivations { donors, .. } = &effect.action {
            probes = probes.saturating_add(donors.len());
        }
        legality_work::charge(width);
        *work = (width, probes);
    }
    let mut shared_activations = share_activations.then(|| {
        Box::new(SharedActivations {
            groups: Default::default(),
            next: 0,
            ordinary: legality_work::table(legality_work::Rows::default(), objects.len()).into(),
        })
    });
    let mut removal_cutoff =
        legality_work::table(0usize, if share_activations { objects.len() } else { 0 });
    if keyword_readers && let Some(order) = independent_keyword_readers(world, effects, &objects) {
        if shared_keywords {
            apply_shared_keywords(world, &mut objects, effects, order.clone());
        }
        independent = Some(order.into_iter());
        // Only the ordinary rows are left to apply in the forward pass.
        shared_keywords = false;
        keyword_readers = false;
    }
    let defer_shared_keywords = shared_keywords && !keyword_readers;
    loop {
        let next =
            if let Some(order) = &mut independent {
                let Some(next) = order.next() else {
                    break;
                };
                next
            } else {
                // Abilities removed before their effect starts cannot supply an effect.
                // A source's earlier-layer effect or a resolving instruction is exempt.
                legality_work::product(effects.len(), 2);
                legality_work::layer_six_dependency_rows(effects.len().saturating_mul(2));
                for (i, effect) in effects.iter().enumerate() {
                    if pending[i] && !effect.active(&objects) {
                        pending[i] = false;
                    }
                }
                if !pending.iter().any(|&p| p) {
                    break;
                }
                let mut dependencies = legality_work::table(Vec::new(), effects.len());
                for (i, effect) in effects.iter().enumerate() {
                    let (_, probes) = dependency_work[i];
                    if !pending[i]
                        || (effect.started_earlier
                            && !matches!(effect.action, LayerSixAction::InheritActivations { .. })
                            && probes == 1)
                    {
                        continue;
                    }
                    let acquired = match effect.action {
                        LayerSixAction::SelfGrantedMana {
                            acquisition, mana, ..
                        } => Some((mana.source.card, acquisition)),
                        LayerSixAction::SelfGrantedKeywords {
                            source,
                            acquisition,
                            ..
                        } => Some((source, acquisition)),
                        _ => None,
                    };
                    let static_grant = match effect.action {
                        LayerSixAction::AcquiredStaticKeywords {
                            source,
                            acquisition,
                            ..
                        } => Some((source, acquisition)),
                        _ => None,
                    };
                    let Some(source) = effect
                        .provider
                        .or_else(|| acquired.map(|(source, _)| source))
                        .or_else(|| static_grant.map(|(source, _)| source))
                    else {
                        continue;
                    };
                    legality_work::charge(effects.len());
                    legality_work::layer_six_dependency_rows(effects.len());
                    for (j, other) in effects.iter().enumerate() {
                        if i == j || !pending[j] {
                            continue;
                        }
                        // Only distinct, pending pairs can probe dependencies.
                        // A cohort can inspect a timed singleton without
                        // obligating a scan of its own broad grant against itself.
                        let (other_width, _) = dependency_work[j];
                        legality_work::charge(effect.grants().len());
                        legality_work::product(other_width, probes);
                        let source_dependency = !effect.started_earlier
                            && other.contains_recipient(source)
                            && match other.action {
                                LayerSixAction::Remove
                                | LayerSixAction::RemoveLandNonmana(_)
                                | LayerSixAction::RemovePlayerCreatures(..)
                                | LayerSixAction::RemoveAndGrant(_) => true,
                                LayerSixAction::RemovePrintedAndGrant(_) => {
                                    acquired.is_none() && static_grant.is_none()
                                }
                                LayerSixAction::GrantSelf(timestamp) => acquired
                                    .is_some_and(|(_, acquisition)| timestamp == acquisition),
                                _ => false,
                            };
                        let gains_static_ability = static_grant.is_some_and(|(source, grant)| {
                            other.grants().iter().any(|row| {
                                row.recipient == source && row.abilities.contains(&grant)
                            })
                        });
                        let donor_dependency = match &effect.action {
                            LayerSixAction::InheritActivations {
                                donors: observed,
                                filter,
                                ..
                            } => observed
                                .iter()
                                .any(|&donor| donor_changes(other, donor, &objects, *filter)),
                            _ => false,
                        };
                        let grant_dependency = effect.grants().iter().any(|row| {
                            let object = &objects[row.recipient as usize];
                            match row.condition {
                                GrantCondition::Always => false,
                                GrantCondition::Toxic => {
                                    other.changes_toxic_presence(world, row.recipient, object)
                                }
                                GrantCondition::Keyword(keyword) => other.changes_keyword_presence(
                                    world,
                                    row.recipient,
                                    object,
                                    keyword,
                                ),
                            }
                        });
                        if source_dependency
                            || gains_static_ability
                            || donor_dependency
                            || grant_dependency
                        {
                            dependencies[i].push(j);
                        }
                    }
                }
                next_effect(&pending, &dependencies, &times)
            };
        let effect = &effects[next];
        pending[next] = false;
        // Deferred grants do not restore any ability in this forward pass.
        // Still record each intervening removal at its actual position so
        // it can erase earlier grants in the reverse pass.
        if defer_shared_keywords {
            keyword_order.push(next);
        }
        if let Some((domain, recipients)) = effect.shared_removal() {
            // Once selected by dependency order, pure removals cannot restore
            // anything cleared by the same cohort since the last grant.
            let rows = std::rc::Rc::as_ptr(recipients);
            if preceding_removals[domain].replace(rows) == Some(rows) {
                started[next] = true;
                continue;
            }
            legality_work::charge(recipients.rows.len());
            if domain != 0 {
                legality_work::enchanted_player_layer_rows(recipients.rows.len());
            }
        } else if !defer_shared_keywords || !effect.shared_keywords() {
            preceding_removals = [None; 3];
        }
        if let LayerSixAction::AcquiredStaticKeywords {
            source,
            acquisition,
            keywords,
        } = effect.action
        {
            if independent.is_some() || objects[source as usize].grants.contains(&acquisition) {
                started[next] = true;
                for &recipient in effect.recipients() {
                    objects[recipient as usize].grant_keywords(keywords);
                }
            }
            continue;
        }
        started[next] = true;
        if let LayerSixAction::SharedActivation { recipients, grant } = effect.action {
            shared_activations
                .as_mut()
                .or_rollback("shared grants")
                .add(recipients, grant);
            continue;
        }
        if let Some(shared) = &mut shared_activations
            && matches!(
                effect.action,
                LayerSixAction::Remove
                    | LayerSixAction::RemoveAndGrant(_)
                    | LayerSixAction::RemovePlayerCreatures(..)
                    | LayerSixAction::RemoveLandNonmana(_)
            )
        {
            for &id in legality_work::rows(effect.recipients()) {
                removal_cutoff[id as usize] = shared.next;
                shared.ordinary[id as usize].clear();
            }
        }
        if let LayerSixAction::CreatureKeywords {
            player,
            cohort,
            keywords,
            prohibit,
            exclude,
        } = effect.action
        {
            if keyword_readers {
                legality_work::charge(objects.len());
                for (i, object) in objects.iter_mut().enumerate() {
                    let id = i as CardId;
                    let target = world.object(id);
                    if exclude != Some(id)
                        && target.zone == Zone::Battlefield
                        && target.controller == player
                        && keyword_membership(world, id)(cohort)
                    {
                        if prohibit {
                            object.prohibit_keywords(keywords);
                        } else {
                            object.grant_keywords(keywords);
                        }
                    }
                }
            }
            continue;
        }
        if let LayerSixAction::PlusOneKeywords(grant) = effect.action {
            if keyword_readers {
                // A dependent grant must see each change as it happens.
                let source = world.reference(effect.provider.or_rollback("counter keyword source"));
                legality_work::charge(objects.len());
                for (i, object) in objects.iter_mut().enumerate() {
                    let id = i as CardId;
                    if world.object(id).zone == Zone::Battlefield
                        && let Some(keywords) =
                            ability_evaluation::counter_keywords(world, source, id, grant)
                    {
                        object.grant_keywords(keywords);
                    }
                }
            }
            continue;
        }
        if let LayerSixAction::InheritActivations {
            line,
            donors: sources,
            spend_any_color,
            filter,
        } = &effect.action
        {
            let origin = world.ability_origin(effect.provider.or_rollback("granting source"));
            for &recipient in effect.recipients() {
                donors.inherit(
                    world,
                    recipient,
                    sources,
                    (*line, *spend_any_color, *filter, origin),
                    &mut objects,
                    &mut inherited_slots,
                );
            }
            continue;
        }
        if let LayerSixAction::RemovePrintedAndGrant(_) = &effect.action {
            for &recipient in effect.recipients() {
                let object = &mut objects[recipient as usize];
                object.printed = false;
                object.printed_mana = false;
                object.printed_keywords = Keywords::NONE;
                object.keywords = object.granted_keywords;
                object.decayed_instances = object.granted_decayed_instances;
                object.riot_instances = object.granted_riot_instances;
                object.mana.retain(|ability| !ability.subtype_derived);
                object.inherited.retain(|ability| {
                    !ability
                        .inherited
                        .is_some_and(inherited_activations::Acquisition::is_copiable)
                });
            }
        }
        if let LayerSixAction::RemoveAndGrant(_) = &effect.action {
            for &recipient in effect.recipients() {
                let object = &mut objects[recipient as usize];
                object.printed = false;
                object.printed_mana = false;
                object.clear_keywords();
                object.grants.clear();
                object.self_grants.clear();
                object.mana.clear();
                object.inherited.clear();
            }
        }
        if let LayerSixAction::RemoveKeywordsAndGrant { keywords, .. } = &effect.action {
            let keywords = removed_keywords(*keywords);
            for &recipient in effect.recipients() {
                let object = &mut objects[recipient as usize];
                object.keywords = object.keywords.without(keywords);
                object.printed_keywords = object.printed_keywords.without(keywords);
                object.granted_keywords = object.granted_keywords.without(keywords);
                if keywords.contains(Keywords::DECAYED) {
                    object.decayed_instances = 0;
                    object.granted_decayed_instances = 0;
                }
                if keywords.contains(Keywords::RIOT) {
                    object.riot_instances = 0;
                    object.granted_riot_instances = 0;
                }
            }
        }
        if let LayerSixAction::GrantEach(rows)
        | LayerSixAction::RemoveKeywordsAndGrant { grants: rows, .. }
        | LayerSixAction::RemoveAndGrant(rows)
        | LayerSixAction::RemovePrintedAndGrant(rows) = &effect.action
        {
            for row in rows {
                let object = &mut objects[row.recipient as usize];
                if !row.condition.applies(world, row.recipient, object) {
                    continue;
                }
                object.grant_keywords(row.keywords);
                object.granted_toxic = object
                    .granted_toxic
                    .checked_add(u64::from(row.toxic))
                    .capacity("toxic value exhausted");
                object.grants.append_rows(&row.abilities);
                if let Some(shared) = &mut shared_activations
                    && !row.abilities.is_empty()
                {
                    shared.record_ordinary(row.recipient, object.grants.len());
                }
                object.mana.append_rows(&row.mana);
            }
            continue;
        }
        if let LayerSixAction::SelfGrantedMana {
            acquisition,
            mana,
            activation,
        } = effect.action
        {
            if objects[mana.source.card as usize]
                .self_grants
                .contains(&acquisition)
            {
                for &recipient in effect.recipients() {
                    let object = &mut objects[recipient as usize];
                    object.mana.push(mana);
                    object.grants.extend(activation);
                    if let Some(shared) = &mut shared_activations
                        && activation.is_some()
                    {
                        shared.record_ordinary(recipient, object.grants.len());
                    }
                }
            }
            continue;
        }
        if let LayerSixAction::SelfGrantedKeywords {
            source,
            acquisition,
            keywords,
        } = effect.action
        {
            if objects[source as usize].self_grants.contains(&acquisition) {
                for &recipient in effect.recipients() {
                    objects[recipient as usize].grant_keywords(keywords);
                }
            }
            continue;
        }
        for &recipient in effect.recipients() {
            let object = &mut objects[recipient as usize];
            match &effect.action {
                LayerSixAction::GrantEach(_)
                | LayerSixAction::SharedActivation { .. }
                | LayerSixAction::PlusOneKeywords(_)
                | LayerSixAction::CreatureKeywords { .. }
                | LayerSixAction::RemoveAndGrant(_)
                | LayerSixAction::RemovePrintedAndGrant(_)
                | LayerSixAction::RemoveKeywordsAndGrant { .. }
                | LayerSixAction::InheritActivations { .. }
                | LayerSixAction::SelfGrantedMana { .. }
                | LayerSixAction::AcquiredStaticKeywords { .. }
                | LayerSixAction::SelfGrantedKeywords { .. } => unreachable!(),
                LayerSixAction::RemoveSubtypeMana => {
                    object.mana.retain(|ability| !ability.subtype_derived);
                }
                LayerSixAction::Remove | LayerSixAction::RemovePlayerCreatures(..) => {
                    object.printed = false;
                    object.printed_mana = false;
                    object.clear_keywords();
                    object.grants.clear();
                    object.self_grants.clear();
                    object.mana.clear();
                    object.inherited.clear();
                }
                LayerSixAction::RemoveLandNonmana(_) => {
                    legality_work::land_nonmana_rows(1);
                    object.printed = false;
                    object.clear_keywords();
                    object.grants.retain_mut(|grant| match grant.kind {
                        GrantedAbilityKind::ActivatedTemplate(slot) => grant
                            .granting_card
                            .activation(slot)
                            .mana_production()
                            .is_some(),
                        GrantedAbilityKind::LinkedExileActivations
                        | GrantedAbilityKind::LinkedExileManaActivations => {
                            grant.kind = GrantedAbilityKind::LinkedExileManaActivations;
                            true
                        }
                        _ => false,
                    });
                    if let Some(shared) = &mut shared_activations {
                        shared.record_ordinary(recipient, object.grants.len());
                    }
                    let retained = retained_self_mana
                        .as_ref()
                        .or_rollback("mana ability inventory");
                    object.self_grants.retain(|&time| {
                        retained.contains((u128::from(recipient) << 64) | u128::from(time))
                    });
                    object.inherited.retain(|ability| {
                        ability.mana.is_some() || ability.rules().mana_production().is_some()
                    });
                }
                LayerSixAction::GrantSelf(timestamp) => object.self_grants.push(*timestamp),
                LayerSixAction::Grant {
                    keywords,
                    abilities,
                } => {
                    object.grant_keywords(*keywords);
                    object.grants.append_rows(abilities);
                    if let Some(shared) = &mut shared_activations
                        && !abilities.is_empty()
                    {
                        shared.record_ordinary(recipient, object.grants.len());
                    }
                }
            }
        }
    }
    if !keyword_order.is_empty() {
        apply_shared_keywords(world, &mut objects, effects, keyword_order);
    }
    if let Some(shared) = &mut shared_activations {
        for (seat, groups) in shared.groups.iter_mut().enumerate() {
            legality_work::charge(groups.len());
            for group in groups.values_mut() {
                legality_work::charge(objects.len());
                group.starts = removal_cutoff
                    .iter()
                    .enumerate()
                    .map(|(i, &cutoff)| {
                        let id = i as CardId;
                        if group.recipients.receives_shared_activation(world, id, seat) {
                            cutoff
                        } else {
                            usize::MAX
                        }
                    })
                    .collect();
            }
        }
    }
    LayerSixResult {
        objects: objects.into(),
        shared_activations,
        started: started.into(),
    }
}

pub(super) fn removed_keywords(keywords: Keywords) -> Keywords {
    if keywords.contains(Keywords::HEXPROOF) {
        keywords.union(Keywords::HEXPROOF_ABILITIES)
    } else {
        keywords
    }
}

// For a given keyword a single "other" source misses only itself. Two
// distinct sources cover one another. Track these facts per recipient cohort.
struct CreatureGrants {
    seen: [Keywords; 2],
    all: [Keywords; 2],
    excluded: Vec<Keywords>,
}

impl CreatureGrants {
    fn new() -> Self {
        Self {
            seen: [Keywords::NONE; 2],
            all: [Keywords::NONE; 2],
            excluded: Vec::new(),
        }
    }

    fn add(&mut self, player: Player, keywords: Keywords, exclude: Option<CardId>) {
        let seat = player.index();
        if let Some(source) = exclude {
            legality_work::grow_with(&mut self.excluded, source as usize + 1, || Keywords::NONE);
            let own = &mut self.excluded[source as usize];
            self.all[seat] =
                self.all[seat].union(self.seen[seat].intersection(keywords).without(*own));
            *own = own.union(keywords);
        } else {
            self.all[seat] = self.all[seat].union(keywords);
        }
        self.seen[seat] = self.seen[seat].union(keywords);
    }

    fn for_recipient(&self, seat: usize, id: CardId) -> Keywords {
        let excluded = self
            .excluded
            .get(id as usize)
            .copied()
            .unwrap_or(Keywords::NONE);
        self.seen[seat].without(excluded).union(self.all[seat])
    }
}

/// Walk the selected effects in reverse order. At each removal only the
/// later grants survive.
/// The final pass visits each potential recipient once. No provider/recipient
/// product is needed, and the original per-provider start flags are preserved.
fn apply_shared_keywords<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    objects: &mut [LayerSixObject],
    effects: &[LayerSixEffect],
    order: Vec<usize>,
) {
    let mut grants = BTreeMap::<KeywordCohort, CreatureGrants>::new();
    let mut prohibited = [Keywords::NONE; 2];
    // None closes this recipient to all earlier grants. A partial loss
    // closes only the named keywords, even across several removals.
    let mut blocked = legality_work::table(Some(Keywords::NONE), objects.len());
    let apply = |id: CardId,
                 object: &mut LayerSixObject,
                 mask: Keywords,
                 grants: &BTreeMap<KeywordCohort, CreatureGrants>| {
        let row = world.object(id);
        let seat = row.controller.index();
        if row.zone != Zone::Battlefield {
            return;
        }
        legality_work::charge(grants.len());
        let qualifies = keyword_membership(world, id);
        let mut keywords = Keywords::NONE;
        for (cohort, group) in grants {
            let bonus = group.for_recipient(seat, id).without(mask);
            if bonus != Keywords::NONE && qualifies(*cohort) {
                keywords = keywords.union(bonus);
            }
        }
        if keywords != Keywords::NONE {
            object.grant_keywords(keywords);
        }
    };
    legality_work::charge(order.len());
    let mut closed = [None; 3];
    for index in order.into_iter().rev() {
        let effect = &effects[index];
        // The latest full removal already closed every recipient in this
        // immutable cohort, including across intervening grants.
        if let Some((domain, recipients)) = effect.shared_removal() {
            let rows = std::rc::Rc::as_ptr(recipients);
            if closed[domain].replace(rows) == Some(rows) {
                continue;
            }
            if domain == 0 {
                legality_work::land_nonmana_rows(recipients.rows.len());
            } else {
                legality_work::enchanted_player_layer_rows(recipients.rows.len());
            }
        }
        let removal = match effect.action {
            LayerSixAction::CreatureKeywords {
                player,
                cohort,
                keywords,
                prohibit,
                exclude,
            } => {
                if prohibit {
                    prohibited[player.index()] = prohibited[player.index()].union(keywords);
                } else {
                    grants
                        .entry(cohort)
                        .or_insert_with(CreatureGrants::new)
                        .add(player, keywords, exclude);
                }
                continue;
            }
            LayerSixAction::PlusOneKeywords(grant) => {
                let source = effect.provider.or_rollback("counter keyword source");
                let controller = world.object(source).controller;
                if grant.own_turn && world.game().state.active != controller {
                    continue;
                }
                grants
                    .entry(KeywordCohort::WithCounter)
                    .or_insert_with(CreatureGrants::new)
                    .add(controller, grant.keywords, grant.other.then_some(source));
                continue;
            }
            LayerSixAction::Remove
            | LayerSixAction::RemoveAndGrant(_)
            | LayerSixAction::RemoveLandNonmana(_)
            | LayerSixAction::RemovePlayerCreatures(..) => None,
            LayerSixAction::RemoveKeywordsAndGrant { keywords, .. } => {
                Some(removed_keywords(keywords))
            }
            // Removing only printed abilities leaves acquired keywords intact.
            _ => continue,
        };
        for &id in legality_work::rows(effect.recipients()) {
            let i = id as usize;
            if let Some(mask) = blocked[i] {
                apply(id, &mut objects[i], mask, &grants);
                blocked[i] = removal.map(|removed| mask.union(removed));
            }
        }
    }
    legality_work::charge(objects.len());
    for (i, object) in objects.iter_mut().enumerate() {
        if let Some(mask) = blocked[i] {
            apply(i as CardId, object, mask, &grants);
        }
        // A prohibition overrides every grant, regardless of timestamp.
        if prohibited != [Keywords::NONE; 2] {
            let id = i as CardId;
            let row = world.object(id);
            let mask = prohibited[row.controller.index()];
            if mask != Keywords::NONE && row.zone == Zone::Battlefield && world.kinds(id) & 1 != 0 {
                object.prohibit_keywords(mask);
            }
        }
    }
}
