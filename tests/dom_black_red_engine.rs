//! Shared Dominaria black and red rules.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const LOSS_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGame],
    }],
    ..CardRules::EMPTY
};

const BOTH_RESTRICTIONS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGameAndOpponentsCantWin],
    }],
    ..LOSS_PROTECTION
};

const WINNING_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::WinGame]),
    ..CardRules::EMPTY
};

#[test]
fn loss_protection_allows_an_opponents_direct_win() {
    let both = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LOSS_PROTECTION),
        (both, &BOTH_RESTRICTIONS),
        (Card::Shock, &WINNING_SPELL),
    ]);
    for winner in [Player::P0, Player::P1] {
        for (provider, permits_win) in [(Card::HillGiant, true), (both, false)] {
            let protected = winner.other();
            let mut game = scenario(winner);
            spawn(&mut game, protected, provider, Zone::Battlefield);
            game.state.players[protected.index()].life = 0;
            game.state_based_actions();
            assert_eq!(game.outcome(), None);
            let spell = spawn(&mut game, winner, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
            assert_eq!(
                game.outcome(),
                permits_win.then_some(Outcome::Winner(winner))
            );
        }
    }
}

#[test]
fn loss_protection_applies_to_the_live_controller_and_actual_loss_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LOSS_PROTECTION)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);

    assert_eq!(game.allowed_game_losses([true, true]), [true, false],);

    let mut changed_control = game.clone();
    changed_control.change_controller(changed_control.object_ref(source), opponent);
    assert_eq!(
        changed_control.allowed_game_losses([true, true]),
        [false, true],
    );

    game.state.players[player.index()].poison_counters = 10;
    game.state_based_actions();
    assert_eq!(game.outcome(), None);
    game.move_object(source, Zone::Exile);
    game.state_based_actions();
    assert_eq!(game.outcome(), Some(Outcome::Winner(opponent)));
}

const MASTERY: CardRules = CardRules {
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileOwnCardsOrControlledPermanentsRepeated(
                AmountValue::LifeEventAmount,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::Controller)],
        },
    ],
    ..LOSS_PROTECTION
};

#[test]
fn mandatory_mixed_exile_moves_each_pick_and_keeps_unpicked_hands_private() {
    const LOSS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseLife(PlayerSet::Controller, 3)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MASTERY), (Card::Shock, &LOSS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let mastery = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let permanent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(permanent), player);
        let own_hand = put(&mut game, player, "Island", Zone::Hand);
        let hidden = put(&mut game, opponent, "Forest", Zone::Hand);
        let foreign_graveyard = put(&mut game, opponent, "Mountain", Zone::Graveyard);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let references = [permanent, own_hand, spell].map(|id| game.object_ref(id));

        cast(&mut game, spell, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.players[player.index()].life, 17);
        // The spell incarnation observed before casting must stay invalid.
        reject(
            &mut game,
            Action::ChooseEffectObject {
                object: references[2],
            },
        );
        reject(&mut game, Action::DeclineEffectPayment);
        for id in [hidden, foreign_graveyard] {
            let object = game.object_ref(id);
            reject(&mut game, Action::ChooseEffectObject { object });
        }
        let own = game.observe(player).effect_choice.unwrap();
        let other = game.observe(opponent).effect_choice.unwrap();
        assert_eq!(own.amount, 3);
        assert!(own.candidates.contains(&references[1]));
        assert!(!other.candidates.contains(&references[1]));
        assert!(other.candidates.contains(&references[0]));
        assert!(other.candidates.contains(&game.object_ref(spell)));

        let mut doomed = game.clone();
        for id in [own_hand, spell, mastery] {
            let object = doomed.object_ref(id);
            act(&mut doomed, Action::ChooseEffectObject { object });
        }
        settle(&mut doomed);
        assert_eq!(doomed.outcome(), Some(Outcome::Winner(opponent)));

        for id in [permanent, own_hand, spell] {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseEffectObject { object });
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(mastery).zone, Zone::Battlefield);
        assert_eq!(game.object_view(foreign_graveyard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(hidden).zone, Zone::Hand);
        assert_eq!(game.outcome(), None);
    }
}

#[test]
fn mandatory_mixed_exile_stops_at_exhaustion_even_for_a_large_life_loss() {
    const LOSS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseLife(PlayerSet::Controller, u16::MAX)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MASTERY), (Card::Shock, &LOSS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let mastery = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    for id in [mastery, spell] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.outcome(), Some(Outcome::Winner(player.other())));
}

const PRIVATE_SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 2,
            destination: SearchDestination::ControllerChosenHandRestGraveyard,
            tapped: false,
            reveal: false,
        })],
    ),
    ..CardRules::EMPTY
};

const SEARCH_OBSERVER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LibrarySearched {
            relation: CastRelation::You,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..LOSS_PROTECTION
};

#[test]
fn private_search_split_replays_each_assignment_and_shuffles_once() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &PRIVATE_SPLIT),
        (Card::HillGiant, &SEARCH_OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let a = put(&mut game, player, "Mountain", Zone::Library);
        let b = put(&mut game, player, "Island", Zone::Library);
        let untouched = game.state.players[player.index()].library[0];
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        reject(&mut game, Action::FinishSearch);
        act(&mut game, Action::ChooseSearch { card: a });
        reject(&mut game, Action::FinishSearch);
        act(&mut game, Action::ChooseSearch { card: b });
        act(&mut game, Action::FinishSearch);

        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.players[player.index()].life, 20);
        let exact = [game.object_ref(a), game.object_ref(b)];
        let own = game.observe(player).search_distribution.unwrap();
        assert_eq!(own.hand_count, Some(1));
        assert_eq!(own.graveyard_count, Some(1));
        assert_eq!(
            own.candidates
                .iter()
                .map(|o| o.reference)
                .collect::<Vec<_>>(),
            exact
        );
        let other = game.observe(opponent);
        assert!(other.search_distribution.is_none());
        assert!(other.search_choice.is_none());
        assert!(other.zone_reveals.is_empty());

        let unrelated = game.object_ref(untouched);
        reject(&mut game, Action::ChooseSearchHand { object: unrelated });
        reject(&mut game, Action::FinishSearch);
        let root = game.snapshot();
        let mut expected: Vec<_> = game.state.players[player.index()]
            .library
            .iter()
            .copied()
            .filter(|id| ![a, b].contains(id))
            .collect();
        let mut expected_rng = game.state.rng;
        expected_rng.shuffle(&mut expected);
        for (index, object) in exact.into_iter().enumerate() {
            let action = Action::ChooseSearchHand { object };
            let action_index = game
                .legal_actions()
                .iter()
                .position(|a| a == &action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(player, game.revision(), action_index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());

            settle(&mut game);
            assert_eq!(game.object_view(object.card).zone, Zone::Hand);
            assert_eq!(
                game.object_view(exact[1 - index].card).zone,
                Zone::Graveyard
            );
            assert!(
                !game
                    .observe(opponent)
                    .known_hand
                    .contains(&game.object_ref(object.card))
            );
            assert_eq!(game.state.players[player.index()].life, 21);
            assert_eq!(
                game.state.players[player.index()].library.as_slice(),
                expected
            );
            assert_eq!(game.state.rng, expected_rng);
            game.restore(&root).unwrap();
        }
    }
}

