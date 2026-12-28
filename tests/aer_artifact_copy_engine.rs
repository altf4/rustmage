//! Aether Revolt's attached artifact-copy receipt and independent name check.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const PRODUCTION: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 16,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateCopyToken {
                subject: Subject::Attached,
                amount: 1,
            },
            Instruction::WinIfSameNamedArtifacts { minimum: 8 },
        ],
    }],
    ..CardRules::EMPTY
};

fn aura_card() -> Card {
    Card::from_name("Pacifism").unwrap()
}

fn start_production(game: &mut Game, player: Player, target: CardId) -> CardId {
    let aura = spawn(game, player, aura_card(), Zone::Hand);
    cast(game, aura, Some(Target::Card(target)));
    settle(game);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    aura
}

#[test]
fn a_copied_artifact_can_supply_the_eighth_object_of_a_matching_name() {
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let copies: Vec<_> = (0..7)
        .map(|_| put(&mut game, player, "Mind Stone", Zone::Battlefield))
        .collect();
    start_production(&mut game, player, copies[0]);
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(token).name, "Mind Stone");
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

fn count_named(game: &Game, player: Player, name: &str) -> usize {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == player && object.name == name
        })
        .count()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn an_earlier_artifact_departure_still_checks_the_unrelated_name_cohort() {
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION)]);
    let player = Player::P0;
    for matching in [7, 8] {
        let mut game = scenario(player);
        let attached = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
        for _ in 0..matching {
            put(&mut game, player, "Mind Stone", Zone::Battlefield);
        }
        for _ in 0..8 {
            put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
            put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        }
        let aura = start_production(&mut game, player, attached);
        let disenchant = put(&mut game, player.other(), "Disenchant", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, disenchant, Some(Target::Card(attached)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(attached).zone, Zone::Graveyard);
        assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.controlled_token_ids(player).count(), 0);
        assert_eq!(count_named(&game, player, "Mind Stone"), matching);
        assert_eq!(
            game.outcome(),
            (matching == 8).then_some(Outcome::Winner(player)),
        );
    }
}

#[test]
fn simultaneous_departure_preserves_the_copiable_exact_attachment() {
    // This instant fixture mirrors the Planar Cleansing battlefield batch.
    const CLEAR: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 0,
                    relation: -1,
                    nonland: true,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let sweep = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION), (sweep, &CLEAR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(&mut game, player, "Mind Stone", Zone::Battlefield);
    let before = game.object_ref(target);
    let aura = start_production(&mut game, player, target);
    let sweep = spawn(&mut game, player.other(), sweep, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, sweep, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_ne!(game.object_ref(target), before);
    settle(&mut game);
    let copy = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(copy).name, "Mind Stone");
    assert_eq!(game.outcome(), None);
}

#[test]
fn the_win_check_waits_for_replaced_token_creation_and_all_entry_choices() {
    const CHOOSE_COLOR: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::Color),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION), (artifact, &CHOOSE_COLOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Anointed Procession", Zone::Battlefield);
    let artifacts: Vec<_> = (0..6)
        .map(|_| spawn(&mut game, player, artifact, Zone::Battlefield))
        .collect();
    start_production(&mut game, player, artifacts[0]);
    pass_pair(&mut game);
    assert!(matches!(game.state.pending, Pending::EntryValue { .. }));
    assert_eq!(game.outcome(), None);
    let root = game.snapshot();
    for color in [ChoiceColor::White, ChoiceColor::Blue] {
        let choice = Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(color),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&root).unwrap();
        assert_eq!(indexed.snapshot(), root);
    }
    settle(&mut game);
    assert_eq!(count_named(&game, player, "Mind Stone"), 8);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

#[test]
fn the_standalone_artifact_name_check_scans_wide_boards_once() {
    let player = Player::P0;
    for width in [40u16, 160] {
        let mut game = scenario(player);
        for _ in 0..width {
            put(&mut game, player, "Mind Stone", Zone::Battlefield);
            put(
                &mut game,
                player.other(),
                "Prophetic Prism",
                Zone::Battlefield,
            );
        }
        let _ = Game::take_relation_reads();
        assert!(!game.has_same_named_artifacts(player, width + 1));
        assert_eq!(Game::take_relation_reads(), 16 + 2 * usize::from(width));
        assert!(game.has_same_named_artifacts(player, width));
    }
}

#[test]
fn a_room_with_two_open_doors_counts_for_each_of_its_live_names() {
    let _rules = fixture_rules::activate(&[(aura_card(), &PRODUCTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Encroaching Mycosynth",
        Zone::Battlefield,
    );
    let unrelated = put(&mut game, player, "Mind Stone", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 9, 0, 0, 0, 4];
    let mut last_room = None;
    for door in [RoomDoor::Left; 7].into_iter().chain([RoomDoor::Right]) {
        let card = put(
            &mut game,
            player,
            "Bottomless Pool // Locker Room",
            Zone::Hand,
        );
        act(
            &mut game,
            Action::AnnounceRoom {
                card,
                door,
                flash_surcharge: false,
            },
        );
        pay(&mut game);
        pass_pair(&mut game);
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        let room = game.object_view(card);
        assert_eq!(room.zone, Zone::Battlefield);
        assert_ne!(room.kinds & 16, 0);
        assert_eq!(
            room.room_doors,
            Some(RoomDoors {
                left: door == RoomDoor::Left,
                right: door == RoomDoor::Right,
            })
        );
        last_room = Some(room.reference);
    }

    let mut one_door = game.clone();
    one_door.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    start_production(&mut one_door, player, unrelated);
    settle(&mut one_door);
    assert_eq!(one_door.outcome(), None);

    let room = last_room.unwrap();
    choose(&mut game, |action| {
        matches!(action, Action::BeginRoomUnlock { object, door: RoomDoor::Left, .. }
            if *object == room)
    });
    act(
        &mut game,
        Action::PayRoomUnlock {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(room.card).room_doors,
        Some(RoomDoors {
            left: true,
            right: true,
        })
    );
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    start_production(&mut game, player, unrelated);
    settle(&mut game);

    let copy = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(copy).name, "Mind Stone");
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

#[test]
fn the_wide_room_name_check_reads_openings_once_and_ignores_closed_rooms() {
    let player = Player::P0;
    for width in [40u16, 160] {
        let mut game = scenario(player);
        put(
            &mut game,
            player,
            "Encroaching Mycosynth",
            Zone::Battlefield,
        );
        for _ in 0..8 {
            let room = put(
                &mut game,
                player,
                "Bottomless Pool // Locker Room",
                Zone::Battlefield,
            );
            assert!(game.object_view(room).name.is_empty());
        }
        assert!(!game.has_same_named_artifacts(player, 8));

        for number in 0..width {
            let room = put(
                &mut game,
                player,
                "Bottomless Pool // Locker Room",
                Zone::Battlefield,
            );
            game.set_room_doors(
                game.object_ref(room),
                RoomDoors {
                    left: true,
                    right: number % 2 == 0,
                },
            );
        }
        Game::take_relation_reads();
        assert!(!game.has_same_named_artifacts(player, width + 1));
        // Arena rows, open-door records, and one lookup for each open or closed Room.
        assert_eq!(Game::take_relation_reads(), 33 + 3 * usize::from(width));
        assert!(game.has_same_named_artifacts(player, width));
    }
}
