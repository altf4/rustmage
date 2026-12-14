use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn order(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}
fn next_turn(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    pass_pair(game);
}
fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut branch = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    branch
        .apply_index(branch.actor().unwrap(), branch.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}

const PROTECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantControlledCreaturesWithoutSubtypeUntilNextTurn {
                subtype: "Angel",
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn protection_remembers_only_current_non_angels_and_expires_at_the_casters_next_turn() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &PROTECT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let angel = put(&mut game, p, "Inspiring Overseer", Zone::Battlefield);
    let changeling = put(&mut game, p, "Mistwalker", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let has = |g: &Game, id| g.keywords(id).contains(Keywords::INDESTRUCTIBLE);
    assert!(has(&game, bear));
    for id in [angel, changeling, foreign, late] {
        assert!(!has(&game, id));
    }
    let nexus = put(&mut game, p, "Maskwood Nexus", Zone::Hand);
    cast(&mut game, nexus, None);
    settle(&mut game);
    assert!(game.object_view(bear).has_subtype("Angel"));
    assert!(has(&game, bear));
    next_turn(&mut game);
    assert_eq!(game.state.active, p.other());
    assert!(has(&game, bear));
    next_turn(&mut game);
    assert_eq!(game.state.active, p);
    assert!(!has(&game, bear));
}

const CONDITIONAL_DRAW: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
            condition: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Wizard"),
                basic: false,
                other: true,
                cards_only: false,
            }),
            ability: 0,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_dying_wizard_reads_its_granted_ability_before_simultaneous_departures() {
    let p = Player::P0;
    let wizard = Card::from_name("Academy Loremaster").unwrap();
    let _rules = fixture_rules::activate(&[(wizard, &CONDITIONAL_DRAW)]);
    for (own_wizards, extra_changeling, expected) in
        [(1, false, 0), (1, true, 1), (2, false, 2), (2, true, 2)]
    {
        let mut game = scenario(p);
        for _ in 0..own_wizards {
            spawn(&mut game, p, wizard, Zone::Battlefield);
        }
        put(&mut game, p.other(), "Mistwalker", Zone::Battlefield);
        if extra_changeling {
            put(&mut game, p, "Mistwalker", Zone::Battlefield);
        }
        let wrath = put(&mut game, p, "Day of Judgment", Zone::Hand);
        cast(&mut game, wrath, None);
        pass_pair(&mut game);
        order(&mut game);
        assert_eq!(game.state.stack.len(), expected);
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            expected as u64
        );
    }
}

const VORTEX: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(PlayerSet::Active, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::NoManaSpent,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(PlayerSet::CastingPlayer, 5)],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitLifeGainThisTurn(PlayerSet::Opponent)],
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const GAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_upkeep_uses_the_active_player_and_the_life_lock_starts_on_resolution() {
    let opt = Card::from_name("Opt").unwrap();
    let vortex = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(vortex, &VORTEX), (opt, &GAIN)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, vortex, Zone::Battlefield);
        game.begin_step(Step::Upkeep);
        game.give_priority();
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 19);
        assert_eq!(game.state.players[p.other().index()].life, 20);
        next_turn(&mut game);
        settle(&mut game);
        // Advancing from end step starts the next turn; move to its upkeep if it is still untap.
        if game.state.step == Step::Untap {
            game.begin_step(Step::Upkeep);
            game.give_priority();
            settle(&mut game);
        }
        assert_eq!(game.state.players[p.other().index()].life, 19);
        game.state.players[p.index()].mana = [0, 1, 0, 1, 0, 0];
        game.state.players[p.other().index()].mana = [0, 3, 0, 0, 0, 0];
        act(&mut game, Action::Pass);
        let activation = game
            .legal_actions()
            .into_iter()
            .find(|a| {
                matches!(a,
            Action::Activate { card: id, ability: 0, .. } if *id==source)
            })
            .unwrap();
        replay(&mut game, activation);
        act(&mut game, Action::Pass);
        let response = spawn(&mut game, p.other(), opt, Zone::Hand);
        cast(&mut game, response, None);
        pass_pair(&mut game);
        assert_eq!(game.state.players[p.other().index()].life, 22);
        settle(&mut game);
        for viewer in [p, p.other()] {
            assert!(game.observe(viewer).players[p.other().index()].cannot_gain_life_until_cleanup);
            assert!(!game.observe(viewer).players[p.index()].cannot_gain_life_until_cleanup);
        }
        game.gain_life(p.other(), 3);
        game.gain_life(p, 3);
        assert_eq!(game.state.players[p.other().index()].life, 22);
        assert_eq!(game.state.players[p.index()].life, 22);
        game.finish_cleanup();
        game.gain_life(p.other(), 3);
        assert_eq!(game.state.players[p.other().index()].life, 25);
    }
}

