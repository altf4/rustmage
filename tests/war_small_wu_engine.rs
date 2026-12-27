//! Exact exclusions, live permanent predicates, and simultaneous WAR effects.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const FRIENDLY_CREATURES: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const STRAY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutOtherNamedPermanentCountersScaled {
            filters: &[FRIENDLY_CREATURES],
            name: "Bear Cub",
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

const PERMANENT: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));
const TOPPLE: CardRules = CardRules {
    effect: Effect::Spell(
        PERMANENT,
        &[
            Instruction::Tap,
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(16),
                skip: 1,
            },
            Instruction::Destroy,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const COLORS: CardRules = CardRules {
    effect: Effect::Spell(
        PERMANENT,
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(3),
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const EXILE_MULTICOLORED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileMulticoloredPermanents],
    ),
    ..CardRules::EMPTY
};
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: true,
    condition: None,
};
const MIXED_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        base_stat_setter: Some(BASE),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: true,
                kind: CounterKind::Loyalty,
                minimum: 0,
                form: SourceCreatureForm::AddCreature,
                subtypes: &["Human", "Soldier"],
                keywords: Keywords::NONE,
            },
            StaticAbilityFragment::BaseStatSetter(0, BASE),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(-2),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledPermanentCounterBatchWithOthers {
            all: &[(
                ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )],
            other: &[(
                ControlledPermanentFilter {
                    all_kinds: 64,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::Loyalty,
                1,
            )],
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn named_counter_batch_excludes_only_each_trigger_sources_incarnation() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &STRAY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let prior = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other_name = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Hand);
    let second = put(&mut game, player, "Bear Cub", Zone::Hand);

    let cohort = [first, second]
        .map(|id| game.entry_move(id, Zone::Battlefield, false))
        .to_vec();
    game.stage_entries(cohort, None);
    game.advance_entries();
    game.prepare_triggers();
    assert_eq!(game.state.ordering_triggers.len(), 2);
    let trigger = game.state.ordering_triggers[0].id;
    act(&mut game, Action::PutTrigger { id: trigger });
    settle(&mut game);
    assert_eq!(game.counter_count(prior, CounterKind::PlusOne), 2);
    for card in [first, second] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
    for card in [foreign, other_name] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 0);
    }
}

#[test]
fn topple_uses_actual_artifact_kind_including_tokens_and_draws_after_any_legal_target() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &TOPPLE)]);
    let player = Player::P1;
    let mut initial = scenario(player);
    let spell = put(&mut initial, player, "Opt", Zone::Hand);
    let walker = put(
        &mut initial,
        player.other(),
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    initial.add_counter(walker, CounterKind::Loyalty, 5);
    let artifact = initial.state.objects.len() as CardId;
    initial.create_tokens(player.other(), Card::from_catalogue_id(5296), 1, false);
    initial.advance_entries();
    assert!(initial.object_view(artifact).is_token());
    assert_ne!(initial.object_view(artifact).kinds & 16, 0);

    for (target, survives) in [(artifact, false), (artifact, true), (walker, true)] {
        let mut game = initial.clone();
        if target == artifact && survives {
            game.state.objects[artifact as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        if survives {
            assert_eq!(game.object_view(target).zone, Zone::Battlefield);
            assert!(game.object_view(target).tapped);
        } else {
            assert!(!game.on_battlefield(target));
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn multicolored_exile_uses_live_colors_on_both_sides_and_also_exiles_a_colored_land() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &COLORS),
        (named("Divination"), &EXILE_MULTICOLORED),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let friendly = put(
        &mut game,
        player,
        "Anim Pakal, Thousandth Moon",
        Zone::Battlefield,
    );
    let hostile = put(
        &mut game,
        player.other(),
        "Anim Pakal, Thousandth Moon",
        Zone::Battlefield,
    );
    let affected_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let colorless = put(&mut game, player, "Forest", Zone::Battlefield);
    let monocolored = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let paint = put(&mut game, player, "Opt", Zone::Hand);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, paint, Some(Target::Card(affected_land)));
    settle(&mut game);
    assert_eq!(game.object_view(affected_land).colors, 3);
    cast(&mut game, spell, None);
    settle(&mut game);
    for card in [friendly, hostile, affected_land] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [colorless, monocolored] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn counter_batch_excludes_animated_source_from_only_the_other_walker_clause() {
    let names = ["Ajani, Strength of the Pride", "Chandra, Awakened Inferno"];
    let _rules = fixture_rules::activate(&[
        (named(names[0]), &MIXED_WALKER),
        (named(names[1]), &MIXED_WALKER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, names[0], Zone::Battlefield);
    let other = put(&mut game, player, names[1], Zone::Battlefield);
    let hostile = put(&mut game, player.other(), names[1], Zone::Battlefield);
    for card in [source, other, hostile] {
        game.add_counter(card, CounterKind::Loyalty, 5);
    }
    for card in [source, other] {
        assert_eq!(game.object_view(card).kinds & 65, 65);
    }
    choose(&mut game, |action| {
        matches!(
            action,
            Action::AnnounceActivate { card, ability: 0, .. }
                | Action::Activate { card, ability: 0, .. } if *card == source
        )
    });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
    assert_eq!(game.counter_count(other, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(other, CounterKind::Loyalty), 6);
    assert_eq!(game.counter_count(hostile, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(hostile, CounterKind::Loyalty), 5);
}
