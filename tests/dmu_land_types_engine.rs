//! Chosen basic land types replace only the exact land's land types and printed abilities.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TYPE_SETTER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::SetTargetBasicLandTypeUntilCleanup],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const MANA_GRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LandMana {
            recipients: LandManaRecipients::YouControl,
            production: ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
        }],
    }],
    ..CardRules::EMPTY
};

const ARTIFACT_LANDS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledNontokenArtifactsAreLands],
    }],
    ..CardRules::EMPTY
};

const DUAL_LAND: CardRules = CardRules {
    effect: Effect::Land,
    ..CardRules::EMPTY
};

const ALL_BASIC_TYPES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantAllBasicLandTypesUntilCleanup],
    ),
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::GrizzlyBears, &TYPE_SETTER),
        (Card::from_name("Goblin Piker").unwrap(), &MANA_GRANT),
        (Card::HillGiant, &ARTIFACT_LANDS),
        (Card::from_name("Opt").unwrap(), &ALL_BASIC_TYPES),
        (Card::from_name("Hedge Maze").unwrap(), &DUAL_LAND),
    ])
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn choose_type(land_type: BasicLandType) -> Action {
    Action::ChooseBasicLandType { land_type }
}

fn mana(card: CardId, grantor: ObjectRef, index: usize) -> Action {
    let mut production = [0; 6];
    production[index] = 1;
    Action::TapGrantedMana {
        card,
        grantor,
        production,
    }
}

#[test]
fn the_choice_uses_the_resolving_controller_and_replaces_rules_text_not_external_grants() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let grantor = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
        let cave = put(&mut game, player, "Hidden Courtyard", Zone::Battlefield);
        let foreign = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let original = game.object_ref(cave);
        let independent = mana(cave, game.object_ref(grantor), 5);
        let printed = Action::AnnounceActivate {
            card: cave,
            ability: 1,
            counter_payment: Counters::default(),
        };
        assert!(game.legal_actions().contains(&printed));
        assert!(game.legal_actions().contains(&independent));
        reject(&mut game, choose_type(BasicLandType::Mountain));
        activate(&mut game, source);
        reject(&mut game, target(foreign));
        reject(&mut game, target(grantor));
        act(&mut game, target(cave));
        pay(&mut game);
        assert!(game.object_view(source).tapped);
        assert!(game.object_view(cave).has_subtype("Cave"));

        // Remove the activated ability's source through normal priority.
        act(&mut game, Action::Pass);
        let removal = put(&mut game, player.other(), "Shock", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(source)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        let choices: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter(|action| *action != Action::Concede)
            .collect();
        assert_eq!(choices, BasicLandType::ALL.map(choose_type));
        assert!(game.observe(player.other()).actions.is_empty());
        let action = choose_type(BasicLandType::Mountain);
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_ref(cave), original);
        assert!(game.object_view(cave).has_subtype("Mountain"));
        assert!(!game.object_view(cave).has_subtype("Cave"));
        assert!(!game.object_view(cave).card.is_basic_land());
        assert!(!game.printed_abilities_available(cave));
        reject(&mut game, printed);
        assert!(game.legal_actions().contains(&independent));

        let mut using_external = game.clone();
        using_external.state.players[player.index()].mana = [0; 6];
        act(&mut using_external, independent);
        assert_eq!(
            using_external.state.players[player.index()].mana,
            [0, 0, 0, 0, 0, 1]
        );

        let shock = put(&mut game, player, "Shock", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, Action::AnnounceCast { card: shock });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        act(&mut game, mana(cave, original, 3));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 18);

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, choose_type(BasicLandType::Forest));
        assert!(indexed.object_view(cave).has_subtype("Forest"));
        assert!(!indexed.object_view(cave).has_subtype("Mountain"));
        indexed.state.step = Step::Cleanup;
        indexed.finish_cleanup();
        assert!(indexed.object_view(cave).has_subtype("Cave"));
        assert!(!indexed.object_view(cave).has_subtype("Forest"));
        assert!(indexed.printed_abilities_available(cave));
    }
}