#[test]
fn private_search_split_commits_a_single_find_to_hand_without_a_distribution_prompt() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &PRIVATE_SPLIT)]);
    let player = Player::P1;
    for count in [0, 1] {
        let mut game = scenario(player);
        for id in game.state.players[player.index()].library.clone() {
            game.move_object(id, Zone::Exile);
        }
        let card = (count == 1).then(|| put(&mut game, player, "Island", Zone::Library));
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        if let Some(card) = card {
            reject(&mut game, Action::FinishSearch);
            act(&mut game, Action::ChooseSearch { card });
        }
        act(&mut game, Action::FinishSearch);
        assert!(game.observe(player).search_distribution.is_none());
        if let Some(card) = card {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        assert!(game.state.players[player.index()].library.is_empty());
    }
}

const BOMBARDMENT_ENTRY: &[Instruction] = &[
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(32),
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 0,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
        amount: 4,
        optional_skip: None,
    },
    Instruction::PutRememberedPermanentCounters {
        kind: CounterKind::Aim,
        amount: 1,
    },
];

const BOMBARDMENT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: BOMBARDMENT_ENTRY,
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::OpposingPermanentsWithCounter(CounterKind::Aim),
                    minimum: Some(2),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyRandomOpposingPermanentWithCounter(
                CounterKind::Aim,
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn aim_selection_is_required_distinct_nontargeted_and_bounded_by_eligible_permanents() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BOMBARDMENT)]);
    let kind = CounterKind::Aim;
    let action = Action::ChooseTargetCounterKindToPut { counter: kind };
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&action).unwrap()).unwrap(),
        action
    );
    let counters = Counters::of(kind, 1);
    assert_eq!(
        serde_json::to_value(&counters).unwrap()["named"],
        serde_json::json!([["Aim", 1]])
    );

    let player = Player::P1;
    for count in [2, 5] {
        let mut game = scenario(player);
        let opponent = player.other();
        let available: Vec<_> = ["Bear Cub", "Mountain", "Forest", "Grizzly Bears", "Island"]
            .into_iter()
            .take(count)
            .map(|name| put(&mut game, opponent, name, Zone::Battlefield))
            .collect();
        game.state.objects[available[0] as usize].gained_keywords = Keywords::HEXPROOF;
        let enchantment = put(&mut game, opponent, "Leyline of Hope", Zone::Battlefield);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        cast(&mut game, source, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        let option = game.observe(player).effect_choice.unwrap();
        assert_eq!(option.required[player.index()], count.min(4) as u32);
        for id in [enchantment, own, source] {
            let object = game.object_ref(id);
            reject(&mut game, Action::ChooseEffectObject { object });
        }
        reject(&mut game, Action::DeclineEffectPayment);
        let selections = available.iter().take(4);
        for (index, &id) in selections.enumerate() {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseEffectObject { object });
            if index + 1 < count.min(4) {
                reject(&mut game, Action::ChooseEffectObject { object });
                assert_eq!(game.counter_count(id, kind), 0);
            }
        }
        for (index, &id) in available.iter().enumerate() {
            assert_eq!(game.counter_count(id, kind), u64::from(index < 4));
        }
    }
}

#[test]
fn random_counter_destruction_rechecks_the_threshold_and_draws_from_destructible_bearers() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BOMBARDMENT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let protected = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let a = put(&mut game, opponent, "Mountain", Zone::Battlefield);
    let b = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    for id in [protected, a, b, own] {
        game.add_counter(id, CounterKind::Aim, 1);
    }
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);

    let rng = game.state.rng;
    let mut lost_threshold = game.clone();
    lost_threshold.change_controller(lost_threshold.object_ref(a), player);
    lost_threshold.change_controller(lost_threshold.object_ref(protected), player);
    settle(&mut lost_threshold);
    assert_eq!(lost_threshold.state.rng, rng);
    assert_eq!(lost_threshold.object_view(b).zone, Zone::Battlefield);

    let mut no_destructible = game.clone();
    for id in [a, b] {
        no_destructible.state.objects[id as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    }
    settle(&mut no_destructible);
    assert_eq!(no_destructible.state.rng, rng);
    assert_eq!(no_destructible.object_view(a).zone, Zone::Battlefield);
    assert_eq!(no_destructible.object_view(b).zone, Zone::Battlefield);

    let mut minimum = game.clone();
    minimum.change_controller(minimum.object_ref(a), player);
    settle(&mut minimum);
    assert_eq!(minimum.object_view(protected).zone, Zone::Battlefield);
    assert_eq!(minimum.object_view(a).zone, Zone::Battlefield);
    assert_eq!(minimum.object_view(b).zone, Zone::Graveyard);

    let mut expected_rng = rng;
    let destroyed = [a, b][expected_rng.below(2) as usize];
    let mut source_gone = game.clone();
    source_gone.move_object(source, Zone::Graveyard);
    for branch in [&mut game, &mut source_gone] {
        settle(branch);
        assert_eq!(branch.object_view(destroyed).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(protected).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(own).zone, Zone::Battlefield);
        assert_eq!(branch.state.rng, expected_rng);
    }
}

const MOUNTAIN_SACRIFICE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::SacrificeAndCount,
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 0,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: Some("Mountain"),
    },
    amount: 1,
    optional_skip: None,
};

const SACRIFICE_SUCCEEDED: Instruction = Instruction::IfAmountAtLeast {
    value: AmountValue::MovedCount,
    minimum: 1,
    skip: 1,
};

