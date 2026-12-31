//! Exact spell-source prevention, live targeting rules, and simultaneous life totals.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn totals(game: &Game) -> [i128; 2] {
    [Player::P0, Player::P1].map(|player| game.state.players[player.index()].life)
}

#[test]
fn a_turn_shield_stops_each_hit_from_the_targeted_copy_and_expires_at_cleanup() {
    const HIT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            &[
                Instruction::SelectGroup(0),
                Instruction::damage(2),
                Instruction::SelectGroup(1),
                Instruction::damage(3),
                Instruction::ScheduleStep {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 0,
                    this_turn_only: false,
                },
                Instruction::ScheduleStep {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::Any,
                    ability: 0,
                    this_turn_only: false,
                },
            ],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        }],
        ..CardRules::EMPTY
    };
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::spell(INSTANT_OR_SORCERY))),
            &[Instruction::PreventDamageFromTargetSpellThisTurn],
        ),
        ..CardRules::EMPTY
    };
    let hit = Card::from_name("Shock").unwrap();
    let copy = Card::from_name("Consider").unwrap();
    let shield = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(hit, &HIT), (copy, &COPY), (shield, &SHIELD)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let hit = spawn(&mut game, player, hit, Zone::Hand);
    let copy = spawn(&mut game, player, copy, Zone::Hand);
    let shield = spawn(&mut game, player, shield, Zone::Hand);
    announce(
        &mut game,
        hit,
        &[Target::Player(player), Target::Player(enemy)],
    );
    let original = Target::Spell(hit);
    act(&mut game, Action::AnnounceCast { card: copy });
    act(&mut game, Action::ChooseTarget { target: original });
    pay(&mut game);
    passes(&mut game);
    let copied = game.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_ne!(
        copied.source.unwrap().object,
        game.state.stack[0].source.unwrap().object
    );
    let copy = Target::Stack(copied.id);
    for (protected, after_copy) in [(copy, [20, 20]), (original, [18, 17])] {
        let mut branch = game.clone();
        cast(&mut branch, shield, Some(protected));
        passes(&mut branch);
        passes(&mut branch);
        assert_eq!(totals(&branch), after_copy);
        settle(&mut branch);
        assert_eq!(totals(&branch), [18, 17]);

        branch.begin_step(Step::End);
        branch.give_priority();
        branch.prepare_triggers();
        while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut branch);
        assert_eq!(totals(&branch), [18, 16]);
        passes(&mut branch);
        assert_ne!(branch.state.active, player);
        while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut branch);
        assert_eq!(totals(&branch), [18, 14]);
    }
}

#[test]
fn a_spell_only_targeting_rule_tracks_live_control_and_rechecks_old_targets() {
    const DISPLAY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ProhibitOpponentSpellTargetsByColorThisTurn(
                colors::BLUE | colors::BLACK,
            )],
        ),
        ..CardRules::EMPTY
    };
    const TAP: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Tap(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let protection = Card::from_name("Opt").unwrap();
    let activator = Card::from_name("Walking Corpse").unwrap();
    let _rules = fixture_rules::activate(&[(protection, &DISPLAY), (activator, &TAP)]);
    let enemy = Player::P1;
    let protected = enemy.other();
    let mut game = scenario(enemy);
    let creature = put(&mut game, protected, "Grizzly Bears", Zone::Battlefield);
    let activator = spawn(&mut game, enemy, activator, Zone::Battlefield);
    let island = put(&mut game, enemy, "Island", Zone::Battlefield);
    let murder = put(&mut game, enemy, "Murder", Zone::Hand);
    let unsummon = put(&mut game, enemy, "Unsummon", Zone::Hand);
    let own_unsummon = put(&mut game, protected, "Unsummon", Zone::Hand);
    let protection = spawn(&mut game, protected, protection, Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    cast(&mut game, protection, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    let entrant = put(&mut game, protected, "Hill Giant", Zone::Battlefield);
    let mut cannot_target = game.clone();
    act(&mut cannot_target, Action::AnnounceCast { card: unsummon });
    for id in [creature, entrant] {
        reject(
            &mut cannot_target,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    let enemy_target = Action::ChooseTarget {
        target: Target::Card(activator),
    };
    check_partial_menu(&cannot_target, &enemy_target);

    let mut changes_control = game.clone();
    let incarnation = changes_control.object_ref(creature);
    changes_control.change_controller(incarnation, enemy);
    cast(&mut changes_control, unsummon, Some(Target::Card(creature)));
    settle(&mut changes_control);
    assert_eq!(changes_control.object_view(creature).zone, Zone::Hand);

    let mut own = game.clone();
    act(&mut own, Action::Pass);
    cast(&mut own, own_unsummon, Some(Target::Card(entrant)));
    settle(&mut own);
    assert_eq!(own.object_view(entrant).zone, Zone::Hand);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: activator,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(entrant),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(entrant).tapped);
    game.begin_step(Step::End);
    game.give_priority();
    passes(&mut game);
    if game.actor() != Some(enemy) {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(enemy));
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, unsummon, Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
}

const RESET: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::SetEachPlayersLifeToCount(
                CountFilter::controlled(CREATURE_KIND),
            )],
        )
    }],
    ..CardRules::EMPTY
};

fn activate_reset(game: &mut Game, shaman: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: shaman,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn a_life_reset_counts_each_current_board_and_both_zero_totals_draw() {
    let shaman = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(shaman, &RESET)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let shaman = spawn(&mut game, player, shaman, Zone::Battlefield);
    let support = put(&mut game, player, "Colossal Dreadmaw", Zone::Battlefield);
    let small = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let enemy_creature = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let bounce = put(&mut game, enemy, "Unsummon", Zone::Hand);
    activate_reset(&mut game, shaman);
    let mut both_zero = game.clone();
    for creature in [shaman, support, small, enemy_creature] {
        both_zero.move_object(creature, Zone::Exile);
    }
    settle(&mut both_zero);
    assert_eq!(totals(&both_zero), [0, 0]);
    assert_eq!(both_zero.outcome(), Some(Outcome::Draw));

    act(&mut game, Action::Pass);
    cast(&mut game, bounce, Some(Target::Card(shaman)));
    settle(&mut game);
    assert_eq!(game.object_view(shaman).zone, Zone::Hand);
    assert_eq!(totals(&game), [2, 1]);
}

#[test]
fn a_life_reset_applies_gain_prohibition_and_conversion_to_the_correct_player() {
    let shaman = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(shaman, &RESET)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].life = 1;
    let shaman = spawn(&mut game, player, shaman, Zone::Battlefield);
    put(&mut game, player, "Colossal Dreadmaw", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, enemy, "Llanowar Elves", Zone::Battlefield);
    put(&mut game, enemy, "Tainted Remedy", Zone::Battlefield);
    let mut prohibited = game.clone();
    put(
        &mut prohibited,
        enemy,
        "Rampaging Ferocidon",
        Zone::Battlefield,
    );
    activate_reset(&mut prohibited, shaman);
    settle(&mut prohibited);
    assert_eq!(totals(&prohibited), [1, 2]);
    assert_eq!(prohibited.outcome(), None);

    activate_reset(&mut game, shaman);
    settle(&mut game);
    assert_eq!(totals(&game), [-1, 1]);
    assert_eq!(game.outcome(), Some(Outcome::Winner(enemy)));
}
