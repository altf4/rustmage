//! Amonkhet combat declarations, restrictions, and exact histories.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const REFLECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::BlockedOrWasBlockedByZombieThisTurn,
        })),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};

#[test]
fn combat_target_has_an_exact_zombie_partner_in_either_blocking_direction() {
    let reflect = Card::from_name("Gods Willing").unwrap();
    let _rules = fixture_rules::activate(&[(reflect, &REFLECT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacking_zombie = put(&mut game, player, "Walking Corpse", Zone::Battlefield);
    let blocked_by_zombie = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let unrelated_attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocking_zombie = put(&mut game, opponent, "Walking Corpse", Zone::Battlefield);
    let blocked_zombie = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let unrelated_blocker = put(&mut game, opponent, "Centaur Courser", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let second_plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let mountains = [
        put(&mut game, player, "Mountain", Zone::Battlefield),
        put(&mut game, player, "Mountain", Zone::Battlefield),
    ];
    let shocks = [
        put(&mut game, player, "Shock", Zone::Hand),
        put(&mut game, player, "Shock", Zone::Hand),
    ];
    let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
    let spell = spawn(&mut game, player, reflect, Zone::Hand);

    pass_to_attackers(&mut game);
    for card in [attacking_zombie, blocked_by_zombie, unrelated_attacker] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for (blocker, attacker) in [
        (blocking_zombie, blocked_by_zombie),
        (blocked_zombie, attacking_zombie),
        (unrelated_blocker, unrelated_attacker),
    ] {
        act(&mut game, Action::Block { blocker, attacker });
    }
    assert!(
        game.observe(player)
            .zombie_block_opponents_this_turn
            .is_empty()
    );
    act(&mut game, Action::FinishBlockers);
    let participants = [
        game.object_ref(blocked_by_zombie),
        game.object_ref(blocked_zombie),
    ];
    assert_eq!(
        game.observe(player).zombie_block_opponents_this_turn,
        participants
    );
    assert_eq!(
        game.observe(opponent).zombie_block_opponents_this_turn,
        participants
    );

    let mut first_menu = game.clone();
    act(&mut first_menu, Action::TapMana { card: plains });
    act(&mut first_menu, Action::AnnounceCast { card: spell });
    for id in [
        attacking_zombie,
        blocking_zombie,
        unrelated_attacker,
        unrelated_blocker,
    ] {
        reject(
            &mut first_menu,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [blocked_by_zombie, blocked_zombie] {
        assert!(first_menu.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(id)
        }));
    }

    for ((mountain, shock), zombie) in mountains
        .into_iter()
        .zip(shocks)
        .zip([attacking_zombie, blocking_zombie])
    {
        act(&mut game, Action::TapMana { card: mountain });
        cast(&mut game, shock, Some(Target::Card(zombie)));
        settle(&mut game);
        assert_eq!(game.object_view(zombie).zone, Zone::Graveyard);
    }
    for _ in 0..12 {
        if game.state.step == Step::Main2 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::Main2);

    let mut after_combat = game.clone();
    act(&mut after_combat, Action::TapMana { card: plains });
    let mut stale = after_combat.clone();
    cast(&mut stale, spell, Some(Target::Card(blocked_by_zombie)));
    let old = stale.object_ref(blocked_by_zombie);
    act(
        &mut stale,
        Action::TapMana {
            card: second_plains,
        },
    );
    cast(&mut stale, blink, Some(Target::Card(blocked_by_zombie)));
    settle(&mut stale);
    assert_ne!(stale.object_ref(blocked_by_zombie), old);
    assert!(stale.on_battlefield(blocked_by_zombie));
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);

    act(&mut after_combat, Action::AnnounceCast { card: spell });
    let parent = after_combat.snapshot();
    for id in [blocked_by_zombie, blocked_zombie] {
        let target = Action::ChooseTarget {
            target: Target::Card(id),
        };
        let index = after_combat
            .legal_actions()
            .iter()
            .position(|action| *action == target)
            .unwrap();
        let mut raw = after_combat.clone();
        let mut indexed = after_combat.clone();
        indexed
            .apply_index(player, after_combat.revision(), index)
            .unwrap();
        act(&mut raw, target);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        pay(&mut raw);
        settle(&mut raw);
        assert_eq!(raw.object_view(id).zone, Zone::Exile);
        raw.restore(&parent).unwrap();
        assert_eq!(raw.snapshot(), after_combat.snapshot());
    }
}

const CELEBRANT: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExertOncePerTurn { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::UntapCreatures(CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_to_attackers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        if game.legal_actions().contains(&Action::FinishBlockers) {
            act(game, Action::FinishBlockers);
        } else {
            act(game, Action::Pass);
        }
    }
    assert_eq!(game.state.pending, Pending::Attackers);
}

#[test]
fn committed_attack_exert_is_ineligible_during_the_additional_combat() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CELEBRANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let celebrant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let untap = put(&mut game, player, "Stony Strength", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::AttackExert { player });
    let before = game.snapshot();
    let pay_exert = Action::ChooseAttackExert { exert: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &pay_exert)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, pay_exert);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert!(game.object_view(celebrant).tapped);
    assert!(!game.object_view(other).tapped);
    assert_eq!(game.observe(player).exertions.unwrap().len(), 1);

    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(celebrant)));
    settle(&mut game);
    assert!(!game.object_view(celebrant).tapped);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::FinishAttackers);
    assert_ne!(game.state.pending, Pending::AttackExert { player });
    assert!(game.object_view(celebrant).tapped);
    assert_eq!(game.observe(player).exertions.unwrap().len(), 1);

    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseAttackExert { exert: false });
    assert!(game.observe(player).exertions.is_none());
    assert!(game.state.stack.is_empty());
}

