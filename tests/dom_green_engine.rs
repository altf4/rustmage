//! Dominaria shared mechanics exercised through played typed fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const LEGENDARY_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::IfTargetLegendary { group: 0, skip: 2 },
            Instruction::SelectGroup(0),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_target_branch_uses_the_live_incarnation_and_independent_fight() {
    let spell = Card::from_name("Titanic Growth").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LEGENDARY_FIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let primary = put(
        &mut game,
        player,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let blueprint = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let fight = spawn(&mut game, player, spell, Zone::Hand);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    let bounce = put(&mut game, player, "Disperse", Zone::Hand);
    let primary_ref = game.object_ref(primary);

    announce(
        &mut game,
        fight,
        &[Target::Card(primary), Target::Card(victim)],
    );
    let mut only_primary = game.clone();
    cast(&mut only_primary, bounce, Some(Target::Card(victim)));
    settle(&mut only_primary);
    assert_eq!(only_primary.object_view(victim).zone, Zone::Hand);
    assert_eq!(only_primary.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(only_primary.object_view(primary).damage, 0);

    let mut only_victim = game.clone();
    cast(&mut only_victim, bounce, Some(Target::Card(primary)));
    settle(&mut only_victim);
    assert_eq!(only_victim.object_view(primary).zone, Zone::Hand);
    assert_eq!(only_victim.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(only_victim.object_view(victim).damage, 0);

    let mut ordinary = game.clone();
    announce(
        &mut ordinary,
        polymorph,
        &[Target::Card(primary), Target::Card(blueprint)],
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.object_ref(primary), primary_ref);
    assert!(!ordinary.object_view(primary).is_legendary());
    assert_eq!(ordinary.counter_count(primary, CounterKind::PlusOne), 0);
    assert_eq!(ordinary.object_view(primary).damage, 2);
    assert_eq!(ordinary.object_view(victim).zone, Zone::Graveyard);

    settle(&mut game);
    assert_eq!(game.object_ref(primary), primary_ref);
    assert_eq!(game.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(primary).damage, 2);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

const LAND_ANIMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AnimatePermanentGroupUntilNextTurn {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: (2, 2),
            keywords: Keywords::REACH
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HASTE),
        }],
    ),
    ..CardRules::EMPTY
};

fn advance_to_turn(game: &mut Game, player: Player, later_than: u32) {
    for _ in 0..80 {
        if game.state.active == player && game.state.turn > later_than {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("next turn did not begin");
}

#[test]
fn permanent_group_animation_retains_land_types_and_expires_on_its_controllers_turn() {
    let spell = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LAND_ANIMATION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let hall = put(&mut game, player, "Hall of Storm Giants", Zone::Battlefield);
    let opposing_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let late = put(&mut game, player, "Mountain", Zone::Hand);
    let awakening = spawn(&mut game, player, spell, Zone::Hand);
    act(&mut game, Action::TapMana { card: forest });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: hall,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(hall).has_subtype("Giant"));
    assert_eq!(stats(&game, hall), (7, 7));

    cast(&mut game, awakening, None);
    settle(&mut game);
    for land in [forest, island, hall] {
        let animated = game.object_view(land);
        assert_eq!(animated.kinds & 3, 3);
        assert_eq!(stats(&game, land), (2, 2));
        assert!(animated.has_subtype("Elemental"));
        assert!(animated.keywords.contains(Keywords::REACH));
        assert!(animated.keywords.contains(Keywords::INDESTRUCTIBLE));
        assert!(animated.keywords.contains(Keywords::HASTE));
    }
    assert!(game.object_view(forest).tapped);
    assert!(game.object_view(forest).has_subtype("Forest"));
    assert!(game.object_view(island).has_subtype("Island"));
    assert!(game.object_view(hall).has_subtype("Giant"));
    assert_eq!(game.object_view(opposing_land).kinds & 3, 2);
    let blue_before = game.state.players[player.index()].mana[1];
    act(&mut game, Action::TapMana { card: island });
    assert_eq!(game.state.players[player.index()].mana[1], blue_before + 1);
    act(&mut game, Action::PlayLand { card: late });
    assert_eq!(game.object_view(late).kinds & 3, 2);

    let mut blinked = game.clone();
    let prior = blinked.object_ref(island);
    blinked.move_object(island, Zone::Exile);
    blinked.move_object(island, Zone::Battlefield);
    assert_ne!(blinked.object_ref(island), prior);
    assert_eq!(blinked.object_view(island).kinds & 3, 2);

    game.change_controller(game.object_ref(hall), player.other());
    let turn = game.state.turn;
    advance_to_turn(&mut game, player.other(), turn);
    assert_eq!(game.object_view(island).kinds & 3, 3);
    assert_eq!(game.object_view(hall).kinds & 3, 3);
    assert!(!game.object_view(hall).has_subtype("Giant"));
    assert!(game.object_view(hall).has_subtype("Elemental"));
    let intervening_turn = game.state.turn;
    advance_to_turn(&mut game, player, intervening_turn);
    for land in [forest, island, hall] {
        assert_eq!(game.object_view(land).kinds & 3, 2);
        assert!(!game.object_view(land).tapped);
        assert!(!game.object_view(land).has_subtype("Elemental"));
    }
}
