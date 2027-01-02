//! Combat declarations, exact event objects and assignment restrictions.
use crate::{flows, forks::branch, passes, support::*, target_card};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const OPTIONAL: TargetSpec = TargetSpec {
    rule: TargetRule::CREATURE,
    min: 0,
    max: 1,
};
const ORDERS: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        targets: TargetPlan::Groups(&[OPTIONAL, OPTIONAL]),
        program: &[
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::AttackOrBlock,
                duration: CombatRequirementDuration::ThisCombat,
            },
            Instruction::SelectGroup(1),
            Instruction::ProhibitAttacksThisCombat(Subject::Targets),
            Instruction::ProhibitBlocksThisCombat(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};

const REQUIRED: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    }],
    ..CardRules::EMPTY
};

const SOLO: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CanAttackOnlyAlone],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksPlayerAndIsUnblocked,
        &[
            Instruction::SetPlayersLife {
                players: PlayerSet::EventPlayer,
                value: ResolvedStatValue::Fixed(1),
            },
            Instruction::AssignNoCombatDamageThisCombat(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};

fn attack(card: CardId) -> Action {
    Action::Attack { card }
}

fn attackers(g: &mut Game) {
    flows::advance(g, |g| g.state.pending == Pending::Attackers);
}

fn blockers(g: &mut Game, cards: &[CardId]) {
    attackers(g);
    for &card in cards {
        act(g, attack(card));
    }
    act(g, Action::FinishAttackers);
    flows::advance(g, |g| g.state.pending == Pending::Blockers);
}

fn orders(g: &mut Game, first: Option<CardId>, second: Option<CardId>) {
    flows::advance(g, |g| matches!(g.state.pending, Pending::Targets { .. }));
    for object in [first, second] {
        branch(g, object.map_or(Action::FinishTargets, target_card));
    }
}

#[test]
fn independent_orders_apply_to_the_surviving_target_and_expire_this_combat() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ORDERS)]);
    let mut g = scenario(P);
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);

    let mut neither = g.clone();
    orders(&mut neither, None, None);
    attackers(&mut neither);
    assert!(neither.legal_actions().contains(&attack(second)));
    branch(&mut neither, Action::FinishAttackers);

    let mut same = g.clone();
    orders(&mut same, Some(first), Some(first));
    attackers(&mut same);
    reject(&mut same, attack(first));
    branch(&mut same, Action::FinishAttackers);

    let mut later = g.clone();
    orders(&mut later, None, Some(second));
    attackers(&mut later);
    reject(&mut later, attack(second));
    branch(&mut later, Action::FinishAttackers);
    flows::advance(&mut later, |g| g.state.step == Step::Main2);
    assert!(later.observe(P).cannot_attack_this_combat.is_empty());
    assert!(later.observe(Q).cannot_block_this_combat.is_empty());

    orders(&mut g, Some(first), Some(second));
    let mut stale_first = g.clone();
    stale_first.move_object(first, Zone::Hand);
    attackers(&mut stale_first);
    reject(&mut stale_first, attack(second));
    branch(&mut stale_first, Action::FinishAttackers);

    let mut stale_second = g.clone();
    stale_second.move_object(second, Zone::Hand);
    attackers(&mut stale_second);
    reject(&mut stale_second, Action::FinishAttackers);
    branch(&mut stale_second, attack(first));

    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    reject(&mut g, attack(second));
    branch(&mut g, attack(first));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn both_orders_follow_control_and_only_require_legal_blocks() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ORDERS)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    orders(&mut g, Some(first), Some(second));
    settle(&mut g);
    for id in [first, second] {
        g.change_controller(g.object_ref(id), Q);
    }
    blockers(&mut g, &[attacker]);
    let mut tapped = g.clone();
    tapped.state.objects[first as usize].tapped = true;
    branch(&mut tapped, Action::FinishBlockers);
    reject(
        &mut g,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    branch(
        &mut g,
        Action::Block {
            blocker: first,
            attacker,
        },
    );
    branch(&mut g, Action::FinishBlockers);
}

