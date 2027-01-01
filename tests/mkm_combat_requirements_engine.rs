//! Rules requirements are scored together at each completed combat declaration.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
const MUST_BLOCK: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE,
        &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::Block,
            duration: CombatRequirementDuration::ThisTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const MUST_ATTACK_OR_BLOCK: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE,
        &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::AttackOrBlock,
            duration: CombatRequirementDuration::ThisTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const MUST_BE_BLOCKED: CardRules = CardRules {
    effect: Effect::Spell(CREATURE, &[Instruction::RequireTargetsBlocked { group: 0 }]),
    ..CardRules::EMPTY
};
const MENACE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockTaxWhileAttacking(1)],
    }],
    ..CardRules::EMPTY
};
const BEAR_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::SourceDeclaredAttackThisCombat,
            event: &TriggerCondition::ControlledSubtypeAttacks {
                subtype: "Bear",
                exclude: false,
            },
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        program: &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::BlockEventAttacker,
            duration: CombatRequirementDuration::ThisCombat,
        }],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

fn cast_requirement(game: &mut Game, player: Player, name: &str, target: CardId) {
    let spell = put(game, player, name, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
}

#[test]
fn a_required_blocker_cannot_ignore_menace_or_be_forced_to_pay_a_tax() {
    let player = Player::P0;
    let defender = player.other();
    for (taxed, companion) in [(false, false), (false, true), (true, true)] {
        let _rules = fixture_rules::activate(&[
            (named("Opt"), &MUST_BLOCK),
            (named("Hill Giant"), if taxed { &TAX } else { &MENACE }),
        ]);
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let required = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
        let companion = companion.then(|| put(&mut game, defender, "Bear Cub", Zone::Battlefield));
        cast_requirement(&mut game, player, "Opt", required);
        declare(&mut game, &[attacker]);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Blockers);

        if !taxed && let Some(companion) = companion {
            reject(&mut game, Action::FinishBlockers);
            act(&mut game, block(required, attacker));
            reject(&mut game, Action::FinishBlockers);
            act(&mut game, block(companion, attacker));
            act(&mut game, Action::FinishBlockers);
            assert_eq!(
                game.state.blocks,
                [(required, attacker), (companion, attacker)]
            );
        } else {
            if companion.is_none() {
                reject(&mut game, block(required, attacker));
            }
            act(&mut game, Action::FinishBlockers);
            assert!(game.state.blocks.is_empty());
            assert!(game.observe(defender).block_payment.is_none());
        }
    }
}

fn resolve_attack_triggers(game: &mut Game, blocker: CardId) {
    for _ in 0..16 {
        match game.state.pending {
            Pending::Priority if game.state.stack.is_empty() => return,
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }));
            }
            Pending::Targets { .. } => act(
                game,
                Action::ChooseTarget {
                    target: Target::Card(blocker),
                },
            ),
            ref pending => panic!("unexpected combat trigger choice {pending:?}"),
        }
    }
    panic!("combat triggers did not finish");
}

#[test]
fn contradictory_pair_requirements_maximize_with_attacker_weights_and_menace() {
    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &BEAR_OBSERVER),
        (named("Bear Cub"), &MENACE),
        (named("Shock"), &MUST_BE_BLOCKED),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let plain = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let menace = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let required = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let companion = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    cast_requirement(&mut game, player, "Shock", menace);
    let mut source_stays_home = game.clone();
    declare(&mut source_stays_home, &[plain, menace]);
    assert!(source_stays_home.state.stack.is_empty());
    assert!(source_stays_home.state.pending_triggers.is_empty());

    declare(&mut game, &[source, plain, menace]);
    resolve_attack_triggers(&mut game, required);
    assert_eq!(
        game.state
            .combat_rules
            .as_ref()
            .unwrap()
            .creature_requirements
            .len(),
        2,
    );
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);
    reject(&mut game, Action::FinishBlockers);
    // The two effects name the same blocker. It can satisfy either pair,
    // while putting both blockers on the menacing attacker also satisfies
    // the independent requirement for that attacker to be blocked.
    reject(&mut game, block(required, plain));
    reject(&mut game, block(companion, plain));
    let checkpoint = game.snapshot();
    let action = block(required, menace);
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, action);
    indexed.apply_index(defender, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(companion, menace));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks, [(required, menace), (companion, menace)]);

    indexed.restore(&checkpoint).unwrap();
    let extra = put(&mut indexed, defender, "Grizzly Bears", Zone::Battlefield);
    act(&mut indexed, block(required, plain));
    act(&mut indexed, block(companion, menace));
    act(&mut indexed, block(extra, menace));
    act(&mut indexed, Action::FinishBlockers);
    assert_eq!(
        indexed.state.blocks,
        [(required, plain), (companion, menace), (extra, menace)]
    );

    game.begin_step(Step::EndCombat);
    game.give_priority();
    pass_pair(&mut game);
    assert!(
        game.state
            .combat_rules
            .as_ref()
            .unwrap()
            .creature_requirements
            .is_empty()
    );
    assert!(!game.declared_attack_this_combat(game.object_ref(source)));
    assert_eq!(game.block_requirement_weight(menace), 1);
}

