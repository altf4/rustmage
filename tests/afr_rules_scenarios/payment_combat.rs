use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GREEN_TWO: Mana = [0, 0, 0, 0, 2, 0];

const COLORLESS_POWER: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::ControlledColorlessCreatures,
                multiplier: 1,
                offset: 0,
            }),
            toughness: None,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn colorless_creature_power_counts_the_source_only_when_it_qualifies() {
    let creature = Card::from_name("Ornithopter").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &COLORLESS_POWER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, creature, Zone::Hand);
    put(&mut game, player, "Manalith", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Phyrexian Walker",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, source).0, 0);
    put(&mut game, player, "Phyrexian Walker", Zone::Battlefield);
    assert_eq!(stats(&game, source).0, 1);
    game.move_object(source, Zone::Battlefield);
    assert_eq!(stats(&game, source).0, 2);

    let color = put(&mut game, player, "Cerulean Wisps", Zone::Hand);
    cast(&mut game, color, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(stats(&game, source).0, 1);
    game.finish_cleanup();
    assert_eq!(stats(&game, source).0, 2);
}

const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    sorcery: false,
    exhaust: false,
    once_per_turn: false,
};
const TREASURE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN_TWO))],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana],
    }],
    ..CardRules::EMPTY
};

const ODD_MANA_VALUES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentSpellsMustHaveOddManaValue],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentBlockersMustHaveOddManaValue],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn opposing_mana_value_restrictions_cover_fixed_casts_and_alternating_x_choices() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ODD_MANA_VALUES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(
            &mut game,
            player.other(),
            Card::HillGiant,
            Zone::Battlefield,
        );
        game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
        let even = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let odd = put(&mut game, player, "Centaur Courser", Zone::Hand);
        let zero = put(&mut game, player, "Ornithopter", Zone::Hand);
        let variable = put(&mut game, player, "Stonecoil Serpent", Zone::Hand);
        let announce = |card| Action::AnnounceCast { card };
        reject(&mut game, announce(even));
        reject(&mut game, announce(zero));
        let mut free = game.clone();
        free.move_object(provider, Zone::Graveyard);
        assert!(free.legal_actions().contains(&announce(even)));
        assert!(free.legal_actions().contains(&announce(zero)));
        let mut fixed = game.clone();
        cast(&mut fixed, odd, None);
        settle(&mut fixed);
        assert!(fixed.on_battlefield(odd));

        act(&mut game, announce(variable));
        let choice = game.x_choice().unwrap();
        assert!(choice.intervals.is_empty());
        assert_eq!(choice.alternating.len(), 1);
        assert_eq!(choice.alternating[0].minimum, 1);
        assert_eq!(choice.alternating[0].maximum, 3);
        for value in [0, 2, 4] {
            reject(&mut game, Action::ChooseX { value });
        }
        let mut one = game.clone();
        act(&mut one, Action::ChooseX { value: 1 });
        pay(&mut one);
        settle(&mut one);
        assert_eq!(one.counter_count(variable, CounterKind::PlusOne), 1);
        act(&mut game, Action::ChooseX { value: 3 });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(variable, CounterKind::PlusOne), 3);
    }
}

#[test]
fn opposing_mana_value_restrictions_use_each_blockers_live_battlefield_value() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ODD_MANA_VALUES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let even = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let odd = put(
        &mut game,
        player.other(),
        "Centaur Courser",
        Zone::Battlefield,
    );
    let zero = put(&mut game, player.other(), "Ornithopter", Zone::Battlefield);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let block = |blocker| Action::Block { blocker, attacker };
    reject(&mut game, block(even));
    reject(&mut game, block(zero));

    let mut free = game.clone();
    free.move_object(provider, Zone::Graveyard);
    assert!(free.legal_actions().contains(&block(even)));
    assert!(free.legal_actions().contains(&block(zero)));
    act(&mut game, block(odd));
    assert!(
        game.state
            .selected_blocks
            .iter()
            .any(|&(b, a)| b == odd && a == attacker)
    );
}
const ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::TreasureManaSpent(&TriggerCondition::SelfEnters),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::TreasureManaSpent,
        )],
    }],
    ..CardRules::EMPTY
};