#[test]
fn mandatory_filtered_sacrifice_reports_actual_success_even_with_a_replaced_destination() {
    const SWEEP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                MOUNTAIN_SACRIFICE,
                SACRIFICE_SUCCEEDED,
                Instruction::DamageBattlefieldAndTargets {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    players: None,
                    amount: 3,
                    target_amount: 0,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &SWEEP)]);
    let player = Player::P1;
    for replacement in [false, true] {
        let mut game = scenario(player);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
        let witness = put(
            &mut game,
            player.other(),
            "Colossal Dreadmaw",
            Zone::Battlefield,
        );
        if replacement {
            put(
                &mut game,
                player.other(),
                "Rest in Peace",
                Zone::Battlefield,
            );
        }
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let mut unable = game.clone();
        unable.move_object(mountain, Zone::Exile);
        cast(&mut unable, spell, None);
        settle(&mut unable);
        assert_eq!(unable.object_view(witness).damage, 0);

        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player));
        reject(&mut game, Action::DeclineEffectPayment);
        for card in [forest, enemy] {
            let object = game.object_ref(card);
            reject(&mut game, Action::Sacrifice { object });
        }
        let object = game.object_ref(mountain);
        act(&mut game, Action::Sacrifice { object });
        settle(&mut game);
        assert_eq!(game.object_view(witness).damage, 3);
        assert_eq!(
            game.object_view(mountain).zone,
            if replacement {
                Zone::Exile
            } else {
                Zone::Graveyard
            },
        );
    }
}

#[test]
fn mandatory_other_creature_sacrifice_uses_the_unable_branch_only_when_it_fails() {
    const DEMON: CardRules = CardRules {
        effect: Effect::Creature(6, 6),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeAndCount,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                SACRIFICE_SUCCEEDED,
                Instruction::Skip(1),
                Instruction::DamagePlayers(PlayerSet::Controller, 6),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DEMON)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let demon = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let opponent_creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();

    let mut unable = game.clone();
    unable.move_object(ally, Zone::Exile);
    settle(&mut unable);
    assert_eq!(unable.state.players[player.index()].life, 14);
    assert_eq!(unable.object_view(demon).zone, Zone::Battlefield);
    assert_eq!(
        unable.object_view(opponent_creature).zone,
        Zone::Battlefield
    );

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let demon_ref = game.object_ref(demon);
    reject(&mut game, Action::Sacrifice { object: demon_ref });
    let ally_ref = game.object_ref(ally);
    act(&mut game, Action::Sacrifice { object: ally_ref });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
}

#[test]
fn half_starting_life_changes_only_the_selected_player_through_ordinary_life_events() {
    const HALF: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::Player {
                    opponent_only: false,
                })
            }),
            &[Instruction::SetPlayersLifeToHalfStarting {
                players: PlayerSet::Targeted,
                round_up: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &HALF)]);
    let caster = Player::P0;
    for (target, life) in [(Some(caster), 3), (Some(caster.other()), 18), (None, 20)] {
        let mut game = scenario(caster);
        if let Some(player) = target {
            game.state.players[player.index()].life = life;
        }
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, spell, target.map(Target::Player));
        settle(&mut game);
        for player in [Player::P0, Player::P1] {
            let chosen = Some(player) == target;
            let state = &game.state.players[player.index()];
            assert_eq!(state.life, if chosen { 10 } else { 20 });
            assert_eq!(
                state.life_gained_this_turn,
                if chosen {
                    u128::try_from((10i128 - life).max(0)).unwrap()
                } else {
                    0
                }
            );
            assert_eq!(
                state.life_lost_this_turn,
                if chosen {
                    u128::try_from((life - 10i128).max(0)).unwrap()
                } else {
                    0
                }
            );
        }
    }
}

#[test]
fn one_player_target_takes_damage_with_only_their_creatures_and_planeswalkers() {
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[Instruction::DamageTargetPlayerAndTheirPermanents {
                group: 0,
                player_amount: 5,
                permanent_amount: 3,
                kinds: 1 | PLANESWALKER_KIND,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &DAMAGE)]);
    let caster = Player::P0;
    for recipient in [caster, caster.other()] {
        let mut game = scenario(caster);
        let opposing = recipient.other();
        let protected = put(&mut game, recipient, "Bear Cub", Zone::Battlefield);
        game.add_counter(protected, CounterKind::Shield, 1);
        let exchanged = put(&mut game, opposing, "Colossal Dreadmaw", Zone::Battlefield);
        let untouched = put(&mut game, opposing, "Llanowar Elves", Zone::Battlefield);
        let walker = put(
            &mut game,
            recipient,
            "Chandra, Awakened Inferno",
            Zone::Battlefield,
        );
        let second = put(&mut game, opposing, "Vivien Reid", Zone::Battlefield);
        for id in [walker, second] {
            game.add_counter(id, CounterKind::Loyalty, 10);
        }
        let starting = [walker, second].map(|id| game.counter_count(id, CounterKind::Loyalty));
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(recipient)));
        game.change_controller(game.object_ref(exchanged), recipient);
        if recipient != caster {
            let mut stale = game.clone();
            put(
                &mut stale,
                recipient,
                "Leyline of Sanctity",
                Zone::Battlefield,
            );
            settle(&mut stale);
            assert_eq!(stale.state.players[recipient.index()].life, 20);
            assert_eq!(
                stale.counter_count(walker, CounterKind::Loyalty),
                starting[0]
            );
        }

        settle(&mut game);
        assert_eq!(game.state.players[recipient.index()].life, 15);
        assert_eq!(game.state.players[opposing.index()].life, 20);
        assert_eq!(game.counter_count(protected, CounterKind::Shield), 0);
        assert_eq!(game.object_view(protected).damage, 0);
        assert_eq!(game.object_view(exchanged).damage, 3);
        assert_eq!(game.object_view(untouched).damage, 0);
        assert_eq!(
            game.counter_count(walker, CounterKind::Loyalty),
            starting[0] - 3
        );
        assert_eq!(
            game.counter_count(second, CounterKind::Loyalty),
            starting[1]
        );
    }
}

#[test]
fn a_sacrificed_creature_subtype_is_captured_when_its_cost_is_paid() {
    const OMNIVORE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(1),
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Grow {
                    subject: Subject::Source,
                    power: 2,
                    toughness: 2,
                },
                Instruction::IfSacrificedCreatureSubtype {
                    subtype: "Saproling",
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OMNIVORE)]);
    let player = Player::P1;
    for (definition, gain) in [
        (Card::from_name("Bear Cub").unwrap(), 0),
        (Card::from_catalogue_id(6979), 2),
        (Card::from_name("Masked Vandal").unwrap(), 2),
    ] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let creature = spawn(&mut game, player, definition, Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let illegal = game.object_ref(source);
        reject(&mut game, Action::ChooseAdditionalCost { object: illegal });
        let object = game.object_ref(creature);
        act(&mut game, Action::ChooseAdditionalCost { object });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_ne!(game.object_view(creature).zone, Zone::Battlefield);

        let mut source_gone = game.clone();
        source_gone.move_object(source, Zone::Exile);
        settle(&mut source_gone);
        assert_eq!(source_gone.state.players[player.index()].life, 20 + gain);

        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20 + gain);
        assert_eq!(game.object_view(source).power, 4);
        assert_eq!(game.object_view(source).toughness, 4);
    }
}