#[test]
fn exclusive_attack_competes_with_requirements_instead_of_joining_them() {
    let observer = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOLO),
        (Card::GoblinPiker, &REQUIRED),
        (observer, &ORDERS),
    ]);
    let mut g = scenario(P);
    let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mut optional = g.clone();
    attackers(&mut optional);
    let mut group = optional.clone();
    branch(&mut group, attack(friend));
    reject(&mut group, attack(solo));
    branch(&mut optional, attack(solo));
    reject(&mut optional, attack(friend));
    branch(&mut optional, Action::FinishAttackers);

    let forced = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    let mut required = g.clone();
    attackers(&mut required);
    reject(&mut required, attack(solo));
    assert!(!required.legal_actions().contains(&attack(solo)));
    branch(&mut required, attack(forced));
    branch(&mut required, Action::FinishAttackers);

    spawn(&mut g, Q, observer, Zone::Battlefield);
    orders(&mut g, Some(solo), None);
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    let mut tied = g.clone();
    branch(&mut tied, attack(solo));
    branch(&mut tied, Action::FinishAttackers);
    branch(&mut g, attack(forced));
    branch(&mut g, attack(friend));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn exclusive_attacker_cannot_supply_company_and_ability_removal_restores_the_pair() {
    const COMPANY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CantAttackAlone],
        }],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO), (Card::GoblinPiker, &COMPANY)]);
    for lands in [0, 90] {
        let mut g = scenario(P);
        for _ in 0..lands {
            put(&mut g, P, "Forest", Zone::Battlefield);
        }
        let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
        attackers(&mut g);
        reject(&mut g, attack(other));
        let mut alone = g.clone();
        branch(&mut alone, attack(solo));
        reject(&mut alone, attack(other));
        let object = g.object_ref(solo);
        g.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
        branch(&mut g, attack(other));
        reject(&mut g, Action::FinishAttackers);
        branch(&mut g, attack(solo));
        branch(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn unblocked_player_trigger_changes_life_and_suppresses_both_assignment_steps_only_on_resolution() {
    const DOUBLE: CardRules = CardRules {
        keywords: Keywords::DOUBLE_STRIKE,
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CanAttackOnlyAlone,
                StaticAbilityFragment::CombatDamageCantBePrevented,
            ],
        }],
        ..SOLO
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let counter = put(&mut g, Q, "Tale's End", Zone::Hand);
    let island = put(&mut g, Q, "Island", Zone::Battlefield);
    let second = put(&mut g, Q, "Island", Zone::Battlefield);
    blockers(&mut g, &[card]);
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.stack.len(), 1);

    let mut countered = g.clone();
    let trigger = countered.state.stack[0].id;
    act(&mut countered, Action::Pass);
    for card in [island, second] {
        act(&mut countered, Action::TapMana { card });
    }
    cast(&mut countered, counter, Some(Target::Stack(trigger)));
    flows::advance(&mut countered, |g| g.state.step == Step::EndCombat);
    assert_eq!(countered.state.players[Q.index()].life, 18);

    let mut gone = g.clone();
    gone.move_object(card, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.state.players[Q.index()].life, 1);
    assert!(gone.observe(P).no_combat_damage_assignment.is_empty());

    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life_lost_this_turn, 19);
    for player in [P, Q] {
        assert_eq!(
            g.observe(player).no_combat_damage_assignment,
            [g.object_ref(card)]
        );
    }
    for step in [Step::FirstStrikeDamage, Step::CombatDamage] {
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.step, step);
        assert_eq!(g.state.players[Q.index()].life, 1);
        assert!(!g.player_combat_damaged_by(g.object_ref(card), Q));
    }
    flows::advance(&mut g, |g| g.state.step == Step::Main2);
    assert!(g.observe(Q).no_combat_damage_assignment.is_empty());
}

#[test]
fn blocked_attacks_and_attacks_on_nonplayer_defenders_still_assign_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let siege = spawn(
        &mut g,
        P,
        Card::from_name("@fixture/siege-front").unwrap(),
        Zone::Battlefield,
    );
    g.add_counter(siege, CounterKind::Defense, 6);
    g.set_battle_protector(g.object_ref(siege), Q);
    attackers(&mut g);
    for (id, kind, action) in [
        (
            walker,
            CounterKind::Loyalty,
            Action::AttackPlaneswalker {
                card,
                defender: g.object_ref(walker),
            },
        ),
        (
            siege,
            CounterKind::Defense,
            Action::AttackBattle {
                card,
                defender: g.object_ref(siege),
            },
        ),
    ] {
        let mut copy = g.clone();
        branch(&mut copy, action);
        act(&mut copy, Action::FinishAttackers);
        passes(&mut copy);
        act(&mut copy, Action::FinishBlockers);
        assert!(copy.state.stack.is_empty());
        passes(&mut copy);
        assert_eq!(copy.counter_count(id, kind), 5);
        assert_eq!(copy.state.players[Q.index()].life, 20);
    }
    blockers(&mut g, &[card]);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: card,
        },
    );
    branch(&mut g, Action::FinishBlockers);
    assert!(g.state.stack.is_empty());
    passes(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).damage, 0);
}

