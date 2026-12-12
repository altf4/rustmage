//! Remnant of the Rising Star binds the precise entrant on an independently resolving paid trigger.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REMNANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PermanentEntersYou {
                kinds: 1,
                nontoken: false,
                subtype: None,
                include_source: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PayXReflexiveForEntrant { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn paid_x_counts_only_on_the_exact_entrant_and_survives_source_departure() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REMNANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let entering = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, entering, None);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let checkpoint = game.snapshot();
    for x in [0, 3] {
        game.restore(&checkpoint).unwrap();
        act(&mut game, Action::ChooseX { value: x });
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert!(declined.state.stack.is_empty());
        let payment = Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, x],
        };
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &payment)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, payment);
        assert_eq!(indexed.snapshot(), game.snapshot());
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 1 });
        assert_eq!(trigger.x, Some(x));
        assert_eq!(trigger.entering_object, Some(game.object_ref(entering)));
        assert!(trigger.targets.is_empty());
        assert_eq!(game.counter_count(entering, CounterKind::PlusOne), 0);
        let mut blinked = game.clone();
        blinked.move_object(source, Zone::Graveyard);
        blinked.move_object(entering, Zone::Exile);
        blinked.move_object(entering, Zone::Battlefield);
        settle(&mut blinked);
        assert_eq!(blinked.counter_count(entering, CounterKind::PlusOne), 0);
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.counter_count(entering, CounterKind::PlusOne),
            u64::from(x)
        );
    }
}
