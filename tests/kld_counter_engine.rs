use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

const GAIN_THREE: Instruction = Instruction::PutPlayerCountersScaled {
    players: PlayerSet::Controller,
    kind: ENERGY,
    amount: AmountValue::Fixed(3),
};

const VARIABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            GAIN_THREE,
            Instruction::MayPayVariablePlayerCounters {
                kind: ENERGY,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::PaidPlayerCounters),
        ],
    ),
    ..CardRules::EMPTY
};

const SCALED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            GAIN_THREE,
            Instruction::MayPayScaledPlayerCounters {
                kind: ENERGY,
                amount: AmountValue::TargetPermanentManaValue(0),
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerCountersReceived(ENERGY),
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};

const GIVEN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Opponent,
                kind: ENERGY,
                amount: AmountValue::Fixed(3),
            },
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Opponent,
                kind: PlayerCounterKind::Experience,
                amount: AmountValue::Fixed(3),
            },
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Opponent,
                kind: ENERGY,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};

const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutPlayerCountersWithSelf {
            players: PlayerSet::Opponent,
            kind: ENERGY,
            amount: 1,
            effects: &[SelfPlayerCounterTemplate {
                factor: 1,
                add: 0,
                redirect_to_opponent: false,
                redirect_kind: None,
                split: &[
                    PlayerCounterSplit {
                        to_opponent: false,
                        kind: None,
                        factor: 1,
                        add: 0,
                    },
                    PlayerCounterSplit {
                        to_opponent: false,
                        kind: None,
                        factor: 2,
                        add: 0,
                    },
                    PlayerCounterSplit {
                        to_opponent: true,
                        kind: None,
                        factor: 4,
                        add: 0,
                    },
                    PlayerCounterSplit {
                        to_opponent: false,
                        kind: None,
                        factor: 0,
                        add: 0,
                    },
                ],
            }],
        }],
    ),
    ..CardRules::EMPTY
};

fn settle_counter_triggers(game: &mut Game) {
    for _ in 0..24 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }))
            }
            Pending::Priority if !game.state.stack.is_empty() => act(game, Action::Pass),
            Pending::Priority => return,
            ref unexpected => panic!("unexpected trigger continuation {unexpected:?}"),
        }
    }
    panic!("counter triggers did not settle");
}

fn start_resolution(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn payment(amount: u64) -> Action {
    Action::ChoosePlayerCounterAmount { amount }
}

#[test]
fn variable_energy_uses_actual_balance_and_freezes_exact_payment() {
    let template = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(template, &VARIABLE)]);
    let payer = Player::P0;
    let mut game = scenario(payer);
    let spell = spawn(&mut game, payer, template, Zone::Hand);
    put(&mut game, payer, "Winding Constrictor", Zone::Battlefield);
    let prior = (u64::MAX / 2) + 4;
    game.state.players[payer.index()].add_player_counter(ENERGY, prior);
    game.state.players[payer.other().index()].add_player_counter(ENERGY, 11);
    cast(&mut game, spell, None);
    start_resolution(&mut game);
    assert_eq!(energy(&game, payer), prior + 4);

    let rows = game.legal_actions();
    assert!(rows.len() <= 4);
    assert!(
        rows.iter()
            .any(|action| serde_json::to_value(action).unwrap()["kind"]
                == "ChoosePlayerCounterAmount"),
        "expected a variable payment decision, got {rows:?}"
    );
    let minimum = payment(0);
    let maximum = payment(prior + 4);
    let indexed = rows.iter().position(|action| *action == minimum).unwrap();
    assert!(rows.contains(&maximum));
    reject(&mut game, payment(prior + 5));
    let raw = payment(19);
    assert!(!rows.contains(&raw));
    check_numeric_proposal(&game, raw.clone(), true);

    let before = game.snapshot();
    let mut skipped = game.clone();
    let mut raw_skip = game.clone();
    skipped
        .apply_index(payer, skipped.revision(), indexed)
        .unwrap();
    act(&mut raw_skip, minimum);
    assert_eq!(skipped.snapshot(), raw_skip.snapshot());
    assert_eq!(energy(&skipped, payer), prior + 4);
    assert_eq!(skipped.state.players[payer.index()].life, 20);

    act(&mut game, raw);
    assert_eq!(energy(&game, payer), prior + 4 - 19);
    assert_eq!(energy(&game, payer.other()), 11);
    assert_eq!(game.state.players[payer.index()].life, 39);
    game.restore(&before).unwrap();
    assert_eq!(game.snapshot(), before);
}