#[test]
fn entering_attacking_ignores_the_declaration_restriction_and_still_triggers_on_the_player() {
    const TOKEN: Card = Card::from_catalogue_id(5329);
    const PRODUCER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacks,
            &[Instruction::CreateTokensAttacking {
                token: TOKEN,
                amount: AmountValue::Fixed(1),
                tapped: true,
            }],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PRODUCER), (TOKEN, &SOLO)]);
    let mut g = scenario(Q);
    let card = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    blockers(&mut g, &[card]);
    let token = g.controlled_token_ids(Q).next().unwrap();
    assert_eq!(g.state.attackers.len(), 2);
    branch(&mut g, Action::FinishBlockers);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 1);
    assert_eq!(
        g.observe(P).no_combat_damage_assignment,
        [g.object_ref(token)]
    );
    passes(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[P.index()].life, 1);
    passes(&mut g);
    assert!(g.outcome().is_some());
}

const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacksOrBlocks,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};

const BLOCK_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AnyCreatureBlocks,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(1),
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledAdditionalBlocks(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn aura_tracks_the_original_attacker_through_reattachment_control_change_and_departure() {
    let aura = Card::from_name("Oakenform").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &CURSE)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enchantment = spawn(&mut g, Q, aura, Zone::Battlefield);
    let host = g.object_ref(attacker);
    g.state.objects[enchantment as usize].attached_to = Some(host);
    attackers(&mut g);
    act(&mut g, attack(attacker));
    branch(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, Q);
    assert_eq!(g.state.stack[0].event_object.as_ref().unwrap().object, host);

    let mut original = g.clone();
    original.move_object(enchantment, Zone::Graveyard);
    settle(&mut original);
    assert_eq!(original.state.players[P.index()].life, 18);
    assert_eq!(original.state.players[Q.index()].life, 20);

    g.state.objects[enchantment as usize].attached_to = Some(g.object_ref(other));
    g.change_controller(host, Q);
    let mut departed = g.clone();
    departed.move_object(attacker, Zone::Exile);
    departed.move_object(attacker, Zone::Battlefield);
    assert_ne!(departed.object_ref(attacker), host);
    for game in [&mut departed, &mut g] {
        settle(game);
        assert_eq!(game.state.players[P.index()].life, 20);
        assert_eq!(game.state.players[Q.index()].life, 18);
    }
}

#[test]
fn one_creature_blocking_several_attackers_triggers_each_observer_and_aura_once() {
    let aura = Card::from_name("Oakenform").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &CURSE), (Card::GrizzlyBears, &BLOCK_OBSERVER)]);
    let mut g = scenario(P);
    let attackers = [(); 2].map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield));
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let enchantment = spawn(&mut g, P, aura, Zone::Hand);
    cast(&mut g, enchantment, Some(Target::Card(blocker)));
    settle(&mut g);
    blockers(&mut g, &attackers);
    for attacker in attackers {
        branch(&mut g, Action::Block { blocker, attacker });
    }
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.stack.len(), 2);
    for packet in &g.state.stack {
        assert_eq!(
            packet.event_object.as_ref().unwrap().object,
            g.object_ref(blocker)
        );
    }
    let mut changed = g.clone();
    changed.change_controller(changed.object_ref(blocker), P);
    changed.move_object(blocker, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.state.players[P.index()].life, 17);
    assert_eq!(changed.state.players[Q.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 17);
    assert_eq!(g.state.players[P.index()].life, 20);
}

