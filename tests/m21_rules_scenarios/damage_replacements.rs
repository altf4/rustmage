//! Controller damage prevention and turn-duration subtype shields.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const INCARNATION_PREVENTION: ReplacementSpec =
    ReplacementSpec::PreventControllerDamageWithCounterPerSource(CounterKind::Incarnation);
const INCARNATION_ENCHANTMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            INCARNATION_PREVENTION,
        )],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::StateCounterAtLeast {
                kind: CounterKind::Incarnation,
                minimum: 9,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::Controller)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[INCARNATION_PREVENTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PREVENT_PLAYER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventPlayerDamageThisTurn],
    ),
    ..CardRules::EMPTY
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::TriggeredAbility { relation: -1 }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const DOG_SHIELD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventCombatDamageToControlledSubtypeThisTurn(
            "Dog",
        )],
    }],
    ..CardRules::EMPTY
};
const OTHER_DOG: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn damage(
    source: DamageSource,
    target: Target,
    amount: i128,
    combat: bool,
    preventable: bool,
) -> DamageEvent {
    DamageEvent {
        source,
        target,
        amount,
        combat,
        preventable,
    }
}

fn send_damage(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    game.advance_replacements(true);
}

fn start_attacks(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn incarnation_prevention_counts_exact_sources_across_simultaneous_fragments() {
    let _rules = fixture_rules::activate(&[(named("Banishing Light"), &INCARNATION_ENCHANTMENT)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        let enchantment = put(&mut game, player, "Banishing Light", Zone::Battlefield);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let first_incarnation = game.damage_source(creature);
        game.move_object(creature, Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        let second_incarnation = game.damage_source(creature);
        assert_ne!(first_incarnation.reference, second_incarnation.reference);
        let other = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let other_source = game.damage_source(other);
        let target = Target::Player(player);
        send_damage(
            &mut game,
            &[
                damage(first_incarnation, target, 4, false, true),
                damage(first_incarnation, target, 1, false, false),
                damage(second_incarnation, target, 2, false, true),
                damage(other_source, target, 8, false, true),
                damage(other_source, Target::Player(opponent), 2, false, true),
            ],
        );
        assert_eq!(game.counter_count(enchantment, CounterKind::Incarnation), 3);
        assert_eq!(game.counter_count(enchantment, CounterKind::PlusOne), 0);
        assert_eq!(game.state.players[player.index()].life, 19);
        assert_eq!(game.state.players[opponent.index()].life, 18);
        send_damage(
            &mut game,
            &[damage(second_incarnation, target, 5, false, true)],
        );
        assert_eq!(game.counter_count(enchantment, CounterKind::Incarnation), 4);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}

#[test]
fn incarnation_receipts_survive_replacement_choices_and_raw_index_restore() {
    let _rules = fixture_rules::activate(&[
        (named("Banishing Light"), &INCARNATION_ENCHANTMENT),
        (named("Opt"), &PREVENT_PLAYER),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut root = scenario(player);
    let enchantment = put(&mut root, player, "Banishing Light", Zone::Battlefield);
    let spell = put(&mut root, player, "Opt", Zone::Hand);
    cast(&mut root, spell, None);
    settle(&mut root);
    let first = put(&mut root, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut root, opponent, "Bear Cub", Zone::Battlefield);
    let first_source = root.damage_source(first);
    let second_source = root.damage_source(second);
    send_damage(
        &mut root,
        &[
            damage(first_source, Target::Player(player), 3, true, true),
            damage(second_source, Target::Player(player), 2, true, true),
        ],
    );
    assert!(matches!(root.state.pending, Pending::Replacement { .. }));
    assert_eq!(root.actor(), Some(player));
    let printed = Action::ChooseReplacement {
        source: root.object_ref(enchantment),
        ability: 0,
    };
    let shield = Action::ChooseDamagePrevention {
        // The shield binds the resolved spell's former stack incarnation.
        source: root.observe(player).player_damage_shields[0].source,
        prevention: DamagePreventionKind::ThisTurn,
    };
    let index = root
        .legal_actions()
        .iter()
        .position(|a| *a == printed)
        .unwrap();
    let snapshot = root.snapshot();
    let mut indexed = root.clone();
    assert_eq!(
        root.apply(opponent, printed.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(root.snapshot(), snapshot);
    indexed.apply_index(player, root.revision(), index).unwrap();
    act(&mut root, printed.clone());
    assert_eq!(root.snapshot(), indexed.snapshot());
    let observed = root.observe(opponent).replacement_choice.unwrap();
    assert_eq!(observed.damage_source_counters.len(), 1);
    assert_eq!(
        observed.damage_source_counters[0].damage_source,
        first_source.reference
    );
    assert!(observed.damage_counters.is_empty());
    act(&mut root, printed);
    assert_eq!(root.counter_count(enchantment, CounterKind::Incarnation), 2);
    assert_eq!(root.state.players[player.index()].life, 20);

    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, shield.clone());
    act(&mut indexed, shield);
    assert_eq!(
        indexed.counter_count(enchantment, CounterKind::Incarnation),
        0
    );
    assert_eq!(indexed.state.players[player.index()].life, 20);
}

fn state_trigger(game: &Game, source: CardId) -> u64 {
    let mut matching = game.state.stack.iter().filter(|item| {
        item.kind == (StackKind::TriggeredAbility { ability: 0 })
            && item.source.is_some_and(|s| s.id == source)
    });
    let id = matching.next().expect("incarnation threshold triggered").id;
    assert!(matching.next().is_none());
    id
}

#[test]
fn simultaneous_combat_crosses_threshold_and_countered_state_trigger_requeues() {
    let _rules = fixture_rules::activate(&[
        (named("Banishing Light"), &INCARNATION_ENCHANTMENT),
        (named("Negate"), &COUNTER_ABILITY),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let enchantment = put(&mut game, defender, "Banishing Light", Zone::Battlefield);
    game.add_counter(enchantment, CounterKind::Incarnation, 8);
    let first = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    start_attacks(&mut game, &[first, second]);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..8 {
        if game.counter_count(enchantment, CounterKind::Incarnation) == 10 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(
        game.counter_count(enchantment, CounterKind::Incarnation),
        10
    );
    assert_eq!(game.state.players[defender.index()].life, 20);
    let trigger = state_trigger(&game, enchantment);
    let counter = put(&mut game, attacker, "Negate", Zone::Hand);
    assert_eq!(game.actor(), Some(attacker));
    game.state.players[attacker.index()].mana[1] = 2;
    cast(&mut game, counter, Some(Target::Stack(trigger)));
    pass_pair(&mut game);
    assert_ne!(state_trigger(&game, enchantment), trigger);

    let mut changed_control = game.clone();
    let exact = changed_control.object_ref(enchantment);
    changed_control.change_controller(exact, attacker);
    settle(&mut changed_control);
    assert_eq!(changed_control.outcome(), Some(Outcome::Winner(defender)));

    game.pay_counters(enchantment, &Counters::of(CounterKind::Incarnation, 10));
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Exile);
    assert_eq!(game.outcome(), Some(Outcome::Winner(attacker)));
}

#[test]
fn attack_shield_follows_current_dogs_without_a_live_provider_until_cleanup() {
    let _rules = fixture_rules::activate(&[
        (named("Spirited Companion"), &DOG_SHIELD),
        (named("Mischievous Pup"), &OTHER_DOG),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let leader = put(&mut game, player, "Spirited Companion", Zone::Battlefield);
    let opponent_creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    start_attacks(&mut game, &[leader]);
    settle(&mut game);
    assert!(matches!(
        game.observe(player).creature_damage_shields.as_slice(),
        [CreatureDamageShieldView {
            scope: CreatureDamageShieldScope::CombatToControlledSubtype("Dog"),
            ..
        }]
    ));
    let source = game.damage_source(opponent_creature);
    send_damage(
        &mut game,
        &[damage(source, Target::Card(leader), 2, true, true)],
    );
    assert_eq!(game.object_view(leader).damage, 0);

    game.move_object(leader, Zone::Graveyard);
    let late = put(&mut game, player, "Mischievous Pup", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Mischievous Pup", Zone::Battlefield);
    let lost = put(&mut game, player, "Mischievous Pup", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player);
    game.change_controller(game.object_ref(lost), opponent);
    send_damage(
        &mut game,
        &[
            damage(source, Target::Card(late), 2, true, true),
            damage(source, Target::Card(late), 1, false, true),
            damage(source, Target::Card(stolen), 2, true, true),
            damage(source, Target::Card(stolen), 1, true, false),
            damage(source, Target::Card(lost), 1, true, true),
            damage(source, Target::Card(bear), 1, true, true),
        ],
    );
    for id in [late, stolen, lost, bear] {
        assert_eq!(game.object_view(id).damage, 1);
    }

    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert!(game.observe(player).creature_damage_shields.is_empty());
    send_damage(
        &mut game,
        &[damage(source, Target::Card(late), 1, true, true)],
    );
    assert_eq!(game.object_view(late).damage, 1);
}