#[test]
fn scaled_energy_cost_can_pay_zero_even_when_gain_is_prevented() {
    let template = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(template, &SCALED)]);
    let payer = Player::P0;
    let mut game = scenario(payer);
    let spell = spawn(&mut game, payer, template, Zone::Hand);
    put(&mut game, payer.other(), "Solemnity", Zone::Battlefield);
    let target = put(&mut game, payer.other(), "Ornithopter", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(target)));
    start_resolution(&mut game);

    assert_eq!(energy(&game, payer), 0);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    );
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(energy(&game, payer), 0);
    assert_eq!(game.state.players[payer.index()].life, 22);
    assert_eq!(declined.state.players[payer.index()].life, 20);
}

#[test]
fn energy_observer_uses_actual_recipient_and_once_per_gain_event() {
    let spell = Card::from_name("Opt").unwrap();
    let watcher = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &GIVEN), (watcher, &OBSERVER)]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    let spell = spawn(&mut game, caster, spell, Zone::Hand);
    let wrong = spawn(&mut game, caster, watcher, Zone::Battlefield);
    let right = spawn(&mut game, caster.other(), watcher, Zone::Battlefield);
    let mut prohibited = game.clone();
    put(&mut prohibited, caster, "Solemnity", Zone::Battlefield);

    cast(&mut game, spell, None);
    settle_counter_triggers(&mut game);
    assert_eq!(energy(&game, caster.other()), 5);
    assert_eq!(stats(&game, right), (6, 6));
    assert_eq!(stats(&game, wrong), (2, 2));

    cast(&mut prohibited, spell, None);
    settle(&mut prohibited);
    assert_eq!(energy(&prohibited, caster.other()), 0);
    assert_eq!(stats(&prohibited, right), (2, 2));
    assert_eq!(stats(&prohibited, wrong), (2, 2));
}

#[test]
fn energy_receipts_preserve_distinct_positive_replacement_descendants() {
    let spell = Card::from_name("Opt").unwrap();
    let watcher = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SPLIT), (watcher, &OBSERVER)]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    let spell = spawn(&mut game, caster, spell, Zone::Hand);
    let diverted = spawn(&mut game, caster, watcher, Zone::Battlefield);
    let original = spawn(&mut game, caster.other(), watcher, Zone::Battlefield);

    cast(&mut game, spell, None);
    settle_counter_triggers(&mut game);
    assert_eq!(energy(&game, caster), 4);
    assert_eq!(energy(&game, caster.other()), 3);
    assert_eq!(stats(&game, diverted), (4, 4));
    assert_eq!(stats(&game, original), (6, 6));
}

const PERMANENT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledPermanentPlusOneCountersPlaced,
        &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::CounterPlacementAmount),
        ],
    )],
    ..CardRules::EMPTY
};