const CONVERGENCE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FlyingCannotAttackControllerOrPlaneswalkers],
    }],
    ..CardRules::EMPTY
};

#[test]
fn flying_attack_protection_includes_the_walker_but_leaves_battles_and_blocks() {
    let fixture = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &CONVERGENCE)]);
    for player in [Player::P0, Player::P1] {
        let defender = player.other();
        let mut game = scenario(player);
        let flyer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let ground = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut game, defender, "Healer's Hawk", Zone::Battlefield);
        for controller in [player, defender] {
            spawn(&mut game, controller, fixture, Zone::Battlefield);
        }
        let walker = put(
            &mut game,
            defender,
            "Chandra, Awakened Inferno",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 6);
        let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        let walker = game.object_ref(walker);
        let battle = game.object_ref(battle);
        game.add_counter(battle.card, CounterKind::Defense, 6);
        game.set_battle_protector(battle, defender);

        pass_to_attackers(&mut game);
        reject(&mut game, Action::Attack { card: flyer });
        reject(
            &mut game,
            Action::AttackPlaneswalker {
                card: flyer,
                defender: walker,
            },
        );
        assert!(game.legal_actions().contains(&Action::AttackPlaneswalker {
            card: ground,
            defender: walker,
        }));
        let route = Action::AttackBattle {
            card: flyer,
            defender: battle,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == route)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, route);
        assert_eq!(game.snapshot(), indexed.snapshot());
        act(&mut game, Action::Attack { card: ground });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: ground,
            },
        );
        act(&mut game, Action::FinishBlockers);
        assert!(
            game.state
                .blocks
                .iter()
                .any(
                    |&(actual_blocker, actual_attacker)| actual_attacker == ground
                        && actual_blocker == blocker
                )
        );
    }
}

#[test]
fn flying_attack_protection_has_linear_menu_work_with_many_providers_and_flyers() {
    let fixture = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &CONVERGENCE)]);
    let player = Player::P0;
    // Non-plain combat menus list at most 64 suggested attacker rows.
    for width in [32, 64] {
        let mut game = scenario(player);
        let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        let battle = game.object_ref(battle);
        game.add_counter(battle.card, CounterKind::Defense, 8);
        game.set_battle_protector(battle, player.other());
        for _ in 0..(4 * width) {
            put(
                &mut game,
                player.other(),
                "Damping Sphere",
                Zone::Battlefield,
            );
        }
        for _ in 0..width {
            put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        }
        spawn(&mut game, player.other(), fixture, Zone::Battlefield);
        pass_to_attackers(&mut game);

        Game::take_flying_attack_provider_rows();
        let menu = game.legal_actions();
        let visited = Game::take_flying_attack_provider_rows();
        assert!(
            (1..=game.state.objects.len()).contains(&visited),
            "{width} fliers required {visited} provider visits"
        );
        assert_eq!(
            menu.iter()
                .filter(|action| matches!(action, Action::AttackBattle { defender, .. } if *defender == battle))
                .count(),
            width,
        );
        assert!(
            !menu
                .iter()
                .any(|action| matches!(action, Action::Attack { .. }))
        );
    }
}

