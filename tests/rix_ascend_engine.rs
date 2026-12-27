//! The city's blessing is acquired in actual play before triggers and SBAs.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BLESSING: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};
const BLESSED_ACTIVATION: ActivationGuard = ActivationGuard::StatAtLeast {
    value: StatValue::HasCitysBlessing,
    minimum: 1,
};
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const ASCEND: StaticAbilityGroup = StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Ascend],
};
const ASCENDING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[ASCEND],
    ..CardRules::EMPTY
};
const COUNTS_THEN_DRAWS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSING,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const COUNT_GROWTH: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::HasCitysBlessing,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};
const GROWING_ASCENDER: CardRules = CardRules {
    static_groups: &[
        ASCEND,
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, COUNT_GROWTH)],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[COUNT_GROWTH],
        ..CardExtras::EMPTY
    },
    ..ASCENDING_CREATURE
};
const FRAGILE_ASCENDER: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: BLESSING,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..ASCENDING_CREATURE
};
const GUARDED_LAND: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[ASCEND],
    activated: &[ActivatedAbility {
        guard: BLESSED_ACTIVATION,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
const SLIME: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesWithoutSubtypeWithCounter {
        subtype: "Horror",
        counter: CounterKind::Slime,
    },
    condition: None,
    power: Some(LiveStatValue::Fixed(2)),
    toughness: Some(LiveStatValue::Fixed(2)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const SACRIFICE_MANA: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveLiveAbilities(SLIME),
            StaticAbilityFragment::LiveBase(0, SLIME),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[SLIME],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 1 << 4,
            amount: &StatValue::HasCitysBlessing,
        })],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn controlled_blessing(game: &Game, player: Player) -> bool {
    let own = game.observe(player).players[player.index()].citys_blessing;
    let opposing = game.observe(player.other()).players[player.index()].citys_blessing;
    assert_eq!(own, opposing, "the designation is public");
    own
}

fn forests(game: &mut Game, player: Player, number: usize) {
    for _ in 0..number {
        put(game, player, "Forest", Zone::Battlefield);
    }
}

