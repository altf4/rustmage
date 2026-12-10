//! A targeted stat increase can affect one surviving group before a fight.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use support::*;

const TARGETED_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                nonland: false,
                other: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::GrowTargetGroup {
                group: 0,
                power: 1,
                toughness: 1,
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
fn buff_applies_only_to_the_first_exact_target_even_if_the_second_becomes_illegal() {
    let definition = Card::from_name("Giant Growth").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &TARGETED_FIGHT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, definition, Zone::Hand);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        announce(&mut game, spell, &[Target::Card(own), Target::Card(foe)]);
        let endpoint = game.snapshot();

        let mut off_target = game.clone();
        off_target.move_object(foe, Zone::Exile);
        off_target.move_object(foe, Zone::Battlefield);
        settle(&mut off_target);
        assert_eq!(stats(&off_target, own), (3, 3));
        assert_eq!(stats(&off_target, foe), (2, 2));
        assert_eq!(off_target.object_view(foe).damage, 0);

        let mut own_left = game.clone();
        own_left.move_object(own, Zone::Exile);
        own_left.move_object(own, Zone::Battlefield);
        settle(&mut own_left);
        assert_eq!(stats(&own_left, own), (2, 2));
        assert_eq!(stats(&own_left, foe), (2, 2));

        settle(&mut game);
        let settled = game.snapshot();
        assert_eq!(stats(&game, own), (3, 3));
        assert_eq!(game.object_view(own).damage, 2);
        assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
        game.restore(&endpoint).unwrap();
        settle(&mut game);
        assert_eq!(game.snapshot(), settled);
    }
}