const ACTIVATED_CELEBRANT: CardRules = CardRules {
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExertCost,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CELEBRANT
};

#[test]
fn committed_activated_exert_only_marks_the_exact_permanent_in_that_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ACTIVATED_CELEBRANT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let celebrant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let second_plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let untap = put(&mut game, player, "Stony Strength", Zone::Hand);
    let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
    let source = game.object_ref(celebrant);
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, Action::TapMana { card: plains });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: celebrant,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    assert!(game.observe(player).exerted_this_turn.is_empty());
    pay(&mut game);
    assert_eq!(game.observe(player).exerted_this_turn, [source]);
    assert_eq!(game.observe(opponent).exerted_this_turn, [source]);
    settle(&mut game);

    for blink_source in [false, true] {
        let mut branch = game.clone();
        let (land, spell) = if blink_source {
            (second_plains, blink)
        } else {
            (forest, untap)
        };
        act(&mut branch, Action::TapMana { card: land });
        cast(&mut branch, spell, Some(Target::Card(celebrant)));
        settle(&mut branch);
        assert_eq!(branch.object_ref(celebrant) != source, blink_source);
        assert!(!branch.object_view(celebrant).tapped);
        assert_eq!(
            branch.observe(player).exerted_this_turn.is_empty(),
            blink_source
        );
        assert_eq!(branch.observe(player).exertions.is_none(), blink_source);
        pass_to_attackers(&mut branch);
        act(&mut branch, Action::Attack { card: celebrant });
        act(&mut branch, Action::FinishAttackers);
        assert_eq!(
            branch.state.pending == (Pending::AttackExert { player }),
            blink_source
        );
    }

    let original_turn = game.state.turn;
    for _ in 0..40 {
        if game.state.turn > original_turn
            && game.state.active == player
            && game.state.step == Step::Main1
        {
            break;
        }
        let action = match game.state.pending {
            Pending::Attackers => Action::FinishAttackers,
            Pending::Blockers => Action::FinishBlockers,
            _ => Action::Pass,
        };
        act(&mut game, action);
    }
    assert!(game.state.turn > original_turn);
    assert_eq!(game.state.active, player);
    assert_eq!(game.state.step, Step::Main1);
    assert!(game.observe(player).exerted_this_turn.is_empty());
    assert!(game.observe(player).exertions.is_none());
    assert!(game.object_view(celebrant).tapped);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(celebrant)));
    settle(&mut game);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::AttackExert { player });
}

#[test]
fn copied_flying_attack_protection_follows_live_abilities_and_controller() {
    const CREATURE_PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        ..CONVERGENCE
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CREATURE_PROVIDER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let flyer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let original = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mirror = put(&mut game, opponent, "Mirage Mirror", Zone::Battlefield);
    let blank = put(&mut game, player, "Frogify", Zone::Hand);
    let steal = put(&mut game, player, "Act of Treason", Zone::Hand);
    let route = Action::Attack { card: flyer };

    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: mirror,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(original),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(mirror).name, "Grizzly Bears");

    for spell in [None, Some(blank), Some(steal)] {
        let mut branch = game.clone();
        if let Some(spell) = spell {
            cast(&mut branch, spell, Some(Target::Card(mirror)));
            settle(&mut branch);
        }
        pass_to_attackers(&mut branch);
        assert!(
            branch
                .object_view(flyer)
                .keywords
                .contains(Keywords::FLYING)
        );
        if spell.is_some() {
            act(&mut branch, route.clone());
        } else {
            reject(&mut branch, route.clone());
        }
    }
}
const fn own_combat_restriction(guard: StepGuard, block: bool) -> CombatRestriction {
    CombatRestriction {
        subject: Subject::Source,
        attack: true,
        block,
        unless: Some(guard),
    }
}

const OWN_OTHER_CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: true,
    cards_only: false,
};

const BONTU_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Expression {
        value: StatValue::ControlledCreatureDiedThisTurn,
        minimum: Some(1),
        maximum: None,
    },
    true,
);
const HAZORET_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Threshold {
        value: StepValue::Hand,
        minimum: None,
        maximum: Some(1),
    },
    true,
);
const KEFNET_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Threshold {
        value: StepValue::Hand,
        minimum: Some(7),
        maximum: None,
    },
    true,
);
const OKETRA_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Expression {
        value: StatValue::Count(OWN_OTHER_CREATURES),
        minimum: Some(3),
        maximum: None,
    },
    true,
);
const RHONAS_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Expression {
        value: StatValue::ControlledCreaturePowerAtLeast {
            minimum: 4,
            other: true,
        },
        minimum: Some(1),
        maximum: None,
    },
    true,
);
const RIVER_RESTRICTION: CombatRestriction = own_combat_restriction(
    StepGuard::Expression {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Graveyard,
            kind: 0,
            other: false,
            cards_only: true,
            ..OWN_OTHER_CREATURES
        }),
        minimum: Some(5),
        maximum: None,
    },
    false,
);

