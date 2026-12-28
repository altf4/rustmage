//! Amonkhet combat declarations, restrictions, and exact histories.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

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
        fragments: &[StaticAbilityFragment::FlyingCombatRestriction],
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
    for width in [128, 256] {
        let mut game = scenario(player);
        for _ in 0..width {
            put(
                &mut game,
                player.other(),
                "Damping Sphere",
                Zone::Battlefield,
            );
            put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        }
        spawn(&mut game, player.other(), fixture, Zone::Battlefield);
        let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        let battle = game.object_ref(battle);
        game.add_counter(battle.card, CounterKind::Defense, 8);
        game.set_battle_protector(battle, player.other());
        pass_to_attackers(&mut game);

        Game::limit_next_legality_check(75 * game.state.objects.len());
        let menu = game
            .try_legal_actions()
            .expect("one shared provider scan per combat menu");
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
