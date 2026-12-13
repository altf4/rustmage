use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HALF: ReplacementSpec = ReplacementSpec::HalveCountersPlacedByOpponents;
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCountersPlacedByController {
    condition: StatValue::Fixed(1),
};
const PLUS: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::Permanent,
    kind: None,
    factor: 1,
    add: 1,
    effects_only: false,
};
const PRAETOR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, HALF)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE, HALF],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INCREMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PLUS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PLUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 2,
            max: 2,
        }),
        &[Instruction::PutCountersMixed {
            subject: Subject::Targets,
            amounts: &[
                (CounterKind::PlusOne, 3),
                (CounterKind::Charge, 1),
                (CounterKind::Shield, 4),
                (CounterKind::Stun, 0),
            ],
        }],
    ),
    ..CardRules::EMPTY
};
const PLAYER_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Each,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(3),
            },
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Each,
                kind: PlayerCounterKind::Poison,
                amount: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
fn identity(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn choose_replacement(game: &mut Game, source: CardId, ability: u16) {
    let action = Action::ChooseReplacement {
        source: game.object_ref(source),
        ability,
    };
    for _ in 0..12 {
        if game.legal_actions().contains(&action) {
            act(game, action);
            return;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(game, Action::Pass);
    }
    panic!("replacement choice never appeared");
}
fn priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}

#[test]
fn affected_controllers_independently_order_a_placers_halving_and_permanent_plus_one() {
    let provider = identity("Short Bow");
    let add = identity("Spare Dagger");
    let _rules = fixture_rules::activate(&[
        (provider, &PRAETOR),
        (add, &INCREMENT),
        (Card::Shock, &MIXED),
    ]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        let halve = spawn(&mut game, q, provider, Zone::Battlefield);
        let ours = spawn(&mut game, p, add, Zone::Battlefield);
        let theirs = spawn(&mut game, q, add, Zone::Battlefield);
        let a = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let b = put(&mut game, q, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &[Target::Card(a), Target::Card(b)]);
        for _ in 0..2 {
            act(&mut game, Action::Pass);
        }
        let action = Action::ChooseReplacement {
            source: game.object_ref(halve),
            ability: 1,
        };
        let view = game.observe(p);
        let i = view
            .actions
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let checkpoint = game.snapshot();
        assert_eq!(game.apply(q, action.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        let mut indexed = game.clone();
        indexed.apply_index(p, view.revision, i).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.actor(), Some(q));
        assert_eq!(game.counter_count(a, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(b, CounterKind::Shield), 0);
        choose_replacement(&mut game, theirs, 0);
        settle(&mut game);
        for (who, expected) in [(a, [2, 0, 3, 0]), (b, [2, 1, 2, 0])] {
            assert_eq!(
                [
                    CounterKind::PlusOne,
                    CounterKind::Charge,
                    CounterKind::Shield,
                    CounterKind::Stun
                ]
                .map(|k| game.counter_count(who, k)),
                expected
            );
        }
        indexed.restore(&checkpoint).unwrap();
        choose_replacement(&mut indexed, ours, 0);
        choose_replacement(&mut indexed, halve, 1);
        settle(&mut indexed);
        assert_eq!(indexed.counter_count(a, CounterKind::Charge), 1);
        assert_eq!(indexed.counter_count(b, CounterKind::Charge), 0);
    }
}

#[test]
fn player_counters_use_the_placer_even_when_both_players_receive_the_same_event() {
    let provider = identity("Short Bow");
    let opt = identity("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PRAETOR), (opt, &PLAYER_COUNTERS)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        spawn(&mut game, p, provider, Zone::Battlefield);
        let theirs = spawn(&mut game, p.other(), opt, Zone::Hand);
        let ours = spawn(&mut game, p, opt, Zone::Hand);
        priority(&mut game, p.other());
        cast(&mut game, theirs, None);
        settle(&mut game);
        for player in &game.state.players {
            assert_eq!(player.player_counter(PlayerCounterKind::Energy), 1);
            assert_eq!(player.player_counter(PlayerCounterKind::Poison), 0);
        }
        priority(&mut game, p);
        cast(&mut game, ours, None);
        settle(&mut game);
        for player in &game.state.players {
            assert_eq!(player.player_counter(PlayerCounterKind::Energy), 7);
            assert_eq!(player.player_counter(PlayerCounterKind::Poison), 2);
        }
    }
}

#[test]
fn halving_applies_to_entry_and_a_positive_loyalty_cost_that_becomes_zero() {
    let provider = identity("Short Bow");
    let planeswalker = identity("Kaito, Cunning Infiltrator");
    let _rules = fixture_rules::activate(&[(provider, &PRAETOR), (planeswalker, &WALKER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p.other(), provider, Zone::Battlefield);
    let walker = spawn(&mut game, p, planeswalker, Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    let activation = Action::AnnounceActivate {
        card: walker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activation.clone());
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(game.state.players[p.index()].life, 22);
    reject(&mut game, activation);
}

const SWEEP: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::PlusOne),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRemoveSourceCounter {
                kind: CounterKind::PlusOne,
                skip: 1,
            },
            Instruction::RemoveAllSourceCountersExileOtherNonlands(CounterKind::PlusOne),
        ],
    }],
    ..CardRules::EMPTY
};
const EXTRA_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const MAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5302),
            amount: 1,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn begin_upkeep(game: &mut Game) {
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
}
fn optional_choice(game: &mut Game) {
    for _ in 0..12 {
        if game
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            return;
        }
        assert!(!game.state.stack.is_empty());
        act(game, Action::Pass);
    }
    panic!("optional resolution choice never appeared");
}

