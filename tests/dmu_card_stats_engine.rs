//! Historical cast counts and exact object characteristics for typed programs.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const REDUCTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::Counter],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::ColoredStat {
                color: ChoiceColor::Blue,
                value: StatValue::AtLeast {
                    value: &StatValue::OpponentSpellsCastThisTurn,
                    minimum: 2,
                },
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn two_committed_opposing_spells_remove_exactly_one_blue_symbol() {
    let cancel = Card::from_name("Cancel").unwrap();
    let _rules = fixture_rules::activate(&[(cancel, &REDUCTION)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        let counter = spawn(&mut game, player, cancel, Zone::Hand);
        let first = put(&mut game, opponent, "Opt", Zone::Hand);
        let second = put(&mut game, opponent, "Opt", Zone::Hand);
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
        cast(&mut game, first, None);
        act(&mut game, Action::Pass);
        let announce = Action::AnnounceCast { card: counter };
        reject(&mut game, announce.clone());
        game.state.priority = opponent;
        game.state.passes = 0;
        cast(&mut game, second, None);
        act(&mut game, Action::Pass);
        act(&mut game, announce);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(second),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let cost = game.mana_payment_domain().unwrap();
        assert_eq!(cost.generic, 1);
        assert_eq!(cost.required, [0, 1, 0, 0, 0, 0]);
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

const DIVISION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        program: &[Instruction::DistributeCountersScaled {
            total: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn departure_counter_distribution_keeps_announcement_shares_when_targets_leave() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DIVISION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.add_counter(source, CounterKind::PlusOne, 3);
    game.move_object(source, Zone::Graveyard);
    game.give_priority();
    game.prepare_triggers();
    for id in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    let mut stale = game.clone();
    stale.move_object(first, Zone::Exile);
    stale.move_object(first, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(first).counters.plus_one, 0);
    assert_eq!(stale.object_view(second).counters.plus_one, 2);
    settle(&mut game);
    assert_eq!(game.object_view(first).counters.plus_one, 1);
    assert_eq!(game.object_view(second).counters.plus_one, 2);
}

const REANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RememberCount(AmountValue::TargetCardManaValue(0)),
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
const ENTER_AS_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn remembered_target_mana_value_stays_fixed_through_a_copy_entry_choice() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &REANIMATE),
        (Card::GrizzlyBears, &ENTER_AS_COPY),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let copy = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(copy)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = Some(game.object_ref(giant));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    assert_eq!(game.object_mana_value(copy), 4);
    assert_eq!(game.state.players[player.index()].life, 18);
}

const CHANGE_TYPE: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[Instruction::SetCreatureTypes {
        subject: Subject::Source,
        types: &["Phyrexian", "Human"],
    }],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const TYPE_BRANCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        CHANGE_TYPE,
        ActivatedAbility {
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Phyrexian",
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
            ..CHANGE_TYPE
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn source_subtype_branch_uses_exact_departure_facts_after_a_type_change() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TYPE_BRANCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let activate = |game: &mut Game, ability| {
        act(
            game,
            Action::AnnounceActivate {
                card: source,
                ability,
                counter_payment: Counters::default(),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    };
    activate(&mut game, 1);
    let mut unmodified = game.clone();
    settle(&mut unmodified);
    assert_eq!(unmodified.state.players[player.index()].life, 20);
    activate(&mut game, 0);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.move_object(source, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    assert!(!game.has_subtype(source, "Phyrexian"));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
}

const MATCH_EXILE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(1),
                    LibrarySelectionFilter::Subtype("Goblin"),
                ]),
                skip: 1,
            },
            Instruction::GrantExiledResultCastUntilEndOfNextTurn,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn remembered_exile_requires_the_combined_type_and_subtype_and_expires_next_own_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MATCH_EXILE)]);
    let player = Player::P0;
    for (name, permitted) in [("Goblin Piker", true), ("Hill Giant", false)] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let top = put(&mut game, player, name, Zone::Library);
        game.move_object(source, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Exile);
        let cast = Action::AnnounceExile { card: top };
        assert_eq!(game.legal_actions().contains(&cast), permitted);
        if permitted {
            let mut fresh = game.clone();
            fresh.move_object(top, Zone::Graveyard);
            fresh.move_object(top, Zone::Exile);
            reject(&mut fresh, cast.clone());
            game.finish_cleanup();
            game.finish_cleanup();
            game.state.step = Step::Main1;
            game.state.pending = Pending::Priority;
            game.state.priority = player;
            game.state.players[player.index()].mana = [8; 6];
            assert!(game.legal_actions().contains(&cast));
            game.finish_cleanup();
            game.finish_cleanup();
            game.state.step = Step::Main1;
            game.state.pending = Pending::Priority;
            game.state.priority = player;
            game.state.players[player.index()].mana = [8; 6];
            reject(&mut game, cast);
        }
    }
}
