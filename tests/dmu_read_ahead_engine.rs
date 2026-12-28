//! Read Ahead changes initial lore and all chapter crossings on the entry turn.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ADD_LORE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 32,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Subtype("Saga"),
        })),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::Lore,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};

const DOUBLE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::DoubleCountersPlacedByController {
                condition: StatValue::Fixed(1),
            },
        )],
    }],
    ..CardRules::EMPTY
};

const NO_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(32)],
    }],
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 32,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: Some("Saga"),
                max_mana: u32::MAX,
            }],
            optional: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SAGA_NAME: &str = "Amok Time";

fn chapter(number: u16) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Number(number),
    }
}

fn enter_choice(game: &mut Game, pending: impl Fn(&Pending) -> bool) {
    for _ in 0..8 {
        if pending(&game.state.pending) {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("entry choice did not appear: {:?}", game.state.pending);
}

fn cast_saga(game: &mut Game, player: Player) -> CardId {
    let saga = put(game, player, SAGA_NAME, Zone::Hand);
    cast(game, saga, None);
    enter_choice(game, |pending| {
        matches!(pending, Pending::EntryValue { .. })
    });
    saga
}

fn finish_chapters(game: &mut Game) {
    for _ in 0..32 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }));
            }
            Pending::Priority if game.state.stack.is_empty() => return,
            Pending::Priority => act(game, Action::Pass),
            ref pending => panic!("unexpected chapter resolution choice: {pending:?}"),
        }
    }
    panic!("chapter resolution exceeded its action budget");
}

#[test]
fn starting_chapter_choice_is_owned_and_final_chapter_holds_the_saga() {
    let _rules = fixture_rules::activate(&[(Card::from_name(SAGA_NAME).unwrap(), &SAGA)]);
    let player = Player::P1;
    let mut root = scenario(player);
    let saga = cast_saga(&mut root, player);
    let life = root.state.players[player.index()].life;
    assert_eq!(root.actor(), Some(player));
    assert_eq!(root.object_view(saga).zone, Zone::Stack);
    assert_eq!(
        root.legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseEntryValue { .. }))
            .collect::<Vec<_>>(),
        vec![chapter(1), chapter(2), chapter(3)]
    );
    reject(&mut root, chapter(0));
    reject(&mut root, chapter(4));

    let saved = root.snapshot();
    let revision = root.revision();
    let index = root
        .legal_actions()
        .iter()
        .position(|action| *action == chapter(2))
        .unwrap();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    act(&mut raw, chapter(2));
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(root.snapshot(), saved);
    drop(root);
    finish_chapters(&mut raw);
    finish_chapters(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(indexed.counter_count(saga, CounterKind::Lore), 2);
    assert_eq!(indexed.state.players[player.index()].life, life + 2);

    indexed.restore(&saved).unwrap();
    act(&mut indexed, chapter(3));
    assert_eq!(indexed.object_view(saga).zone, Zone::Battlefield);
    assert_eq!(indexed.counter_count(saga, CounterKind::Lore), 3);
    finish_chapters(&mut indexed);
    assert_eq!(indexed.state.players[player.index()].life, life + 4);
    assert_eq!(indexed.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn the_amount_after_entry_counter_replacements_decides_the_chapter() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name(SAGA_NAME).unwrap(), &SAGA),
        (Card::GrizzlyBears, &DOUBLE),
        (Card::HillGiant, &NO_COUNTERS),
    ]);
    let player = Player::P0;
    for (provider, chapter_choice, expected_lore, expected_gain, expected_zone) in [
        ("Grizzly Bears", 1, 2, 2, Zone::Battlefield),
        ("Grizzly Bears", 2, 0, 0, Zone::Graveyard),
        ("Hill Giant", 3, 0, 0, Zone::Battlefield),
    ] {
        let mut game = scenario(player);
        put(&mut game, player, provider, Zone::Battlefield);
        let life = game.state.players[player.index()].life;
        let saga = cast_saga(&mut game, player);
        act(&mut game, chapter(chapter_choice));
        finish_chapters(&mut game);
        assert_eq!(game.counter_count(saga, CounterKind::Lore), expected_lore);
        assert_eq!(
            game.state.players[player.index()].life,
            life + expected_gain
        );
        assert_eq!(game.object_view(saga).zone, expected_zone);
    }
}

#[test]
fn a_later_lore_event_on_the_entry_turn_still_skips_chapters() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name(SAGA_NAME).unwrap(), &SAGA),
        (Card::from_name("Opt").unwrap(), &ADD_LORE),
    ]);
    let player = Player::P0;
    for (next_turn, expected_gain) in [(false, 5), (true, 7)] {
        let mut game = scenario(player);
        let life = game.state.players[player.index()].life;
        let saga = cast_saga(&mut game, player);
        act(&mut game, chapter(1));
        finish_chapters(&mut game);
        if next_turn {
            game.state.turn += 1;
            game.begin_turn();
        }
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(saga)));
        finish_chapters(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            life + expected_gain
        );
        assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    }
}

#[test]
fn a_permanent_entering_as_a_copy_chooses_its_own_starting_chapter() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name(SAGA_NAME).unwrap(), &SAGA),
        (Card::GrizzlyBears, &COPY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let original = put(&mut game, player.other(), SAGA_NAME, Zone::Battlefield);
    let copy = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let life = game.state.players[player.index()].life;
    cast(&mut game, copy, None);
    enter_choice(&mut game, |pending| {
        matches!(pending, Pending::EntryCopy { .. })
    });
    let object = game.object_ref(original);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    enter_choice(&mut game, |pending| {
        matches!(pending, Pending::EntryValue { .. })
    });
    act(&mut game, chapter(2));
    finish_chapters(&mut game);
    assert_eq!(game.counter_count(copy, CounterKind::Lore), 2);
    assert_eq!(game.counter_count(original, CounterKind::Lore), 0);
    assert_eq!(game.state.players[player.index()].life, life + 2);
}