fn produce_treasure_mana(game: &mut Game, player: Player) {
    let source = put(game, player, "Buried Treasure", Zone::Battlefield);
    choose(
        game,
        |action| matches!(action, Action::ActivateMana { card, production: GREEN_TWO, .. } if *card == source),
    );
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn selected_units_from_one_treasure_follow_the_cast_and_exact_entry() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Buried Treasure").unwrap(), &TREASURE),
        (Card::HillGiant, &PROVIDER),
        (Card::GrizzlyBears, &ENTRANT),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        for controller in [player, player.other()] {
            put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        }
        let bears = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        game.state.players[player.index()].mana = GREEN_TWO;
        produce_treasure_mana(&mut game, player);
        act(
            &mut game,
            Action::Cast {
                card: bears,
                target: None,
                payment: GREEN_TWO,
            },
        );
        assert_eq!(game.state.pending, Pending::ManaLotSpend { player });
        reject(&mut game, Action::ChooseManaLotSpend { amount: 3 });
        let checkpoint = game.snapshot();
        for units in 0..=2 {
            game.restore(&checkpoint).unwrap();
            let mut indexed = game.clone();
            let action = Action::ChooseManaLotSpend { amount: units };
            let index = indexed
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            let cast = game.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(cast.treasure_mana_units, u64::from(units));
            assert_eq!(cast.treasure_mana_spent, units != 0);
            assert_eq!(cast.payment, GREEN_TWO);
            pass_pair(&mut game);
            assert_eq!(
                game.counter_count(bears, CounterKind::PlusOne),
                u64::from(units)
            );
            assert_eq!(game.state.stack.len(), usize::from(units != 0));
            if units > 0 {
                let event = game
                    .state
                    .stack
                    .last()
                    .unwrap()
                    .cast_event
                    .as_ref()
                    .unwrap();
                assert_eq!(event.treasure_mana_units, u64::from(units));
            }
            settle(&mut game);
            assert_eq!(
                game.state.players[player.index()].life,
                20 + i128::from(units)
            );
            game.move_object(bears, Zone::Exile);
            game.move_object(bears, Zone::Battlefield);
            assert_eq!(game.counter_count(bears, CounterKind::PlusOne), 0);
            assert!(game.state.stack.is_empty() && game.state.pending_triggers.is_empty());
        }
    }
}

#[test]
fn copied_permanent_keeps_chosen_x_and_only_the_original_receives_treasure_counters() {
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
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Buried Treasure").unwrap(), &TREASURE),
        (Card::HillGiant, &PROVIDER),
        (Card::from_name("Opt").unwrap(), &COPY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Pterafractyl", Zone::Hand);
    let copier = put(&mut game, player, "Opt", Zone::Hand);
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 0];
    produce_treasure_mana(&mut game, player);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 2, 0],
        },
    );
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .treasure_mana_units,
        2
    );
    cast(&mut game, copier, Some(Target::Spell(original)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.x, Some(1));
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    assert_eq!(copy.cast.unwrap().treasure_mana_units, 0);
    assert!(!copy.cast.unwrap().treasure_mana_spent);
    settle(&mut game);
    let token = game
        .state
        .objects
        .iter()
        .position(|obj| obj.is_token() && obj.card == Card::from_name("Pterafractyl").unwrap())
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(original, CounterKind::PlusOne), 3);
}

#[test]
fn paid_growth_applies_to_the_first_creature_before_it_deals_damage() {
    const SPOILS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::TreasureManaSpent,
                    power: 1,
                    toughness: 0,
                },
                Instruction::power_damage(&[0], 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    const DEFENDER: CardRules = CardRules {
        effect: Effect::Creature(6, 6),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Buried Treasure").unwrap(), &TREASURE),
        (Card::from_name("Clear Shot").unwrap(), &SPOILS),
        (Card::HillGiant, &DEFENDER),
    ]);
    let player = Player::P1;
    for units in [0, 2] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, player, "Clear Shot", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 3 - units, 0];
        if units > 0 {
            produce_treasure_mana(&mut game, player);
        }
        announce(
            &mut game,
            spell,
            &[Target::Card(first), Target::Card(second)],
        );
        settle(&mut game);
        assert_eq!(stats(&game, first), (2 + i128::from(units), 2));
        assert_eq!(stats(&game, second), (6, 6));
        assert_eq!(game.object_view(second).damage, 2 + i128::from(units));
    }
}