#[test]
fn opposing_block_observer_queues_distinct_declarations_and_ignores_entry_blocking() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCK_OBSERVER)]);
    let mut g = scenario(Q);
    let attacker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let defenders = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    blockers(&mut g, &[attacker]);
    let mut entered = g.clone();
    act(&mut entered, Action::FinishBlockers);
    let late = put(&mut entered, P, "Hill Giant", Zone::Battlefield);
    entered.enter_blocking(&[(entered.object_ref(late), entered.object_ref(attacker))]);
    entered.prepare_triggers();
    assert!(entered.state.stack.is_empty());
    assert!(entered.state.blocks.contains(&(late, attacker)));
    for blocker in defenders {
        act(&mut g, Action::Block { blocker, attacker });
    }
    branch(&mut g, Action::FinishBlockers);
    assert!(matches!(
        g.state.pending,
        Pending::OrderTriggers { player: Q }
    ));
    choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn restriction_and_singleton_queries_share_indexes_on_large_battlefields() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    for count in [40, 171] {
        let mut g = scenario(P);
        let bodies: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let others: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield))
            .collect();
        let excluded: Vec<_> = others.iter().map(|&id| g.object_ref(id)).collect();
        g.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .cannot_attack_this_combat
            .extend(excluded);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        Game::limit_next_legality_check(250 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for (&solo, &other) in bodies.iter().zip(&others) {
                    assert!(g.can_declare_attacker(P, solo));
                    assert!(!g.can_declare_attacker(P, other));
                    let pair = [solo, other].map(|card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                    assert!(g.attack_declaration_has_company(&pair[..1]));
                    assert!(!g.attack_declaration_has_company(&pair));
                }
            })
        })
        .expect("one restriction index for the entire visit");
        reject(&mut g, attack(*others.last().unwrap()));
        act(&mut g, attack(*bodies.last().unwrap()));
        reject(&mut g, attack(bodies[0]));
        act(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn required_pairs_beat_a_full_inventory_of_exclusive_attackers_in_either_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    for solos_first in [true, false] {
        let mut g = scenario(P);
        let mut solos = Vec::new();
        let mut cubs = Vec::new();
        for exclusive in [solos_first, !solos_first] {
            if exclusive {
                for _ in 0..64 {
                    solos.push(put(&mut g, P, "Grizzly Bears", Zone::Battlefield));
                }
            } else {
                for _ in 0..2 {
                    cubs.push(put(&mut g, P, "Bear Cub", Zone::Battlefield));
                }
            }
        }
        g.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_all_attack_until_next_turn[P.index()] = 1;
        attackers(&mut g);
        assert_eq!(
            g.legal_actions(),
            [Action::Concede, attack(cubs[0]), attack(cubs[1])]
        );
        reject(&mut g, attack(solos[0]));
        reject(&mut g, attack(solos[63]));
        branch(&mut g, attack(cubs[1]));
        reject(&mut g, Action::FinishAttackers);
        branch(&mut g, attack(cubs[0]));
        branch(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn ineligible_creatures_cannot_hide_the_required_attack_behind_them() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    for name in ["Secret Door", "Hill Giant", "Pillar of War"] {
        let mut g = scenario(P);
        for _ in 0..64 {
            let id = put(&mut g, P, name, Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = name == "Hill Giant";
        }
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        g.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_all_attack_until_next_turn[P.index()] = 1;
        attackers(&mut g);
        reject(&mut g, attack(solo));
        assert_eq!(
            g.legal_actions(),
            [Action::Concede, attack(first), attack(second)]
        );
        branch(&mut g, attack(first));
        reject(&mut g, Action::FinishAttackers);
        branch(&mut g, attack(second));
        branch(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn a_required_singleton_remains_available_after_a_full_group_of_volunteers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let cubs = (0..64)
        .map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield))
        .collect::<Vec<_>>();
    g.begin_step(Step::BeginCombat);
    let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.require_created_attacks_this_combat(&[g.object_ref(solo)]);
    attackers(&mut g);
    assert_eq!(g.legal_actions(), [Action::Concede, attack(solo)]);
    reject(&mut g, attack(cubs[0]));
    reject(&mut g, attack(cubs[63]));
    branch(&mut g, attack(solo));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn a_subtype_requirement_cannot_displace_late_required_teammates() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    put(&mut g, P, "Skeletal Swarming", Zone::Battlefield);
    for _ in 0..64 {
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.require_created_attacks_this_combat(&[g.object_ref(first), g.object_ref(second)]);
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    reject(&mut g, attack(solo));
    branch(&mut g, attack(first));
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, attack(second));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn an_unrelated_subtype_does_not_hide_the_best_lone_attacker() {
    check_stronger_lone_attacker("Skeletal Swarming");
}

#[test]
fn detained_creatures_share_the_combat_lock_index_for_a_raw_declaration() {
    const LOCK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DetainOpposingNonlands {
                maximum_mana_value: 4,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOLO),
        (Card::from_name("Opt").unwrap(), &LOCK),
    ]);
    let mut g = scenario(P);
    let mut cub = 0;
    for _ in 0..1024 {
        cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    let spell = put(&mut g, Q, "Opt", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    settle(&mut g);
    let late = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    assert!(g.combat_restricted(cub, true) && g.combat_restricted(cub, false));
    assert!(!g.combat_restricted(late, true));
    let action = Action::FinishAttackers;
    Game::limit_next_legality_check(512 * g.state.objects.len());
    assert_eq!(
        g.check_work(|| g.visit_requested_actions(Some(&action), |a| a == action)),
        Some(true)
    );
    g.move_object(cub, Zone::Hand);
    g.move_object(cub, Zone::Battlefield);
    assert!(!g.combat_restricted(cub, true) && !g.combat_restricted(cub, false));
}

#[test]
fn mutually_exclusive_attack_restrictions_cannot_hide_the_one_eligible_creature() {
    const BOTH: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CanAttackOnlyAlone,
                StaticAbilityFragment::CantAttackAlone,
            ],
        }],
        ..SOLO
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOLO),
        (Card::from_name("Bear Cub").unwrap(), &BOTH),
    ]);
    let mut g = scenario(P);
    for _ in 0..64 {
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    let late = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state
        .combat_rules
        .get_or_insert_default()
        .require_all_attack_until_next_turn[P.index()] = 1;
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    assert_eq!(g.legal_actions(), [Action::Concede, attack(late)]);
    branch(&mut g, attack(late));
    branch(&mut g, Action::FinishAttackers);
}

