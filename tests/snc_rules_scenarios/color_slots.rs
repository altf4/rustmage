use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const COLOR_SLOTS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                constraint: TargetGroupConstraint::DistinctColorSlots,
            },
            min: 0,
            max: 5,
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

fn assign(card: CardId, color: ChoiceColor) -> Action {
    Action::ChooseTargetColor {
        target: Target::Card(card),
        color,
    }
}

#[test]
fn graveyard_targets_each_take_one_distinct_chosen_color() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COLOR_SLOTS)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let multicolor = put(
        &mut game,
        player,
        "Balmor, Battlemage Captain",
        Zone::Graveyard,
    );
    let blue = put(&mut game, player, "Mockingbird", Zone::Graveyard);
    let red = put(&mut game, player, "Fear of Missing Out", Zone::Graveyard);
    let black = put(&mut game, player, "Deep-Cavern Bat", Zone::Graveyard);
    let white = put(&mut game, player, "Healer's Hawk", Zone::Graveyard);
    let green = put(&mut game, player, "Llanowar Elves", Zone::Graveyard);
    let colorless = put(&mut game, player, "Gingerbrute", Zone::Graveyard);
    let other = put(&mut game, player.other(), "Mockingbird", Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: spell });
    let before = game.snapshot();
    for (object, color) in [
        (colorless, ChoiceColor::White),
        (other, ChoiceColor::Blue),
        (multicolor, ChoiceColor::Black),
    ] {
        reject(&mut game, assign(object, color));
    }

    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(multicolor).zone, Zone::Graveyard);

    let mut used_blue = game.clone();
    act(&mut used_blue, assign(multicolor, ChoiceColor::Blue));
    reject(&mut used_blue, assign(blue, ChoiceColor::Blue));
    reject(&mut used_blue, assign(multicolor, ChoiceColor::Red));
    assert!(
        used_blue
            .legal_actions()
            .contains(&assign(red, ChoiceColor::Red))
    );

    let action = assign(multicolor, ChoiceColor::Red);
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    reject(&mut game, assign(red, ChoiceColor::Red));
    for (object, color) in [
        (blue, ChoiceColor::Blue),
        (black, ChoiceColor::Black),
        (white, ChoiceColor::White),
        (green, ChoiceColor::Green),
    ] {
        act(&mut game, assign(object, color));
    }
    pay(&mut game);
    settle(&mut game);
    for card in [blue, black, white, green, multicolor] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in [red, other, colorless] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    game.restore(&before).unwrap();
    assert_eq!(game.snapshot(), before);
}

#[test]
fn a_copied_spell_keeps_target_color_slots_and_skips_changed_incarnations() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COLOR_SLOTS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let copier = put(&mut game, player, "See Double", Zone::Hand);
    let blue = put(&mut game, player, "Mockingbird", Zone::Graveyard);
    let red = put(&mut game, player, "Fear of Missing Out", Zone::Graveyard);
    let new_blue = put(&mut game, player, "Picklock Prankster", Zone::Graveyard);
    let new_red = put(&mut game, player, "Fear of Missing Out", Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, assign(blue, ChoiceColor::Blue));
    act(&mut game, assign(red, ChoiceColor::Red));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    act(&mut game, Action::AnnounceCast { card: copier });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let index = game
        .observe(player)
        .retarget
        .unwrap()
        .item
        .targets
        .iter()
        .position(|bound| bound.target == Target::Card(blue))
        .unwrap() as u32;
    reject(
        &mut game,
        Action::SetStackTarget {
            index,
            target: Target::Card(new_red),
        },
    );
    act(
        &mut game,
        Action::SetStackTarget {
            index,
            target: Target::Card(new_blue),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    game.move_object(red, Zone::Exile);
    game.move_object(red, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(blue).zone, Zone::Hand);
    assert_eq!(game.object_view(new_blue).zone, Zone::Hand);
    assert_eq!(game.object_view(red).zone, Zone::Graveyard);
    assert_eq!(game.object_view(new_red).zone, Zone::Graveyard);
}
