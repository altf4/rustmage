//! Count the other Pirates still attacking when the attack trigger resolves.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CAPTAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::OtherAttackingSubtypeCount("Pirate")),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_attacking_pirates_are_counted_live_during_the_attack_trigger() {
    let definition = Card::from_name("Goblin Trailblazer").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CAPTAIN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let captain = put(&mut game, player, "Goblin Trailblazer", Zone::Battlefield);
    let pirate = put(&mut game, player, "Fathom Fleet Boarder", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Brazen Freebooter", Zone::Battlefield);
    let bolt = put(&mut game, player, "Lightning Strike", Zone::Hand);

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Attackers);
    for card in [captain, pirate, unrelated] {
        game.state.objects[card as usize].summoning_sick = false;
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);

    let mut unopposed = game.clone();
    settle(&mut unopposed);
    assert_eq!(unopposed.object_view(captain).power, 3);
    assert_eq!(unopposed.object_view(captain).toughness, 3);

    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, bolt, Some(Target::Card(pirate)));
    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Graveyard);
    assert_eq!(game.object_view(captain).power, 2);
    assert_eq!(game.object_view(captain).toughness, 2);
}
