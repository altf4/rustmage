//! Shared Core Set 2019 black and red rules.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

#[test]
fn gold_corpse_and_phylactery_use_distinct_named_counter_storage_and_actions() {
    let kinds = [
        CounterKind::Gold,
        CounterKind::Corpse,
        CounterKind::Phylactery,
    ];
    let mut counters = Counters::of(CounterKind::Hit, 1);
    for (index, kind) in kinds.into_iter().enumerate() {
        counters.add(kind, index as u64 + 2);
        let action = Action::ChooseTargetCounterKindToPut { counter: kind };
        let wire = serde_json::to_value(&action).unwrap();
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), action);
        assert!(kind.is_named());
    }
    let wire = serde_json::to_value(&counters).unwrap();
    assert_eq!(
        wire["named"],
        serde_json::json!([["Hit", 1], ["Gold", 2], ["Corpse", 3], ["Phylactery", 4]])
    );
    assert_eq!(serde_json::from_value::<Counters>(wire).unwrap(), counters);
}

const CHOSEN_X_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::DamageChosenX {
            unpreventable_at: 5,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        uncounterable_x_minimum: Some(5),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn cast_with_x(game: &mut Game, spell: CardId, value: u32, target: Target) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value });
    act(game, Action::ChooseTarget { target });
    pay(game);
}

#[test]
fn chosen_x_threshold_is_local_to_the_exact_spell_and_damage_event() {
    let definition = Card::from_name("Electrodominance").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_X_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        for value in [4, 5] {
            let mut game = scenario(player);
            let opponent = player.other();
            let victim = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
            game.add_counter(victim, CounterKind::Shield, 1);
            let spell = spawn(&mut game, player, definition, Zone::Hand);
            let response = put(&mut game, opponent, "Counterspell", Zone::Hand);
            cast_with_x(&mut game, spell, value, Target::Card(victim));

            let mut countered = game.clone();
            act(&mut countered, Action::Pass);
            cast(&mut countered, response, Some(Target::Spell(spell)));
            settle(&mut countered);
            assert_eq!(
                countered.counter_count(victim, CounterKind::Shield),
                u64::from(value == 4)
            );
            assert_eq!(
                countered.object_view(victim).damage,
                if value == 4 { 0 } else { 5 }
            );

            settle(&mut game);
            assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
            assert_eq!(
                game.object_view(victim).damage,
                if value == 4 { 0 } else { 5 }
            );

            let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
            game.add_counter(second, CounterKind::Shield, 1);
            let shock = put(&mut game, player, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Card(second)));
            settle(&mut game);
            assert_eq!(game.object_view(second).zone, Zone::Battlefield);
            assert_eq!(game.object_view(second).damage, 0);
        }
    }
}

#[test]
fn copied_chosen_x_spell_keeps_both_thresholds_after_the_original_returns_to_hand() {
    let player = Player::P0;
    let opponent = player.other();
    let definition = Card::from_name("Electrodominance").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_X_DAMAGE)]);
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, definition, Zone::Hand);
    let copier = put(&mut game, player, "Narset's Reversal", Zone::Hand);
    let response = put(&mut game, opponent, "Counterspell", Zone::Hand);
    let victim = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    game.add_counter(victim, CounterKind::Shield, 1);
    cast_with_x(&mut game, spell, 5, Target::Card(victim));
    cast(&mut game, copier, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    let copy = game.state.stack.iter().find(|item| item.is_copy).unwrap();
    assert_eq!(copy.x, Some(5));
    let copy = Target::Stack(copy.id);
    assert_eq!(game.actor(), Some(player));
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(copy));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 5);
}