fn enchanted_army(count: usize) -> (Game, Vec<CardId>) {
    let mut g = scenario(P);
    put(&mut g, Q, "Eriette of the Charmed Apple", Zone::Battlefield);
    let mut enchanted = Vec::new();
    for _ in 0..count {
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, Q, "Furor of the Bitten", Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(attacker));
        enchanted.push(attacker);
    }
    g.state
        .combat_rules
        .get_or_insert_default()
        .require_all_attack_until_next_turn[P.index()] = 1;
    (g, enchanted)
}

#[test]
fn protected_walkers_cannot_hide_the_only_attackable_battle() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let (mut g, enchanted) = enchanted_army(1);
    put(&mut g, Q, "Mirror Box", Zone::Battlefield);
    for _ in 0..64 {
        let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 5);
    }
    let siege = spawn(
        &mut g,
        P,
        Card::from_name("@fixture/siege-front").unwrap(),
        Zone::Battlefield,
    );
    g.add_counter(siege, CounterKind::Defense, 6);
    let defender = g.object_ref(siege);
    g.set_battle_protector(defender, Q);
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    let only = Action::AttackBattle {
        card: enchanted[0],
        defender,
    };
    assert_eq!(g.legal_actions(), [Action::Concede, only.clone()]);
    branch(&mut g, only);
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn ordinary_required_attackers_without_defenders_do_not_displace_legal_attacks() {
    let (mut g, _) = enchanted_army(64);
    let late = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    assert_eq!(g.legal_actions(), [Action::Concede, attack(late)]);
    branch(&mut g, attack(late));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn auras_cannot_hide_a_required_attack_when_only_a_late_creature_has_a_defender() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let (mut g, enchanted) = enchanted_army(64);
    let late = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let mut with_battle = g.clone();
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    assert_eq!(g.legal_actions(), [Action::Concede, attack(late)]);
    branch(&mut g, attack(late));
    branch(&mut g, Action::FinishAttackers);

    let siege = spawn(
        &mut with_battle,
        P,
        Card::from_name("@fixture/siege-front").unwrap(),
        Zone::Battlefield,
    );
    with_battle.add_counter(siege, CounterKind::Defense, 6);
    let defender = with_battle.object_ref(siege);
    with_battle.set_battle_protector(defender, Q);
    attackers(&mut with_battle);
    reject(&mut with_battle, attack(enchanted[0]));
    branch(
        &mut with_battle,
        Action::AttackBattle {
            card: enchanted[0],
            defender,
        },
    );
    branch(&mut with_battle, Action::FinishAttackers);
}

