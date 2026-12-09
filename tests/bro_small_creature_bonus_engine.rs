use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ANTHEM: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus {
                maximum: 3,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn controlled_creature_anthem_checks_mana_value_and_live_control() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Candy Trail").unwrap(), &ANTHEM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let cheap = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let at_limit = put(&mut game, player, "Elvish Archdruid", Zone::Battlefield);
    let expensive = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, cheap), (3, 2));
    assert_eq!(stats(&game, at_limit), (3, 2));
    assert_eq!(stats(&game, expensive), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, source), (0, 0));
    game.change_controller(game.object_ref(source), player.other());
    assert_eq!(stats(&game, cheap), (2, 2));
    assert_eq!(stats(&game, enemy), (3, 2));
    game.move_object(source, Zone::Graveyard);
    assert_eq!(stats(&game, enemy), (2, 2));
}
