//! Continuous restrictions are checked when declaring attackers and blockers.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CombatDeclaration {
    Attack(Vec<ObjectRef>),
    Block(Vec<(ObjectRef, ObjectRef)>),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CombatPayment {
    pub player: Player,
    pub generic: u32,
    pub declaration: CombatDeclaration,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AttackPaymentView {
    pub player: Player,
    pub generic: u32,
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

fn attack_tax(fragment: &crate::cards::StaticAbilityFragment) -> Option<(u32, StatValue, bool)> {
    use crate::cards::StaticAbilityFragment::*;
    match *fragment {
        AttackControllerTax { amount, condition } => Some((amount, condition, false)),
        AttackControllerOrPlaneswalkerTax { amount, condition } => Some((amount, condition, true)),
        _ => None,
    }
}
/// Total requirement weight of a capacity-one defender assignment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn maximum_attack_matching(edges: &mut [(usize, Vec<usize>)], slots: usize) -> usize {
    attack_matching_score_and_count(edges, slots).0
}

fn attack_matching_score_and_count(
    edges: &mut [(usize, Vec<usize>)],
    slots: usize,
) -> (usize, usize) {
    fn augment(
        i: usize,
        edges: &[(usize, Vec<usize>)],
        seen: &mut [bool],
        owners: &mut [Option<usize>],
    ) -> bool {
        for &slot in &edges[i].1 {
            if seen[slot] {
                continue;
            }
            seen[slot] = true;
            if owners[slot].is_none() || augment(owners[slot].unwrap(), edges, seen, owners) {
                owners[slot] = Some(i);
                return true;
            }
        }
        false
    }
    if edges.is_empty() {
        return (0, 0);
    }
    // Matchable attackers form a transversal matroid. Each augmentation
    // retains the previously matched attackers, so greedy weight order is exact.
    edges.sort_unstable_by_key(|(weight, _)| std::cmp::Reverse(*weight));
    let mut owners = vec![None; slots];
    let mut seen = vec![false; slots];
    let mut total = 0;
    let mut count = 0;
    for (i, (weight, _)) in edges.iter().enumerate() {
        seen.fill(false);
        if augment(i, edges, &mut seen, &mut owners) {
            total += weight;
            count += 1;
        }
    }
    (total, count)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// The generic costs of attacking this player and of attacking their planeswalkers.
    fn attack_controller_taxes(&self, defender: Player) -> (u32, u32) {
        let mut player_cost = 0u32;
        let mut walker_cost = 0u32;
        for &source in &self.state.static_sources {
            let object = &self.state.objects[source as usize];
            if object.zone != Zone::Battlefield || object.controller != defender {
                continue;
            }
            for fragment in object
                .card
                .static_ability_groups()
                .iter()
                .flat_map(|group| group.fragments)
            {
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

    pub(super) fn selected_attack_tax(&self) -> u32 {
        let (player_cost, walker_cost) = self.attack_controller_taxes(self.state.active.other());
        self.state
            .selected_attackers
            .iter()
            .map(|attack| match attack.defender {
                Some(CombatDefender::Player(_)) => player_cost,
                Some(CombatDefender::Planeswalker(_)) => walker_cost,
                _ => 0,
            })
            .fold(0u32, |a, b| {
                a.checked_add(b).capacity("attack tax exhausted")
            })
    }

    pub(super) fn block_tax_per_creature(&self) -> u32 {
        use crate::cards::StaticAbilityFragment::BlockTaxWhileAttacking;
        self.state
            .attackers
            .iter()
            .filter(|attack| self.on_battlefield(attack.card))
            .flat_map(|attack| {
                self.state.objects[attack.card as usize]
                    .card
                    .static_ability_groups()
                    .iter()
                    .flat_map(|group| group.fragments)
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

    pub(super) fn block_declaration_tax(&self, per_blocker: u32, blocker_count: usize) -> u32 {
        u32::try_from(blocker_count)
            .capacity("blocker count exhausted")
            .checked_mul(per_blocker)
            .capacity("block tax exhausted")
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
            declaration,
        };
        self.state.pending = payment.pending();
        self.state.combat_payment = Some(Box::new(payment));
    }

    pub(super) fn pay_combat_tax(&mut self, actor: Player, payment: Mana) {
        self.spend_mana_for(actor, payment, mana_lots::Purpose::Other);
        let context = self.state.combat_payment.take().unwrap();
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
        self.tap_objects_as(self.state.active, &ids);
    }
    /// A printed provider may become active as a result of tapping attackers.
    pub(super) fn has_attack_tax_provider(&self) -> bool {
        self.state.static_sources.iter().any(|&id| {
            self.on_battlefield(id)
                && self.state.objects[id as usize]
                    .card
                    .static_ability_groups()
                    .iter()
                    .flat_map(|group| group.fragments.iter())
                    .any(|fragment| attack_tax(fragment).is_some())
        })
    }
    fn after_attacker_taps<T>(&self, attackers: &[Attacker], f: impl FnOnce(&Game) -> T) -> T {
        let mut preview = self.clone();
        if attackers != preview.state.selected_attackers.as_slice() {
            preview.state.selected_attackers = attackers.to_vec();
        }
        preview.tap_selected_attackers();
        preview.refresh_enduring_stories();
        f(&preview)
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
        (!object.summoning_sick || keywords.contains(Keywords::HASTE))
            && (!keywords.contains(Keywords::DEFENDER)
                || self.state.combat_rules.as_ref().is_some_and(|rules| rules.attack_without_defender.contains(&self.object_ref(id)))
                || self.state.static_sources.iter().copied().any(|source| {
                    self.state.objects[source as usize].controller == actor
                        && self.active_rule_fragment(source,|fragment| match fragment {
                            crate::cards::StaticAbilityFragment::ControlledAttackWithoutDefender => true,
                            crate::cards::StaticAbilityFragment::ControlledModifiedAttackWithoutDefender =>
                                ability_world::CharacteristicWorld::has_modification(self,id),
                            _=>false,
                        })
                })
                || self.source_ignores_defender(actor, id))
            && !self.combat_restricted(id, true)
    }

    fn source_ignores_defender(&self, player: Player, id: CardId) -> bool {
        use crate::cards::StaticAbilityFragment;
        let card = self.state.objects[id as usize].card;
        card.static_ability_groups().iter().any(|group| {
            group.fragments.iter().any(|fragment| {
                let applies = match *fragment {
                    StaticAbilityFragment::AttackWithoutDefenderIfScried => {
                        self.state.players[player.index()].scried_or_surveilled_this_turn
                    }
                    StaticAbilityFragment::AttackWithoutDefenderIf(value) => {
                        self.stat_value(value, self.object_ref(id), player) != 0
                    }
                    StaticAbilityFragment::AttackWithoutDefenderWhen(guard) => self.step_guard(
                        guard,
                        player,
                        self.object_ref(id),
                        self.state.objects[id as usize].tapped,
                    ),
                    _ => false,
                };
                applies
                    && self
                        .continuous_fragment_available(id, |active| std::ptr::eq(active, fragment))
            })
        })
    }

    pub(super) fn attacks_each_combat(&self, id: CardId) -> bool {
        self.attack_requirement_count::<1>(id) != 0 || self.player_attack_requirement_count(id) != 0
    }

    pub(super) fn has_player_attack_requirements(&self, actor: Player) -> bool {
        self.attached_controller_attack_requirements(actor) != 0
            || self.state.roles.as_ref().is_some_and(|roles| {
                roles.source_linked_effects.iter().any(|row| {
                    row.kind == SourceLinkedEffectKind::AttackPlayerUntilNextTurn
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
                        .static_ability_groups()
                        .iter()
                        .any(|group| group.fragments.iter().any(requires_attack))
                    && self.continuous_fragment_available(source, requires_attack)
            })
            .count()
    }

    fn player_attack_preference(&self, actor: Player) -> usize {
        self.global_attack_requirements()[actor.index()]
            + self.attached_controller_attack_requirements(actor)
    }

    fn player_attack_requirement_count(&self, id: CardId) -> usize {
        let recipient = self.object_ref(id);
        self.state.roles.as_ref().map_or(0, |roles| {
            roles
                .source_linked_effects
                .iter()
                .filter(|row| {
                    row.kind == SourceLinkedEffectKind::AttackPlayerUntilNextTurn
                        && row.recipient == recipient
                        && source_linked_effects::active(self, row)
                })
                .count()
        })
    }

    fn attack_requirement_count<const LIMIT: usize>(&self, id: CardId) -> usize {
        if !self.on_battlefield(id) {
            return 0;
        }
        let recipient = self.object_ref(id);
        let this_combat = self.state.combat_rules.as_ref().map_or(0, |rules| {
            let [p0, p1] = rules.require_all_attack_until_next_turn;
            let opposing = self.state.objects[id as usize].controller.other();
            p0.saturating_add(p1)
                .saturating_add(rules.require_opposing_attack_until_next_turn[opposing.index()])
                .saturating_add(
                    rules
                        .must_attack_this_combat
                        .iter()
                        .filter(|&&object| object == recipient)
                        .take(LIMIT)
                        .count(),
                )
                .saturating_add(
                    rules
                        .creature_requirements
                        .iter()
                        .filter(|row| row.require_attack && row.blocker == recipient)
                        .take(LIMIT)
                        .count(),
                )
                .min(LIMIT)
        });
        if this_combat == LIMIT {
            return this_combat;
        }
        let query = std::cell::OnceCell::new();
        let granted = self
            .state
            .self_granted_abilities
            .iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| {
                row.recipient == recipient
                    && row.kind == SelfGrantedAbilityKind::AttacksEachCombat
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
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::AttacksEachCombat
                    )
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
        use crate::cards::StaticAbilityFragment;
        let controller = self.state.objects[id as usize].controller;
        let mut count = found;
        for &provider in &self.state.static_sources {
            let object = &self.state.objects[provider as usize];
            let controls_recipient = object.controller == controller;
            let attached_to_recipient = object.attached_to == Some(recipient);
            if !self.on_battlefield(provider) || !(controls_recipient || attached_to_recipient) {
                continue;
            }
            let source = self.object_ref(provider);
            for (index, group) in object.card.static_ability_groups().iter().enumerate() {
                let applies = group.fragments.iter().any(|fragment| match fragment {
                    StaticAbilityFragment::ControlledCreaturesAttackEachCombat => {
                        controls_recipient
                    }
                    StaticAbilityFragment::ControlledSubtypeAttacksEachCombat(subtype) => {
                        controls_recipient && self.has_subtype(id, subtype)
                    }
                    StaticAbilityFragment::AttachedCreatureAttacksEachCombat => {
                        attached_to_recipient
                    }
                    _ => false,
                });
                if applies
                    && query
                        .get_or_init(|| self.characteristic_query())
                        .continuous_group_available(source, index, group)
                {
                    count += 1;
                    if count == LIMIT {
                        return count;
                    }
                }
            }
        }
        count
    }

    /// A partial declaration may need to be revised after consuming a limited slot.
    pub(super) fn has_planeswalker_attack_limit_provider(&self) -> bool {
        self.state.static_sources.iter().any(|&id| {
            self.on_battlefield(id) && self.state.objects[id as usize].card
                .static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment|
                    matches!(fragment, crate::cards::StaticAbilityFragment::ControlledPlaneswalkerAttackLimit
                        | crate::cards::StaticAbilityFragment::SourcePlaneswalkerAttackLimit)))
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
        let self_limit = |fragment: &crate::cards::StaticAbilityFragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::SourcePlaneswalkerAttackLimit
            )
        };
        if object
            .card
            .static_ability_groups()
            .iter()
            .any(|group| group.fragments.iter().any(self_limit))
            && self.continuous_fragment_available(walker.card, self_limit)
        {
            return true;
        }
        let view = self.object_view(walker.card);
        self.state.static_sources.iter().copied().any(|provider| {
            let giver = &self.state.objects[provider as usize];
            giver.zone == Zone::Battlefield
                && giver.controller == object.controller
                && giver.card.static_ability_groups().iter().any(|g| {
                    g.fragments.iter().any(|f| {
                        matches!(
                            f,
                            crate::cards::StaticAbilityFragment::ControlledPlaneswalkerAttackLimit
                        )
                    })
                })
                && view.static_grant_available(
                    self.object_ref(provider),
                    giver.card,
                    ability_evaluation::GrantedStaticRule::PlaneswalkerAttackLimit,
                )
        })
    }
    pub(super) fn attack_slot_free(&self, defender: ObjectRef, except: Option<CardId>) -> bool {
        !self.planeswalker_attack_limited(defender)
            || !self.state.selected_attackers.iter().any(|attack| {
                Some(attack.card) != except
                    && attack.defender == Some(CombatDefender::Planeswalker(defender))
            })
    }
    fn attack_requirement_sources(&self) -> impl Iterator<Item = CardId> + '_ {
        let grants = self
            .state
            .self_granted_abilities
            .as_deref()
            .map_or(&[][..], |rows| rows.as_slice());
        use crate::cards::StaticAbilityFragment;
        // Recipient-bearing effects may compel objects outside static_sources.
        let has_external_requirement = self.state.static_sources.iter().copied().any(|source| {
            let object = &self.state.objects[source as usize];
            self.active_rule_fragment(source, |fragment| match fragment {
                StaticAbilityFragment::ControlledCreaturesAttackEachCombat
                | StaticAbilityFragment::ControlledSubtypeAttacksEachCombat(_) => {
                    object.controller == self.state.active
                }
                StaticAbilityFragment::AttachedCreatureAttacksEachCombat => {
                    object.attached_to.is_some_and(|recipient| {
                        self.on_battlefield(recipient.card)
                            && self.object_ref(recipient.card) == recipient
                            && self.state.objects[recipient.card as usize].controller
                                == self.state.active
                    })
                }
                _ => false,
            })
        });
        let global_candidates = has_external_requirement
            .then_some(&self.state.objects)
            .into_iter()
            .flat_map(|objects| objects.iter().enumerate())
            .filter(|(_, object)| {
                object.zone == Zone::Battlefield && object.controller == self.state.active
            })
            .map(|(id, _)| id as CardId);
        self.state
            .static_sources
            .iter()
            .copied()
            .chain(
                grants
                    .iter()
                    .enumerate()
                    .filter(move |(index, row)| {
                        row.kind == SelfGrantedAbilityKind::AttacksEachCombat
                            && !self.state.static_sources.contains(&row.recipient.card)
                            && !grants[..*index].iter().any(|prior| {
                                prior.kind == SelfGrantedAbilityKind::AttacksEachCombat
                                    && prior.recipient.card == row.recipient.card
                            })
                    })
                    .map(|(_, row)| row.recipient.card),
            )
            .chain(
                self.state
                    .combat_rules
                    .as_ref()
                    .into_iter()
                    .flat_map(|rules| &rules.must_attack_this_combat)
                    .filter(move |row| {
                        self.on_battlefield(row.card)
                            && self.object_ref(row.card) == **row
                            && !self.state.static_sources.contains(&row.card)
                            && !grants.iter().any(|grant| {
                                grant.kind == SelfGrantedAbilityKind::AttacksEachCombat
                                    && grant.recipient.card == row.card
                            })
                    })
                    .map(|row| row.card),
            )
            .chain(self.state.combat_rules.iter().flat_map(move |rules| {
                rules
                    .creature_requirements
                    .iter()
                    .enumerate()
                    .filter(move |(index, row)| {
                        let id = row.blocker.card;
                        row.require_attack
                            && self.on_battlefield(id)
                            && self.object_ref(id) == row.blocker
                            && !self.state.static_sources.contains(&id)
                            && !grants.iter().any(|grant| {
                                grant.kind == SelfGrantedAbilityKind::AttacksEachCombat
                                    && grant.recipient.card == id
                            })
                            && !rules.must_attack_this_combat.contains(&row.blocker)
                            && !rules.creature_requirements[..*index]
                                .iter()
                                .any(|previous| {
                                    previous.require_attack && previous.blocker == row.blocker
                                })
                    })
                    .map(|(_, row)| row.blocker.card)
            }))
            .filter(move |_| !has_external_requirement)
            .chain(global_candidates)
    }
    pub(super) fn combat_requires_company(&self, id: CardId) -> bool {
        self.active_rule_fragment(id, |fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::CantAttackOrBlockAlone
                    | crate::cards::StaticAbilityFragment::CantBlockAlone
            )
        })
    }
    fn attack_requires_company(&self, id: CardId) -> bool {
        self.active_rule_fragment(id, |fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::CantAttackOrBlockAlone
                    | crate::cards::StaticAbilityFragment::CantAttackAlone
            )
        })
    }
    pub(super) fn has_combat_company_rule(&self, player: Player) -> bool {
        self.state.static_sources.iter().copied().any(|id| {
            self.state.objects[id as usize].controller == player && self.attack_requires_company(id)
        })
    }
    fn attack_declaration_has_company(&self, attacks: &[Attacker]) -> bool {
        !matches!(attacks, [sole] if self.attack_requires_company(sole.card))
    }
    fn attack_requirement_score(&self, actor: Player, attacks: &[Attacker]) -> usize {
        let player_preference = self.player_attack_preference(actor);
        attacks
            .iter()
            .map(|attack| {
                self.attack_requirement_count::<{ usize::MAX }>(attack.card)
                    + if attack.defender == Some(CombatDefender::Player(actor.other())) {
                        player_preference + self.player_attack_requirement_count(attack.card)
                    } else {
                        0
                    }
            })
            .sum()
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
    ) -> Option<usize> {
        let fixed = if extending { chosen } else { &[] };
        let player_preference = self.player_attack_preference(actor);
        let require_all = self.has_global_attack_requirement(actor)
            || company
            || self.has_player_attack_requirements(actor);
        let all_controlled = require_all
            .then_some(&self.state.objects)
            .into_iter()
            .flat_map(|objects| objects.iter().enumerate())
            .filter(|(_, object)| object.zone == Zone::Battlefield && object.controller == actor)
            .map(|(id, _)| id as CardId);
        let mut eligible = (!require_all)
            .then(|| self.attack_requirement_sources())
            .into_iter()
            .flatten()
            .chain(all_controlled)
            .filter_map(|id| {
                let count = self.attack_requirement_count::<{ usize::MAX }>(id);
                let player_count = self.player_attack_requirement_count(id);
                ((count > 0 || player_count > 0 || player_preference > 0 || company)
                    && !fixed.iter().any(|attack| attack.card == id)
                    && self.can_declare_attacker(actor, id))
                .then_some((id, count, player_count))
            })
            .peekable();
        let fixed_score = self.attack_requirement_score(actor, fixed);
        if eligible.peek().is_none() {
            return self
                .attack_declaration_has_company(fixed)
                .then_some(fixed_score);
        }
        let walkers: Vec<_> = self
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
        let (player_cost, walker_cost) = self.attack_controller_taxes(actor.other());
        let mut free = fixed_score;
        let mut free_count = fixed.len();
        let mut best_single = 0;
        let mut edges = Vec::new();
        for (id, requirements, player_requirements) in eligible {
            let allowed_alone = company && fixed.is_empty() && !self.attack_requires_company(id);
            // A voluntarily selected taxable attack is already paid for purposes
            // of maximizing the remaining requirements; no unchosen attacker is
            // compelled to pay the tax.
            let player = CombatDefender::Player(actor.other());
            let selected_defender = chosen
                .iter()
                .find(|attack| attack.card == id)
                .and_then(|attack| attack.defender);
            let player_free = (player_cost == 0 || selected_defender == Some(player))
                && self.can_attack_defender(id, player);
            if player_free {
                // In a two-player game, only creatures of the effect's
                // controller can attack another player besides that controller.
                let score = requirements + player_requirements + player_preference;
                free += score;
                free_count += 1;
                if allowed_alone {
                    best_single = best_single.max(score);
                }
                continue;
            }
            let battle_free = self.state.objects.iter().enumerate().any(|(n, _)| {
                let r = self.object_ref(n as CardId);
                self.battle_can_be_attacked_by(r, actor)
                    && self.can_attack_defender(id, CombatDefender::Battle(r))
            });
            let walker_free = walkers.iter().any(|&(r, limited)| {
                let defender = CombatDefender::Planeswalker(r);
                !limited
                    && (walker_cost == 0 || selected_defender == Some(defender))
                    && self.can_attack_defender(id, defender)
            });
            if battle_free || walker_free {
                free += requirements;
                free_count += 1;
                if allowed_alone {
                    best_single = best_single.max(requirements);
                }
                continue;
            }
            let slots: Vec<_> = walkers
                .iter()
                .enumerate()
                .filter_map(|(n, &(r, limited))| {
                    let defender = CombatDefender::Planeswalker(r);
                    (limited
                        && !fixed.iter().any(|attack| attack.defender == Some(defender))
                        && (walker_cost == 0 || selected_defender == Some(defender))
                        && self.can_attack_defender(id, defender))
                    .then_some(n)
                })
                .collect();
            if !slots.is_empty() {
                if allowed_alone {
                    best_single = best_single.max(requirements);
                }
                edges.push((requirements, slots));
            }
        }
        if !company {
            return Some(free + maximum_attack_matching(&mut edges, walkers.len()));
        }
        // Extend the maximum-weight assignment with zero-weight attackers too.
        // Matchable attacker sets form a matroid, so a weight-optimal matching
        // can also reach maximum cardinality without giving up any requirement.
        let (score, count) = attack_matching_score_and_count(&mut edges, walkers.len());
        if free_count + count >= 2 {
            Some(free + score)
        } else if fixed.is_empty() {
            Some(best_single)
        } else {
            self.attack_declaration_has_company(fixed)
                .then_some(fixed_score)
        }
    }

    /// A pending choice needs a legal completion that keeps every chosen route.
    pub(super) fn attack_choice_extendable(
        &self,
        actor: Player,
        card: CardId,
        defender: CombatDefender,
    ) -> bool {
        let mut chosen = self.state.selected_attackers.clone();
        chosen.push(Attacker {
            card,
            defender: Some(defender),
            blocked: false,
        });
        if !self.has_attack_tax_provider() {
            // An ordinary proposal with no requirements only needs company for
            // its first restricted attacker. Most choices need no matching.
            if self.attack_declaration_has_company(&chosen)
                && !self.has_global_attack_requirement(actor)
                && !self.has_player_attack_requirements(actor)
                && self.attack_requirement_sources().all(|id| {
                    self.state.objects[id as usize].controller != actor
                        || !self.attacks_each_combat(id)
                })
            {
                return true;
            }
            return self.maximum_attack_requirements(actor, &chosen, true, true)
                == self.maximum_attack_requirements(actor, &chosen, false, true);
        }
        let candidates: Vec<_> = (0..self.state.objects.len())
            .map(|id| id as CardId)
            .filter(|&id| {
                !chosen.iter().any(|attack| attack.card == id)
                    && self.can_declare_attacker(actor, id)
            })
            .collect();
        let mut defenders = vec![(CombatDefender::Player(actor.other()), false)];
        for (id, object) in self.state.objects.iter().enumerate() {
            let id = id as CardId;
            let reference = self.object_ref(id);
            if self.battle_can_be_attacked_by(reference, actor) {
                defenders.push((CombatDefender::Battle(reference), false));
            }
            if object.zone == Zone::Battlefield
                && object.controller == actor.other()
                && self.current_kinds(id) & 64 != 0
            {
                defenders.push((
                    CombatDefender::Planeswalker(reference),
                    self.planeswalker_attack_limited(reference),
                ));
            }
        }
        self.fundable_attack_completion(actor, &mut chosen, &candidates, &defenders)
    }

    fn fundable_attack_completion(
        &self,
        actor: Player,
        chosen: &mut Vec<Attacker>,
        candidates: &[CardId],
        defenders: &[(CombatDefender, bool)],
    ) -> bool {
        let has_company = self.attack_declaration_has_company(chosen);
        if has_company
            && self.attack_requirement_score(actor, chosen)
                >= self
                    .maximum_attack_requirements(actor, chosen, false, true)
                    .expect("the empty declaration is always structurally possible")
        {
            return self.attackers_fundable(actor, chosen);
        }
        let player_preference = self.player_attack_preference(actor);
        for (index, &card) in candidates.iter().enumerate() {
            if has_company && player_preference == 0 && !self.attacks_each_combat(card) {
                continue;
            }
            for &(defender, limited) in defenders {
                if (limited
                    && chosen
                        .iter()
                        .any(|attack| attack.defender == Some(defender)))
                    || !self.can_attack_defender(card, defender)
                {
                    continue;
                }
                chosen.push(Attacker {
                    card,
                    defender: Some(defender),
                    blocked: false,
                });
                let possible = self.fundable_attack_completion(
                    actor,
                    chosen,
                    &candidates[index + 1..],
                    defenders,
                );
                chosen.pop();
                if possible {
                    return true;
                }
            }
        }
        false
    }

    /// Satisfy as many attack requirements as possible under defender and tax rules.
    pub(super) fn attack_declaration_complete(&self, actor: Player) -> bool {
        let chosen = &self.state.selected_attackers;
        if !self.attack_declaration_has_company(chosen) {
            return false;
        }
        for (index, attacker) in chosen.iter().enumerate() {
            if !self.can_declare_attacker(actor, attacker.card)
                || chosen[..index]
                    .iter()
                    .any(|other| other.card == attacker.card)
                || attacker
                    .defender
                    .is_none_or(|defender| !self.can_attack_defender(attacker.card, defender))
                || !match attacker.defender {
                    Some(CombatDefender::Player(player)) => player == actor.other(),
                    Some(CombatDefender::Planeswalker(reference)) => {
                        self.attack_slot_free(reference, Some(attacker.card))
                            && self.state.objects.get(reference.card as usize).is_some_and(
                                |object| {
                                    object.zone == Zone::Battlefield
                                        && object.generation == reference.generation
                                        && object.controller == actor.other()
                                        && self.current_kinds(reference.card) & 64 != 0
                                },
                            )
                    }
                    Some(CombatDefender::Battle(reference)) => {
                        self.battle_can_be_attacked_by(reference, actor)
                    }
                    None => false,
                }
            {
                return false;
            }
        }
        let company = self.has_combat_company_rule(actor);
        if !company
            && !self.has_global_attack_requirement(actor)
            && !self.has_player_attack_requirements(actor)
            && !self.has_planeswalker_attack_limit_provider()
        {
            let taxes = std::cell::OnceCell::new();
            return self.attack_requirement_sources().all(|id| {
                !self.attacks_each_combat(id)
                    || !self.can_declare_attacker(actor, id)
                    || chosen.iter().any(|attacker| attacker.card == id)
                    || {
                        let &(player_cost, walker_cost) =
                            taxes.get_or_init(|| self.attack_controller_taxes(actor.other()));
                        !self.can_attack_free_defender(
                            actor,
                            id,
                            player_cost == 0,
                            walker_cost == 0,
                        )
                    }
            });
        }
        self.attack_requirement_score(actor, chosen)
            >= self
                .maximum_attack_requirements(actor, chosen, false, company)
                .expect("the empty declaration is always structurally possible")
    }

    fn combat_restriction_from(&self, source: CardId, subject: CardId, attack: bool) -> bool {
        let object = &self.state.objects[source as usize];
        // The compact card field is a presence check on the declaration path.
        // Separate abilities on one source may have independent guards.
        if object.zone != Zone::Battlefield || object.card.combat_restriction().is_none() {
            return false;
        }
        let query = self.characteristic_query();
        let reference = self.object_ref(source);
        for (index, group) in object.card.static_ability_groups().iter().enumerate() {
            if !query.continuous_group_available(reference, index, group) {
                continue;
            }
            for fragment in group.fragments {
                let crate::cards::StaticAbilityFragment::CombatRestriction(_, rule) = fragment
                else {
                    continue;
                };
                let applies = match rule.subject {
                    Subject::Source => source == subject,
                    Subject::Attached => object.attached_to == Some(self.object_ref(subject)),
                    _ => false,
                };
                if applies
                    && (if attack { rule.attack } else { rule.block })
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
        self.state.roles.as_ref().is_some_and(|roles| {
            roles.source_linked_effects.iter().any(|row| {
                (matches!(
                    row.kind,
                    SourceLinkedEffectKind::ControlAndCombatLockWhileControlled
                        | SourceLinkedEffectKind::ControlWithoutAbilitiesOrCombat
                        | SourceLinkedEffectKind::CombatLockWhileSourceControlled
                        | SourceLinkedEffectKind::CombatLockUntilNextTurn
                ) || (attack && row.kind == SourceLinkedEffectKind::AttackLockUntilNextTurn)
                    || (!attack && row.kind == SourceLinkedEffectKind::BlockLockUntilCleanup))
                    && row.recipient == self.object_ref(id)
                    && source_linked_effects::active(self, row)
            })
        }) || self.combat_restriction_from(id, id, attack)
            || self
                .state
                .attachment_sources
                .iter()
                .any(|&source| self.combat_restriction_from(source, id, attack))
    }
}