fn occupied_walkers(count: usize, name: &str) -> Game {
    let mut g = scenario(P);
    put(&mut g, Q, "Mirror Box", Zone::Battlefield);
    for _ in 0..count {
        let walker = put(&mut g, Q, name, Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 5);
        let card = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let defender = Some(CombatDefender::Planeswalker(g.object_ref(walker)));
        g.state.selected_attackers.push(Attacker {
            card,
            defender,
            blocked: false,
        });
    }
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    g
}

#[test]
fn a_free_walker_after_occupied_slots_still_requires_an_attack() {
    check_last_free_walker(false);
}

#[test]
fn a_free_walker_still_requires_an_attack_when_matching_lone_attackers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    check_last_free_walker(true);
}

fn check_last_free_walker(with_solo: bool) {
    for name in ["The Eternal Wanderer", "Liliana, Dreadhorde General"] {
        let mut g = occupied_walkers(64, name);
        if with_solo {
            let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            g.state.objects[solo as usize].tapped = true;
        }
        if name.starts_with("Liliana") {
            put(&mut g, Q, "Tomik, Orzhov Lawmage", Zone::Battlefield);
        }
        let free = put(&mut g, Q, name, Zone::Battlefield);
        g.add_counter(free, CounterKind::Loyalty, 5);
        put(&mut g, Q, "Storm, Windrider", Zone::Battlefield);
        let card = put(&mut g, P, "Wind Drake", Zone::Battlefield);
        // Require attacks without preferring a player over a planeswalker.
        g.require_opposing_attacks_until_next_turn(Q);
        reject(&mut g, Action::FinishAttackers);
        let only = Action::AttackPlaneswalker {
            card,
            defender: g.object_ref(free),
        };
        assert_eq!(
            g.legal_actions(),
            [
                Action::Concede,
                Action::CancelAttackDeclaration,
                only.clone()
            ]
        );
        branch(&mut g, only);
        branch(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn an_inactive_attack_tax_does_not_excuse_a_free_required_attack() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = occupied_walkers(64, "The Eternal Wanderer");
    let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[solo as usize].tapped = true;
    let angel = put(&mut g, Q, "Archangel of Tithes", Zone::Battlefield);
    g.state.objects[angel as usize].tapped = true;
    put(&mut g, Q, "Storm, Windrider", Zone::Battlefield);
    let free = put(&mut g, Q, "The Eternal Wanderer", Zone::Battlefield);
    g.add_counter(free, CounterKind::Loyalty, 5);
    let card = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    g.require_opposing_attacks_until_next_turn(Q);
    reject(&mut g, Action::FinishAttackers);
    let defender = g.object_ref(free);
    branch(&mut g, Action::AttackPlaneswalker { card, defender });
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn a_ground_attacker_can_free_a_limited_slot_for_a_required_flier() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = occupied_walkers(64, "The Eternal Wanderer");
    let solo = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[solo as usize].tapped = true;
    put(&mut g, Q, "Storm, Windrider", Zone::Battlefield);
    let card = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    g.require_opposing_attacks_until_next_turn(Q);
    reject(&mut g, Action::FinishAttackers);
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, Action::CancelAttackDeclaration]
    );
    let Some(CombatDefender::Planeswalker(defender)) = g.state.selected_attackers[0].defender
    else {
        unreachable!()
    };
    // If every occupied slot satisfies an exact obligation, switching
    // any of the ground attackers no longer improves the total.
    let mut tied = g.clone();
    for attack in &g.state.selected_attackers {
        let Some(CombatDefender::Planeswalker(walker)) = attack.defender else {
            unreachable!()
        };
        tied.state
            .combat_rules
            .get_or_insert_default()
            .planeswalker_attack_requirements
            .push(PlaneswalkerAttackRequirementView {
                attacker: g.object_ref(attack.card),
                defender: walker,
                next_controller_turn: Some(g.state.turn),
                first_declaration_reached: true,
            });
    }
    branch(&mut tied, Action::FinishAttackers);
    g.state.selected_attackers[0].defender = Some(CombatDefender::Player(Q));
    branch(&mut g, Action::AttackPlaneswalker { card, defender });
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn occupied_walker_slots_do_not_rescan_every_declaration_per_defender() {
    let mut g = occupied_walkers(2048, "The Eternal Wanderer");
    let fresh = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    Game::limit_next_legality_check(512 * g.state.objects.len());
    assert_eq!(
        g.legal_actions(),
        [
            Action::Concede,
            Action::FinishAttackers,
            Action::CancelAttackDeclaration,
            attack(fresh)
        ]
    );
}

#[test]
fn ranking_enchanted_attackers_reads_each_aura_once() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let mut cards = vec![];
    for _ in 0..2048 {
        let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, P, "Furor of the Bitten", Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(attacker));
        cards.push(attacker);
    }
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    let expected = std::iter::once(Action::Concede)
        .chain(cards[..64].iter().copied().map(attack))
        .collect::<Vec<_>>();
    Game::limit_next_legality_check(512 * g.state.objects.len());
    assert_eq!(g.legal_actions(), expected);
}