#[test]
fn a_tenth_land_awards_the_blessing_without_priority_and_unlocks_an_activation() {
    let _rules = fixture_rules::activate(&[(card("Reliquary Tower"), &GUARDED_LAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let ascender = put(&mut game, player, "Reliquary Tower", Zone::Battlefield);
    forests(&mut game, player, 8);
    let tenth = put(&mut game, player, "Forest", Zone::Hand);
    let destroy = put(&mut game, player, "Demolish", Zone::Hand);
    let draw = Action::AnnounceActivate {
        card: ascender,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(!controlled_blessing(&game, player));
    reject(&mut game, draw.clone());
    act(&mut game, Action::PlayLand { card: tenth });
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.stack.is_empty());
    assert!(controlled_blessing(&game, player));
    assert!(!controlled_blessing(&game, player.other()));
    act(&mut game, draw);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(ascender).tapped);

    cast(&mut game, destroy, Some(Target::Card(ascender)));
    settle(&mut game);
    assert_eq!(game.object_view(ascender).zone, Zone::Graveyard);
    assert!(controlled_blessing(&game, player));
}

#[test]
fn spell_ascend_uses_resolving_board_and_reapplies_before_its_next_instruction() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &COUNTS_THEN_DRAWS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    forests(&mut game, player, 9);
    let tenth = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let bounce = put(&mut game, player.other(), "Unsummon", Zone::Hand);
    assert!(!controlled_blessing(&game, player));
    cast(&mut game, spell, None);
    assert!(!controlled_blessing(&game, player));
    let mut interrupted = game.clone();
    let prior_hand = game.hand_count(player);
    settle(&mut game);
    assert!(controlled_blessing(&game, player));
    assert_eq!(game.hand_count(player), prior_hand + 1);

    act(&mut interrupted, Action::Pass);
    cast(&mut interrupted, bounce, Some(Target::Card(tenth)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(tenth).zone, Zone::Hand);
    assert!(!controlled_blessing(&interrupted, player));
    assert_eq!(interrupted.hand_count(player), prior_hand + 1);
}

#[test]
fn the_tenth_permanents_blessed_power_and_intervening_trigger_are_observed() {
    let _rules = fixture_rules::activate(&[
        (Card::LlanowarElves, &GROWING_ASCENDER),
        (Card::GrizzlyBears, &FRAGILE_ASCENDER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    forests(&mut game, player, 8);
    put(&mut game, player, "Garruk's Uprising", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    cast(&mut game, elf, None);
    let old_hand = game.hand_count(player);
    settle(&mut game);
    assert!(controlled_blessing(&game, player));
    assert_eq!(stats(&game, elf), (4, 4));
    assert_eq!(game.hand_count(player), old_hand + 1);

    let mut fragile = scenario(player);
    forests(&mut fragile, player, 9);
    let entrant = put(&mut fragile, player, "Grizzly Bears", Zone::Hand);
    cast(&mut fragile, entrant, None);
    settle(&mut fragile);
    assert_eq!(fragile.object_view(entrant).zone, Zone::Graveyard);
    assert_eq!(fragile.state.players[player.index()].life, 23);
    assert!(controlled_blessing(&fragile, player));
}

#[test]
fn a_control_wave_uses_current_controller_and_either_seat_can_keep_the_blessing() {
    let _rules = fixture_rules::activate(&[(Card::LlanowarElves, &ASCENDING_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    forests(&mut game, player, 8);
    forests(&mut game, player.other(), 8);
    let first = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let gift = put(&mut game, player, "In Bolas's Clutches", Zone::Hand);
    let remove = put(&mut game, player, "Naturalize", Zone::Hand);
    let enemy_land = put(&mut game, player.other(), "Forest", Zone::Hand);

    cast(&mut game, gift, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).controller, player);
    assert!(controlled_blessing(&game, player));
    assert!(!controlled_blessing(&game, player.other()));

    cast(&mut game, remove, Some(Target::Card(gift)));
    settle(&mut game);
    assert_eq!(game.object_view(first).controller, player.other());
    assert!(controlled_blessing(&game, player));
    assert!(!controlled_blessing(&game, player.other()));
    for _ in 0..32 {
        if game.state.active == player.other() && game.state.step == Step::Main1 {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    act(&mut game, Action::PlayLand { card: enemy_land });
    assert!(controlled_blessing(&game, player));
    assert!(controlled_blessing(&game, player.other()));
}

#[test]
fn a_projected_mana_payment_can_unblank_ascend_and_read_the_new_blessing() {
    let ascender = card("Hill Giant");
    let _rules = fixture_rules::activate(&[
        (ascender, &ASCENDING_CREATURE),
        (card("Sludge Monster"), &SACRIFICE_MANA),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, ascender, Zone::Battlefield);
    let suppression = put(&mut game, player, "Sludge Monster", Zone::Battlefield);
    game.add_counter(source, CounterKind::Slime, 1);
    let required = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for _ in 0..8 {
        put(&mut game, player, "Bear Cub", Zone::Battlefield);
    }
    let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let announcement = Action::AnnounceCast { card: spell };
    let mut below_threshold = game.clone();
    below_threshold.move_object(required, Zone::Hand);
    for (branch, qualifies) in [(&mut game, true), (&mut below_threshold, false)] {
        let goal = funding::FundingGoal {
            actor: player,
            required: [0, 0, 0, 0, 1, 0],
            generic: 1,
            reserve: None,
            source: None,
        };
        let before = branch.snapshot();
        let sacrifice = branch.object_ref(suppression);
        let world = funding::FundingState::from_game(branch, &goal);
        assert!(
            world.cost_departures(&[sacrifice], Zone::Graveyard, &mut |paid| {
                assert_eq!(paid.citys_blessing[player.index()], qualifies);
                assert_eq!(
                    branch.stat_value_in_world(
                        paid,
                        StatValue::HasCitysBlessing,
                        sacrifice,
                        player
                    ),
                    i128::from(qualifies),
                );
                true
            })
        );
        assert!(!controlled_blessing(branch, player));
        assert_eq!(branch.snapshot(), before);

        // The initial supply includes zero mana from this ability. Its
        // normal priority activation calculates production after the sacrifice.
        choose(branch, |action| {
            matches!(
                action,
                Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. }
                    if *card == suppression
            )
        });
        if branch.object_view(suppression).zone == Zone::Battlefield {
            pay(branch);
        }
        assert_eq!(branch.object_view(suppression).zone, Zone::Graveyard);
        assert_eq!(controlled_blessing(branch, player), qualifies);
        let production = [0, 0, 0, 0, u32::from(qualifies), 0];
        let output = Action::ChooseMana { production };
        if branch.legal_actions().contains(&output) {
            act(branch, output);
        }
        assert_eq!(
            branch.state.players[player.index()].mana,
            [0, 0, 0, 0, u32::from(qualifies), 1]
        );
    }
    reject(&mut below_threshold, announcement.clone());
    act(&mut game, announcement);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert!(controlled_blessing(&game, player));
}

#[test]
fn ascend_providers_share_a_capped_count_after_ability_suppression_ends() {
    let _rules = fixture_rules::activate(&[(Card::LlanowarElves, &ASCENDING_CREATURE)]);
    let player = Player::P0;
    for (providers, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(player);
        for _ in 0..unrelated {
            put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        }
        let suppression = put(&mut game, player, "Sludge Monster", Zone::Battlefield);
        for _ in 0..providers {
            let source = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
            game.add_counter(source, CounterKind::Slime, 1);
        }
        forests(&mut game, player, 2);
        let destroy = put(&mut game, player, "Murder", Zone::Hand);
        Game::take_blessing_count_work();
        cast(&mut game, destroy, Some(Target::Card(suppression)));
        assert!(!controlled_blessing(&game, player));
        assert_eq!(Game::take_blessing_count_work(), (0, 0));
        settle(&mut game);
        let (walks, rows) = Game::take_blessing_count_work();
        assert_eq!(walks, 1);
        assert!(rows <= game.state.objects.len());
        assert!(controlled_blessing(&game, player));
    }
}

#[test]
fn repeated_land_payments_do_not_rescan_the_opponents_ascend_threshold() {
    let _rules = fixture_rules::activate(&[(Card::LlanowarElves, &ASCENDING_CREATURE)]);
    let player = Player::P0;
    let opponent = player.other();
    for extra_library_cards in [64, 256] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        for _ in 0..extra_library_cards {
            put(&mut game, player, "Forest", Zone::Library);
        }
        forests(&mut game, opponent, 8);
        put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
        let payers: Vec<_> = (0..6)
            .map(|_| put(&mut game, player, "Forest", Zone::Battlefield))
            .collect();
        let spell = put(&mut game, player, "Colossal Dreadmaw", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        assert!(!controlled_blessing(&game, opponent));

        Game::take_projected_blessing_count_work();
        for &land in &payers {
            act(&mut game, Action::TapMana { card: land });
            assert!(game.object_view(land).tapped);
        }
        let work = Game::take_projected_blessing_count_work();
        assert_eq!(game.state.players[player.index()].mana[4], 6);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        assert!(!controlled_blessing(&game, opponent));
        assert_eq!(
            work,
            (0, 0),
            "projected arena walks with {extra_library_cards} extra cards"
        );
    }
}

const CHOSEN: ChosenModifier = ChosenModifier {
    kind: EntryChoiceKind::CreatureType,
    other: false,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    source_counter: None,
};
const CHOSEN_GROUPS: &[StaticAbilityGroup] = &[
    ASCEND,
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ChosenModifier(CHOSEN),
            StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(Keywords::VIGILANCE),
        ],
    },
];
const CHOSEN_BLESSING: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: CHOSEN_GROUPS,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        static_ability_groups: CHOSEN_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn chosen_type_vigilance_begins_with_the_blessing_and_follows_its_exact_source() {
    let chronicle = card("Chronicle of Victory");
    let _rules = fixture_rules::activate(&[(chronicle, &CHOSEN_BLESSING)]);
    let player = Player::P0;
    let mut game = scenario(player);
    forests(&mut game, player, 6);
    let chosen = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let other_type = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposite = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let tenth = put(&mut game, player, "Forest", Zone::Hand);
    let source = spawn(&mut game, player, chronicle, Zone::Hand);
    let remove = put(&mut game, player, "Naturalize", Zone::Hand);

    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Elf").unwrap()),
        },
    );
    settle(&mut game);
    assert!(!controlled_blessing(&game, player));
    assert_eq!(stats(&game, chosen), (2, 2));
    assert!(!game.keywords(chosen).contains(Keywords::VIGILANCE));

    act(&mut game, Action::PlayLand { card: tenth });
    assert!(controlled_blessing(&game, player));
    assert_eq!(stats(&game, chosen), (2, 2));
    assert!(game.keywords(chosen).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(other_type).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(opposite).contains(Keywords::VIGILANCE));

    cast(&mut game, remove, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(controlled_blessing(&game, player));
    assert_eq!(stats(&game, chosen), (1, 1));
    assert!(!game.keywords(chosen).contains(Keywords::VIGILANCE));
}