const TARGET_PLAYER_AND_BOARD_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::DamageTargetPlayerAndTheirCreatures {
            group: 0,
            player_amount: 3,
            creature_amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_player_target_takes_damage_together_with_only_their_live_creatures() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TARGET_PLAYER_AND_BOARD_DAMAGE)]);
    let caster = Player::P0;
    for recipient in [caster, caster.other()] {
        let mut game = scenario(caster);
        let creature = put(&mut game, recipient, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, recipient.other(), "Bear Cub", Zone::Battlefield);
        let late = put(
            &mut game,
            recipient.other(),
            "Hill Giant",
            Zone::Battlefield,
        );
        let spell = put(&mut game, caster, "Shock", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(recipient),
            },
        );
        pay(&mut game);
        let late_ref = game.object_ref(late);
        game.change_controller(late_ref, recipient);
        settle(&mut game);
        assert_eq!(game.state.players[recipient.index()].life, 17);
        assert_eq!(game.state.players[recipient.other().index()].life, 20);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.object_view(late).damage, 1);
        assert_eq!(game.object_view(opposing).damage, 0);
    }
}

#[test]
fn rounded_up_life_losses_commit_for_both_players_before_loss_observers() {
    const HALF: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseHalfLifeRoundedUp(PlayerSet::Each)],
        ),
        ..CardRules::EMPTY
    };
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::When {
                event: &TriggerCondition::LifeLost {
                    relation: CastRelation::Opponent,
                },
                guard: StepGuard::Threshold {
                    value: StepValue::Life,
                    minimum: None,
                    maximum: Some(9),
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let observe = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &HALF), (observe, &OBSERVER)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        game.state.players[caster.index()].life = 13;
        game.state.players[caster.other().index()].life = 19;
        spawn(&mut game, caster.other(), observe, Zone::Battlefield);
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.players[caster.index()].life, 6);
        assert_eq!(game.state.players[caster.other().index()].life, 9);
        assert_eq!(
            game.state.players[caster.other().index()].cards_drawn_this_turn,
            1
        );
    }
}

#[test]
fn attack_or_block_end_step_guard_uses_the_exact_incarnation_on_both_turns() {
    const HELLION_GUARD: CardRules = CardRules {
        effect: Effect::Creature(7, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                guard: StepGuard::SourceAttackedOrBlockedThisTurn,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ShuffleSourceIntoOwnerLibrary],
        }],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(source, &HELLION_GUARD)]);
    let active = Player::P0;
    for is_attacker in [false, true] {
        let mut game = scenario(active);
        let owner = if is_attacker { active } else { active.other() };
        let guarded = spawn(&mut game, owner, source, Zone::Battlefield);
        let attacker = if is_attacker {
            guarded
        } else {
            put(&mut game, active, "Hill Giant", Zone::Battlefield)
        };
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        if !is_attacker {
            act(
                &mut game,
                Action::Block {
                    attacker,
                    blocker: guarded,
                },
            );
        }
        act(&mut game, Action::FinishBlockers);

        let mut new_incarnation = game.clone();
        new_incarnation.move_object(guarded, Zone::Exile);
        new_incarnation.move_object(guarded, Zone::Battlefield);
        for branch in [&mut game, &mut new_incarnation] {
            branch.begin_step(Step::End);
            branch.prepare_triggers();
            settle(branch);
        }
        assert_eq!(game.object_view(guarded).zone, Zone::Library);
        assert!(game.state.players[owner.index()].library.contains(&guarded));
        assert_eq!(new_incarnation.object_view(guarded).zone, Zone::Battlefield);
    }
}

#[test]
fn own_hand_cast_guard_uses_the_resolving_controller_and_actual_cast_receipt() {
    const OWN_HAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::IfCastFromOwnHand { skip: 1 },
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 10, 0, 0])),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &OWN_HAND)]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    let spell = put(&mut game, caster, "Shock", Zone::Hand);
    cast(&mut game, spell, None);

    let mut changed = game.clone();
    changed.state.stack.last_mut().unwrap().controller = caster.other();
    let before = changed.state.players[caster.other().index()].mana;
    settle(&mut changed);
    assert_eq!(changed.state.players[caster.other().index()].mana, before);

    let mut copied = game.clone();
    let copier = put(&mut copied, caster, "Narset's Reversal", Zone::Hand);
    cast(&mut copied, copier, Some(Target::Spell(spell)));
    let before = copied.state.players[caster.index()].mana;
    act(&mut copied, Action::Pass);
    act(&mut copied, Action::Pass);
    if copied.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut copied, Action::FinishStackTargets);
    }
    settle(&mut copied);
    assert_eq!(copied.object_view(spell).zone, Zone::Hand);
    assert_eq!(copied.state.players[caster.index()].mana, before);

    let before = game.state.players[caster.index()].mana[3];
    settle(&mut game);
    assert_eq!(game.state.players[caster.index()].mana[3], before + 10);
}