#[test]
fn two_owned_coin_flips_grant_exact_keywords_only_when_the_faces_match() {
    const FLIPS: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::FlipTwoCoinsGrantSourceKeywords {
                both_heads: Keywords::DOUBLE_STRIKE,
                both_tails: Keywords::MENACE,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FLIPS)]);
    let player = Player::P0;
    for heads in 0..=2 {
        let mut game = scenario(player);
        let attacker = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let seed = (0..100)
            .find(|&seed| {
                let mut rng = rustmage_core::rng::Rng(seed);
                rng.below(2) + rng.below(2) == heads
            })
            .unwrap();
        game.state.rng = rustmage_core::rng::Rng(seed);
        let mut expected_rng = game.state.rng;
        assert_eq!(expected_rng.below(2) + expected_rng.below(2), heads);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);

        let mut departed = game.clone();
        departed.move_object(attacker, Zone::Exile);
        departed.move_object(attacker, Zone::Battlefield);
        settle(&mut departed);
        assert_eq!(departed.state.rng, expected_rng);
        assert!(
            !departed
                .keywords(attacker)
                .contains(Keywords::DOUBLE_STRIKE)
        );
        assert!(!departed.keywords(attacker).contains(Keywords::MENACE));

        settle(&mut game);
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(
            game.keywords(attacker).contains(Keywords::DOUBLE_STRIKE),
            heads == 2
        );
        assert_eq!(
            game.keywords(attacker).contains(Keywords::MENACE),
            heads == 0
        );
        game.begin_step(Step::End);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(!game.keywords(attacker).contains(Keywords::DOUBLE_STRIKE));
        assert!(!game.keywords(attacker).contains(Keywords::MENACE));
    }
}

const KICKED_PERMANENT: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::SourceEnteredKicked(false),
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    extras: &rustmage_core::cards::authored::CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 0,
        }),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn cast_optional_kicker(game: &mut Game, card: CardId, kicked: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn kicking_a_permanent_spell_retains_the_fact_on_both_exact_entries_until_they_leave() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &KICKED_PERMANENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    let copier = put(&mut game, player, "Double Major", Zone::Hand);
    cast_optional_kicker(&mut game, source, true);
    cast(&mut game, copier, Some(Target::Spell(source)));
    settle(&mut game);
    let copied = game.controlled_token_ids(player).next().unwrap();
    assert!(game.state.objects[source as usize].entered_kicked);
    assert!(game.state.objects[copied as usize].entered_kicked);
    assert!(!game.state.objects[copied as usize].entered_from_cast_spell);

    let mut returned = game.clone();
    returned.move_object(source, Zone::Exile);
    returned.move_object(source, Zone::Battlefield);
    assert!(!returned.state.objects[source as usize].entered_kicked);
    returned.begin_step(Step::End);
    returned.prepare_triggers();
    settle(&mut returned);
    assert_eq!(returned.object_view(source).zone, Zone::Graveyard);
    assert_eq!(returned.object_view(copied).zone, Zone::Battlefield);

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.object_view(copied).zone, Zone::Battlefield);
}

#[test]
fn an_unkicked_incarnation_triggers_again_on_the_next_actual_end_step() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &KICKED_PERMANENT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    cast_optional_kicker(&mut game, source, false);
    settle(&mut game);
    assert!(!game.state.objects[source as usize].entered_kicked);
    game.begin_step(Step::End);
    game.prepare_triggers();
    let ability = game.state.stack.last().unwrap().id;
    assert!(game.counter_stack_item(ability, false));
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, player.other());

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn sampled_token_size_and_each_actual_tokens_damage_use_the_same_original_life() {
    const TORMENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateSizedTokenThenDamageController {
                token: Card::DrakeToken,
                size: AmountValue::Stat(StatValue::ControllerHalfLifeRoundedUp),
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &TORMENT)]);
    let player = Player::P0;
    for (additional, number, power) in [
        (None, 1, 6),
        (Some("Doubling Season"), 2, 6),
        (Some("Divine Visitation"), 1, 4),
    ] {
        let mut game = scenario(player);
        game.state.players[player.index()].life = 11;
        if let Some(provider) = additional {
            put(&mut game, player, provider, Zone::Battlefield);
        }
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let tokens: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(tokens.len(), number);
        assert_eq!(
            game.state.players[player.index()].life,
            11 - 6 * number as i128
        );
        assert!(!game.state.objects[spell as usize].dealt_damage_this_turn);
        for id in tokens {
            assert_eq!(game.object_view(id).power, power);
            assert_eq!(game.object_view(id).toughness, power);
            assert!(game.state.objects[id as usize].dealt_damage_this_turn);
        }
    }
}

const BELZENLOK_EFFECT: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::RepeatExileNonlandToHandThenDamageController {
            repeat_at_mana_value: 4,
        }],
    }],
    ..CardRules::EMPTY
};

const TWO_LIFE_LOSS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeLostExactly {
            relation: CastRelation::You,
            amount: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn repeated_exile_reveals_only_the_consumed_prefix_and_deals_one_aggregate_damage_instance() {
    let witness = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &BELZENLOK_EFFECT),
        (witness, &TWO_LIFE_LOSS),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        spawn(&mut game, player, witness, Zone::Battlefield);
        let untouched = put(&mut game, player, "Terror of the Peaks", Zone::Library);
        let stopping = put(&mut game, player, "Llanowar Elves", Zone::Library);
        let inner_land = put(&mut game, player, "Island", Zone::Library);
        let repeating = put(&mut game, player, "Discovery // Dispersal", Zone::Library);
        let outer_land = put(&mut game, player, "Mountain", Zone::Library);
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let mut protected = game.clone();
        let wanderer = put(&mut protected, player, "The Wanderer", Zone::Battlefield);
        protected.add_counter(wanderer, CounterKind::Loyalty, 5);
        settle(&mut protected);
        assert_eq!(protected.state.players[player.index()].life, 20);
        assert_eq!(protected.object_view(repeating).zone, Zone::Hand);
        assert_eq!(protected.object_view(stopping).zone, Zone::Hand);

        let mut departed = game.clone();
        departed.move_object(source, Zone::Exile);
        for branch in [&mut game, &mut departed] {
            act(branch, Action::Pass);
            act(branch, Action::Pass);
            assert_eq!(branch.state.players[player.index()].life_lost_this_turn, 2);
            assert_eq!(branch.object_view(inner_land).zone, Zone::Exile);
            assert_eq!(branch.object_view(outer_land).zone, Zone::Exile);
            let public = branch.observe(opponent);
            for found in [repeating, stopping] {
                assert_eq!(branch.object_view(found).zone, Zone::Hand);
                assert!(public.known_hand.contains(&branch.object_ref(found)));
            }
            assert_eq!(public.zone_reveals.len(), 4);
            assert_eq!(branch.top_library_card(player), Some(untouched));
            assert!(!public.objects.iter().any(|object| object.id == untouched));
            settle(branch);
            assert_eq!(branch.state.players[player.index()].life, 19);
        }
    }
}