#[test]
fn ranking_many_individual_attack_requirements_uses_one_index() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    g.begin_step(Step::BeginCombat);
    let cards = (0..1024)
        .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    let required = cards.iter().map(|&id| g.object_ref(id)).collect::<Vec<_>>();
    g.require_created_attacks_this_combat(&required);
    attackers(&mut g);
    let expected = std::iter::once(Action::Concede)
        .chain(cards[..64].iter().copied().map(attack))
        .collect::<Vec<_>>();
    Game::limit_next_legality_check(512 * g.state.objects.len());
    assert_eq!(g.legal_actions(), expected);
}

#[test]
fn a_specific_defender_requirement_identifies_the_best_lone_attacker() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let giver = put(&mut g, P, "@token/m21-pirate", Zone::Battlefield);
    g.state.objects[giver as usize].tapped = true;
    let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let volunteers = (0..64)
        .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    g.begin_step(Step::BeginCombat);
    let sole = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let attacker = g.object_ref(sole);
    let defender = g.object_ref(walker);
    let turn = g.state.turn;
    g.state
        .combat_rules
        .get_or_insert_with(Default::default)
        .planeswalker_attack_requirements
        .push(PlaneswalkerAttackRequirementView {
            attacker,
            defender,
            next_controller_turn: Some(turn),
            first_declaration_reached: true,
        });
    // The empty declaration has no cost. An alternative attack may
    // still carry a tax, even when required to attack this walker.
    let mut taxed = g.clone();
    put(&mut taxed, Q, "Baird, Steward of Argive", Zone::Battlefield);
    attackers(&mut taxed);
    branch(&mut taxed, Action::FinishAttackers);

    attackers(&mut g);
    reject(&mut g, attack(volunteers[0]));
    reject(&mut g, attack(sole));
    branch(
        &mut g,
        Action::AttackPlaneswalker {
            card: sole,
            defender,
        },
    );
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn a_universal_requirement_does_not_hide_a_second_individual_requirement() {
    check_stronger_lone_attacker("@token/m21-pirate");
}

fn check_stronger_lone_attacker(provider: &str) {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let giver = put(&mut g, P, provider, Zone::Battlefield);
    g.state.objects[giver as usize].tapped = true;
    let volunteers = (0..64)
        .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    g.begin_step(Step::BeginCombat);
    let sole = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.require_created_attacks_this_combat(&[g.object_ref(sole)]);
    attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    reject(&mut g, attack(volunteers[0]));
    assert_eq!(g.legal_actions(), [Action::Concede, attack(sole)]);
    branch(&mut g, attack(sole));
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn oversized_singleton_alternatives_share_a_bounded_menu_in_battlefield_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOLO)]);
    let mut g = scenario(P);
    let solos = (0..171)
        .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state
        .combat_rules
        .get_or_insert_default()
        .require_all_attack_until_next_turn[P.index()] = 1;
    attackers(&mut g);
    let expected = std::iter::once(Action::Concede)
        .chain(solos[..63].iter().copied().chain([first]).map(attack))
        .collect::<Vec<_>>();
    let budget = 512 * g.state.objects.len();
    Game::limit_next_legality_check(budget);
    assert_eq!(g.legal_actions(), expected);
    let mut tied = g.clone();
    act(&mut tied, attack(*solos.last().unwrap()));
    branch(&mut tied, Action::FinishAttackers);

    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    Game::limit_next_legality_check(budget);
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, attack(first), attack(second)]
    );
    reject(&mut g, attack(*solos.last().unwrap()));
    branch(&mut g, attack(first));
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, attack(second));
    branch(&mut g, Action::FinishAttackers);
}
