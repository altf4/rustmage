use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DRAIN_ON_OPPONENT_CREATURE_DEATH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::Opponent,
            other: false,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(2),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn copying_a_creature_death_trigger_retains_who_controlled_the_dying_creature() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAIN_ON_OPPONENT_CREATURE_DEATH)]);
    let owner = Player::P0;
    let borrower = owner.other();
    let mut game = scenario(owner);
    let source = spawn(&mut game, owner, Card::HillGiant, Zone::Battlefield);
    let victim = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
    game.change_controller(game.object_ref(victim), borrower);
    assert_eq!(game.object_view(victim).controller, borrower);

    let shock = put(&mut game, owner, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().id, source);
    assert_eq!(trigger.controller, owner);
    let ability = trigger.id;

    let mut original_only = game.clone();
    settle(&mut original_only);
    assert_eq!(
        original_only.state.players[owner.index()].life,
        STARTING_LIFE
    );
    assert_eq!(
        original_only.state.players[borrower.index()].life,
        STARTING_LIFE - 2
    );

    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(borrower));
    let favor = put(&mut game, borrower, "Return the Favor", Zone::Hand);
    game.state.players[borrower.index()].mana = [0, 0, 0, 3, 0, 0];
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    let target = Action::ChooseTarget {
        target: Target::Stack(ability),
    };
    let before_target = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == target)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(borrower, game.revision(), index)
        .unwrap();
    act(&mut game, target);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before_target).unwrap();
    assert_eq!(indexed.snapshot(), before_target);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert_eq!(game.state.players[borrower.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, STARTING_LIFE);
    assert_eq!(game.state.players[borrower.index()].life, STARTING_LIFE - 4);
}
