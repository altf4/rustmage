//! Counter placement as part of entry and exact source-controlled return restrictions.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LIBRARY_ENTRY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 7,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Permanent,
                    LibrarySelectionFilter::ManaValueAtMost(3),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::BattlefieldWithCounters(&[(
                CounterKind::Shield,
                1,
            )]),
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};

const ENTRY_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithControlledCounter(CounterKind::Shield),
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RETURN_AND_RESTRICT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 2,
        })),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefieldUnderControl,
            Instruction::PreventEntryResultAttackAndBlockWhileSourceControlled,
        ],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn selected_library_permanents_enter_with_replacement_aware_counters() {
    let _fixture = fixture_rules::activate(&[(card("Opt"), &LIBRARY_ENTRY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let outside = put(&mut game, player, "Forest", Zone::Library);
    let untouched = game.state.players[player.index()].library.to_vec();
    let [creature, land, spell, large, one, two, three] = [
        "Grizzly Bears",
        "Plains",
        "Opt",
        "Hill Giant",
        "Island",
        "Swamp",
        "Mountain",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let selector = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, selector, None);
    pass_pair(&mut game);
    let look = game.observe(player).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 7);
    assert!(game.observe(player.other()).library_selection.is_none());
    for ineligible in [outside, spell, large] {
        reject(&mut game, Action::SelectLibrary { card: ineligible });
    }

    let pick = game.snapshot();
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    assert_eq!(decline.object_view(land).zone, Zone::Library);
    assert_eq!(decline.object_view(creature).zone, Zone::Library);
    assert_eq!(
        decline.state.players[player.index()].library.last(),
        Some(&outside)
    );

    let choice = Action::SelectLibrary { card: land };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choice);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        act(branch, Action::FinishLibrarySelection);
        assert_eq!(branch.object_view(land).zone, Zone::Battlefield);
        assert!(!branch.object_view(land).tapped);
        assert_eq!(branch.counter_count(land, CounterKind::Shield), 2);
        let library = &branch.state.players[player.index()].library;
        let (bottom, unselected) = library.split_at(6);
        assert_eq!(unselected, untouched);
        let mut remainder = bottom.to_vec();
        remainder.sort_unstable();
        let mut expected = [creature, spell, large, one, two, three];
        expected.sort_unstable();
        assert_eq!(remainder, expected);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&pick).unwrap();
    act(&mut indexed, Action::SelectLibrary { card: creature });
    act(&mut indexed, Action::FinishLibrarySelection);
    assert_eq!(indexed.counter_count(creature, CounterKind::Shield), 2);
    assert_eq!(indexed.object_view(land).zone, Zone::Library);
}

#[test]
fn copied_entrant_counter_uses_control_and_does_not_become_copiable() {
    let _fixture = fixture_rules::activate(&[(card("Bear Cub"), &ENTRY_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let stolen = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let donated = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    game.record_control(game.object_ref(donated), player.other(), None);

    let first = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, first, None);
    pass_pair(&mut game);
    let pending = game.snapshot();
    let stale = Action::ChooseEntryCopy {
        object: Some(ObjectRef {
            generation: game.object_ref(stolen).generation + 1,
            ..game.object_ref(stolen)
        }),
    };
    reject(&mut game, stale);
    assert_eq!(game.snapshot(), pending);
    let mut foe = game.clone();
    let donated_ref = foe.object_ref(donated);
    act(
        &mut foe,
        Action::ChooseEntryCopy {
            object: Some(donated_ref),
        },
    );
    assert_eq!(foe.counter_count(first, CounterKind::Shield), 0);
    assert_eq!(foe.object_view(first).name, "Llanowar Elves");

    let stolen_ref = game.object_ref(stolen);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(stolen_ref),
        },
    );
    assert_eq!(game.counter_count(first, CounterKind::Shield), 1);
    assert_eq!(game.object_view(first).name, "Grizzly Bears");
    let second = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, second, None);
    pass_pair(&mut game);
    let first_ref = game.object_ref(first);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(first_ref),
        },
    );
    assert_eq!(game.counter_count(second, CounterKind::Shield), 1);
    assert_eq!(game.object_view(second).name, "Grizzly Bears");
}