#[test]
fn an_attack_or_block_requirement_follows_control_and_lasts_through_each_combat() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &MUST_ATTACK_OR_BLOCK)]);
    let player = Player::P1;
    let defender = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let exact = game.object_ref(creature);
    cast_requirement(&mut game, player, "Opt", creature);

    let mut stolen = game.clone();
    stolen.record_control(exact, defender, None);
    declare(&mut stolen, &[other]);
    pass_pair(&mut stolen);
    reject(&mut stolen, Action::FinishBlockers);
    act(&mut stolen, block(creature, other));
    act(&mut stolen, Action::FinishBlockers);

    let mut blinked = game.clone();
    blinked.move_object(creature, Zone::Exile);
    blinked.move_object(creature, Zone::Battlefield);
    blinked.record_control(blinked.object_ref(creature), defender, None);
    declare(&mut blinked, &[other]);
    pass_pair(&mut blinked);
    act(&mut blinked, Action::FinishBlockers);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::FinishAttackers);
    declare(&mut game, &[creature]);
    game.add_combat(false);
    game.begin_step(Step::EndCombat);
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::BeginCombat);
    game.state.objects[creature as usize].tapped = false;
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Attackers);
    reject(&mut game, Action::FinishAttackers);
    declare(&mut game, &[creature]);

    game.begin_step(Step::End);
    game.give_priority();
    pass_pair(&mut game);
    assert!(!game.attacks_each_combat(creature));
}

#[test]
fn one_required_blocker_cannot_score_more_by_enabling_many_menace_bundles() {
    let _rules =
        fixture_rules::activate(&[(named("Opt"), &MUST_BLOCK), (named("Hill Giant"), &MENACE)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attackers: Vec<_> = (0..20)
        .map(|_| put(&mut game, player, "Hill Giant", Zone::Battlefield))
        .collect();
    let blockers: Vec<_> = (0..40)
        .map(|_| put(&mut game, defender, "Bear Cub", Zone::Battlefield))
        .collect();
    cast_requirement(&mut game, player, "Opt", blockers[0]);
    declare(&mut game, &attackers);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);
    Game::take_block_pair_checks();
    assert_eq!(game.maximum_weighted_block_requirements(&[]), Some(1));
    let pairs = Game::take_block_pair_checks();
    assert!(
        pairs <= 4 * (attackers.len() + blockers.len()),
        "visited {pairs} pairs for one requirement"
    );
    let first = attackers[0];
    assert_eq!(
        game.maximum_weighted_block_requirements(&[(blockers[0], first), (blockers[1], first)]),
        Some(1)
    );
}

#[test]
fn a_long_block_declaration_still_has_to_meet_a_proven_requirement() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let required = put(&mut game, player, "Fear of Being Hunted", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blockers: Vec<_> = (0..65)
        .map(|_| put(&mut game, defender, "Bear Cub", Zone::Battlefield))
        .collect();
    declare(&mut game, &[required, other]);
    pass_pair(&mut game);
    assert_eq!(game.maximum_weighted_block_requirements(&[]), Some(1));
    for &id in &blockers[..64] {
        act(&mut game, block(id, other));
    }
    reject(&mut game, Action::FinishBlockers);
    let mut met = game.clone();
    act(&mut game, block(blockers[64], other));
    let before = game.snapshot();
    let actions = game.legal_actions();
    assert!(!actions.contains(&Action::FinishBlockers), "{actions:?}");
    reject(&mut game, Action::FinishBlockers);
    let cancel = actions
        .iter()
        .position(|a| *a == Action::CancelBlockDeclaration)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(defender, game.revision(), cancel)
        .unwrap();
    act(&mut game, Action::CancelBlockDeclaration);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.state.selected_blocks.is_empty());
    game.restore(&before).unwrap();
    assert_eq!(game.legal_actions(), actions);

    act(&mut met, block(blockers[64], required));
    Game::take_block_pair_checks();
    let finish = met
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishBlockers)
        .unwrap();
    assert!(Game::take_block_pair_checks() <= 2 * 192);
    let mut indexed = met.clone();
    indexed
        .apply_index(defender, met.revision(), finish)
        .unwrap();
    act(&mut met, Action::FinishBlockers);
    assert_eq!(indexed.snapshot(), met.snapshot());
    assert_eq!(met.state.blocks.len(), 65);
}

