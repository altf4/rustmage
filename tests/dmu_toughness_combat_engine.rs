//! A resolving rule assigns combat damage using exact recipients' toughness.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use support::*;

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
        })),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::TargetsAttackWithoutDefenderThisTurn,
            Instruction::TargetsAssignCombatDamageByToughness,
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(7, 3),
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};

const BLANK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

fn activation(source: CardId) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_activation(game: &mut Game, card: CardId) {
    act(game, target(card));
    resolve_activation(game);
}

fn resolve_activation(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    settle(game);
}

fn assigned(game: &Game, card: CardId) -> i128 {
    game.combat_assignment_amount(card, game.keywords(card))
}

#[test]
fn paid_combat_rule_uses_toughness_even_when_power_is_greater() {
    let wall = Card::from_name("Aegis Turtle").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER), (wall, &DEFENDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let other = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    game.state.objects[attacker as usize].summoning_sick = true;
    assert!(!game.can_declare_attacker(player, attacker));

    game.state.step = Step::BeginCombat;
    reject(&mut game, activation(source));
    game.state.step = Step::Main1;
    act(&mut game, activation(source));
    reject(&mut game, target(source));
    let root = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == target(attacker))
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    resolve_activation(&mut indexed);
    finish_activation(&mut game, attacker);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&root).unwrap();
    finish_activation(&mut indexed, other);
    assert_eq!(assigned(&indexed, attacker), 7);
    assert_eq!(assigned(&indexed, other), 3);

    assert_eq!(stats(&game, attacker), (7, 3));
    assert_eq!(assigned(&game, attacker), 3);
    assert_eq!(assigned(&game, other), 7);
    assert!(game.keywords(attacker).contains(Keywords::DEFENDER));
    assert!(game.keywords(attacker).contains(Keywords::HASTE));
    assert!(game.can_declare_attacker(player, attacker));
    assert!(!game.can_declare_attacker(player, other));

    let life = game.state.players[player.other().index()].life;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..20 {
        if game.state.players[player.other().index()].life != life {
            break;
        }
        match game.state.pending {
            Pending::Blockers => act(&mut game, Action::FinishBlockers),
            Pending::Priority => act(&mut game, Action::Pass),
            ref pending => panic!("unexpected combat choice: {pending:?}"),
        }
    }
    assert_eq!(game.state.players[player.other().index()].life, life - 3);
}

#[test]
fn assignment_rule_follows_the_target_until_cleanup_and_survives_ability_loss() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PROVIDER),
        (Card::from_name("Aegis Turtle").unwrap(), &DEFENDER),
        (Card::from_name("Opt").unwrap(), &BLANK),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let wall = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);
    let second = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    act(&mut game, activation(source));
    finish_activation(&mut game, wall);
    act(&mut game, activation(source));
    finish_activation(&mut game, second);

    let reference = game.object_ref(wall);
    game.change_controller(reference, player);
    let blank = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, blank, Some(Target::Card(wall)));
    settle(&mut game);
    assert!(!game.keywords(wall).contains(Keywords::HASTE));
    assert!(!game.keywords(wall).contains(Keywords::DEFENDER));
    assert_eq!(assigned(&game, wall), 3);

    game.move_object(source, Zone::Graveyard);
    assert_eq!(assigned(&game, second), 3);
    game.move_object(wall, Zone::Hand);
    game.move_object(wall, Zone::Battlefield);
    assert_ne!(game.object_ref(wall), reference);
    assert_eq!(assigned(&game, wall), 7);
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));

    game.state.step = Step::Cleanup;
    game.finish_cleanup();
    assert_eq!(assigned(&game, second), 7);
    assert!(!game.keywords(second).contains(Keywords::HASTE));
    assert!(!game.can_declare_attacker(player, second));
}
