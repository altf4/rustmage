//! A simultaneous reanimation followed by a single exact delayed cohort.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnGraveyardCreaturesAtMostWithDelayedStep {
                maximum: AmountValue::ChosenX,
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                ability: 0,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn upkeep(game: &mut Game, active: Player) {
    game.state.active = active;
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn delayed_upkeep_follows_only_the_successful_entries_even_after_a_control_change() {
    let spell = Card::from_name("Damnable Pact").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    let stolen = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let blinked = put(&mut game, player, "Aegis Turtle", Zone::Graveyard);
    let large = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let land = put(&mut game, player, "Island", Zone::Graveyard);
    let other = put(&mut game, player.other(), "Aegis Turtle", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    for id in [stolen, blinked] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    for id in [large, land, other] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    game.change_controller(game.object_ref(stolen), player.other());
    game.move_object(blinked, Zone::Exile);
    game.move_object(blinked, Zone::Battlefield);
    upkeep(&mut game, player.other());
    assert!(game.state.stack.is_empty());
    upkeep(&mut game, player);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.object_view(blinked).zone, Zone::Battlefield);
    upkeep(&mut game, player);
    assert!(game.state.stack.is_empty());
}