#[test]
fn returned_creature_keeps_its_controller_and_exact_combat_lock_expires() {
    let _fixture = fixture_rules::activate(&[(card("Bear Cub"), &RETURN_AND_RESTRICT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let source = put(&mut game, player, "Bear Cub", Zone::Hand);
    let old_recipient = game.object_ref(recipient);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    let source_ref = game.object_ref(source);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );

    let mut lost_before = game.clone();
    for controller in [player.other(), player] {
        lost_before.record_control(source_ref, controller, None);
    }
    settle(&mut lost_before);
    assert_eq!(lost_before.object_view(recipient).zone, Zone::Battlefield);
    assert!(!lost_before.combat_restricted(recipient, true));
    assert!(!lost_before.combat_restricted(recipient, false));

    settle(&mut game);
    let returned = game.object_ref(recipient);
    assert_ne!(old_recipient, returned);
    assert_eq!(game.object_view(recipient).controller, player);
    assert!(game.combat_restricted(recipient, true));
    assert!(game.combat_restricted(recipient, false));
    let row = game.observe(player).source_linked_effects.unwrap()[0];
    assert_eq!(row.recipient, returned);
    assert_eq!(row.source, source_ref);

    game.record_control(returned, player.other(), None);
    assert_eq!(game.object_view(recipient).controller, player.other());
    assert!(game.combat_restricted(recipient, true));
    game.phase_out_batch(&[recipient]);
    game.phase_in_for_untap(player.other());
    assert_eq!(game.object_ref(recipient), returned);
    assert!(game.combat_restricted(recipient, false));

    let locked = game.snapshot();
    game.phase_out_batch(&[source]);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(source), source_ref);
    assert!(!game.combat_restricted(recipient, true));
    assert!(!game.combat_restricted(recipient, false));

    game.restore(&locked).unwrap();
    for controller in [player.other(), player] {
        game.record_control(source_ref, controller, None);
    }
    assert_eq!(game.object_view(recipient).controller, player.other());
    assert!(!game.combat_restricted(recipient, true));
    assert!(!game.combat_restricted(recipient, false));
}

const MIXED_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        &[Instruction::ChooseTargetCounterKindToPut(
            &CounterPlacementChoice {
                options: &[
                    CounterKind::Flying,
                    CounterKind::FirstStrike,
                    CounterKind::Lifelink,
                    CounterKind::Vigilance,
                ],
                fixed: &[(CounterKind::PlusOne, 1)],
            },
        )],
    ),
    ..CardRules::EMPTY
};

const COUNT_PLACEMENTS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CountersPlacedOnRecipientByYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_chosen_counter_and_fixed_counter_are_placed_as_one_event() {
    let _fixture = fixture_rules::activate(&[
        (card("Opt"), &MIXED_COUNTERS),
        (card("Doubling Season"), &COUNT_PLACEMENTS),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let start_life = game.state.players[player.index()].life;
    let mut no_target = game.clone();
    cast(&mut no_target, spell, None);
    settle(&mut no_target);
    assert_eq!(no_target.state.players[player.index()].life, start_life);

    cast(&mut game, spell, Some(Target::Card(target)));
    let mut stale_target = game.clone();
    stale_target.move_object(target, Zone::Exile);
    stale_target.move_object(target, Zone::Battlefield);
    settle(&mut stale_target);
    assert_eq!(stale_target.counter_count(target, CounterKind::PlusOne), 0);
    assert_eq!(stale_target.state.players[player.index()].life, start_life);

    pass_pair(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 0);
    let choices: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseTargetCounterKindToPut { counter } => Some(counter),
            _ => None,
        })
        .collect();
    assert_eq!(
        choices,
        [
            CounterKind::Flying,
            CounterKind::FirstStrike,
            CounterKind::Lifelink,
            CounterKind::Vigilance,
        ]
    );
    reject(
        &mut game,
        Action::ChooseTargetCounterKindToPut {
            counter: CounterKind::Shield,
        },
    );
    act(
        &mut game,
        Action::ChooseTargetCounterKindToPut {
            counter: CounterKind::Vigilance,
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(target, CounterKind::Vigilance), 1);
    assert!(
        game.object_view(target)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.state.players[player.index()].life, start_life + 1);
}
