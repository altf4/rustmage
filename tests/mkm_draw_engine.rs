//! Completed draws, temporary abilities, and the empty-library replacement.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const LIBRARY_EMPTY: StatValue = StatValue::ControllerLibraryEmpty;
const EMPTY_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(10),
    toughness: Some(10),
    own_turn: false,
    condition: Some(LIBRARY_EMPTY),
};
const EMPTY_KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::VIGILANCE);
const CONUNDRUM: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::HEXPROOF,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SkipEmptyLibraryDraws],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::SourceConditionalKeywords {
                    condition: LIBRARY_EMPTY,
                    keywords: EMPTY_KEYWORDS,
                },
                StaticAbilityFragment::BaseStatSetter(0, EMPTY_BASE),
            ],
        },
    ],
    extras: &CardExtras {
        base_stat_setter: Some(EMPTY_BASE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DRAW_THREE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
const DRAW_AND_BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
const DRAW_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

const ANALYST: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEFENDER,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const MEMORY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::CardsDrawnThisTurn,
                minimum: Some(2),
                maximum: None,
            },
            event: &TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Stat(StatValue::CardsDrawnAfterFirstThisTurn),
        }],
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

#[test]
fn empty_draws_are_replaced_only_for_the_live_controller() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CONUNDRUM),
        (named("Quick Study"), &DRAW_THREE),
        (named("Opt"), &DRAW_AND_BOUNCE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let draw = put(&mut game, player, "Quick Study", Zone::Hand);
    let draw_and_bounce = put(&mut game, player, "Opt", Zone::Hand);
    let library = game.state.players[player.index()].library.clone();
    for &card in &library[..library.len() - 1] {
        game.move_object(card, Zone::Exile);
    }
    assert_eq!(stats(&game, source), (2, 5));
    assert!(!game.object_view(source).keywords.intersects(EMPTY_KEYWORDS));

    let mut left_during_resolution = game.clone();
    cast(
        &mut left_during_resolution,
        draw_and_bounce,
        Some(Target::Card(source)),
    );
    settle(&mut left_during_resolution);
    assert_eq!(left_during_resolution.object_view(source).zone, Zone::Hand);
    assert_eq!(left_during_resolution.outcome(), None);
    assert_eq!(
        left_during_resolution.state.players[player.index()].cards_drawn_this_turn,
        1
    );
    cast(&mut left_during_resolution, draw, None);
    settle(&mut left_during_resolution);
    assert_eq!(
        left_during_resolution.outcome(),
        Some(Outcome::Winner(player.other()))
    );

    let mut stolen = game.clone();
    let reference = stolen.object_ref(source);
    stolen.record_control(reference, player.other(), None);
    cast(&mut stolen, draw, None);
    settle(&mut stolen);
    assert_eq!(stolen.outcome(), Some(Outcome::Winner(player.other())));

    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, source), (10, 10));
    assert!(game.object_view(source).keywords.contains(EMPTY_KEYWORDS));
    game.add_counter(source, CounterKind::PlusOne, 1);
    assert_eq!(stats(&game, source), (11, 11));
    game.move_object(library[0], Zone::Library);
    assert_eq!(stats(&game, source), (3, 6));
    assert!(!game.object_view(source).keywords.intersects(EMPTY_KEYWORDS));
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
}