#[test]
fn death_baron_grants_deathtouch_to_a_controlled_noncreature_kindred_zombie() {
    let player = Player::P0;
    let mut game = scenario(player);
    let lord = put(&mut game, player, "Death Baron", Zone::Battlefield);
    let owned = put(&mut game, player, "Boggart Mischief", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Boggart Mischief",
        Zone::Battlefield,
    );
    for card in [owned, foreign] {
        let mut recipe = CopyRecipe::new(game.object_view(card).card);
        recipe.replacement_subtype = Some(CreatureType::from_name("Zombie").unwrap());
        let object = game.object_ref(card);
        game.set_copy_recipe(object, recipe);
        assert!(game.has_subtype(card, "Zombie"));
        assert!(!game.is_creature(card));
    }
    assert!(game.keywords(owned).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(foreign).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(lord).contains(Keywords::DEATHTOUCH));
    game.move_object(lord, Zone::Exile);
    assert!(!game.keywords(owned).contains(Keywords::DEATHTOUCH));
}

#[test]
fn x_reanimation_keeps_an_exact_departure_replacement_without_the_source_or_counter() {
    const REANIMATOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfAttacks,
                targets: TargetPlan::NONE,
                program: &[Instruction::PayXReflexive { ability: 1 }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueExactly {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 1,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    amount: AmountValue::ChosenX,
                    value: None,
                })),
                program: &[
                    Instruction::ReturnGraveyardTargetsWithCounterAndExileOnExit(
                        CounterKind::Corpse,
                    ),
                ],
            },
        ],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &REANIMATOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let wrong_amount = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let wrong_owner = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    for wrong in [wrong_amount, wrong_owner] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(creature, CounterKind::Corpse), 1);
    assert!(game.object_view(creature).exile_on_exit);
    game.remove_all_counters(creature);

    for attempted in [Zone::Hand, Zone::Graveyard, Zone::Library, Zone::Exile] {
        let mut branch = game.clone();
        branch.move_object(creature, attempted);
        assert_eq!(branch.object_view(creature).zone, Zone::Exile);
        branch.move_object(creature, Zone::Battlefield);
        assert!(!branch.object_view(creature).exile_on_exit);
        branch.move_object(creature, Zone::Graveyard);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
    }
}

#[test]
fn creature_spell_power_ranges_dispatch_one_trigger_at_each_committed_boundary() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::CreaturePowerRange {
                        minimum: 4,
                        maximum: 6,
                    },
                    ordinal: None,
                },
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
                program: &[Instruction::Damage(4)],
            },
            TriggeredAbility {
                condition: TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::CreaturePowerAtLeast(7),
                    ordinal: None,
                },
                targets: TargetPlan::NONE,
                program: &[Instruction::DamageBattlefieldAndTargets {
                    filters: &[BattlefieldFilter {
                        kinds: 1 | PLANESWALKER_KIND,
                        relation: 1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    players: Some(PlayerSet::Opponent),
                    amount: 4,
                    target_amount: 0,
                }],
            },
        ],
        ..CardRules::EMPTY
    };
    const FOUR: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        ..CardRules::EMPTY
    };
    const SEVEN: CardRules = CardRules {
        effect: Effect::Creature(7, 7),
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Rest in Peace").unwrap();
    let four = Card::from_name("Bear Cub").unwrap();
    let seven = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &OBSERVER), (four, &FOUR), (seven, &SEVEN)]);
    let caster = Player::P0;
    for (name, power) in [
        ("Hill Giant", 3),
        ("Bear Cub", 4),
        ("Colossal Dreadmaw", 6),
        ("Grizzly Bears", 7),
    ] {
        let mut game = scenario(caster);
        spawn(&mut game, caster, watcher, Zone::Battlefield);
        let opposing_creature = put(&mut game, caster.other(), "Hill Giant", Zone::Battlefield);
        let allied_creature = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, caster, name, Zone::Hand);
        cast(&mut game, spell, None);
        if (4..=6).contains(&power) {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(caster.other()),
                },
            );
        }
        assert_eq!(game.state.stack.len(), if power == 3 { 1 } else { 2 });
        settle(&mut game);
        assert_eq!(
            game.state.players[caster.other().index()].life,
            if power == 3 { 20 } else { 16 }
        );
        assert_eq!(
            game.object_view(opposing_creature).zone,
            if power == 7 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.object_view(allied_creature).damage, 0);
    }
}