#[test]
fn repeated_exile_finishes_at_an_exhausted_library_with_only_actual_arrivals() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BELZENLOK_EFFECT)]);
    let player = Player::P0;
    for include_nonland in [false, true] {
        let mut game = scenario(player);
        for id in game.state.players[player.index()].library.clone() {
            game.move_object(id, Zone::Exile);
        }
        let land = put(&mut game, player, "Island", Zone::Library);
        if include_nonland {
            put(&mut game, player, "Terror of the Peaks", Zone::Library);
        }
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(game.top_library_card(player), None);
        assert_eq!(game.object_view(land).zone, Zone::Exile);
        assert_eq!(
            game.state.players[player.index()].life,
            20 - i128::from(include_nonland)
        );
    }
}

const GRAVE_EMBLEM: Card = Card::from_catalogue_id(10916);
const GRAVE_EMBLEM_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemCastOwnGraveyardInstantSorcery],
    }],
    ..CardRules::EMPTY
};
const MAKE_GRAVE_EMBLEM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateEmblems {
            players: PlayerSet::Controller,
            factory: GRAVE_EMBLEM,
        }],
    ),
    ..CardRules::EMPTY
};

fn paid_graveyard_cast(game: &Game, card: CardId, permission: u64, face: CastFace) -> Action {
    Action::AnnounceGraveyardPaid {
        object: game.object_ref(card),
        permission,
        face,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn command_emblem_casts_only_its_owners_spells_and_exiles_only_graveyard_departures() {
    let _rules = fixture_rules::activate(&[
        (GRAVE_EMBLEM, &GRAVE_EMBLEM_RULES),
        (Card::Shock, &MAKE_GRAVE_EMBLEM),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let spell = put(&mut game, player, "Think Twice", Zone::Graveyard);
        let opponent_spell = put(&mut game, opponent, "Think Twice", Zone::Graveyard);
        let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let adventure = put(&mut game, player, "Questing Druid", Zone::Graveyard);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        let row = game.observe(player).paid_graveyard_cast_permissions[0];
        assert!(row.emblem_own_graveyard_instant_sorcery);
        assert_eq!(game.object_view(row.source.card).zone, Zone::Command);
        assert_eq!(row.player, player);
        for invalid in [opponent_spell, creature, adventure] {
            let action = paid_graveyard_cast(&game, invalid, row.id, CastFace::Normal);
            reject(&mut game, action);
        }
        assert!(game.legal_actions().contains(&paid_graveyard_cast(
            &game,
            adventure,
            row.id,
            CastFace::Adventure,
        )));
        let proposal = paid_graveyard_cast(&game, spell, row.id, CastFace::Normal);
        let mut restricted = game.clone();
        put(
            &mut restricted,
            opponent,
            "Grafdigger's Cage",
            Zone::Battlefield,
        );
        reject(&mut restricted, proposal.clone());

        let mut countered = game.clone();
        let answer = put(&mut countered, opponent, "Counterspell", Zone::Hand);
        act(&mut countered, proposal.clone());
        pay(&mut countered);
        act(&mut countered, Action::Pass);
        cast(&mut countered, answer, Some(Target::Spell(spell)));
        settle(&mut countered);
        assert_eq!(countered.object_view(spell).zone, Zone::Exile);

        let mut bounced = game.clone();
        let answer = put(&mut bounced, opponent, "Unsubstantiate", Zone::Hand);
        act(&mut bounced, proposal.clone());
        pay(&mut bounced);
        act(&mut bounced, Action::Pass);
        cast(&mut bounced, answer, Some(Target::Spell(spell)));
        settle(&mut bounced);
        assert_eq!(bounced.object_view(spell).zone, Zone::Hand);

        act(&mut game, proposal);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        let later = put(&mut game, player, "Think Twice", Zone::Graveyard);
        game.begin_step(Step::End);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_ne!(game.state.turn, row.turn);
        game.state.priority = player;
        game.state.players[player.index()].mana = [8; 6];
        let retained = game.observe(player).paid_graveyard_cast_permissions[0];
        assert_eq!(retained.id, row.id);
        let action = paid_graveyard_cast(&game, later, retained.id, CastFace::Normal);
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(later).zone, Zone::Exile);
    }
}

#[test]
fn command_emblem_graveyard_redirection_follows_only_the_selected_grant() {
    const PLAY_ZOMBIES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
                "Zombie",
            )],
        ),
        ..CardRules::EMPTY
    };
    let secondary = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (GRAVE_EMBLEM, &GRAVE_EMBLEM_RULES),
        (Card::Shock, &MAKE_GRAVE_EMBLEM),
        (secondary, &PLAY_ZOMBIES),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let other_route = spawn(&mut game, player, secondary, Zone::Hand);
    let spell = put(&mut game, player, "Crib Swap", Zone::Graveyard);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    for card in [source, other_route] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    let rows = game.observe(player).paid_graveyard_cast_permissions;
    assert_eq!(rows.len(), 2);
    for row in rows {
        let mut branch = game.clone();
        let action = paid_graveyard_cast(&branch, spell, row.id, CastFace::Normal);
        act(&mut branch, action);
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(
            branch.object_view(spell).zone,
            if row.emblem_own_graveyard_instant_sorcery {
                Zone::Exile
            } else {
                Zone::Graveyard
            },
        );
    }
}

const RED_DAMAGE_INCREASE: &[Instruction] = &[Instruction::IncreaseControlledColorDamageThisTurn {
    color: ChoiceColor::Red,
    amount: 2,
}];

const RED_DAMAGE_EFFECT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, RED_DAMAGE_INCREASE),
    ..CardRules::EMPTY
};

fn increase_red_damage(game: &mut Game, player: Player, definition: Card) -> u64 {
    let spell = spawn(game, player, definition, Zone::Hand);
    cast(game, spell, None);
    settle(game);
    let grant = game.observe(player).color_damage_increases[0];
    assert_eq!(grant.source.card, spell);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    grant.id
}

