//! Continuous restrictions are checked when declaring attackers and blockers.
use super::*;
use crate::cards::{BATTLE_KIND, BasicLandType, CREATURE_KIND, LAND_KIND, PLANESWALKER_KIND};

#[path = "engine_attack_defender_requirements.rs"]
mod defender_requirements;
use defender_requirements::{SpecificAttackRoutes, maximum_specific_attack_matching};

/// An immutable combat visit can query every creature repeatedly. Pool
/// active requirement groups by controller, subtype and exact attachment
/// once, retaining an exclusion for each "other" provider.
#[derive(Default)]
pub(super) struct StaticCombatRequirements {
    controlled: [usize; 2],
    // Per-incarnation declarations and goads are independent of the
    // recipient's printed abilities. Count each row once for this visit.
    individual: linear::IdMap<usize>,
    against_player: linear::IdMap<usize>,
    combat_locks: linear::IdSet,
    attack_locks: linear::IdSet,
    pub(super) aura_protection: linear::IdMap<u8>,
    attached: linear::IdMap<usize>,
    attached_blocks: linear::IdMap<usize>,
    attached_lures: linear::IdMap<usize>,
    all_defenders: linear::IdSet,
    defending_creatures: Vec<CardId>,
    company: linear::IdSet,
    needs_company: [bool; 2],
    pub(super) only_alone: linear::IdSet,
    has_only_alone: [bool; 2],
    required_types: [std::collections::BTreeSet<&'static str>; 2],
    needs_enchantment: linear::IdSet,
    defender_qualifies: [bool; 2],
    required_land_types: linear::IdMap<u8>,
    defender_land_types: [u8; 2],
    defender_permission: [bool; 2],
    modified_permission: [bool; 2],
    cannot_attack_now: linear::IdSet,
    // The keys come from printed subtype predicates. More copies of a
    // provider only update the corresponding counts and exact exceptions.
    subtypes: std::collections::BTreeMap<&'static str, SubtypeRequirements>,
}

#[derive(Default)]
struct SubtypeRequirements {
    counts: [usize; 2],
    exceptions: linear::IdMap<usize>,
}

impl StaticCombatRequirements {
    pub(super) fn new(game: &Game) -> Self {
        use crate::cards::StaticAbilityFragment as F;
        use ability_world::CharacteristicWorld;
        let mut rules = Self::default();
        let mut wanted_lands = 0u8;
        let mut aura_controllers = [false; 2];
        if let Some(combat) = &game.state.combat_rules {
            for &object in &combat.must_attack_this_combat {
                *rules.individual.entry(linear::identity(Some(object))) += 1;
            }
            for row in &combat.creature_requirements {
                if row.require_attack {
                    *rules.individual.entry(linear::identity(Some(row.blocker))) += 1;
                }
            }
        }
        if let Some(roles) = &game.state.roles {
            for row in &roles.source_linked_effects {
                use SourceLinkedEffectKind as Kind;
                let key = linear::identity(Some(row.recipient));
                // Keep attack-only restrictions separate so the same
                // recipient remains eligible to block. Validate both ends
                // of a link before sharing it across declaration probes.
                let locks = match row.kind {
                    Kind::ControlAndCombatLockWhileControlled
                    | Kind::ControlWithoutAbilitiesOrCombat
                    | Kind::CombatLockWhileSourceControlled
                    | Kind::CombatLockUntilCleanup
                    | Kind::CombatLockUntilNextTurn => Some(&mut rules.combat_locks),
                    Kind::AttackLockUntilNextTurn | Kind::AttackLockUntilCleanup => {
                        Some(&mut rules.attack_locks)
                    }
                    _ => None,
                };
                if let Some(locks) = locks {
                    if source_linked_effects::active(game, row) {
                        locks.insert(key);
                        rules.cannot_attack_now.insert(row.recipient.card);
                    }
                    continue;
                }
                if row.kind == SourceLinkedEffectKind::Goad {
                    *rules.individual.entry(key) += 1;
                }
                let actor = game.state.objects[row.recipient.card as usize].controller;
                if requires_attack_against_player(row, actor)
                    && source_linked_effects::active(game, row)
                {
                    *rules.against_player.entry(key) += 1;
                }
            }
        }
        let extra_turn = game
            .state
            .turn_schedule
            .as_ref()
            .is_some_and(|s| s.current.is_some());
        let query = std::cell::LazyCell::new(|| game.characteristic_query());
        for &provider in legality_work::rows(&game.state.static_sources) {
            if !game.on_battlefield(provider) {
                continue;
            }
            let object = &game.state.objects[provider as usize];
            let controller = object.controller.index();
            let source = game.object_ref(provider);
            for (index, group) in query
                .definition(provider)
                .static_ability_groups()
                .iter()
                .enumerate()
            {
                for fragment in group.fragments.iter().filter(|f| {
                    matches!(
                        f,
                        F::ControlledCreaturesAttackEachCombat
                            | F::AuraEnchantedCantAttackController
                            | F::ControlledAttackWithoutDefender
                            | F::ControlledModifiedAttackWithoutDefender
                            | F::ControlledSubtypeAttacksEachCombat(_)
                            | F::OtherControlledSubtypeAttacksEachCombat(_)
                            | F::AttachedCreatureAttacksEachCombat
                            | F::AttachedCreatureBlocksEachCombat
                            | F::AttachedAttackerMustBeBlockedByAll
                            | F::MustBeBlockedByEachDefenderOrNone
                            | F::AttachedCreatureCantAttackAlone
                            | F::CantAttackAlone
                            | F::CanAttackOnlyAlone
                            | F::AttackRequiresDefenderEnchantment
                            | F::AttackRequiresDefenderLandType(_)
                            | F::CannotAttackDuringExtraTurns
                            | F::ControlledAttacksRequireSubtype(_)
                    )
                }) {
                    if !query.continuous_group_available(source, index, group) {
                        continue;
                    }
                    match *fragment {
                        F::AuraEnchantedCantAttackController => {
                            aura_controllers[controller] = true;
                        }
                        F::ControlledAttackWithoutDefender => {
                            rules.defender_permission[controller] = true;
                        }
                        F::ControlledModifiedAttackWithoutDefender => {
                            rules.modified_permission[controller] = true;
                        }
                        F::ControlledCreaturesAttackEachCombat => rules.controlled[controller] += 1,
                        F::ControlledAttacksRequireSubtype(kind) => {
                            rules.required_types[controller].insert(kind);
                        }
                        F::AttackRequiresDefenderEnchantment => {
                            rules.needs_enchantment.insert(provider);
                        }
                        F::AttackRequiresDefenderLandType(kind) => {
                            let bit = 1u8 << object.text_changes.land_type(kind).index();
                            *rules.required_land_types.entry(u128::from(provider)) |= bit;
                            wanted_lands |= bit;
                        }
                        F::CannotAttackDuringExtraTurns => {
                            if extra_turn {
                                rules.cannot_attack_now.insert(provider);
                            }
                        }
                        F::CanAttackOnlyAlone => {
                            rules.only_alone.insert(provider);
                            rules.has_only_alone[controller] = true;
                        }
                        F::CantAttackAlone => {
                            rules.company.insert(provider);
                            rules.needs_company[controller] = true;
                        }
                        F::MustBeBlockedByEachDefenderOrNone => {
                            if game.state.active == object.controller {
                                rules.all_defenders.insert(provider);
                            }
                        }
                        F::AttachedCreatureCantAttackAlone
                        | F::AttachedAttackerMustBeBlockedByAll
                        | F::AttachedCreatureBlocksEachCombat => {
                            if let Some(bearer) = object.attached_to
                                && game.object_ref(bearer.card) == bearer
                                && query.attached(source, bearer.card)
                            {
                                if matches!(fragment, F::AttachedCreatureCantAttackAlone) {
                                    rules.company.insert(bearer.card);
                                    rules.needs_company
                                        [game.object(bearer.card).controller.index()] = true;
                                } else if matches!(fragment, F::AttachedAttackerMustBeBlockedByAll)
                                {
                                    *rules.attached_lures.entry(linear::identity(Some(bearer))) +=
                                        1;
                                } else {
                                    *rules.attached_blocks.entry(linear::identity(Some(bearer))) +=
                                        1;
                                }
                            }
                        }
                        F::AttachedCreatureAttacksEachCombat => {
                            if let Some(bearer) = object.attached_to {
                                *rules.attached.entry(linear::identity(Some(bearer))) += 1;
                            }
                        }
                        F::ControlledSubtypeAttacksEachCombat(subtype)
                        | F::OtherControlledSubtypeAttacksEachCombat(subtype) => {
                            let row = rules.subtypes.entry(subtype).or_default();
                            row.counts[controller] += 1;
                            if matches!(fragment, F::OtherControlledSubtypeAttacksEachCombat(_)) {
                                *row.exceptions.entry(linear::identity(Some(source))) += 1;
                            }
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        if let Some(combat) = &game.state.combat_rules {
            for &reference in legality_work::rows(&combat.cannot_attack_this_combat) {
                if game.object_ref(reference.card) == reference {
                    rules.cannot_attack_now.insert(reference.card);
                }
            }
        }
        // Index definite exclusions before either the menu or a completion
        // witness spends its bounded allowance on full attacker checks.
        // A conditional permission still needs the full check.
        if matches!(game.state.pending, Pending::Attackers) && game.manual_combat() {
            let mut permission = linear::IdSet::default();
            if let Some(combat) = &game.state.combat_rules {
                for &recipient in &combat.attack_without_defender {
                    if game.object_ref(recipient.card) == recipient {
                        permission.insert(recipient.card);
                    }
                }
            }
            // Standalone probes must share the same color providers, animation
            // rows and attachment indexes that the action menu already holds.
            ability_evaluation::during_visit(game, || {
                let keyword_bounds = query.attack_keyword_bounds();
                for (i, object) in game.state.objects.rows().enumerate() {
                    if object.zone != Zone::Battlefield
                        || object.controller != game.state.active
                        || object.tapped
                    {
                        continue;
                    }
                    let id = i as CardId;
                    // Both gains and losses of creature type matter before the
                    // two probe limits. Use the board's visit for shared
                    // devotion totals, animations and attachment indexes.
                    if !characteristic_layers::creature_kind(game, id) {
                        rules.cannot_attack_now.insert(id);
                        continue;
                    }
                    let (defender, possible_haste) = keyword_bounds(id);
                    if object.summoning_sick && !possible_haste
                        || defender
                            && !rules.defender_permission[object.controller.index()]
                            && !permission.contains(id)
                            && !(rules.modified_permission[object.controller.index()]
                                && query.indexed_attack_modification(id))
                            && !object
                                .card
                                .static_fragments()
                                .any(|fragment| matches!(fragment, F::AttackWithoutDefenderWhen(_)))
                    {
                        rules.cannot_attack_now.insert(id);
                    }
                }
            });
        }
        if wanted_lands != 0 {
            // At most five live subtype checks per land, independent of the
            // number of attackers, planeswalkers or protected battles.
            for (index, object) in game.state.objects.rows().enumerate() {
                let found = &mut rules.defender_land_types[object.controller.index()];
                let id = index as CardId;
                if object.zone != Zone::Battlefield
                    || *found == wanted_lands
                    || query.kinds(id) & LAND_KIND == 0
                {
                    continue;
                }
                for kind in BasicLandType::ALL {
                    let bit = 1u8 << kind.index();
                    if wanted_lands & !*found & bit != 0 && game.has_subtype(id, kind.name()) {
                        *found |= bit;
                    }
                }
            }
        }
        // Only Auras controlled by a player with a live restriction
        // protect that player and their planeswalkers. Keep the full
        // reference so a re-entered creature cannot inherit the edge.
        if aura_controllers != [false; 2] {
            // Every creature the opponent enchants loses the same player
            // and walker routes. A Battle can still supply a legal attack.
            let actor = game.state.active;
            let has_battle = std::cell::LazyCell::new(|| game.attackable_battles(actor).len() != 0);
            for &id in legality_work::rows(&game.state.attachment_sources) {
                let aura = &game.state.objects[id as usize];
                let seat = aura.controller.index();
                if aura_controllers[seat]
                    && aura.zone == Zone::Battlefield
                    && let Some(enchanted) = aura.attached_to
                    && query.kinds(id) & crate::cards::ENCHANTMENT_KIND != 0
                    && game.has_subtype(id, "Aura")
                {
                    *rules
                        .aura_protection
                        .entry(linear::identity(Some(enchanted))) |= 1 << seat;
                    if aura.controller == actor.other()
                        && game.object_ref(enchanted.card) == enchanted
                        && game.state.objects[enchanted.card as usize].controller == actor
                        && !*has_battle
                    {
                        rules.cannot_attack_now.insert(enchanted.card);
                    }
                }
            }
        }
        if rules.needs_enchantment.len() != 0 {
            // Each Aura can witness a different player's qualification through its
            // bearer. Check each attachment edge once, including noncreature lands.
            for (index, object) in game.state.objects.rows().enumerate() {
                if object.zone != Zone::Battlefield {
                    continue;
                }
                let id = index as CardId;
                if query.kinds(id) & 32 != 0 {
                    rules.defender_qualifies[object.controller.index()] = true;
                }
                if let Some(bearer) = object.attached_to
                    && query.is_aura(id)
                    && query.attachment_link(game.object_ref(id), bearer)
                {
                    rules.defender_qualifies[game.object(bearer.card).controller.index()] = true;
                }
            }
        }
        if rules.all_defenders.len() != 0 {
            for (index, object) in game.state.objects.rows().enumerate() {
                let id = index as CardId;
                if object.zone == Zone::Battlefield
                    && object.controller != game.state.active
                    && query.kinds(id) & CREATURE_KIND != 0
                {
                    rules.defending_creatures.push(id);
                }
            }
        }
        rules
    }

    pub(super) fn all_defenders(&self, attacker: CardId) -> Option<&[CardId]> {
        self.all_defenders
            .contains(attacker)
            .then_some(&self.defending_creatures)
    }

    pub(super) fn permits_defender(&self, id: CardId, defender: Player) -> bool {
        let seat = defender.index();
        !self.cannot_attack_now.contains(id)
            && self
                .required_land_types
                .get(u128::from(id))
                .is_none_or(|&types| types & !self.defender_land_types[seat] == 0)
            && (!self.needs_enchantment.contains(id) || self.defender_qualifies[seat])
    }

    pub(super) fn attached_lure_count(&self, attacker: ObjectRef) -> usize {
        self.attached_lures
            .get(linear::identity(Some(attacker)))
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn attached_block_count(&self, blocker: ObjectRef) -> usize {
        self.attached_blocks
            .get(linear::identity(Some(blocker)))
            .copied()
            .unwrap_or(0)
    }

    fn count(&self, game: &Game, recipient: ObjectRef) -> usize {
        let seat = game.state.objects[recipient.card as usize]
            .controller
            .index();
        let key = linear::identity(Some(recipient));
        let mut count = self.controlled[seat] + self.attached.get(key).copied().unwrap_or(0);
        legality_work::charge(self.subtypes.len());
        for (&subtype, row) in &self.subtypes {
            let matching = row.counts[seat] - row.exceptions.get(key).copied().unwrap_or(0);
            if matching != 0 && game.has_subtype(recipient.card, subtype) {
                count += matching;
            }
        }
        count
    }
}

fn requires_attack_against_player(row: &SourceLinkedEffectView, actor: Player) -> bool {
    // Only a goad by this creature's current controller prefers the sole
    // opposing player to a planeswalker or battle.
    row.kind == SourceLinkedEffectKind::AttackPlayerUntilNextTurn
        || row.kind == SourceLinkedEffectKind::Goad && row.controller == actor
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CombatDeclaration {
    Attack(legality_work::Rows<ObjectRef>),
    Block(legality_work::Rows<(ObjectRef, ObjectRef)>),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CombatPayment {
    pub player: Player,
    pub generic: u32,
    pub declaration: CombatDeclaration,
    pub return_enchantments: usize,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AttackPaymentView {
    pub player: Player,
    pub generic: u32,
    /// Number of controlled enchantments still due after spending mana.
    #[serde(skip_serializing_if = "is_zero_count")]
    pub return_enchantments: usize,
}
fn is_zero_count(count: &usize) -> bool {
    *count == 0
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CombatPayment {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match &self.declaration {
                CombatDeclaration::Attack(attackers) => std::mem::size_of_val(attackers.as_slice()),
                CombatDeclaration::Block(blocks) => std::mem::size_of_val(blocks.as_slice()),
            }
    }

    pub(super) fn pending(&self) -> Pending {
        let player = self.player;
        match self.declaration {
            CombatDeclaration::Attack(_) => Pending::AttackPayment { player },
            CombatDeclaration::Block(_) => Pending::BlockPayment { player },
        }
    }

    pub(super) fn payment_action(&self, payment: Mana) -> Action {
        match self.declaration {
            CombatDeclaration::Attack(_) => Action::PayAttackCost { payment },
            CombatDeclaration::Block(_) => Action::PayBlockCost { payment },
        }
    }
}

/// Each immutable board or projected funding world owns its own index. Keep
/// dormant attack taxes as candidates because tapping may restore an ability.
#[derive(Default)]
pub(super) struct AttachmentCosts {
    by_bearer: linear::IdMap<BearerCosts>,
    potential_attackers: u8,
}

#[derive(Default)]
struct BearerCosts {
    card: CardId,
    declaration: u32,
    activation: u32,
}

impl AttachmentCosts {
    pub(super) fn collect<W: ability_world::CharacteristicWorld + ?Sized>(world: &W) -> Self {
        use crate::cards::StaticAbilityFragment::*;
        let mut costs = Self::default();
        for &source in world.attachment_sources() {
            let provider = world.object(source);
            let Some(bearer) = provider.attached_to else {
                continue;
            };
            if provider.zone != Zone::Battlefield
                || world.object(bearer.card).zone != Zone::Battlefield
                || world.reference(bearer.card) != bearer
            {
                continue;
            }
            let attached =
                std::cell::LazyCell::new(|| world.attached(world.reference(source), bearer.card));
            for fragment in provider.card.static_fragments() {
                let (amount, declaration) = match *fragment {
                    AttachedCombatDeclarationTax(amount) => {
                        costs.potential_attackers |=
                            1 << world.object(bearer.card).controller.index();
                        (amount, true)
                    }
                    AttachedActivationGenericIncrease(amount) => (amount, false),
                    _ => continue,
                };
                if !*attached || !world.fragment_available(source, |f| std::ptr::eq(f, fragment)) {
                    continue;
                }
                let row = costs.by_bearer.entry(u128::from(bearer.card));
                row.card = bearer.card;
                let total = if declaration {
                    &mut row.declaration
                } else {
                    &mut row.activation
                };
                *total = total
                    .checked_add(amount)
                    .capacity("attachment cost exhausted");
            }
        }
        costs
    }

    pub(super) fn activation(&self, id: CardId) -> u32 {
        self.by_bearer
            .get(u128::from(id))
            .map_or(0, |row| row.activation)
    }

    fn declaration(&self, id: CardId) -> u32 {
        self.by_bearer
            .get(u128::from(id))
            .map_or(0, |row| row.declaration)
    }
}

/// Costs frozen from the current declaration window, keyed by the exact
/// potential blocker. A creature can block several attackers for one charge.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct BlockTaxes {
    pub uniform: u32,
    by_blocker: linear::IdMap<(CardId, u32)>,
}

impl BlockTaxes {
    pub(super) fn any(&self) -> bool {
        self.uniform != 0 || self.has_source_tax()
    }

    pub(super) fn has_source_tax(&self) -> bool {
        !self.by_blocker.values().is_empty()
    }

    pub(super) fn for_blocker(&self, id: CardId) -> u32 {
        self.uniform
            .checked_add(
                self.by_blocker
                    .get(u128::from(id))
                    .map_or(0, |&(_, cost)| cost),
            )
            .capacity("block tax exhausted")
    }

    pub(super) fn source_blockers(&self) -> impl Iterator<Item = CardId> + '_ {
        legality_work::rows(self.by_blocker.values())
            .iter()
            .map(|&(id, _)| id)
    }
}

fn attack_tax(fragment: &crate::cards::StaticAbilityFragment) -> Option<(u32, StatValue, bool)> {
    use crate::cards::StaticAbilityFragment::*;
    match *fragment {
        AttackControllerTax { amount, condition } => Some((amount, condition, false)),
        AttackControllerOrPlaneswalkerTax { amount, condition } => Some((amount, condition, true)),
        _ => None,
    }
}
// The unweighted matcher uses one fixed mask of capacity-one defenders.
const DEFENDERS: usize = 8;
const COMBATANTS: usize = 64;

// All routes in a single immutable declaration menu share the same
// uncommitted alternatives. Paid routes still depend on the proposed pair.
#[derive(Default)]
pub(super) struct AttackAlternatives {
    inventory: std::cell::OnceCell<SpecificAttackInventory>,
    taxed: std::cell::OnceCell<bool>,
    defender_requirements: std::cell::OnceCell<usize>,
    free_score: std::cell::OnceCell<Option<usize>>,
}

struct SpecificAttackInventory {
    attackers: Vec<CardId>,
    first_exclusive: usize,
    walkers: Vec<(ObjectRef, bool)>,
    battles: Vec<ObjectRef>,
    complete: bool,
}

struct AttackRouteChoices {
    card: CardId,
    routes: Vec<(CombatDefender, bool)>,
    already_paying: bool,
}

impl AttackRouteChoices {
    fn option_count(&self, allow_paid_omission: bool) -> usize {
        self.routes.len() + usize::from(allow_paid_omission || !self.already_paying)
    }
}

fn funded_attack_combination(
    choices: &[AttackRouteChoices],
    combinations: usize,
    allow_paid_omission: bool,
    chosen: &[Attacker],
    improves: &dyn Fn(&[Attacker]) -> bool,
) -> bool {
    let mut regrouped = linear::IdSet::default();
    for choice in legality_work::rows(choices) {
        regrouped.insert(choice.card);
    }
    let mut selected: Vec<_> = legality_work::rows(chosen)
        .iter()
        .filter(|attack| !regrouped.contains(attack.card))
        .cloned()
        .collect();
    let fixed = selected.len();
    legality_work::product(combinations, choices.len());
    for mut combination in 0..combinations {
        selected.truncate(fixed);
        let mut legal = true;
        for choice in choices {
            let options = choice.option_count(allow_paid_omission);
            let index = combination % options;
            combination /= options;
            let Some(&(defender, limited)) = choice.routes.get(index) else {
                continue;
            };
            if limited
                && legality_work::rows(&selected)
                    .iter()
                    .any(|attack| attack.defender == Some(defender))
            {
                legal = false;
                break;
            }
            selected.push(Attacker {
                card: choice.card,
                defender: Some(defender),
                blocked: false,
            });
        }
        if legal && improves(&selected) {
            return true;
        }
    }
    false
}

fn push_attack_candidate<T>(candidates: &mut Vec<T>, candidate: T, overflowed: &mut bool) {
    if candidates.len() == COMBATANTS {
        *overflowed = true;
    } else {
        candidates.push(candidate);
    }
}

// For a two-attacker witness, one unrestricted route or two different
// limited slots can pair with any other available route.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FreeAttackRoutes {
    None,
    Limited(ObjectRef),
    Independent,
}
impl FreeAttackRoutes {
    fn union(self, other: Self) -> Self {
        match (self, other) {
            (Self::None, routes) | (routes, Self::None) => routes,
            _ if self == other => self,
            _ => Self::Independent,
        }
    }

    fn can_pair(self, other: Self) -> bool {
        match (self, other) {
            (Self::None, _) | (_, Self::None) => false,
            (Self::Limited(a), Self::Limited(b)) => a != b,
            _ => true,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn maximum_attack_matching(edges: &[(usize, Vec<usize>)], slots: usize) -> usize {
    attack_matching_score_and_count(edges, slots).0
}

fn attack_matching_score_and_count(edges: &[(usize, Vec<usize>)], slots: usize) -> (usize, usize) {
    let mut best = legality_work::table(None, 1 << slots.min(DEFENDERS));
    best[0] = Some(0usize);
    for (weight, defenders) in edges {
        // Descending masks prevent assigning one attacker more than once.
        for mask in (0..best.len()).rev() {
            let Some(score) = best[mask] else {
                continue;
            };
            for &slot in defenders {
                if slot >= slots.min(DEFENDERS) || mask & (1 << slot) != 0 {
                    continue;
                }
                let next = mask | (1 << slot);
                best[next] = best[next].max(Some(score + weight));
            }
        }
    }
    best.into_iter()
        .enumerate()
        .filter_map(|(mask, score)| score.map(|s| (s, mask.count_ones() as usize)))
        .max()
        .unwrap_or_default()
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn tax_attacks_until_next_turn(&mut self, defender: Player, amount: u32) {
        let total = &mut self
            .state
            .combat_rules
            .get_or_insert_with(Default::default)
            .attack_taxes_until_next_turn[defender.index()];
        *total = total.checked_add(amount).capacity("attack tax exhausted");
    }

    fn temporary_attack_tax(&self, defender: Player) -> u32 {
        self.state.combat_rules.as_ref().map_or(0, |rules| {
            rules.attack_taxes_until_next_turn[defender.index()]
        })
    }

    /// The generic costs of attacking this player and of attacking their planeswalkers.
    fn attack_controller_taxes(&self, defender: Player) -> (u32, u32) {
        let mut player_cost = self.temporary_attack_tax(defender);
        let mut walker_cost = player_cost;
        for &source in &self.state.static_sources {
            let object = &self.state.objects[source as usize];
            if object.zone != Zone::Battlefield || object.controller != defender {
                continue;
            }
            for fragment in object.card.static_fragments() {
                let Some((amount, condition, affects_walkers)) = attack_tax(fragment) else {
                    continue;
                };
                if self.continuous_fragment_available(source, |candidate| {
                    std::ptr::eq(candidate, fragment)
                }) && self.stat_value(condition, self.object_ref(source), defender) != 0
                {
                    player_cost = player_cost
                        .checked_add(amount)
                        .capacity("attack tax exhausted");
                    if affects_walkers {
                        walker_cost = walker_cost
                            .checked_add(amount)
                            .capacity("attack tax exhausted");
                    }
                }
            }
        }
        (player_cost, walker_cost)
    }

    pub(super) fn source_declaration_tax(&self, card: CardId) -> u32 {
        use crate::cards::StaticAbilityFragment::SourceCombatDeclarationTax;
        let attached =
            ability_evaluation::attachment_costs(self).map_or(0, |costs| costs.declaration(card));
        self.state.objects[card as usize]
            .card
            .static_fragments()
            .filter_map(|fragment| {
                let SourceCombatDeclarationTax(amount) = *fragment else {
                    return None;
                };
                self.continuous_fragment_available(card, |candidate| {
                    std::ptr::eq(candidate, fragment)
                })
                .then_some(amount)
            })
            .try_fold(attached, u32::checked_add)
            .capacity("combat declaration tax exhausted")
    }

    pub(super) fn has_source_declaration_tax(&self, actor: Player) -> bool {
        ability_evaluation::attachment_costs(self)
            .is_some_and(|costs| costs.potential_attackers & (1 << actor.index()) != 0)
            || legality_work::rows(&self.state.static_sources)
                .iter()
                .any(|&id| {
                    let object = &self.state.objects[id as usize];
                    object.zone == Zone::Battlefield
                        && object.controller == actor
                        && object.card.static_fragments().any(|fragment| {
                            matches!(
                                fragment,
                                crate::cards::StaticAbilityFragment::SourceCombatDeclarationTax(_)
                                | crate::cards::StaticAbilityFragment::AttackReturnControlledEnchantment
                            )
                        })
                })
    }

    fn has_attack_return_cost(&self, card: CardId) -> bool {
        self.active_rule_fragment(card, |fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::AttackReturnControlledEnchantment
            )
        })
    }

    fn has_source_attack_cost(&self, card: CardId) -> bool {
        self.source_declaration_tax(card) != 0 || self.has_attack_return_cost(card)
    }

    /// Costs become locked after declarations and taps. Funding worlds must
    /// retain the same obligation even if a mana ability removes its provider.
    pub(super) fn attack_returns_due(&self) -> usize {
        if let Some(payment) = &self.state.combat_payment {
            return payment.return_enchantments;
        }
        self.state
            .selected_attackers
            .iter()
            .filter(|attack| self.has_attack_return_cost(attack.card))
            .count()
    }

    pub(super) fn selected_attack_tax(&self) -> u32 {
        ability_evaluation::during_visit(self, || self.selected_attack_tax_in_world())
    }

    fn selected_attack_tax_in_world(&self) -> u32 {
        let (player_cost, walker_cost) = self.attack_controller_taxes(self.state.active.other());
        self.state
            .selected_attackers
            .iter()
            .map(|attack| {
                let destination = match attack.defender {
                    Some(CombatDefender::Player(_)) => player_cost,
                    Some(CombatDefender::Planeswalker(_)) => walker_cost,
                    _ => 0,
                };
                destination
                    .checked_add(self.source_declaration_tax(attack.card))
                    .capacity("attack tax exhausted")
            })
            .fold(0u32, |a, b| {
                a.checked_add(b).capacity("attack tax exhausted")
            })
    }

    fn block_tax_per_creature(&self) -> u32 {
        use crate::cards::StaticAbilityFragment::BlockTaxWhileAttacking;
        self.state
            .attackers
            .iter()
            .filter(|attack| self.on_battlefield(attack.card))
            .flat_map(|attack| {
                self.state.objects[attack.card as usize]
                    .card
                    .static_fragments()
                    .filter_map(|fragment| {
                        let BlockTaxWhileAttacking(amount) = *fragment else {
                            return None;
                        };
                        self.continuous_fragment_available(attack.card, |candidate| {
                            std::ptr::eq(candidate, fragment)
                        })
                        .then_some(amount)
                    })
            })
            .fold(0u32, |a, b| {
                a.checked_add(b).capacity("block tax exhausted")
            })
    }

    pub(super) fn block_taxes(&self) -> BlockTaxes {
        ability_evaluation::during_visit(self, || self.block_taxes_in_world())
    }

    fn block_taxes_in_world(&self) -> BlockTaxes {
        let mut by_blocker = linear::IdMap::default();
        for &id in legality_work::rows(&self.state.static_sources) {
            let object = &self.state.objects[id as usize];
            if object.zone == Zone::Battlefield
                && object.controller != self.state.active
                && !object.tapped
                && let amount @ 1.. = self.source_declaration_tax(id)
            {
                *by_blocker.entry(u128::from(id)) = (id, amount);
            }
        }
        // A taxed bearer need not provide a static ability of its own.
        // If it does, its entry above already includes both taxes.
        if let Some(costs) = ability_evaluation::attachment_costs(self) {
            for row in legality_work::rows(costs.by_bearer.values()) {
                let object = &self.state.objects[row.card as usize];
                if row.declaration != 0
                    && object.controller != self.state.active
                    && !object.tapped
                    && by_blocker.get(u128::from(row.card)).is_none()
                {
                    *by_blocker.entry(u128::from(row.card)) = (row.card, row.declaration);
                }
            }
        }
        BlockTaxes {
            uniform: self.block_tax_per_creature(),
            by_blocker,
        }
    }

    pub(super) fn block_declaration_tax(&self, taxes: &BlockTaxes) -> u32 {
        if !taxes.any() {
            return 0;
        }
        self.selected_blockers()
            .into_iter()
            .map(|id| taxes.for_blocker(id))
            .try_fold(0u32, u32::checked_add)
            .capacity("block declaration tax exhausted")
    }

    pub(super) fn start_combat_payment(
        &mut self,
        player: Player,
        generic: u32,
        declaration: CombatDeclaration,
    ) {
        let payment = CombatPayment {
            player,
            generic,
            return_enchantments: if matches!(declaration, CombatDeclaration::Attack(_)) {
                self.attack_returns_due()
            } else {
                0
            },
            declaration,
        };
        self.state.pending = payment.pending();
        self.state.combat_payment = Some(Box::new(payment));
    }

    pub(super) fn pay_combat_tax(&mut self, actor: Player, payment: Mana) {
        self.spend_mana_for(actor, payment, mana_lots::Purpose::Other);
        if let Some(request) = &mut self.state.combat_payment
            && request.return_enchantments != 0
        {
            request.generic = 0;
            return;
        }
        self.finish_combat_payment(actor);
    }

    pub(super) fn pay_attack_return(&mut self, object: ObjectRef) {
        // CR 508.1j. A linked return can change which observers see a
        // later exertion or enlistment. Leave other costs pending here.
        let events = self.move_objects_raw(&[object.card], Zone::Hand);
        self.finish_zone_events(&events, &[]);
        let request = self
            .state
            .combat_payment
            .as_mut()
            .or_rollback("attack return");
        // Keep ownership of the declaration until every replacement and
        // linked return caused by this payment has finished.
        request.return_enchantments -= 1;
    }

    pub(super) fn finish_combat_payment(&mut self, actor: Player) {
        let context = self
            .state
            .combat_payment
            .take()
            .or_rollback("combat payment");
        match context.declaration {
            CombatDeclaration::Attack(attackers) => {
                let live: Vec<_> = attackers
                    .into_iter()
                    .filter(|&reference| self.live_combat_declarant(reference, actor))
                    .map(|reference| reference.card)
                    .collect();
                self.state
                    .selected_attackers
                    .retain(|attack| live.contains(&attack.card));
                self.pay_enlist_contributors(actor);
                self.finish_attack_declaration(actor, true);
            }
            CombatDeclaration::Block(blocks) => {
                self.state.selected_blocks = blocks
                    .into_iter()
                    .filter(|&(blocker, attacker)| {
                        self.live_combat_declarant(blocker, actor)
                            && self.live_combat_declarant(attacker, actor.other())
                            && self
                                .state
                                .attackers
                                .iter()
                                .any(|attack| attack.card == attacker.card)
                    })
                    .map(|(blocker, attacker)| (blocker.card, attacker.card))
                    .collect();
                self.finish_block_declaration(actor);
            }
        }
    }

    fn live_combat_declarant(&self, reference: ObjectRef, controller: Player) -> bool {
        self.on_battlefield(reference.card)
            && self.object_ref(reference.card) == reference
            && self.state.objects[reference.card as usize].controller == controller
            && self.is_creature(reference.card)
    }

    pub(super) fn tap_selected_attackers(&mut self) {
        let ids: Vec<_> = self
            .state
            .selected_attackers
            .iter()
            .filter(|a| !self.keywords(a.card).contains(Keywords::VIGILANCE))
            .map(|a| a.card)
            .collect();
        self.tap_attackers_as(self.state.active, &ids);
    }
    /// A printed provider may become active as a result of tapping attackers.
    pub(super) fn has_attack_tax_provider(&self) -> bool {
        self.temporary_attack_tax(self.state.active.other()) != 0
            || self.has_source_declaration_tax(self.state.active)
            || self.state.static_sources.iter().any(|&id| {
                self.on_battlefield(id)
                    && self.state.objects[id as usize]
                        .card
                        .static_fragments()
                        .any(|fragment| attack_tax(fragment).is_some())
            })
    }
    fn after_attacker_taps<T>(&self, attackers: &[Attacker], f: impl FnOnce(&Game) -> T) -> T {
        let mut preview = self.clone();
        if attackers != preview.state.selected_attackers.as_slice() {
            preview.state.selected_attackers = attackers.to_vec().into();
        }
        preview.tap_selected_attackers();
        preview.refresh_continuous_designations();
        f(&preview)
    }
    pub(super) fn attack_payment_required(&self) -> bool {
        self.has_attack_tax_provider()
            && self.after_attacker_taps(&self.state.selected_attackers, |preview| {
                preview.selected_attack_tax() != 0 || preview.attack_returns_due() != 0
            })
    }

    pub(super) fn projected_attack_tax(&self) -> u32 {
        if !self.has_attack_tax_provider() {
            return 0;
        }
        self.after_attacker_taps(&self.state.selected_attackers, |preview| {
            preview.selected_attack_tax()
        })
    }
    pub(super) fn attack_declaration_fundable(&self, actor: Player) -> bool {
        !self.has_attack_tax_provider()
            || self.attackers_fundable(actor, &self.state.selected_attackers)
    }
    fn attackers_fundable(&self, actor: Player, attackers: &[Attacker]) -> bool {
        self.after_attacker_taps(attackers, |preview| {
            preview.combat_tax_fundable(actor, preview.selected_attack_tax())
        })
    }
    fn satisfies_required_landwalk(&self, id: CardId) -> bool {
        let needed = ability_evaluation::flying_attack_restrictions(self).required_landwalk;
        if needed == 0 {
            return true;
        }
        let words = self.state.objects[id as usize].text_changes;
        crate::cards::BasicLandType::ALL.into_iter().all(|kind| {
            needed & (1 << kind.index()) == 0
                || self.active_rule_fragment(id, |fragment| {
                    matches!(fragment, crate::cards::StaticAbilityFragment::Landwalk(walk)
                        if words.land_type(*walk) == kind)
                })
        })
    }

    /// Shared eligibility for declaration candidates and mandatory-attack checks.
    /// Selection does not tap an attacker; costs and tapping happen at commit.
    pub(super) fn can_declare_attacker(&self, actor: Player, id: CardId) -> bool {
        let Some(object) = self.state.objects.get(id as usize) else {
            return false;
        };
        if object.controller != actor || object.zone != Zone::Battlefield || object.tapped {
            return false;
        }
        let kinds = self.current_kinds(id);
        if kinds & 1 == 0
            || kinds & crate::cards::BATTLE_KIND != 0
            || (kinds & 2 == 0
                && self
                    .state
                    .combat_rules
                    .as_ref()
                    .is_some_and(|rules| rules.land_creature_attackers_only))
        {
            return false;
        }
        let keywords = self.keywords(id);
        let rules =
            std::cell::LazyCell::new(|| ability_evaluation::static_combat_requirements(self));
        (!object.summoning_sick || keywords.contains(Keywords::HASTE))
            && (keywords.contains(Keywords::FLYING) || self.satisfies_required_landwalk(id))
            && (!keywords.contains(Keywords::DEFENDER)
                || ability_evaluation::ignores_defender(self, id)
                || rules.defender_permission[actor.index()]
                || rules.modified_permission[actor.index()]
                    && ability_world::CharacteristicWorld::has_modification(self, id)
                || self.source_ignores_defender(actor, id))
            && !self.combat_restricted(id, true)
            && {
                let required = &rules.required_types[actor.index()];
                legality_work::charge(required.len());
                rules.permits_defender(id, actor.other())
                    && !(rules.only_alone.contains(id) && rules.company.contains(id))
                    && required.iter().all(|&kind| self.has_subtype(id, kind))
            }
    }

    fn source_ignores_defender(&self, player: Player, id: CardId) -> bool {
        use crate::cards::StaticAbilityFragment;
        let card = self.state.objects[id as usize].card;
        card.static_fragments().any(|fragment| {
            let StaticAbilityFragment::AttackWithoutDefenderWhen(guard) = *fragment else {
                return false;
            };
            self.step_guard(
                guard,
                player,
                self.object_ref(id),
                self.state.objects[id as usize].tapped,
            ) && self.continuous_fragment_available(id, |active| std::ptr::eq(active, fragment))
        })
    }

    pub(super) fn attacks_each_combat(&self, id: CardId) -> bool {
        self.attack_requirement_count::<1>(id) != 0 || self.player_attack_requirement_count(id) != 0
    }

    pub(super) fn has_player_attack_requirements(&self, actor: Player) -> bool {
        self.attached_controller_attack_requirements(actor) != 0
            || self.state.roles.as_ref().is_some_and(|roles| {
                roles.source_linked_effects.iter().any(|row| {
                    requires_attack_against_player(row, actor)
                        && source_linked_effects::active(self, row)
                })
            })
    }

    /// Only the opposing player can be attacked in a two-player game. Count
    /// each live attachment as its own requirement for that defender.
    fn attached_controller_attack_requirements(&self, actor: Player) -> usize {
        use crate::cards::StaticAbilityFragment;
        let requires_attack = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::RequireAttacksAgainstAttachedController
            )
        };
        self.state
            .attachment_sources
            .iter()
            .copied()
            .filter(|&source| {
                let provider = &self.state.objects[source as usize];
                let Some(recipient) = provider.attached_to else {
                    return false;
                };
                provider.zone == Zone::Battlefield
                    && self.on_battlefield(recipient.card)
                    && self.object_ref(recipient.card) == recipient
                    && self.state.objects[recipient.card as usize].controller == actor.other()
                    && self
                        .copy_recipe(self.object_ref(source))
                        .map_or(provider.card, |copy| copy.definition)
                        .static_fragments()
                        .any(requires_attack)
                    && self.continuous_fragment_available(source, requires_attack)
            })
            .count()
    }

    fn player_attack_preference(&self, actor: Player) -> usize {
        self.global_attack_requirements()[actor.index()]
            + self.attached_controller_attack_requirements(actor)
    }

    fn player_attack_requirement_count(&self, id: CardId) -> usize {
        if self.state.roles.is_none() {
            return 0;
        }
        ability_evaluation::static_combat_requirements(self)
            .against_player
            .get(linear::identity(Some(self.object_ref(id))))
            .copied()
            .unwrap_or(0)
    }

    fn attack_requirement_count<const LIMIT: usize>(&self, id: CardId) -> usize {
        if !self.on_battlefield(id) {
            return 0;
        }
        let recipient = self.object_ref(id);
        let this_combat = self.state.combat_rules.as_ref().map_or(0, |rules| {
            let [p0, p1] = rules.require_all_attack_until_next_turn;
            let controller = self.state.objects[id as usize].controller;
            // "Attack this turn" is satisfied by an earlier declaration, even
            // one before the effect resolved. Other requirements still apply.
            let mut this_turn = rules.require_attack_until_cleanup[controller.index()];
            if this_turn != 0 && ability_evaluation::attacked(self, recipient) {
                this_turn = 0;
            }
            p0.saturating_add(p1)
                .saturating_add(
                    rules.require_opposing_attack_until_next_turn[controller.other().index()],
                )
                .saturating_add(this_turn)
                .min(LIMIT)
        });
        let individual = if self.state.roles.is_some() || self.state.combat_rules.is_some() {
            ability_evaluation::static_combat_requirements(self)
                .individual
                .get(linear::identity(Some(recipient)))
                .copied()
                .unwrap_or(0)
        } else {
            0
        };
        let this_combat = this_combat.saturating_add(individual).min(LIMIT);
        if this_combat == LIMIT {
            return this_combat;
        }
        let query = std::cell::OnceCell::new();
        let granted = ability_evaluation::combat_grants(self, recipient)
            .filter(|row| {
                row.kind == SelfGrantedAbilityKind::AttacksEachCombat
                    && row.expires_turn.is_none_or(|turn| turn == self.state.turn)
                    && query
                        .get_or_init(|| self.characteristic_query())
                        .self_grant_available(recipient, row.timestamp)
            })
            .take(LIMIT - this_combat)
            .count();
        let found = this_combat + granted;
        if found == LIMIT {
            return found;
        }
        let printed = self.state.objects[id as usize]
            .card
            .static_ability_groups()
            .iter()
            .enumerate()
            .filter(|(index, group)| {
                group.fragments.iter().any(|fragment| match *fragment {
                    crate::cards::StaticAbilityFragment::AttacksEachCombat => true,
                    crate::cards::StaticAbilityFragment::AttacksEachCombatUnless(value) => {
                        self.stat_value(
                            value,
                            recipient,
                            self.state.objects[id as usize].controller,
                        ) == 0
                    }
                    _ => false,
                }) && query
                    .get_or_init(|| self.characteristic_query())
                    .continuous_group_available(recipient, *index, group)
            })
            .take(LIMIT - found)
            .count();
        let found = found + printed;
        if found == LIMIT {
            return found;
        }
        if self.state.static_sources.is_empty() {
            return found;
        }
        let rules = ability_evaluation::static_combat_requirements(self);
        found + rules.count(self, recipient).min(LIMIT - found)
    }

    /// A partial declaration may need to be revised after consuming a limited slot.
    pub(super) fn has_planeswalker_attack_limit_provider(&self) -> bool {
        self.state.static_sources.iter().any(|&id| {
            self.on_battlefield(id) && self.state.objects[id as usize].card
                .static_fragments().any(|fragment|
                    matches!(fragment, crate::cards::StaticAbilityFragment::ControlledPlaneswalkerAttackLimit
                        | crate::cards::StaticAbilityFragment::SourcePlaneswalkerAttackLimit))
        })
    }

    /// An available printed or granted ability limits attacks on this exact planeswalker.
    pub(super) fn planeswalker_attack_limited(&self, walker: ObjectRef) -> bool {
        let Some(object) = self.state.objects.get(walker.card as usize) else {
            return false;
        };
        if object.zone != Zone::Battlefield
            || self.object_ref(walker.card) != walker
            || self.current_kinds(walker.card) & 64 == 0
        {
            return false;
        }
        self.characteristic_query()
            .walker_has_attack_limit(walker.card)
    }
    fn attack_requirement_sources(&self, mut all: bool) -> impl Iterator<Item = CardId> + '_ {
        use crate::cards::StaticAbilityFragment as F;
        // A prior declaration only satisfies the turn-wide rule. Keep
        // independent requirements in the all-player or named inventory
        // so a vigilant creature can still owe another attack.
        let actor = self.state.active;
        let turn_only =
            all && self.state.combat_rules.as_ref().is_some_and(|rules| {
                rules.require_attack_until_cleanup[actor.index()] != 0
                    && rules.require_all_attack_until_next_turn == [0; 2]
                    && rules.require_opposing_attack_until_next_turn[actor.other().index()] == 0
            }) && self.attached_controller_attack_requirements(actor) == 0;
        all &= !turn_only;
        // Collect possible recipients only. The exact checks below still
        // decide whether each effect applies. An unrelated static provider
        // cannot consume the bounded set of attacker checks.
        let mut named = legality_work::table(false, self.state.objects.len());
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            for fragment in object.card.static_fragments() {
                match fragment {
                    F::AttacksEachCombat | F::AttacksEachCombatUnless(_) => {
                        named[id as usize] = true
                    }
                    F::ControlledCreaturesAttackEachCombat
                    | F::ControlledSubtypeAttacksEachCombat(_)
                    | F::OtherControlledSubtypeAttacksEachCombat(_) => {
                        all |= object.controller == self.state.active;
                    }
                    F::AttachedCreatureAttacksEachCombat => {
                        if let Some(r) = object.attached_to {
                            named[r.card as usize] |= self.object_ref(r.card) == r;
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(roles) = &self.state.roles {
            for row in &roles.source_linked_effects {
                if matches!(
                    row.kind,
                    SourceLinkedEffectKind::AttackPlayerUntilNextTurn
                        | SourceLinkedEffectKind::Goad
                ) {
                    let r = row.recipient;
                    named[r.card as usize] |= self.object_ref(r.card) == r;
                }
            }
        }
        if let Some(grants) = &self.state.self_granted_abilities {
            for grant in grants.iter() {
                if grant.kind == SelfGrantedAbilityKind::AttacksEachCombat {
                    let r = grant.recipient;
                    named[r.card as usize] |= self.object_ref(r.card) == r;
                }
            }
        }
        if let Some(rules) = &self.state.combat_rules {
            for r in &rules.must_attack_this_combat {
                named[r.card as usize] |= self.object_ref(r.card) == *r;
            }
            for row in &rules.creature_requirements {
                named[row.blocker.card as usize] |=
                    row.require_attack && self.object_ref(row.blocker.card) == row.blocker;
            }
        }
        for row in self.active_planeswalker_attack_requirements() {
            named[row.attacker.card as usize] |= self.object_ref(row.attacker.card) == row.attacker;
        }
        // A subtype-wide rule may apply to just a few prior attackers.
        // Reuse the same indexed provider counts as the exact score.
        let groups =
            (turn_only && all).then(|| ability_evaluation::static_combat_requirements(self));
        named
            .into_iter()
            .enumerate()
            .filter_map(move |(i, listed)| {
                let object = &self.state.objects[i];
                (object.zone == Zone::Battlefield
                    && object.controller == actor
                    && !object.tapped
                    && (listed
                        || all && !turn_only
                        || turn_only
                            && (!ability_evaluation::attacked(self, self.object_ref(i as CardId))
                                || groups.as_ref().is_some_and(|rules| {
                                    rules.count(self, self.object_ref(i as CardId)) != 0
                                }))))
                .then_some(i as CardId)
            })
    }

    pub(super) fn combat_requires_company(&self, id: CardId) -> bool {
        self.active_rule_fragment(id, |fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::CantBlockAlone
            )
        })
    }
    fn attack_requires_company(&self, id: CardId) -> bool {
        ability_evaluation::static_combat_requirements(self)
            .company
            .contains(id)
    }
    fn has_exclusive_attacker(&self, player: Player) -> bool {
        ability_evaluation::static_combat_requirements(self).has_only_alone[player.index()]
    }
    // The bounded route matcher can score a singleton separately from
    // the best simultaneous assignment, including limited defenders.
    fn requires_attack_route_matching(&self, actor: Player) -> bool {
        self.has_exclusive_attacker(actor)
            || self
                .active_planeswalker_attack_requirements()
                .next()
                .is_some()
    }
    pub(super) fn has_combat_company_rule(&self, player: Player) -> bool {
        let rules = ability_evaluation::static_combat_requirements(self);
        rules.needs_company[player.index()] || rules.has_only_alone[player.index()]
    }
    pub(super) fn attack_declaration_has_company(&self, attacks: &[Attacker]) -> bool {
        match attacks {
            [] => true,
            [sole] => !self.attack_requires_company(sole.card),
            _ => {
                let rules = ability_evaluation::static_combat_requirements(self);
                rules.only_alone.len() == 0
                    || !legality_work::rows(attacks)
                        .iter()
                        .any(|row| rules.only_alone.contains(row.card))
            }
        }
    }
    pub(super) fn defender_attack_requirements(&self, actor: Player) -> usize {
        use crate::cards::StaticAbilityFragment;
        let requires_attack = |fragment: &StaticAbilityFragment| {
            matches!(
                fragment,
                StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker
            )
        };
        let query = std::cell::OnceCell::new();
        legality_work::relation_reads(self.state.static_sources.len());
        self.state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                let source = &self.state.objects[id as usize];
                source.zone == Zone::Battlefield
                    && source.controller == actor.other()
                    && self
                        .copy_recipe(self.object_ref(id))
                        .map_or(source.card, |copy| copy.definition)
                        .static_fragments()
                        .any(requires_attack)
                    && query
                        .get_or_init(|| self.characteristic_query())
                        .continuous_fragment_available(id, requires_attack)
            })
            .count()
    }

    fn attacks_player_or_planeswalker(attacks: &[Attacker]) -> bool {
        attacks.iter().any(|attack| {
            matches!(
                attack.defender,
                Some(CombatDefender::Player(_) | CombatDefender::Planeswalker(_))
            )
        })
    }

    // Walk the protector table once. A scan of the table per candidate
    // would make a battlefield with many Sieges quadratic.
    pub(super) fn attackable_battles(&self, actor: Player) -> linear::IdSet {
        let mut ids = linear::IdSet::default();
        if let Some(rows) = &self.state.battle_protectors {
            for &(battle, protector) in legality_work::rows(rows) {
                if protector == actor.other()
                    && self.on_battlefield(battle.card)
                    && self.object_ref(battle.card) == battle
                    && self.current_kinds(battle.card) & BATTLE_KIND != 0
                {
                    ids.insert(battle.card);
                }
            }
        }
        ids
    }

    pub(super) fn selected_planeswalkers(attacks: &[Attacker]) -> linear::IdSet {
        let mut occupied = linear::IdSet::default();
        for attack in legality_work::rows(attacks) {
            if let Some(CombatDefender::Planeswalker(walker)) = attack.defender {
                occupied.insert(linear::identity(Some(walker)));
            }
        }
        occupied
    }

    fn specific_attack_inventory(
        &self,
        actor: Player,
        prefix: &[Attacker],
    ) -> SpecificAttackInventory {
        use ability_world::CharacteristicWorld;
        let mut excluded = linear::IdSet::default();
        for attack in legality_work::rows(prefix) {
            excluded.insert(attack.card);
        }
        let eligible = |id: CardId| !excluded.contains(id);
        let mut required_attackers = linear::IdSet::default();
        let mut required_walkers = linear::IdSet::default();
        for row in self
            .active_planeswalker_attack_requirements()
            .filter(|row| eligible(row.attacker.card))
        {
            required_attackers.insert(linear::identity(Some(row.attacker)));
            required_walkers.insert(linear::identity(Some(row.defender)));
        }
        // Preserve required alternatives ahead of optional creatures on an
        // oversized board. A lone attacker cannot add a required teammate.
        if self.has_exclusive_attacker(actor) {
            for id in self
                .attack_requirement_sources(false)
                .filter(|&id| eligible(id))
            {
                required_attackers.insert(linear::identity(Some(self.object_ref(id))));
            }
        }
        // A creature that attacks only alone competes for the best single
        // score, never for a slot in a simultaneous assignment. Bound each
        // search separately so neither kind can crowd the other out.
        let mut preferred_attackers = [Vec::new(), Vec::new()];
        let mut other_attackers = [Vec::new(), Vec::new()];
        let mut required = Vec::new();
        let mut optional = Vec::new();
        let mut battles = Vec::new();
        let attackable = self.attackable_battles(actor);
        // A full assignment can move existing attackers. An extension
        // keeps them fixed, so occupied limited slots cannot contribute.
        let fixed = Self::selected_planeswalkers(prefix);
        let mut overflowed = false;
        let query = self.characteristic_query();
        let restrictions = ability_evaluation::static_combat_requirements(self);
        for (index, object) in self.state.objects.iter().enumerate() {
            if object.zone != Zone::Battlefield {
                continue;
            }
            let id = index as CardId;
            let reference = self.object_ref(id);
            let kinds = query.kinds(id);
            if object.controller == actor
                && !object.tapped
                && kinds & CREATURE_KIND != 0
                && eligible(id)
                // Ineligible creatures cannot spend a slot ahead of a
                // legal declaration. Check haste and defender exceptions
                // using the same rules as the declaration itself.
                && self.can_declare_attacker(actor, id)
            {
                let exclusive = usize::from(restrictions.only_alone.contains(id));
                if required_attackers.contains(linear::identity(Some(reference))) {
                    preferred_attackers[exclusive].push(id);
                } else {
                    other_attackers[exclusive].push(id);
                }
            }
            if attackable.contains(id) {
                push_attack_candidate(&mut battles, reference, &mut overflowed);
            }
            if kinds & PLANESWALKER_KIND != 0 && object.controller == actor.other() {
                let key = linear::identity(Some(reference));
                if fixed.contains(key) && query.walker_has_attack_limit(id) {
                    continue;
                }
                let candidates = if required_walkers.contains(key) {
                    &mut required
                } else {
                    &mut optional
                };
                push_attack_candidate(candidates, reference, &mut overflowed);
            }
        }
        // Battles and planeswalkers have different protection and taxes.
        // A full inventory of one cannot displace the other.
        overflowed |= required.len() + optional.len() > COMBATANTS;
        let walkers: Vec<_> = required
            .into_iter()
            .chain(optional)
            .take(COMBATANTS)
            .collect();
        // A restriction on attacks against a player can still leave a
        // legal Battle or planeswalker. Only creatures with an actual route
        // may occupy a slot in either bounded search.
        let player = CombatDefender::Player(actor.other());
        for candidates in preferred_attackers.iter_mut().chain(&mut other_attackers) {
            legality_work::charge(candidates.len());
            candidates.retain(|&id| {
                self.can_attack_defender(id, player)
                    || battles
                        .iter()
                        .copied()
                        .map(CombatDefender::Battle)
                        .chain(walkers.iter().copied().map(CombatDefender::Planeswalker))
                        .any(|defender| {
                            legality_work::charge(1);
                            self.can_attack_defender(id, defender)
                        })
            });
        }
        // The source inventory deliberately over-approximates subtype-wide
        // requirements. Rank the actual requirements before limiting either
        // the suggested choices or the assignment search. The stable radix
        // order keeps battlefield order within each tied score.
        if self.has_exclusive_attacker(actor)
            && preferred_attackers
                .iter()
                .any(|rows| rows.len() > combat_menu::CLASSES / 2)
        {
            let (player_tax, walker_tax) = self.attack_controller_taxes(actor.other());
            let preference = self.player_attack_preference(actor);
            // Multiple effects may point to the same walker. A single
            // attacker can satisfy only one destination's requirements.
            let mut pairs = linear::IdMap::<usize>::default();
            let mut best_walker = linear::IdMap::<usize>::default();
            if walker_tax == 0 {
                for row in self.active_planeswalker_attack_requirements() {
                    let card = row.attacker.card;
                    let defender = row.defender;
                    if self.object_ref(card) != row.attacker
                        || self.object_ref(defender.card) != defender
                        || !self.on_battlefield(defender.card)
                        || self.state.objects[defender.card as usize].controller != actor.other()
                        || query.kinds(defender.card) & PLANESWALKER_KIND == 0
                        || !self.can_attack_defender(card, CombatDefender::Planeswalker(defender))
                    {
                        continue;
                    }
                    let pair = (u128::from(card) << 64) | u128::from(defender.card);
                    let score = pairs.entry(pair);
                    *score += 1;
                    let best = best_walker.entry(u128::from(card));
                    *best = (*best).max(*score);
                }
            }
            for preferred in &mut preferred_attackers {
                if preferred.len() <= combat_menu::CLASSES / 2 {
                    continue;
                }
                let mut scored = Vec::with_capacity(preferred.len());
                for &card in legality_work::rows(preferred) {
                    let toward_player = if player_tax == 0 && self.can_attack_defender(card, player)
                    {
                        preference + self.player_attack_requirement_count(card)
                    } else {
                        0
                    };
                    let toward_walker = best_walker.get(u128::from(card)).copied().unwrap_or(0);
                    let count = self.attack_requirement_count::<{ usize::MAX }>(card)
                        + toward_player.max(toward_walker);
                    let free = !self.has_source_attack_cost(card);
                    scored.push((card, free, count));
                }
                linear::order(&mut scored, |&(_, free, count)| {
                    (u128::from(!free) << 64) | (usize::MAX - count) as u128
                });
                for (card, (ranked, ..)) in preferred.iter_mut().zip(scored) {
                    *card = ranked;
                }
            }
        }
        let first_exclusive =
            (preferred_attackers[0].len() + other_attackers[0].len()).min(COMBATANTS);
        let mut attackers = Vec::new();
        for (preferred, others) in preferred_attackers.into_iter().zip(other_attackers) {
            overflowed |= preferred.len() + others.len() > COMBATANTS;
            attackers.extend(preferred.into_iter().chain(others).take(COMBATANTS));
        }
        SpecificAttackInventory {
            attackers,
            first_exclusive,
            walkers: walkers
                .into_iter()
                .map(|r| (r, self.planeswalker_attack_limited(r)))
                .collect(),
            battles,
            complete: !overflowed,
        }
    }

    /// Reserve part of the existing suggestion budget for each search.
    /// The caller still emits in battlefield order. A declaration in
    /// progress can only add creatures that attack with others.
    pub(super) fn reserved_attack_candidates(
        &self,
        actor: Player,
        alternatives: &AttackAlternatives,
        selected: &[bool],
    ) -> linear::IdSet {
        let mut reserved = linear::IdSet::default();
        if self.has_exclusive_attacker(actor) {
            let inventory = alternatives
                .inventory
                .get_or_init(|| self.specific_attack_inventory(actor, &[]));
            let (group, exclusive) = inventory.attackers.split_at(inventory.first_exclusive);
            let first = self.state.selected_attackers.is_empty();
            let slots = if first {
                combat_menu::CLASSES / 2
            } else {
                combat_menu::CLASSES
            };
            for candidates in [group, if first { exclusive } else { &[] }] {
                for &card in candidates
                    .iter()
                    .filter(|&&id| !selected[id as usize])
                    .take(slots)
                {
                    reserved.insert(card);
                }
            }
        }
        reserved
    }

    /// Prove a better declaration by adding or reassigning one exact walker
    /// attack. Score every existing route before limiting alternative probes.
    fn specific_attack_route_improves(&self, actor: Player, chosen: &[Attacker]) -> bool {
        let mut positions = legality_work::table(None, self.state.objects.len());
        let mut occupied = linear::IdSet::default();
        let mut player_attacks = 0u32;
        for (index, attack) in legality_work::rows(chosen).iter().enumerate() {
            positions[attack.card as usize] = Some(index);
            match attack.defender {
                Some(CombatDefender::Planeswalker(walker)) => {
                    occupied.insert(linear::identity(Some(walker)));
                }
                Some(CombatDefender::Player(_)) => player_attacks += 1,
                _ => (),
            }
        }
        let player_preference = std::cell::OnceCell::new();
        let mut player_requirements = linear::IdMap::<usize>::default();
        if player_attacks != 0
            && let Some(roles) = &self.state.roles
        {
            for row in &roles.source_linked_effects {
                if requires_attack_against_player(row, actor)
                    && positions[row.recipient.card as usize].is_some_and(|index| {
                        matches!(chosen[index].defender, Some(CombatDefender::Player(_)))
                    })
                    && source_linked_effects::active(self, row)
                {
                    *player_requirements.entry(u128::from(row.recipient.card)) += 1;
                }
            }
        }

        let pair =
            |attacker: CardId, walker: CardId| (u128::from(attacker) << 32) | u128::from(walker);
        let mut weights = linear::IdMap::<usize>::default();
        let mut candidates = Vec::new();
        for row in self.active_planeswalker_attack_requirements() {
            let attacker = &self.state.objects[row.attacker.card as usize];
            let walker = &self.state.objects[row.defender.card as usize];
            if attacker.zone != Zone::Battlefield
                || attacker.controller != actor
                || attacker.tapped
                || self.object_ref(row.attacker.card) != row.attacker
                || walker.zone != Zone::Battlefield
                || walker.controller != actor.other()
                || self.object_ref(row.defender.card) != row.defender
            {
                continue;
            }
            let weight = weights.entry(pair(row.attacker.card, row.defender.card));
            if *weight == 0 {
                candidates.push(row);
            }
            *weight += 1;
        }
        let exclusive = ability_evaluation::static_combat_requirements(self);
        let locked = matches!(chosen, [sole] if exclusive.only_alone.contains(sole.card));
        let chosen_tax = std::cell::OnceCell::new();
        // A free declaration can have a priced alternative. Check every
        // potential tax source before considering a new route compulsory.
        let mut alternative = self
            .has_attack_tax_provider()
            .then(|| legality_work::rows(chosen).to_vec());
        legality_work::charge(candidates.len());
        candidates
            .into_iter()
            .filter_map(|row| {
                let card = row.attacker.card;
                let walker = row.defender;
                let position = positions[card as usize];
                let old = position.and_then(|index| chosen[index].defender);
                let old_score = match old {
                    Some(CombatDefender::Planeswalker(previous)) if previous == walker => {
                        return None;
                    }
                    Some(CombatDefender::Planeswalker(previous)) => {
                        weights.get(pair(card, previous.card)).copied().unwrap_or(0)
                    }
                    Some(CombatDefender::Player(_)) => {
                        *player_preference.get_or_init(|| self.player_attack_preference(actor))
                            + player_requirements
                                .get(u128::from(card))
                                .copied()
                                .unwrap_or(0)
                    }
                    _ => 0,
                };
                let score = *weights
                    .get(pair(card, walker.card))
                    .or_rollback("exact route score");
                (score > old_score).then_some((card, walker, position, old))
            })
            .take(COMBATANTS)
            .any(|(card, walker, position, old)| {
                let defender = CombatDefender::Planeswalker(walker);
                if self.current_kinds(walker.card) & PLANESWALKER_KIND == 0
                    || occupied.contains(linear::identity(Some(walker)))
                        && self.planeswalker_attack_limited(walker)
                    || chosen.is_empty() && self.attack_requires_company(card)
                    || position.is_none()
                        && !chosen.is_empty()
                        && (locked || exclusive.only_alone.contains(card))
                    || !self.can_declare_attacker(actor, card)
                    || !self.can_attack_defender(card, defender)
                {
                    return false;
                }
                let Some(alternative) = &mut alternative else {
                    return true;
                };
                if let Some(index) = position {
                    alternative[index].defender = Some(defender);
                } else {
                    alternative.push(Attacker {
                        card,
                        defender: Some(defender),
                        blocked: false,
                    });
                }
                let funded = self.after_attacker_taps(alternative, |preview| {
                    let (_, walker_cost) = preview.attack_controller_taxes(actor.other());
                    let tax = preview.selected_attack_tax();
                    walker_cost == 0
                        && (position.is_some() || !preview.has_source_attack_cost(card))
                        && tax <= *chosen_tax.get_or_init(|| self.projected_attack_tax())
                        && preview.combat_tax_fundable(actor, tax)
                });
                if let Some(index) = position {
                    alternative[index].defender = old;
                } else {
                    alternative.pop();
                }
                funded
            })
    }

    fn attack_requirement_score(&self, actor: Player, attacks: &[Attacker]) -> usize {
        let player_preference = self.player_attack_preference(actor);
        let ordinary: usize = legality_work::rows(attacks)
            .iter()
            .map(|attack| {
                self.attack_requirement_count::<{ usize::MAX }>(attack.card)
                    + match attack.defender {
                        Some(CombatDefender::Player(_)) => {
                            player_preference + self.player_attack_requirement_count(attack.card)
                        }
                        _ => 0,
                    }
            })
            .sum();
        let mut specific = self.active_planeswalker_attack_requirements().peekable();
        if attacks.is_empty() || specific.peek().is_none() {
            return ordinary;
        }
        // Score the full declaration, independently of its bounded alternatives.
        let mut destinations = legality_work::table(None, self.state.objects.len());
        for attack in legality_work::rows(attacks) {
            destinations[attack.card as usize] = attack.defender;
        }
        ordinary
            + specific
                .filter(|row| {
                    destinations[row.attacker.card as usize]
                        == Some(CombatDefender::Planeswalker(row.defender))
                        && self.object_ref(row.attacker.card) == row.attacker
                })
                .count()
    }

    /// Maximize requirements with capacity-one planeswalker slots. When
    /// extending a partial declaration, its attackers and defenders stay fixed.
    /// Taxed routes only participate once that exact route has been chosen.
    fn maximum_attack_requirements(
        &self,
        actor: Player,
        chosen: &[Attacker],
        extending: bool,
        company: bool,
        defender_requirements: usize,
        inventory: Option<&SpecificAttackInventory>,
    ) -> Option<usize> {
        let fixed = if extending { chosen } else { &[] };
        let mut declarations = legality_work::table(None, self.state.objects.len());
        let mut occupied = legality_work::table(false, self.state.objects.len());
        for a in legality_work::rows(chosen) {
            declarations[a.card as usize] = a.defender;
            if extending && let Some(CombatDefender::Planeswalker(r)) = a.defender {
                occupied[r.card as usize] = true;
            }
        }
        let player_preference = self.player_attack_preference(actor);
        let mut specific = std::collections::BTreeMap::<ObjectRef, _>::new();
        let mut slots = std::collections::BTreeMap::new();
        let candidates = inventory.map_or(&[][..], |rows| {
            if fixed.is_empty() {
                rows.attackers.as_slice()
            } else {
                &rows.attackers[..rows.first_exclusive]
            }
        });
        if let Some(inventory) = inventory {
            slots.extend(inventory.walkers.iter().copied());
            let candidates = linear::IdSet::cards(candidates);
            for row in self.active_planeswalker_attack_requirements() {
                if candidates.contains(u128::from(row.attacker.card))
                    && self.object_ref(row.attacker.card) == row.attacker
                    && slots.contains_key(&row.defender)
                {
                    let routes = specific
                        .entry(row.attacker)
                        .or_insert_with(std::collections::BTreeMap::<ObjectRef, usize>::new);
                    *routes.entry(row.defender).or_default() += 1;
                }
            }
        }
        let company = company && (inventory.is_none() || self.has_combat_company_rule(actor));
        let require_all = self.has_global_attack_requirement(actor)
            || company
            || defender_requirements != 0
            || self.has_player_attack_requirements(actor);
        let all_controlled = (inventory.is_none() && require_all)
            .then_some(&self.state.objects)
            .into_iter()
            .flat_map(|objects| objects.iter().enumerate())
            .filter(|(_, object)| object.zone == Zone::Battlefield && object.controller == actor)
            .map(|(id, _)| id as CardId);
        let mut eligible = (inventory.is_none() && !require_all)
            .then(|| self.attack_requirement_sources(false))
            .into_iter()
            .flatten()
            .chain(all_controlled)
            .chain(candidates.iter().copied())
            .filter_map(|id| {
                let count = self.attack_requirement_count::<{ usize::MAX }>(id);
                let player_count = self.player_attack_requirement_count(id);
                ((count > 0
                    || player_count > 0
                    || !specific.is_empty() && specific.contains_key(&self.object_ref(id))
                    || player_preference > 0
                    || company
                    || defender_requirements != 0)
                    && (!extending || declarations[id as usize].is_none())
                    && (declarations[id as usize].is_some() || !self.has_source_attack_cost(id))
                    && self.can_declare_attacker(actor, id))
                .then_some((id, count, player_count))
            })
            .peekable();
        let fixed_score = self.attack_requirement_score(actor, fixed);
        let fixed_defender =
            defender_requirements * usize::from(Self::attacks_player_or_planeswalker(fixed));
        let restrictions = ability_evaluation::static_combat_requirements(self);
        if matches!(fixed, [sole] if restrictions.only_alone.contains(sole.card))
            || eligible.peek().is_none()
        {
            return self
                .attack_declaration_has_company(fixed)
                .then_some(fixed_score + fixed_defender);
        }
        let (walkers, battles) = inventory
            .map(|rows| (rows.walkers.clone(), rows.battles.clone()))
            .unwrap_or_else(|| {
                let walkers = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter_map(|(i, o)| {
                        let id = i as CardId;
                        (o.zone == Zone::Battlefield
                            && o.controller == actor.other()
                            && self.current_kinds(id) & 64 != 0)
                            .then(|| {
                                let reference = self.object_ref(id);
                                (reference, self.planeswalker_attack_limited(reference))
                            })
                    })
                    .collect();
                let battles = (0..self.state.objects.len())
                    .map(|i| self.object_ref(i as CardId))
                    .filter(|&r| self.battle_can_be_attacked_by(r, actor))
                    .collect();
                (walkers, battles)
            });
        let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
        if inventory.is_some() {
            legality_work::product(candidates.len(), walkers.len() + battles.len());
            let qualifying_bonus = defender_requirements - fixed_defender;
            let mut routes = Vec::new();
            let player = CombatDefender::Player(actor.other());
            for (id, requirements, player_requirements) in eligible {
                let alone = company && fixed.is_empty() && !self.attack_requires_company(id);
                let selected = declarations[id as usize];
                let weights = specific.get(&self.object_ref(id));
                let mut independent = ((player_cost == 0 || selected == Some(player))
                    && self.can_attack_defender(id, player))
                .then_some(requirements + player_requirements + player_preference);
                let battle = battles
                    .iter()
                    .any(|&r| self.can_attack_defender(id, CombatDefender::Battle(r)))
                    .then_some(requirements);
                let available_walker = |walker: ObjectRef, shared: bool| {
                    let route = CombatDefender::Planeswalker(walker);
                    (!shared || !occupied[walker.card as usize])
                        && (walker_cost == 0 || selected == Some(route))
                        && self.can_attack_defender(id, route)
                };
                let mut shared_routes = Vec::new();
                for (&walker, &score) in weights.into_iter().flatten() {
                    let Some(&shared) = slots.get(&walker) else {
                        continue;
                    };
                    if !available_walker(walker, shared) {
                        continue;
                    }
                    let score = requirements + score;
                    if shared {
                        shared_routes.push((walker, score));
                    } else {
                        independent = independent.max(Some(score));
                    }
                }
                let mut best_free = independent.max(battle.filter(|_| qualifying_bonus == 0));
                if (requirements != 0 || qualifying_bonus != 0 || company)
                    && best_free < Some(requirements)
                {
                    // Routes without an exact weight matter only when they
                    // can improve the score or supply a needed companion.
                    let allowed = walkers.iter().copied().filter(|(walker, _)| {
                        weights.is_none_or(|weights| !weights.contains_key(walker))
                            && (walker_cost == 0
                                || selected == Some(CombatDefender::Planeswalker(*walker)))
                    });
                    if allowed
                        .clone()
                        .any(|(walker, shared)| !shared && available_walker(walker, shared))
                    {
                        independent = Some(requirements);
                        best_free = Some(requirements);
                    } else {
                        shared_routes.extend(allowed.filter_map(|(walker, shared)| {
                            (shared && available_walker(walker, shared))
                                .then_some((walker, requirements))
                        }));
                    }
                }
                shared_routes.retain(|&(_, score)| best_free < Some(score));
                routes.push(SpecificAttackRoutes {
                    battle,
                    independent,
                    shared: shared_routes,
                    alone,
                    only_alone: restrictions.only_alone.contains(id),
                });
            }
            return maximum_specific_attack_matching(
                routes,
                fixed.len(),
                fixed_score + fixed_defender,
                if company { 2 } else { 0 },
                self.attack_declaration_has_company(fixed),
                qualifying_bonus,
            );
        }
        let mut free = fixed_score;
        let mut free_count = fixed.len();
        let mut best_single = 0;
        let mut free_defender = fixed_defender != 0;
        let mut edges = Vec::new();
        for (id, requirements, player_requirements) in eligible {
            let allowed_alone = company && fixed.is_empty() && !self.attack_requires_company(id);
            // A voluntarily selected taxable attack is already paid for purposes
            // of maximizing the remaining requirements; no unchosen attacker is
            // compelled to pay the tax.
            let player = CombatDefender::Player(actor.other());
            let selected_defender = declarations[id as usize];
            let player_free = (player_cost == 0 || selected_defender == Some(player))
                && self.can_attack_defender(id, player);
            if player_free {
                // In a two-player game, only creatures of the effect's
                // controller can attack another player besides that controller.
                let score = requirements + player_requirements + player_preference;
                free += score;
                free_count += 1;
                free_defender = true;
                if allowed_alone {
                    best_single = best_single.max(score + defender_requirements);
                }
                continue;
            }
            let battle_free = battles
                .iter()
                .any(|&r| self.can_attack_defender(id, CombatDefender::Battle(r)));
            let walker_free = walkers.iter().any(|&(r, limited)| {
                let defender = CombatDefender::Planeswalker(r);
                !limited
                    && (walker_cost == 0 || selected_defender == Some(defender))
                    && self.can_attack_defender(id, defender)
            });
            let has_free_route = battle_free || walker_free;
            if has_free_route {
                free += requirements;
                free_count += 1;
            }
            if walker_free || battle_free && defender_requirements == 0 {
                free_defender |= walker_free;
                if allowed_alone {
                    best_single = best_single.max(requirements + defender_requirements);
                }
                continue;
            }
            let slots: Vec<_> = walkers
                .iter()
                .enumerate()
                .filter_map(|(n, &(r, limited))| {
                    let defender = CombatDefender::Planeswalker(r);
                    (limited
                        && !occupied[r.card as usize]
                        && (walker_cost == 0 || selected_defender == Some(defender))
                        && self.can_attack_defender(id, defender))
                    .then_some(n)
                })
                .collect();
            let qualifies = !slots.is_empty();
            if allowed_alone && (has_free_route || qualifies) {
                best_single =
                    best_single.max(requirements + defender_requirements * usize::from(qualifies));
            }
            if has_free_route {
                // A battle attacker can switch to an open limited walker.
                // If another attacker uses that slot, it already qualifies.
                free_defender |= qualifies;
            } else if qualifies {
                edges.push((requirements, slots));
            }
        }
        if !company && defender_requirements == 0 {
            return Some(free + maximum_attack_matching(&edges, walkers.len()));
        }
        // Matchable attacker sets form a matroid: a weight-optimal matching
        // also reaches maximum cardinality, including zero-weight attackers.
        let (score, count) = attack_matching_score_and_count(&edges, walkers.len());
        let defender_score = defender_requirements * usize::from(free_defender || count != 0);
        if !company || free_count + count >= 2 {
            Some(free + score + defender_score)
        } else if fixed.is_empty() {
            Some(best_single)
        } else {
            self.attack_declaration_has_company(fixed)
                .then_some(fixed_score + fixed_defender)
        }
    }

    // A restriction or characteristic query can inspect the entire game.
    // Bound the number of these queries before constructing a matching.
    fn bounded_attack_assignment(&self, actor: Player) -> bool {
        let mut combatants = 0;
        let mut walkers = 0;
        for (i, o) in self.state.objects.iter().enumerate() {
            if o.zone != Zone::Battlefield {
                continue;
            }
            combatants += 1;
            if combatants > COMBATANTS {
                return false;
            }
            if o.controller != actor && self.current_kinds(i as CardId) & 64 != 0 {
                walkers += 1;
                if walkers > DEFENDERS {
                    return false;
                }
            }
        }
        true
    }

    // Global requirements permit reversible defender choices. Completion
    // can recheck the first COMBATANTS choices even on an oversized board.
    // Check any later choice as it arrives. Pair-specific and company
    // requirements still apply at the original point of selection.
    pub(super) fn check_attack_choice_now(&self, actor: Player) -> bool {
        self.has_combat_company_rule(actor)
            || self.opposing_attack_requirements(actor) != 0
            || self.has_player_attack_requirements(actor)
            || self
                .active_planeswalker_attack_requirements()
                .next()
                .is_some()
            || self.defender_attack_requirements(actor) != 0
            || self.state.selected_attackers.len() >= COMBATANTS
                && self.global_attack_requirements()[actor.index()] != 0
    }

    pub(super) fn attack_cost_with_selection_fundable(
        &self,
        actor: Player,
        card: CardId,
        defender: CombatDefender,
    ) -> bool {
        let mut attackers = self.state.selected_attackers.clone();
        attackers.push(Attacker {
            card,
            defender: Some(defender),
            blocked: false,
        });
        self.attackers_fundable(actor, &attackers)
    }

    pub(super) fn attack_choice_extendable(
        &self,
        actor: Player,
        card: CardId,
        defender: CombatDefender,
        alternatives: &AttackAlternatives,
    ) -> bool {
        let mut chosen = self.state.selected_attackers.clone();
        chosen.push(Attacker {
            card,
            defender: Some(defender),
            blocked: false,
        });
        let company = self.attack_declaration_has_company(&chosen);
        let exclusive = ability_evaluation::static_combat_requirements(self);
        // A lone attacker needing company can add a companion. An exclusive
        // attacker cannot repair an invalid selection by adding more attackers.
        if !company && (chosen.len() > 1 || exclusive.only_alone.contains(card)) {
            return false;
        }
        let source_tax = legality_work::rows(&chosen)
            .iter()
            .any(|attack| self.has_source_attack_cost(attack.card));
        let specific = self.requires_attack_route_matching(actor);
        let taxed_company = !company && self.has_source_declaration_tax(actor);
        if !specific && !taxed_company && !self.bounded_attack_assignment(actor) {
            // Switching this creature to an untaxed, legal attack on
            // the player costs no other creature a defender slot.
            let player = CombatDefender::Player(actor.other());
            if defender != player
                && (self.player_attack_preference(actor) != 0
                    || self.player_attack_requirement_count(card) != 0)
                && self.attack_controller_taxes(actor.other()).0 == 0
                && self.can_attack_defender(card, player)
            {
                return false;
            }
            if company {
                return !source_tax || self.attackers_fundable(actor, &chosen);
            }
            // A lone attacker must have a potential companion. Inspect
            // a bounded prefix, including animated permanents. Beyond it
            // the declaration is provisional and can always be cancelled.
            return self
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    *i != card as usize
                        && o.zone == Zone::Battlefield
                        && o.controller == actor
                        && !o.tapped
                })
                .enumerate()
                .any(|(probe, (i, _))| {
                    probe == COMBATANTS || self.can_declare_attacker(actor, i as CardId)
                });
        }
        let taxed = *alternatives
            .taxed
            .get_or_init(|| self.has_attack_tax_provider());
        let inventory = (specific || taxed_company).then(|| {
            alternatives
                .inventory
                .get_or_init(|| self.specific_attack_inventory(actor, &[]))
        });
        let partial = inventory.is_some_and(|rows| !rows.complete);
        let defender_requirements = *alternatives
            .defender_requirements
            .get_or_init(|| self.defender_attack_requirements(actor));
        let free_score = || {
            *alternatives.free_score.get_or_init(|| {
                self.maximum_attack_requirements(
                    actor,
                    &[],
                    false,
                    true,
                    defender_requirements,
                    inventory,
                )
            })
        };
        if exclusive.only_alone.contains(card) && (!taxed || partial) {
            // A singleton is already the whole declaration. Score the
            // exact proposed route even if a bounded search omitted it.
            let submitted = self.attack_requirement_score(actor, &chosen)
                + defender_requirements
                    * usize::from(Self::attacks_player_or_planeswalker(&chosen));
            return (!taxed || self.attackers_fundable(actor, &chosen))
                && free_score().is_none_or(|best| best <= submitted);
        }
        if partial {
            // The bounded alternatives cannot disprove an extension of
            // this partial declaration. Finish still checks its full score,
            // company and payment after the player's other selections.
            return !taxed || !company || self.attackers_fundable(actor, &chosen);
        }
        if !taxed
            && company
            && defender_requirements == 0
            && !self.has_global_attack_requirement(actor)
            && !self.has_player_attack_requirements(actor)
            && self
                .active_planeswalker_attack_requirements()
                .next()
                .is_none()
            && !self
                .attack_requirement_sources(false)
                .any(|id| self.attacks_each_combat(id))
        {
            return true;
        }
        let declarable_score = |chosen: &[Attacker], extending: bool| {
            if !extending && !taxed && specific {
                return free_score();
            }
            self.maximum_attack_requirements(
                actor,
                chosen,
                extending,
                true,
                defender_requirements,
                inventory,
            )
        };
        if taxed && !company {
            // Company needs one other legal attacker. An exact requirement
            // can make both the companion's identity and their defender matter.
            let mut routes = vec![CombatDefender::Player(actor.other())];
            if let Some(inventory) = inventory {
                routes.extend(
                    inventory
                        .battles
                        .iter()
                        .copied()
                        .map(CombatDefender::Battle),
                );
                routes.extend(inventory.walkers.iter().filter_map(|&(walker, limited)| {
                    let route = CombatDefender::Planeswalker(walker);
                    (defender != route || !limited).then_some(route)
                }));
                legality_work::product(inventory.first_exclusive, routes.len());
                let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
                let required_with_free_companion = std::cell::OnceCell::new();
                // The same pair must satisfy requirements and leave enough
                // untapped mana sources to pay its actual attack tax.
                return legality_work::rows(&inventory.attackers[..inventory.first_exclusive])
                    .iter()
                    .copied()
                    .filter(|&other| other != card && self.can_declare_attacker(actor, other))
                    .any(|other| {
                        routes.iter().copied().any(|route| {
                            if !self.can_attack_defender(other, route) {
                                return false;
                            }
                            let pair = [
                                chosen[0].clone(),
                                Attacker {
                                    card: other,
                                    defender: Some(route),
                                    blocked: false,
                                },
                            ];
                            let free = !self.has_source_attack_cost(other)
                                && match route {
                                    CombatDefender::Player(_) => player_cost == 0,
                                    CombatDefender::Planeswalker(_) => walker_cost == 0,
                                    CombatDefender::Battle(_) => true,
                                };
                            // A free route changes the fixed extension, but
                            // adds no voluntary taxed route to the baseline.
                            let required = if free {
                                *required_with_free_companion
                                    .get_or_init(|| declarable_score(&chosen, false))
                            } else {
                                declarable_score(&pair, false)
                            };
                            required == declarable_score(&pair, true)
                                && self.attackers_fundable(actor, &pair)
                        })
                    });
            }
            for (i, o) in self.state.objects.iter().enumerate() {
                if o.zone != Zone::Battlefield {
                    continue;
                }
                let r = self.object_ref(i as CardId);
                if self.battle_can_be_attacked_by(r, actor) {
                    routes.push(CombatDefender::Battle(r));
                }
                if o.controller != actor
                    && self.current_kinds(r.card) & 64 != 0
                    && (defender != CombatDefender::Planeswalker(r)
                        || !self.planeswalker_attack_limited(r))
                {
                    routes.push(CombatDefender::Planeswalker(r));
                }
            }
            let companions = self.state.objects.iter().enumerate().filter_map(|(i, o)| {
                let other = i as CardId;
                (other != card
                    && o.zone == Zone::Battlefield
                    && self.can_declare_attacker(actor, other))
                .then_some(other)
            });
            let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
            let mut companion = None;
            let mut best_price = (u32::MAX, true);
            let prefer_qualifier =
                defender_requirements != 0 && matches!(defender, CombatDefender::Battle(_));
            for other in companions {
                for &d in &routes {
                    let tax = match d {
                        CombatDefender::Player(_) => player_cost,
                        CombatDefender::Planeswalker(_) => walker_cost,
                        CombatDefender::Battle(_) => 0,
                    };
                    let price = (
                        tax.checked_add(self.source_declaration_tax(other))
                            .capacity("attack tax exhausted"),
                        prefer_qualifier && matches!(d, CombatDefender::Battle(_)),
                    );
                    if (companion.is_none() || price < best_price)
                        && self.can_attack_defender(other, d)
                    {
                        companion = Some(Attacker {
                            card: other,
                            defender: Some(d),
                            blocked: false,
                        });
                        best_price = price;
                    }
                }
            }
            let Some(other) = companion else {
                return false;
            };
            chosen.push(other);
        }
        (!taxed || self.attackers_fundable(actor, &chosen))
            && (declarable_score(&chosen, false) == declarable_score(&chosen, true)
                || source_tax && self.paid_source_attack_requirements_complete(actor, &chosen))
    }

    // Above the assignment bound, use the same bounded class inventory
    // as the attack menu. A company attacker needs a jointly legal second
    // route. Two attackers cannot rely solely on the same limited slot.
    fn can_supply_large_defender_attack(&self, actor: Player) -> bool {
        use FreeAttackRoutes::{Independent, Limited, None as NoRoute};
        let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
        if player_cost != 0 && walker_cost != 0 {
            return false;
        }
        let player = CombatDefender::Player(actor.other());
        let defenders = std::cell::OnceCell::new();
        let mut extra = 0;
        let mut qualifying = NoRoute;
        let mut companions = NoRoute;
        let restrictions = ability_evaluation::static_combat_requirements(self);
        for id in self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == actor
                    && !object.tapped
                    && restrictions.permits_defender(id, actor.other())
                    && self.combat_candidate(id, 1, false, &mut extra))
                .then_some(id)
            })
            .take(COMBATANTS)
        {
            if !self.can_declare_attacker(actor, id) || self.has_source_attack_cost(id) {
                continue;
            }
            let (battles, walkers) = defenders.get_or_init(|| {
                let (battles, walkers) = self.attack_defenders(actor, None, false);
                let walkers: Vec<_> = walkers
                    .into_iter()
                    .filter_map(|defender| {
                        let CombatDefender::Planeswalker(reference) = defender else {
                            return None;
                        };
                        Some((
                            defender,
                            if self.planeswalker_attack_limited(reference) {
                                Limited(reference)
                            } else {
                                Independent
                            },
                        ))
                    })
                    .collect();
                (battles, walkers)
            });
            let qualifying_routes = if player_cost == 0 && self.can_attack_defender(id, player) {
                Independent
            } else if walker_cost == 0 {
                walkers
                    .iter()
                    .filter_map(|&(defender, route)| {
                        self.can_attack_defender(id, defender).then_some(route)
                    })
                    .fold(NoRoute, FreeAttackRoutes::union)
            } else {
                NoRoute
            };
            if qualifying_routes != NoRoute && !self.attack_requires_company(id)
                || qualifying_routes.can_pair(companions)
            {
                return true;
            }
            let all_routes = if battles
                .iter()
                .any(|&target| self.can_attack_defender(id, target))
            {
                Independent
            } else {
                qualifying_routes
            };
            if all_routes.can_pair(qualifying) {
                return true;
            }
            companions = companions.union(all_routes);
            qualifying = qualifying.union(qualifying_routes);
        }
        false
    }