#[test]
fn graveyard_return_characteristics_are_additive_at_the_prospective_and_actual_entry() {
    const BLACK_ZOMBIE: CharacteristicAddition = CharacteristicAddition {
        card_types: 0,
        creature_types: &["Zombie"],
        colors: 1 << ChoiceColor::Black.index(),
        duration: AnimationDuration::Permanent,
    };
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[Instruction::ReturnGraveyardTargetsWithCharacteristics(
                BLACK_ZOMBIE,
            )],
        ),
        ..CardRules::EMPTY
    };
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithColor(
                    ChoiceColor::Black,
                )),
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::PermanentEntersYou {
                    kinds: 1,
                    subtype: Some("Zombie"),
                    nontoken: false,
                    include_source: false,
                },
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
            },
        ],
        ..CardRules::EMPTY
    };
    let player = Player::P0;
    let observer = Card::from_name("Rest in Peace").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN), (observer, &OBSERVER)]);
    let mut game = scenario(player);
    spawn(&mut game, player, observer, Zone::Battlefield);
    let card = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    let spell = put(&mut game, player, "Shock", Zone::Hand);

    let mut proposal = game.entry_move(card, Zone::Battlefield, false);
    proposal.controller = player;
    proposal.return_modification = Some((
        ReturnKind::Characteristics(BLACK_ZOMBIE),
        game.object_ref(spell),
    ));
    let projected = game
        .ghost_entry_preview(&proposal.replacement_preview())
        .unwrap();
    let expected_colors = (1 << ChoiceColor::Red.index()) | BLACK_ZOMBIE.colors;
    assert_eq!(projected.colors, expected_colors);
    assert!(projected.has_subtype("Giant"));
    assert!(projected.has_subtype("Zombie"));

    cast(&mut game, spell, Some(Target::Card(card)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for _ in 0..2 {
        if let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        {
            act(&mut game, action);
        }
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    let returned = game.object_view(card);
    assert_eq!(returned.colors, expected_colors);
    assert_eq!(returned.controller, player);
    assert_eq!(returned.owner, player.other());
    assert!(returned.has_subtype("Giant") && returned.has_subtype("Zombie"));

    game.move_object(card, Zone::Exile);
    game.move_object(card, Zone::Battlefield);
    assert!(!game.has_subtype(card, "Zombie"));
    assert_eq!(game.object_view(card).colors, 1 << ChoiceColor::Red.index());
}

#[test]
fn up_to_two_untargeted_creature_returns_can_choose_both_from_the_same_graveyard() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            &[
                Instruction::Destroy,
                Instruction::ChooseGraveyardReturnFromEitherUpTo(2),
            ],
        ),
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, source, Zone::Hand);
    let killed = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let old = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, player.other(), "Forest", Zone::Graveyard);
    cast(&mut game, spell, Some(Target::Card(killed)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(killed).zone, Zone::Graveyard);
    let select = |game: &Game, card| Action::SelectGraveyardReturn {
        object: game.object_ref(card),
    };
    let denied_land = select(&game, land);
    reject(&mut game, denied_land);

    let mut none = game.clone();
    act(&mut none, Action::FinishGraveyardReturn);
    settle(&mut none);
    assert_eq!(none.object_view(killed).zone, Zone::Graveyard);
    assert_eq!(none.object_view(old).zone, Zone::Graveyard);

    let first = select(&game, killed);
    act(&mut game, first.clone());
    reject(&mut game, first);
    assert_eq!(game.object_view(killed).zone, Zone::Graveyard);

    let mut only_one = game.clone();
    act(&mut only_one, Action::FinishGraveyardReturn);
    settle(&mut only_one);
    assert_eq!(only_one.object_view(killed).controller, player);
    assert_eq!(only_one.object_view(old).zone, Zone::Graveyard);

    let second = select(&game, old);
    act(&mut game, second);
    settle(&mut game);
    for card in [killed, old] {
        let returned = game.object_view(card);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!(returned.controller, player);
        assert_eq!(returned.owner, player.other());
    }
}