macro_rules! combat_guard_fixture {
    ($restriction:ident) => {
        CardRules {
            effect: Effect::Creature(5, 5),
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::CombatRestriction(0, $restriction)],
            }],
            extras: &CardExtras {
                combat_restriction: Some($restriction),
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        }
    };
}

const BONTU_GUARD: CardRules = combat_guard_fixture!(BONTU_RESTRICTION);
const HAZORET_GUARD: CardRules = combat_guard_fixture!(HAZORET_RESTRICTION);
const KEFNET_GUARD: CardRules = combat_guard_fixture!(KEFNET_RESTRICTION);
const OKETRA_GUARD: CardRules = combat_guard_fixture!(OKETRA_RESTRICTION);
const RHONAS_GUARD: CardRules = combat_guard_fixture!(RHONAS_RESTRICTION);
const RIVER_GUARD: CardRules = combat_guard_fixture!(RIVER_RESTRICTION);

fn combat_route(game: &mut Game, creature: CardId, attack: bool) -> Action {
    let attacking_player = game.state.active;
    let attacker = (!attack).then(|| put(game, attacking_player, "Bear Cub", Zone::Battlefield));
    pass_to_attackers(game);
    if let Some(attacker) = attacker {
        act(game, Action::Attack { card: attacker });
        act(game, Action::FinishAttackers);
        act(game, Action::Pass);
        act(game, Action::Pass);
        Action::Block {
            blocker: creature,
            attacker,
        }
    } else {
        Action::Attack { card: creature }
    }
}

fn check_combat_route(game: &mut Game, creature: CardId, attack: bool, allowed: bool) {
    let route = combat_route(game, creature, attack);
    if allowed {
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &route)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(game.actor().unwrap(), game.revision(), index)
            .unwrap();
        act(game, route);
        assert_eq!(game.snapshot(), indexed.snapshot());
    } else {
        assert!(!game.legal_actions().contains(&route));
        reject(game, route);
    }
}

#[test]
fn god_hand_and_other_creature_gates_use_exact_live_controller_thresholds() {
    for (rules, name, quantities) in [
        (&HAZORET_GUARD, "Hazoret", [(1, true), (2, false)]),
        (&KEFNET_GUARD, "Kefnet", [(6, false), (7, true)]),
        (&OKETRA_GUARD, "Oketra", [(2, false), (3, true)]),
        (&RHONAS_GUARD, "Rhonas", [(3, false), (4, true)]),
        (&RIVER_GUARD, "River", [(4, false), (5, true)]),
    ] {
        let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        for (quantity, threshold_met) in quantities {
            for attack in [true, false] {
                let active = Player::P0;
                let controller = if attack { active } else { active.other() };
                let mut game = scenario(active);
                let creature = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
                if name == "Oketra" {
                    put(&mut game, controller, "Forest", Zone::Battlefield);
                    put(
                        &mut game,
                        controller.other(),
                        "Walking Corpse",
                        Zone::Battlefield,
                    );
                    for _ in 0..quantity {
                        put(&mut game, controller, "Walking Corpse", Zone::Battlefield);
                    }
                } else if name == "Rhonas" {
                    let other = put(&mut game, controller, "Walking Corpse", Zone::Battlefield);
                    let opposing = put(
                        &mut game,
                        controller.other(),
                        "Walking Corpse",
                        Zone::Battlefield,
                    );
                    game.add_counter(other, CounterKind::PlusOne, quantity - 2);
                    game.add_counter(opposing, CounterKind::PlusOne, 3);
                } else {
                    let zone = if name == "River" {
                        Zone::Graveyard
                    } else {
                        Zone::Hand
                    };
                    for _ in 0..quantity {
                        put(&mut game, controller, "Forest", zone);
                    }
                    for _ in 0..8 {
                        put(&mut game, controller.other(), "Forest", zone);
                    }
                }
                let can_declare = threshold_met || (!attack && name == "River");
                check_combat_route(&mut game, creature, attack, can_declare);
            }
        }
    }
}

