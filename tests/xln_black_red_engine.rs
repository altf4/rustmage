//! Ixalan entry, damage, and discard foundations.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const OTHER_ENTRANT_CONTROLLER_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEnters {
            relation: CastRelation::Any,
            other: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageEventObjectController(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_entry_damage_uses_current_or_latest_exact_entrant_controller() {
    let observer = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OTHER_ENTRANT_CONTROLLER_DAMAGE)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut game = scenario(active);
        let source = spawn(&mut game, other, observer, Zone::Battlefield);
        let entrant = put(&mut game, active, "Grizzly Bears", Zone::Hand);
        cast(&mut game, entrant, None);
        pass_pair(&mut game);
        let reference = game.object_ref(entrant);

        let mut changed = game.clone();
        changed.change_controller(reference, other);
        settle(&mut changed);
        assert_eq!(changed.state.players[other.index()].life, 19);
        assert_eq!(changed.state.players[active.index()].life, 20);

        let mut reentered = game.clone();
        reentered.change_controller(reference, other);
        reentered.move_object(source, Zone::Graveyard);
        reentered.move_object(entrant, Zone::Exile);
        reentered.move_object(entrant, Zone::Battlefield);
        assert_ne!(reentered.object_ref(entrant), reference);
        assert_eq!(reentered.object_view(entrant).controller, active);
        settle(&mut reentered);
        assert_eq!(reentered.state.players[other.index()].life, 19);
        assert_eq!(reentered.state.players[active.index()].life, 20);

        settle(&mut game);
        assert_eq!(game.state.players[active.index()].life, 19);
        assert_eq!(game.state.players[other.index()].life, 20);
    }
}
