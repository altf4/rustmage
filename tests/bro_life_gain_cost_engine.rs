use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEATH_CHOICE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::CanGainLife, 2),
            Instruction::gain_life(1),
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Only,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn prohibition_disallows_optional_life_gain_cost_and_the_linked_action() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH_CHOICE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    let mut prohibited = game.clone();
    prohibited.state.players[player.index()].cannot_gain_life_for_game = true;
    settle(&mut prohibited);
    assert_eq!(prohibited.object_view(source).zone, Zone::Graveyard);
    assert_eq!(prohibited.state.players[player.index()].life, 20);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(source).zone, Zone::Graveyard);
    assert_eq!(declined.state.players[player.index()].life, 20);

    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, 21);
}