#[test]
fn the_second_draw_changes_abilities_and_combat_counts_completed_draws_live() {
    let memory = named("Authority of the Consuls");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ANALYST),
        (memory, &MEMORY),
        (named("Opt"), &DRAW_ONE),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let analyst = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let first = put(&mut game, player, "Opt", Zone::Hand);
    let second = put(&mut game, player, "Opt", Zone::Hand);
    let third = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, first, None);
    pass_pair(&mut game);
    assert!(game.state.stack.is_empty());
    assert!(
        game.object_view(analyst)
            .keywords
            .contains(Keywords::DEFENDER)
    );

    cast(&mut game, second, None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let keywords = game.object_view(analyst).keywords;
    assert!(!keywords.contains(Keywords::DEFENDER));
    assert!(keywords.contains(Keywords::VIGILANCE));

    spawn(&mut game, player, memory, Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(analyst),
        },
    );
    cast(&mut game, third, None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.counter_count(analyst, CounterKind::PlusOne), 2);

    game.begin_step(Step::End);
    pass_pair(&mut game);
    let keywords = game.object_view(analyst).keywords;
    assert!(keywords.contains(Keywords::DEFENDER));
    assert!(!keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn empty_library_skip_coalesces_overlapping_count_only_draw_replacements() {
    let spell = named("Quick Study");
    let _rules = fixture_rules::activate(&[(spell, &DRAW_ONE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Living Conundrum", Zone::Battlefield);
    let quantum = put(&mut game, player, "Quantum Riddler", Zone::Battlefield);
    let doubler = put(&mut game, player, "Vnwxt, Verbose Host", Zone::Battlefield);
    game.state.players[player.index()].speed = 4;
    for id in game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
    let draw = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, draw, None);
    let mut unprotected = game.clone();
    unprotected.move_object(source, Zone::Graveyard);
    pass_pair(&mut unprotected);
    let order = unprotected.observe(player).actions;
    for card in [quantum, doubler] {
        let source = unprotected.object_ref(card);
        assert!(order.contains(&Action::ChooseDrawReplacement { source }));
    }
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert!(!game.state.players[player.index()].attempted_empty_draw);
}

const OPPONENT_DRAW_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::OpponentCardsDrawnThisTurn,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const DRAW_REDUCTION_GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(0, CastFilter::Any)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(
            0,
            OPPONENT_DRAW_REDUCTION,
        )],
    },
];
const DRAW_REDUCTION_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: DRAW_REDUCTION_GROUPS,
    extras: &CardExtras {
        static_ability_groups: DRAW_REDUCTION_GROUPS,
        cast_timing_grants: &[CastFilter::Any],
        cost_reductions: &[OPPONENT_DRAW_REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn opponent_draw_reduction_updates_the_projected_generic_cost_for_multiple_routes() {
    let bear = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(bear, &DRAW_REDUCTION_PROVIDER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let flashback = put(&mut game, player, "Think Twice", Zone::Graveyard);
    let x_spell = put(&mut game, player, "Outrageous Robbery", Zone::Hand);
    game.state.active = opponent;
    game.state.step = Step::End;
    game.state.players[player.index()].mana = [0; 6];

    // Draw history precedes the continuous effect and excludes the controller's draws.
    game.draw_many(player, 3);
    game.draw_many(opponent, 1);
    let provider = spawn(&mut game, player, bear, Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    game.draw_many(opponent, 1);
    let mut departed = game.clone();
    departed.move_object(provider, Zone::Graveyard);
    reject(&mut departed, announce.clone());
    let mut no_blue = game.clone();
    no_blue.move_object(island, Zone::Graveyard);
    reject(&mut no_blue, announce.clone());

    let mut with_flashback = game.clone();
    act(
        &mut with_flashback,
        Action::AnnounceFlashback { card: flashback },
    );
    act(&mut with_flashback, Action::TapMana { card: island });
    pay(&mut with_flashback);
    let receipt = with_flashback.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.method, receipt.payment),
        (CastMethod::Flashback, [0, 1, 0, 0, 0, 0])
    );

    let mut with_x = game.clone();
    with_x.move_object(island, Zone::Graveyard);
    with_x.state.players[player.index()].mana = [0, 0, 2, 0, 0, 0];
    act(&mut with_x, Action::AnnounceCast { card: x_spell });
    reject(&mut with_x, Action::ChooseX { value: 3 });
    act(&mut with_x, Action::ChooseX { value: 2 });
    act(
        &mut with_x,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut with_x);
    let chosen = with_x.state.stack.last().unwrap();
    assert_eq!(chosen.x, Some(2));
    assert_eq!(chosen.cast.unwrap().payment, [0, 0, 2, 0, 0, 0]);

    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == announce)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, announce.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, announce);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, Action::TapMana { card: island });
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.method, receipt.payment),
        (CastMethod::Normal, [0, 1, 0, 0, 0, 0])
    );
    assert!(game.object_view(island).tapped);
}

const SPELL_TIMING_SETUP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantSorceryFlashThisTurn,
            Instruction::CopyNextInstantSorcery { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::Fixed(2),
            retarget: true,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn temporary_sorcery_timing_coexists_with_next_spell_copy_and_expires_at_cleanup() {
    let instant = named("Opt");
    let _rules = fixture_rules::activate(&[(instant, &SPELL_TIMING_SETUP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    game.state.priority = player;
    game.state.step = Step::End;
    let setup = spawn(&mut game, player, instant, Zone::Hand);
    let first = put(&mut game, player, "Divination", Zone::Hand);
    let second = put(&mut game, player, "Divination", Zone::Hand);
    let mana = put(&mut game, player, "Forest", Zone::Hand);
    let adventure = put(&mut game, player, "Mosswood Dreadknight", Zone::Hand);
    let opponent_spell = put(&mut game, opponent, "Divination", Zone::Hand);
    let announce = Action::AnnounceCast { card: first };
    reject(&mut game, announce.clone());
    reject(&mut game, Action::AnnounceAdventure { card: adventure });
    cast(&mut game, setup, None);
    settle(&mut game);
    assert!(
        game.observe(player).players[player.index()]
            .turn_cast_grants
            .unwrap()
            .sorcery_flash
    );
    reject(
        &mut game,
        Action::AnnounceCast {
            card: opponent_spell,
        },
    );
    act(&mut game, Action::Pass);
    reject(&mut game, Action::PlayLand { card: mana });
    reject(&mut game, Action::AnnounceCast { card: adventure });
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceAdventure { card: adventure })
    );
    act(&mut game, announce);
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.state.stack.iter().filter(|item| item.is_copy).count(),
        2
    );
    settle(&mut game);
    act(&mut game, Action::Pass);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: second })
    );

    let turn = game.state.turn;
    for _ in 0..4 {
        if game.state.turn != turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_ne!(game.state.turn, turn);
    assert!(!game.cast_timing_granted(player, game.object_ref(second), named("Divination")));
}