const ARTIFACT_WITH_COUNTER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::PlusOne, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const GROW_ARTIFACTS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::put_group_counters(
            BattlefieldGroup::ARTIFACTS,
            CounterKind::PlusOne,
            2,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn controlled_permanent_counters_include_nontoken_artifact_entry_and_each_group_recipient() {
    let observer = Card::from_name("Grizzly Bears").unwrap();
    let artifact = Card::from_name("Mind Stone").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (observer, &PERMANENT_OBSERVER),
        (artifact, &ARTIFACT_WITH_COUNTER),
        (spell, &GROW_ARTIFACTS),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let watcher = spawn(&mut game, player, observer, Zone::Battlefield);
    let opposing_watcher = spawn(&mut game, player.other(), observer, Zone::Battlefield);
    let first = spawn(&mut game, player, artifact, Zone::Battlefield);
    let second = spawn(&mut game, player, artifact, Zone::Hand);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    put(&mut game, player.other(), "Torpor Orb", Zone::Battlefield);

    let mut prohibited = game.clone();
    put(
        &mut prohibited,
        player.other(),
        "Solemnity",
        Zone::Battlefield,
    );
    cast(&mut prohibited, second, None);
    settle(&mut prohibited);
    assert_eq!(prohibited.counter_count(second, CounterKind::PlusOne), 0);
    assert_eq!(stats(&prohibited, watcher), (2, 2));
    assert_eq!(prohibited.state.players[player.index()].life, 20);

    cast(&mut game, second, None);
    settle_counter_triggers(&mut game);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, watcher), (4, 2));
    assert_eq!(game.state.players[player.index()].life, 21);

    cast(&mut game, spell, None);
    settle_counter_triggers(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 3);
    assert_eq!(stats(&game, watcher), (8, 2));
    // The opponent's Torpor Orb is also an artifact in this group.
    assert_eq!(stats(&game, opposing_watcher), (4, 2));
    assert_eq!(game.state.players[player.other().index()].life, 22);
    assert_eq!(game.state.players[player.index()].life, 25);
}

const COPY_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PERMANENT,
        ]))),
        &[Instruction::ChooseTargetExistingCounterKindToPut],
    ),
    ..CardRules::EMPTY
};

#[test]
fn choose_existing_counter_on_exact_permanent_or_player_before_later_placement() {
    let template = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(template, &COPY_COUNTER)]);
    let placer = Player::P0;
    let recipient = placer.other();
    let mut game = scenario(placer);
    let spell = spawn(&mut game, placer, template, Zone::Hand);
    let artifact = put(&mut game, recipient, "Mind Stone", Zone::Battlefield);
    put(
        &mut game,
        placer,
        "Vorinclex, Monstrous Raider",
        Zone::Battlefield,
    );
    game.add_counter(artifact, CounterKind::Charge, 1);
    game.add_counter(artifact, CounterKind::Shield, 2);
    let counters = &mut game.state.players[recipient.index()];
    counters.add_player_counter(ENERGY, 3);
    counters.add_player_counter(PlayerCounterKind::Experience, 2);
    let mut counterless = game.clone();
    let blank = put(&mut counterless, recipient, "Mind Stone", Zone::Battlefield);
    cast(&mut counterless, spell, Some(Target::Card(blank)));
    start_resolution(&mut counterless);
    assert_eq!(counterless.state.pending, Pending::Priority);

    let mut permanent = game.clone();
    cast(&mut permanent, spell, Some(Target::Card(artifact)));
    start_resolution(&mut permanent);
    reject(
        &mut permanent,
        Action::ChooseTargetExistingCounterKindToPut {
            counter: CounterKind::Hour,
        },
    );
    act(
        &mut permanent,
        Action::ChooseTargetExistingCounterKindToPut {
            counter: CounterKind::Charge,
        },
    );
    assert_eq!(permanent.counter_count(artifact, CounterKind::Charge), 3);
    assert_eq!(permanent.counter_count(artifact, CounterKind::Shield), 2);

    cast(&mut game, spell, Some(Target::Player(recipient)));
    start_resolution(&mut game);
    assert_eq!(game.actor(), Some(placer));
    reject(
        &mut game,
        Action::SelectTargetPlayerCounter {
            counter: PlayerCounterKind::Poison,
        },
    );
    let item = Action::SelectTargetPlayerCounter { counter: ENERGY };
    let rows = game.legal_actions();
    let index = rows
        .iter()
        .position(|action| *action == item)
        .unwrap_or_else(|| {
            panic!("expected existing player counter choices at resolution, got {rows:?}")
        });
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(placer, indexed.revision(), index)
        .unwrap();
    act(&mut game, item);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(energy(&game, recipient), 5);
    assert_eq!(energy(&game, placer), 0);
    assert_eq!(
        game.state.players[recipient.index()].player_counter(PlayerCounterKind::Experience),
        2
    );
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
}

