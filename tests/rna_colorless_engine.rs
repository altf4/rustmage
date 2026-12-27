use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ALL_CONTROLLED_MULTICOLORED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: false,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn all_controlled_multicolored_creatures_include_a_qualifying_source() {
    let multicolored = Card::from_name("Rienne, Angel of Rebirth").unwrap();
    let _scope = fixture_rules::activate(&[(multicolored, &ALL_CONTROLLED_MULTICOLORED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, multicolored, Zone::Battlefield);
    let other = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Dreadhorde Butcher",
        Zone::Battlefield,
    );
    let monocolored = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert_eq!(
        game.stats(other),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(opposing),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert_eq!(
        game.stats(monocolored),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    game.move_object(source, Zone::Graveyard);
    assert_eq!(
        game.stats(other),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}