#[test]
fn declared_pairs_score_duplicate_and_stale_requirements_once_per_row() {
    let player = Player::P0;
    let defender = player.other();
    for n in [65, 256] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        for _ in 0..72 {
            put(&mut game, defender, "Forest", Zone::Battlefield);
        }
        let blockers: Vec<_> = (0..n)
            .map(|_| put(&mut game, defender, "Bear Cub", Zone::Battlefield))
            .collect();
        declare(&mut game, &[first, second]);
        pass_pair(&mut game);
        let target = game.object_ref(first);
        let mut stale = game.object_ref(second);
        stale.generation += 1;
        let rules = game.state.combat_rules.get_or_insert_default();
        rules
            .must_be_blocked
            .extend([target, stale].into_iter().cycle().take(2 * n));
        rules.all_blockers_required.extend([target, stale]);
        // The bounded alternative can put 64 blockers on the first attacker.
        assert_eq!(game.maximum_weighted_block_requirements(&[]), Some(n + 64));
        for (i, &id) in blockers.iter().enumerate() {
            game.record_block(id, if i < 63 { first } else { second });
        }
        Game::take_relation_reads();
        assert!(!game.block_requirements_complete(&game.block_taxes()));
        let visits = Game::take_relation_reads();
        assert_eq!(visits, 3 * n + 2);
        game.clear_block_declaration();
        for (i, &id) in blockers.iter().enumerate() {
            game.record_block(id, if i < 63 || i + 1 == n { first } else { second });
        }
        // One full-width lure supplies a stronger witness than the table.
        // The stale incarnation cannot score for blocking the second attacker.
        Game::take_block_pair_checks();
        assert!(!game.block_requirements_complete(&game.block_taxes()));
        assert!(Game::take_block_pair_checks() <= 2 * n + 192);
        game.clear_block_declaration();
        for &id in &blockers {
            game.record_block(id, first);
        }
        assert!(game.block_requirements_complete(&game.block_taxes()));
    }
}

#[test]
fn blocker_menu_scales_with_legal_pairs_even_when_no_one_can_reach() {
    let player = Player::P0;
    let defender = player.other();
    for n in [12, 96] {
        for all_flying in [true, false] {
            let mut game = scenario(player);
            let mut reachable = Vec::new();
            for i in 0..n {
                let flying = all_flying || i % 3 == 0;
                let card = put(
                    &mut game,
                    player,
                    if flying { "Serra Angel" } else { "Hill Giant" },
                    Zone::Battlefield,
                );
                if !flying {
                    reachable.push(card);
                }
                game.state.attackers.push(AttackDeclaration {
                    card,
                    defender: Some(CombatDefender::Player(defender)),
                    blocked: false,
                });
            }
            let blockers: Vec<_> = (0..2 * n)
                .map(|_| put(&mut game, defender, "Bear Cub", Zone::Battlefield))
                .collect();
            game.state.step = Step::Blockers;
            game.state.pending = Pending::Blockers;
            let before = game.snapshot();
            Game::take_block_pair_checks();
            let choices = game.legal_actions();
            let reads = Game::take_block_pair_checks();
            let mut expected = vec![Action::Concede, Action::FinishBlockers];
            for &b in &blockers {
                expected.extend(reachable.iter().map(|&a| block(b, a)));
            }
            assert_eq!(choices.len(), expected.len());
            assert_eq!(choices, expected);
            assert!(reads <= 8, "{n} attackers, {reads} pair checks");
            let flying = game.state.attackers[0].card;
            assert_eq!(
                game.apply(defender, block(blockers[0], flying)),
                Err(Error::IllegalAction)
            );
            assert_eq!(game.snapshot(), before);
            if !all_flying {
                let mut indexed = game.clone();
                indexed
                    .apply_index(defender, game.revision(), choices.len() - 1)
                    .unwrap();
                game.apply(defender, choices.last().unwrap().clone())
                    .unwrap();
                assert_eq!(indexed.snapshot(), game.snapshot());
            }
        }
    }
}

