use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ALL_CONTROLLED_MULTICOLORED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: false,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn all_controlled_multicolored_creatures_include_a_qualifying_source() {
    let multicolored = Card::from_name("Rienne, Angel of Rebirth").unwrap();
    let _scope = fixture_rules::activate(&[(multicolored, &ALL_CONTROLLED_MULTICOLORED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, multicolored, Zone::Battlefield);
    let other = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Dreadhorde Butcher",
        Zone::Battlefield,
    );
    let monocolored = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert_eq!(
        game.stats(other),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(opposing),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert_eq!(
        game.stats(monocolored),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    game.move_object(source, Zone::Graveyard);
    assert_eq!(
        game.stats(other),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}

const WRATH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesRememberControllers,
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::RememberedControllerCount,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
const RAMPAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyKindsRememberControllers(16 | 32),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5254)),
        ],
    ),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

#[test]
fn destruction_counts_a_token_and_a_stolen_creature_for_their_prior_controller() {
    let wrath = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Bear Cub").unwrap();
    let _scope =
        fixture_rules::activate(&[(wrath, &WRATH), (indestructible, &INDESTRUCTIBLE_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let token = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(5254),
        Zone::Battlefield,
    );
    let stolen = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let lost = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let survivor = spawn(&mut game, player, indestructible, Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player);
    game.change_controller(game.object_ref(lost), player.other());
    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let life = game.state.players[player.index()].life;
    let spell = spawn(&mut game, player, wrath, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life + 2);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.object_view(lost).zone, Zone::Exile);
    assert!(!game.on_battlefield(token));
}

#[test]
fn kind_destruction_counts_redirected_moves_before_creating_by_controller() {
    let rampage = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Candy Trail").unwrap();
    let _scope = fixture_rules::activate(&[
        (rampage, &RAMPAGE),
        (indestructible, &INDESTRUCTIBLE_ARTIFACT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let replacement = put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let survivor = spawn(&mut game, player.other(), indestructible, Zone::Battlefield);
    let unrelated = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, rampage, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for card in [doubler, bow, replacement] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [survivor, unrelated] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(game.controlled_token_ids(player.other()).count(), 1);
}

const LIFE_FLOOR: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageLifeFloorThisTurn],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_damage_life_floor_keeps_full_damage_and_lifelink_and_expires_at_cleanup() {
    let angel = Card::from_name("Angel of Vitality").unwrap();
    let _scope = fixture_rules::activate(&[(angel, &LIFE_FLOOR)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, angel, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        let floor = game.observe(other).damage_life_floors[0];
        assert_eq!(floor.player, player);
        assert_eq!(floor.source, game.object_ref(source));
        game.move_object(source, Zone::Graveyard);
        game.state.players[player.index()].life = 2;
        let attacker = put(&mut game, other, "Healer's Hawk", Zone::Battlefield);
        let blocker = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let events = [
            DamageEvent {
                source: game.damage_source(attacker),
                target: Target::Player(player),
                amount: 7,
                combat: true,
                preventable: false,
            },
            DamageEvent {
                source: game.damage_source(blocker),
                target: Target::Player(other),
                amount: 3,
                combat: true,
                preventable: false,
            },
        ];
        let mut expired = game.clone();
        let mut direct_loss = game.clone();
        game.apply_damage_batch(&events);
        assert_eq!(game.state.players[player.index()].life, 1);
        assert_eq!(game.state.players[player.index()].life_lost_this_turn, 4);
        assert_eq!(game.state.players[player.index()].life_gained_this_turn, 3);
        assert_eq!(game.state.players[other.index()].life, 24);
        assert!(
            game.observe(player)
                .player_damage_history
                .iter()
                .any(|row| {
                    row.source == game.object_ref(attacker)
                        && row.recipient == player
                        && row.amount == 7
                })
        );
        direct_loss.lose_life(player, 3);
        assert_eq!(direct_loss.state.players[player.index()].life, -1);
        expired.finish_cleanup();
        assert!(expired.observe(other).damage_life_floors.is_empty());
        expired.apply_damage_batch(&events);
        assert_eq!(expired.state.players[player.index()].life, -2);
    }
}

#[test]
fn a_damage_life_floor_can_be_ordered_with_an_opposing_life_loss_doubler() {
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::damage_players(PlayerSet::Controller, 8)],
        ),
        ..CardRules::EMPTY
    };
    let angel = Card::from_name("Angel of Vitality").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(angel, &LIFE_FLOOR), (spell, &DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, angel, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    let doubler = put(
        &mut game,
        opponent,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    game.state.active = opponent;
    game.state.players[player.index()].life = 6;
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(
        game.observe(opponent)
            .life_loss_replacement_choice
            .is_none()
    );
    let choice = game.observe(player).life_loss_replacement_choice.unwrap();
    let floor = choice
        .effects
        .iter()
        .find(|effect| effect.replacement == LifeLossReplacement::DamageLifeFloor)
        .unwrap();
    assert_eq!(floor.source, game.object_ref(source));
    let doubles_first = Action::ChooseReplacement {
        source: game.object_ref(doubler),
        ability: 0,
    };
    let floor_first = Action::ChooseReplacement {
        source: floor.source,
        ability: floor.ability,
    };
    let snapshot = game.snapshot();
    let mut branch = game.clone();
    act(&mut game, doubles_first.clone());
    let index = branch
        .legal_actions()
        .iter()
        .position(|action| *action == doubles_first)
        .unwrap();
    branch
        .apply_index(player, branch.revision(), index)
        .unwrap();
    assert!(game.snapshot() == branch.snapshot());
    assert_eq!(game.state.players[player.index()].life, 1);
    game.restore(&snapshot).unwrap();
    act(&mut game, floor_first);
    assert_eq!(game.state.players[player.index()].life, -4);
}

#[test]
fn the_main_phase_keyword_grant_places_counters_only_on_its_exact_creatures() {
    const FORMATION: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::YOUR_CREATURES,
                    predicates: &[],
                    effect: BattlefieldGroupEffect::GrantAndRemember(Keywords::INDESTRUCTIBLE),
                },
                Instruction::IfCastDuringYourMainPhase { skip: 2 },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedCreatures(Keywords::VIGILANCE),
            ],
        ),
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(card, &FORMATION)]);
    for main_phase in [true, false] {
        let player = Player::P0;
        let mut game = scenario(player);
        if !main_phase {
            game.state.step = Step::Upkeep;
        }
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let spell = spawn(&mut game, player, card, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert!(game.keywords(ally).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(
            game.keywords(ally).contains(Keywords::VIGILANCE),
            main_phase
        );
        assert_eq!(
            game.counter_count(ally, CounterKind::PlusOne),
            if main_phase { 2 } else { 0 }
        );
        assert!(!game.keywords(other).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(game.counter_count(other, CounterKind::PlusOne), 0);
        let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        assert!(!game.keywords(late).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn counter_then_mill_uses_the_stack_controller_even_if_the_spell_is_uncounterable() {
    const COLLAPSE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[
                Instruction::Counter,
                Instruction::mill(PlayerSet::TargetController, 3),
            ],
        ),
        ..CardRules::EMPTY
    };
    let collapse = Card::from_name("Negate").unwrap();
    let _scope = fixture_rules::activate(&[(collapse, &COLLAPSE)]);
    let player = Player::P0;
    let victim = player.other();
    for uncounterable in [false, true] {
        let mut game = scenario(victim);
        let target = put(
            &mut game,
            victim,
            if uncounterable { "Void Rend" } else { "Murder" },
            Zone::Hand,
        );
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, player, collapse, Zone::Hand);
        cast(&mut game, target, Some(Target::Card(bear)));
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Spell(target)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.library_card_count(victim), 5);
        assert_eq!(game.library_card_count(player), 8);
        assert_eq!(
            game.object_view(target).zone,
            if uncounterable {
                Zone::Stack
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn opposing_creature_tap_triggers_exclude_only_the_attack_declaration_tap() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OpponentCreatureTappedOutsideDeclaration,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        }],
        ..CardRules::EMPTY
    };
    let observer = Card::from_name("Impact Tremors").unwrap();
    let _scope = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    spawn(&mut game, player, observer, Zone::Battlefield);
    let attacker = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let controlled = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mana_creature = put(&mut game, other, "Llanowar Elves", Zone::Battlefield);
    let land = put(&mut game, other, "Forest", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    choose(
        &mut game,
        |action| matches!(action, Action::Attack { card } if *card == attacker),
    );
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(attacker).tapped);
    assert!(game.state.pending_triggers.is_empty());
    assert!(game.state.stack.is_empty());
    game.tap_objects_as(other, &[controlled, land, mana_creature, attacker]);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.library_card_count(player), 7);
}

