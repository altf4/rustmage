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

const ROUNDED_THIRD_LIFE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseThirdLifeRoundedUp(PlayerSet::Each)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn rounded_third_samples_each_players_life_when_the_entry_trigger_resolves() {
    let carrier = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &ROUNDED_THIRD_LIFE)]);
    for (life, remaining) in [
        ([20, 10], [13, 6]),
        ([4, 21], [2, 14]),
        ([i128::MAX, 2], [i128::MAX - (i128::MAX / 3 + 1), 1]),
    ] {
        let p = Player::P0;
        let mut game = scenario(p);
        let source = spawn(&mut game, p, carrier, Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        // Resolve with these totals even though the trigger was created at 20/20.
        for (state, starting) in game.state.players.iter_mut().zip(life) {
            state.life = starting;
        }
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        for i in 0..2 {
            assert_eq!(game.state.players[i].life, remaining[i]);
            assert_eq!(
                game.state.players[i].life_lost_this_turn,
                (life[i] - remaining[i]) as u128
            );
        }
    }
}