#[test]
fn resolved_color_damage_increase_orders_with_other_replacements_under_the_recipient() {
    let definition = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RED_DAMAGE_EFFECT)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    put(
        &mut game,
        caster,
        "Solphim, Mayhem Dominus",
        Zone::Battlefield,
    );
    let effect = increase_red_damage(&mut game, caster, definition);
    let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));

    let view = game.observe(opponent).replacement_choice.unwrap();
    assert_eq!(view.color_damage_increases[0].id, effect);
    assert_eq!(view.damage.unwrap().amount, 2);
    let printed = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseReplacement { .. }))
        .unwrap();
    for (choice, expected_life) in [
        (Action::ChooseResolvedDamageReplacement { effect }, 12),
        (printed, 14),
    ] {
        let mut branch = game.clone();
        act(&mut branch, choice);
        settle(&mut branch);
        assert_eq!(branch.state.players[opponent.index()].life, expected_life);
    }
}

#[test]
fn resolved_color_damage_increase_applies_to_red_combat_and_each_recipient_until_cleanup() {
    const GROUP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DamageBattlefieldAndTargets {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: Some(PlayerSet::Opponent),
                amount: 1,
                target_amount: 0,
            }],
        ),
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Opt").unwrap();
    let blue = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &RED_DAMAGE_EFFECT),
        (Card::Shock, &GROUP),
        (blue, &GROUP),
    ]);
    let caster = Player::P1;
    let opponent = caster.other();
    let mut game = scenario(caster);
    increase_red_damage(&mut game, caster, definition);
    let attacker = spawn(&mut game, caster, Card::HillGiant, Zone::Battlefield);
    let mut combat = game.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    act(&mut combat, Action::Attack { card: attacker });
    act(&mut combat, Action::FinishAttackers);
    for _ in 0..12 {
        if combat.state.players[opponent.index()].life < 20 {
            break;
        }
        let action = combat
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::Pass | Action::FinishBlockers))
            .unwrap();
        act(&mut combat, action);
    }
    assert_eq!(combat.state.players[opponent.index()].life, 15);

    let mut foreign = game.clone();
    act(&mut foreign, Action::Pass);
    let spell = spawn(&mut foreign, opponent, Card::Shock, Zone::Hand);
    cast(&mut foreign, spell, None);
    settle(&mut foreign);
    assert_eq!(foreign.state.players[caster.index()].life, 19);

    let a = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    let b = put(
        &mut game,
        opponent,
        "Terror of the Peaks",
        Zone::Battlefield,
    );
    for (definition, amount) in [(blue, 1), (Card::Shock, 3)] {
        let mut branch = game.clone();
        let spell = spawn(&mut branch, caster, definition, Zone::Hand);
        cast(&mut branch, spell, None);
        settle(&mut branch);
        assert_eq!(branch.state.players[opponent.index()].life, 20 - amount);
        assert_eq!(branch.object_view(a).damage, amount);
        assert_eq!(branch.object_view(b).damage, amount);
    }
    game.begin_step(Step::End);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(caster).color_damage_increases.is_empty());
    assert_eq!(game.state.active, opponent);
}

#[test]
fn attachment_quantity_visit_scales_with_exact_relations_and_unrelated_objects() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bearers = 24;
    let unrelated = 96;
    let mut sources = Vec::new();
    for _ in 0..bearers {
        let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let exact = game.object_ref(bearer);
        sources.push(exact);
        let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let aura = put(&mut game, player.other(), "Pacifism", Zone::Battlefield);
        for id in [equipment, aura] {
            game.state.objects[id as usize].attached_to = Some(exact);
        }
    }
    for _ in 0..unrelated {
        put(&mut game, player, "Mountain", Zone::Battlefield);
    }
    Game::take_relation_reads();
    ability_evaluation::during_visit(&game, || {
        for exact in sources {
            assert_eq!(
                game.stat_value(StatValue::SourceEquipmentCount, exact, player),
                1
            );
            assert_eq!(
                game.stat_value(StatValue::SourceAuraOrEquipmentCount, exact, player),
                2
            );
        }
    });
    let reads = Game::take_relation_reads();
    let bound = bearers * 16 + unrelated * 4;
    assert!(
        reads < bound,
        "{reads} relation rows for {bearers} attachment recipients and {unrelated} unrelated objects exceeds {bound}",
    );
}

#[test]
fn attached_token_quantity_uses_live_or_departure_facts_and_exiles_only_created_tokens() {
    const VALDUK: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::AtStep {
                    step: TriggerStep::BeginCombat,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTemporaryTokensThenCleanup {
                    token: Card::DrakeToken,
                    amount: AmountValue::SourceAuraOrEquipmentCount,
                    keywords: Keywords::NONE,
                    cleanup: temporary_tokens::TokenCleanup::NextEndStepExile { ability: 1 },
                }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[Instruction::ExileDelayedBattlefieldObjects],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VALDUK)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let exact = game.object_ref(source);
    let aura = put(&mut game, opponent, "Pacifism", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(exact);
    let equipment = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.create_tokens(player, Card::DrakeToken, 1, false);
    let unrelated_token = game.controlled_token_ids(player).next().unwrap();

    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .source_quantity_lki
            .as_ref()
            .unwrap()
            .aura_or_equipment_count,
        Some(1),
    );
    game.state.objects[equipment as usize].attached_to = Some(exact);
    let mut departed = game.clone();
    let mut detached_first = game.clone();
    detached_first.move_object(aura, Zone::Exile);
    for (branch, count) in [(&mut departed, 2), (&mut detached_first, 1)] {
        branch.move_object(source, Zone::Exile);
        branch.move_object(source, Zone::Battlefield);
        branch.state.objects[equipment as usize].attached_to = Some(branch.object_ref(unrelated));
        assert_ne!(branch.object_ref(source), exact);
        assert_eq!(
            branch
                .state
                .stack
                .last()
                .unwrap()
                .source_quantity_lki
                .as_ref()
                .unwrap()
                .aura_or_equipment_count,
            Some(count),
        );
    }
    for (branch, count) in [(&mut game, 2), (&mut departed, 2), (&mut detached_first, 1)] {
        settle(branch);
        let created: Vec<_> = branch
            .controlled_token_ids(player)
            .filter(|&id| id != unrelated_token)
            .collect();
        assert_eq!(created.len(), count);
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(branch);
        assert_eq!(branch.object_view(unrelated_token).zone, Zone::Battlefield);
        for id in created {
            assert_ne!(branch.object_view(id).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn committed_blocker_count_lowers_power_until_the_second_exact_blocker_leaves() {
    const BLOCKED_BONUS: ScalingModifier = ScalingModifier {
        subject: Subject::Source,
        value: StatValue::AtLeast {
            value: &StatValue::SourceBlockingCreatureCount,
            minimum: 2,
        },
        stats: Stats {
            power: -2,
            toughness: 0,
        },
    };
    const CYCLOPS: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, BLOCKED_BONUS)],
        }],
        extras: &rustmage_core::cards::authored::CardExtras {
            scaling_modifiers: &[BLOCKED_BONUS],
            ..rustmage_core::cards::authored::CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CYCLOPS)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let exact = game.object_ref(card);
    let a = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let b = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for blocker in [a, b] {
        act(
            &mut game,
            Action::Block {
                attacker: card,
                blocker,
            },
        );
        assert_eq!(game.object_view(card).power, 4);
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(
        game.stat_value(StatValue::SourceBlockingCreatureCount, exact, player),
        2
    );
    assert_eq!(game.object_view(card).power, 2);
    assert_eq!(game.object_view(card).toughness, 4);

    let departed = game.object_ref(a);
    game.move_object(a, Zone::Exile);
    game.move_object(a, Zone::Battlefield);
    assert_ne!(game.object_ref(a), departed);
    assert_eq!(
        game.stat_value(StatValue::SourceBlockingCreatureCount, exact, player),
        1
    );
    assert_eq!(game.object_view(card).power, 4);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|a| a.card == card && a.blocked)
    );

    game.change_controller(game.object_ref(b), player);
    assert_eq!(
        game.stat_value(StatValue::SourceBlockingCreatureCount, exact, player),
        0
    );
    assert!(
        game.state
            .attackers
            .iter()
            .any(|a| a.card == card && a.blocked)
    );
}