#[test]
fn live_graveyard_subtype_casts_include_later_cards_and_kindred_spells_with_normal_costs() {
    const PERMISSION: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
                "Zombie",
            )],
        ),
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PERMISSION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Walking Corpse", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Walking Corpse", Zone::Graveyard);
        let other = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let changeling = put(&mut game, player, "Crib Swap", Zone::Library);
        let grant = spawn(&mut game, player, provider, Zone::Hand);
        cast(&mut game, grant, None);
        settle(&mut game);
        game.move_object(grant, Zone::Exile);
        let permission = game.observe(player).paid_graveyard_cast_permissions[0];
        let proposal = |game: &Game, card| Action::AnnounceGraveyardPaid {
            object: game.object_ref(card),
            permission: permission.id,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        };
        assert_eq!(permission.spell_subtype, Some("Zombie"));
        for denied in [foreign, other, changeling] {
            let denied_cast = proposal(&game, denied);
            reject(&mut game, denied_cast);
        }
        let mut empty_pool = game.clone();
        empty_pool.state.players[player.index()].mana = [0; 6];
        let unfunded_cast = proposal(&empty_pool, first);
        reject(&mut empty_pool, unfunded_cast);

        let action = proposal(&game, first);
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);

        game.move_object(changeling, Zone::Graveyard);
        let action = proposal(&game, changeling);
        act(&mut game, action);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Exile);
        assert_eq!(game.object_view(changeling).zone, Zone::Graveyard);
        assert_eq!(
            game.observe(player).paid_graveyard_cast_permissions.len(),
            1
        );
        game.finish_cleanup();
        assert!(
            game.observe(player)
                .paid_graveyard_cast_permissions
                .is_empty()
        );
    }
}