#[test]
fn a_type_setter_orders_with_additive_effects_and_preserves_nonland_types() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let first = put(&mut game, player, "Opt", Zone::Hand);
    let second = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert!(
        BasicLandType::ALL
            .into_iter()
            .all(|kind| game.has_subtype(equipment, kind.name()))
    );
    activate(&mut game, source);
    act(&mut game, target(equipment));
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, choose_type(BasicLandType::Island));
    assert_eq!(game.object_view(equipment).kinds, 2 | 16);
    assert!(game.has_subtype(equipment, "Equipment"));
    for kind in BasicLandType::ALL {
        assert_eq!(
            game.has_subtype(equipment, kind.name()),
            kind == BasicLandType::Island
        );
    }
    assert!(!game.printed_abilities_available(equipment));

    cast(&mut game, second, None);
    settle(&mut game);
    assert!(
        BasicLandType::ALL
            .into_iter()
            .all(|kind| game.has_subtype(equipment, kind.name()))
    );
    assert!(game.has_subtype(equipment, "Equipment"));
    assert!(!game.printed_abilities_available(equipment));
    game.state.step = Step::Cleanup;
    game.finish_cleanup();
    assert_eq!(game.object_view(equipment).kinds, 2 | 16);
    assert!(game.has_subtype(equipment, "Equipment"));
    assert!(
        BasicLandType::ALL
            .into_iter()
            .all(|kind| !game.has_subtype(equipment, kind.name()))
    );
    assert!(game.printed_abilities_available(equipment));
}

#[test]
fn a_phased_land_retains_the_effect_but_a_new_incarnation_does_not() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, player, "Hedge Maze", Zone::Battlefield);
    let original = game.object_ref(land);
    activate(&mut game, source);
    act(&mut game, target(land));
    pay(&mut game);
    let mut fizzle = game.clone();
    fizzle.move_object(land, Zone::Exile);
    fizzle.move_object(land, Zone::Battlefield);
    settle(&mut fizzle);
    assert_ne!(fizzle.object_ref(land), original);
    assert!(fizzle.has_subtype(land, "Forest"));
    assert!(fizzle.has_subtype(land, "Island"));
    reject(&mut fizzle, choose_type(BasicLandType::Swamp));

    pass_pair(&mut game);
    act(&mut game, choose_type(BasicLandType::Swamp));
    game.phase_out_batch(&[land]);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(land), original);
    assert!(!game.has_subtype(land, "Forest"));
    assert!(!game.has_subtype(land, "Island"));
    assert!(game.has_subtype(land, "Swamp"));
    game.move_object(land, Zone::Exile);
    game.move_object(land, Zone::Battlefield);
    assert_ne!(game.object_ref(land), original);
    assert!(game.has_subtype(land, "Forest"));
    assert!(game.has_subtype(land, "Island"));
    assert!(!game.has_subtype(land, "Swamp"));
}

#[test]
fn a_fixed_basic_type_uses_the_same_replacement_timeline_without_a_choice() {
    const FIXED: CardRules = CardRules {
        activated: &[ActivatedAbility {
            program: &[Instruction::SetFixedBasicLandTypeUntilCleanup(
                BasicLandType::Island,
            )],
            ..TYPE_SETTER.activated[0]
        }],
        ..TYPE_SETTER
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FIXED)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let cave = put(&mut game, p, "Hidden Courtyard", Zone::Battlefield);
    activate(&mut game, source);
    act(&mut game, target(cave));
    pay(&mut game);
    let mut blinked = game.clone();
    blinked.move_object(cave, Zone::Exile);
    blinked.move_object(cave, Zone::Battlefield);
    settle(&mut blinked);
    assert!(!blinked.has_subtype(cave, "Island"));
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert!(game.has_subtype(cave, "Island"));
    assert!(!game.has_subtype(cave, "Cave"));
    assert!(!game.printed_abilities_available(cave));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.has_subtype(cave, "Island"));
    assert!(game.has_subtype(cave, "Cave"));
    assert!(game.printed_abilities_available(cave));
}
