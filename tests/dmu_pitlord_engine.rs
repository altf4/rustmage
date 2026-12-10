//! As-entry object choices connect exact static effects and departure triggers.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};
use support::*;

const CHOOSES_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::EntryChosenPermanentKeywords(Keywords::FLYING),
            StaticAbilityFragment::EntryChosenPermanentBonus(Stats {
                power: 3,
                toughness: 3,
            }),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeEntryChosenPermanent],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OtherControlledCreature),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_creature(object: ObjectRef) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(object),
    }
}

fn open_choice(game: &mut Game, source: CardId) {
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_nontargeted_choice_belongs_to_the_entry_and_follows_the_chosen_permanent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CHOOSES_CREATURE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Hand);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let another = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let rival = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let chosen = game.object_ref(creature);
        open_choice(&mut game, source);
        assert!(matches!(game.state.pending, Pending::EntryValue { .. }));
        assert_eq!(
            game.observe(player).entry_value.unwrap().kind,
            EntryChoiceKind::OtherControlledCreature
        );
        assert_eq!(game.object_view(source).zone, Zone::Stack);
        for card in [source, rival, land] {
            let object = game.object_ref(card);
            reject(&mut game, choose_creature(object));
        }
        reject(
            &mut game,
            choose_creature(ObjectRef {
                generation: chosen.generation + 1,
                ..chosen
            }),
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );

        let saved = game.snapshot();
        let action = choose_creature(chosen);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        assert_eq!(
            game.stats(creature),
            Stats {
                power: 5,
                toughness: 5
            }
        );
        assert!(game.keywords(creature).contains(Keywords::FLYING));
        assert!(!game.keywords(another).contains(Keywords::FLYING));

        let source_reference = game.object_ref(source);
        let mut suppressed = game.clone();
        suppressed.remove_abilities_exact(
            &[source_reference],
            source_reference,
            player,
            AnimationDuration::Permanent,
        );
        assert_eq!(suppressed.stats(creature).power, 2);
        assert!(!suppressed.keywords(creature).contains(Keywords::FLYING));
        suppressed.move_object(source, Zone::Graveyard);
        suppressed.prepare_triggers();
        assert!(suppressed.state.stack.is_empty());

        game.phase_out_batch(&[source]);
        assert_eq!(game.stats(creature).power, 2);
        assert!(!game.keywords(creature).contains(Keywords::FLYING));
        game.phase_in_for_untap(player);
        assert_eq!(game.object_ref(source), source_reference);
        assert_eq!(game.stats(creature).power, 5);

        game.record_control(chosen, player.other(), None);
        assert_eq!(game.stats(creature).power, 5);
        assert!(game.keywords(creature).contains(Keywords::FLYING));
        game.move_object(source, Zone::Exile);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.stack.last().unwrap().targets.is_empty());
        assert_eq!(game.stats(creature).power, 2);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

        indexed.restore(&saved).unwrap();
        let alternate = indexed.object_ref(another);
        act(&mut indexed, choose_creature(alternate));
        settle(&mut indexed);
        indexed.move_object(source, Zone::Graveyard);
        indexed.prepare_triggers();
        settle(&mut indexed);
        assert_eq!(indexed.object_view(another).zone, Zone::Graveyard);
        assert_eq!(indexed.object_view(creature).zone, Zone::Battlefield);
    }
}

#[test]
fn a_returned_creature_is_a_new_incarnation_without_the_bonus_or_sacrifice() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CHOOSES_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let original = game.object_ref(creature);
    open_choice(&mut game, source);
    act(&mut game, choose_creature(original));
    settle(&mut game);
    let mut while_source_lives = game.clone();
    while_source_lives.move_object(creature, Zone::Exile);
    while_source_lives.move_object(creature, Zone::Battlefield);
    assert_eq!(while_source_lives.stats(creature).power, 2);
    assert!(
        !while_source_lives
            .keywords(creature)
            .contains(Keywords::FLYING)
    );

    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    game.move_object(creature, Zone::Exile);
    game.move_object(creature, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), original);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.stats(creature).power, 2);
    assert!(!game.keywords(creature).contains(Keywords::FLYING));
}

#[test]
fn simultaneous_entrants_are_ineligible_in_both_entries_and_funding() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CHOOSES_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let companion = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let moves = vec![
        game.entry_move(source, Zone::Battlefield, false),
        game.entry_move(companion, Zone::Battlefield, false),
    ];
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(
        world.visit_entry_moves(moves.clone(), true, None, &mut |next| {
            assert_eq!(next.entry_value(next.reference(source)), None);
            assert_eq!(next.power(companion), 2);
            true
        })
    );
    let mut empty = game.clone();
    empty.stage_entries(moves.clone(), None);
    assert!(!empty.advance_entries());
    assert_eq!(empty.object_view(source).zone, Zone::Battlefield);
    assert_eq!(empty.entry_value(empty.object_ref(source)), None);
    assert_eq!(empty.stats(companion).power, 2);

    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let chosen = game.object_ref(ally);
    let world = FundingState::from_game(&game, &goal);
    assert!(
        world.visit_entry_moves(moves.clone(), true, None, &mut |next| {
            assert_eq!(
                next.entry_value(next.reference(source)),
                Some(EntryChoiceValue::Object(chosen))
            );
            assert_eq!(next.power(ally), 5);
            assert_eq!(next.power(companion), 2);
            true
        })
    );
    game.stage_entries(moves, None);
    assert!(game.advance_entries());
    for card in [companion, rival] {
        let object = game.object_ref(card);
        reject(&mut game, choose_creature(object));
    }
    act(&mut game, choose_creature(chosen));
    assert_eq!(game.stats(ally).power, 5);
    assert_eq!(game.stats(companion).power, 2);
}