#[test]
fn subtype_planeswalker_activation_observes_loyalty_mana_and_departing_nonloyalty_sources() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AbilityActivatedOfPlaneswalkerSubtype("Sarkhan"),
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[Instruction::Damage(1)],
        }],
        ..CardRules::EMPTY
    };
    const TEMPLATE: ActivatedAbility = ActivatedAbility {
        cost: ActivationCost::ZERO,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    };
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ActivatedAbility {
                cost: ActivationCost {
                    loyalty: Some(1),
                    ..ActivationCost::ZERO
                },
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
                ..TEMPLATE
            },
            ActivatedAbility {
                program: &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 0, 1, 0, 0,
                ]))],
                ..TEMPLATE
            },
            ActivatedAbility {
                cost: ActivationCost {
                    sacrifice: true,
                    ..ActivationCost::ZERO
                },
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
                ..TEMPLATE
            },
        ],
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Bear Cub").unwrap();
    let walker = Card::from_name("Sarkhan the Masterless").unwrap();
    let other_walker = Card::from_name("Karn, the Great Creator").unwrap();
    let _rules = fixture_rules::activate(&[
        (watcher, &OBSERVER),
        (walker, &WALKER),
        (other_walker, &WALKER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let own = spawn(&mut game, player, walker, Zone::Battlefield);
    let non_sarkhan = spawn(&mut game, player, other_walker, Zone::Battlefield);
    spawn(&mut game, player, watcher, Zone::Battlefield);
    spawn(&mut game, player.other(), watcher, Zone::Battlefield);
    game.add_counter(own, CounterKind::Loyalty, 4);
    game.add_counter(non_sarkhan, CounterKind::Loyalty, 4);
    let activate = |card, ability| Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    };

    act(&mut game, activate(non_sarkhan, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 20);

    for ability in [0, 1, 2] {
        if ability == 1 {
            choose(
                &mut game,
                |action| matches!(action, Action::ActivateMana { card, ability: 1, .. } if *card == own),
            );
        } else {
            act(&mut game, activate(own, ability));
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
        }
        assert_eq!(game.actor(), Some(player));
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        settle(&mut game);
        assert_eq!(
            game.state.players[player.other().index()].life,
            19 - i128::from(ability)
        );
    }
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

const COUNTER_BEARING_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::StateControllerLacksPermanentWithCounter(
            CounterKind::Phylactery,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeAbilitySource],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::PutCounterOnControlledPermanent {
            kinds: 16,
            counter: CounterKind::Phylactery,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn entry_counter_choice_is_nontargeted_and_the_latched_state_trigger_still_sacrifices() {
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COUNTER_BEARING_ENTRY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let wrong_owner = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let wrong_kind = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::EntryValue { player });
    assert_eq!(game.object_view(source).zone, Zone::Stack);
    let choose = |game: &Game, card| Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(game.object_ref(card)),
    };
    for invalid in [wrong_owner, wrong_kind] {
        let action = choose(&game, invalid);
        reject(&mut game, action);
    }
    reject(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Declined,
        },
    );
    let action = choose(&game, artifact);
    act(&mut game, action);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(artifact, CounterKind::Phylactery), 2);
    assert_eq!(game.counter_count(source, CounterKind::Phylactery), 0);

    game.move_object(artifact, Zone::Exile);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.add_counter(wrong_kind, CounterKind::Phylactery, 1);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn a_simultaneous_artifact_entrant_cannot_receive_the_existing_permanent_counter() {
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COUNTER_BEARING_ENTRY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Arcane Signet", Zone::Hand);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let moves = [artifact, source].map(|card| game.entry_move(card, Zone::Battlefield, false));
    game.stage_entries(moves.into(), None);
    assert!(!game.advance_entries());
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(artifact, CounterKind::Phylactery), 0);
}

const CHOSEN_LAND_BLANKER_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::BlankOpposingNamedLands,
        StaticAbilityFragment::LandMana {
            recipients: LandManaRecipients::OpposingSourceChosenName,
            production: ManaProduction::any_color(1),
        },
    ],
}];

const CHOSEN_LAND_BLANKER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: CHOSEN_LAND_BLANKER_GROUP,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonbasicLandCardName),
        static_ability_groups: CHOSEN_LAND_BLANKER_GROUP,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn chosen_opposing_lands_lose_subtypes_and_abilities_even_during_entry() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_LAND_BLANKER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Hand);
        let own_gate = put(&mut game, player, "Gateway Plaza", Zone::Battlefield);
        let existing = put(&mut game, opponent, "Gateway Plaza", Zone::Battlefield);
        let entrant = put(&mut game, opponent, "Gateway Plaza", Zone::Hand);
        let other = put(&mut game, opponent, "Rakdos Guildgate", Zone::Battlefield);
        let choose_name = |name| Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(rustmage_core::CardName::from_name(name).unwrap()),
        };
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.pending, Pending::EntryValue { player });
        reject(&mut game, choose_name("Forest"));
        reject(&mut game, choose_name("Shock"));
        act(&mut game, choose_name("Gateway Plaza"));
        settle(&mut game);

        assert!(game.object_view(own_gate).has_subtype("Gate"));
        assert!(game.object_view(other).has_subtype("Gate"));
        assert!(!game.object_view(existing).has_subtype("Gate"));
        assert_eq!(game.object_view(existing).kinds & 2, 2);
        let movement = game.entry_move(entrant, Zone::Battlefield, false);
        game.stage_entries(vec![movement], None);
        assert!(!game.advance_entries());
        game.prepare_triggers();
        assert!(game.state.stack.is_empty());
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        assert!(!game.object_view(entrant).tapped);
        assert!(!game.object_view(entrant).has_subtype("Gate"));

        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(opponent));
        let source_ref = game.object_ref(source);
        assert_eq!(
            game.legal_actions()
                .iter()
                .filter(|action| matches!(action, Action::TapGrantedMana {
                    card, grantor, ..
                } if *card == entrant && *grantor == source_ref))
                .count(),
            5
        );
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == entrant)
        }));
        let existing_ref = game.object_ref(existing);
        game.change_controller(existing_ref, player);
        assert!(game.object_view(existing).has_subtype("Gate"));
        game.move_object(source, Zone::Graveyard);
        assert!(game.object_view(entrant).has_subtype("Gate"));
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::TapGrantedMana { grantor, .. } if *grantor == source_ref)
        }));
    }
}