    fn paid_source_attack_requirements_complete(&self, actor: Player, chosen: &[Attacker]) -> bool {
        let defender_requirements = self.defender_attack_requirements(actor);
        let score = |attacks: &[Attacker]| {
            self.attack_requirement_score(actor, attacks)
                + defender_requirements * usize::from(Self::attacks_player_or_planeswalker(attacks))
        };
        let submitted_score = score(chosen);
        let company = self.has_combat_company_rule(actor);
        let inventory = self.specific_attack_inventory(actor, &[]);
        let maximum = |selected| {
            self.maximum_attack_requirements(
                actor,
                selected,
                false,
                company,
                defender_requirements,
                Some(&inventory),
            )
        };
        if maximum(&[]).is_some_and(|best| best > submitted_score) {
            return false;
        }
        let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
        // This is an upper bound on a complete, destination-tax-free
        // inventory. Chosen attackers are eligible, so the matcher can
        // include or leave them out independently of funding.
        if inventory.complete
            && player_cost == 0
            && walker_cost == 0
            && maximum(chosen).is_none_or(|best| best <= submitted_score)
        {
            return true;
        }

        // Compare against the provided declaration, including a new pair
        // which may not yet appear in state.selected_attackers.
        let payer_ceiling = self.after_attacker_taps(chosen, Game::selected_attack_tax);
        let improves = |attacks: &[Attacker]| {
            score(attacks) > submitted_score
                && self.attack_declaration_has_company(attacks)
                && self.after_attacker_taps(attacks, |preview| {
                    let cost = preview.selected_attack_tax();
                    cost <= payer_ceiling && preview.combat_tax_fundable(actor, cost)
                })
        };
        let mut alternative = legality_work::rows(chosen).to_vec();
        let mut positions = legality_work::table(None, self.state.objects.len());
        let mut occupied = linear::IdMap::<CardId>::default();
        for (position, attack) in chosen.iter().enumerate() {
            positions[attack.card as usize] = Some(position);
            if let Some(CombatDefender::Planeswalker(walker)) = attack.defender {
                *occupied.entry(linear::identity(Some(walker))) = attack.card;
            }
        }
        let destination_price = |route| match route {
            CombatDefender::Player(_) => player_cost,
            CombatDefender::Planeswalker(_) => walker_cost,
            CombatDefender::Battle(_) => 0,
        };
        let player = CombatDefender::Player(actor.other());
        let routes = std::iter::once((player, false))
            .chain(
                inventory
                    .battles
                    .iter()
                    .copied()
                    .map(|battle| (CombatDefender::Battle(battle), false)),
            )
            .chain(
                inventory
                    .walkers
                    .iter()
                    .map(|&(walker, limited)| (CombatDefender::Planeswalker(walker), limited)),
            )
            .collect::<Vec<_>>();
        // A competing free singleton was already scored by maximum(&[]).
        // A paid singleton can change routes, but cannot add a teammate.
        let candidates = match chosen {
            [sole]
                if ability_evaluation::static_combat_requirements(self)
                    .only_alone
                    .contains(sole.card) =>
            {
                std::slice::from_ref(&sole.card)
            }
            _ => &inventory.attackers[..inventory.first_exclusive],
        };
        legality_work::product(candidates.len(), routes.len());
        let mut probes = 0;
        let mut grouped = Vec::new();
        let mut retaining_paid = 1usize;
        let mut allowing_omissions = 1usize;
        for &card in candidates {
            let position = positions[card as usize];
            let paid_source = self.has_source_attack_cost(card);
            if position.is_none() && paid_source || !self.can_declare_attacker(actor, card) {
                continue;
            }
            let already_paying = position.is_some_and(|index| {
                paid_source
                    || chosen[index]
                        .defender
                        .is_some_and(|defender| destination_price(defender) != 0)
            });
            let mut options = Vec::new();
            for &(route, limited) in &routes {
                if !already_paying && destination_price(route) != 0
                    || !self.can_attack_defender(card, route)
                {
                    continue;
                }
                options.push((route, limited));
                let occupied_by_another = limited
                    && matches!(route, CombatDefender::Planeswalker(walker)
                        if occupied.get(linear::identity(Some(walker))).is_some_and(|&other| other != card));
                if position.is_some_and(|index| chosen[index].defender == Some(route))
                    || occupied_by_another
                    || probes == COMBATANTS
                {
                    continue;
                }
                probes += 1;
                let attack = Attacker {
                    card,
                    defender: Some(route),
                    blocked: false,
                };
                if let Some(index) = position {
                    alternative[index] = attack;
                } else {
                    alternative.push(attack);
                }
                if improves(&alternative) {
                    return false;
                }
                if let Some(index) = position {
                    alternative[index] = chosen[index].clone();
                } else {
                    alternative.pop();
                }
            }
            if !options.is_empty() {
                let choice = AttackRouteChoices {
                    card,
                    routes: options,
                    already_paying,
                };
                retaining_paid = retaining_paid.saturating_mul(choice.option_count(false));
                allowing_omissions = allowing_omissions.saturating_mul(choice.option_count(true));
                grouped.push(choice);
            }
        }
        if allowing_omissions <= COMBATANTS {
            return !funded_attack_combination(
                &grouped,
                allowing_omissions,
                true,
                chosen,
                &improves,
            );
        }
        // Preserve the full joint search for changes of destination.
        if retaining_paid <= COMBATANTS
            && funded_attack_combination(&grouped, retaining_paid, false, chosen, &improves)
        {
            return false;
        }
        if company || defender_requirements != 0 {
            return true;
        }
        // Try omitting a priced attack without enumerating extra declarations
        // by idle creatures that satisfy no attack requirement. All selected
        // creatures retain their alternatives, including omission and swaps.
        let all =
            self.has_global_attack_requirement(actor) || self.player_attack_preference(actor) != 0;
        let mut required = linear::IdSet::default();
        for card in self.attack_requirement_sources(all) {
            required.insert(card);
        }
        legality_work::charge(grouped.len());
        grouped.retain(|choice| {
            positions[choice.card as usize].is_some() || required.contains(choice.card)
        });
        let focused = legality_work::rows(&grouped)
            .iter()
            .fold(1usize, |count, choice| {
                count.saturating_mul(choice.option_count(true))
            });
        focused > COMBATANTS
            || !funded_attack_combination(&grouped, focused, true, chosen, &improves)
    }

