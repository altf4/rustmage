//! Numerical dice, result tables, simultaneous triggers, and owned random replay.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU16;

const TWO_D20: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RollDice(DiceRollSpec {
            count: NonZeroU16::new(2).unwrap(),
            ..DiceRollSpec::D20
        })],
    ),
    ..CardRules::EMPTY
};

const EXTRA_DIE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RollExtraDieIgnoreLowest],
    }],
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouRolledDice,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfDieResult {
                minimum: 10,
                maximum: i64::MAX,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const NATURAL_TWENTY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::YouRolledNatural(20),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    }],
    ..CardRules::EMPTY
};

const NATURAL_NINE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouRolledNatural(9),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 9)],
    }],
    ..CardRules::EMPTY
};

const DECK_TABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RollDice(DiceRollSpec {
                subtract_hand_size: true,
                ..DiceRollSpec::D20
            }),
            Instruction::IfDieResult {
                minimum: i64::MIN,
                maximum: 0,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
    ),
    ..CardRules::EMPTY
};

const REPEAT_ROLL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::GainLife(PlayerSet::Controller, 1),
            Instruction::IfDieResult {
                minimum: 15,
                maximum: 20,
                skip: 1,
            },
            Instruction::MayRollAgain,
        ],
    ),
    ..CardRules::EMPTY
};

const CLASS_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::ClassLevelAtLeast(2),
            event: &TriggerCondition::YouRolledDice,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 7)],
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

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn resolve_roll(game: &mut Game, player: Player, seed: u64) {
    let spell = put(game, player, "Opt", Zone::Hand);
    announce(game, spell, &[]);
    game.state.rng = Rng(seed);
    pass_pair(game);
}

#[test]
fn simultaneous_dice_ignore_the_lowest_per_active_replacement_and_queue_per_group_or_face() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &TWO_D20),
        (named("Bear Cub"), &EXTRA_DIE),
        (named("Hill Giant"), &OBSERVER),
        (named("Grizzly Bears"), &NATURAL_NINE),
        (named("Shock"), &NATURAL_TWENTY),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        for _ in 0..2 {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        let suppressed = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let object = game.object_ref(suppressed);
        game.remove_abilities_exact(&[object], object, player, AnimationDuration::Permanent);
        put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let group = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(&mut game, other, "Hill Giant", Zone::Battlefield);
        put(&mut game, player, "Hill Giant", Zone::Graveyard);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let natural = put(&mut game, player, "Shock", Zone::Graveyard);
        let foreign = put(&mut game, other, "Shock", Zone::Graveyard);
        let private = put(&mut game, player, "Shock", Zone::Hand);
        let library = put(&mut game, player, "Shock", Zone::Library);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        assert!(game.observe(other).last_dice_roll.is_none());
        announce(&mut game, spell, &[]);
        game.state.rng = Rng(103); // 9, 20, 11, 20
        act(&mut game, Action::Pass);
        let snapshot = game.snapshot();
        let revision = game.revision();
        let pass = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(other, revision, pass).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        assert_eq!(
            indexed.apply_index(other, revision, pass),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let expected = DiceRollView {
            sequence: 1,
            player,
            sides: 20,
            kept: vec![20, 20],
            ignored: vec![9, 11],
            modifier: 0,
        };
        for seat in [player, other] {
            let view = game.observe(seat);
            assert_eq!(view.last_dice_roll, Some(expected.clone()));
            let mut sources = view
                .waiting_triggers
                .iter()
                .map(|trigger| {
                    assert_eq!(
                        trigger.dice_event.as_deref(),
                        Some(&DiceTriggerView {
                            sequence: 1,
                            player,
                            result: 20,
                        })
                    );
                    trigger.source.as_ref().unwrap().object.card
                })
                .collect::<Vec<_>>();
            sources.sort_unstable();
            assert_eq!(sources, [group, natural, natural]);
            assert!(!view.objects.iter().any(|row| row.id == library));
            if seat == other {
                assert!(!view.objects.iter().any(|row| row.id == private));
            }
        }
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[other.index()].life, 20);
        assert_eq!(game.object_view(natural).zone, Zone::Hand);
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    }
}