#[test]
fn graveyard_subtype_action_visit_shares_live_type_providers_and_entry_values() {
    const PERMISSION: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
                "Zombie",
            )],
        ),
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PERMISSION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let grant = spawn(&mut game, player, provider, Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    let permission = game.observe(player).paid_graveyard_cast_permissions[0].id;
    let leylines = [player, player.other()].map(|seat| {
        let card = put(
            &mut game,
            seat,
            "Leyline of Transformation",
            Zone::Battlefield,
        );
        let exact = game.object_ref(card);
        (card, exact)
    });
    let zombie = EntryChoiceValue::CreatureType(CreatureType::from_name("Zombie").unwrap());
    let bear = EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap());
    game.set_entry_value(leylines[0].1, bear);
    game.set_entry_value(leylines[1].1, zombie);
    let late = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let action = Action::AnnounceGraveyardPaid {
        object: game.object_ref(late),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, action.clone());
    game.set_entry_value(leylines[0].1, zombie);
    assert!(game.legal_actions().contains(&action));
    game.move_object(leylines[0].0, Zone::Exile);
    reject(&mut game, action);

    let count = 96;
    for _ in 0..count {
        put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let unrelated = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let exact = game.object_ref(unrelated);
        game.set_entry_value(exact, bear);
    }
    Game::take_relation_reads();
    let actions = game.legal_actions();
    let reads = Game::take_relation_reads();
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::AnnounceGraveyardPaid { .. }))
    );
    assert!(
        reads < count * 12,
        "the menu read {reads} relation rows for {count} choices"
    );
}

#[test]
fn graveyard_dragon_entry_trigger_uses_exact_source_and_optional_red_payment() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::PermanentEntersYou {
                    kinds: 0,
                    nontoken: false,
                    subtype: Some("Dragon"),
                    include_source: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        colored: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                    },
                    skip: 1,
                },
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        }],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RETURN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Graveyard);
        let original = game.object_ref(source);
        let from_hand = spawn(&mut game, player, definition, Zone::Hand);
        let dragon = put(&mut game, player, "Shivan Dragon", Zone::Hand);
        let bear = put(&mut game, player, "Bear Cub", Zone::Hand);
        let opposing_dragon = put(&mut game, player.other(), "Shivan Dragon", Zone::Hand);
        let moves = [dragon, bear, opposing_dragon]
            .map(|card| game.entry_move(card, Zone::Battlefield, false));
        game.stage_entries(moves.into(), None);
        assert!(!game.advance_entries());
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].source().unwrap().object, original);

        let red = Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        };
        let pass_pair = |game: &mut Game| {
            act(game, Action::Pass);
            act(game, Action::Pass);
        };
        let mut stale = game.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        assert_ne!(stale.object_ref(source), original);
        pass_pair(&mut stale);
        if matches!(stale.state.pending, Pending::ResolutionMana { .. }) {
            act(&mut stale, red.clone());
        }
        settle(&mut stale);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);

        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.object_ref(source), original);
        act(&mut game, red);
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Hand);
        assert_eq!(game.object_view(from_hand).zone, Zone::Hand);
    }
}