#[test]
fn each_controlled_combat_hit_on_a_player_awards_loyalty_to_the_exact_source() {
    const CALLBACK: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfEnters,
                targets: TargetPlan::NONE,
                program: &[Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::ControlledCreatureCombatDamageAnyPlayer,
                    ability: 1,
                    once: false,
                }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::Loyalty,
                    1,
                )],
            },
        ],
        ..CardRules::EMPTY
    };
    let callback = Card::from_name("Grizzly Bears").unwrap();
    let _scope = fixture_rules::activate(&[(callback, &CALLBACK)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, callback, Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        other,
        "Kasmina, Enigmatic Mentor",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    cast(&mut game, source, None);
    settle(&mut game);

    let events = [
        (ally, Target::Player(other), true),
        (ally, Target::Card(walker), true),
        (second, Target::Player(other), true),
        (enemy, Target::Player(player), true),
        (second, Target::Player(other), false),
    ]
    .map(|(from, target, combat)| DamageEvent {
        source: game.damage_source(from),
        target,
        amount: 1,
        combat,
        preventable: true,
    });
    game.apply_damage_batch(&events);
    game.prepare_triggers();
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 2);
    game.apply_damage_batch(&events[..1]);
    game.prepare_triggers();
    game.move_object(source, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 0);
}

#[test]
fn each_players_actual_discard_count_creates_its_own_token_cohort() {
    const ZOMBIE: Card = Card::from_catalogue_id(5258);
    const AWAKEN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::Discard {
                    players: PlayerSet::Each,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::PerPlayer),
                },
                Instruction::CreateTokensForRememberedControllers(ZOMBIE),
            ],
        ),
        ..CardRules::EMPTY
    };
    let awaken = Card::from_name("Divination").unwrap();
    let _scope = fixture_rules::activate(&[(awaken, &AWAKEN)]);
    let player = Player::P0;
    let other = player.other();
    for protected in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Rest in Peace", Zone::Battlefield);
        if protected {
            let tamiyo = put(
                &mut game,
                other,
                "Tamiyo, Collector of Tales",
                Zone::Battlefield,
            );
            game.add_counter(tamiyo, CounterKind::Loyalty, 5);
        }
        let own = put(&mut game, player, "Forest", Zone::Hand);
        let theirs = [
            put(&mut game, other, "Island", Zone::Hand),
            put(&mut game, other, "Bear Cub", Zone::Hand),
        ];
        let spell = spawn(&mut game, player, awaken, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Discard { card: own });
        if !protected {
            for card in theirs {
                assert_eq!(game.object_view(own).zone, Zone::Hand);
                act(&mut game, Action::Discard { card });
            }
        }
        settle(&mut game);

        assert_eq!(game.object_view(own).zone, Zone::Exile);
        for id in theirs {
            assert_eq!(
                game.object_view(id).zone,
                if protected { Zone::Hand } else { Zone::Exile }
            );
        }
        for (seat, expected) in [(player, 1), (other, if protected { 0 } else { 2 })] {
            let tokens = game
                .state
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == seat
                        && object.card == ZOMBIE
                })
                .count();
            assert_eq!(tokens, expected);
        }
    }
}