#[test]
fn distinct_combatants_beyond_the_indexed_rows_are_checked_by_id() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.attackers.push(AttackDeclaration {
        card: attacker,
        defender: Some(CombatDefender::Player(defender)),
        blocked: false,
    });
    game.state.step = Step::Blockers;
    game.state.pending = Pending::Blockers;
    let mut last = 0;
    for power in 0..65 {
        last = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        game.state.objects[last as usize].growth.power = power;
    }
    let menu = game.legal_action_space();
    assert!(menu.manual_actions && game.observe(defender).manual_actions);
    assert!(!game.observe(player).manual_actions);
    let observed = serde_json::to_value(game.observe(defender)).unwrap();
    let others = serde_json::to_value(game.observe(player)).unwrap();
    let space = serde_json::to_value(&menu).unwrap();
    assert_eq!(observed["schema"], OBSERVATION_SCHEMA);
    assert_eq!(observed["manual_actions"], true);
    assert_eq!(space["manual_actions"], true);
    assert_eq!(space["choices"], observed["actions"]);
    assert!(others.get("manual_actions").is_none());
    assert_eq!(others["actions"], serde_json::json!([]));
    assert_eq!(
        menu.choices
            .iter()
            .filter(|a| matches!(a, Action::Block { .. }))
            .count(),
        64
    );
    let choice = block(last, attacker);
    assert!(!menu.choices.contains(&choice));
    let mut tapped = game.clone();
    tapped.state.objects[last as usize].tapped = true;
    assert_eq!(
        tapped.apply(defender, choice.clone()),
        Err(Error::IllegalAction)
    );
    game.apply(defender, choice).unwrap();
    assert_eq!(game.state.selected_blocks, vec![(last, attacker)]);
}

const SOURCE_COMBAT_BLOCK: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::Single(TargetSpec::up_to(1, TargetRule::DEFENDING_CREATURE)),
        program: &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::BlockSource,
            duration: CombatRequirementDuration::ThisCombat,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_named_blocker_requirement_does_not_follow_the_source_into_another_combat() {
    let definition = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(definition, &SOURCE_COMBAT_BLOCK)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = spawn(&mut game, player, definition, Zone::Battlefield);
    let required = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);

    declare(&mut game, &[attacker]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(required),
    }));
    resolve_attack_triggers(&mut game, required);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(required, attacker));
    act(&mut game, Action::FinishBlockers);

    let turn = game.state.turn;
    game.begin_step(Step::EndCombat);
    game.give_priority();
    pass_pair(&mut game);
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    assert_eq!(game.state.turn, turn);
    declare(&mut game, &[attacker]);
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);
    act(&mut game, Action::FinishBlockers);
    assert!(game.state.blocks.is_empty());
}

const SUBTYPE_BLOCK_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedAttackerMustBeBlockedByType(
            CreatureType::printed("Eldrazi"),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_subtype_block_requirement_only_counts_a_qualifying_blocker() {
    let equipment = named("Short Bow");
    let _rules = fixture_rules::activate(&[(equipment, &SUBTYPE_BLOCK_EQUIPMENT)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let sources = [(); 2].map(|()| spawn(&mut game, player, equipment, Zone::Battlefield));
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    let eldrazi = put(&mut game, defender, "Kozilek's Predator", Zone::Battlefield);
    for source in sources {
        assert!(game.attach_equipment(game.object_ref(source), game.object_ref(attacker)));
    }
    declare(&mut game, &[attacker]);
    pass_pair(&mut game);
    assert_eq!(game.maximum_weighted_block_requirements(&[]), Some(2));
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(other, attacker));
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(eldrazi, attacker));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks, [(other, attacker), (eldrazi, attacker)]);
}

const ELDRAZI_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromCreatureSubtype(
            "Eldrazi",
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_late_typed_blocker_remains_required_and_protection_remains_a_restriction() {
    let equipment = named("Short Bow");
    let attacker_card = named("Hill Giant");
    for protected in [false, true] {
        let rules = if protected {
            vec![
                (equipment, &SUBTYPE_BLOCK_EQUIPMENT),
                (attacker_card, &ELDRAZI_PROTECTION),
            ]
        } else {
            vec![(equipment, &SUBTYPE_BLOCK_EQUIPMENT)]
        };
        let _rules = fixture_rules::activate(&rules);
        let player = Player::P0;
        let defender = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, equipment, Zone::Battlefield);
        let attacker = spawn(&mut game, player, attacker_card, Zone::Battlefield);
        for _ in 0..66 {
            put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        }
        let late = put(&mut game, defender, "Kozilek's Predator", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(source), game.object_ref(attacker)));
        declare(&mut game, &[attacker]);
        pass_pair(&mut game);

        let menu = game.legal_action_space();
        assert!(menu.manual_actions);
        let exact = block(late, attacker);
        assert!(!menu.choices.contains(&exact));
        if protected {
            reject(&mut game, exact);
            act(&mut game, Action::FinishBlockers);
            assert!(game.state.blocks.is_empty());
        } else {
            reject(&mut game, Action::FinishBlockers);
            act(&mut game, exact);
            act(&mut game, Action::FinishBlockers);
            assert_eq!(game.state.blocks, [(late, attacker)]);
        }
    }
}