#[test]
fn signed_modifiers_route_each_table_boundary_and_keep_natural_twenty_independent() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &DECK_TABLE),
        (named("Hill Giant"), &OBSERVER),
        (named("Shock"), &NATURAL_TWENTY),
    ]);
    for player in [Player::P0, Player::P1] {
        for (hand, modified, table_gain, observer_gain) in [
            (23, -3, 1, 0),
            (20, 0, 1, 0),
            (19, 1, 2, 0),
            (11, 9, 2, 0),
            (10, 10, 3, 1),
            (1, 19, 3, 1),
            (0, 20, 4, 1),
        ] {
            let mut game = scenario(player);
            let critical = put(&mut game, player, "Shock", Zone::Graveyard);
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
            for _ in 0..hand {
                put(&mut game, player, "Forest", Zone::Hand);
            }
            resolve_roll(&mut game, player, 17); // natural 20
            assert_eq!(game.state.players[player.index()].life, 20 + table_gain);
            let view = game.observe(player.other());
            let roll = view.last_dice_roll.unwrap();
            assert_eq!(
                (roll.kept, roll.ignored, roll.modifier),
                (vec![20], vec![], -i64::from(hand))
            );
            assert_eq!(view.waiting_triggers.len(), 2);
            assert!(
                view.waiting_triggers
                    .iter()
                    .all(|item| item.dice_event.as_ref().unwrap().result == modified)
            );
            order_triggers(&mut game);
            settle(&mut game);
            assert_eq!(
                game.state.players[player.index()].life,
                20 + table_gain + observer_gain
            );
            assert_eq!(game.object_view(critical).zone, Zone::Hand);
        }
    }
}

#[test]
fn optional_repeats_hold_priority_and_old_triggers_read_their_own_roll_after_restore() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &REPEAT_ROLL),
        (named("Hill Giant"), &OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        resolve_roll(&mut game, player, 0); // 16 then 1
        assert_eq!(game.state.players[player.index()].life, 21);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.observe(player.other()).last_dice_roll.unwrap().kept,
            [16]
        );
        assert_eq!(game.actor(), Some(player));
        assert_eq!(
            game.legal_actions(),
            [
                Action::Concede,
                Action::ChooseOptional { accept: true },
                Action::ChooseOptional { accept: false },
            ]
        );
        reject(&mut game, Action::Pass);
        let offer = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::ChooseOptional { accept: true })
            .unwrap();
        let mut indexed = game.clone();
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.observe(player).last_dice_roll.unwrap().sequence, 1);
        assert_eq!(declined.state.players[player.index()].life, 22);

        act(&mut game, Action::ChooseOptional { accept: true });
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&offer).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, Action::ChooseOptional { accept: true });
        assert_eq!(game.snapshot(), indexed.snapshot());
        drop(indexed);
        let seen = game.observe(player.other());
        assert_eq!(
            seen.last_dice_roll.unwrap(),
            DiceRollView {
                sequence: 2,
                player,
                sides: 20,
                kept: vec![1],
                ignored: vec![],
                modifier: 0,
            }
        );
        let events = seen
            .waiting_triggers
            .iter()
            .map(|item| {
                let event = item.dice_event.as_ref().unwrap();
                (event.sequence, event.result)
            })
            .collect::<Vec<_>>();
        assert_eq!(events, [(1, 16), (2, 1)]);
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
    }
}

#[test]
fn class_level_trigger_latches_at_the_roll_even_when_the_class_leaves() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &TWO_D20),
        (named("Hunter's Talent"), &CLASS_OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        for level in [1, 2] {
            let mut game = scenario(player);
            let class = put(&mut game, player, "Hunter's Talent", Zone::Battlefield);
            game.state.objects[class as usize].class_level = level;
            resolve_roll(&mut game, player, 3);
            assert_eq!(game.state.stack.len(), usize::from(level == 2));
            game.move_object(class, Zone::Exile);
            settle(&mut game);
            assert_eq!(
                game.state.players[player.index()].life,
                if level == 2 { 27 } else { 20 }
            );
        }
    }
}