pub(super) const GOBLIN_MANA: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: Some("Goblin"),
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 1, 0, 0,
        ]))],
    }],
    ..CardRules::EMPTY
};

fn announce_goblin_mana(game: &mut Game, source: CardId) {
    choose(
        game,
        |action| matches!(action, Action::AnnounceMana { card, ability:0, .. } if *card == source),
    );
}

fn pay_goblin_mana(game: &mut Game, goblin: CardId) {
    let object = game.object_ref(goblin);
    act(game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. })
        && game
            .state
            .announcing
            .as_ref()
            .is_some_and(|a| matches!(a.item.kind, StackKind::ActivatedAbility { .. }))
    {
        pay(game);
    }
}

#[test]
fn filtered_mana_sacrifice_uses_exact_goblins_in_priority_and_nested_payment() {
    let goblin = Card::from_name("Goblin Motivator").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &GOBLIN_MANA)]);
    let actor = Player::P1;
    let opponent = actor.other();
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = [0; 6];
    let source = spawn(&mut game, actor, goblin, Zone::Battlefield);
    game.state.objects[source as usize].summoning_sick = true;
    let fodder = put(&mut game, actor, "Goblin Instigator", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Goblin Instigator", Zone::Battlefield);
    let wrong_type = put(&mut game, actor, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, actor, "Lightning Strike", Zone::Hand);

    let mut priority = game.clone();
    announce_goblin_mana(&mut priority, source);
    for invalid in [foreign, wrong_type] {
        let object = priority.object_ref(invalid);
        reject(&mut priority, Action::ChooseAdditionalCost { object });
    }
    pay_goblin_mana(&mut priority, fodder);
    assert!(priority.state.stack.is_empty());
    assert_eq!(priority.state.players[actor.index()].mana[3], 1);
    announce_goblin_mana(&mut priority, source);
    let spent = game.object_ref(fodder);
    reject(
        &mut priority,
        Action::ChooseAdditionalCost { object: spent },
    );
    pay_goblin_mana(&mut priority, source);
    assert!(priority.state.stack.is_empty());
    assert_eq!(priority.state.players[actor.index()].mana[3], 2);
    assert_eq!(priority.object_view(source).zone, Zone::Graveyard);

    reject(&mut game, Action::AnnounceCast { card: spell });
    // The ordinary funding check does not spend the player's Goblins.
    let a = put(&mut game, actor, "Mountain", Zone::Battlefield);
    let b = put(&mut game, actor, "Mountain", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    announce_goblin_mana(&mut game, source);
    let action = Action::ChooseAdditionalCost {
        object: game.object_ref(fodder),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    let revision = game.revision();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    act(&mut game, action.clone());
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    game.restore(&checkpoint).unwrap();
    assert_eq!(
        game.apply_index(actor, revision, index),
        Err(Error::StaleRevision)
    );
    pay_goblin_mana(&mut game, fodder);
    assert!(matches!(game.state.pending, Pending::PayCosts { .. }));
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(game.state.players[actor.index()].mana[3], 1);
    announce_goblin_mana(&mut game, source);
    reject(&mut game, Action::ChooseAdditionalCost { object: spent });
    pay_goblin_mana(&mut game, source);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.players[actor.index()].mana[3], 2);
    assert!(!game.object_view(a).tapped && !game.object_view(b).tapped);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 17);
}

#[test]
fn nested_mana_sacrifice_keeps_raw_choices_available_beyond_the_bounded_menu_prefix() {
    let goblin = Card::from_name("Goblin Motivator").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &GOBLIN_MANA)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = [0; 6];
    let source = spawn(&mut game, actor, goblin, Zone::Battlefield);
    put(&mut game, actor, "Mountain", Zone::Battlefield);
    let spell = spawn(&mut game, actor, Card::Shock, Zone::Hand);
    for _ in 0..24 {
        put(&mut game, actor, "Goblin Instigator", Zone::Battlefield);
        put(&mut game, actor.other(), "Grizzly Bears", Zone::Battlefield);
    }
    let chosen = put(&mut game, actor, "Goblin Instigator", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(actor.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    announce_goblin_mana(&mut game, source);
    let menu = game.legal_action_space();
    assert!(menu.manual_actions);
    let chosen_action = Action::ChooseAdditionalCost {
        object: game.object_ref(chosen),
    };
    assert!(!menu.choices.contains(&chosen_action));
    pay_goblin_mana(&mut game, chosen);
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[actor.other().index()].life, 18);
}

#[test]
fn nested_sacrifice_mana_keeps_the_parent_payable_when_one_candidate_supplies_its_other_color() {
    const BLUE: Mana = [0, 1, 0, 0, 0, 0];
    const BOTH_MANA_ABILITIES: CardRules = CardRules {
        activated: &[
            GOBLIN_MANA.activated[0],
            ActivatedAbility {
                cost: ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                },
                program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
                ..GOBLIN_MANA.activated[0]
            },
        ],
        ..GOBLIN_MANA
    };
    let goblin = Card::from_name("Goblin Motivator").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &BOTH_MANA_ABILITIES)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = [0; 6];
    let source = spawn(&mut game, actor, goblin, Zone::Battlefield);
    let fodder = put(&mut game, actor, "Goblin Instigator", Zone::Battlefield);
    let mountain = put(&mut game, actor, "Mountain", Zone::Battlefield);
    let spell = put(&mut game, actor, "Goblin Electromancer", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    announce_goblin_mana(&mut game, source);
    let object = game.object_ref(source);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    pay_goblin_mana(&mut game, fodder);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, ability: 1, production: BLUE, .. } if *card == source),
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert!(!game.object_view(mountain).tapped);
}