const DISTRIBUTED_TRANSFER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::MoveControlledPlusOneCountersToSource],
    )],
    ..CardRules::EMPTY
};

#[test]
fn distributed_counter_movement_selects_nontargeted_donors_and_commits_one_placement() {
    let template = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(template, &DISTRIBUTED_TRANSFER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, template, Zone::Hand);
    let artifact = put(&mut game, player, "Mind Stone", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
    put(&mut game, player, "Winding Constrictor", Zone::Battlefield);
    let kind = CounterKind::PlusOne;
    game.add_counter(artifact, kind, 200);
    game.add_counter(creature, kind, 2);
    game.add_counter(opposing, kind, 7);
    let before_move = game.clone();
    cast(&mut game, source, None);
    start_resolution(&mut game);
    start_resolution(&mut game);
    let menu = game.legal_actions();
    let artifact = game.object_ref(artifact);
    let creature = game.object_ref(creature);
    let source = game.object_ref(source);
    let opposing = game.object_ref(opposing);
    let score = Action::ChooseEffectObject { object: artifact };
    assert!(
        menu.contains(&score),
        "the noncreature artifact is an eligible donor"
    );
    reject(&mut game, Action::ChooseEffectObject { object: source });
    reject(&mut game, Action::ChooseEffectObject { object: opposing });

    let mut none = game.clone();
    act(&mut none, Action::FinishTargetCounterRemoval);
    assert_eq!(none.counter_count(source.card, kind), 2);
    assert_eq!(none.counter_count(artifact.card, kind), 200);

    act(&mut game, score);
    let amount = |quantity| Action::ChooseCounterRemoval {
        counters: Counters::of(kind, quantity),
    };
    reject(&mut game, amount(201));
    check_numeric_proposal(&game, amount(119), true);
    act(&mut game, amount(119));
    act(&mut game, Action::ChooseEffectObject { object: creature });
    act(&mut game, amount(2));
    assert_eq!(game.counter_count(artifact.card, kind), 200);
    assert_eq!(game.counter_count(creature.card, kind), 2);
    assert!(
        game.observe(player.other())
            .distributed_counter_removal
            .is_none()
    );

    let checkpoint = game.snapshot();
    let finish = Action::FinishTargetCounterRemoval;
    let menu = game.legal_actions();
    let index = menu.iter().position(|action| *action == finish).unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, finish);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.counter_count(artifact.card, kind), 81);
    assert_eq!(game.counter_count(creature.card, kind), 0);
    assert_eq!(game.counter_count(opposing.card, kind), 7);
    assert_eq!(
        game.counter_count(source.card, kind),
        124,
        "initial two plus 121 moved together plus one Constrictor counter",
    );
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    let mut prohibited = before_move;
    put(
        &mut prohibited,
        player.other(),
        "Solemnity",
        Zone::Battlefield,
    );
    cast(&mut prohibited, source.card, None);
    settle(&mut prohibited);
    assert_eq!(prohibited.counter_count(artifact.card, kind), 200);
    assert_eq!(prohibited.counter_count(creature.card, kind), 2);
}

const SACRIFICE_AND_DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::TargetsExactlyX, Instruction::DESTROY],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeXPermanents,
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn announce_sacrifice_x(game: &mut Game, spell: CardId) {
    act(game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.decision_kind(),
        Some(DecisionKind::X),
        "the sacrifice count is declared before any targets and additional costs",
    );
}