const FREE_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Permanent)],
    ),
    ..CardRules::EMPTY
};
const KICKER: ManaCost = ManaCost {
    colored: [0, 0, 0, 1, 0, 0],
    generic: 0,
};
const OPTIONAL_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        kicker_cost: Some(KICKER),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CONVOKE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_zero_mana_cast_is_counted_on_convoke_and_free_casts_but_paid_kicker_and_copies_do_not_count() {
    let opt = Card::from_name("Opt").unwrap();
    let p = Player::P0;
    let vortex = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (vortex, &VORTEX),
        (Card::Divination, &FREE_CAST),
        (Card::GrizzlyBears, &OPTIONAL_CREATURE),
        (Card::Shock, &CONVOKE),
        (opt, &COPY_SPELL),
    ]);
    let mut game = scenario(p);
    spawn(&mut game, p.other(), vortex, Zone::Battlefield);
    let optional = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let offer = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, offer, None);
    pass_pair(&mut game);
    let free = Action::CastFreeDuringResolution {
        object: game.object_ref(optional),
        face: CastFace::Normal,
    };
    for kicked in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, free.clone());
        replay(&mut branch, Action::ChooseKicker { pay: kicked });
        pay(&mut branch);
        if branch
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut branch, Action::FinishResolutionCasts);
        }
        settle(&mut branch);
        assert_eq!(
            branch.state.players[p.index()].life,
            if kicked { 20 } else { 15 }
        );
        assert_eq!(branch.state.players[p.other().index()].life, 20);
    }
    let mut game = scenario(p);
    spawn(&mut game, p, vortex, Zone::Battlefield);
    let goblin = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
    let bolt = spawn(&mut game, p.other(), Card::Shock, Zone::Hand);
    let copy = spawn(&mut game, p.other(), opt, Zone::Hand);
    game.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: bolt });
    act(&mut game, Action::BeginConvoke);
    let convoke = Action::ChooseConvoker {
        object: game.object_ref(goblin),
        contribution: convoke::ConvokeContribution::Red,
    };
    replay(&mut game, convoke);
    pay(&mut game);
    assert!(game.state.objects[goblin as usize].tapped);
    assert_eq!(game.state.stack.len(), 2);
    if game.actor() != Some(p.other()) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, copy, Some(Target::Spell(bolt)));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 15);
    assert_eq!(game.state.players[p.index()].life, 20);
}

const LANDFALL_ORDINAL: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfThisAbilityResolutionNumber { number: 1, skip: 1 },
                Instruction::GainLife(PlayerSet::Controller, 4),
                Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
                Instruction::AddMana(ManaProduction::Fixed([1, 1, 0, 1, 1, 0])),
                Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
                Instruction::DamagePlayersAndPermanents {
                    players: PlayerSet::Opponent,
                    permanent_controllers: PlayerSet::Opponent,
                    kinds: 64,
                    amount: AmountValue::Fixed(4),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
const REPEAT_LAND: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledLandEntry,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
const EXTRA_LANDS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlays(3)],
    }],
    ..CardRules::EMPTY
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
fn play_land(game: &mut Game, player: Player) {
    let land = spawn(game, player, Card::Forest, Zone::Hand);
    act(game, Action::PlayLand { card: land });
    order(game);
}

#[test]
fn additive_landfalls_and_an_ability_copy_count_only_when_they_resolve() {
    let opt = Card::from_name("Opt").unwrap();
    let p = Player::P0;
    let repeat = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LANDFALL_ORDINAL),
        (opt, &COPY_ABILITY),
        (Card::Shock, &COUNTER_ABILITY),
        (repeat, &REPEAT_LAND),
    ]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    for _ in 0..3 {
        spawn(&mut game, p, repeat, Zone::Battlefield);
    }
    let own = put(&mut game, p, "Tyvar, Jubilant Brawler", Zone::Battlefield);
    let opposing = put(
        &mut game,
        p.other(),
        "Tyvar, Jubilant Brawler",
        Zone::Battlefield,
    );
    for walker in [own, opposing] {
        game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    }
    let copy = spawn(&mut game, p, opt, Zone::Hand);
    let counter = spawn(&mut game, p, Card::Shock, Zone::Hand);
    play_land(&mut game, p);
    assert_eq!(game.state.stack.len(), 4);
    let packet = game.state.stack.last().unwrap().id;
    cast(&mut game, copy, Some(Target::Stack(packet)));
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    cast(&mut game, counter, Some(Target::Stack(packet)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 4);
    let baseline = game.state.players[p.index()].mana;
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 24);
    assert_eq!(game.state.players[p.index()].mana, baseline);
    pass_pair(&mut game);
    let expected = std::array::from_fn(|i| baseline[i] + [1, 1, 0, 1, 1, 0][i]);
    assert_eq!(game.state.players[p.index()].mana, expected);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 16);
    assert_eq!(game.counter_count(own, CounterKind::Loyalty), 6);
    assert_eq!(game.counter_count(opposing, CounterKind::Loyalty), 2);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 24);
    assert_eq!(game.state.players[p.other().index()].life, 16);
    assert_eq!(game.counter_count(opposing, CounterKind::Loyalty), 2);
    assert_eq!(game.state.players[p.index()].mana, expected);
}

#[test]
fn departed_landfall_uses_its_exact_source_and_the_turn_boundary_resets_the_ordinal() {
    let p = Player::P0;
    let support = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LANDFALL_ORDINAL),
        (support, &EXTRA_LANDS),
    ]);
    let mut game = scenario(p);
    spawn(&mut game, p, support, Zone::Battlefield);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    play_land(&mut game, p);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 24);
    play_land(&mut game, p);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(source)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    let before = game.state.players[p.index()].mana;
    settle(&mut game);
    assert_eq!(
        game.state.players[p.index()].mana,
        std::array::from_fn(|i| before[i] + [1, 1, 0, 1, 1, 0][i])
    );
    cast(&mut game, source, None);
    settle(&mut game);
    play_land(&mut game, p);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 28);
    next_turn(&mut game);
    next_turn(&mut game);
    game.begin_step(Step::Main1);
    game.give_priority();
    play_land(&mut game, p);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 32);
}