#[test]
fn named_land_queries_share_provider_and_recipient_indexes_across_wide_boards() {
    use rustmage_core::engine::ability_world::TEST_ENTRY_READS;

    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_LAND_BLANKER)]);
    let player = Player::P0;
    for (providers, unrelated_count) in [(12, 96), (36, 96), (36, 192)] {
        let mut game = scenario(player);
        let opponent = player.other();
        let garden = put(&mut game, player, "Gateway Plaza", Zone::Battlefield);
        let unrelated = put(&mut game, player, "Forest", Zone::Battlefield);
        let namer = spawn(&mut game, opponent, definition, Zone::Battlefield);
        let namer_ref = game.object_ref(namer);
        let choose =
            |name| EntryChoiceValue::CardName(rustmage_core::CardName::from_name(name).unwrap());
        game.set_entry_value(namer_ref, choose("Gateway Plaza"));
        for _ in 0..providers {
            let provider = spawn(&mut game, opponent, definition, Zone::Battlefield);
            let exact = game.object_ref(provider);
            game.set_entry_value(exact, choose("Rakdos Guildgate"));
        }
        for _ in 0..unrelated_count {
            put(&mut game, player, "Forest", Zone::Battlefield);
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
        }
        Game::take_type_reads();
        let menu = game.legal_actions();
        let reads = Game::take_type_reads();
        assert!(menu.contains(&Action::TapMana { card: unrelated }));
        let grant = Action::TapGrantedMana {
            card: garden,
            grantor: namer_ref,
            production: [0, 0, 0, 1, 0, 0],
        };
        assert!(menu.contains(&grant));
        let allowance = 16 * (providers + unrelated_count);
        assert!(
            reads < allowance,
            "{reads} name, recipient, and type-index reads exceeded {allowance} on {providers} providers and {unrelated_count} unrelated pairs",
        );

        // A standalone subtype query has no outer menu cache. It still
        // reads each provider timestamp and entry value only once.
        Game::take_type_reads();
        TEST_ENTRY_READS.set(0);
        assert!(!game.has_subtype(garden, "Gate"));
        let types = Game::take_type_reads();
        let choices = TEST_ENTRY_READS.replace(0);
        let allowance = 6 * (providers + 1);
        assert!(
            types < allowance,
            "standalone subtype query read {types} type rows"
        );
        assert!(
            choices < allowance,
            "standalone subtype query read {choices} entry values"
        );
        let mut indexed = game.clone();
        let index = menu.iter().position(|action| action == &grant).unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, grant);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn named_land_grants_follow_the_played_back_face_and_timestamp() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CHOSEN_LAND_BLANKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let mut providers = Vec::new();
    let choice =
        EntryChoiceValue::CardName(rustmage_core::CardName::from_name("Tangled Vale").unwrap());
    for _ in 0..2 {
        let source = spawn(&mut game, player.other(), definition, Zone::Battlefield);
        let exact = game.object_ref(source);
        game.set_entry_value(exact, choice);
        providers.push(exact);
    }
    let face = put(&mut game, player, "Tangled Florahedron", Zone::Hand);
    act(&mut game, Action::PlayLandBack { card: face });
    let land = game.object_view(face);
    assert_eq!(land.name, "Tangled Vale");
    assert_eq!(land.controller, player);
    assert!(!land.tapped);
    let mana = |grantor| Action::TapGrantedMana {
        card: face,
        grantor,
        production: [0, 0, 0, 1, 0, 0],
    };
    let menu = game.legal_actions();
    assert!(menu.contains(&mana(providers[1])));
    assert!(!menu.contains(&mana(providers[0])));
    game.move_object(providers[1].card, Zone::Graveyard);
    assert!(game.legal_actions().contains(&mana(providers[0])));
    game.move_object(providers[0].card, Zone::Graveyard);
    assert!(game.legal_actions().iter().any(|action| matches!(
        action,
        Action::ActivateMana { card, production: [0, 0, 0, 0, 1, 0], .. } if *card == face
    )));
}