    // On an oversized board a free attack on the player can vacate a
    // limited slot for a creature that can only attack a planeswalker.
    // Preserve every exact defender requirement already satisfied. No
    // attacker changes its tap, cost, or company in this alternative.
    fn free_walker_slots<'a>(
        &self,
        actor: Player,
        chosen: &'a [Attacker],
    ) -> std::borrow::Cow<'a, [Attacker]> {
        let mut prefix = std::borrow::Cow::Borrowed(chosen);
        if !legality_work::rows(chosen)
            .iter()
            .any(|a| matches!(a.defender, Some(CombatDefender::Planeswalker(_))))
            || self.attack_controller_taxes(actor.other()).0 != 0
        {
            return prefix;
        }
        let mut required = linear::IdSet::default();
        let pair = |card: CardId, walker: CardId| (u128::from(card) << 64) | u128::from(walker);
        for row in self.active_planeswalker_attack_requirements() {
            if self.object_ref(row.attacker.card) == row.attacker
                && self.object_ref(row.defender.card) == row.defender
            {
                required.insert(pair(row.attacker.card, row.defender.card));
            }
        }
        let player = CombatDefender::Player(actor.other());
        for (i, attack) in legality_work::rows(chosen).iter().enumerate() {
            if let Some(CombatDefender::Planeswalker(walker)) = attack.defender
                && !required.contains(pair(attack.card, walker.card))
                && self.can_attack_defender(attack.card, player)
            {
                prefix.to_mut()[i].defender = Some(player);
            }
        }
        prefix
    }

    pub(super) fn attack_declaration_complete(&self, actor: Player) -> bool {
        let chosen = &self.state.selected_attackers;
        // Pair legality, uniqueness and defender capacity were checked as
        // each selection was recorded. No priority passes between choices.
        if !self.attack_declaration_has_company(chosen) {
            return false;
        }
        let mut selected = legality_work::table(false, self.state.objects.len());
        for a in chosen {
            if std::mem::replace(&mut selected[a.card as usize], true) {
                return false;
            }
        }
        if legality_work::rows(chosen)
            .iter()
            .any(|attack| self.has_source_attack_cost(attack.card))
        {
            return self.paid_source_attack_requirements_complete(actor, chosen);
        }
        let specific = self.requires_attack_route_matching(actor);
        let bounded = specific || self.bounded_attack_assignment(actor);
        let company = self.has_combat_company_rule(actor);
        let defender_requirements = self.defender_attack_requirements(actor);
        if !bounded
            && defender_requirements != 0
            && !Self::attacks_player_or_planeswalker(chosen)
            && self.can_supply_large_defender_attack(actor)
        {
            return false;
        }
        if !bounded
            || !company
                && defender_requirements == 0
                && !self.has_global_attack_requirement(actor)
                && !self.has_player_attack_requirements(actor)
                && !self.has_planeswalker_attack_limit_provider()
                && !specific
        {
            let taxes = std::cell::OnceCell::new();
            let player_required = !bounded && self.player_attack_preference(actor) != 0;
            let player = CombatDefender::Player(actor.other());
            // This is the same free alternative checked at selection for
            // every pair after the prefix. A player never has to pay a tax.
            if player_required
                && chosen.iter().take(COMBATANTS).any(|a| {
                    a.defender != Some(player)
                        && taxes
                            .get_or_init(|| self.attack_controller_taxes(actor.other()))
                            .0
                            == 0
                        && self.can_attack_defender(a.card, player)
                })
            {
                return false;
            }
            let all = player_required || self.has_global_attack_requirement(actor);
            let others = std::cell::OnceCell::new();
            let restrictions = ability_evaluation::static_combat_requirements(self);
            let mut extra = 0;
            return self
                .attack_requirement_sources(all)
                .filter(|&id| {
                    // An indexed rejection doesn't consume a full attacker probe.
                    !selected[id as usize]
                        && restrictions.permits_defender(id, actor.other())
                        && self.combat_candidate(id, 1, false, &mut extra)
                })
                .take(COMBATANTS)
                .all(|id| {
                    let any_defender = self.attack_requirement_count::<1>(id) != 0;
                    if (!any_defender
                        && !player_required
                        && self.player_attack_requirement_count(id) == 0)
                        || !self.can_declare_attacker(actor, id)
                        || self.has_source_attack_cost(id)
                        || chosen.is_empty() && self.attack_requires_company(id)
                    {
                        return true;
                    }
                    let &(player_cost, walker_cost) =
                        taxes.get_or_init(|| self.attack_controller_taxes(actor.other()));
                    if player_cost == 0 && self.can_attack_defender(id, player) {
                        return false;
                    }
                    if !any_defender {
                        // A requirement to attack a particular player does
                        // not compel attacking that player's planeswalker.
                        return true;
                    }
                    let (battles, walkers) =
                        others.get_or_init(|| self.attack_defenders(actor, None, false));
                    !battles
                        .iter()
                        .chain(walkers.iter().filter(|_| walker_cost == 0))
                        .any(|&d| self.can_attack_defender(id, d))
                });
        }
        let actual_defender =
            defender_requirements * usize::from(Self::attacks_player_or_planeswalker(chosen));
        let inventory = specific.then(|| self.specific_attack_inventory(actor, &[]));
        let score = self.attack_requirement_score(actor, chosen) + actual_defender;
        let partial = inventory.as_ref().is_some_and(|rows| !rows.complete);
        // When alternatives are incomplete, rely on an all-free alternative
        // or one that extends the exact submitted declaration without a tax.
        // A speculative additional attacker could tap a needed mana source.
        let payment_due = partial && self.attack_payment_required();
        let alternative = self.maximum_attack_requirements(
            actor,
            if payment_due { &[] } else { chosen },
            false,
            company,
            defender_requirements,
            inventory.as_ref(),
        );
        if alternative.is_some_and(|alternative| alternative > score) {
            return false;
        }
        if !partial {
            return true;
        }
        if self.specific_attack_route_improves(actor, chosen) {
            return false;
        }
        if payment_due {
            return true;
        }
        // Already submitted attackers do not consume space in the bounded
        // extension, and their required walkers need not claim priority.
        let prefix = self.free_walker_slots(actor, chosen);
        let remaining = self.specific_attack_inventory(actor, &prefix);
        self.maximum_attack_requirements(
            actor,
            &prefix,
            true,
            company,
            defender_requirements,
            Some(&remaining),
        )
        .is_none_or(|extended| extended <= score)
    }

    fn combat_restriction_from(&self, source: CardId, subject: CardId, attack: bool) -> bool {
        let object = &self.state.objects[source as usize];
        if object.zone != Zone::Battlefield {
            return false;
        }
        // The restriction and its guard belong to the same printed ability.
        let mut query = None;
        let reference = self.object_ref(source);
        for (index, group) in object.card.static_ability_groups().iter().enumerate() {
            for fragment in group.fragments {
                let crate::cards::StaticAbilityFragment::CombatRestriction(rule) = fragment else {
                    continue;
                };
                let applies = match rule.subject {
                    Subject::Source => source == subject,
                    Subject::Attached => object.attached_to == Some(self.object_ref(subject)),
                    _ => false,
                };
                if applies
                    && (if attack { rule.attack } else { rule.block })
                    && query
                        .get_or_insert_with(|| self.characteristic_query())
                        .continuous_group_available(reference, index, group)
                    && rule.unless.is_none_or(|guard| {
                        !self.step_guard(guard, object.controller, reference, object.tapped)
                    })
                {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn combat_restricted(&self, id: CardId, attack: bool) -> bool {
        if !attack {
            let rules = self.state.combat_rules.as_ref();
            let keywords = self.keywords(id);
            if keywords.intersects(Keywords::CANT_BLOCK.union(Keywords::DECAYED))
                || self.counter_count(id, CounterKind::PlusOne) != 0
                    && self.active_rule_fragment(id, |fragment| {
                        matches!(fragment, crate::cards::StaticAbilityFragment::Unleash)
                    })
                || rules
                    .and_then(|rules| rules.blocker_keywords_prohibited_this_turn)
                    .is_some_and(|prohibited| keywords.intersects(prohibited))
                || (rules.is_some_and(|rules| {
                    rules.nonflying_cannot_block_this_turn
                        || rules.nonflying_block_prohibited_by_controller
                            [self.state.objects[id as usize].controller.index()]
                }) && !keywords.contains(Keywords::FLYING))
            {
                return true;
            }
        }
        self.state.roles.as_ref().is_some_and(|_| {
            let rules = ability_evaluation::static_combat_requirements(self);
            let key = linear::identity(Some(self.object_ref(id)));
            rules.combat_locks.contains(key) || attack && rules.attack_locks.contains(key)
        }) || self.combat_restriction_from(id, id, attack)
            || (!self.state.attachment_sources.is_empty() && {
                let index = ability_evaluation::contributor_providers(self);
                let candidates = index.as_ref().map_or_else(
                    || legality_work::rows(&self.state.attachment_sources),
                    |index| index.attachments_for(self.object_ref(id)),
                );
                candidates
                    .iter()
                    .any(|&source| self.combat_restriction_from(source, id, attack))
            })
    }
}
