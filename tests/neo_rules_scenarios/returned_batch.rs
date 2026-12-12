//! Count simultaneous hand returns from pre-departure types and observers.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::NoncreaturePermanentsReturnedToHand,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn grouped_hand_returns_use_predeparture_types_and_once_per_incarnation() {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Gingerbrute", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Island", Zone::Battlefield);
    let second = put(&mut game, p, "Forest", Zone::Battlefield);
    game.move_object(creature, Zone::Hand);
    let wrong_origin = put(&mut game, p, "Mountain", Zone::Graveyard);
    game.move_object(wrong_origin, Zone::Hand);
    assert!(game.state.pending_triggers.is_empty());

    let mut simultaneous = game.clone();
    let events = simultaneous.move_objects_raw(&[source, first, second], Zone::Hand);
    simultaneous.finish_zone_events(&events, &[]);
    assert_eq!(simultaneous.state.pending_triggers.len(), 1);
    assert_eq!(simultaneous.state.pending_triggers[0].controller, p);
    assert_eq!(simultaneous.object_view(source).zone, Zone::Hand);
    assert!(game.on_battlefield(source));

    game.move_object(first, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(second, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(source, Zone::Hand);
    game.move_object(source, Zone::Battlefield);
    let last = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    game.move_object(last, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 2);
}