#[test]
fn late_typed_attackers_are_counted_with_a_wide_blocker_pool() {
    let equipment = named("Short Bow");
    let _rules = fixture_rules::activate(&[
        (equipment, &SUBTYPE_BLOCK_EQUIPMENT),
        (named("Opt"), &MUST_BE_BLOCKED),
    ]);
    let p = Player::P0;
    for (width, required) in [(4, 1), (7, 2)] {
        let mut game = scenario(p);
        let attackers: Vec<_> = (0..width)
            .map(|_| put(&mut game, p, "Hill Giant", Zone::Battlefield))
            .collect();
        let first_required = attackers.len() - required;
        for &attacker in &attackers[first_required..] {
            let bow = spawn(&mut game, p, equipment, Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(bow), game.object_ref(attacker)));
        }
        let ordinary: Vec<_> = (0..66)
            .map(|_| put(&mut game, p.other(), "Bear Cub", Zone::Battlefield))
            .collect();
        let eldrazi: Vec<_> = (0..required)
            .map(|_| {
                put(
                    &mut game,
                    p.other(),
                    "Kozilek's Predator",
                    Zone::Battlefield,
                )
            })
            .collect();
        cast_requirement(&mut game, p, "Opt", attackers[0]);
        declare(&mut game, &attackers);
        pass_pair(&mut game);
        assert!(game.legal_action_space().manual_actions);
        assert!(!game.legal_actions().contains(&Action::FinishBlockers));
        reject(&mut game, Action::FinishBlockers);
        let mut no_ordinary_block = game.clone();
        for (&blocker, &attacker) in eldrazi.iter().zip(&attackers[first_required..]) {
            act(&mut no_ordinary_block, block(blocker, attacker));
        }
        reject(&mut no_ordinary_block, Action::FinishBlockers);

        act(&mut game, block(ordinary[0], attackers[0]));
        for (&blocker, &attacker) in eldrazi.iter().zip(&attackers[first_required..]) {
            reject(&mut game, Action::FinishBlockers);
            act(&mut game, block(blocker, attacker));
        }

        let mut indexed = game.clone();
        let finish = game
            .legal_action_space()
            .choices
            .iter()
            .position(|action| *action == Action::FinishBlockers);
        indexed
            .apply_index(p.other(), game.revision(), finish.unwrap())
            .unwrap();
        act(&mut game, Action::FinishBlockers);
        assert_eq!(indexed.state.blocks, game.state.blocks);
        assert_eq!(game.state.blocks.len(), required + 1);
    }
}

#[test]
fn late_typed_target_checks_preserve_the_ordinary_block_witness() {
    const ALL_BLOCKERS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
        }],
        ..CardRules::EMPTY
    };
    const UNBLOCKABLE: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        keywords: Keywords::CANT_BE_BLOCKED,
        ..CardRules::EMPTY
    };
    const ORDINARY_REQUIREMENT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedAttackerMustBeBlocked],
        }],
        ..CardRules::EMPTY
    };

    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &ALL_BLOCKERS),
        (named("Goblin Piker"), &UNBLOCKABLE),
        (named("Short Bow"), &SUBTYPE_BLOCK_EQUIPMENT),
        (named("Swiftfoot Boots"), &ORDINARY_REQUIREMENT),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let ordinary = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let unrelated = [(); 2].map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield));
    let late = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let subtype = put(&mut game, p, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(subtype), game.object_ref(late)));
    for _ in 0..192 {
        let source = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(source), game.object_ref(late)));
    }
    for _ in 0..65 {
        put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    }
    declare(&mut game, &[ordinary, unrelated[0], unrelated[1], late]);
    pass_pair(&mut game);

    Game::take_block_pair_checks();
    assert_eq!(game.maximum_weighted_block_requirements(&[]), Some(64));
    assert!(Game::take_block_pair_checks() <= 2 * 192);
    reject(&mut game, Action::FinishBlockers);
}