#[test]
fn creature_death_combat_gate_uses_controller_at_the_actual_death() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BONTU_GUARD)]);
    for attack in [true, false] {
        for own_death in [false, true] {
            let active = Player::P0;
            let controller = if attack { active } else { active.other() };
            let mut game = scenario(active);
            let creature = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
            let victim = put(
                &mut game,
                controller.other(),
                "Walking Corpse",
                Zone::Battlefield,
            );
            if own_death {
                game.change_controller(game.object_ref(victim), controller);
            }
            let shock = put(&mut game, active, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Card(victim)));
            settle(&mut game);
            assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
            check_combat_route(&mut game, creature, attack, own_death);
        }
    }
}

#[test]
fn live_god_guard_work_stays_bounded_when_candidates_and_board_width_double() {
    for (name, rules) in [
        ("Hazoret", &HAZORET_GUARD),
        ("Kefnet", &KEFNET_GUARD),
        ("Oketra", &OKETRA_GUARD),
        ("Rhonas", &RHONAS_GUARD),
    ] {
        let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let player = Player::P0;
        for width in [32, 64] {
            let mut game = scenario(player);
            for _ in 0..(6 * width) {
                put(&mut game, player.other(), "Forest", Zone::Battlefield);
            }
            for _ in 0..width {
                put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
            }
            if name == "Kefnet" {
                for _ in 0..7 {
                    put(&mut game, player, "Forest", Zone::Hand);
                }
            }
            pass_to_attackers(&mut game);

            Game::limit_next_legality_check(24 * game.state.objects.len());
            let menu = game.try_legal_actions().unwrap_or_else(|error| {
                panic!("{name} guard repeated whole-board work at width {width}: {error:?}");
            });
            assert_eq!(
                menu.iter()
                    .filter(|action| matches!(action, Action::Attack { .. }))
                    .count(),
                width,
                "{name} at width {width}",
            );
        }
    }
}

#[test]
fn untap_then_grow_keeps_creatures_that_were_present_before_the_untap() {
    const OWN_CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter {
        kinds: 1,
        relation: 0,
        nonland: false,
        tapped: None,
        without: Keywords::NONE,
        subtype: None,
        max_mana: u32::MAX,
    }];
    const UNTAP_AND_GROW: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::UntapPermanentGroup(OWN_CREATURES),
                Instruction::GrowPermanentGroup {
                    filters: OWN_CREATURES,
                    power: 1,
                    toughness: 1,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    const BASE: BaseStatSetter = BaseStatSetter {
        power: Some(2),
        toughness: Some(2),
        own_turn: false,
        condition: None,
    };
    const STUN_ANIMATION: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            base_stat_setter: Some(BASE),
            ..CardExtras::EMPTY
        },
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceCounterCreature {
                    own_turn: false,
                    kind: CounterKind::Stun,
                    minimum: 1,
                    form: SourceCreatureForm::ArtifactCreature,
                    subtypes: &[],
                    keywords: Keywords::NONE,
                },
                StaticAbilityFragment::BaseStatSetter(0, BASE),
            ],
        }],
        ..CardRules::EMPTY
    };

    let spell = Card::from_name("Inspired Charge").unwrap();
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &UNTAP_AND_GROW), (artifact, &STUN_ANIMATION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    let present = spawn(&mut game, player, artifact, Zone::Battlefield);
    let later = spawn(&mut game, player, artifact, Zone::Battlefield);
    let untapped = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );

    game.state.objects[present as usize].tapped = true;
    game.add_counter(present, CounterKind::Stun, 1);
    let before = game.object_ref(present);
    assert!(game.object_view(present).is_creature());
    assert_eq!(stats(&game, present), (2, 2));
    assert!(!game.object_view(later).is_creature());

    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_ref(present), before);
    assert!(game.object_view(present).tapped);
    assert_eq!(game.counter_count(present, CounterKind::Stun), 0);
    assert!(!game.object_view(present).is_creature());
    assert_eq!(stats(&game, untapped), (3, 3));
    assert_eq!(stats(&game, opponent), (2, 2));

    game.add_counter(present, CounterKind::Stun, 1);
    game.add_counter(later, CounterKind::Stun, 1);
    assert!(game.object_view(present).is_creature());
    assert!(game.object_view(later).is_creature());
    assert_eq!(stats(&game, later), (2, 2));
    assert_eq!(stats(&game, present), (3, 3));
}
