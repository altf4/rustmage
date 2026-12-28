//! Aether Revolt's observer of spells successfully countered by your stack items.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledStackItemCounteredSpell,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn countering_a_spell_triggers_only_its_countering_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    let counter = put(&mut game, player, "Negate", Zone::Hand);
    cast(&mut game, victim, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}