#[test]
fn graveyard_sweep_exiles_only_current_creature_cards_from_battlefield_arrivals() {
    const CRY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2),
                Instruction::ExileCreatureCardsFromBattlefieldThisTurn,
                Instruction::ExileAllCreatureDeathsThisTurn,
            ],
        ),
        ..CardRules::EMPTY
    };
    let cry = Card::from_name("Divination").unwrap();
    let _scope = fixture_rules::activate(&[(cry, &CRY)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let prior = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let from_battlefield = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let recycled = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let future_death = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let lethal = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    game.move_object(from_battlefield, Zone::Graveyard);
    game.move_object(recycled, Zone::Graveyard);
    game.move_object(recycled, Zone::Hand);
    game.move_object(recycled, Zone::Graveyard);
    let spell = spawn(&mut game, player, cry, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(prior).zone, Zone::Graveyard);
    assert_eq!(game.object_view(recycled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(from_battlefield).zone, Zone::Exile);
    assert_eq!(game.object_view(lethal).zone, Zone::Exile);
    game.move_object(future_death, Zone::Graveyard);
    assert_eq!(game.object_view(future_death).zone, Zone::Exile);
    game.finish_cleanup();
    let later = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    game.move_object(later, Zone::Graveyard);
    assert_eq!(game.object_view(later).zone, Zone::Graveyard);
}

#[test]
fn the_followup_damage_selects_other_creatures_of_the_exact_target_controller() {
    const FLAMES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::damage(4),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::ControlledCreaturePowerAtLeast {
                            minimum: 4,
                            other: false,
                        },
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::DamageOtherCreaturesOfTargetController {
                    group: 0,
                    amount: 2,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let flames = Card::from_name("Shock").unwrap();
    let _scope = fixture_rules::activate(&[(flames, &FLAMES)]);
    let player = Player::P0;
    let other = player.other();
    for enabled in [false, true] {
        let mut game = scenario(player);
        let ally = put(
            &mut game,
            player,
            if enabled {
                "Colossal Dreadmaw"
            } else {
                "Bear Cub"
            },
            Zone::Battlefield,
        );
        let target = put(&mut game, other, "Colossal Dreadmaw", Zone::Battlefield);
        let other_target = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, player, flames, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.object_view(ally).damage, 0);
        assert_eq!(game.object_view(target).damage, 4);
        assert_eq!(
            game.object_view(other_target).zone,
            if enabled {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn temporary_stats_and_haste_apply_to_only_the_actual_reanimated_incarnation() {
    const REANIMATE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                1,
                TargetRelation::Opponent,
            ))),
            &[
                Instruction::ReturnGraveyardTargetsWithTemporaryStatsHasteAndDelayedSacrifice(
                    Stats {
                        power: 2,
                        toughness: 0,
                    },
                ),
            ],
        ),
        ..CardRules::EMPTY
    };
    let reanimate = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(reanimate, &REANIMATE)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, other, "Bear Cub", Zone::Graveyard);
    let spell = spawn(&mut game, player, reanimate, Zone::Hand);
    game.state.step = Step::End;
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, player);
    assert_eq!(game.stats(creature).power, 4);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.stats(creature).power, 2);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    game.move_object(creature, Zone::Exile);
    game.move_object(creature, Zone::Battlefield);
    assert_eq!(game.stats(creature).power, 2);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
    assert_eq!(game.object_view(creature).controller, other);
}

#[test]
fn a_keyword_damage_cohort_includes_only_the_selected_players_current_creatures() {
    const VOLLEY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::DESTROY,
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::OPPOSING_CREATURES,
                    predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                    effect: BattlefieldGroupEffect::Damage {
                        amount: AmountValue::Fixed(1),
                        players: GroupDamagePlayers::None,
                        target_amount: 0,
                        exile_if_dies: None,
                    },
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let volley = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(volley, &VOLLEY)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let target = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let ally = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let ground = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let first = put(&mut game, other, "Healer's Hawk", Zone::Battlefield);
        let second = put(&mut game, other, "Healer's Hawk", Zone::Battlefield);
        let spell = spawn(&mut game, player, volley, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        for id in [target, first, second] {
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        }
        for id in [ally, ground] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
            assert_eq!(game.object_view(id).damage, 0);
        }
    }
}