#[test]
fn sarulf_resolves_with_the_live_counter_total_and_exiles_the_complete_nonland_cohort() {
    let p = Player::P1;
    let opt = identity("Opt");
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SWEEP),
        (opt, &EXTRA_COUNTER),
        (Card::Shock, &MAKE),
    ]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let cheap = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let three = spawn(
        &mut game,
        p.other(),
        identity("Spelunking"),
        Zone::Battlefield,
    );
    let four = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let extra = spawn(&mut game, p, opt, Zone::Hand);
    let make = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, make, None);
    settle(&mut game);
    let token = game
        .state
        .objects
        .iter()
        .position(|object| object.zone == Zone::Battlefield && object.is_token())
        .unwrap() as CardId;
    game.add_counter(source, CounterKind::PlusOne, 2);
    game.add_counter(source, CounterKind::Charge, 4);
    begin_upkeep(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    cast(&mut game, extra, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    optional_choice(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.counter_count(source, CounterKind::PlusOne), 3);
    assert_eq!(declined.object_view(three).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(source, CounterKind::Charge), 4);
    for survivor in [source, land, four] {
        assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    }
    for exiled in [cheap, three] {
        assert_eq!(game.object_view(exiled).zone, Zone::Exile);
    }
    assert_ne!(game.object_view(token).zone, Zone::Battlefield);
}

#[test]
fn a_counterless_or_departed_source_cannot_offer_or_pay_sarulfs_cost() {
    let p = Player::P0;
    let opt = identity("Opt");
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    const REMOVE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::RemoveAllCountersFrom(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SWEEP),
        (opt, &BLINK),
        (Card::Shock, &REMOVE),
    ]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let survivor = put(&mut game, p.other(), "Llanowar Elves", Zone::Battlefield);
    begin_upkeep(&mut game);
    assert!(game.state.stack.is_empty());
    game.add_counter(source, CounterKind::PlusOne, 2);
    begin_upkeep(&mut game);
    for response in [opt, Card::Shock] {
        let mut branch = game.clone();
        let spell = spawn(&mut branch, p, response, Zone::Hand);
        cast(&mut branch, spell, Some(Target::Card(source)));
        settle(&mut branch);
        assert_eq!(branch.counter_count(source, CounterKind::PlusOne), 0);
        assert_eq!(branch.object_view(survivor).zone, Zone::Battlefield);
        assert!(branch.state.stack.is_empty());
    }
}

