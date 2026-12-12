//! A named artifact-creature form retains other card types and replaces creature types.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ANGEL_FORM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::AnimateTargets(AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Angel"]),
                base: Some((4, 4)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            }),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

fn angel_form(game: &mut Game, player: Player, target: CardId) {
    let spell = spawn(game, player, Card::from_name("Opt").unwrap(), Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
}

fn add_artifact(game: &mut Game, id: CardId) {
    let target = game.object_ref(id);
    game.add_characteristics_to(
        &[target],
        CharacteristicAddition {
            card_types: 16,
            creature_types: &[],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
}

#[test]
fn retaining_artifact_land_types_keeps_the_basic_land_subtype_and_mana() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &ANGEL_FORM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    add_artifact(&mut game, forest);
    game.add_counter(forest, CounterKind::PlusOne, 1);
    angel_form(&mut game, player, forest);

    let mut illegal = game.clone();
    illegal.move_object(forest, Zone::Exile);
    settle(&mut illegal);
    assert_eq!(
        illegal.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    settle(&mut game);
    let animated = game.object_view(forest);
    assert_eq!(animated.kinds & (1 | 2 | 16), 1 | 2 | 16);
    assert_eq!(animated.colors, 0);
    assert!(animated.has_subtype("Forest") && animated.has_subtype("Angel"));
    assert_eq!(stats(&game, forest), (5, 5));
    assert!(game.keywords(forest).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    choose(
        &mut game,
        |action| matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == forest),
    );
}

#[test]
fn equipment_detaches_and_printed_creature_abilities_survive_angel_form() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &ANGEL_FORM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hawk = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(bow), game.object_ref(hawk)));
    angel_form(&mut game, player, bow);
    settle(&mut game);
    let attached = game.object_view(bow);
    assert!(attached.has_subtype("Equipment") && attached.has_subtype("Angel"));
    assert_eq!(attached.attached_to, None);

    let hawk_ref = game.object_ref(hawk);
    let earlier_base = AnimationSpec {
        artifact: false,
        creature_types: AnimationCreatureTypes::Unchanged,
        base: Some((2, 6)),
        keywords: Keywords::NONE,
        duration: AnimationDuration::EndOfTurn,
    };
    game.change_object_form(
        hawk_ref,
        earlier_base,
        characteristic_layers::AnimationTypeMode::PreserveCardTypes,
    );
    angel_form(&mut game, player, hawk);
    settle(&mut game);
    let animated_hawk = game.object_view(hawk);
    assert!(animated_hawk.has_subtype("Angel") && !animated_hawk.has_subtype("Bird"));
    assert_eq!(animated_hawk.colors, 1);
    assert!(game.keywords(hawk).contains(Keywords::LIFELINK));
    assert_eq!(stats(&game, hawk), (4, 4));
    game.change_object_form(
        hawk_ref,
        AnimationSpec {
            base: Some((6, 2)),
            ..earlier_base
        },
        characteristic_layers::AnimationTypeMode::PreserveCardTypes,
    );
    assert_eq!(stats(&game, hawk), (6, 2));

    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(!game.object_view(bow).is_creature());
    assert!(!game.object_view(bow).has_subtype("Angel"));
    assert_eq!(game.object_view(bow).attached_to, None);
    assert!(game.object_view(hawk).has_subtype("Bird"));
    assert!(!game.object_view(hawk).has_subtype("Angel"));
    assert_eq!(stats(&game, hawk), (1, 1));
}