#[test]
fn activated_ability_spends_treasure_and_the_copy_uses_zero_units() {
    const ACTIVATOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::TreasureManaSpent,
            )],
            ..ABILITY
        }],
        ..CardRules::EMPTY
    };
    const COPY_ABILITY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
            &[Instruction::COPY_TARGET_ABILITY],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Buried Treasure").unwrap(), &TREASURE),
        (Card::GrizzlyBears, &ACTIVATOR),
        (Card::from_name("Opt").unwrap(), &COPY_ABILITY),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let copier = put(&mut game, player, "Opt", Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    produce_treasure_mana(&mut game, player);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::PayCosts { payment: GREEN_TWO });
    let id = game.state.stack.last().unwrap().id;
    cast(&mut game, copier, Some(Target::Stack(id)));
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}

const PACK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

fn reach_attackers(game: &mut Game) {
    for _ in 0..96 {
        match game.state.pending {
            Pending::Attackers => return,
            Pending::Priority => act(game, Action::Pass),
            Pending::Blockers => act(game, Action::FinishBlockers),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            _ => panic!(
                "unexpected decision before declaring attackers: {:?}",
                game.state.pending
            ),
        }
    }
    panic!("declare attackers step not reached");
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn pack_tactics_uses_declared_sources_and_signed_total_power_at_attack_time() {
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(-1, 2),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PACK),
        (Card::from_name("Savannah Lions").unwrap(), &NEGATIVE),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let pack = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mate = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let third = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let negative = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    reach_attackers(&mut game);
    let checkpoint = game.snapshot();
    for attackers in [&[mate, third][..], &[pack, mate, negative], &[pack]] {
        game.restore(&checkpoint).unwrap();
        declare(&mut game, attackers);
        assert!(game.state.stack.is_empty());
    }
    game.restore(&checkpoint).unwrap();
    declare(&mut game, &[pack, mate]);
    assert_eq!(game.state.stack.len(), 1);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(mate)));
    settle(&mut game);
    assert_eq!(game.object_view(mate).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn pack_tactics_and_turn_counts_work_with_or_without_a_subtype_guard_at_declaration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PACK)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let pack = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let pirate = put(&mut root, player, "Fanatical Firebrand", Zone::Battlefield);
    let swashbuckler = put(&mut root, player, "Fearless Swashbuckler", Zone::Hand);
    reach_attackers(&mut root);

    for present_at_declaration in [false, true] {
        let mut game = root.clone();
        if present_at_declaration {
            game.move_object(swashbuckler, Zone::Battlefield);
        }
        declare(&mut game, &[pack, giant, pirate]);
        if !present_at_declaration {
            game.move_object(swashbuckler, Zone::Battlefield);
        }
        let observer = game.object_ref(swashbuckler);
        assert_eq!(
            game.step_guard(
                StepGuard::DeclaredAttackSubtypesAll(&["Pirate"]),
                player,
                observer,
                false
            ),
            present_at_declaration
        );
        // Firebrand was a Goblin Pirate, but Swashbuckler only requested Pirate and Vehicle.
        assert!(!game.step_guard(
            StepGuard::DeclaredAttackSubtypesAll(&["Pirate", "Goblin"]),
            player,
            observer,
            false
        ));
        assert_eq!(game.declared_subtype_attackers(player, "Goblin"), 1);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(
            game.state.stack[0].source().unwrap().object,
            game.object_ref(pack)
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

#[test]
fn the_same_pack_tactics_creature_can_trigger_again_in_an_extra_combat() {
    const EXTRA: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PACK), (Card::Divination, &EXTRA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let pack = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let next = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let extra = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, extra, None);
    settle(&mut game);
    for (mate, life) in [(first, 21), (next, 22)] {
        reach_attackers(&mut game);
        assert_eq!(game.state.turn, 3);
        declare(&mut game, &[pack, mate]);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, life);
    }
}