const ELVES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Elf"),
    basic: false,
    other: false,
    cards_only: false,
};
const ANY_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const OPPOSING_CREATURE: TargetRule = TargetRule::Object {
    kinds: 1,
    relation: 1,
    zone: TargetZone::Battlefield,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const STRIKER: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Remove counters",
                targets: one(ANY_PERMANENT),
                program: &[Instruction::RemoveTargetCountersForCount(ELVES)],
            },
            SpellMode {
                text: "Reduce power and toughness",
                targets: one(OPPOSING_CREATURE),
                program: &[Instruction::GrowScaled {
                    subject: Subject::Targets,
                    amount: AmountValue::Stat(StatValue::Count(ELVES)),
                    power: -1,
                    toughness: -1,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

#[test]
fn thornmantle_counts_current_elves_at_resolution_and_demands_all_available_counters_up_to_that_count()
 {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::LlanowarElves, &STRIKER)]);
    let mut game = scenario(p);
    let companion = spawn(&mut game, p, identity("Dwynen's Elite"), Zone::Battlefield);
    spawn(&mut game, p, identity("Dwynen's Elite"), Zone::Battlefield);
    spawn(
        &mut game,
        p.other(),
        identity("Dwynen's Elite"),
        Zone::Battlefield,
    );
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(victim, CounterKind::PlusOne, 3);
    game.add_counter(victim, CounterKind::Shield, 1);
    let removal = put(&mut game, p.other(), "Murder", Zone::Hand);
    let source = spawn(&mut game, p, Card::LlanowarElves, Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let checkpoint = game.snapshot();
    for mode in 0..2 {
        game.restore(&checkpoint).unwrap();
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        priority(&mut game, p.other());
        cast(&mut game, removal, Some(Target::Card(companion)));
        if mode == 1 {
            settle(&mut game);
            assert_eq!(stats(&game, victim), (4, 4));
            continue;
        }
        for _ in 0..12 {
            if game.counter_removal_domain().is_some() {
                break;
            }
            act(&mut game, Action::Pass);
        }
        let domain = game.counter_removal_domain().unwrap();
        assert_eq!((domain.minimum, domain.maximum), (2, Some(2)));
        assert_eq!(domain.recipient, game.object_ref(victim));
        reject(
            &mut game,
            Action::ChooseCounterRemoval {
                counters: Counters::of(CounterKind::PlusOne, 1),
            },
        );
        reject(
            &mut game,
            Action::ChooseCounterRemoval {
                counters: Counters::of(CounterKind::PlusOne, 3),
            },
        );
        reject(
            &mut game,
            Action::ChooseCounterRemoval {
                counters: Counters::of(CounterKind::Shield, 2),
            },
        );
        let mut selected = Counters::of(CounterKind::PlusOne, 1);
        selected.add(CounterKind::Shield, 1);
        assert!(game.counter_removal_domain().unwrap().contains(&selected));
        let action = Action::ChooseCounterRemoval { counters: selected };
        let mut indexed = game.clone();
        for choice in [
            Action::SelectTargetCounter {
                counter: CounterKind::Shield,
            },
            Action::SelectTargetCounter {
                counter: CounterKind::PlusOne,
            },
            Action::FinishTargetCounterRemoval,
        ] {
            let view = indexed.observe(p);
            let index = view
                .actions
                .iter()
                .position(|candidate| candidate == &choice)
                .unwrap();
            indexed.apply_index(p, view.revision, index).unwrap();
        }
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(game.counter_count(victim, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
    }
    game.restore(&checkpoint).unwrap();
    let sparse = put(&mut game, p, "Spare Dagger", Zone::Battlefield);
    game.add_counter(sparse, CounterKind::Charge, 1);
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(sparse),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    for _ in 0..6 {
        if game.counter_removal_domain().is_some() {
            break;
        }
        act(&mut game, Action::Pass);
    }
    let domain = game.counter_removal_domain().unwrap();
    assert_eq!((domain.minimum, domain.maximum), (1, Some(1)));
    act(
        &mut game,
        Action::ChooseCounterRemoval {
            counters: Counters::of(CounterKind::Charge, 1),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(sparse, CounterKind::Charge), 0);
}

const RING_TOKEN: Card = Card::from_catalogue_id(5302);
const RING: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Night,
                amount: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Night),
                minimum: 8,
                skip: 2,
            },
            Instruction::RemoveAllSourceCounters(CounterKind::Night),
            Instruction::CreateTokens {
                token: RING_TOKEN,
                amount: 8,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
fn created_rings(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && object.card == RING_TOKEN
        })
        .count()
}

#[test]
fn the_ring_checks_replaced_night_counters_and_removes_them_all_only_during_its_own_upkeep_trigger()
{
    let p = Player::P1;
    let ring = identity("Spare Dagger");
    let provider = identity("Short Bow");
    let _rules = fixture_rules::activate(&[(ring, &RING), (provider, &PRAETOR)]);
    for owner in [p, p.other()] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, ring, Zone::Battlefield);
        spawn(&mut game, owner, provider, Zone::Battlefield);
        game.add_counter(source, CounterKind::Night, 7);
        game.add_counter(source, CounterKind::Charge, 4);
        game.state.active = p.other();
        begin_upkeep(&mut game);
        assert!(game.state.stack.is_empty());
        game.state.active = p;
        begin_upkeep(&mut game);
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::Night),
            if owner == p { 0 } else { 7 }
        );
        assert_eq!(created_rings(&game, p), if owner == p { 8 } else { 0 });
        assert_eq!(game.counter_count(source, CounterKind::Charge), 4);
    }
}