#[test]
fn sacrifice_x_targets_distinct_creatures_independently_of_the_payment_group() {
    let template = Card::from_name("Tidy Conclusion").unwrap();
    let _rules = fixture_rules::activate(&[(template, &SACRIFICE_AND_DESTROY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    for _ in 0..5 {
        put(&mut game, player, "Swamp", Zone::Battlefield);
    }
    let spell = spawn(&mut game, player, template, Zone::Hand);
    let overlap = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let unpaid = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let victim = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let survivor = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);

    announce_sacrifice_x(&mut game, spell);
    let domain = game.legal_action_space().x_choice.unwrap();
    assert!(domain.contains(0));
    assert!(domain.contains(2));
    assert!(!domain.contains(3));
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    let target_overlap = Action::ChooseTarget {
        target: Target::Card(overlap),
    };
    act(&mut game, target_overlap.clone());
    reject(&mut game, target_overlap);
    reject(&mut game, Action::FinishTargets);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let overlap = game.object_ref(overlap);
    let unpaid = game.object_ref(unpaid);
    let mut selected_first = false;
    let mut selected_second = false;
    let mut auto_paid = false;
    for _ in 0..24 {
        if game.state.pending == Pending::Priority {
            break;
        }
        match game.state.pending {
            Pending::CastCosts { .. } => {
                choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }))
            }
            Pending::AdditionalCost { .. } => {
                let object = if selected_first {
                    selected_second = true;
                    unpaid
                } else {
                    selected_first = true;
                    overlap
                };
                act(&mut game, Action::ChooseAdditionalCost { object });
            }
            Pending::PayCosts { .. } => {
                let observation = game.observe(player);
                assert!(
                    observation.payment_request.is_some(),
                    "ordinary mana has a payment request before the sacrifice identities are chosen",
                );
                let attempt = observation.attempt.unwrap().attempt_id;
                let result = game
                    .auto_pay_mana(player, game.revision(), attempt, &AutoTapOptions::default())
                    .unwrap();
                assert!(
                    matches!(
                        result.status,
                        AutoTapStatus::Paid | AutoTapStatus::Completed
                    ),
                    "{result:?}"
                );
                assert_eq!(
                    result
                        .actions
                        .iter()
                        .filter(|action| matches!(action, Action::TapMana { .. }))
                        .count(),
                    5
                );
                auto_paid = true;
            }
            ref pending => panic!("unexpected declaration step {pending:?}"),
        }
    }
    assert!(selected_first && selected_second && auto_paid);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert_eq!(game.object_view(overlap.card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(unpaid.card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    settle_counter_triggers(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
}

#[test]
fn sacrifice_x_zero_needs_neither_a_target_nor_a_payment_chosen_object() {
    let template = Card::from_name("Tidy Conclusion").unwrap();
    let _rules = fixture_rules::activate(&[(template, &SACRIFICE_AND_DESTROY)]);
    let mut game = scenario(Player::P0);
    let spell = spawn(&mut game, Player::P0, template, Zone::Hand);
    announce_sacrifice_x(&mut game, spell);
    reject(&mut game, Action::ChooseX { value: 1 });
    act(&mut game, Action::ChooseX { value: 0 });
    for _ in 0..8 {
        if game.state.pending == Pending::Priority {
            break;
        }
        match game.state.pending {
            Pending::CastCosts { .. } => {
                choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }))
            }
            Pending::PayCosts { .. } => pay(&mut game),
            ref pending => panic!("X zero should not require object choices: {pending:?}"),
        }
    }
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    settle_counter_triggers(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn sacrifice_x_funding_reserves_creatures_needed_for_payment() {
    let template = Card::from_name("Tidy Conclusion").unwrap();
    let _rules = fixture_rules::activate(&[(template, &SACRIFICE_AND_DESTROY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    for _ in 0..4 {
        put(&mut game, player, "Swamp", Zone::Battlefield);
    }
    let skirk = put(&mut game, player, "Skirk Prospector", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = spawn(&mut game, player, template, Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let mut short = game.clone();
    let float_red = |game: &mut Game| {
        let donor = game.object_ref(skirk);
        choose(
            game,
            |action| matches!(action, Action::AnnounceMana { card, .. } if *card == skirk),
        );
        act(game, Action::ChooseAdditionalCost { object: donor });
        if game.object_view(skirk).zone == Zone::Battlefield {
            pay(game);
        }
        assert_eq!(game.object_view(skirk).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].mana[3], 1);
    };
    float_red(&mut short);

    announce_sacrifice_x(&mut short, spell);
    let no_spare = short.legal_action_space().x_choice.unwrap();
    assert!(no_spare.contains(0));
    assert!(!no_spare.contains(1));
    reject(&mut short, Action::ChooseX { value: 1 });

    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    reject(&mut game, announce);
    float_red(&mut game);
    announce_sacrifice_x(&mut game, spell);
    let with_spare = game.legal_action_space().x_choice.unwrap();
    assert!(with_spare.contains(1));
    assert!(!with_spare.contains(2));
}

#[test]
fn sacrifice_x_ordinary_donor_menus_share_the_funding_witness() {
    let template = Card::from_name("Tidy Conclusion").unwrap();
    let tap_observer = Card::from_name("Hill Giant").unwrap();
    const TAP_OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::ControlledPermanentBecomesTapped {
                kinds: CREATURE_KIND,
            },
            &[Instruction::draw(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (template, &SACRIFICE_AND_DESTROY),
        (tap_observer, &TAP_OBSERVER),
    ]);
    let player = Player::P0;

    for (own, unrelated, contended) in [
        (4, 4, false),
        (16, 4, false),
        (16, 48, false),
        (22, 48, true),
    ] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let swamps: Vec<_> = (0..5)
            .map(|_| put(&mut game, player, "Swamp", Zone::Battlefield))
            .collect();
        put(&mut game, player.other(), "Rule of Law", Zone::Battlefield);
        spawn(&mut game, player.other(), tap_observer, Zone::Battlefield);
        if contended {
            let mana_creature = Card::from_name("Elvish Mystic").unwrap();
            assert!(mana_creature.activation(0).mana_production().is_some());
            spawn(&mut game, player, mana_creature, Zone::Battlefield);
        }
        for _ in 0..unrelated {
            put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
        }
        let donors: Vec<_> = (0..own)
            .map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield))
            .collect();
        let spell = spawn(&mut game, player, template, Zone::Hand);
        announce_sacrifice_x(&mut game, spell);
        act(&mut game, Action::ChooseX { value: 2 });
        for &id in &donors[..2] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        for card in swamps {
            act(&mut game, Action::TapMana { card });
        }
        act(&mut game, Action::BeginOrderedCosts);
        let clause = game
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap();
        act(
            &mut game,
            Action::ChooseCastCost {
                clause: clause as u16,
            },
        );
        assert!(
            !game
                .state
                .announcing
                .as_ref()
                .unwrap()
                .cast_costs
                .as_ref()
                .unwrap()
                .mana_paid
        );

        let first = game.object_ref(donors[0]);
        let _ = Game::take_choice_checks();
        let menu = game.legal_action_space();
        let checks = Game::take_choice_checks();
        if contended {
            assert!(menu.manual_actions);
            assert!((1..=16).contains(&checks));
            let raw = Action::ChooseAdditionalCost {
                object: game.object_ref(*donors.last().unwrap()),
            };
            assert!(!menu.choices.contains(&raw));
            let mut exact = game.clone();
            act(&mut exact, raw);
            continue;
        }
        assert!(!menu.manual_actions);
        assert_eq!(checks, 0, "whole-world funding per donor");
        let menu = menu.choices;
        assert_eq!(
            menu.iter()
                .filter(|action| matches!(action, Action::ChooseAdditionalCost { .. }))
                .count(),
            own
        );
        act(&mut game, Action::ChooseAdditionalCost { object: first });
        reject(&mut game, Action::ChooseAdditionalCost { object: first });
        let _ = Game::take_choice_checks();
        assert_eq!(
            game.legal_actions()
                .iter()
                .filter(|action| matches!(action, Action::ChooseAdditionalCost { .. }))
                .count(),
            own - 1
        );
        assert_eq!(
            Game::take_choice_checks(),
            0,
            "whole-world funding per remaining donor"
        );
    }
}
