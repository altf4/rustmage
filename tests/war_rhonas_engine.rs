//! Signed power and vigilance use the same exact creatures at resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RHONAS: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SnapshotDoubleCreaturePowerAndGrantKeywords {
            filter: CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            keywords: Keywords::VIGILANCE,
        }],
    }],
    ..CardRules::EMPTY
};

const NEGATIVE_POWER: CardRules = CardRules {
    effect: Effect::Creature(-2, 4),
    ..CardRules::EMPTY
};

#[test]
fn rhonas_doubles_only_signed_power_and_grants_vigilance_to_the_same_exact_cohort() {
    let rhonas = Card::from_name("Bear Cub").unwrap();
    let negative = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(rhonas, &RHONAS), (negative, &NEGATIVE_POWER)]);

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, rhonas, Zone::Hand);
        let positive = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let zero = put(&mut game, player, "Giant Ox", Zone::Battlefield);
        let negative = spawn(&mut game, player, negative, Zone::Battlefield);
        let opposite = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let gained = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(positive, CounterKind::PlusOne, 1);
        assert_eq!(stats(&game, positive), (3, 3));
        assert_eq!(stats(&game, zero), (0, 6));
        assert_eq!(stats(&game, negative), (-2, 4));

        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.on_battlefield(source));
        assert_eq!(stats(&game, positive), (3, 3));
        let old_source = game.object_ref(source);

        // Current control and incarnation when the trigger resolves determine the cohort.
        game.record_control(game.object_ref(gained), player, None);
        let mut departed = game.clone();
        departed.move_object(source, Zone::Graveyard);
        assert_ne!(departed.object_ref(source), old_source);
        settle(&mut departed);
        assert_eq!(stats(&departed, positive), (6, 3));
        assert!(departed.keywords(positive).contains(Keywords::VIGILANCE));

        settle(&mut game);
        assert_eq!(stats(&game, source), (5, 5));
        assert_eq!(stats(&game, positive), (6, 3));
        assert_eq!(stats(&game, zero), (0, 6));
        assert_eq!(stats(&game, negative), (-4, 4));
        assert_eq!(stats(&game, gained), (4, 2));
        assert_eq!(stats(&game, opposite), (2, 2));

        let late = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.record_control(game.object_ref(opposite), player, None);
        assert_eq!(stats(&game, late), (2, 2));
        assert_eq!(stats(&game, opposite), (2, 2));
        for recipient in [positive, zero, negative, gained] {
            assert!(game.keywords(recipient).contains(Keywords::VIGILANCE));
        }
        for other in [source, opposite, late] {
            assert!(!game.keywords(other).contains(Keywords::VIGILANCE));
        }

        let mut reentered = game.clone();
        let old_recipient = reentered.object_ref(positive);
        reentered.move_object(positive, Zone::Graveyard);
        reentered.move_object(positive, Zone::Battlefield);
        assert_ne!(reentered.object_ref(positive), old_recipient);
        assert_eq!(stats(&reentered, positive), (2, 2));
        assert!(!reentered.keywords(positive).contains(Keywords::VIGILANCE));

        game.finish_cleanup();
        assert_eq!(stats(&game, positive), (3, 3));
        assert_eq!(stats(&game, zero), (0, 6));
        assert_eq!(stats(&game, negative), (-2, 4));
        assert_eq!(stats(&game, gained), (2, 2));
        for recipient in [positive, zero, negative, gained] {
            assert!(!game.keywords(recipient).contains(Keywords::VIGILANCE));
        }
    }
}
