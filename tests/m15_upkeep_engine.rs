use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn upkeep(game: &mut Game, p: Player) {
    game.state.active = p;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
}

#[test]
fn a_borrowed_creature_waits_for_its_owners_upkeep_and_keeps_the_trigger_controller() {
    const RECUR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility::dies(&[Instruction::ScheduleDeathCardsAtOwnersNextUpkeep {
                ability: 1,
            }]),
            TriggeredAbility::untargeted(
                TriggerCondition::DelayedTargetEvent,
                &[Instruction::ReturnDelayedGraveyardObjectsTappedToOwners],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECUR)]);
    let owner = Player::P0;
    for actor in [owner, owner.other()] {
        let mut game = scenario(actor);
        let source = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
        if actor != owner {
            game.change_controller(game.object_ref(source), actor);
        }
        let bolt = put(&mut game, actor, "Lightning Bolt", Zone::Hand);
        cast(&mut game, bolt, Some(Target::Card(source)));
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        upkeep(&mut game, owner.other());
        assert!(game.state.stack.is_empty());
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        upkeep(&mut game, owner);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack.last().unwrap().controller, actor);
        let mut stale = game.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
        settle(&mut game);
        assert!(game.on_battlefield(source));
        let returned = game.object_view(source);
        assert_eq!(returned.controller, owner);
        assert!(returned.tapped);
        upkeep(&mut game, owner);
        assert!(game.state.stack.is_empty());
    }
}