#[test]
fn a_returned_ring_uses_the_departed_incarnations_last_counter_total_without_changing_the_new_ring()
{
    let p = Player::P0;
    let ring = identity("Spare Dagger");
    let opt = identity("Opt");
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            one(ANY_PERMANENT),
            &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    const NIGHT: CardRules = CardRules {
        effect: Effect::Spell(
            one(ANY_PERMANENT),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Night,
                amount: 1,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(ring, &RING), (opt, &BLINK), (Card::Shock, &NIGHT)]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, ring, Zone::Battlefield);
    let old = game.object_ref(source);
    let blink = spawn(&mut game, p, opt, Zone::Hand);
    let extra = spawn(&mut game, p, Card::Shock, Zone::Hand);
    game.add_counter(source, CounterKind::Night, 7);
    begin_upkeep(&mut game);
    let checkpoint = game.snapshot();
    for at_eight in [false, true] {
        game.restore(&checkpoint).unwrap();
        if at_eight {
            cast(&mut game, extra, Some(Target::Card(source)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.counter_count(source, CounterKind::Night), 8);
            assert_eq!(created_rings(&game, p), 0);
        }
        cast(&mut game, blink, Some(Target::Card(source)));
        settle(&mut game);
        assert_ne!(game.object_ref(source), old);
        assert_eq!(game.counter_count(source, CounterKind::Night), 0);
        assert_eq!(created_rings(&game, p), if at_eight { 8 } else { 0 });
    }
}

#[test]
fn opposing_vorinclex_effects_let_the_affected_player_choose_zero_or_one_poison() {
    const POISON: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AddPoison(PlayerSet::Opponent, 1)],
        ),
        ..CardRules::EMPTY
    };
    let provider = identity("Short Bow");
    let opt = identity("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PRAETOR), (opt, &POISON)]);
    let active = Player::P0;
    for placer in [active, active.other()] {
        let affected = placer.other();
        let mut game = scenario(active);
        let doubling = spawn(&mut game, placer, provider, Zone::Battlefield);
        let halving = spawn(&mut game, affected, provider, Zone::Battlefield);
        let spell = spawn(&mut game, placer, opt, Zone::Hand);
        priority(&mut game, placer);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(affected));
        let checkpoint = game.snapshot();
        for double_first in [false, true] {
            game.restore(&checkpoint).unwrap();
            let (first, slot) = if double_first {
                (doubling, 0)
            } else {
                (halving, 1)
            };
            choose_replacement(&mut game, first, slot);
            settle(&mut game);
            assert_eq!(
                game.state.players[affected.index()].player_counter(PlayerCounterKind::Poison),
                u64::from(double_first)
            );
            assert_eq!(
                game.state.players[placer.index()].player_counter(PlayerCounterKind::Poison),
                0
            );
        }
    }
}