#[test]
fn exact_mana_sacrifice_can_name_late_fodder_without_consuming_any_of_the_parent_producers() {
    let goblin = Card::from_name("Goblin Motivator").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &GOBLIN_MANA)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = [0; 6];
    let ashaya = put(
        &mut game,
        actor,
        "Ashaya, Soul of the Wild",
        Zone::Battlefield,
    );
    let nyxbloom = put(&mut game, actor, "Nyxbloom Ancient", Zone::Battlefield);
    for provider in [ashaya, nyxbloom] {
        game.state.objects[provider as usize].tapped = true;
    }
    let source = spawn(&mut game, actor, goblin, Zone::Battlefield);
    let ready: Vec<_> = (0..15)
        .map(|_| put(&mut game, actor, "Goblin Instigator", Zone::Battlefield))
        .collect();
    let late = put(&mut game, actor, "Goblin Instigator", Zone::Battlefield);
    game.state.objects[late as usize].tapped = true;
    let mountain = put(&mut game, actor, "Mountain", Zone::Battlefield);
    let spell = put(&mut game, actor, "Volcanic Geyser", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 49 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(actor.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    assert!(matches!(game.state.pending, Pending::PayCosts { .. }));
    let exact = game.object_ref(source);
    let make = |sacrifice| Action::AnnounceManaWithSacrifice {
        source: exact,
        ability: 0,
        sacrifice,
    };
    // The sixteen ready Goblins each represent three mana. Giving up any of
    // them would leave fewer than 51 mana even after the extra red.
    for id in [source, ready[0], ready[14]] {
        let object = game.object_ref(id);
        reject(&mut game, make(object));
    }
    let object = game.object_ref(late);
    let action = make(object);
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&action).unwrap()).unwrap(),
        action
    );
    let stale = ObjectRef {
        generation: exact.generation + 1,
        ..exact
    };
    reject(
        &mut game,
        Action::AnnounceManaWithSacrifice {
            source: stale,
            ability: 0,
            sacrifice: object,
        },
    );
    let mut ordinary = game.clone();
    announce_goblin_mana(&mut ordinary, source);
    let choices = ordinary.legal_action_space();
    assert!(choices.manual_actions);
    assert!(
        !choices
            .choices
            .contains(&Action::ChooseAdditionalCost { object })
    );
    pay_goblin_mana(&mut ordinary, late);
    assert!(!game.legal_actions().contains(&action));
    act(&mut game, action);
    assert_eq!(
        game.state.announcing.as_ref().unwrap().additional,
        Some(object)
    );
    assert_eq!(game.object_view(late).zone, Zone::Battlefield);
    pay(&mut game);
    assert_eq!(game.snapshot(), ordinary.snapshot());
    assert_eq!(game.object_view(late).zone, Zone::Graveyard);
    assert_eq!(game.state.announcing.as_ref().unwrap().item.x, Some(49));
    assert_eq!(game.state.players[actor.index()].mana[3], 1);
    assert!(!game.object_view(mountain).tapped);
    assert!(ready.iter().all(|&id| !game.object_view(id).tapped));
}

const KICKED_DIVISION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfKicked { skip: 3 },
            Instruction::SelectGroup(1),
            Instruction::DamageDivided { total: 10 },
            Instruction::Skip(1),
            Instruction::Damage(5),
        ],
    ),
    extras: &rustmage_core::cards::authored::CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 5,
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::NONE,
            TargetSpec {
                max: 10,
                ..TargetSpec::one(TargetRule::Any)
            },
        ])),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn paid_kicker_division_owns_a_separate_target_group_and_retains_exact_shares() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &KICKED_DIVISION)]);
    let actor = Player::P0;
    let opponent = actor.other();
    let mut root = scenario(actor);
    let spell = spawn(&mut root, actor, Card::Shock, Zone::Hand);
    let creature = put(&mut root, opponent, "Colossal Dreadmaw", Zone::Battlefield);

    let mut ordinary = root.clone();
    act(&mut ordinary, Action::AnnounceCast { card: spell });
    act(&mut ordinary, Action::ChooseKicker { pay: false });
    reject(
        &mut ordinary,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    act(
        &mut ordinary,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if ordinary.legal_actions().contains(&Action::FinishTargets) {
        act(&mut ordinary, Action::FinishTargets);
    }
    assert!(matches!(ordinary.state.pending, Pending::PayCosts { .. }));
    pay(&mut ordinary);
    assert!(
        ordinary
            .state
            .stack
            .last()
            .unwrap()
            .target_allocations
            .is_none()
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(creature).damage, 5);

    let mut no_creature = root.clone();
    no_creature.move_object(creature, Zone::Exile);
    act(&mut no_creature, Action::AnnounceCast { card: spell });
    reject(&mut no_creature, Action::ChooseKicker { pay: false });
    act(&mut no_creature, Action::ChooseKicker { pay: true });
    act(
        &mut no_creature,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    act(&mut no_creature, Action::FinishTargets);
    act(
        &mut no_creature,
        Action::AllocateTargetAmount { amount: 10 },
    );
    pay(&mut no_creature);
    settle(&mut no_creature);
    assert_eq!(no_creature.state.players[opponent.index()].life, 10);

    act(&mut root, Action::AnnounceCast { card: spell });
    act(&mut root, Action::ChooseKicker { pay: true });
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    act(&mut root, Action::FinishTargets);
    reject(&mut root, Action::AllocateTargetAmount { amount: 0 });
    reject(&mut root, Action::AllocateTargetAmount { amount: 10 });
    act(&mut root, Action::AllocateTargetAmount { amount: 6 });
    act(&mut root, Action::AllocateTargetAmount { amount: 4 });
    pay(&mut root);
    let mut stale = root.clone();
    stale.move_object(creature, Zone::Exile);
    stale.move_object(creature, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[opponent.index()].life, 14);
    assert_eq!(stale.object_view(creature).damage, 0);
    settle(&mut root);
    assert_eq!(root.state.players[opponent.index()].life, 14);
    assert_eq!(root.object_view(creature).damage, 4);
}
