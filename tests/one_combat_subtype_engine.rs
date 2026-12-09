//! Live subtype changes are used by attack requirements and blockers.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const BASE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Creatures {
        relation: 0,
        other: true,
        enchanted_by_controller: false,
    },
    condition: None,
    power: Some(LiveStatValue::Fixed(5)),
    toughness: Some(LiveStatValue::Fixed(3)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const COMBAT: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::ControlledCreatureSubtype {
                    grant: CreatureSubtypeGrant::OtherNamed("Juggernaut"),
                    required_subtype: None,
                },
                StaticAbilityFragment::LiveBase(0, BASE),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledSubtypeAttacksEachCombat("Juggernaut"),
                StaticAbilityFragment::ControlledSubtypeCannotBeBlockedBySubtype {
                    attacker: "Juggernaut",
                    blocker: "Wall",
                },
            ],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[BASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn subtype_attack_and_block_rules_follow_characteristics_and_control() {
    let gingerbrute = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(gingerbrute, &COMBAT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let ordinary = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.change_object_form(
            game.object_ref(blocker),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Wall"]),
                base: None,
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::PreserveCardTypes,
        );
        game.add_counter(attacker, CounterKind::PlusOne, 1);
        assert!(game.has_subtype(attacker, "Juggernaut"));
        assert!(game.has_subtype(attacker, "Bear"));
        assert!(!game.has_subtype(source, "Juggernaut"));
        assert!(!game.has_subtype(ordinary, "Juggernaut"));
        assert_eq!(stats(&game, attacker), (6, 4));
        assert_eq!(stats(&game, source), (7, 5));
        assert!(!game.can_block_pair(blocker, attacker));
        assert!(game.can_block_pair(ordinary, attacker));

        let mut moved = game.clone();
        moved.record_control(moved.object_ref(source), player.other(), None);
        assert!(!moved.has_subtype(attacker, "Juggernaut"));
        assert_eq!(stats(&moved, attacker), (3, 3));
        assert!(moved.can_block_pair(blocker, attacker));

        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        reject(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
    }
}
