use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AtLeast {
                value: &StatValue::EquippedCreatureEquipmentCount,
                minimum: 2,
            },
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::DOUBLE_STRIKE,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn equipment_of_either_controller_counts_only_for_the_same_exact_bearer() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &EQUIPMENT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let other_equipment = put(
            &mut game,
            player.other(),
            "Lavaspur Boots",
            Zone::Battlefield,
        );
        let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let other = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let reference = game.object_ref(bearer);
        let other_reference = game.object_ref(other);
        assert!(game.attach_equipment(game.object_ref(equipment), reference));
        assert!(game.attach_equipment(game.object_ref(other_equipment), other_reference));
        assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
        assert!(!game.keywords(other).contains(Keywords::DOUBLE_STRIKE));
        let one_each = game.snapshot();

        assert!(game.attach_equipment(game.object_ref(other_equipment), reference));
        assert!(game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
        assert!(!game.keywords(other).contains(Keywords::DOUBLE_STRIKE));
        game.move_object(other_equipment, Zone::Graveyard);
        assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
        game.restore(&one_each).unwrap();
        assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    }
}
